//! A small proxy on this computer, for FFmpeg.
//!
//! FFmpeg opens HLS stations itself. It speaks only to HTTP proxies and knows
//! nothing about SOCKS5, exceptions, configuration scripts or our settings.
//! It is therefore pointed at this relay, which takes every connection the
//! same way as the rest of the program (`proxy::open`). The relay listens on
//! 127.0.0.1 only, and only answers who knows the random key of this run.

use std::io::{self, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::sync::Mutex;
use std::time::Duration;

use url::Url;

use crate::http::HttpError;
use crate::proxy::{self, Link, ProxyMode};
use crate::system_proxy;

const USER: &str = "radiopyra";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
/// Silence after which a connection is given up.
const READ_TIMEOUT: Duration = Duration::from_secs(30);

static ADDRESS: Mutex<Option<String>> = Mutex::new(None);

/// What to give FFmpeg as `http_proxy`; `None` if it may connect by itself.
/// An error means it must not connect at all: it would bypass the proxy.
pub fn url_for_ffmpeg() -> io::Result<Option<String>> {
    let needed = match proxy::mode() {
        // FFmpeg would follow this variable even if the user wants no proxy
        ProxyMode::Direct => std::env::var_os("http_proxy").is_some(),
        ProxyMode::System => {
            std::env::var_os("http_proxy").is_some() || !system_proxy::current().is_direct()
        }
        ProxyMode::Manual(_) => true,
    };
    if !needed {
        return Ok(None);
    }
    let mut address = ADDRESS.lock().unwrap_or_else(|e| e.into_inner());
    if address.is_none() {
        *address = Some(start()?);
    }
    Ok(address.clone())
}

fn start() -> io::Result<String> {
    let mut key = [0u8; 16];
    rustls::crypto::ring::default_provider()
        .secure_random
        .fill(&mut key)
        .map_err(|_| io::Error::other("no random numbers"))?;
    let key: String = key.iter().map(|b| format!("{b:02x}")).collect();
    let auth = format!(
        "Basic {}",
        proxy::base64(format!("{USER}:{key}").as_bytes())
    );

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    std::thread::Builder::new()
        .name("proxy relay".into())
        .spawn(move || {
            for client in listener.incoming() {
                match client {
                    Ok(c) => {
                        let auth = auth.clone();
                        std::thread::spawn(move || {
                            let _ = serve(c, &auth);
                        });
                    }
                    // out of sockets: do not spin
                    Err(_) => std::thread::sleep(Duration::from_millis(100)),
                }
            }
        })?;
    Ok(format!("http://{USER}:{key}@127.0.0.1:{port}"))
}

fn serve(mut client: TcpStream, auth: &str) -> io::Result<()> {
    client.set_read_timeout(Some(CONNECT_TIMEOUT))?;
    client.set_write_timeout(Some(READ_TIMEOUT))?;
    let _ = client.set_nodelay(true);
    let head = proxy::read_head_bytes(&mut client)?;
    let head = String::from_utf8_lossy(&head);
    let mut lines = head.lines();
    let mut request = lines.next().unwrap_or("").split_whitespace();
    let (method, target) = (request.next().unwrap_or(""), request.next().unwrap_or(""));
    let headers: Vec<(&str, &str)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim(), v.trim()))
        .collect();

    let allowed = headers
        .iter()
        .any(|(k, v)| k.eq_ignore_ascii_case("proxy-authorization") && *v == auth);
    if !allowed {
        // FFmpeg sends the key only when asked for it
        return answer(
            &mut client,
            "407 Proxy Authentication Required",
            "Proxy-Authenticate: Basic realm=\"RadioPyra\"\r\n",
        );
    }

    let connect = method == "CONNECT";
    let url = Url::parse(&if connect {
        format!("https://{target}/")
    } else {
        target.to_string()
    });
    let Some(url) = url.ok().filter(|u| connect || u.scheme() == "http") else {
        return answer(&mut client, "400 Bad Request", "");
    };
    let mut link = match proxy::open(&url, CONNECT_TIMEOUT, READ_TIMEOUT, None) {
        Ok(l) => l,
        Err(HttpError::ProxyLogin) => return answer(&mut client, "403 Proxy Login Failed", ""),
        Err(_) => return answer(&mut client, "502 Bad Gateway", ""),
    };
    if connect {
        client.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")?;
    } else {
        let request = plain_request(method, &url, &headers, &link);
        link.tcp.write_all(request.as_bytes())?;
    }
    // the client says no more until it closes the connection
    client.set_read_timeout(None)?;
    pipe(client, link.tcp)
}

fn answer(client: &mut TcpStream, status: &str, header: &str) -> io::Result<()> {
    client.write_all(
        format!("HTTP/1.1 {status}\r\n{header}Content-Length: 0\r\nConnection: close\r\n\r\n")
            .as_bytes(),
    )?;
    client.shutdown(Shutdown::Write)
}

/// The request as the next hop wants it: with the whole address for an HTTP
/// proxy, with the path alone for the server itself.
fn plain_request(method: &str, url: &Url, headers: &[(&str, &str)], link: &Link) -> String {
    let mut path = url.path().to_string();
    if let Some(q) = url.query() {
        path.push('?');
        path.push_str(q);
    }
    let mut out = match &link.forward {
        Some(p) => format!(
            "{method} http://{}{path} HTTP/1.1\r\n{}",
            url.authority().rsplit('@').next().unwrap_or(""),
            p.auth_header()
        ),
        None => format!("{method} {path} HTTP/1.1\r\n"),
    };
    for (k, v) in headers {
        let ours = k.to_ascii_lowercase();
        if !ours.starts_with("proxy-") && ours != "connection" {
            out.push_str(&format!("{k}: {v}\r\n"));
        }
    }
    out.push_str("Connection: close\r\n\r\n");
    out
}

/// Pass bytes both ways until either side is done.
fn pipe(client: TcpStream, server: TcpStream) -> io::Result<()> {
    let (mut c2, mut s2) = (client.try_clone()?, server.try_clone()?);
    let up = std::thread::spawn(move || {
        let _ = io::copy(&mut c2, &mut s2);
        // a client that went away ends the download at once
        let _ = s2.shutdown(Shutdown::Both);
    });
    let (mut client, mut server) = (client, server);
    let _ = io::copy(&mut server, &mut client);
    let _ = client.shutdown(Shutdown::Both);
    let _ = server.shutdown(Shutdown::Both);
    let _ = up.join();
    Ok(())
}
