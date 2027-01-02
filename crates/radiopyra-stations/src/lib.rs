//! RadioPyra station database (`fresh.pyra`).
//!
//! * [`build`]: server side. Fetch the Radio-Browser.info directory, clean and
//!   de-duplicate it, and write an SQLite database with full-text search.
//! * [`package`]: server side. Compress, hash and sign the database and write
//!   the manifest the app checks for updates.
//! * [`update`]: app side. Download a new database, verify signature, hash and
//!   integrity, and install it atomically.
//! * [`db`]: app side. Fast search and browsing (country, tag, language).
//!
//! `fresh.pyra` is read-only for the app and replaced as a whole by updates.
//! The user's own data (favourites, history, own stations) lives elsewhere
//! (`piwnica.pyra`) and is never touched by an update.

pub mod address;
pub mod build;
pub mod db;
pub mod model;
pub mod package;
pub mod update;
mod util;

/// Database schema/format version. Bump on incompatible schema changes; the
/// manifest carries it so old apps never install a database they cannot read.
pub const FORMAT_VERSION: u32 = 1;

/// File name of the station database inside the app's data folder.
pub const DB_FILE: &str = "fresh.pyra";

#[cfg(test)]
mod tests {
    use crate::build::{clean, write_db_with_min};
    use crate::db::{FacetKind, SearchQuery, Sort, StationDb};
    use crate::model::RbStation;
    use crate::package;

    fn st(uuid: &str, name: &str, tags: &str, cc: &str, votes: i64) -> RbStation {
        RbStation {
            stationuuid: uuid.into(),
            name: name.into(),
            url: format!("https://stream.example/{uuid}"),
            tags: tags.into(),
            country: cc.into(),
            countrycode: cc.into(),
            language: "polish".into(),
            codec: "MP3".into(),
            bitrate: 128,
            lastcheckok: 1,
            votes,
            ..Default::default()
        }
    }

    #[test]
    fn build_search_pack_verify() {
        let dir = std::env::temp_dir().join(format!("radiopyra-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let raw = vec![
            st("1", "Radio Pyra Poznań", "pop,rock", "PL", 10),
            st("2", "Zürich Jazz", "jazz", "CH", 100),
            st("3", "Rock Antenne", "rock,classic rock", "DE", 500),
            st("4", "Radio Rock Polska", "rock", "PL", 1),
        ];
        let (stations, _) = clean(raw);
        let db_path = dir.join("fresh.pyra");
        write_db_with_min(&db_path, &stations, "test", 0).unwrap();

        let db = StationDb::open(&db_path).unwrap();
        assert!(db.quick_check().unwrap());
        let q = |text: &str, country: Option<&str>| SearchQuery {
            text: text.into(),
            country: country.map(Into::into),
            ..Default::default()
        };
        // Prefix + diacritics-insensitive.
        assert_eq!(
            db.search(&q("zurich", None)).unwrap()[0].name,
            "Zürich Jazz"
        );
        assert_eq!(
            db.search(&q("poznan", None)).unwrap()[0].name,
            "Radio Pyra Poznań"
        );
        // Popular match ranks first; country filter works.
        let rock = db.search(&q("rock", None)).unwrap();
        assert_eq!(rock[0].name, "Rock Antenne");
        assert_eq!(db.count(&q("rock", Some("pl"))).unwrap(), 2);
        // Empty text = browse by popularity.
        assert_eq!(db.search(&q("", None)).unwrap()[0].name, "Rock Antenne");
        // Ordered ids give the same rows as search, page by page.
        for sort in [Sort::Relevance, Sort::Name] {
            let qq = SearchQuery {
                sort,
                ..q("rock", None)
            };
            let ids = db.ids(&qq).unwrap();
            assert_eq!(ids.len() as i64, db.count(&qq).unwrap());
            let names: Vec<_> = db
                .by_ids(&ids)
                .unwrap()
                .into_iter()
                .map(|s| s.name)
                .collect();
            let direct: Vec<_> = db
                .search(&qq)
                .unwrap()
                .into_iter()
                .map(|s| s.name)
                .collect();
            assert_eq!(names, direct);
        }
        // macOS: the temporary folder is behind a symbolic link, which SQLite
        // resolves
        assert_eq!(
            db.path().unwrap().canonicalize().unwrap(),
            db_path.canonicalize().unwrap()
        );
        let countries = db.facets(FacetKind::Country, 10).unwrap();
        assert_eq!((countries[0].value.as_str(), countries[0].count), ("PL", 2));
        drop(db);

        let kp = package::generate_keypair().unwrap();
        let sk = package::parse_secret(&kp.secret_hex).unwrap();
        let out = dir.join("publish");
        let packed = package::pack(&db_path, &out, &sk, 3).unwrap();
        let bytes = std::fs::read(&packed.manifest_path).unwrap();
        let sig = std::fs::read_to_string(out.join("manifest.json.sig")).unwrap();
        let pk = package::parse_public(&kp.public_hex).unwrap();
        let m = package::verify_manifest(&bytes, &sig, &[pk]).unwrap();
        assert_eq!(m.stations, 4);
        assert_eq!(package::sha256_file(&packed.file_path).unwrap().1, m.sha256);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
