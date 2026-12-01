//! Server side: compress, hash and sign `fresh.pyra`; write the manifest.
//!
//! Published layout (e.g. `https://radiopyra.com/db/`):
//!
//! ```text
//! manifest.json        what the app reads first
//! manifest.json.sig    Ed25519 signature of manifest.json (hex)
//! fresh-<stamp>.pyra.zst  the compressed database named in the manifest
//! ```
//!
//! The signature covers the manifest, and the manifest pins the database by
//! size and SHA-256, so one signature protects everything. The signing key
//! never leaves the build machine; the app only embeds the public key.

use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::FORMAT_VERSION;

/// Prefix mixed into every signed message, so a signature made for a
/// RadioPyra manifest can never be valid for anything else.
const SIGNING_CONTEXT: &[u8] = b"radiopyra-db-manifest-v1\n";
/// Program release manifests (`https://radiopyra.com/app/latest.json`) use
/// their own context, so a signed database manifest can never pass as one.
const APP_SIGNING_CONTEXT: &[u8] = b"radiopyra-app-manifest-v1\n";

#[derive(Debug, thiserror::Error)]
pub enum PackageError {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("database: {0}")]
    Db(#[from] crate::db::DbError),
    #[error("bad key: {0}")]
    Key(String),
    #[error("signature does not match any trusted key")]
    BadSignature,
    #[error("random number generator failed")]
    Random,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Manifest {
    /// Database format; apps ignore manifests with a format they don't know.
    pub format: u32,
    /// Database version = build time (RFC 3339, UTC).
    pub version: String,
    pub stations: u64,
    /// File name (relative to the manifest URL) of the compressed database.
    pub file: String,
    /// Size and SHA-256 of the compressed file.
    pub size: u64,
    pub sha256: String,
    /// Size and SHA-256 of the decompressed database.
    pub db_size: u64,
    pub db_sha256: String,
    pub source: String,
}

pub struct KeyPair {
    pub secret_hex: String,
    pub public_hex: String,
}

pub fn generate_keypair() -> Result<KeyPair, PackageError> {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|_| PackageError::Random)?;
    let sk = SigningKey::from_bytes(&seed);
    seed.fill(0);
    Ok(KeyPair {
        secret_hex: hex::encode(sk.to_bytes()),
        public_hex: hex::encode(sk.verifying_key().to_bytes()),
    })
}

pub fn parse_secret(hex_str: &str) -> Result<SigningKey, PackageError> {
    let bytes: [u8; 32] = hex::decode(hex_str.trim())
        .map_err(|e| PackageError::Key(e.to_string()))?
        .try_into()
        .map_err(|_| PackageError::Key("secret key must be 32 bytes".into()))?;
    Ok(SigningKey::from_bytes(&bytes))
}

pub fn parse_public(hex_str: &str) -> Result<VerifyingKey, PackageError> {
    let bytes: [u8; 32] = hex::decode(hex_str.trim())
        .map_err(|e| PackageError::Key(e.to_string()))?
        .try_into()
        .map_err(|_| PackageError::Key("public key must be 32 bytes".into()))?;
    VerifyingKey::from_bytes(&bytes).map_err(|e| PackageError::Key(e.to_string()))
}

pub fn sign_manifest(manifest_bytes: &[u8], key: &SigningKey) -> String {
    sign_with(SIGNING_CONTEXT, manifest_bytes, key)
}

/// Sign a program release manifest (see [`APP_SIGNING_CONTEXT`]).
pub fn sign_app_manifest(manifest_bytes: &[u8], key: &SigningKey) -> String {
    sign_with(APP_SIGNING_CONTEXT, manifest_bytes, key)
}

/// Check a program release manifest's signature with any trusted key.
pub fn verify_app_manifest(
    manifest_bytes: &[u8],
    sig_hex: &str,
    trusted: &[VerifyingKey],
) -> Result<(), PackageError> {
    verify_with(APP_SIGNING_CONTEXT, manifest_bytes, sig_hex, trusted)
}

fn sign_with(context: &[u8], bytes: &[u8], key: &SigningKey) -> String {
    let mut msg = context.to_vec();
    msg.extend_from_slice(bytes);
    hex::encode(key.sign(&msg).to_bytes())
}

fn verify_with(
    context: &[u8],
    bytes: &[u8],
    sig_hex: &str,
    trusted: &[VerifyingKey],
) -> Result<(), PackageError> {
    let sig_bytes = hex::decode(sig_hex.trim()).map_err(|_| PackageError::BadSignature)?;
    let sig = Signature::from_slice(&sig_bytes).map_err(|_| PackageError::BadSignature)?;
    let mut msg = context.to_vec();
    msg.extend_from_slice(bytes);
    if trusted.iter().any(|k| k.verify_strict(&msg, &sig).is_ok()) {
        Ok(())
    } else {
        Err(PackageError::BadSignature)
    }
}

/// Verify `manifest.json` against its signature with any of the trusted keys
/// (several keys allow rotating the signing key without breaking old apps).
pub fn verify_manifest(
    manifest_bytes: &[u8],
    sig_hex: &str,
    trusted: &[VerifyingKey],
) -> Result<Manifest, PackageError> {
    verify_with(SIGNING_CONTEXT, manifest_bytes, sig_hex, trusted)?;
    Ok(serde_json::from_slice(manifest_bytes)?)
}

pub fn sha256_file(path: &Path) -> Result<(u64, String), std::io::Error> {
    let mut f = BufReader::new(File::open(path)?);
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    let mut size = 0u64;
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        size += n as u64;
    }
    Ok((size, hex::encode(h.finalize())))
}

pub struct Packed {
    pub manifest: Manifest,
    pub manifest_path: PathBuf,
    pub file_path: PathBuf,
}

/// Compress, hash and sign `db` into `out_dir`. Older database files in
/// `out_dir` are kept (`keep` newest), so apps that already read the previous
/// manifest can still finish their download.
pub fn pack(
    db: &Path,
    out_dir: &Path,
    key: &SigningKey,
    keep: usize,
) -> Result<Packed, PackageError> {
    fs::create_dir_all(out_dir)?;
    let info = crate::db::StationDb::open(db)?;
    let version = info.version()?;
    let stations = info.station_count()? as u64;
    if !info.quick_check()? {
        return Err(PackageError::Key("database failed quick_check".into()));
    }
    drop(info);

    let stamp: String = version
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(14)
        .collect();
    let file_name = format!("fresh-{stamp}.pyra.zst");
    let file_path = out_dir.join(&file_name);
    let tmp = out_dir.join(format!("{file_name}.tmp"));
    {
        let input = BufReader::new(File::open(db)?);
        let out = BufWriter::new(File::create(&tmp)?);
        let mut enc = zstd::Encoder::new(out, 19)?;
        enc.long_distance_matching(true)?;
        enc.include_checksum(true)?;
        let mut input = input;
        std::io::copy(&mut input, &mut enc)?;
        enc.finish()?.flush()?;
    }
    fs::rename(&tmp, &file_path)?;

    let (size, sha256) = sha256_file(&file_path)?;
    let (db_size, db_sha256) = sha256_file(db)?;
    let manifest = Manifest {
        format: FORMAT_VERSION,
        version,
        stations,
        file: file_name,
        size,
        sha256,
        db_size,
        db_sha256,
        source: "Radio-Browser.info (public domain data), processed by RadioPyra".into(),
    };
    let bytes = serde_json::to_vec_pretty(&manifest)?;
    let sig = sign_manifest(&bytes, key);

    // Write the database first, then the signature, then the manifest, each
    // via rename, so a client never sees a manifest pointing at a missing file.
    let manifest_path = out_dir.join("manifest.json");
    write_atomic(&out_dir.join("manifest.json.sig"), sig.as_bytes())?;
    write_atomic(&manifest_path, &bytes)?;

    prune(out_dir, keep.max(1))?;
    Ok(Packed {
        manifest,
        manifest_path,
        file_path,
    })
}

fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, path)
}

fn prune(dir: &Path, keep: usize) -> std::io::Result<()> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("fresh-") && n.ends_with(".pyra.zst"))
        })
        .collect();
    files.sort();
    while files.len() > keep {
        let old = files.remove(0);
        fs::remove_file(old)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_manifest_context() {
        let kp = generate_keypair().unwrap();
        let sk = parse_secret(&kp.secret_hex).unwrap();
        let pk = parse_public(&kp.public_hex).unwrap();
        let m = br#"{"version":"1.0.0"}"#;
        let sig = sign_app_manifest(m, &sk);
        assert!(verify_app_manifest(m, &sig, &[pk]).is_ok());
        assert!(verify_app_manifest(br#"{"version":"9.0.0"}"#, &sig, &[pk]).is_err());
        // a database signature is not valid for a program manifest
        let db_sig = sign_manifest(m, &sk);
        assert!(verify_app_manifest(m, &db_sig, &[pk]).is_err());
    }

    #[test]
    fn sign_and_verify() {
        let kp = generate_keypair().unwrap();
        let sk = parse_secret(&kp.secret_hex).unwrap();
        let pk = parse_public(&kp.public_hex).unwrap();
        let m = br#"{"format":1}"#;
        let sig = sign_manifest(m, &sk);
        assert!(
            verify_manifest(m, &sig, &[pk]).is_err(),
            "incomplete manifest JSON must not parse"
        );

        let manifest = Manifest {
            format: 1,
            version: "2026-11-30T19:05:00Z".into(),
            stations: 1,
            file: "fresh-20261130190500.pyra.zst".into(),
            size: 1,
            sha256: "00".into(),
            db_size: 1,
            db_sha256: "00".into(),
            source: "test".into(),
        };
        let bytes = serde_json::to_vec(&manifest).unwrap();
        let sig = sign_manifest(&bytes, &sk);
        assert_eq!(verify_manifest(&bytes, &sig, &[pk]).unwrap(), manifest);

        let mut tampered = bytes.clone();
        tampered[10] ^= 1;
        assert!(matches!(
            verify_manifest(&tampered, &sig, &[pk]),
            Err(PackageError::BadSignature)
        ));

        let other = parse_public(&generate_keypair().unwrap().public_hex).unwrap();
        assert!(matches!(
            verify_manifest(&bytes, &sig, &[other]),
            Err(PackageError::BadSignature)
        ));
    }
}
