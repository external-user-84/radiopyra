//! Where RadioPyra keeps its files.
//!
//! * Windows: `%APPDATA%\RadioPyra`
//! * Linux: `~/.local/share/radiopyra`
//! * macOS: `~/Library/Application Support/RadioPyra`
//! * `RADIOPYRA_DATA=<folder>` overrides all of the above (tests).
//! * Portable mode (Windows): a `portable.txt` file next to the executable
//!   puts everything into a `data` folder beside it.

use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    // developer / test override
    if let Some(dir) = std::env::var_os("RADIOPYRA_DATA").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    if let Some(dir) = portable_dir() {
        return dir;
    }
    let base = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
    if cfg!(target_os = "linux") {
        base.join("radiopyra")
    } else {
        base.join("RadioPyra")
    }
}

/// Portable mode: `portable.txt` next to the executable.
pub fn is_portable() -> bool {
    portable_dir().is_some()
}

fn portable_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.join("portable.txt").exists().then(|| dir.join("data"))
}

/// Folder holding `fresh.pyra`.
pub fn db_dir() -> PathBuf {
    data_dir()
}

/// Default folder for recordings: the system Music folder + `RadioPyra`.
pub fn default_recordings_dir() -> PathBuf {
    dirs::audio_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("RadioPyra")
}
