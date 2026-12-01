//! New program versions (spec F9.2): a signed release manifest on
//! radiopyra.com says which version is current and where to get it.
//!
//! `latest.json` + `latest.json.sig` (Ed25519 over a context prefix, see
//! `radiopyra_stations::package::sign_app_manifest`). Only the home key signs
//! releases: the server key, which signs the daily databases automatically,
//! cannot announce program files.

use std::collections::BTreeMap;
use std::io::Read;
use std::time::Duration;

use radiopyra_net::http::{self, RequestOptions};
use radiopyra_stations::package;
use serde::{Deserialize, Serialize};

pub const APP_MANIFEST_URL: &str = "https://radiopyra.com/app/latest.json";

/// Keys trusted to announce program releases: the home key (its secret
/// stays off the server, `deploy/hostido/README.md`).
pub const APP_TRUSTED_KEYS: &[&str] =
    &["40229826a69e94eb94713a7fdf76a5d7ca6aed28868615a78ad2f8192aa11805"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Release {
    pub version: String,
    #[serde(default)]
    pub date: String,
    /// What is new, by language code ("pl", "en").
    #[serde(default)]
    pub notes: BTreeMap<String, String>,
    /// Download page for people (and for Linux, where packages update).
    pub page: String,
    /// Installer for Windows, for a later one-click update (F9.3).
    #[serde(default)]
    pub windows: Option<Download>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Download {
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

impl Release {
    /// Release notes in `lang`, falling back to English, then any.
    pub fn notes_for(&self, lang: &str) -> Option<&str> {
        self.notes
            .get(lang)
            .or_else(|| self.notes.get("en"))
            .or_else(|| self.notes.values().next())
            .map(String::as_str)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    #[error("{0}")]
    Http(#[from] http::HttpError),
    #[error("server answered {0}")]
    Status(u16),
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("bad signature")]
    Signature,
    #[error("invalid manifest: {0}")]
    Json(#[from] serde_json::Error),
}

/// Ask radiopyra.com for the current release; `Some` when it is newer than
/// this program. Blocking; run it on a background thread.
pub fn check() -> Result<Option<Release>, CheckError> {
    let manifest = fetch(APP_MANIFEST_URL)?;
    let sig = fetch(&format!("{APP_MANIFEST_URL}.sig"))?;
    let release = verify(&manifest, &String::from_utf8_lossy(&sig))?;
    Ok(is_newer(&release.version, crate::APP_VERSION).then_some(release))
}

/// Check the signature and read the manifest.
pub fn verify(manifest: &[u8], sig_hex: &str) -> Result<Release, CheckError> {
    let keys: Vec<_> = APP_TRUSTED_KEYS
        .iter()
        .filter_map(|k| package::parse_public(k).ok())
        .collect();
    package::verify_app_manifest(manifest, sig_hex, &keys).map_err(|_| CheckError::Signature)?;
    Ok(serde_json::from_slice(manifest)?)
}

fn fetch(url: &str) -> Result<Vec<u8>, CheckError> {
    let opts = RequestOptions {
        icy_metadata: false,
        connect_timeout: Duration::from_secs(8),
        read_timeout: Duration::from_secs(10),
        ..Default::default()
    };
    let r = http::get(url, &opts, None)?;
    if r.status != 200 {
        return Err(CheckError::Status(r.status));
    }
    let mut body = Vec::new();
    r.body.take(256 * 1024).read_to_end(&mut body)?;
    Ok(body)
}

/// Compare versions like "1.2.0" and "1.2.0-beta.3": numbers part by part,
/// and a pre-release comes before the release itself.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    fn parse(v: &str) -> (Vec<u64>, Option<String>) {
        let v = v.trim().trim_start_matches('v');
        let (main, pre) = match v.split_once('-') {
            Some((m, p)) => (m, Some(p.to_string())),
            None => (v, None),
        };
        let nums = main
            .split('.')
            .map(|p| p.parse().unwrap_or(0))
            .collect::<Vec<u64>>();
        (nums, pre)
    }
    let (a, a_pre) = parse(candidate);
    let (b, b_pre) = parse(current);
    let len = a.len().max(b.len());
    for i in 0..len {
        let (x, y) = (
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
        );
        if x != y {
            return x > y;
        }
    }
    match (a_pre, b_pre) {
        (None, Some(_)) => true,
        (Some(x), Some(y)) => pre_newer(&x, &y),
        _ => false,
    }
}

/// "beta.10" > "beta.9" > "alpha.3"
fn pre_newer(a: &str, b: &str) -> bool {
    let pa: Vec<&str> = a.split('.').collect();
    let pb: Vec<&str> = b.split('.').collect();
    for (x, y) in pa.iter().zip(&pb) {
        let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(x), Ok(y)) => x.cmp(&y),
            _ => x.cmp(y),
        };
        if ord.is_ne() {
            return ord.is_gt();
        }
    }
    pa.len() > pb.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(is_newer("1.0.0", "0.9.5"));
        assert!(is_newer("1.10.0", "1.9.9"));
        assert!(is_newer("1.0.0", "1.0.0-beta.2"));
        assert!(is_newer("1.0.0-beta.10", "1.0.0-beta.9"));
        assert!(is_newer("v1.0.1", "1.0"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("1.0.0-rc.1", "1.0.0"));
        assert!(!is_newer("0.9.0", "1.0.0"));
    }

    #[test]
    fn signed_manifest() {
        let kp = package::generate_keypair().unwrap();
        let sk = package::parse_secret(&kp.secret_hex).unwrap();
        let m = br#"{"version":"9.0.0","page":"https://radiopyra.com","notes":{"pl":"Nowe"}}"#;
        let sig = package::sign_app_manifest(m, &sk);
        // signed by a key the app does not trust
        assert!(matches!(verify(m, &sig), Err(CheckError::Signature)));
        let r: Release = serde_json::from_slice(m).unwrap();
        assert_eq!(r.notes_for("en"), Some("Nowe"));
        assert_eq!(r.windows, None);
    }

    #[test]
    fn trusted_keys_parse() {
        for k in APP_TRUSTED_KEYS {
            assert!(package::parse_public(k).is_ok());
        }
    }
}
