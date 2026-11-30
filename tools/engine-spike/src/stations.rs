//! Building a station test list from an old RadioSure installation.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Station {
    pub title: String,
    pub url: String,
    pub origin: String,
}

pub fn make_list(
    rsxml: Option<&Path>,
    rsd: Option<&Path>,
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

    if let Some(p) = rsd {
        let text = String::from_utf8_lossy(
            &fs::read(p).with_context(|| format!("reading {}", p.display()))?,
        )
        .into_owned();
        let all: Vec<Station> = text.lines().skip(1).filter_map(parse_rsd_line).collect();
        let picked = sample_indices(all.len(), sample, seed);
        let before = list.len();
        for i in picked {
            let st = all[i].clone();
            if seen.insert(st.url.clone()) {
                list.push(st);
            }
        }
        println!(
            "{} stations sampled from {} in the database",
            list.len() - before,
            all.len()
        );
    }

    let mut tsv = String::new();
    for s in &list {
        tsv.push_str(&format!("{}\t{}\t{}\n", clean(&s.title), s.url, s.origin));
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
            (!url.is_empty()).then_some(Station { title, url, origin })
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
            });
        }
        pos = after;
    }
    out
}

/// `.rsd` line: title, web page, genre, country, language, source[, source...]
fn parse_rsd_line(line: &str) -> Option<Station> {
    let f: Vec<&str> = line.split('\t').collect();
    if f.len() < 6 {
        return None;
    }
    let url = f[5..]
        .iter()
        .map(|s| s.trim())
        .find(|s| s.contains("://"))?;
    Some(Station {
        title: f[0].trim().to_string(),
        url: url.to_string(),
        origin: format!("db:{}", f[3].trim()),
    })
}

/// Deterministic sample of `n` distinct indices (xorshift; no rand crate).
fn sample_indices(len: usize, n: usize, seed: u64) -> Vec<usize> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut chosen = HashSet::new();
    let mut out = Vec::new();
    let target = n.min(len);
    while out.len() < target {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let i = (state % len as u64) as usize;
        if chosen.insert(i) {
            out.push(i);
        }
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
