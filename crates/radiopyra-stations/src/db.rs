//! App side: read-only access and search over `fresh.pyra`.

use std::collections::HashSet;
use std::path::Path;

use rusqlite::{Connection, OpenFlags, Row, params_from_iter, types::Value};

use crate::model::Station;
use crate::{FORMAT_VERSION, address};

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("unsupported database format {found} (this app reads {expected})")]
    Format { found: String, expected: u32 },
}

pub struct StationDb {
    conn: Connection,
}

#[derive(Debug, Clone, Default)]
pub struct SearchQuery {
    /// Free text: every word must match the start of a word in the name,
    /// tags, country or language. Diacritics are ignored ("zurich" finds "Zürich").
    pub text: String,
    /// ISO country code, e.g. "PL".
    pub country: Option<String>,
    pub tag: Option<String>,
    pub language: Option<String>,
    pub codec: Option<String>,
    pub limit: usize,
    pub offset: usize,
    /// Order of the results (best match first by default).
    pub sort: Sort,
    pub descending: bool,
}

/// Column the results are ordered by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Relevance,
    Name,
    Country,
    Tags,
    Language,
}

impl Sort {
    /// ORDER BY clause for a column sort; empty values always go last.
    fn order_by(self, descending: bool) -> Option<String> {
        let col = match self {
            Sort::Relevance => return None,
            Sort::Name => "s.name",
            Sort::Country => "s.country",
            Sort::Tags => "s.tags",
            Sort::Language => "s.language",
        };
        let dir = if descending { "DESC" } else { "ASC" };
        Some(format!(
            "({col} = '') ASC, {col} COLLATE NOCASE {dir}, s.popularity DESC"
        ))
    }
}

#[derive(Debug, Clone)]
pub struct Facet {
    pub value: String,
    pub label: String,
    pub count: i64,
}

#[derive(Debug, Clone, Copy)]
pub enum FacetKind {
    Country,
    Tag,
    Language,
    Codec,
}

impl FacetKind {
    fn as_str(self) -> &'static str {
        match self {
            FacetKind::Country => "country",
            FacetKind::Tag => "tag",
            FacetKind::Language => "language",
            FacetKind::Codec => "codec",
        }
    }
}

const COLUMNS: &str = "s.id, s.uuid, s.name, s.url, s.url_alt, s.homepage, s.favicon, s.tags, s.country, \
    s.countrycode, s.state, s.language, s.codec, s.bitrate, s.hls, s.votes, s.clicks, s.popularity, s.lat, s.lon, s.last_ok";

fn row_to_station(r: &Row<'_>) -> rusqlite::Result<Station> {
    Ok(Station {
        id: r.get(0)?,
        uuid: r.get(1)?,
        name: r.get(2)?,
        url: r.get(3)?,
        url_alt: r.get(4)?,
        homepage: r.get(5)?,
        favicon: r.get(6)?,
        tags: r.get(7)?,
        country: r.get(8)?,
        countrycode: r.get(9)?,
        state: r.get(10)?,
        language: r.get(11)?,
        codec: r.get(12)?,
        bitrate: r.get(13)?,
        hls: r.get(14)?,
        votes: r.get(15)?,
        clicks: r.get(16)?,
        popularity: r.get(17)?,
        lat: r.get(18)?,
        lon: r.get(19)?,
        last_ok: r.get(20)?,
    })
}

/// Turn user input into a safe FTS5 query: each word becomes a quoted prefix
/// term, all words must match. Returns `None` if nothing searchable remains.
pub fn fts_query(text: &str) -> Option<String> {
    let terms: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(8)
        .map(|w| format!("\"{}\"*", w.to_lowercase()))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

impl StationDb {
    /// Open read-only and check the format version.
    pub fn open(path: &Path) -> Result<Self, DbError> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        let db = StationDb { conn };
        let found = db.meta("format")?.unwrap_or_default();
        if found != FORMAT_VERSION.to_string() {
            return Err(DbError::Format {
                found,
                expected: FORMAT_VERSION,
            });
        }
        Ok(db)
    }

    pub fn meta(&self, key: &str) -> Result<Option<String>, DbError> {
        let mut st = self
            .conn
            .prepare_cached("SELECT value FROM meta WHERE key = ?1")?;
        let mut rows = st.query([key])?;
        Ok(match rows.next()? {
            Some(r) => Some(r.get(0)?),
            None => None,
        })
    }

    /// Version identifier of this database (its build time).
    pub fn version(&self) -> Result<String, DbError> {
        Ok(self.meta("generated_at")?.unwrap_or_default())
    }

    fn where_clause(q: &SearchQuery, args: &mut Vec<Value>) -> (bool, String) {
        let mut conds = Vec::new();
        let fts = fts_query(&q.text);
        if let Some(f) = &fts {
            conds.push("stations_fts MATCH ?".to_string());
            args.push(Value::Text(f.clone()));
        }
        if let Some(c) = q.country.as_deref().filter(|c| !c.is_empty()) {
            conds.push("s.countrycode = ?".into());
            args.push(Value::Text(c.to_ascii_uppercase()));
        }
        if let Some(t) = q.tag.as_deref().filter(|t| !t.is_empty()) {
            conds.push("(',' || s.tags || ',') LIKE ?".into());
            args.push(Value::Text(format!("%,{},%", t.to_lowercase())));
        }
        if let Some(l) = q.language.as_deref().filter(|l| !l.is_empty()) {
            conds.push("(',' || s.language || ',') LIKE ?".into());
            args.push(Value::Text(format!("%,{},%", l.to_lowercase())));
        }
        if let Some(c) = q.codec.as_deref().filter(|c| !c.is_empty()) {
            conds.push("s.codec = ?".into());
            args.push(Value::Text(c.to_ascii_uppercase()));
        }
        let w = if conds.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conds.join(" AND "))
        };
        (fts.is_some(), w)
    }

    /// `SELECT {select}` over the matches of `q`, in display order.
    fn ordered_sql(q: &SearchQuery, select: &str, has_text: bool, w: &str) -> String {
        const FTS_JOIN: &str = "stations_fts JOIN stations s ON s.id = stations_fts.rowid";
        if let Some(order) = q.sort.order_by(q.descending) {
            let from = if has_text { FTS_JOIN } else { "stations s" };
            format!("SELECT {select} FROM {from} {w} ORDER BY {order}")
        } else if has_text {
            // bm25 is negative (lower = better); popular stations get a boost.
            format!(
                "SELECT {select} FROM {FTS_JOIN} {w}
                 ORDER BY bm25(stations_fts, 10.0, 4.0, 2.0, 1.0) - s.popularity * 0.3"
            )
        } else {
            format!("SELECT {select} FROM stations s {w} ORDER BY s.popularity DESC")
        }
    }

    pub fn search(&self, q: &SearchQuery) -> Result<Vec<Station>, DbError> {
        let mut args = Vec::new();
        let (has_text, w) = Self::where_clause(q, &mut args);
        let limit = if q.limit == 0 { 100 } else { q.limit.min(5000) };
        let sql = format!(
            "{} LIMIT {limit} OFFSET {}",
            Self::ordered_sql(q, COLUMNS, has_text, &w),
            q.offset
        );
        let mut st = self.conn.prepare_cached(&sql)?;
        let rows = st.query_map(params_from_iter(args), row_to_station)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Ids of all matches of `q` in display order (`limit`/`offset` are
    /// ignored). With [`by_ids`](Self::by_ids) any page is then a quick
    /// lookup, however far down the list.
    pub fn ids(&self, q: &SearchQuery) -> Result<Vec<i64>, DbError> {
        let mut args = Vec::new();
        let (has_text, w) = Self::where_clause(q, &mut args);
        let sql = Self::ordered_sql(q, "s.id", has_text, &w);
        let mut st = self.conn.prepare_cached(&sql)?;
        let rows = st.query_map(params_from_iter(args), |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Stations with these ids, in the same order (missing ones skipped).
    pub fn by_ids(&self, ids: &[i64]) -> Result<Vec<Station>, DbError> {
        let mut found = std::collections::HashMap::with_capacity(ids.len());
        for chunk in ids.chunks(500) {
            let marks = vec!["?"; chunk.len()].join(",");
            let mut st = self.conn.prepare(&format!(
                "SELECT {COLUMNS} FROM stations s WHERE s.id IN ({marks})"
            ))?;
            for r in st.query_map(params_from_iter(chunk.iter()), row_to_station)? {
                let r = r?;
                found.insert(r.id, r);
            }
        }
        Ok(ids.iter().filter_map(|id| found.remove(id)).collect())
    }

    /// The database file, for opening another connection (e.g. on a
    /// search thread).
    pub fn path(&self) -> Option<std::path::PathBuf> {
        self.conn
            .path()
            .filter(|p| !p.is_empty())
            .map(std::path::PathBuf::from)
    }

    pub fn count(&self, q: &SearchQuery) -> Result<i64, DbError> {
        let mut args = Vec::new();
        let (has_text, w) = Self::where_clause(q, &mut args);
        let sql = if has_text {
            format!(
                "SELECT COUNT(*) FROM stations_fts JOIN stations s ON s.id = stations_fts.rowid {w}"
            )
        } else {
            format!("SELECT COUNT(*) FROM stations s {w}")
        };
        let mut st = self.conn.prepare_cached(&sql)?;
        Ok(st.query_row(params_from_iter(args), |r| r.get(0))?)
    }

    pub fn by_uuid(&self, uuid: &str) -> Result<Option<Station>, DbError> {
        let mut st = self.conn.prepare_cached(&format!(
            "SELECT {COLUMNS} FROM stations s WHERE s.uuid = ?1"
        ))?;
        let mut rows = st.query_map([uuid], row_to_station)?;
        Ok(rows.next().transpose()?)
    }

    /// Stations whose address (`url` or `url_alt`) is one of `urls`.
    pub fn by_urls(&self, urls: &[String]) -> Result<Vec<Station>, DbError> {
        let mut out = Vec::new();
        for chunk in urls.chunks(400) {
            let marks = vec!["?"; chunk.len()].join(",");
            let mut st = self.conn.prepare(&format!(
                "SELECT {COLUMNS} FROM stations s WHERE s.url IN ({marks}) OR s.url_alt IN ({marks})"
            ))?;
            let args = chunk.iter().chain(chunk.iter());
            let rows = st.query_map(params_from_iter(args), row_to_station)?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }

    /// Stations with one of the addresses `urls`, in whatever way each is
    /// written (see [`address::key`]). Goes once over the whole table.
    pub fn by_streams(&self, urls: &[String]) -> Result<Vec<Station>, DbError> {
        if urls.is_empty() {
            return Ok(Vec::new());
        }
        let tails: HashSet<String> = urls.iter().map(|u| address::tail(u)).collect();
        let keys: HashSet<String> = urls.iter().map(|u| address::key(u)).collect();
        let same =
            |url: &str| tails.contains(&address::tail(url)) && keys.contains(&address::key(url));
        let mut ids: Vec<i64> = Vec::new();
        let mut st = self.conn.prepare("SELECT id, url, url_alt FROM stations")?;
        let mut rows = st.query([])?;
        while let Some(r) = rows.next()? {
            let alt = r.get_ref(2)?.as_str_or_null().unwrap_or_default();
            if r.get_ref(1)?.as_str().is_ok_and(same) || alt.is_some_and(same) {
                ids.push(r.get(0)?);
            }
        }
        self.by_ids(&ids)
    }

    /// Values for browsing (countries, tags, ...), most common first.
    pub fn facets(&self, kind: FacetKind, limit: usize) -> Result<Vec<Facet>, DbError> {
        let mut st = self.conn.prepare_cached(
            "SELECT value, label, count FROM facets WHERE kind = ?1 ORDER BY count DESC, label LIMIT ?2",
        )?;
        let rows = st.query_map(rusqlite::params![kind.as_str(), limit as i64], |r| {
            Ok(Facet {
                value: r.get(0)?,
                label: r.get(1)?,
                count: r.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Quick structural check, used before installing a downloaded database.
    pub fn quick_check(&self) -> Result<bool, DbError> {
        let r: String = self
            .conn
            .query_row("PRAGMA quick_check", [], |r| r.get(0))?;
        Ok(r == "ok")
    }

    /// `n` stations in a fixed pseudo-random order (the same `seed` gives
    /// the same stations), for batch tests.
    pub fn sample(&self, n: usize, seed: u64) -> Result<Vec<Station>, DbError> {
        let mut st = self.conn.prepare(&format!(
            "SELECT {COLUMNS} FROM stations s
             ORDER BY ((s.id + ?1) * 2654435761) % 4294967291 LIMIT ?2"
        ))?;
        let rows = st.query_map(
            rusqlite::params![(seed % 1_000_003) as i64, n as i64],
            row_to_station,
        )?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn station_count(&self) -> Result<i64, DbError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM stations", [], |r| r.get(0))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fts_query_is_safe() {
        assert_eq!(fts_query("Raute Musik").unwrap(), "\"raute\"* \"musik\"*");
        assert_eq!(
            fts_query("rock\" OR 1=1 --").unwrap(),
            "\"rock\"* \"or\"* \"1\"* \"1\"*"
        );
        assert_eq!(fts_query("  -- "), None);
        assert_eq!(fts_query("Zürich").unwrap(), "\"zürich\"*");
    }
}
