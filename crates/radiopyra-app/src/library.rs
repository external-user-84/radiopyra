//! Station database lifecycle: install a pending update, open the database,
//! and fetch a new one in the background.

use std::path::{Path, PathBuf};

use radiopyra_stations::db::StationDb;
use radiopyra_stations::package;
use radiopyra_stations::update::{self, UpdateConfig, UpdateOutcome};

#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error("{0}")]
    Db(#[from] radiopyra_stations::db::DbError),
    #[error("{0}")]
    Update(#[from] update::UpdateError),
    #[error("{0}")]
    Io(#[from] std::io::Error),
}

pub fn db_path(dir: &Path) -> PathBuf {
    dir.join(radiopyra_stations::DB_FILE)
}

/// Activate a database downloaded earlier (must run before opening it), then
/// open it. `Ok(None)` means there is no database yet.
pub fn open_installed(dir: &Path) -> Result<Option<StationDb>, LibraryError> {
    std::fs::create_dir_all(dir)?;
    // Neither may stand in the way of the database that is there: with a
    // second copy of the program running, files cannot be renamed.
    if let Err(e) = update::install_pending(dir) {
        crate::log::error(&format!("station database, installing: {e}"));
    }
    match update::repair(dir) {
        Ok(false) => {}
        Ok(true) => crate::log::error("the station database was incomplete and was replaced"),
        Err(e) => crate::log::error(&format!("station database, repairing: {e}")),
    }
    let path = db_path(dir);
    if !path.exists() {
        return Ok(None);
    }
    Ok(Some(StationDb::open(&path)?))
}

pub fn update_config(dir: &Path) -> UpdateConfig {
    UpdateConfig {
        manifest_url: crate::DB_MANIFEST_URL.to_string(),
        trusted_keys: crate::DB_TRUSTED_KEYS
            .iter()
            .filter_map(|k| package::parse_public(k).ok())
            .collect(),
        dir: dir.to_path_buf(),
    }
}

/// Check the server and download a newer database if there is one.
/// Blocking; run it on a background thread.
pub fn download_update(dir: &Path) -> Result<UpdateOutcome, LibraryError> {
    Ok(update::check_and_download(&update_config(dir), None)?)
}

#[cfg(test)]
mod tests {
    #[test]
    fn trusted_keys_parse() {
        let cfg = super::update_config(std::path::Path::new("."));
        assert_eq!(cfg.trusted_keys.len(), crate::DB_TRUSTED_KEYS.len());
    }
}
