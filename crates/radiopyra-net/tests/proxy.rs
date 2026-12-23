//! Requests through real (local) proxies. "radio.test" exists only for the
//! proxies here, so a request that bypassed them would fail.
//!
//! One test, because the proxy in force is one for the whole program.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use radiopyra_net::http::{self, HttpError, RequestOptions};
use radiopyra_net::proxy::{self, Proxy, ProxyKind, ProxyMode};
use radiopyra_net::relay;

/// Serve every connection on a new port with `f`.
fn server(f: impl Fn(TcpStream) + Send + Sync + 'static) -> u16 {
    let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = l.local_addr().unwrap().port();
    let f = std::sync::Arc::new(f);
    thread::spawn(move || {
        for c in l.incoming().flatten() {
            let f = f.clone();
            thread::spawn(move || f(c));
        }
    });
    port
}

fn head(c: &mut TcpStream) -> String {
    let mut h = Vec::new();
    let mut b = [0u8; 1];
    while !h.ends_with(b"\r\n\r\n") && c.read(&mut b).unwrap_or(0) == 1 {
        h.push(b[0]);
    }
    String::from_utf8(h).unwrap()
}

fn join(a: TcpStream, b: TcpStream) {
    let (mut a2, mut b2) = (a.try_clone().unwrap(), b.try_clone().unwrap());
    let t = thread::spawn(move || {
        let _ = std::io::copy(&mut a2, &mut b2);
    });
    let (mut a, mut b) = (a, b);
    let _ = std::io::copy(&mut b, &mut a);
    let _ = a.shutdown(std::net::Shutdown::Both);
    let _ = t.join();
}

/// SOCKS5 proxy for user "jan", password "tajne"; reports where it is sent.
fn socks_proxy(radio: u16, seen: Sender<String>) -> u16 {
    server(move |mut c| {
        let mut b = [0u8; 2];
        c.read_exact(&mut b).unwrap();
        let mut methods = vec![0u8; b[1].into()];
        c.read_exact(&mut methods).unwrap();
        if !methods.contains(&2) {
            let _ = c.write_all(&[5, 0xff]);
            return;
        }
        c.write_all(&[5, 2]).unwrap();
        c.read_exact(&mut b).unwrap();
        let mut user = vec![0u8; b[1].into()];
        c.read_exact(&mut user).unwrap();
        c.read_exact(&mut b[..1]).unwrap();
        let mut password = vec![0u8; b[0].into()];
        c.read_exact(&mut password).unwrap();
        let ok = user == b"jan" && password == b"tajne";
        c.write_all(&[1, u8::from(!ok)]).unwrap();
        if !ok {
            return;
        }
        let mut r = [0u8; 5];
        c.read_exact(&mut r).unwrap();
        assert_eq!(r[..4], [5, 1, 0, 3], "a name, not an address");
        let mut name = vec![0u8; usize::from(r[4]) + 2];
        c.read_exact(&mut name).unwrap();
        let port = name.split_off(name.len() - 2);
        let name = String::from_utf8(name).unwrap();
        let port = u16::from_be_bytes([port[0], port[1]]);
        seen.send(format!("{name}:{port}")).unwrap();
        if name != "radio.test" {
            let _ = c.write_all(&[5, 4, 0, 1, 0, 0, 0, 0, 0, 0]);
            return;
        }
        c.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).unwrap();
        join(c, TcpStream::connect((Ipv4Addr::LOCALHOST, radio)).unwrap());
    })
}

/// HTTP proxy for the same user; forwards plain requests, tunnels CONNECT.
fn http_proxy(radio: u16, seen: Sender<String>) -> u16 {
    server(move |mut c| {
        let h = head(&mut c);
        let first = h.lines().next().unwrap().to_string();
        if !h.contains("Proxy-Authorization: Basic amFuOnRham5l\r\n") {
            let _ = c.write_all(b"HTTP/1.1 407 Login\r\nContent-Length: 0\r\n\r\n");
            return;
        }
        seen.send(first.clone()).unwrap();
        let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, radio)).unwrap();
        if first.starts_with("CONNECT") {
            c.write_all(b"HTTP/1.1 200 OK\r\n\r\n").unwrap();
        } else {
            let path = first.split("radio.test:8000").nth(1).unwrap();
            write!(s, "GET {path}\r\n\r\n").unwrap();
        }
        join(c, s);
    })
}

fn get(url: &str) -> Result<String, HttpError> {
    let opts = RequestOptions {
        connect_timeout: Duration::from_secs(3),
        read_timeout: Duration::from_secs(1),
        ..Default::default()
    };
    let mut text = String::new();
    http::get(url, &opts, None)?
        .body
        .read_to_string(&mut text)?;
    Ok(text)
}

fn manual(kind: ProxyKind, port: u16, login: Option<(&str, &str)>) -> ProxyMode {
    ProxyMode::Manual(Proxy {
        kind,
        host: "127.0.0.1".into(),
        port,
        user: login.map(|l| l.0.into()),
        password: login.map(|l| l.1.into()),
    })
}

/// What FFmpeg does with the address it is given: ask, and ask again with
/// the key when told to.
fn like_ffmpeg(relay: &str, request: &str, inside: &str) -> String {
    let address = relay.strip_prefix("http://").unwrap();
    let (login, address) = address.split_once('@').unwrap();
    let ask = |auth: &str| {
        let mut c = TcpStream::connect(address).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        write!(c, "{request} HTTP/1.1\r\nHost: radio.test\r\n{auth}\r\n").unwrap();
        c
    };
    let refused = head(&mut ask(""));
    assert!(refused.starts_with("HTTP/1.1 407 "), "{refused}");
    assert!(refused.contains("Proxy-Authenticate: Basic"));
    let wrong = head(&mut ask("Proxy-Authorization: Basic eDp5\r\n"));
    assert!(wrong.starts_with("HTTP/1.1 407 "), "{wrong}");

    let mut c = ask(&format!(
        "Proxy-Authorization: Basic {}\r\n",
        base64(login.as_bytes())
    ));
    let mut text = String::new();
    if !inside.is_empty() {
        assert!(head(&mut c).starts_with("HTTP/1.1 200 "));
        write!(c, "{inside}").unwrap();
    }
    c.read_to_string(&mut text).unwrap();
    text
}

fn base64(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in data.chunks(3) {
        let n = c.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - c.len()));
        for i in 0..4 {
            let digit = T[(n >> (18 - 6 * i) & 63) as usize] as char;
            out.push(if i <= c.len() { digit } else { '=' });
        }
    }
    out
}

fn nothing_more(seen: &Receiver<String>) {
    assert!(seen.try_recv().is_err());
}

#[test]
fn everything_goes_through_the_proxy() {
    // an old SHOUTcast server that repeats what it was asked for
    let radio = server(|mut c| {
        let h = head(&mut c);
        assert!(!h.to_ascii_lowercase().contains("proxy-"), "{h}");
        let first = h.lines().next().unwrap_or("").to_string();
        let _ = write!(c, "ICY 200 OK\r\nicy-name:Test\r\n\r\n{first}");
    });
    let (tx, seen) = channel();
    let socks = socks_proxy(radio, tx.clone());
    let web = http_proxy(radio, tx);
    let login = Some(("jan", "tajne"));
    let url = "http://radio.test:8000/live?x=1";

    // no proxy: the name does not exist
    assert!(matches!(get(url), Err(HttpError::Connect(_))));
    assert_eq!(relay::url_for_ffmpeg().unwrap(), None);

    // SOCKS5: the proxy gets the name and resolves it
    proxy::set_mode(manual(ProxyKind::Socks5, socks, login));
    assert_eq!(get(url).unwrap(), "GET /live?x=1 HTTP/1.1");
    assert_eq!(seen.recv().unwrap(), "radio.test:8000");
    let error = get("http://other.test/").unwrap_err().to_string();
    assert_eq!(error, "proxy: other.test:80: host unreachable");
    assert_eq!(seen.recv().unwrap(), "other.test:80");
    let relay = relay::url_for_ffmpeg().unwrap().unwrap();
    let plain = like_ffmpeg(&relay, &format!("GET {url}"), "");
    assert!(plain.ends_with("GET /live?x=1 HTTP/1.1"), "{plain}");
    assert_eq!(seen.recv().unwrap(), "radio.test:8000");
    let request = "GET /seg.ts HTTP/1.1\r\n\r\n";
    let inside = like_ffmpeg(&relay, "CONNECT radio.test:443", request);
    assert!(inside.ends_with("GET /seg.ts HTTP/1.1"), "{inside}");
    assert_eq!(seen.recv().unwrap(), "radio.test:443");

    // missing or wrong login
    for l in [None, Some(("jan", "zle"))] {
        proxy::set_mode(manual(ProxyKind::Socks5, socks, l));
        assert!(matches!(get(url), Err(HttpError::ProxyLogin)));
        proxy::set_mode(manual(ProxyKind::Http, web, l));
        assert!(matches!(get(url), Err(HttpError::ProxyLogin)));
        let tls = get("https://radio.test/");
        assert!(matches!(tls, Err(HttpError::ProxyLogin)));
    }
    nothing_more(&seen);

    // HTTP proxy: plain requests forwarded, encrypted ones tunnelled
    proxy::set_mode(manual(ProxyKind::Http, web, login));
    assert_eq!(get(url).unwrap(), "GET /live?x=1 HTTP/1.1");
    assert_eq!(seen.recv().unwrap(), format!("GET {url} HTTP/1.1"));
    assert!(matches!(get("https://radio.test/"), Err(HttpError::Tls(_))));
    // twice: with the bundled roots, then with the system's verifier
    for _ in 0..2 {
        assert_eq!(seen.recv().unwrap(), "CONNECT radio.test:443 HTTP/1.1");
    }
    assert_eq!(relay::url_for_ffmpeg().unwrap().unwrap(), relay);
    let plain = like_ffmpeg(&relay, &format!("GET {url}"), "");
    assert!(plain.ends_with("GET /live?x=1 HTTP/1.1"), "{plain}");
    assert_eq!(seen.recv().unwrap(), format!("GET {url} HTTP/1.1"));

    // this computer is reached without the proxy
    assert!(get(&format!("http://127.0.0.1:{radio}/")).is_ok());
    assert!(get(&format!("http://localhost:{radio}/")).is_ok());
    nothing_more(&seen);

    // a proxy that is not there stops everything; nothing goes around it
    let gone = {
        let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        l.local_addr().unwrap().port()
    };
    proxy::set_mode(manual(ProxyKind::Http, gone, None));
    assert!(matches!(
        get("http://example.com/"),
        Err(HttpError::Proxy(_))
    ));

    // connections wait for a choice that takes its time ...
    let slow = manual(ProxyKind::Socks5, socks, login);
    proxy::set_mode_later(move || {
        thread::sleep(Duration::from_millis(300));
        slow
    });
    assert!(get(url).is_ok());
    seen.recv().unwrap();
    // ... and a newer choice wins over it
    proxy::set_mode_later(|| {
        thread::sleep(Duration::from_millis(300));
        ProxyMode::System
    });
    proxy::set_mode(ProxyMode::Direct);
    assert_eq!(proxy::mode(), ProxyMode::Direct);
}
