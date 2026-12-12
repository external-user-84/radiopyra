//! Building a station test list: random stations from our Radio-Browser
//! database (`fresh.pyra`), optionally plus history and favourites from a
//! user's own `RadioSure.xml`.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Station {
    pub title: String,
    pub url: String,
    pub origin: String,
    /// Fallback URL, tried when `url` fails (as the app does).
    pub alt: Option<String>,
}

pub fn make_list(
    rsxml: Option<&Path>,
    db: Option<&Path>,
    sample: usize,
    seed: u64,
    out: &Path,
) -> Result<()> {
    let mut list: Vec<Station> = Vec::new();
    let mut seen = HashSet::new();

    if let Some(p) = rsxml {
        let text = String::from_utf8_lossy(
            &fs::read(p).with_context(|| format!("reading {}", p.display()))?,
        )
        .into_owned();
        for st in from_radiosure_xml(&text) {
            if seen.insert(st.url.clone()) {
                list.push(st);
            }
        }
        println!("{} stations from history/favourites", list.len());
    }

    if let Some(p) = db {
        let db = radiopyra_stations::db::StationDb::open(p)
            .with_context(|| format!("opening {}", p.display()))?;
        let total = db.station_count()?;
        let before = list.len();
        for st in db.sample(sample, seed)? {
            if seen.insert(st.url.clone()) {
                list.push(Station {
                    title: st.name,
                    url: st.url,
                    origin: format!("db:{}", st.countrycode),
                    alt: st.url_alt,
                });
            }
        }
        println!(
            "{} stations sampled from {total} in the database",
            list.len() - before
        );
    }

    let mut tsv = String::new();
    for s in &list {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            clean(&s.title),
            s.url,
            s.origin,
            s.alt.as_deref().unwrap_or("")
        ));
    }
    fs::write(out, tsv)?;
    println!("wrote {} stations to {}", list.len(), out.display());
    Ok(())
}

pub fn read_list(path: &Path) -> Result<Vec<Station>> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.split('\t');
            let title = f.next()?.to_string();
            let url = f.next()?.trim().to_string();
            let origin = f.next().unwrap_or("list").to_string();
            let alt = f
                .next()
                .map(|a| a.trim().to_string())
                .filter(|a| !a.is_empty());
            (!url.is_empty()).then_some(Station {
                title,
                url,
                origin,
                alt,
            })
        })
        .collect())
}

/// Extract `<Source>`/`<Title>` pairs from `RadioSure.xml`, labelling each with
/// the section it came from.
fn from_radiosure_xml(text: &str) -> Vec<Station> {
    let fav_start = text.find("<Favorites>");
    let hist_start = text.find("<History>");
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(i) = text[pos..].find("<Source>") {
        let s = pos + i + "<Source>".len();
        let Some(e) = text[s..].find("</Source>") else {
            break;
        };
        let url = xml_unescape(text[s..s + e].trim());
        let after = s + e;
        let title = text[after..]
            .find("<Title>")
            .and_then(|t| {
                let ts = after + t + "<Title>".len();
                text[ts..]
                    .find("</Title>")
                    .map(|te| xml_unescape(text[ts..ts + te].trim()))
            })
            .unwrap_or_default();
        let origin = match (fav_start, hist_start) {
            (Some(f), _) if s > f => "favourite",
            (_, Some(h)) if s > h => "history",
            _ => "last-played",
        };
        if url.contains("://") {
            out.push(Station {
                title,
                url,
                origin: origin.into(),
                alt: None,
            });
        }
        pos = after;
    }
    out
}

fn xml_unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn clean(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}
