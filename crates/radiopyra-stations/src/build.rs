//! Server side: Radio-Browser → cleaned stations → `fresh.pyra` (SQLite).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use radiopyra_net::http::{self, RequestOptions};
use rusqlite::{Connection, params};

use crate::model::{RbStation, Station};
use crate::util::now_rfc3339;
use crate::{FORMAT_VERSION, address};

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("download failed: {0}")]
    Http(#[from] http::HttpError),
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid JSON from Radio-Browser: {0}")]
    Json(#[from] serde_json::Error),
    #[error("database: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("no Radio-Browser server answered")]
    NoServer,
    #[error("suspiciously few stations ({0}); refusing to publish")]
    TooFew(usize),
}

/// Radio-Browser asks clients to discover servers instead of hard-coding one.
const DISCOVERY: &str = "https://all.api.radio-browser.info/json/servers";
/// Refuse to build a database smaller than this: protects users from a
/// truncated or broken download replacing a good database.
pub const MIN_STATIONS: usize = 20_000;

fn api_options() -> RequestOptions {
    RequestOptions {
        icy_metadata: false,
        connect_timeout: Duration::from_secs(15),
        read_timeout: Duration::from_secs(120),
        max_redirects: 5,
        ..Default::default()
    }
}

/// Download the complete station list (raw JSON bytes). One request per run;
/// the result can be cached to a file to rebuild without hitting the API.
pub fn fetch_radio_browser() -> Result<Vec<u8>, BuildError> {
    let opts = api_options();
    let mut hosts: Vec<String> = Vec::new();
    if let Ok(r) = http::get(DISCOVERY, &opts, None) {
        let mut body = Vec::new();
        r.body.take(1 << 20).read_to_end(&mut body)?;
        if let Ok(list) = serde_json::from_slice::<Vec<serde_json::Value>>(&body) {
            for s in list {
                if let Some(n) = s.get("name").and_then(|v| v.as_str())
                    && !hosts.iter().any(|h| h == n)
                {
                    hosts.push(n.to_string());
                }
            }
        }
    }
    if hosts.is_empty() {
        hosts.push("all.api.radio-browser.info".into());
    }
    let mut last_err = BuildError::NoServer;
    for host in hosts {
        match fetch_all_pages(&host, &opts) {
            Ok(all) => return Ok(serde_json::to_vec(&all)?),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

/// The API returns at most `limit` records per request (1000 by default), so
/// page through the list. Ordering by name keeps pages stable; duplicates
/// from records changing between requests are removed later by UUID.
fn fetch_all_pages(
    host: &str,
    opts: &RequestOptions,
) -> Result<Vec<serde_json::Value>, BuildError> {
    const PAGE: usize = 10_000;
    const MAX_PAGES: usize = 50;
    let mut all = Vec::new();
    for page in 0..MAX_PAGES {
        let url = format!(
            "https://{host}/json/stations?hidebroken=true&order=name&limit={PAGE}&offset={}",
            page * PAGE
        );
        let r = http::get(&url, opts, None)?;
        let mut body = Vec::new();
        let mut reader = r.body;
        reader.read_to_end(&mut body)?;
        let items: Vec<serde_json::Value> = serde_json::from_slice(&body)?;
        let n = items.len();
        all.extend(items);
        if n < PAGE {
            break;
        }
    }
    Ok(all)
}

pub fn parse_radio_browser(json: &[u8]) -> Result<Vec<RbStation>, BuildError> {
    Ok(serde_json::from_slice(json)?)
}

#[derive(Debug, Default, Clone)]
pub struct CleanReport {
    pub input: usize,
    pub broken: usize,
    pub invalid: usize,
    pub duplicates: usize,
    /// Video streams (TV channels) – not for a radio player.
    pub video: usize,
    pub kept: usize,
}

/// Clean, validate and de-duplicate stations.
pub fn clean(raw: Vec<RbStation>) -> (Vec<Station>, CleanReport) {
    let mut report = CleanReport {
        input: raw.len(),
        ..Default::default()
    };
    let mut best: HashMap<String, Station> = HashMap::new();
    let mut seen_uuid = HashSet::new();

    for r in raw {
        if r.lastcheckok != 1 {
            report.broken += 1;
            continue;
        }
        if is_video_codec(&r.codec) {
            report.video += 1;
            continue;
        }
        let name = clean_text(&r.name);
        let url = r.url.trim().to_string();
        let resolved = r.url_resolved.trim().to_string();
        let play_url = if is_http(&url) {
            url.clone()
        } else if is_http(&resolved) {
            resolved.clone()
        } else {
            report.invalid += 1;
            continue;
        };
        if name.is_empty() || r.stationuuid.is_empty() || !seen_uuid.insert(r.stationuuid.clone()) {
            report.invalid += 1;
            continue;
        }
        let url_alt = (is_http(&resolved) && resolved != play_url).then_some(resolved.clone());
        let (countrycode, country) = country(&r.countrycode, &r.country);
        let key = address::key(if url_alt.is_some() {
            &resolved
        } else {
            &play_url
        });

        let votes = r.votes.max(0);
        let clicks = r.clickcount.max(0);
        let st = Station {
            id: 0,
            uuid: r.stationuuid,
            name,
            url: play_url,
            url_alt,
            homepage: non_empty(clean_text(&r.homepage)).filter(|u| is_http(u)),
            favicon: non_empty(clean_text(&r.favicon)).filter(|u| is_http(u)),
            tags: normalize_list(&r.tags),
            country,
            countrycode,
            state: non_empty(clean_text(&r.state)),
            language: normalize_list(&r.language),
            codec: non_empty(r.codec.trim().to_ascii_uppercase()).filter(|c| c != "UNKNOWN"),
            bitrate: u32::try_from(r.bitrate)
                .ok()
                .filter(|&b| b > 0 && b < 10_000),
            hls: r.hls == 1,
            votes,
            clicks,
            popularity: (1.0 + votes as f64).ln() + 0.5 * (1.0 + clicks as f64).ln(),
            lat: r.geo_lat.filter(|v| v.is_finite() && v.abs() <= 90.0),
            lon: r.geo_long.filter(|v| v.is_finite() && v.abs() <= 180.0),
            last_ok: r.lastcheckoktime_iso8601,
        };
        match best.get(&key) {
            Some(existing) if (existing.votes, existing.clicks) >= (st.votes, st.clicks) => {
                report.duplicates += 1;
            }
            Some(_) => {
                report.duplicates += 1;
                best.insert(key, st);
            }
            None => {
                best.insert(key, st);
            }
        }
    }

    let mut out: Vec<Station> = best.into_values().collect();
    // Stable, meaningful order: popular first, then by name.
    out.sort_by(|a, b| {
        b.popularity
            .total_cmp(&a.popularity)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.uuid.cmp(&b.uuid))
    });
    for (i, s) in out.iter_mut().enumerate() {
        s.id = i as i64 + 1;
    }
    report.kept = out.len();
    (out, report)
}

fn is_video_codec(codec: &str) -> bool {
    let c = codec.to_ascii_uppercase();
    [
        "H.264",
        "H264",
        "H.265",
        "HEVC",
        "FLV",
        "VP8",
        "VP9",
        "AV1",
        "MPEG-TS VIDEO",
    ]
    .iter()
    .any(|v| c.contains(v))
}

fn is_http(u: &str) -> bool {
    let l = u.to_ascii_lowercase();
    (l.starts_with("http://") || l.starts_with("https://"))
        && l.len() > 10
        && !l.contains(char::is_whitespace)
}

fn non_empty(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}

/// Trim, collapse whitespace and drop control characters.
fn clean_text(s: &str) -> String {
    s.split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// `"Rock, POP,rock ,  80s"` → `"rock,pop,80s"`.
fn normalize_list(s: &str) -> String {
    let mut seen = HashSet::new();
    s.split(',')
        .map(|t| clean_text(t).to_lowercase())
        .filter(|t| !t.is_empty() && t.len() <= 40 && seen.insert(t.clone()))
        .take(20)
        .collect::<Vec<_>>()
        .join(",")
}

/// Country code and name; both empty when the directory says "unknown"
/// (code `ZZ`) or "the United Nations" (`UN`), which have no name either.
fn country(code: &str, name: &str) -> (String, String) {
    let name = clean_text(name);
    let code = code.trim().to_ascii_uppercase();
    let known = code.len() == 2
        && code.bytes().all(|b| b.is_ascii_uppercase())
        && !matches!(code.as_str(), "ZZ" | "UN" | "XX" | "AA");
    (if known { code } else { String::new() }, name)
}

const SCHEMA: &str = r#"
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE stations (
    id          INTEGER PRIMARY KEY,
    uuid        TEXT NOT NULL UNIQUE,
    name        TEXT NOT NULL,
    url         TEXT NOT NULL,
    url_alt     TEXT,
    homepage    TEXT,
    favicon     TEXT,
    tags        TEXT NOT NULL,
    country     TEXT NOT NULL,
    countrycode TEXT NOT NULL,
    state       TEXT,
    language    TEXT NOT NULL,
    codec       TEXT,
    bitrate     INTEGER,
    hls         INTEGER NOT NULL,
    votes       INTEGER NOT NULL,
    clicks      INTEGER NOT NULL,
    popularity  REAL NOT NULL,
    lat         REAL,
    lon         REAL,
    last_ok     TEXT
);
CREATE VIRTUAL TABLE stations_fts USING fts5(
    name, tags, country, language,
    content='stations', content_rowid='id',
    tokenize='unicode61 remove_diacritics 2',
    prefix='2 3'
);
CREATE TABLE facets (
    kind  TEXT NOT NULL,   -- 'country' | 'tag' | 'language' | 'codec'
    value TEXT NOT NULL,
    label TEXT NOT NULL,
    count INTEGER NOT NULL,
    PRIMARY KEY (kind, value)
) WITHOUT ROWID;
"#;

pub struct BuildInfo {
    pub generated_at: String,
    pub stations: usize,
}

/// Write a fresh database file (an existing file at `path` is replaced).
pub fn write_db(
    path: &Path,
    stations: &[Station],
    source_note: &str,
) -> Result<BuildInfo, BuildError> {
    write_db_with_min(path, stations, source_note, MIN_STATIONS)
}

pub fn write_db_with_min(
    path: &Path,
    stations: &[Station],
    source_note: &str,
    min_stations: usize,
) -> Result<BuildInfo, BuildError> {
    if stations.len() < min_stations {
        return Err(BuildError::TooFew(stations.len()));
    }
    let tmp = path.with_extension("pyra.tmp");
    let _ = std::fs::remove_file(&tmp);
    let generated_at = now_rfc3339();
    {
        let mut db = Connection::open(&tmp)?;
        db.execute_batch(
            "PRAGMA page_size = 4096; PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF; PRAGMA temp_store = MEMORY;",
        )?;
        db.execute_batch(SCHEMA)?;
        let tx = db.transaction()?;
        {
            let mut ins = tx.prepare(
                "INSERT INTO stations (id, uuid, name, url, url_alt, homepage, favicon, tags, country, countrycode,
                 state, language, codec, bitrate, hls, votes, clicks, popularity, lat, lon, last_ok)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21)",
            )?;
            for s in stations {
                ins.execute(params![
                    s.id,
                    s.uuid,
                    s.name,
                    s.url,
                    s.url_alt,
                    s.homepage,
                    s.favicon,
                    s.tags,
                    s.country,
                    s.countrycode,
                    s.state,
                    s.language,
                    s.codec,
                    s.bitrate,
                    s.hls,
                    s.votes,
                    s.clicks,
                    s.popularity,
                    s.lat,
                    s.lon,
                    s.last_ok
                ])?;
            }
            let mut meta = tx.prepare("INSERT INTO meta (key, value) VALUES (?1, ?2)")?;
            meta.execute(params!["format", FORMAT_VERSION.to_string()])?;
            meta.execute(params!["generated_at", generated_at])?;
            meta.execute(params!["stations", stations.len().to_string()])?;
            meta.execute(params!["source", "Radio-Browser.info (public domain data)"])?;
            meta.execute(params!["source_note", source_note])?;

            let mut fac = tx.prepare(
                "INSERT INTO facets (kind, value, label, count) VALUES (?1, ?2, ?3, ?4)",
            )?;
            for (kind, map) in facets(stations) {
                for (value, (label, count)) in map {
                    fac.execute(params![kind, value, label, count])?;
                }
            }
        }
        tx.commit()?;
        db.execute_batch(
            "INSERT INTO stations_fts(stations_fts) VALUES ('rebuild');
             INSERT INTO stations_fts(stations_fts) VALUES ('optimize');
             CREATE INDEX idx_country ON stations (countrycode, popularity DESC);
             CREATE INDEX idx_popularity ON stations (popularity DESC);
             ANALYZE;",
        )?;
        db.execute_batch("VACUUM;")?;
    }
    std::fs::rename(&tmp, path)?;
    Ok(BuildInfo {
        generated_at,
        stations: stations.len(),
    })
}

type FacetMap = BTreeMap<String, (String, i64)>;

/// Counts for browsing. Tags and languages need at least 3 stations to
/// appear, which filters out the long tail of typos.
fn facets(stations: &[Station]) -> Vec<(&'static str, FacetMap)> {
    let mut country = FacetMap::new();
    let mut tag = FacetMap::new();
    let mut language = FacetMap::new();
    let mut codec = FacetMap::new();
    for s in stations {
        // one without a name would be an empty line in the list
        if !s.countrycode.is_empty() && !s.country.is_empty() {
            let e = country
                .entry(s.countrycode.clone())
                .or_insert((s.country.clone(), 0));
            e.1 += 1;
        }
        for t in s.tags.split(',').filter(|t| !t.is_empty()) {
            tag.entry(t.to_string()).or_insert((t.to_string(), 0)).1 += 1;
        }
        for l in s.language.split(',').filter(|l| !l.is_empty()) {
            language
                .entry(l.to_string())
                .or_insert((l.to_string(), 0))
                .1 += 1;
        }
        if let Some(c) = &s.codec {
            codec.entry(c.clone()).or_insert((c.clone(), 0)).1 += 1;
        }
    }
    tag.retain(|_, (_, n)| *n >= 3);
    language.retain(|_, (_, n)| *n >= 3);
    vec![
        ("country", country),
        ("tag", tag),
        ("language", language),
        ("codec", codec),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rb(uuid: &str, name: &str, url: &str, votes: i64) -> RbStation {
        RbStation {
            stationuuid: uuid.into(),
            name: name.into(),
            url: url.into(),
            lastcheckok: 1,
            votes,
            tags: "Rock, POP,rock ,  80s".into(),
            countrycode: "pl".into(),
            ..Default::default()
        }
    }

    #[test]
    fn cleans_and_dedupes() {
        let raw = vec![
            rb("a", "\tRadio  One ", "https://s.example/live", 5),
            rb(
                "b",
                "Radio One (dup)",
                "https://S.example/live/?ref=radiobrowser",
                50,
            ),
            rb("c", "", "https://x.example/", 1),
            rb("d", "Broken", "https://y.example/", 1),
            rb("e", "No URL", "ftp://z.example/", 1),
        ];
        let mut raw = raw;
        raw[3].lastcheckok = 0;
        let (out, rep) = clean(raw);
        assert_eq!(
            (rep.broken, rep.invalid, rep.duplicates, rep.kept),
            (1, 2, 1, 1)
        );
        assert_eq!(out[0].uuid, "b", "keeps the more popular duplicate");
        assert_eq!(out[0].tags, "rock,pop,80s");
        assert_eq!(out[0].countrycode, "PL");
        assert_eq!(clean_text("\tRadio  One "), "Radio One");
    }

    #[test]
    fn stations_without_a_country() {
        let mut raw = vec![
            rb("a", "A", "https://a.example/", 1),
            rb("b", "B", "https://b.example/", 1),
            rb("c", "C", "https://c.example/", 1),
            rb("d", "D", "https://d.example/", 1),
        ];
        for (r, (code, name)) in
            raw.iter_mut()
                .zip([("ZZ", ""), ("UN", ""), (" pl ", "Poland"), ("", "")])
        {
            r.countrycode = code.into();
            r.country = name.into();
        }
        let (out, _) = clean(raw);
        let mut codes: Vec<_> = out.iter().map(|s| s.countrycode.as_str()).collect();
        codes.sort();
        assert_eq!(codes, ["", "", "", "PL"]);
        let countries = &facets(&out)[0].1;
        assert_eq!(countries.len(), 1);
        assert_eq!(countries["PL"], ("Poland".to_string(), 1));
    }

    #[test]
    fn dedupe_keys() {
        assert_eq!(
            address::key("https://A.example:8000/x/?utm_source=a&b=1"),
            "a.example:8000/x?b=1"
        );
        assert_eq!(
            address::key("http://a.example/x"),
            address::key("https://a.example/x/")
        );
    }
}
