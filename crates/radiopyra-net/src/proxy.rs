//! Proxy servers: which one a request goes through, and how to get through it.
//!
//! Three ways to connect (F6.8): directly, through the proxy the user typed
//! in (HTTP or SOCKS5), or as the operating system says (`system_proxy`).
//! Host names are resolved by the proxy, never on this computer, so a proxy
//! really carries everything. Addresses of this computer are always reached
//! directly.

use std::io::{self, Read, Write};
use std::net::{IpAddr, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use url::{Host, Url};

use crate::cancel::Cancel;
use crate::http::HttpError;
use crate::system_proxy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyKind {
    Http,
    Socks5,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Proxy {
    pub kind: ProxyKind,
    pub host: String,
    pub port: u16,
    /// Only if the proxy asks for them (HTTP Basic, SOCKS5 RFC 1929).
    pub user: Option<String>,
    pub password: Option<String>,
}

/// Without the password: this may end up in logs.
impl std::fmt::Debug for Proxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

impl std::fmt::Display for Proxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = match self.kind {
            ProxyKind::Http => "",
            ProxyKind::Socks5 => " (SOCKS5)",
        };
        write!(f, "{}:{}{kind}", self.host, self.port)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ProxyMode {
    /// No proxy (also the default for command-line tools).
    #[default]
    Direct,
    /// As set in the operating system.
    System,
    Manual(Proxy),
}

struct Current {
    mode: ProxyMode,
    /// Number of `set_mode_later` calls still at work.
    pending: usize,
    /// Counts changes, so that a late answer does not undo a newer choice.
    generation: u64,
}

static CURRENT: Mutex<Current> = Mutex::new(Current {
    mode: ProxyMode::Direct,
    pending: 0,
    generation: 0,
});
static READY: Condvar = Condvar::new();

fn lock() -> std::sync::MutexGuard<'static, Current> {
    CURRENT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Route all new connections this way.
pub fn set_mode(mode: ProxyMode) {
    let mut c = lock();
    c.mode = mode;
    c.generation += 1;
}

/// Like `set_mode`, for a choice that takes time to make (reading the
/// password from the system's store may ask the user to unlock it).
/// Connections started meanwhile wait for it instead of going out the old way.
pub fn set_mode_later(f: impl FnOnce() -> ProxyMode + Send + 'static) {
    let generation = {
        let mut c = lock();
        c.pending += 1;
        c.generation += 1;
        c.generation
    };
    std::thread::spawn(move || {
        /// Lets the waiting connections go even if `f` panics.
        struct Done;
        impl Drop for Done {
            fn drop(&mut self) {
                lock().pending -= 1;
                READY.notify_all();
            }
        }
        let _done = Done;
        let mode = f();
        let mut c = lock();
        if c.generation == generation {
            c.mode = mode;
        }
    });
}

/// The way in force. Waits for `set_mode_later`, so not for the UI thread.
pub fn mode() -> ProxyMode {
    let mut c = lock();
    while c.pending > 0 {
        c = READY.wait(c).unwrap_or_else(|e| e.into_inner());
    }
    c.mode.clone()
}

pub(crate) fn is_manual() -> bool {
    matches!(mode(), ProxyMode::Manual(_))
}

/// The proxy for `url`, or `None` to connect directly.
pub(crate) fn for_url(url: &Url) -> Option<Proxy> {
    if is_this_computer(url) {
        return None;
    }
    match mode() {
        ProxyMode::Direct => None,
        ProxyMode::Manual(p) => Some(p),
        ProxyMode::System => system_proxy::for_url(url),
    }
}

fn is_this_computer(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain(d)) => {
            let d = d.trim_end_matches('.');
            d.eq_ignore_ascii_case("localhost") || d.to_ascii_lowercase().ends_with(".localhost")
        }
        Some(Host::Ipv4(a)) => a.is_loopback(),
        Some(Host::Ipv6(a)) => a.is_loopback(),
        None => false,
    }
}

impl Proxy {
    /// `http://user:pass@host:port`, `socks5://host`, or `host:port` (then of
    /// the kind `default`). `None` for kinds we cannot speak.
    pub fn parse(text: &str, default: ProxyKind) -> Option<Proxy> {
        let text = text.trim();
        let (kind, rest) = match text.split_once("://") {
            Some((s, rest)) => match s.to_ascii_lowercase().as_str() {
                "http" => (ProxyKind::Http, rest),
                "socks" | "socks5" | "socks5h" => (ProxyKind::Socks5, rest),
                _ => return None,
            },
            None => (default, text),
        };
        let rest = rest.split(['/', '?', '#']).next().unwrap_or("");
        let (login, address) = match rest.rsplit_once('@') {
            Some((l, a)) => (Some(l), a),
            None => (None, rest),
        };
        let default_port = match kind {
            ProxyKind::Http => 80,
            ProxyKind::Socks5 => 1080,
        };
        let (host, port) = if let Some(v6) = address.strip_prefix('[') {
            let (h, p) = v6.split_once(']')?;
            (h, p.strip_prefix(':'))
        } else if address.matches(':').count() == 1 {
            let (h, p) = address.split_once(':')?;
            (h, Some(p))
        } else {
            (address, None)
        };
        if host.is_empty() || host.contains(char::is_whitespace) {
            return None;
        }
        let port = match port {
            Some(p) if !p.is_empty() => p.parse().ok().filter(|&p| p != 0)?,
            _ => default_port,
        };
        let decode = |s: &str| {
            percent_encoding::percent_decode_str(s)
                .decode_utf8_lossy()
                .into_owned()
        };
        let (user, password) = match login {
            Some(l) => match l.split_once(':') {
                Some((u, p)) => (Some(decode(u)), Some(decode(p))),
                None => (Some(decode(l)), None),
            },
            None => (None, None),
        };
        Some(Proxy {
            kind,
            host: host.to_string(),
            port,
            user: user.filter(|u| !u.is_empty()),
            password,
        })
    }

    /// `Proxy-Authorization` line for an HTTP proxy, or nothing.
    pub(crate) fn auth_header(&self) -> String {
        match &self.user {
            Some(u) if !u.is_empty() => format!(
                "Proxy-Authorization: Basic {}\r\n",
                base64(format!("{u}:{}", self.password.as_deref().unwrap_or("")).as_bytes())
            ),
            _ => String::new(),
        }
    }
}

pub(crate) fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// A connection on the way to the server of a URL.
pub(crate) struct Link {
    pub tcp: TcpStream,
    /// Set when the other end is an HTTP proxy that expects plain requests
    /// with the whole address in them; otherwise it is the server itself
    /// (directly or through a tunnel).
    pub forward: Option<Proxy>,
}

/// Connect towards the server of `url`, through the proxy in force.
pub(crate) fn open(
    url: &Url,
    connect_timeout: Duration,
    read_timeout: Duration,
    cancel: Option<&Arc<Cancel>>,
) -> Result<Link, HttpError> {
    let host = url
        .host()
        .ok_or_else(|| HttpError::Url(format!("{url}: no host")))?;
    let tls = url.scheme() == "https";
    let port = url
        .port_or_known_default()
        .unwrap_or(if tls { 443 } else { 80 });

    let proxy = for_url(url);
    let tcp = match &proxy {
        // which of the two servers is the trouble must be clear
        Some(p) => connect(&p.host, p.port, connect_timeout).map_err(|e| match e {
            HttpError::Connect(m) => HttpError::Proxy(format!("cannot connect: {m}")),
            other => other,
        })?,
        None => {
            // an IPv6 address without its brackets
            let name = match &host {
                Host::Ipv6(a) => a.to_string(),
                h => h.to_string(),
            };
            connect(&name, port, connect_timeout)?
        }
    };
    tcp.set_read_timeout(Some(read_timeout))?;
    tcp.set_write_timeout(Some(read_timeout))?;
    let _ = tcp.set_nodelay(true);
    if let Some(c) = cancel
        && let Ok(clone) = tcp.try_clone()
    {
        c.register_socket(clone);
    }

    let mut link = Link { tcp, forward: None };
    match proxy {
        Some(p) if p.kind == ProxyKind::Socks5 => socks5(&mut link.tcp, &p, &host, port)?,
        Some(p) if tls => tunnel(&mut link.tcp, &p, &host, port)?,
        other => link.forward = other,
    }
    Ok(link)
}

fn connect(host: &str, port: u16, timeout: Duration) -> Result<TcpStream, HttpError> {
    let addrs: Vec<_> = (host, port)
        .to_socket_addrs()
        .map_err(|e| HttpError::Connect(format!("DNS {host}: {e}")))?
        .collect();
    if addrs.is_empty() {
        return Err(HttpError::Connect(format!("DNS {host}: no addresses")));
    }
    let mut last = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, timeout) {
            Ok(s) => return Ok(s),
            Err(e) => last = Some(e),
        }
    }
    Err(HttpError::Connect(format!(
        "{host}:{port}: {}",
        last.map(|e| e.to_string()).unwrap_or_default()
    )))
}

/// Read up to and including the empty line that ends an HTTP head, byte by
/// byte so that nothing behind it is taken.
pub(crate) fn read_head_bytes(r: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") && !head.ends_with(b"\n\n") {
        if r.read(&mut byte)? == 0 || head.len() > 32 * 1024 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        head.push(byte[0]);
    }
    Ok(head)
}

/// Open a CONNECT tunnel through an HTTP proxy to `host:port` (for HTTPS).
fn tunnel(
    tcp: &mut TcpStream,
    proxy: &Proxy,
    host: &Host<&str>,
    port: u16,
) -> Result<(), HttpError> {
    let req = format!(
        "CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\nUser-Agent: {}\r\n{}\r\n",
        crate::USER_AGENT,
        proxy.auth_header()
    );
    tcp.write_all(req.as_bytes())?;
    let head = read_head_bytes(tcp)
        .map_err(|e| HttpError::Proxy(format!("no answer to CONNECT ({e})")))?;
    let text = String::from_utf8_lossy(&head);
    let code = text
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    match code {
        200..=299 => Ok(()),
        407 => Err(HttpError::ProxyLogin),
        c => Err(HttpError::Proxy(format!("refused the connection ({c})"))),
    }
}

/// Ask a SOCKS5 proxy (RFC 1928) for a connection to `host:port`. Names are
/// passed on as they are, for the proxy to resolve.
fn socks5(
    tcp: &mut TcpStream,
    proxy: &Proxy,
    host: &Host<&str>,
    port: u16,
) -> Result<(), HttpError> {
    let broken = |e: io::Error| HttpError::Proxy(format!("no SOCKS5 answer ({e})"));
    let user = proxy.user.as_deref().filter(|u| !u.is_empty());

    const NONE: u8 = 0;
    const LOGIN: u8 = 2;
    let hello: &[u8] = if user.is_some() {
        &[5, 2, NONE, LOGIN]
    } else {
        &[5, 1, NONE]
    };
    tcp.write_all(hello)?;
    let mut answer = [0u8; 2];
    tcp.read_exact(&mut answer).map_err(broken)?;
    if answer[0] != 5 {
        return Err(HttpError::Proxy("not a SOCKS5 server".into()));
    }
    match (answer[1], user) {
        (NONE, _) => {}
        (LOGIN, Some(user)) => {
            let password = proxy.password.as_deref().unwrap_or("");
            let (Ok(ul), Ok(pl)) = (u8::try_from(user.len()), u8::try_from(password.len())) else {
                return Err(HttpError::ProxyLogin);
            };
            let mut msg = vec![1, ul];
            msg.extend(user.as_bytes());
            msg.push(pl);
            msg.extend(password.as_bytes());
            tcp.write_all(&msg)?;
            tcp.read_exact(&mut answer).map_err(broken)?;
            if answer[1] != 0 {
                return Err(HttpError::ProxyLogin);
            }
        }
        // "no acceptable methods": it wants a login we do not have
        _ => return Err(HttpError::ProxyLogin),
    }

    let mut msg = vec![5, 1, 0];
    match host {
        Host::Domain(d) => {
            let len = u8::try_from(d.len())
                .map_err(|_| HttpError::Url(format!("{d}: host name too long")))?;
            msg.push(3);
            msg.push(len);
            msg.extend(d.as_bytes());
        }
        Host::Ipv4(a) => {
            msg.push(1);
            msg.extend(a.octets());
        }
        Host::Ipv6(a) => {
            msg.push(4);
            msg.extend(a.octets());
        }
    }
    msg.extend(port.to_be_bytes());
    tcp.write_all(&msg)?;

    let mut head = [0u8; 4];
    tcp.read_exact(&mut head).map_err(broken)?;
    if head[1] != 0 {
        let why = match head[1] {
            2 => "not allowed by its rules",
            3 => "network unreachable",
            4 => "host unreachable",
            5 => "connection refused",
            6 => "timed out",
            8 => "address type not supported",
            _ => "general failure",
        };
        return Err(HttpError::Proxy(format!("{host}:{port}: {why}")));
    }
    // the address it uses, of no interest
    let len = match head[3] {
        1 => 4,
        4 => 16,
        3 => {
            let mut l = [0u8; 1];
            tcp.read_exact(&mut l).map_err(broken)?;
            usize::from(l[0])
        }
        _ => return Err(HttpError::Proxy("malformed SOCKS5 answer".into())),
    };
    let mut rest = vec![0u8; len + 2];
    tcp.read_exact(&mut rest).map_err(broken)?;
    Ok(())
}

/// `true` if `host` is an IP address in `network/bits`. Networks may be
/// shortened as macOS does it ("169.254/16").
pub(crate) fn in_network(host: &str, network: &str, bits: &str) -> bool {
    let (Ok(ip), Ok(bits)) = (host.parse::<IpAddr>(), bits.parse::<u32>()) else {
        return false;
    };
    match ip {
        IpAddr::V4(ip) => {
            let mut full = network.trim_end_matches('.').to_string();
            while full.matches('.').count() < 3 {
                full.push_str(".0");
            }
            let Ok(net) = full.parse::<std::net::Ipv4Addr>() else {
                return false;
            };
            let mask = u32::MAX.checked_shl(32 - bits.min(32)).unwrap_or(0);
            u32::from(ip) & mask == u32::from(net) & mask
        }
        IpAddr::V6(ip) => {
            let Ok(net) = network.parse::<std::net::Ipv6Addr>() else {
                return false;
            };
            let mask = u128::MAX.checked_shl(128 - bits.min(128)).unwrap_or(0);
            u128::from(ip) & mask == u128::from(net) & mask
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc4648() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"user:pass"), "dXNlcjpwYXNz");
    }

    #[test]
    fn parses_proxy_addresses() {
        let p = |t| Proxy::parse(t, ProxyKind::Http);
        let plain = p("proxy.example:3128").unwrap();
        assert_eq!(
            (plain.kind, plain.host.as_str(), plain.port, plain.user),
            (ProxyKind::Http, "proxy.example", 3128, None)
        );
        let full = p("socks5h://jan%40firma:a%3Ab@10.0.0.1:1081/").unwrap();
        assert_eq!(full.kind, ProxyKind::Socks5);
        assert_eq!((full.host.as_str(), full.port), ("10.0.0.1", 1081));
        assert_eq!(full.user.as_deref(), Some("jan@firma"));
        assert_eq!(full.password.as_deref(), Some("a:b"));
        assert_eq!(p("http://proxy.example").unwrap().port, 80);
        assert_eq!(p("socks://proxy.example").unwrap().port, 1080);
        assert_eq!(p("http://[::1]:8080").unwrap().host, "::1");
        for bad in ["", "http://", "socks4://a:1", "a:0", "a:x", "a b:1"] {
            assert!(p(bad).is_none(), "{bad}");
        }
        // passwords stay out of logs
        assert!(!format!("{:?}", p("http://u:secret@a:1")).contains("secret"));
    }

    #[test]
    fn networks() {
        assert!(in_network("10.1.2.3", "10.0.0.0", "8"));
        assert!(!in_network("11.1.2.3", "10.0.0.0", "8"));
        assert!(in_network("169.254.7.7", "169.254", "16"));
        assert!(in_network("8.8.8.8", "0.0.0.0", "0"));
        assert!(in_network("fe80::1", "fe80::", "10"));
        assert!(!in_network("radio.example", "10.0.0.0", "8"));
    }
}
