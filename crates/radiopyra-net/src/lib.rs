//! Networking shared by the RadioPyra player, the station database updater
//! and the server-side database builder: a small blocking HTTP/1.1 client
//! that tolerates SHOUTcast servers, and cooperative cancellation.

pub mod cancel;
pub mod http;

/// User-Agent sent to radio servers and directories.
/// MusicBrainz asks for a contact URL in it.
pub const USER_AGENT: &str = concat!(
    "RadioPyra/",
    env!("CARGO_PKG_VERSION"),
    " ( https://radiopyra.com )"
);
