//! App side: download, verify and install a new `fresh.pyra`.
//!
//! Flow:
//! 1. GET `manifest.json` and `manifest.json.sig`, verify the Ed25519
//!    signature with the public key(s) built into the app.
//! 2. If the version is newer than ours, download the database file, checking
//!    size and SHA-256 while it streams.
//! 3. Decompress to `fresh.pyra.unpacked`, check SHA-256 again, open it, run
//!    `PRAGMA quick_check` and compare the station count with the manifest.
//!    Only then does it become `fresh.pyra.new`: the program may be closed
//!    at any moment, and what has that name is installed, at the latest on
//!    the next start.
//! 4. [`install_pending`] swaps it in. On Windows an open database cannot be
//!    replaced, so the app calls it when the database is closed (at start-up
//!    or after closing its connection). The previous file is kept as
//!    `fresh.pyra.bak`.
//!
//! Any failure leaves the current database untouched. [`repair`] gets rid of
//! an incomplete one, which versions up to 1.0.0-beta.2 could install.

use std::fs::{self, File};
use std::io::{BufReader, BufWriter, ErrorKind, Read, Write};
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
    // already downloaded and waiting to be installed: nothing to fetch
    let new_db = cfg.dir.join(format!("{DB_FILE}.new"));
    if is_whole(&new_db).unwrap_or(false)
        && StationDb::open(&new_db)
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
    let unpacked = cfg.dir.join(format!("{DB_FILE}.unpacked"));
    let result = download_and_verify(&m, file_url.as_str(), &part, &unpacked, cancel)
        .and_then(|()| Ok(fs::rename(&unpacked, &new_db)?));
    let _ = fs::remove_file(&part);
    if result.is_err() {
        let _ = fs::remove_file(&unpacked);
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
    unpacked: &Path,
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
        let mut out = BufWriter::new(File::create(unpacked)?);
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
        // on the disk before it gets its final name
        out.get_ref().sync_all()?;
        if total != m.db_size || hex::encode(h.finalize()) != m.db_sha256 {
            return Err(UpdateError::Mismatch("db sha256"));
        }
    }
    // 3. Open and sanity-check.
    let db = StationDb::open(unpacked)?;
    if !db.quick_check()? {
        return Err(UpdateError::Mismatch("quick_check"));
    }
    if db.station_count()? as u64 != m.stations || db.version()? != m.version {
        return Err(UpdateError::Mismatch("contents"));
    }
    Ok(())
}

/// Is there a database, and is it complete? The header of an SQLite file
/// tells how many pages it has; one that was not written to its end has fewer.
fn is_whole(path: &Path) -> std::io::Result<bool> {
    let mut head = [0u8; 32];
    let size = match File::open(path).and_then(|mut f| {
        let size = f.metadata()?.len();
        f.read_exact(&mut head)?;
        Ok(size)
    }) {
        Ok(size) => size,
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::UnexpectedEof) => {
            return Ok(false);
        }
        Err(e) => return Err(e),
    };
    let page = match u16::from_be_bytes([head[16], head[17]]) {
        1 => 65536,
        n => u64::from(n),
    };
    let pages = u32::from_be_bytes([head[28], head[29], head[30], head[31]]);
    Ok(head.starts_with(b"SQLite format 3\0") && size == page * u64::from(pages))
}

/// Replace an incomplete `fresh.pyra` by the previous one, or remove it when
/// there is none, so that it is downloaded anew. Returns `true` if it did.
/// Call only while no connection to `fresh.pyra` is open.
pub fn repair(dir: &Path) -> std::io::Result<bool> {
    let current = dir.join(DB_FILE);
    if !current.exists() || is_whole(&current)? {
        return Ok(false);
    }
    let backup = dir.join(format!("{DB_FILE}.bak"));
    if is_whole(&backup)? {
        fs::rename(&backup, &current)?;
    } else {
        fs::remove_file(&current)?;
    }
    Ok(true)
}

/// Activate a verified `fresh.pyra.new`. Returns `true` if one was installed.
/// Call only while no connection to `fresh.pyra` is open.
pub fn install_pending(dir: &Path) -> std::io::Result<bool> {
    let new_db = dir.join(format!("{DB_FILE}.new"));
    if !new_db.exists() {
        return Ok(false);
    }
    if !is_whole(&new_db)? {
        // left by a version that unpacked under this name and was closed
        fs::remove_file(&new_db)?;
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

#[cfg(test)]
mod tests {
    use std::io::BufRead;
    use std::net::TcpListener;

    use super::*;
    use crate::build::{clean, write_db_with_min};
    use crate::model::RbStation;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("radiopyra-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_db(path: &Path, version: &str) {
        let raw = (0..200)
            .map(|n| RbStation {
                stationuuid: n.to_string(),
                name: format!("Radio {n}"),
                url: format!("https://stream.example/{n}"),
                lastcheckok: 1,
                ..Default::default()
            })
            .collect();
        write_db_with_min(path, &clean(raw).0, "test", 0).unwrap();
        let conn = rusqlite::Connection::open(path).unwrap();
        let sql = "UPDATE meta SET value = ?1 WHERE key = 'generated_at'";
        assert_eq!(conn.execute(sql, [version]).unwrap(), 1);
    }

    fn cut(path: &Path) {
        let bytes = fs::read(path).unwrap();
        fs::write(path, &bytes[..bytes.len() / 2]).unwrap();
    }

    #[test]
    fn an_unfinished_database_is_not_used() {
        let dir = folder("whole");
        let file = |end: &str| dir.join(format!("{DB_FILE}{end}"));
        write_db(&file(""), "1");
        assert!(is_whole(&file("")).unwrap());
        assert!(!is_whole(&file(".none")).unwrap());
        assert!(!repair(&dir).unwrap(), "nothing to repair");

        // the program was closed while it unpacked an update
        write_db(&file(".new"), "2");
        cut(&file(".new"));
        assert!(!install_pending(&dir).unwrap());
        assert!(!file(".new").exists());
        assert_eq!(installed_version(&dir).as_deref(), Some("1"));

        // a whole one is installed, and the old one is kept
        write_db(&file(".new"), "2");
        assert!(install_pending(&dir).unwrap());
        assert_eq!(installed_version(&dir).as_deref(), Some("2"));

        // beta.2 has installed an incomplete one: back to the one before
        cut(&file(""));
        assert!(repair(&dir).unwrap());
        assert_eq!(installed_version(&dir).as_deref(), Some("1"));

        // and without one before: as on the first start
        for damage in [&b"SQLite format 3\0"[..], b"", &[0; 5000]] {
            fs::write(file(""), damage).unwrap();
            assert!(repair(&dir).unwrap());
            assert!(!file("").exists());
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Serves the files of a folder.
    fn serve(dir: PathBuf) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let first = lines.next().unwrap().unwrap();
                while lines.next().is_some_and(|l| l.is_ok_and(|l| !l.is_empty())) {}
                let name = first.split(' ').nth(1).unwrap().trim_start_matches('/');
                let body = fs::read(dir.join(name)).unwrap();
                let size = body.len();
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n"
                );
                let _ = stream.write_all(&[head.as_bytes(), &body].concat());
            }
        });
        format!("http://{address}/manifest.json")
    }

    #[test]
    fn downloading_and_installing() {
        let server = folder("server");
        let dir = folder("client");
        write_db(&server.join("source.pyra"), "2");
        let keys = package::generate_keypair().unwrap();
        let secret = package::parse_secret(&keys.secret_hex).unwrap();
        let publish = server.join("publish");
        let packed = package::pack(&server.join("source.pyra"), &publish, &secret, 3).unwrap();
        let cfg = UpdateConfig {
            manifest_url: serve(publish),
            trusted_keys: vec![package::parse_public(&keys.public_hex).unwrap()],
            dir: dir.clone(),
        };
        let names = || {
            let files = fs::read_dir(&dir).unwrap().flatten();
            let mut names: Vec<_> = files
                .map(|f| f.file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        };

        // leftovers of an interrupted download do no harm
        write_db(&dir.join(DB_FILE), "1");
        fs::write(dir.join("fresh.pyra.unpacked"), "half").unwrap();
        write_db(&dir.join("fresh.pyra.new"), "2");
        cut(&dir.join("fresh.pyra.new"));
        let done = |o| matches!(o, UpdateOutcome::Downloaded { .. });
        assert!(done(check_and_download(&cfg, None).unwrap()));
        assert_eq!(names(), ["fresh.pyra", "fresh.pyra.new"]);
        assert!(is_whole(&dir.join("fresh.pyra.new")).unwrap());

        // waiting to be installed: not fetched again
        let stored = fs::read(&packed.file_path).unwrap();
        fs::write(&packed.file_path, "something else").unwrap();
        assert!(done(check_and_download(&cfg, None).unwrap()));
        assert!(install_pending(&dir).unwrap());
        assert!(matches!(
            check_and_download(&cfg, None).unwrap(),
            UpdateOutcome::UpToDate { .. }
        ));

        // a wrong file changes nothing
        write_db(&dir.join(DB_FILE), "1");
        assert!(check_and_download(&cfg, None).is_err());
        assert_eq!(names(), ["fresh.pyra", "fresh.pyra.bak"]);
        fs::write(&packed.file_path, stored).unwrap();
        assert!(done(check_and_download(&cfg, None).unwrap()));
        fs::remove_dir_all(&dir).unwrap();
        fs::remove_dir_all(&server).unwrap();
    }
}
