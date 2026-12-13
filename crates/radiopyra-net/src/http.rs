//! Minimal blocking HTTP/1.1 client for radio streams.
//!
//! General-purpose clients (hyper, ureq) reject the `ICY 200 OK` status line
//! that SHOUTcast v1 servers still send, and they hide the raw byte stream we
//! need for ICY metadata and recording. This client does just enough HTTP:
//! GET, redirects, chunked bodies, HTTPS via rustls, and timeouts.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

use url::Url;

use crate::cancel::Cancel;

#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    #[error("invalid URL: {0}")]
    Url(String),
    #[error("unsupported scheme: {0}")]
    Scheme(String),
    #[error("cannot connect: {0}")]
    Connect(String),
    #[error("TLS error: {0}")]
    Tls(String),
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("malformed response: {0}")]
    Protocol(String),
    #[error("HTTP status {0}")]
    Status(u16),
    #[error("too many redirects")]
    TooManyRedirects,
    #[error("cancelled")]
    Cancelled,
}

/// HTTP proxy used for every request (streams, playlists, database).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proxy {
    pub host: String,
    pub port: u16,
    /// Basic authentication, if the proxy needs it.
    pub user: Option<String>,
    pub password: Option<String>,
}

static PROXY: RwLock<Option<Proxy>> = RwLock::new(None);

/// Route all requests through `proxy` (`None` = direct connection).
pub fn set_proxy(proxy: Option<Proxy>) {
    *PROXY.write().unwrap_or_else(|e| e.into_inner()) = proxy;
}

fn current_proxy() -> Option<Proxy> {
    PROXY.read().unwrap_or_else(|e| e.into_inner()).clone()
}

impl Proxy {
    fn auth_header(&self) -> String {
        match &self.user {
            Some(u) if !u.is_empty() => format!(
                "Proxy-Authorization: Basic {}\r\n",
                base64(format!("{u}:{}", self.password.as_deref().unwrap_or("")).as_bytes())
            ),
            _ => String::new(),
        }
    }
}

fn base64(data: &[u8]) -> String {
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

/// Open a CONNECT tunnel through the proxy to `host:port` (for HTTPS).
fn tunnel(tcp: &mut TcpStream, proxy: &Proxy, host: &str, port: u16) -> Result<(), HttpError> {
    let req = format!(
        "CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\nUser-Agent: {}\r\n{}\r\n",
        crate::USER_AGENT,
        proxy.auth_header()
    );
    tcp.write_all(req.as_bytes())?;
    // read the answer byte by byte so nothing of the tunnel is consumed
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") && !head.ends_with(b"\n\n") {
        if tcp.read(&mut byte)? == 0 || head.len() > 16 * 1024 {
            return Err(HttpError::Connect("proxy closed the connection".into()));
        }
        head.push(byte[0]);
    }
    let text = String::from_utf8_lossy(&head);
    let code = text
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    match code {
        200..=299 => Ok(()),
        407 => Err(HttpError::Connect(
            "proxy: authentication required (407)".into(),
        )),
        c => Err(HttpError::Connect(format!(
            "proxy refused the connection ({c})"
        ))),
    }
}

#[derive(Debug, Clone)]
pub struct RequestOptions {
    /// Send `Icy-MetaData: 1` so the server interleaves stream titles.
    pub icy_metadata: bool,
    pub connect_timeout: Duration,
    pub read_timeout: Duration,
    pub max_redirects: u8,
    /// Check certificates with the operating system's verifier (it fetches
    /// missing intermediates and checks revocation). `false` uses only the
    /// bundled Mozilla roots: right for many short requests to changing
    /// hosts (cover images), where Windows would fetch and keep in memory a
    /// revocation list of ~150 kB for nearly every new server.
    pub os_verifier: bool,
}

impl Default for RequestOptions {
    fn default() -> Self {
        Self {
            icy_metadata: true,
            connect_timeout: Duration::from_secs(8),
            read_timeout: Duration::from_secs(10),
            max_redirects: 10,
            os_verifier: true,
        }
    }
}

pub struct Response {
    pub status: u16,
    /// URL after following redirects.
    pub url: Url,
    /// `true` when the server answered with `ICY 200 OK` (SHOUTcast v1).
    pub icy_status_line: bool,
    headers: Vec<(String, String)>,
    pub body: Box<dyn Read + Send>,
}

impl Response {
    /// Case-insensitive header lookup (first match).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// Lower-cased MIME type without parameters.
    pub fn content_type(&self) -> Option<String> {
        self.header("content-type")
            .map(|v| {
                v.split(';')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase()
            })
            .filter(|v| !v.is_empty())
    }

    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }
}

enum Conn {
    Plain(TcpStream),
    Tls(Box<rustls::StreamOwned<rustls::ClientConnection, TcpStream>>),
}

impl Read for Conn {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Conn::Plain(s) => s.read(buf),
            Conn::Tls(s) => match s.read(buf) {
                // Many streaming servers drop the TCP connection without a TLS
                // close_notify; treat that as a normal end of stream.
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Ok(0),
                other => other,
            },
        }
    }
}

impl Write for Conn {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Conn::Plain(s) => s.write(buf),
            Conn::Tls(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Conn::Plain(s) => s.flush(),
            Conn::Tls(s) => s.flush(),
        }
    }
}

/// TLS configuration.
///
/// Certificates are verified by the operating system (Windows CryptoAPI,
/// macOS Security framework, system store on Linux) via
/// `rustls-platform-verifier`. Radio servers often send incomplete
/// certificate chains; the OS verifier fetches missing intermediates like a
/// browser does, while a bare Mozilla root list rejects them. If the platform
/// verifier cannot be created, fall back to the bundled Mozilla roots.
/// Requests with `os_verifier: false` always use the bundled roots.
fn tls_config(os_verifier: bool) -> Arc<rustls::ClientConfig> {
    use rustls_platform_verifier::BuilderVerifierExt;
    static OS: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    static BUNDLED: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    let builder = || {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("ring provider supports default TLS versions")
    };
    let bundled = || {
        builder()
            .with_root_certificates(rustls::RootCertStore {
                roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
            })
            .with_no_client_auth()
    };
    if !os_verifier {
        return BUNDLED.get_or_init(|| Arc::new(bundled())).clone();
    }
    OS.get_or_init(|| {
        Arc::new(match builder().with_platform_verifier() {
            Ok(b) => b.with_no_client_auth(),
            Err(_) => bundled(),
        })
    })
    .clone()
}

/// Perform a GET request, following redirects.
pub fn get(
    url: &str,
    opts: &RequestOptions,
    cancel: Option<&Arc<Cancel>>,
) -> Result<Response, HttpError> {
    let mut current = parse_url(url)?;
    for _ in 0..=opts.max_redirects {
        if cancel.is_some_and(|c| c.is_cancelled()) {
            return Err(HttpError::Cancelled);
        }
        let resp = get_once(&current, opts, cancel)?;
        if matches!(resp.status, 301 | 302 | 303 | 307 | 308) {
            let loc = resp
                .header("location")
                .ok_or_else(|| HttpError::Protocol("redirect without Location".into()))?;
            current = current
                .join(loc.trim())
                .map_err(|e| HttpError::Url(format!("{loc}: {e}")))?;
            continue;
        }
        if resp.status >= 400 {
            return Err(HttpError::Status(resp.status));
        }
        return Ok(resp);
    }
    Err(HttpError::TooManyRedirects)
}

fn parse_url(url: &str) -> Result<Url, HttpError> {
    let mut u = Url::parse(url.trim()).map_err(|e| HttpError::Url(format!("{url}: {e}")))?;
    // Some directories still list `icy://` or `icyx://` URLs; they are plain HTTP.
    if matches!(u.scheme(), "icy" | "icyx") {
        let rest = &u.as_str()[u.scheme().len()..];
        u = Url::parse(&format!("http{rest}")).map_err(|e| HttpError::Url(e.to_string()))?;
    }
    Ok(u)
}

fn get_once(
    url: &Url,
    opts: &RequestOptions,
    cancel: Option<&Arc<Cancel>>,
) -> Result<Response, HttpError> {
    let tls = match url.scheme() {
        "http" => false,
        "https" => true,
        other => return Err(HttpError::Scheme(other.to_string())),
    };
    let host = url
        .host_str()
        .ok_or_else(|| HttpError::Url(format!("{url}: no host")))?
        .to_string();
    let port = url
        .port_or_known_default()
        .unwrap_or(if tls { 443 } else { 80 });

    let proxy = current_proxy();
    let mut tcp = match &proxy {
        Some(p) => connect(&p.host, p.port, opts.connect_timeout)?,
        None => connect(&host, port, opts.connect_timeout)?,
    };
    tcp.set_read_timeout(Some(opts.read_timeout))?;
    tcp.set_write_timeout(Some(opts.read_timeout))?;
    let _ = tcp.set_nodelay(true);
    if let Some(c) = cancel
        && let Ok(clone) = tcp.try_clone()
    {
        c.register_socket(clone);
    }

    if tls && let Some(p) = &proxy {
        tunnel(&mut tcp, p, &host, port)?;
    }
    let mut conn = if tls {
        let name = rustls::pki_types::ServerName::try_from(host.clone())
            .map_err(|e| HttpError::Tls(format!("bad server name {host}: {e}")))?;
        let mut client = rustls::ClientConnection::new(tls_config(opts.os_verifier), name)
            .map_err(|e| HttpError::Tls(e.to_string()))?;
        let mut tcp = tcp;
        while client.is_handshaking() {
            client
                .complete_io(&mut tcp)
                .map_err(|e| HttpError::Tls(e.to_string()))?;
        }
        Conn::Tls(Box::new(rustls::StreamOwned::new(client, tcp)))
    } else {
        Conn::Plain(tcp)
    };

    let mut path = url.path().to_string();
    if path.is_empty() {
        path.push('/');
    }
    if let Some(q) = url.query() {
        path.push('?');
        path.push_str(q);
    }
    let host_header = match url.port() {
        Some(p) => format!("{host}:{p}"),
        None => host.clone(),
    };
    // a plain-HTTP request through a proxy names the whole URL
    let mut proxy_auth = String::new();
    if !tls && let Some(p) = &proxy {
        path = format!("http://{host_header}{path}");
        proxy_auth = p.auth_header();
    }
    let mut req = format!(
        "GET {path} HTTP/1.1\r\nHost: {host_header}\r\nUser-Agent: {}\r\nAccept: */*\r\nConnection: close\r\n",
        crate::USER_AGENT
    );
    req.push_str(&proxy_auth);
    if opts.icy_metadata {
        req.push_str("Icy-MetaData: 1\r\n");
    }
    req.push_str("\r\n");
    conn.write_all(req.as_bytes())?;
    conn.flush()?;

    let mut reader = BufReader::with_capacity(64 * 1024, conn);
    let (status, icy_status_line, headers) = read_head(&mut reader)?;

    let chunked = headers.iter().any(|(k, v)| {
        k.eq_ignore_ascii_case("transfer-encoding") && v.to_ascii_lowercase().contains("chunked")
    });
    let body: Box<dyn Read + Send> = if chunked {
        Box::new(ChunkedReader::new(reader))
    } else {
        Box::new(reader)
    };

    Ok(Response {
        status,
        url: url.clone(),
        icy_status_line,
        headers,
        body,
    })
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

type Head = (u16, bool, Vec<(String, String)>);

/// Read the status line and headers. Accepts `HTTP/1.x` and `ICY`, and both
/// CRLF and bare LF line endings.
fn read_head<R: BufRead>(r: &mut R) -> Result<Head, HttpError> {
    const MAX_HEAD: usize = 64 * 1024;
    let mut total = 0usize;
    let mut line = Vec::new();

    let mut next_line = |r: &mut R, line: &mut Vec<u8>| -> Result<String, HttpError> {
        line.clear();
        let n = r.read_until(b'\n', line)?;
        if n == 0 {
            return Err(HttpError::Protocol(
                "connection closed before headers".into(),
            ));
        }
        total += n;
        if total > MAX_HEAD {
            return Err(HttpError::Protocol("headers too large".into()));
        }
        Ok(String::from_utf8_lossy(line)
            .trim_end_matches(['\r', '\n'])
            .to_string())
    };

    let status_line = next_line(r, &mut line)?;
    let mut parts = status_line.split_whitespace();
    let proto = parts.next().unwrap_or("");
    let icy = proto.eq_ignore_ascii_case("ICY");
    if !icy && !proto.starts_with("HTTP/") {
        return Err(HttpError::Protocol(format!(
            "unexpected status line: {:.60}",
            status_line
        )));
    }
    let status: u16 = parts
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| HttpError::Protocol(format!("bad status line: {status_line:.60}")))?;

    let mut headers = Vec::new();
    loop {
        let l = next_line(r, &mut line)?;
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    Ok((status, icy, headers))
}

/// Decoder for `Transfer-Encoding: chunked` bodies.
struct ChunkedReader<R: BufRead> {
    inner: R,
    remaining: u64,
    done: bool,
}

impl<R: BufRead> ChunkedReader<R> {
    fn new(inner: R) -> Self {
        Self {
            inner,
            remaining: 0,
            done: false,
        }
    }

    fn next_chunk(&mut self) -> io::Result<()> {
        let mut line = String::new();
        // Skip the CRLF that terminates the previous chunk, if any.
        loop {
            line.clear();
            if self.inner.read_line(&mut line)? == 0 {
                self.done = true;
                return Ok(());
            }
            if !line.trim().is_empty() {
                break;
            }
        }
        let size_str = line.trim().split(';').next().unwrap_or("").trim();
        let size = u64::from_str_radix(size_str, 16)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bad chunk size"))?;
        if size == 0 {
            self.done = true;
        }
        self.remaining = size;
        Ok(())
    }
}

impl<R: BufRead + Send> Read for ChunkedReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        while self.remaining == 0 {
            if self.done {
                return Ok(0);
            }
            self.next_chunk()?;
        }
        let max = buf
            .len()
            .min(usize::try_from(self.remaining).unwrap_or(usize::MAX));
        let n = self.inner.read(&mut buf[..max])?;
        if n == 0 {
            self.done = true;
        }
        self.remaining -= n as u64;
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn parses_icy_status_line() {
        let raw = b"ICY 200 OK\r\nicy-name:Test FM\r\nicy-metaint:16000\r\n\r\nAUDIO";
        let mut r = BufReader::new(Cursor::new(&raw[..]));
        let (status, icy, headers) = read_head(&mut r).unwrap();
        assert_eq!(status, 200);
        assert!(icy);
        assert_eq!(headers[1], ("icy-metaint".into(), "16000".into()));
        let mut rest = String::new();
        r.read_to_string(&mut rest).unwrap();
        assert_eq!(rest, "AUDIO");
    }

    #[test]
    fn parses_bare_lf_headers() {
        let raw = b"HTTP/1.0 200 OK\nContent-Type: audio/mpeg\n\nX";
        let mut r = BufReader::new(Cursor::new(&raw[..]));
        let (status, icy, headers) = read_head(&mut r).unwrap();
        assert_eq!((status, icy), (200, false));
        assert_eq!(headers[0].1, "audio/mpeg");
    }

    #[test]
    fn decodes_chunked_body() {
        let raw = b"4\r\nWiki\r\n5;ext=1\r\npedia\r\n0\r\n\r\n";
        let mut r = ChunkedReader::new(BufReader::new(Cursor::new(&raw[..])));
        let mut out = String::new();
        r.read_to_string(&mut out).unwrap();
        assert_eq!(out, "Wikipedia");
    }
}

#[cfg(test)]
mod proxy_tests {
    #[test]
    fn base64_matches_rfc4648() {
        assert_eq!(super::base64(b""), "");
        assert_eq!(super::base64(b"f"), "Zg==");
        assert_eq!(super::base64(b"fo"), "Zm8=");
        assert_eq!(super::base64(b"foo"), "Zm9v");
        assert_eq!(super::base64(b"user:pass"), "dXNlcjpwYXNz");
    }
}
