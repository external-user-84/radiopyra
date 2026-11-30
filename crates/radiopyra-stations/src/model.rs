//! Data models: the Radio-Browser API record and our cleaned station.

use serde::Deserialize;

/// One station as returned by `GET /json/stations` on Radio-Browser.
/// Only the fields we use; everything is optional because the directory is
/// community-maintained and fields are sometimes null or missing.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RbStation {
    pub stationuuid: String,
    pub name: String,
    pub url: String,
    pub url_resolved: String,
    pub homepage: String,
    pub favicon: String,
    pub tags: String,
    pub country: String,
    pub countrycode: String,
    pub state: String,
    pub language: String,
    pub codec: String,
    #[serde(deserialize_with = "lenient_i64")]
    pub bitrate: i64,
    #[serde(deserialize_with = "lenient_i64")]
    pub hls: i64,
    #[serde(deserialize_with = "lenient_i64")]
    pub votes: i64,
    #[serde(deserialize_with = "lenient_i64")]
    pub clickcount: i64,
    #[serde(deserialize_with = "lenient_i64")]
    pub lastcheckok: i64,
    pub lastcheckoktime_iso8601: Option<String>,
    pub geo_lat: Option<f64>,
    pub geo_long: Option<f64>,
}

/// Accept numbers, numeric strings, booleans and null.
fn lenient_i64<'de, D: serde::Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(match v {
        serde_json::Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))
            .unwrap_or(0),
        serde_json::Value::String(s) => s.trim().parse().unwrap_or(0),
        serde_json::Value::Bool(b) => i64::from(b),
        _ => 0,
    })
}

/// A cleaned station as stored in `fresh.pyra`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Station {
    pub id: i64,
    pub uuid: String,
    pub name: String,
    /// URL to play (the original entry, which may be a playlist; the player
    /// resolves it itself).
    pub url: String,
    /// Radio-Browser's resolved URL when it differs from `url`; fallback.
    pub url_alt: Option<String>,
    pub homepage: Option<String>,
    pub favicon: Option<String>,
    /// Lower-case, comma separated, de-duplicated.
    pub tags: String,
    pub country: String,
    /// ISO 3166-1 alpha-2, upper case.
    pub countrycode: String,
    pub state: Option<String>,
    /// Lower-case, comma separated.
    pub language: String,
    pub codec: Option<String>,
    pub bitrate: Option<u32>,
    pub hls: bool,
    pub votes: i64,
    pub clicks: i64,
    /// Ranking helper: ln(1+votes) + 0.5·ln(1+clicks).
    pub popularity: f64,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub last_ok: Option<String>,
}
