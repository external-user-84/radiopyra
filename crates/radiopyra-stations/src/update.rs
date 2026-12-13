//! App side: download, verify and install a new `fresh.pyra`.
//!
//! Flow:
//! 1. GET `manifest.json` and `manifest.json.sig`, verify the Ed25519
//!    signature with the public key(s) built into the app.
//! 2. If the version is newer than ours, download the database file, checking
//!    size and SHA-256 while it streams.
//! 3. Decompress to `fresh.pyra.new`, check SHA-256 again, open it, run
//!    `PRAGMA quick_check` and compare the station count with the manifest.
//! 4. [`install_pending`] swaps it in. On Windows an open database cannot be
//!    replaced, so the app calls it when the database is closed (at start-up
//!    or after closing its connection). The previous file is kept as
//!    `fresh.pyra.bak`.
//!
//! Any failure leaves the current database untouched.

use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ed25519_dalek::VerifyingKey;
use radiopyra_net::cancel::Cancel;
use radiopyra_net::http::{self, RequestOptions};
use sha2::{Digest, Sha256};

use crate::db::StationDb;
use crate::package::{self, Manifest};
use crate::{DB_FILE, FORMAT_VERSION};

#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error("download failed: {0}")]
    Http(#[from] http::HttpError),
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Package(#[from] package::PackageError),
    #[error("database: {0}")]
    Db(#[from] crate::db::DbError),
    #[error("invalid manifest URL: {0}")]
    Url(String),
    #[error("manifest uses database format {0}; update the app")]
    NewerFormat(u32),
    #[error("downloaded file does not match the manifest ({0})")]
    Mismatch(&'static str),
    #[error("cancelled")]
    Cancelled,
}

#[derive(Debug, PartialEq)]
pub enum UpdateOutcome {
    UpToDate {
        version: String,
    },
    /// Verified and ready; call [`install_pending`] to activate.
    Downloaded {
        version: String,
        stations: u64,
        path: PathBuf,
    },
}

pub struct UpdateConfig {
    pub manifest_url: String,
    pub trusted_keys: Vec<VerifyingKey>,
    /// Folder holding `fresh.pyra`.
    pub dir: PathBuf,
}

const MAX_MANIFEST: u64 = 64 * 1024;
const MAX_DB_FILE: u64 = 512 * 1024 * 1024;

fn opts() -> RequestOptions {
    RequestOptions {
        icy_metadata: false,
        ..Default::default()
    }
}

fn fetch_small(url: &str, cancel: Option<&Arc<Cancel>>) -> Result<Vec<u8>, UpdateError> {
    let r = http::get(url, &opts(), cancel)?;
    let mut buf = Vec::new();
    r.body.take(MAX_MANIFEST + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_MANIFEST {
        return Err(UpdateError::Mismatch("manifest too large"));
    }
    Ok(buf)
}

/// Version of the installed database, if any.
pub fn installed_version(dir: &Path) -> Option<String> {
    StationDb::open(&dir.join(DB_FILE)).ok()?.version().ok()
}

/// Fetch and verify the manifest only.
pub fn fetch_manifest(
    cfg: &UpdateConfig,
    cancel: Option<&Arc<Cancel>>,
) -> Result<Manifest, UpdateError> {
    let manifest = fetch_small(&cfg.manifest_url, cancel)?;
    let sig = fetch_small(&format!("{}.sig", cfg.manifest_url), cancel)?;
    let sig = String::from_utf8_lossy(&sig);
    Ok(package::verify_manifest(
        &manifest,
        &sig,
        &cfg.trusted_keys,
    )?)
}

pub fn check_and_download(
    cfg: &UpdateConfig,
    cancel: Option<&Arc<Cancel>>,
) -> Result<UpdateOutcome, UpdateError> {
    let m = fetch_manifest(cfg, cancel)?;
    if m.format > FORMAT_VERSION {
        return Err(UpdateError::NewerFormat(m.format));
    }
    if let Some(current) = installed_version(&cfg.dir) {
        // RFC 3339 UTC strings compare chronologically.
        if current >= m.version {
            return Ok(UpdateOutcome::UpToDate { version: current });
        }
    }
    // already downloaded and waiting for the next start: nothing to fetch
    let new_db = cfg.dir.join(format!("{DB_FILE}.new"));
    if StationDb::open(&new_db)
        .and_then(|db| db.version())
        .is_ok_and(|v| v >= m.version)
    {
        return Ok(UpdateOutcome::Downloaded {
            version: m.version,
            stations: m.stations,
            path: new_db,
        });
    }
    if m.size > MAX_DB_FILE || m.db_size > MAX_DB_FILE {
        return Err(UpdateError::Mismatch("file too large"));
    }
    if m.file.contains(['/', '\\']) || m.file.contains("..") {
        return Err(UpdateError::Mismatch("unsafe file name"));
    }
    let base = url::Url::parse(&cfg.manifest_url).map_err(|e| UpdateError::Url(e.to_string()))?;
    let file_url = base
        .join(&m.file)
        .map_err(|e| UpdateError::Url(e.to_string()))?;

    fs::create_dir_all(&cfg.dir)?;
    let part = cfg.dir.join(format!("{DB_FILE}.zst.part"));
    let result = download_and_verify(&m, file_url.as_str(), &part, &new_db, cancel);
    let _ = fs::remove_file(&part);
    if result.is_err() {
        let _ = fs::remove_file(&new_db);
    }
    result?;
    Ok(UpdateOutcome::Downloaded {
        version: m.version,
        stations: m.stations,
        path: new_db,
    })
}

fn download_and_verify(
    m: &Manifest,
    url: &str,
    part: &Path,
    new_db: &Path,
    cancel: Option<&Arc<Cancel>>,
) -> Result<(), UpdateError> {
    // 1. Download with size limit and running hash.
    {
        let r = http::get(url, &opts(), cancel)?;
        let mut body = r.body.take(m.size + 1);
        let mut out = BufWriter::new(File::create(part)?);
        let mut h = Sha256::new();
        let mut buf = vec![0u8; 1 << 16];
        let mut total = 0u64;
        loop {
            if cancel.is_some_and(|c| c.is_cancelled()) {
                return Err(UpdateError::Cancelled);
            }
            let n = body.read(&mut buf)?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > m.size {
                return Err(UpdateError::Mismatch("size"));
            }
            h.update(&buf[..n]);
            out.write_all(&buf[..n])?;
        }
        out.flush()?;
        if total != m.size {
            return Err(UpdateError::Mismatch("size"));
        }
        if hex::encode(h.finalize()) != m.sha256 {
            return Err(UpdateError::Mismatch("sha256"));
        }
    }
    // 2. Decompress with limits, hashing the result.
    {
        let input = BufReader::new(File::open(part)?);
        let dec = zstd::Decoder::new(input)?;
        let mut dec = dec.take(m.db_size + 1);
        let mut out = BufWriter::new(File::create(new_db)?);
        let mut h = Sha256::new();
        let mut buf = vec![0u8; 1 << 16];
        let mut total = 0u64;
        loop {
            let n = dec.read(&mut buf)?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > m.db_size {
                return Err(UpdateError::Mismatch("db size"));
            }
            h.update(&buf[..n]);
            out.write_all(&buf[..n])?;
        }
        out.flush()?;
        if total != m.db_size || hex::encode(h.finalize()) != m.db_sha256 {
            return Err(UpdateError::Mismatch("db sha256"));
        }
    }
    // 3. Open and sanity-check.
    let db = StationDb::open(new_db)?;
    if !db.quick_check()? {
        return Err(UpdateError::Mismatch("quick_check"));
    }
    if db.station_count()? as u64 != m.stations || db.version()? != m.version {
        return Err(UpdateError::Mismatch("contents"));
    }
    Ok(())
}

/// Activate a verified `fresh.pyra.new`. Returns `true` if one was installed.
/// Call only while no connection to `fresh.pyra` is open.
pub fn install_pending(dir: &Path) -> std::io::Result<bool> {
    let new_db = dir.join(format!("{DB_FILE}.new"));
    if !new_db.exists() {
        return Ok(false);
    }
    let current = dir.join(DB_FILE);
    let backup = dir.join(format!("{DB_FILE}.bak"));
    if current.exists() {
        let _ = fs::remove_file(&backup);
        fs::rename(&current, &backup)?;
    }
    if let Err(e) = fs::rename(&new_db, &current) {
        // Put the old database back.
        if backup.exists() {
            let _ = fs::rename(&backup, &current);
        }
        return Err(e);
    }
    Ok(true)
}
