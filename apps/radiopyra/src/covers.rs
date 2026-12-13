//! Album covers for the current song (spec F3.5).
//!
//! The stream title ("Artist - Title") is looked up in MusicBrainz, and the
//! front cover of the matching release group comes from the Cover Art
//! Archive – both open, official APIs. Results (and misses) are cached in
//! `covers/` in the data folder, so a song is looked up only once.
//! One lookup at a time on a worker thread; MusicBrainz asks for at most
//! one request per second.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use radiopyra_engine::http::{self, RequestOptions};

/// A cached "no cover" answer is retried after this long.
const MISS_TTL: Duration = Duration::from_secs(14 * 24 * 3600);
/// Cache entries kept (oldest removed first).
const MAX_FILES: usize = 400;

type Done = Box<dyn FnOnce(Option<PathBuf>) + Send>;

static WORKER: OnceLock<Mutex<Sender<(String, Done)>>> = OnceLock::new();

/// Find the cover for a stream title in the background; `done` gets the
/// image file (or `None`) on the worker thread.
pub fn lookup(title: &str, done: impl FnOnce(Option<PathBuf>) + Send + 'static) {
    let tx = WORKER.get_or_init(|| {
        let (tx, rx) = channel::<(String, Done)>();
        std::thread::Builder::new()
            .name("covers".into())
            .spawn(move || worker(rx))
            .expect("covers thread");
        Mutex::new(tx)
    });
    if let Ok(tx) = tx.lock() {
        let _ = tx.send((title.to_string(), Box::new(done)));
    }
}

fn worker(rx: Receiver<(String, Done)>) {
    let mut last_request: Option<Instant> = None;
    while let Ok(mut job) = rx.recv() {
        // only the newest title matters
        while let Ok(newer) = rx.try_recv() {
            (job.1)(None);
            job = newer;
        }
        let (title, done) = job;
        done(find(&title, &mut last_request));
    }
}

fn cache_dir() -> PathBuf {
    radiopyra_app::paths::data_dir().join("covers")
}

/// Split an ICY title into (artist, song); `None` when it does not look
/// like a song (station jingles, ads, empty).
pub fn split_title(title: &str) -> Option<(String, String)> {
    let (artist, song) = title.split_once(" - ")?;
    let clean = |s: &str| {
        // drop "(Radio Edit)", "[2004]" and similar decorations
        let mut out = String::new();
        let mut depth = 0;
        for c in s.chars() {
            match c {
                '(' | '[' => depth += 1,
                ')' | ']' => depth = (depth - 1).max(0),
                _ if depth == 0 => out.push(c),
                _ => {}
            }
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let (artist, song) = (clean(artist), clean(song));
    (artist.len() >= 2 && song.len() >= 2).then_some((artist, song))
}

/// First of several credited artists ("A & B", "A feat. B", "A, B").
fn main_artist(artist: &str) -> &str {
    let lower = artist.to_lowercase();
    let cut = [
        " & ", " feat", " ft.", " ft ", ", ", " x ", " vs", " and ", " with ",
    ]
    .iter()
    .filter_map(|sep| lower.find(sep))
    .min()
    .unwrap_or(artist.len());
    // `lower` may differ in byte length only for rare characters
    let cut = if artist.is_char_boundary(cut) {
        cut
    } else {
        artist.len()
    };
    artist[..cut].trim()
}

fn cache_key(artist: &str, song: &str) -> String {
    // FNV-1a of the normalised text: short, stable file names
    let text = format!("{}\n{}", artist.to_lowercase(), song.to_lowercase());
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn find(title: &str, last_request: &mut Option<Instant>) -> Option<PathBuf> {
    let (artist, song) = split_title(title)?;
    let dir = cache_dir();
    let key = cache_key(&artist, &song);
    let image = dir.join(format!("{key}.jpg"));
    let miss = dir.join(format!("{key}.none"));
    if image.exists() {
        return Some(image);
    }
    if fresh(&miss, MISS_TTL) {
        return None;
    }
    let _ = std::fs::create_dir_all(&dir);
    match download(&artist, &song, last_request) {
        Ok(Some(bytes)) => {
            std::fs::write(&image, bytes).ok()?;
            trim_cache(&dir);
            Some(image)
        }
        // not in MusicBrainz or no cover: don't ask again for a while
        Ok(None) => {
            let _ = std::fs::write(&miss, b"");
            None
        }
        // network trouble or busy server: try again next time
        Err(()) => None,
    }
}

fn fresh(path: &Path, ttl: Duration) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age < ttl)
}

fn opts() -> RequestOptions {
    RequestOptions {
        icy_metadata: false,
        connect_timeout: Duration::from_secs(6),
        read_timeout: Duration::from_secs(8),
        // many short requests to ever-changing image servers: the OS
        // verifier would keep a revocation list in memory for each one
        os_verifier: false,
        ..Default::default()
    }
}

fn get_bytes(url: &str, limit: usize) -> Option<Vec<u8>> {
    use std::io::Read;
    let r = http::get(url, &opts(), None).ok()?;
    let mut body = Vec::new();
    r.body.take(limit as u64).read_to_end(&mut body).ok()?;
    Some(body)
}

/// `Ok(None)`: no cover exists; `Err`: the lookup failed (network, busy).
fn download(
    artist: &str,
    song: &str,
    last_request: &mut Option<Instant>,
) -> Result<Option<Vec<u8>>, ()> {
    let q = |s: &str| s.replace(['"', '\\'], " ");
    let query = format!(
        "recording:\"{}\" AND artist:\"{}\"",
        q(song),
        q(main_artist(artist))
    );
    let url = format!(
        "https://musicbrainz.org/ws/2/recording?query={}&fmt=json&limit=10",
        percent_encode(&query)
    );
    let mut body = None;
    for _ in 0..2 {
        // MusicBrainz: at most one request per second (503 when busy)
        if let Some(t) = *last_request {
            std::thread::sleep(Duration::from_millis(1100).saturating_sub(t.elapsed()));
        }
        *last_request = Some(Instant::now());
        body = get_bytes(&url, 2 << 20);
        if body.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(1500));
    }
    let json: serde_json::Value = serde_json::from_slice(&body.ok_or(())?).map_err(|_| ())?;
    for group in release_groups(&json).into_iter().take(3) {
        let url = format!("https://coverartarchive.org/release-group/{group}/front-250");
        if let Some(bytes) = get_bytes(&url, 4 << 20)
            && is_image(&bytes)
        {
            return Ok(Some(bytes));
        }
    }
    Ok(None)
}

/// Release groups of good matches, albums before singles and compilations.
fn release_groups(json: &serde_json::Value) -> Vec<String> {
    let mut found: Vec<(i32, String)> = Vec::new();
    let recordings = json["recordings"].as_array().cloned().unwrap_or_default();
    for rec in recordings {
        if rec["score"].as_i64().unwrap_or(0) < 90 {
            continue;
        }
        for rel in rec["releases"].as_array().cloned().unwrap_or_default() {
            let rg = &rel["release-group"];
            let Some(id) = rg["id"].as_str() else {
                continue;
            };
            let secondary = rg["secondary-types"]
                .as_array()
                .is_some_and(|a| !a.is_empty());
            let rank = match (rg["primary-type"].as_str(), secondary) {
                (Some("Album"), false) => 0,
                (Some("Single" | "EP"), false) => 1,
                _ => 2,
            };
            if !found.iter().any(|(_, g)| g == id) {
                found.push((rank, id.to_string()));
            }
        }
    }
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, id)| id).collect()
}

fn is_image(b: &[u8]) -> bool {
    b.starts_with(&[0xff, 0xd8]) || b.starts_with(b"\x89PNG")
}

fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn trim_cache(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    if files.len() <= MAX_FILES {
        return;
    }
    files.sort();
    for (_, path) in files.iter().take(files.len() - MAX_FILES) {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles() {
        assert_eq!(
            split_title("Daft Punk - One More Time (Radio Edit)"),
            Some(("Daft Punk".into(), "One More Time".into()))
        );
        assert_eq!(
            split_title("Radio Zet - najlepsza muzyka"),
            Some(("Radio Zet".into(), "najlepsza muzyka".into()))
        );
        assert_eq!(split_title("Jingle"), None);
        assert_eq!(
            main_artist("Thomas Lemmer & Christoph Pabst"),
            "Thomas Lemmer"
        );
        assert_eq!(main_artist("Dua Lipa feat. DaBaby"), "Dua Lipa");
        assert_eq!(main_artist("Ich Troje"), "Ich Troje");
        assert_eq!(split_title(" - x"), None);
    }

    #[test]
    fn groups_ranked() {
        let json: serde_json::Value = serde_json::from_str(
            r#"{"recordings":[{"score":100,"releases":[
                {"release-group":{"id":"c","primary-type":"Album","secondary-types":["Compilation"]}},
                {"release-group":{"id":"s","primary-type":"Single"}},
                {"release-group":{"id":"a","primary-type":"Album"}}]},
              {"score":40,"releases":[{"release-group":{"id":"x","primary-type":"Album"}}]}]}"#,
        )
        .unwrap();
        assert_eq!(release_groups(&json), ["a", "s", "c"]);
        assert_eq!(percent_encode("a b\"ł"), "a%20b%22%C5%82");
    }
}
