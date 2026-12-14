//! Station logos for the details window (spec F1.7, F11.3): fetched from
//! the address in the station database only when the window shows the
//! station, and only with image downloads switched on; kept in `logos/`
//! in the data folder (misses too, for a week).

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use radiopyra_engine::http::{self, RequestOptions};

const MISS_TTL: Duration = Duration::from_secs(7 * 24 * 3600);
const MAX_BYTES: u64 = 512 * 1024;

fn cache_dir() -> PathBuf {
    radiopyra_app::paths::data_dir().join("logos")
}

fn key(url: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in url.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// Image formats the window can show.
fn kind(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG") {
        Some("png")
    } else if b.starts_with(&[0xff, 0xd8]) {
        Some("jpg")
    } else {
        None
    }
}

fn fresh(path: &Path) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age < MISS_TTL)
}

/// The logo file for `url` (cached or downloaded now; blocks, so call it
/// off the UI thread). `None`: no usable image.
pub fn get(url: &str) -> Option<PathBuf> {
    let url = url.trim();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return None;
    }
    let dir = cache_dir();
    let k = key(url);
    for ext in ["png", "jpg"] {
        let f = dir.join(format!("{k}.{ext}"));
        if f.is_file() {
            return Some(f);
        }
    }
    let miss = dir.join(format!("{k}.none"));
    if fresh(&miss) {
        return None;
    }
    let _ = std::fs::create_dir_all(&dir);
    let opts = RequestOptions {
        icy_metadata: false,
        connect_timeout: Duration::from_secs(6),
        read_timeout: Duration::from_secs(8),
        // many different small hosts: no revocation lists kept in memory
        os_verifier: false,
        ..Default::default()
    };
    let bytes = http::get(url, &opts, None).ok().and_then(|r| {
        use std::io::Read;
        let mut b = Vec::new();
        r.body.take(MAX_BYTES).read_to_end(&mut b).ok()?;
        Some(b)
    });
    match bytes.as_deref().and_then(|b| kind(b).map(|k| (b, k))) {
        Some((b, ext)) => {
            let f = dir.join(format!("{k}.{ext}"));
            std::fs::write(&f, b).ok()?;
            Some(f)
        }
        None => {
            // unreachable, missing or a format we do not show (ICO, SVG)
            if bytes.is_some() {
                let _ = std::fs::write(&miss, b"");
            }
            None
        }
    }
}
