//! Telling whether two stream addresses are the same stream.
//!
//! Radio-Browser often has a station more than once, each time under a
//! slightly different address: `http` and `https`, with a trailing slash,
//! with the `/;` that old SHOUTcast servers need for browsers, with a
//! tracking tag, or with the name of the server that happened to answer.

/// Large hosts that give every station one name, whichever server answers
/// and whatever one-time token stands behind it.
struct Host {
    domain: &'static str,
    /// Where the name alone is enough.
    entry: &'static str,
}

const HOSTS: [Host; 2] = [
    Host {
        domain: "stream.laut.fm",
        entry: "stream.laut.fm",
    },
    Host {
        domain: "zeno.fm",
        entry: "stream.zeno.fm",
    },
];

/// The station's own address at one of [`HOSTS`], without a scheme:
/// `https://stream-142.zeno.fm/6n6ew?zs=cKm` → `stream.zeno.fm/6n6ew`.
fn at_host(url: &url::Url) -> Option<String> {
    let host = url.host_str()?.to_ascii_lowercase();
    let known = HOSTS.iter().find(|h| {
        host.strip_suffix(h.domain)
            .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
    })?;
    let mut path = url.path_segments()?.filter(|s| !s.is_empty());
    let name = path.next()?.to_ascii_lowercase();
    if path.next().is_some() {
        return None; // not simply a station
    }
    Some(format!("{}/{}", known.entry, without_ending(&name)))
}

fn without_ending(name: &str) -> &str {
    [".m3u8", ".m3u", ".pls", ".mp3", ".aac"]
        .iter()
        .find_map(|end| name.strip_suffix(end))
        .unwrap_or(name)
}

/// The same for two addresses of the same stream: no scheme, lower-case
/// host, no trailing slash, no tracking parameters.
pub fn key(url: &str) -> String {
    let Ok(mut u) = url::Url::parse(url) else {
        return url.to_ascii_lowercase();
    };
    if let Some(at_host) = at_host(&u) {
        return at_host;
    }
    let pairs: Vec<(String, String)> = u
        .query_pairs()
        .filter(|(k, _)| {
            let k = k.to_ascii_lowercase();
            !(k == "ref"
                || k.starts_with("utm_")
                || k == "aw_0_req.gdpr"
                || k == "listening-from-radio-garden")
        })
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    if pairs.is_empty() {
        u.set_query(None);
    } else {
        u.query_pairs_mut().clear().extend_pairs(pairs);
    }
    let host = u.host_str().unwrap_or("").to_ascii_lowercase();
    let port = u.port().map(|p| format!(":{p}")).unwrap_or_default();
    let query = u.query().map(|q| format!("?{q}")).unwrap_or_default();
    format!("{host}{port}{}{query}", bare_path(u.path()))
}

/// No trailing slash and nothing from a `/;` on (`/;`, `/;stream.mp3`).
fn bare_path(path: &str) -> &str {
    path.split("/;")
        .next()
        .unwrap_or(path)
        .trim_end_matches('/')
}

/// The last part of an address, in lower case. Addresses with the same
/// [`key`] have the same one, and it takes far less work to find out.
pub fn tail(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let rest = bare_path(rest.split(['?', '#']).next().unwrap_or(rest));
    let tail = rest.rsplit('/').next().unwrap_or(rest);
    let tail = [":80", ":443"]
        .iter()
        .find_map(|port| tail.strip_suffix(port))
        .unwrap_or(tail)
        .to_ascii_lowercase();
    without_ending(&tail).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: &str, b: &str) {
        assert_eq!(key(a), key(b), "{a} {b}");
        assert_eq!(tail(a), tail(b), "{a} {b}");
    }

    #[test]
    fn the_same_stream() {
        same("http://a.example/live", "https://a.example/live/");
        same("http://a.example:8000/;", "http://a.example:8000/");
        same("https://A.example:443/?ref=radiosure", "http://a.example");
        same(
            "http://a.example:8000/;stream.mp3",
            "http://a.example:8000/;",
        );
        same("https://a.example/x?ref=radiosure", "https://a.example/x");
        same(
            "https://80sexitos.stream.laut.fm/80sexitos?t302=2026-11-14_16-05-22&uuid=99b7",
            "http://stream.laut.fm/80sexitos",
        );
        same(
            "http://stream.laut.fm/deutschrap.m3u",
            "http://stream.laut.fm/deutschrap",
        );
        same(
            "https://stream-164.zeno.fm/rqqps6cbe3quv?zt=eyJhbG",
            "http://stream.zeno.fm/rqqps6cbe3quv.m3u",
        );
    }

    #[test]
    fn different_streams() {
        for (a, b) in [
            ("http://a.example/live", "http://a.example/live2"),
            ("http://a.example:8000/", "http://a.example:8002/"),
            ("http://a.example/?id=1", "http://a.example/?id=2"),
            ("http://stream.laut.fm/a", "http://stream.laut.fm/b"),
            ("http://notzeno.fm/a", "http://zeno.fm/a"),
            ("https://zeno.fm/radio/a", "https://zeno.fm/radio/b"),
        ] {
            assert_ne!(key(a), key(b), "{a} {b}");
        }
    }
}
