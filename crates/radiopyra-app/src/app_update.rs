//! New program versions (spec F9.2): a signed release manifest says which
//! version is current and where to get it. It is on radiopyra.com, and the
//! same file is attached to the newest release on GitHub in case the website
//! does not answer (decision D19). The installer itself comes from GitHub.
//!
//! `latest.json` + `latest.json.sig` (Ed25519 over a context prefix, see
//! `radiopyra_stations::package::sign_app_manifest`). Only the home key signs
//! releases: the server key, which signs the daily databases automatically,
//! cannot announce program files.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use radiopyra_net::cancel::Cancel;
use radiopyra_net::http::{self, RequestOptions};
use radiopyra_stations::package;
use serde::{Deserialize, Serialize};

/// Where to look for the manifest, in this order. The signature makes the
/// place irrelevant for safety. GitHub's "latest" skips pre-releases.
pub const APP_MANIFEST_URLS: &[&str] = &[
    "https://radiopyra.com/app/latest.json",
    "https://github.com/external-user-84/radiopyra/releases/latest/download/latest.json",
];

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
    /// Installer for Windows, for the one-click update (F9.3).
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
    #[error("the downloaded file is not the announced one")]
    Mismatch,
    #[error("unusable download address")]
    Address,
}

/// Larger installers are refused (the real one has about 10 MB).
const MAX_INSTALLER: u64 = 200 << 20;

/// The version of this program. Development builds can pretend another one
/// with a file `version.txt` next to the executable, to try out updates.
pub fn app_version() -> String {
    #[cfg(debug_assertions)]
    if let Some(v) = std::env::current_exe()
        .ok()
        .and_then(|e| std::fs::read_to_string(e.with_file_name("version.txt")).ok())
    {
        return v.trim().to_string();
    }
    crate::APP_VERSION.to_string()
}

fn manifest_urls() -> Vec<String> {
    // several addresses can be given, separated by spaces
    #[cfg(debug_assertions)]
    if let Ok(urls) = std::env::var("RADIOPYRA_UPDATE_URL") {
        return urls.split_whitespace().map(str::to_string).collect();
    }
    APP_MANIFEST_URLS.iter().map(|u| u.to_string()).collect()
}

fn trusted_keys() -> Vec<String> {
    #[allow(unused_mut)]
    let mut keys: Vec<String> = APP_TRUSTED_KEYS.iter().map(|k| k.to_string()).collect();
    #[cfg(debug_assertions)]
    keys.extend(std::env::var("RADIOPYRA_UPDATE_KEY"));
    keys
}

/// Ask for the current release; `Some` when it is newer than this program.
/// Blocking; run it on a background thread.
pub fn check() -> Result<Option<Release>, CheckError> {
    let release = first_ok(&manifest_urls(), announced)?;
    Ok(is_newer(&release.version, &app_version()).then_some(release))
}

/// The release announced at `url`, when its signature is good.
fn announced(url: &str) -> Result<Release, CheckError> {
    let manifest = fetch(url)?;
    let sig = fetch(&format!("{url}.sig"))?;
    verify(&manifest, &String::from_utf8_lossy(&sig))
}

/// The answer from the first address that gives a good one. When none does,
/// the error of the first address: that one is the main source.
fn first_ok<T>(
    urls: &[String],
    mut get: impl FnMut(&str) -> Result<T, CheckError>,
) -> Result<T, CheckError> {
    let mut first_error = None;
    for url in urls {
        match get(url) {
            Ok(v) => return Ok(v),
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
    }
    Err(first_error.unwrap_or(CheckError::Address))
}

/// Folder for downloaded installers.
pub fn download_dir() -> PathBuf {
    crate::paths::data_dir().join("updates")
}

/// Remove installers left from earlier updates.
pub fn clean_downloads() {
    let Ok(dir) = std::fs::read_dir(download_dir()) else {
        return;
    };
    for f in dir.flatten() {
        let _ = std::fs::remove_file(f.path());
    }
}

/// Download the installer of `release` into `dir` and check it against the
/// signed announcement. `progress` gets the bytes received so far.
/// Blocking; run it on a background thread.
pub fn download(
    release: &Release,
    dir: &Path,
    cancel: &Arc<Cancel>,
    mut progress: impl FnMut(u64),
) -> Result<PathBuf, CheckError> {
    let d = release.windows.as_ref().ok_or(CheckError::Address)?;
    let https = d.url.starts_with("https://")
        || (cfg!(debug_assertions) && d.url.starts_with("http://127.0.0.1"));
    if !https || d.size == 0 || d.size > MAX_INSTALLER {
        return Err(CheckError::Address);
    }
    // the version comes from the signed manifest; still no paths in a name
    let version: String = release
        .version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
        .collect();
    let file = dir.join(format!("RadioPyra-{version}-setup.exe"));
    if matches(&file, d) {
        return Ok(file); // downloaded before, e.g. the installation was cancelled
    }
    std::fs::create_dir_all(dir)?;
    let part = file.with_extension("part");
    let result = fetch_to(d, &part, cancel, &mut progress).and_then(|()| {
        if !matches(&part, d) {
            return Err(CheckError::Mismatch);
        }
        std::fs::rename(&part, &file)?;
        Ok(file.clone())
    });
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}

fn fetch_to(
    d: &Download,
    part: &Path,
    cancel: &Arc<Cancel>,
    progress: &mut impl FnMut(u64),
) -> Result<(), CheckError> {
    let opts = RequestOptions {
        icy_metadata: false,
        connect_timeout: Duration::from_secs(10),
        read_timeout: Duration::from_secs(20),
        ..Default::default()
    };
    let r = http::get(&d.url, &opts, Some(cancel))?;
    if r.status != 200 {
        return Err(CheckError::Status(r.status));
    }
    let mut out = std::fs::File::create(part)?;
    // one byte more than announced is enough to notice a wrong file
    let mut body = r.body.take(d.size + 1);
    let mut buf = vec![0u8; 64 * 1024];
    let mut done = 0u64;
    loop {
        if cancel.is_cancelled() {
            return Err(http::HttpError::Cancelled.into());
        }
        let n = body.read(&mut buf)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        done += n as u64;
        progress(done);
    }
    out.sync_all()?;
    Ok(())
}

/// Whether `file` is exactly the announced installer. Checked again right
/// before it is started.
pub fn matches(file: &Path, d: &Download) -> bool {
    package::sha256_file(file)
        .is_ok_and(|(size, sha)| size == d.size && sha.eq_ignore_ascii_case(d.sha256.trim()))
}

/// Check the signature and read the manifest.
pub fn verify(manifest: &[u8], sig_hex: &str) -> Result<Release, CheckError> {
    let keys: Vec<_> = trusted_keys()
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
    fn second_source_when_the_first_fails() {
        let urls = ["a".to_string(), "b".to_string()];
        let mut asked = Vec::new();
        let r = first_ok(&urls, |u| {
            asked.push(u.to_string());
            if u == "a" {
                Err(CheckError::Status(503))
            } else {
                Ok(2)
            }
        });
        assert_eq!((r.unwrap(), asked.as_slice()), (2, urls.as_slice()));
        // the first good answer ends the search
        let r = first_ok(&urls, |u| {
            assert_eq!(u, "a");
            Ok(1)
        });
        assert_eq!(r.unwrap(), 1);
        // the reported error is that of the main source
        let r: Result<(), _> = first_ok(&urls, |u| {
            Err(CheckError::Status(if u == "a" { 503 } else { 404 }))
        });
        assert!(matches!(r, Err(CheckError::Status(503))));
        assert!(APP_MANIFEST_URLS.iter().all(|u| u.starts_with("https://")));
    }

    /// Installers come from GitHub Releases, which redirects to another
    /// server: `cargo test -p radiopyra-app -- --ignored github`.
    #[test]
    #[ignore = "needs the internet"]
    fn github_release_file() {
        let url = "https://github.com/external-user-84/wp-bip/releases/download/v1.3.2/wp-bip-1.3.2.zip.sha256";
        assert_eq!(fetch(url).unwrap().len(), 83);
    }

    /// The announcement on radiopyra.com, read the way installed copies do.
    /// Without it they can only say that the check failed. Run it after every
    /// release: `cargo test -p radiopyra-app -- --ignored announcement`.
    #[test]
    #[ignore = "needs the internet"]
    fn announcement_on_the_website() {
        let r = announced(&manifest_urls()[0]).unwrap();
        let w = r.windows.expect("no installer announced");
        assert!(w.url.starts_with("https://") && w.url.contains(&r.version));
        assert!(w.size > 0 && w.size <= MAX_INSTALLER && w.sha256.len() == 64);
        assert!(r.notes.contains_key("pl") && r.notes.contains_key("en"));
        let newer = check().unwrap().map(|r| r.version);
        println!("announced {}, newer than this one: {newer:?}", r.version);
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

    /// Serves `body` to one request on a local port; returns the address.
    fn serve_once(body: &'static [u8]) -> String {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/setup.exe", l.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut c, _) = l.accept().unwrap();
            let _ = c.read(&mut [0u8; 2048]);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = c.write_all(head.as_bytes());
            let _ = c.write_all(body);
        });
        url
    }

    #[test]
    fn downloads_only_the_announced_installer() {
        let dir = std::env::temp_dir().join(format!("radiopyra-update-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let good: &[u8] = b"MZ the real installer";
        std::fs::write(dir.join("ref"), good).unwrap();
        let (size, sha256) = package::sha256_file(&dir.join("ref")).unwrap();
        let release = |url: String, size| Release {
            version: "9.0.0/..".into(),
            date: String::new(),
            notes: BTreeMap::new(),
            page: String::new(),
            windows: Some(Download {
                url,
                sha256: sha256.clone(),
                size,
            }),
        };
        let cancel = Cancel::new();
        let get = |r: &Release| download(r, &dir, &cancel, |_| {});

        // changed contents, a longer file, no HTTPS: refused, nothing left
        let e = get(&release(serve_once(b"MZ the evil installer"), size));
        assert!(matches!(e, Err(CheckError::Mismatch)), "{e:?}");
        let e = get(&release(
            serve_once(b"MZ the real installer and more"),
            size,
        ));
        assert!(matches!(e, Err(CheckError::Mismatch)), "{e:?}");
        let e = get(&release("http://example.com/setup.exe".into(), size));
        assert!(matches!(e, Err(CheckError::Address)), "{e:?}");
        let e = get(&release(
            "https://example.com/setup.exe".into(),
            MAX_INSTALLER + 1,
        ));
        assert!(matches!(e, Err(CheckError::Address)), "{e:?}");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);

        let r = release(serve_once(good), size);
        let file = get(&r).unwrap();
        assert_eq!(file, dir.join("RadioPyra-9.0.0..-setup.exe"));
        assert_eq!(std::fs::read(&file).unwrap(), good);
        // the second time the file is there already (the server is gone)
        assert_eq!(get(&r).unwrap(), file);
        // tampered with after the download
        std::fs::write(&file, b"MZ the real installeR").unwrap();
        assert!(!matches(&file, r.windows.as_ref().unwrap()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn trusted_keys_parse() {
        for k in APP_TRUSTED_KEYS {
            assert!(package::parse_public(k).is_ok());
        }
    }
}
