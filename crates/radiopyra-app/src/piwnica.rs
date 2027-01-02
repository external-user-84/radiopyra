//! `piwnica.pyra` – the user's own data (the cellar where potatoes are kept):
//! favourites, recently played stations, search history, own stations and
//! settings. Never touched by station database updates (decision D4).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use radiopyra_net::text::unescape;
use radiopyra_stations::address;
use radiopyra_stations::db::StationDb;
use radiopyra_stations::model::Station;
use rusqlite::{Connection, OptionalExtension, Row, params};

pub const FILE: &str = "piwnica.pyra";
const SCHEMA_VERSION: i32 = 4;
/// Songs kept in "Historia utworów" (spec F3.2).
pub const MAX_SONGS: i64 = 1000;
const MAX_HISTORY: i64 = 50;
const MAX_SEARCHES: i64 = 20;
const MAX_BACKUPS: usize = 5;
/// A favourite that played this recently broadcasts, whatever the station
/// database says.
const HEARD_COUNTS: i64 = 30 * 24 * 3600;

#[derive(Debug, thiserror::Error)]
pub enum PiwnicaError {
    #[error("database: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
}

pub struct Piwnica {
    conn: Connection,
}

const STATION_COLS: &str = "uuid, name, url, url_alt, homepage, favicon, tags, country, countrycode, language, codec, bitrate";

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn row_station(r: &Row<'_>) -> rusqlite::Result<Station> {
    Ok(Station {
        uuid: r.get::<_, Option<String>>(0)?.unwrap_or_default(),
        name: r.get(1)?,
        url: r.get(2)?,
        url_alt: r.get(3)?,
        homepage: r.get(4)?,
        favicon: r.get(5)?,
        tags: r.get::<_, Option<String>>(6)?.unwrap_or_default(),
        country: r.get::<_, Option<String>>(7)?.unwrap_or_default(),
        countrycode: r.get::<_, Option<String>>(8)?.unwrap_or_default(),
        language: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
        codec: r.get(10)?,
        bitrate: r.get(11)?,
        ..Default::default()
    })
}

impl Piwnica {
    /// Open (or create) the file, back it up and migrate the schema.
    pub fn open(path: &Path) -> Result<Self, PiwnicaError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        if path.exists() {
            backup(path)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
        let version: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version < 1 {
            conn.execute_batch(&format!(
                "CREATE TABLE IF NOT EXISTS favorites (
                    id INTEGER PRIMARY KEY, {cols_def}, position INTEGER NOT NULL, added INTEGER NOT NULL,
                    UNIQUE (url));
                 CREATE TABLE IF NOT EXISTS history (
                    id INTEGER PRIMARY KEY, {cols_def}, played_at INTEGER NOT NULL, UNIQUE (url));
                 CREATE TABLE IF NOT EXISTS own_stations (
                    id INTEGER PRIMARY KEY, {cols_def}, description TEXT, extra_urls TEXT, UNIQUE (url));
                 CREATE TABLE IF NOT EXISTS searches (text TEXT PRIMARY KEY, used_at INTEGER NOT NULL);
                 CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
                 PRAGMA user_version = 1;",
                cols_def = "uuid TEXT, name TEXT NOT NULL, url TEXT NOT NULL, url_alt TEXT, homepage TEXT, \
                            favicon TEXT, tags TEXT, country TEXT, countrycode TEXT, language TEXT, codec TEXT, bitrate INTEGER"
            ))?;
        }
        if version < 2 {
            // v2: favourite groups ('' = no group)
            conn.execute_batch(
                "ALTER TABLE favorites ADD COLUMN grp TEXT NOT NULL DEFAULT '';
                 PRAGMA user_version = 2;",
            )?;
        }
        if version < 3 {
            // v3: song history (title as heard, station name)
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS songs (
                    id INTEGER PRIMARY KEY, played_at INTEGER NOT NULL,
                    title TEXT NOT NULL, station TEXT NOT NULL);
                 PRAGMA user_version = 3;",
            )?;
        }
        if version < 4 {
            // v4: when a favourite was last heard to play (Unix seconds)
            conn.execute_batch(&format!(
                "ALTER TABLE favorites ADD COLUMN heard_at INTEGER NOT NULL DEFAULT 0;
                 PRAGMA user_version = {SCHEMA_VERSION};"
            ))?;
        }
        Ok(Self { conn })
    }

    fn insert_station(
        &self,
        table: &str,
        s: &Station,
        extra_cols: &str,
        extra: &[&dyn rusqlite::ToSql],
    ) -> rusqlite::Result<()> {
        let n_extra = extra.len();
        let placeholders: Vec<String> = (1..=12 + n_extra).map(|i| format!("?{i}")).collect();
        let sql = format!(
            "INSERT OR REPLACE INTO {table} ({STATION_COLS}{extra_cols}) VALUES ({})",
            placeholders.join(",")
        );
        let base: [&dyn rusqlite::ToSql; 12] = [
            &s.uuid,
            &s.name,
            &s.url,
            &s.url_alt,
            &s.homepage,
            &s.favicon,
            &s.tags,
            &s.country,
            &s.countrycode,
            &s.language,
            &s.codec,
            &s.bitrate,
        ];
        let all: Vec<&dyn rusqlite::ToSql> =
            base.iter().copied().chain(extra.iter().copied()).collect();
        self.conn.execute(&sql, all.as_slice())?;
        Ok(())
    }

    // ------------------------------------------------------------ favourites

    /// Favourites without a group first, then the groups alphabetically.
    pub fn favorites(&self) -> Result<Vec<Station>, PiwnicaError> {
        Ok(self
            .favorites_grouped()?
            .into_iter()
            .map(|(_, s)| s)
            .collect())
    }

    /// Favourites with their group name ('' = none), in menu order.
    pub fn favorites_grouped(&self) -> Result<Vec<(String, Station)>, PiwnicaError> {
        let alphabetical = self.get_bool("sort_favorites", true);
        let order = if alphabetical {
            "name COLLATE NOCASE"
        } else {
            "position"
        };
        let mut st = self.conn.prepare(&format!(
            "SELECT {STATION_COLS}, grp FROM favorites ORDER BY grp <> '', grp COLLATE NOCASE, {order}"
        ))?;
        let rows = st.query_map([], |r| Ok((r.get::<_, String>(12)?, row_station(r)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Move a favourite one place up (`up`) or down within its group. With
    /// alphabetical sorting on, the order shown so far becomes the manual
    /// order and sorting is switched off. Returns whether it moved.
    pub fn move_favorite(&self, url: &str, up: bool) -> Result<bool, PiwnicaError> {
        let list = self.favorites_grouped()?;
        if self.get_bool("sort_favorites", true) {
            for (i, (_, f)) in list.iter().enumerate() {
                self.conn.execute(
                    "UPDATE favorites SET position = ?2 WHERE url = ?1",
                    params![f.url, i as i64 + 1],
                )?;
            }
            self.set("sort_favorites", "0")?;
        }
        let list = self.favorites_grouped()?;
        let Some(i) = list.iter().position(|(_, f)| f.url == url) else {
            return Ok(false);
        };
        let j = if up { i.checked_sub(1) } else { Some(i + 1) };
        let Some(j) = j.filter(|j| list.get(*j).is_some_and(|(g, _)| *g == list[i].0)) else {
            return Ok(false);
        };
        let pos = |u: &str| -> rusqlite::Result<i64> {
            self.conn
                .query_row("SELECT position FROM favorites WHERE url = ?1", [u], |r| {
                    r.get(0)
                })
        };
        let (a, b) = (pos(&list[i].1.url)?, pos(&list[j].1.url)?);
        self.conn.execute(
            "UPDATE favorites SET position = ?2 WHERE url = ?1",
            params![list[i].1.url, b],
        )?;
        self.conn.execute(
            "UPDATE favorites SET position = ?2 WHERE url = ?1",
            params![list[j].1.url, a],
        )?;
        Ok(true)
    }

    /// Move a favourite into a group ('' = out of any group).
    pub fn set_favorite_group(&self, url: &str, group: &str) -> Result<(), PiwnicaError> {
        self.conn.execute(
            "UPDATE favorites SET grp = ?2 WHERE url = ?1",
            params![url, group.trim()],
        )?;
        Ok(())
    }

    pub fn is_favorite(&self, url: &str) -> bool {
        self.conn
            .query_row("SELECT 1 FROM favorites WHERE url = ?1", [url], |_| Ok(()))
            .optional()
            .ok()
            .flatten()
            .is_some()
    }

    pub fn add_favorite(&self, s: &Station) -> Result<(), PiwnicaError> {
        if self.is_favorite(&s.url) {
            return Ok(());
        }
        let pos: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(position), 0) + 1 FROM favorites",
            [],
            |r| r.get(0),
        )?;
        self.insert_station("favorites", s, ", position, added", &[&pos, &now()])?;
        Ok(())
    }

    pub fn remove_favorite(&self, url: &str) -> Result<(), PiwnicaError> {
        self.conn
            .execute("DELETE FROM favorites WHERE url = ?1", [url])?;
        Ok(())
    }

    /// A favourite has just played: it broadcasts. Returns whether `url`
    /// is a favourite.
    pub fn favorite_heard(&self, url: &str) -> Result<bool, PiwnicaError> {
        let n = self.conn.execute(
            "UPDATE favorites SET heard_at = ?2 WHERE url = ?1",
            params![url, now()],
        )?;
        Ok(n > 0)
    }

    /// Addresses of favourites that are not in the station database, so they
    /// may have stopped broadcasting. Not among them: the user's own
    /// stations, which never were there, and those heard not long ago.
    pub fn gone_favorites(&self, db: &StationDb) -> Result<HashSet<String>, PiwnicaError> {
        let mut st = self.conn.prepare(
            "SELECT url, uuid FROM favorites
             WHERE heard_at < ?1 AND url NOT IN (SELECT url FROM own_stations)",
        )?;
        let rows = st.query_map([now() - HEARD_COUNTS], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?.unwrap_or_default(),
            ))
        })?;
        let mut gone = HashSet::new();
        for row in rows {
            let (url, uuid) = row?;
            if !in_database(db, &uuid) {
                gone.insert(url);
            }
        }
        Ok(gone)
    }

    pub fn clear_favorites(&self) -> Result<(), PiwnicaError> {
        self.conn.execute("DELETE FROM favorites", [])?;
        Ok(())
    }

    // ------------------------------------------------------------ history

    pub fn push_history(&self, s: &Station) -> Result<(), PiwnicaError> {
        self.insert_station("history", s, ", played_at", &[&now()])?;
        self.conn.execute(
            "DELETE FROM history WHERE id NOT IN (SELECT id FROM history ORDER BY played_at DESC, id DESC LIMIT ?1)",
            [MAX_HISTORY],
        )?;
        Ok(())
    }

    /// When each history entry was played last (Unix seconds), in the
    /// order of [`history`](Self::history).
    pub fn history_times(&self) -> Result<Vec<i64>, PiwnicaError> {
        let mut st = self
            .conn
            .prepare("SELECT played_at FROM history ORDER BY played_at DESC, id DESC")?;
        let rows = st.query_map([], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Remember a song; the oldest beyond [`MAX_SONGS`] are dropped.
    pub fn push_song(
        &self,
        played_at: i64,
        title: &str,
        station: &str,
    ) -> Result<(), PiwnicaError> {
        self.conn.execute(
            "INSERT INTO songs (played_at, title, station) VALUES (?1, ?2, ?3)",
            params![played_at, title, station],
        )?;
        self.conn.execute(
            "DELETE FROM songs WHERE id NOT IN (SELECT id FROM songs ORDER BY id DESC LIMIT ?1)",
            [MAX_SONGS],
        )?;
        Ok(())
    }

    /// (played at, title, station), oldest first.
    pub fn songs(&self) -> Result<Vec<(i64, String, String)>, PiwnicaError> {
        let mut st = self.conn.prepare(
            "SELECT played_at, title, station FROM (SELECT * FROM songs ORDER BY id DESC LIMIT ?1) ORDER BY id",
        )?;
        let rows = st.query_map([MAX_SONGS], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn clear_songs(&self) -> Result<(), PiwnicaError> {
        self.conn.execute("DELETE FROM songs", [])?;
        Ok(())
    }

    pub fn clear_history(&self) -> Result<(), PiwnicaError> {
        self.conn.execute("DELETE FROM history", [])?;
        Ok(())
    }

    pub fn history(&self) -> Result<Vec<Station>, PiwnicaError> {
        let mut st = self.conn.prepare(&format!(
            "SELECT {STATION_COLS} FROM history ORDER BY played_at DESC, id DESC"
        ))?;
        let rows = st.query_map([], row_station)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    // ------------------------------------------------------------ searches

    pub fn add_search(&self, text: &str) -> Result<(), PiwnicaError> {
        let t = text.trim();
        if t.is_empty() {
            return Ok(());
        }
        self.conn.execute(
            "INSERT OR REPLACE INTO searches (text, used_at) VALUES (?1, ?2)",
            params![t, now()],
        )?;
        self.conn.execute(
            "DELETE FROM searches WHERE text NOT IN (SELECT text FROM searches ORDER BY used_at DESC LIMIT ?1)",
            [MAX_SEARCHES],
        )?;
        Ok(())
    }

    pub fn searches(&self) -> Result<Vec<String>, PiwnicaError> {
        let mut st = self
            .conn
            .prepare("SELECT text FROM searches ORDER BY used_at DESC, rowid DESC")?;
        let rows = st.query_map([], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn clear_searches(&self) -> Result<(), PiwnicaError> {
        self.conn.execute("DELETE FROM searches", [])?;
        Ok(())
    }

    // ------------------------------------------------------------ own stations

    pub fn own_stations(&self) -> Result<Vec<Station>, PiwnicaError> {
        let mut st = self.conn.prepare(&format!(
            "SELECT {STATION_COLS} FROM own_stations ORDER BY name COLLATE NOCASE"
        ))?;
        let rows = st.query_map([], row_station)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Save an own station; `extra_urls` are additional sources beyond
    /// `url` / `url_alt` (the dialog offers six in total).
    pub fn save_own_station(
        &self,
        s: &Station,
        description: &str,
        extra_urls: &[String],
        old_url: Option<&str>,
    ) -> Result<(), PiwnicaError> {
        if let Some(old) = old_url {
            self.conn
                .execute("DELETE FROM own_stations WHERE url = ?1", [old])?;
        }
        let extra = extra_urls.join(
            "
",
        );
        self.insert_station(
            "own_stations",
            s,
            ", description, extra_urls",
            &[&description, &extra],
        )?;
        Ok(())
    }

    /// (description, extra source URLs) of an own station.
    pub fn own_extra(&self, url: &str) -> (String, Vec<String>) {
        self.conn
            .query_row(
                "SELECT description, extra_urls FROM own_stations WHERE url = ?1",
                [url],
                |r| {
                    Ok((
                        r.get::<_, Option<String>>(0)?,
                        r.get::<_, Option<String>>(1)?,
                    ))
                },
            )
            .optional()
            .ok()
            .flatten()
            .map(|(d, e)| {
                (
                    d.unwrap_or_default(),
                    e.unwrap_or_default()
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .map(str::to_string)
                        .collect(),
                )
            })
            .unwrap_or_default()
    }

    pub fn delete_own_station(&self, url: &str) -> Result<(), PiwnicaError> {
        self.conn
            .execute("DELETE FROM own_stations WHERE url = ?1", [url])?;
        Ok(())
    }

    pub fn is_own(&self, url: &str) -> bool {
        self.conn
            .query_row("SELECT 1 FROM own_stations WHERE url = ?1", [url], |_| {
                Ok(())
            })
            .optional()
            .ok()
            .flatten()
            .is_some()
    }

    // ------------------------------------------------------------ settings

    pub fn get(&self, key: &str) -> Option<String> {
        self.conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()
            .ok()
            .flatten()
    }

    pub fn set(&self, key: &str, value: &str) -> Result<(), PiwnicaError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }

    /// Remove a setting for good: its text is overwritten in the file, not
    /// only marked as free (for secrets that should not have been here).
    pub fn forget(&self, key: &str) -> Result<(), PiwnicaError> {
        self.conn
            .query_row("PRAGMA secure_delete = ON", [], |_| Ok(()))?;
        self.conn
            .execute("DELETE FROM settings WHERE key = ?1", [key])?;
        // the write-ahead log has a copy too
        self.conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        self.conn
            .query_row("PRAGMA secure_delete = OFF", [], |_| Ok(()))?;
        Ok(())
    }

    pub fn get_bool(&self, key: &str, default: bool) -> bool {
        self.get(key)
            .map(|v| v == "1" || v == "true")
            .unwrap_or(default)
    }

    pub fn get_f32(&self, key: &str, default: f32) -> f32 {
        self.get(key)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    pub fn get_i32(&self, key: &str, default: i32) -> i32 {
        self.get(key)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    // ------------------------------------------------------------ import

    /// Import favourites, history and search phrases from a local RadioSure
    /// `RadioSure.xml`. Returns (favourites, history, searches) counts.
    pub fn import_radiosure(&self, xml: &str) -> Result<(usize, usize, usize), PiwnicaError> {
        let favs = items(section(xml, "Favorites"));
        let hist = items(section(xml, "History"));
        for s in &favs {
            self.add_favorite(s)?;
        }
        // oldest first, so the newest ends up on top
        for s in hist.iter().rev() {
            self.push_history(s)?;
        }
        let mut n_search = 0;
        let general = section(xml, "General");
        for i in (0..20).rev() {
            if let Some(t) = tag(general, &format!("Filter_{i}")).filter(|t| !t.trim().is_empty()) {
                self.add_search(&t)?;
                n_search += 1;
            }
        }
        Ok((favs.len(), hist.len(), n_search))
    }

    /// Import RadioSure's own stations (`mystations.rsd`: a time stamp line,
    /// then tab-separated title, homepage, genre, country, language and one
    /// or more addresses). Returns how many were imported.
    pub fn import_radiosure_own(&self, rsd: &str) -> Result<usize, PiwnicaError> {
        let mut n = 0;
        for line in rsd.lines() {
            let f: Vec<&str> = line.split('\t').map(str::trim).collect();
            let urls: Vec<&str> = f
                .iter()
                .skip(5)
                .copied()
                .filter(|u| u.contains("://"))
                .collect();
            let Some(&url) = urls.first() else { continue };
            let opt = |v: &str| (!v.is_empty() && v != "-").then(|| v.to_string());
            let station = Station {
                name: opt(f[0]).unwrap_or_else(|| url.to_string()),
                url: url.to_string(),
                url_alt: urls.get(1).map(|u| u.to_string()),
                homepage: opt(f[1]),
                tags: f[2].to_string(),
                country: f[3].to_string(),
                language: f[4].to_string(),
                ..Default::default()
            };
            let extra: Vec<String> = urls.iter().skip(2).map(|u| u.to_string()).collect();
            self.save_own_station(&station, "", &extra, None)?;
            n += 1;
        }
        Ok(n)
    }

    /// Complete favourites and history entries that came without database
    /// details (imported from RadioSure, M3U, ...) or whose entry is no
    /// longer there (the directory had it twice): stations found in the
    /// database by address get its id, logo, codec, bitrate, backup address
    /// and missing descriptions. The name the user knows stays. Returns how
    /// many entries were completed.
    pub fn fill_from_db(&self, db: &StationDb) -> Result<usize, PiwnicaError> {
        let mut n = 0;
        for table in ["favorites", "history"] {
            let urls: Vec<String> = {
                let mut st = self
                    .conn
                    .prepare(&format!("SELECT url, uuid FROM {table}"))?;
                let all: Vec<(String, Option<String>)> = st
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<Result<_, _>>()?;
                all.into_iter()
                    .filter(|(_, uuid)| !in_database(db, uuid.as_deref().unwrap_or("")))
                    .map(|(url, _)| url)
                    .collect()
            };
            if urls.is_empty() {
                continue;
            }
            let Ok(mut found) = db.by_urls(&urls) else {
                return Ok(n);
            };
            // not found as is: the same stream under http/https, with or
            // without a trailing slash or a "?ref=..." tracking tag
            let missing: Vec<String> = urls
                .iter()
                .filter(|u| {
                    !found
                        .iter()
                        .any(|d| d.url == **u || d.url_alt.as_ref() == Some(u))
                })
                .cloned()
                .collect();
            if let Ok(more) = db.by_streams(&missing) {
                found.extend(more);
            }
            for url in &urls {
                let key = address::key(url);
                let Some(d) = found
                    .iter()
                    .find(|d| d.url == *url)
                    .or_else(|| found.iter().find(|d| d.url_alt.as_deref() == Some(url)))
                    .or_else(|| found.iter().find(|d| address::key(&d.url) == key))
                    .or_else(|| {
                        found
                            .iter()
                            .find(|d| d.url_alt.as_deref().map(address::key) == Some(key.clone()))
                    })
                else {
                    continue;
                };
                // the database's other address becomes the backup
                let alt = if d.url == *url {
                    d.url_alt.clone()
                } else {
                    Some(d.url.clone())
                };
                n += self.conn.execute(
                    &format!(
                        "UPDATE {table} SET uuid = ?2,
                            url_alt = COALESCE(NULLIF(url_alt, ''), ?3),
                            homepage = COALESCE(NULLIF(homepage, ''), ?4),
                            favicon = COALESCE(NULLIF(favicon, ''), ?5),
                            tags = COALESCE(NULLIF(tags, ''), ?6),
                            country = COALESCE(NULLIF(country, ''), ?7),
                            countrycode = COALESCE(NULLIF(countrycode, ''), ?8),
                            language = COALESCE(NULLIF(language, ''), ?9),
                            codec = COALESCE(NULLIF(codec, ''), ?10),
                            bitrate = COALESCE(NULLIF(bitrate, 0), ?11)
                         WHERE url = ?1"
                    ),
                    params![
                        url,
                        d.uuid,
                        alt,
                        d.homepage,
                        d.favicon,
                        d.tags,
                        d.country,
                        d.countrycode,
                        d.language,
                        d.codec,
                        d.bitrate
                    ],
                )?;
            }
        }
        Ok(n)
    }
}

/// What an import of this `RadioSure.xml` would bring:
/// (favourites, history, search phrases).
pub fn radiosure_preview(xml: &str) -> (usize, usize, usize) {
    let general = section(xml, "General");
    let searches = (0..20)
        .filter(|i| tag(general, &format!("Filter_{i}")).is_some_and(|t| !t.trim().is_empty()))
        .count();
    (
        items(section(xml, "Favorites")).len(),
        items(section(xml, "History")).len(),
        searches,
    )
}

/// RadioSure options that have a RadioPyra counterpart, as
/// (setting key, "0"/"1").
pub fn radiosure_settings(xml: &str) -> Vec<(&'static str, &'static str)> {
    const MAP: [(&str, &str, &str); 8] = [
        ("General", "Autoplay", "autoplay"),
        ("General", "Crossfade", "crossfade"),
        ("General", "MinimizeToTray", "tray_minimize"),
        ("General", "ShowNotifications", "notify_songs"),
        ("Advanced", "Sort_favorites", "sort_favorites"),
        ("Advanced", "Mute_on_session_lock", "mute_on_lock"),
        ("Advanced", "One_instance", "single_instance"),
        ("Recordings", "SplitByTracks", "record_split"),
    ];
    MAP.iter()
        .filter_map(|(sec, name, key)| {
            let v = tag(section(xml, sec), name)?;
            let on = v.trim().parse::<i64>().ok()? != 0;
            Some((*key, if on { "1" } else { "0" }))
        })
        .collect()
}

fn in_database(db: &StationDb, uuid: &str) -> bool {
    // an error says nothing about the station
    !uuid.is_empty() && db.by_uuid(uuid).map_or(true, |found| found.is_some())
}

fn section<'a>(xml: &'a str, name: &str) -> &'a str {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    match (xml.find(&open), xml.find(&close)) {
        (Some(a), Some(b)) if b > a => &xml[a + open.len()..b],
        _ => "",
    }
}

fn tag(s: &str, name: &str) -> Option<String> {
    let v = section(s, name);
    (!v.is_empty() || s.contains(&format!("<{name}>"))).then(|| unescape(v.trim()))
}

/// `<Item-N><Source/><Title/><Genre/><Language/><Country/></Item-N>` entries in order.
fn items(sec: &str) -> Vec<Station> {
    let mut out = Vec::new();
    let mut rest = sec;
    while let Some(start) = rest.find("<Item-") {
        let after = &rest[start + 6..];
        let Some(gt) = after.find('>') else { break };
        let n = &after[..gt];
        let close = format!("</Item-{n}>");
        let body_start = gt + 1;
        let Some(end) = after.find(&close) else { break };
        let body = &after[body_start..end];
        let url = tag(body, "Source").unwrap_or_default();
        if url.contains("://") {
            out.push(Station {
                name: tag(body, "Title")
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| url.clone()),
                url,
                tags: tag(body, "Genre").unwrap_or_default(),
                language: tag(body, "Language").unwrap_or_default(),
                country: tag(body, "Country").unwrap_or_default(),
                ..Default::default()
            });
        }
        rest = &after[end + close.len()..];
    }
    out
}

/// Copy the file to `backups/piwnica-<unix time>.pyra`, keeping the newest 5.
fn backup(path: &Path) -> Result<(), PiwnicaError> {
    let dir = path.parent().unwrap_or(Path::new(".")).join("backups");
    std::fs::create_dir_all(&dir)?;
    // A session cut short (power loss, system shutdown) leaves its latest
    // changes in the log beside the file; move them in, or the copy misses
    // them. A damaged file is copied as it is.
    if path.with_extension("pyra-wal").exists() {
        let _ = Connection::open(path)
            .and_then(|c| c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())));
    }
    std::fs::copy(path, dir.join(format!("piwnica-{}.pyra", now())))?;
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("piwnica-"))
        })
        .collect();
    files.sort();
    while files.len() > MAX_BACKUPS {
        let _ = std::fs::remove_file(files.remove(0));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(name: &str, url: &str) -> Station {
        Station {
            name: name.into(),
            url: url.into(),
            ..Default::default()
        }
    }

    #[test]
    fn forgotten_settings_leave_no_trace() {
        let dir = std::env::temp_dir().join(format!("piwnica-forget-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = Piwnica::open(&dir.join(FILE)).unwrap();
        p.set("language", "pl").unwrap();
        p.set("proxy_password", "BardzoTajneHaslo").unwrap();
        p.set("volume", "0.5").unwrap();
        p.forget("proxy_password").unwrap();
        assert_eq!(p.get("proxy_password"), None);
        assert_eq!(p.get("volume").as_deref(), Some("0.5"));
        for f in std::fs::read_dir(&dir).unwrap() {
            let bytes = std::fs::read(f.unwrap().path()).unwrap();
            assert!(!bytes.windows(8).any(|w| w == b"BardzoTa"));
        }
        drop(p);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn favorites_history_searches_settings() {
        let dir = std::env::temp_dir().join(format!("piwnica-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = Piwnica::open(&dir.join(FILE)).unwrap();
        p.add_favorite(&st("Zeta", "http://z")).unwrap();
        p.add_favorite(&st("alpha", "http://a")).unwrap();
        p.add_favorite(&st("alpha dup", "http://a")).unwrap();
        assert_eq!(
            p.favorites()
                .unwrap()
                .iter()
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>(),
            ["alpha", "Zeta"]
        );
        p.set("sort_favorites", "0").unwrap();
        assert_eq!(p.favorites().unwrap()[0].name, "Zeta");
        // grouped favourites come after the ungrouped ones
        p.set_favorite_group("http://z", " Rock ").unwrap();
        let g = p.favorites_grouped().unwrap();
        assert_eq!((g[0].0.as_str(), g[0].1.name.as_str()), ("", "alpha"));
        assert_eq!((g[1].0.as_str(), g[1].1.name.as_str()), ("Rock", "Zeta"));
        p.set_favorite_group("http://z", "").unwrap();
        assert!(p.is_favorite("http://z"));
        // manual order: sorting by name becomes the starting order
        p.add_favorite(&st("B", "http://b")).unwrap();
        p.add_favorite(&st("C", "http://c")).unwrap();
        let names = |p: &Piwnica| {
            p.favorites()
                .unwrap()
                .into_iter()
                .map(|f| f.name)
                .collect::<Vec<_>>()
        };
        let before = names(&p);
        assert!(p.move_favorite("http://c", true).unwrap());
        assert!(!p.get_bool("sort_favorites", true));
        let after = names(&p);
        let ci = before.iter().position(|n| n == "C").unwrap();
        assert_eq!(after[ci - 1], "C");
        assert!(
            !p.move_favorite(&p.favorites().unwrap()[0].url, true)
                .unwrap()
        );
        p.remove_favorite("http://b").unwrap();
        p.remove_favorite("http://c").unwrap();
        p.remove_favorite("http://z").unwrap();
        assert!(!p.is_favorite("http://z"));

        for i in 0..60 {
            p.push_history(&st(&format!("s{i}"), &format!("http://h{i}")))
                .unwrap();
        }
        let h = p.history().unwrap();
        assert_eq!(h.len(), 50);
        assert_eq!(h[0].name, "s59");
        assert_eq!(p.history_times().unwrap().len(), 50);
        for i in 0..1005 {
            p.push_song(i, &format!("song {i}"), "S").unwrap();
        }
        let songs = p.songs().unwrap();
        assert_eq!(songs.len(), 1000);
        assert_eq!(songs[0].1, "song 5");
        assert_eq!(songs[999].1, "song 1004");

        for t in ["raute", "eldo", "raute", " "] {
            p.add_search(t).unwrap();
        }
        assert_eq!(p.searches().unwrap(), ["raute", "eldo"]);
        assert_eq!(p.get_f32("volume", 0.5), 0.5);
        p.set("volume", "0.3").unwrap();
        assert_eq!(p.get_f32("volume", 0.5), 0.3);
        drop(p);
        // reopening makes a backup
        let _p = Piwnica::open(&dir.join(FILE)).unwrap();
        assert!(dir.join("backups").read_dir().unwrap().count() >= 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn favourites_that_left_the_station_database() {
        use radiopyra_stations::build::{clean, write_db_with_min};
        use radiopyra_stations::model::RbStation;
        let dir = std::env::temp_dir().join(format!("piwnica-gone-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = Piwnica::open(&dir.join(FILE)).unwrap();
        let raw = [
            ("1", "https://stays.example/live"),
            ("new-2", "https://moved.stream.laut.fm/moved"),
        ]
        .map(|(uuid, url)| RbStation {
            stationuuid: uuid.into(),
            name: uuid.into(),
            url: url.into(),
            lastcheckok: 1,
            ..Default::default()
        });
        let path = dir.join("fresh.pyra");
        write_db_with_min(&path, &clean(raw.to_vec()).0, "test", 0).unwrap();
        let db = StationDb::open(&path).unwrap();

        for (uuid, url) in [
            ("1", "https://stays.example/live"),
            // listed twice until now, the other entry stayed
            ("old-2", "http://stream.laut.fm/moved"),
            ("3", "http://left.example/"),
            ("", "http://never-there.example/"),
            ("", "http://my-own.example/"),
        ] {
            p.add_favorite(&Station {
                uuid: uuid.into(),
                ..st(url, url)
            })
            .unwrap();
        }
        p.save_own_station(&st("Mine", "http://my-own.example/"), "", &[], None)
            .unwrap();

        assert_eq!(p.fill_from_db(&db).unwrap(), 1);
        let gone = |p: &Piwnica| {
            let mut gone: Vec<_> = p.gone_favorites(&db).unwrap().into_iter().collect();
            gone.sort();
            gone
        };
        assert_eq!(
            gone(&p),
            ["http://left.example/", "http://never-there.example/"]
        );
        // it plays, so it broadcasts
        assert!(p.favorite_heard("http://left.example/").unwrap());
        assert!(!p.favorite_heard("http://not-a-favourite.example/").unwrap());
        assert_eq!(gone(&p), ["http://never-there.example/"]);
        // but not for ever
        p.conn
            .execute(
                "UPDATE favorites SET heard_at = heard_at - ?1",
                [HEARD_COUNTS + 9],
            )
            .unwrap();
        assert_eq!(gone(&p).len(), 2);
        drop((p, db));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn backup_after_a_crash_has_the_latest_changes() {
        let dir = std::env::temp_dir().join(format!("radiopyra-crash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let after = dir.join("after");
        std::fs::create_dir_all(&after).unwrap();
        let p = Piwnica::open(&dir.join(FILE)).unwrap();
        p.set("volume", "0.7").unwrap();
        // the files as they are while the program still runs
        for ext in ["", "-wal"] {
            let name = format!("{FILE}{ext}");
            std::fs::copy(dir.join(&name), after.join(&name)).unwrap();
        }
        drop(p);
        let _p = Piwnica::open(&after.join(FILE)).unwrap();
        let copy = after.join("backups").read_dir().unwrap().next().unwrap();
        let c = Connection::open(copy.unwrap().path()).unwrap();
        let v: String = c
            .query_row("SELECT value FROM settings WHERE key = 'volume'", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(v, "0.7");
        drop(c);
        drop(_p);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn imports_radiosure_xml() {
        let xml = r#"<?xml version="1.0"?><XMLConfigSettings><General><Filter_0>raute</Filter_0><Filter_1>eldo</Filter_1><Filter_2></Filter_2></General>
<History><Item-1><Source>http://h1/</Source><Title>H1</Title><Genre>pop</Genre><Language>German</Language><Country>Germany</Country></Item-1>
<Item-2><Source>http://h2/</Source><Title>H2 &amp; Co</Title><Genre></Genre><Language></Language><Country>Luxembourg</Country></Item-2></History>
<Advanced><Favorites><Item-1><Source>https://f1/</Source><Title>F1</Title><Genre>dance</Genre><Language>German</Language><Country>Germany</Country></Item-1></Favorites></Advanced></XMLConfigSettings>"#;
        let dir = std::env::temp_dir().join(format!("piwnica-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = Piwnica::open(&dir.join(FILE)).unwrap();
        assert_eq!(p.import_radiosure(xml).unwrap(), (1, 2, 2));
        assert_eq!(p.favorites().unwrap()[0].name, "F1");
        let h = p.history().unwrap();
        assert_eq!(
            h[0].name, "H1",
            "first item of RadioSure history is the newest"
        );
        assert_eq!(h[1].name, "H2 & Co");
        assert_eq!(p.searches().unwrap(), ["raute", "eldo"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn previews_radiosure_xml() {
        let xml = "<XMLConfigSettings><General><Autoplay>0</Autoplay><Crossfade>1</Crossfade><Filter_0>a</Filter_0><Filter_1></Filter_1></General>\
            <History><Item-1><Source>http://h/</Source><Title>H</Title></Item-1></History>\
            <Advanced><One_instance>1</One_instance></Advanced><Recordings><SplitByTracks>0</SplitByTracks></Recordings>\
            <Favorites><Item-1><Source>http://f/</Source></Item-1><Item-2><Source>http://g/</Source></Item-2></Favorites></XMLConfigSettings>";
        assert_eq!(radiosure_preview(xml), (2, 1, 1));
        assert_eq!(
            radiosure_settings(xml),
            [
                ("autoplay", "0"),
                ("crossfade", "1"),
                ("single_instance", "1"),
                ("record_split", "0")
            ]
        );
    }

    #[test]
    fn imports_radiosure_own_stations() {
        let rsd = "2026-11-29 12:50:03\nMoje Radio\thttps://moje.pl\tpop\tPoland\tPolish\thttp://a/1\thttp://a/2\thttp://a/3\nBez adresu\t-\t\t\t \t\n";
        let dir = std::env::temp_dir().join(format!("piwnica-own-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = Piwnica::open(&dir.join(FILE)).unwrap();
        assert_eq!(p.import_radiosure_own(rsd).unwrap(), 1);
        let own = p.own_stations().unwrap();
        assert_eq!(own[0].name, "Moje Radio");
        assert_eq!(own[0].url, "http://a/1");
        assert_eq!(own[0].url_alt.as_deref(), Some("http://a/2"));
        assert_eq!(own[0].homepage.as_deref(), Some("https://moje.pl"));
        assert_eq!(p.own_extra("http://a/1").1, ["http://a/3"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
