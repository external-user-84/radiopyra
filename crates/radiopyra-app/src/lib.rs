//! RadioPyra application core, independent of the user interface.
//!
//! The UI (Slint, `apps/radiopyra`) only shows state and sends commands; the
//! logic lives here and in the engine/stations crates so it can be tested
//! without a window (spec, chapter 5).

pub mod app_update;
pub mod lang;
pub mod library;
pub mod log;
pub mod own_translations;
pub mod paths;
pub mod piwnica;
pub mod playlist_files;
pub mod po;

/// Where the signed station database is published (see `deploy/hostido`).
pub const DB_MANIFEST_URL: &str = "https://radiopyra.com/db/manifest.json";

/// Ed25519 public keys trusted for the station database:
/// the server key signs the daily builds, the home key is the backup
/// (decision D7; `deploy/hostido/README.md`).
pub const DB_TRUSTED_KEYS: &[&str] = &[
    "31f44a7ee3657acac54918c30ca1e7c6bfe6aa03eaaf7042c01510b0da8b1103",
    "40229826a69e94eb94713a7fdf76a5d7ca6aed28868615a78ad2f8192aa11805",
];

pub const APP_NAME: &str = "RadioPyra";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
