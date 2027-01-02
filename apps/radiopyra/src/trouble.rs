//! When a station does not play: what to tell the user and when to try
//! again.

use std::time::Duration;

use radiopyra_engine::error::ErrorKind;

use crate::tr;

/// Pauses before the first tries to connect again, in seconds.
const SOON: [u64; 5] = [1, 2, 4, 8, 15];
/// A station picked by hand that never played gets only this many.
const SOON_IF_SILENT: usize = 2;
/// A station that has played is not given up so easily: after those, one
/// try at this interval, for about an hour.
pub const LATER: Duration = Duration::from_secs(30);
const MAX_LATER: usize = 120;
/// How often to look whether the network is back.
pub const NETWORK_CHECK: Duration = Duration::from_secs(3);

/// Tries that are made in quick succession. `patient`: the station has
/// played, or there is another reason to expect that it will.
pub fn soon(patient: bool) -> usize {
    if patient { SOON.len() } else { SOON_IF_SILENT }
}

/// How long to wait before try number `attempt` (from 1) to connect again;
/// `None`: give up.
pub fn retry_after(
    attempt: usize,
    why: ErrorKind,
    played: bool,
    patient: bool,
) -> Option<Duration> {
    let soon = soon(played || patient);
    if attempt <= soon {
        return Some(Duration::from_secs(SOON[attempt.max(1) - 1]));
    }
    // the station or the way to it, rather than this computer
    let may_pass = matches!(
        why,
        ErrorKind::Network | ErrorKind::Status(_) | ErrorKind::Ended | ErrorKind::Proxy
    );
    (played && may_pass && attempt <= soon + MAX_LATER).then_some(LATER)
}

/// What to show instead of the technical description.
pub fn text(why: ErrorKind) -> String {
    match why {
        ErrorKind::Network => tr!("Brak połączenia ze stacją"),
        ErrorKind::Status(code @ (404 | 410)) => {
            tr!("Pod tym adresem nie ma już stacji ({code})", code = code)
        }
        ErrorKind::Status(code) => tr!("Serwer stacji odmówił ({code})", code = code),
        ErrorKind::Tls => tr!("Nie da się bezpiecznie połączyć ze stacją"),
        ErrorKind::NotAudio => tr!("Pod tym adresem nie ma radia"),
        ErrorKind::Format => tr!("Nieobsługiwany format dźwięku"),
        ErrorKind::Device => tr!("Nie działa urządzenie dźwiękowe"),
        ErrorKind::Ended => tr!("Stacja przerwała nadawanie"),
        ErrorKind::Proxy => {
            tr!("Błąd: brak połączenia z serwerem proxy. Sprawdź Opcje → Sieć.")
        }
        ErrorKind::ProxyLogin => {
            tr!("Błąd: serwer proxy nie przyjął nazwy lub hasła. Sprawdź Opcje → Sieć.")
        }
        ErrorKind::Other => tr!("Nie udało się włączyć stacji"),
    }
}

/// Whether the computer has a way to `url` at the moment. Only asks the
/// system for a route, nothing is sent.
pub fn network_for(url: &str) -> bool {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, UdpSocket};
    let routed = |ip: IpAddr| {
        let any: IpAddr = match ip {
            IpAddr::V4(_) => Ipv4Addr::UNSPECIFIED.into(),
            IpAddr::V6(_) => Ipv6Addr::UNSPECIFIED.into(),
        };
        UdpSocket::bind((any, 0))
            .and_then(|s| s.connect((ip, 9)))
            .is_ok()
    };
    let host = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = host.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or("");
    let host = match host.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(""),
        None => host.split(':').next().unwrap_or(""),
    };
    match host.parse::<IpAddr>() {
        Ok(ip) => routed(ip),
        // a name of this computer or of one in the home network
        Err(_) if !host.contains('.') || host.ends_with(".local") => true,
        // any address out there: these are kept for examples (RFC 5737, 3849)
        Err(_) => {
            routed(Ipv4Addr::new(192, 0, 2, 1).into())
                || routed(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1).into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_to_try_again() {
        let total = |why, played, patient| {
            let waits = (1..).map_while(|n| retry_after(n, why, played, patient));
            waits.map(|d| d.as_secs()).sum::<u64>()
        };
        // a station that is not there: say so after a few seconds
        assert_eq!(total(ErrorKind::Network, false, false), 3);
        assert_eq!(total(ErrorKind::Status(404), false, false), 3);
        // just after starting the computer
        assert_eq!(total(ErrorKind::Network, false, true), 30);
        // one that was playing
        assert_eq!(total(ErrorKind::Network, true, false), 30 + 3600);
        assert_eq!(total(ErrorKind::Status(503), true, false), 30 + 3600);
        assert_eq!(total(ErrorKind::Device, true, false), 30);
    }

    #[test]
    fn ways_out() {
        for url in [
            "http://127.0.0.1:8000/live",
            "http://localhost/",
            "http://user:pass@nas:8000/radio",
            "http://[::1]:8000/",
        ] {
            assert!(network_for(url), "{url}");
        }
    }
}
