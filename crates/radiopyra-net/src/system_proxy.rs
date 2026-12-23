//! The proxy settings of the operating system.
//!
//! * Windows: Settings → Network → Proxy, including configuration scripts
//!   (PAC) and automatic detection (WPAD), both worked out by WinHTTP.
//! * macOS: the network settings, as `scutil --proxy` prints them.
//! * Linux: the usual variables (`http_proxy`, `all_proxy`, `no_proxy`), else
//!   the settings of KDE or of the GNOME family (also Cinnamon, MATE, Xfce).
//!
//! Configuration scripts are JavaScript, which RadioPyra cannot run itself,
//! so they work on Windows only.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use url::{Host, Url};

use crate::proxy::{Proxy, ProxyKind, in_network};

/// How long the settings are remembered: they are asked for with every
/// connection, and people change networks while the program runs.
const FRESH: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SystemProxy {
    pub http: Option<Proxy>,
    pub https: Option<Proxy>,
    /// For everything without a proxy of its own.
    pub other: Option<Proxy>,
    /// Address of a configuration script.
    pub script: Option<String>,
    /// Look for a script in the local network (WPAD).
    pub detect: bool,
    /// Hosts reached directly.
    exceptions: Vec<String>,
    /// "example.com" also stands for its subdomains (not so on Windows and
    /// macOS, where "*.example.com" says it).
    subdomains: bool,
}

impl SystemProxy {
    /// Nothing here can lead to a proxy.
    pub fn is_direct(&self) -> bool {
        self.http.is_none()
            && self.https.is_none()
            && self.other.is_none()
            && self.script.is_none()
            && !self.detect
    }

    /// The fixed proxy for `url`, scripts aside.
    fn fixed(&self, url: &Url) -> Option<&Proxy> {
        let own = match url.scheme() {
            "https" => &self.https,
            _ => &self.http,
        };
        let proxy = own.as_ref().or(self.other.as_ref())?;
        let host = match url.host()? {
            Host::Ipv6(a) => a.to_string(),
            h => h.to_string(),
        };
        let port = url.port_or_known_default().unwrap_or(0);
        let excepted = self
            .exceptions
            .iter()
            .any(|e| is_exception(e, &host, port, self.subdomains));
        (!excepted).then_some(proxy)
    }
}

/// Does the pattern `rule` cover `host`? Understands `*`, `*.example.com`,
/// `192.168.*`, `10.0.0.0/8`, `<local>` (names without a dot) and a port.
fn is_exception(rule: &str, host: &str, port: u16, subdomains: bool) -> bool {
    let rule = rule.trim().to_ascii_lowercase();
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let rule = rule.split_once("://").map_or(rule.as_str(), |(_, r)| r);
    if rule == "<local>" {
        return !host.contains(['.', ':']);
    }
    if let Some((net, bits)) = rule.split_once('/') {
        return in_network(&host, net.trim_matches(['[', ']']), bits);
    }
    let mut rule = rule;
    if (rule.matches(':').count() == 1 || rule.contains("]:"))
        && let Some((r, p)) = rule.rsplit_once(':')
    {
        if p.parse() != Ok(port) {
            return false;
        }
        rule = r;
    }
    let rule = rule.trim_matches(['[', ']']);
    if rule.is_empty() {
        return false;
    }
    if subdomains {
        let base = rule.trim_start_matches('*').trim_start_matches('.');
        if !base.contains('*') {
            return base.is_empty()
                || host == base
                || host
                    .strip_suffix(base)
                    .is_some_and(|rest| rest.ends_with('.'));
        }
    }
    matches_stars(rule, &host)
}

/// `*` stands for any text.
fn matches_stars(pattern: &str, text: &str) -> bool {
    let Some((first, rest)) = pattern.split_once('*') else {
        return pattern == text;
    };
    let Some(mut text) = text.strip_prefix(first) else {
        return false;
    };
    let mut parts: Vec<&str> = rest.split('*').collect();
    let last = parts.pop().unwrap_or("");
    for p in parts {
        match text.find(p) {
            Some(i) => text = &text[i + p.len()..],
            None => return false,
        }
    }
    text.ends_with(last)
}

static CACHE: Mutex<Option<(Instant, Arc<SystemProxy>)>> = Mutex::new(None);

/// The settings now (at most `FRESH` old).
pub fn current() -> Arc<SystemProxy> {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((read, s)) = &*cache
        && read.elapsed() < FRESH
    {
        return s.clone();
    }
    let s = Arc::new(read());
    *cache = Some((Instant::now(), s.clone()));
    s
}

/// The proxy the system wants for `url`.
pub(crate) fn for_url(url: &Url) -> Option<Proxy> {
    let s = current();
    #[cfg(windows)]
    if let Some(answer) = windows::by_script(&s, url) {
        return answer;
    }
    s.fixed(url).cloned()
}

/// Proxies as Windows writes them: `host:port` for everything, or
/// `http=host:port;https=host:port;socks=host:port`.
#[cfg(any(test, windows))]
fn from_windows(list: &str, exceptions: &str) -> SystemProxy {
    let split = |s: &str| -> Vec<String> {
        s.split([';', ' ', '\t', '\r', '\n'])
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect()
    };
    let mut s = SystemProxy {
        exceptions: split(exceptions),
        ..Default::default()
    };
    for entry in split(list) {
        let (slot, address, kind) = match entry.split_once('=') {
            Some((what, a)) => match what.to_ascii_lowercase().as_str() {
                "http" => (&mut s.http, a, ProxyKind::Http),
                "https" => (&mut s.https, a, ProxyKind::Http),
                "socks" => (&mut s.other, a, ProxyKind::Socks5),
                _ => continue,
            },
            None => (&mut s.other, entry.as_str(), ProxyKind::Http),
        };
        // the first one that can be used
        if slot.is_none() {
            *slot = Proxy::parse(address, kind);
        }
    }
    s
}

/// `http_proxy` and its relatives; `None` if none of them is set.
#[cfg(any(test, target_os = "linux"))]
fn from_variables(var: impl Fn(&str) -> Option<String>) -> Option<SystemProxy> {
    let get = |name: &str| {
        var(name)
            .or_else(|| var(&name.to_ascii_uppercase()))
            .filter(|v| !v.trim().is_empty())
    };
    let proxy = |name: &str| get(name).and_then(|v| Proxy::parse(&v, ProxyKind::Http));
    let s = SystemProxy {
        http: proxy("http_proxy"),
        https: proxy("https_proxy"),
        other: proxy("all_proxy"),
        exceptions: get("no_proxy")
            .map(|v| v.split(',').map(|e| e.trim().to_string()).collect())
            .unwrap_or_default(),
        subdomains: true,
        ..Default::default()
    };
    (!s.is_direct()).then_some(s)
}

/// Output of `gsettings list-recursively org.gnome.system.proxy`.
#[cfg(any(test, target_os = "linux"))]
fn from_gsettings(text: &str) -> SystemProxy {
    let value = |schema: &str, key: &str| -> String {
        text.lines()
            .find_map(|l| {
                let l = l.strip_prefix("org.gnome.system.proxy")?;
                l.strip_prefix(schema)?
                    .strip_prefix(' ')?
                    .strip_prefix(key)?
                    .strip_prefix(' ')
            })
            .unwrap_or("")
            .trim()
            .trim_matches('\'')
            .to_string()
    };
    let mut s = SystemProxy {
        subdomains: true,
        exceptions: value("", "ignore-hosts")
            .trim_start_matches("@as ")
            .trim_matches(['[', ']'])
            .split(',')
            .map(|e| e.trim().trim_matches('\'').to_string())
            .filter(|e| !e.is_empty())
            .collect(),
        ..Default::default()
    };
    match value("", "mode").as_str() {
        "manual" => {}
        "auto" => {
            let url = value("", "autoconfig-url");
            s.detect = url.is_empty();
            s.script = Some(url).filter(|u| !u.is_empty());
            return s;
        }
        _ => return SystemProxy::default(),
    }
    let proxy = |schema: &str, kind| {
        let (host, port) = (value(schema, "host"), value(schema, "port"));
        let mut p = Proxy::parse(&format!("{host}:{port}"), kind)?;
        if kind == ProxyKind::Http && value(".http", "use-authentication") == "true" {
            p.user = Some(value(".http", "authentication-user")).filter(|u| !u.is_empty());
            p.password = Some(value(".http", "authentication-password"));
        }
        Some(p)
    };
    s.http = proxy(".http", ProxyKind::Http);
    s.https = proxy(".https", ProxyKind::Http);
    s.other = proxy(".socks", ProxyKind::Socks5);
    s
}

/// KDE's `kioslaverc`.
#[cfg(any(test, target_os = "linux"))]
fn from_kde(text: &str) -> SystemProxy {
    let mut section = "";
    let mut values = Vec::new();
    for l in text.lines().map(str::trim) {
        if l.starts_with('[') {
            section = l;
        } else if section == "[Proxy Settings]"
            && let Some((k, v)) = l.split_once('=')
        {
            values.push((k.trim(), v.trim()));
        }
    }
    let value = |key: &str| {
        values
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map_or("", |(_, v)| *v)
    };
    match value("ProxyType") {
        "1" => {
            // "http://host 8080", in older versions "http://host:8080"
            let proxy = |key, kind| Proxy::parse(&value(key).replacen(' ', ":", 1), kind);
            SystemProxy {
                http: proxy("httpProxy", ProxyKind::Http),
                https: proxy("httpsProxy", ProxyKind::Http),
                other: proxy("socksProxy", ProxyKind::Socks5),
                exceptions: value("NoProxyFor")
                    .split(',')
                    .map(|e| e.trim().to_string())
                    .filter(|e| !e.is_empty())
                    .collect(),
                subdomains: true,
                ..Default::default()
            }
        }
        "2" => SystemProxy {
            script: Some(value("Proxy Config Script").to_string()).filter(|s| !s.is_empty()),
            ..Default::default()
        },
        "3" => SystemProxy {
            detect: true,
            ..Default::default()
        },
        _ => SystemProxy::default(),
    }
}

/// Output of `scutil --proxy`.
#[cfg(any(test, target_os = "macos"))]
fn from_scutil(text: &str) -> SystemProxy {
    let mut exceptions = Vec::new();
    let mut in_list = false;
    let mut values = Vec::new();
    for l in text.lines().map(str::trim) {
        let Some((k, v)) = l.split_once(" : ") else {
            in_list &= l != "}";
            continue;
        };
        if in_list {
            exceptions.push(v.to_string());
        } else if k == "ExceptionsList" {
            in_list = true;
        } else {
            values.push((k, v));
        }
    }
    let value = |key: &str| values.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    let on = |key: &str| value(key) == Some("1");
    let proxy = |name: &str, kind| {
        on(&format!("{name}Enable")).then_some(())?;
        let host = value(&format!("{name}Proxy"))?;
        let port = value(&format!("{name}Port")).unwrap_or("");
        Proxy::parse(&format!("{host}:{port}"), kind)
    };
    if on("ExcludeSimpleHostnames") {
        exceptions.push("<local>".into());
    }
    SystemProxy {
        http: proxy("HTTP", ProxyKind::Http),
        https: proxy("HTTPS", ProxyKind::Http),
        other: proxy("SOCKS", ProxyKind::Socks5),
        script: on("ProxyAutoConfigEnable")
            .then(|| value("ProxyAutoConfigURLString").map(str::to_string))
            .flatten(),
        detect: on("ProxyAutoDiscoveryEnable"),
        exceptions,
        subdomains: false,
    }
}

#[cfg(target_os = "linux")]
fn read() -> SystemProxy {
    if let Some(s) = from_variables(|v| std::env::var(v).ok()) {
        return s;
    }
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if desktop.split(':').any(|d| d == "KDE") {
        let dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join(".config")));
        return dir
            .and_then(|d| std::fs::read_to_string(d.join("kioslaverc")).ok())
            .map(|t| from_kde(&t))
            .unwrap_or_default();
    }
    output("gsettings", &["list-recursively", "org.gnome.system.proxy"])
        .map(|t| from_gsettings(&t))
        .unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn read() -> SystemProxy {
    output("/usr/sbin/scutil", &["--proxy"])
        .map(|t| from_scutil(&t))
        .unwrap_or_default()
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn output(program: &str, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(windows)]
use windows::read;

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn read() -> SystemProxy {
    SystemProxy::default()
}

#[cfg(windows)]
mod windows {
    use super::*;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::sync::{Condvar, OnceLock};

    use windows_sys::Win32::Foundation::{GetLastError, GlobalFree};
    use windows_sys::Win32::Networking::WinHttp::*;

    /// Text allocated by WinHTTP; frees it.
    fn take(p: *mut u16) -> String {
        if p.is_null() {
            return String::new();
        }
        // SAFETY: WinHTTP returns zero-terminated text on the global heap,
        // which belongs to us from now on.
        unsafe {
            let len = (0..).take_while(|&i| *p.add(i) != 0).count();
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
            GlobalFree(p.cast());
            s
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    pub fn read() -> SystemProxy {
        // SAFETY: plain data, filled in by the call; `take` frees the texts.
        unsafe {
            let mut c: WINHTTP_CURRENT_USER_IE_PROXY_CONFIG = std::mem::zeroed();
            if WinHttpGetIEProxyConfigForCurrentUser(&mut c) == 0 {
                return SystemProxy::default();
            }
            let (script, list, exceptions) = (
                take(c.lpszAutoConfigUrl),
                take(c.lpszProxy),
                take(c.lpszProxyBypass),
            );
            SystemProxy {
                script: Some(script).filter(|s| !s.is_empty()),
                // on by default in Windows, but there is hardly ever anything
                detect: c.fAutoDetect != 0 && detected_script().is_some(),
                ..from_windows(&list, &exceptions)
            }
        }
    }

    /// The script the local network offers. Looking for it is quick as a
    /// rule; where it is not, the first connections do not wait for it.
    fn detected_script() -> Option<String> {
        const AGAIN: Duration = Duration::from_secs(300);
        const PATIENCE: Duration = Duration::from_millis(1500);
        #[derive(Default)]
        struct Found {
            when: Option<Instant>,
            looking: bool,
            script: Option<String>,
        }
        static FOUND: Mutex<Found> = Mutex::new(Found {
            when: None,
            looking: false,
            script: None,
        });
        static DONE: Condvar = Condvar::new();

        let mut f = FOUND.lock().unwrap_or_else(|e| e.into_inner());
        if !f.looking && f.when.is_none_or(|w| w.elapsed() > AGAIN) {
            f.looking = true;
            std::thread::spawn(|| {
                let mut url: *mut u16 = null_mut();
                // SAFETY: `url` receives text that `take` frees.
                let ok = unsafe {
                    WinHttpDetectAutoProxyConfigUrl(
                        WINHTTP_AUTO_DETECT_TYPE_DHCP | WINHTTP_AUTO_DETECT_TYPE_DNS_A,
                        &mut url,
                    )
                };
                let script = Some(take(url)).filter(|s| ok != 0 && !s.is_empty());
                let mut f = FOUND.lock().unwrap_or_else(|e| e.into_inner());
                *f = Found {
                    when: Some(Instant::now()),
                    looking: false,
                    script,
                };
                DONE.notify_all();
            });
        }
        if f.when.is_none() {
            f = DONE
                .wait_timeout_while(f, PATIENCE, |f| f.looking)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        f.script.clone()
    }

    /// What the configuration script says about `url`: `Some(None)` is
    /// "directly", `None` that there is no script or it does not work.
    pub fn by_script(s: &SystemProxy, url: &Url) -> Option<Option<Proxy>> {
        /// After a failure (the script's server is away), do without for a
        /// while instead of waiting with every connection.
        const PAUSE: Duration = Duration::from_secs(60);
        static FAILED: Mutex<Option<(String, Instant)>> = Mutex::new(None);

        let detected = s.detect.then(detected_script).flatten();
        for script in [detected, s.script.clone()].into_iter().flatten() {
            {
                let failed = FAILED.lock().unwrap_or_else(|e| e.into_inner());
                if failed
                    .as_ref()
                    .is_some_and(|(f, when)| *f == script && when.elapsed() < PAUSE)
                {
                    continue;
                }
            }
            match run_script(&script, url) {
                Some(answer) => return Some(answer),
                None => {
                    *FAILED.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some((script, Instant::now()));
                }
            }
        }
        None
    }

    fn run_script(script: &str, url: &Url) -> Option<Option<Proxy>> {
        /// WinHTTP's session, which keeps the downloaded script.
        struct Session(*mut c_void);
        // SAFETY: WinHTTP session handles may be used from any thread.
        unsafe impl Send for Session {}
        unsafe impl Sync for Session {}
        static SESSION: OnceLock<Session> = OnceLock::new();
        let session = SESSION.get_or_init(|| {
            let agent = wide(crate::USER_AGENT);
            // SAFETY: valid zero-terminated text; null is allowed elsewhere.
            Session(unsafe {
                WinHttpOpen(
                    agent.as_ptr(),
                    WINHTTP_ACCESS_TYPE_NO_PROXY,
                    null(),
                    null(),
                    0,
                )
            })
        });
        if session.0.is_null() {
            return None;
        }
        let script = wide(script);
        // like browsers do: of an encrypted address, only the server
        let mut url = url.clone();
        if url.scheme() == "https" {
            url.set_path("/");
            url.set_query(None);
        }
        url.set_fragment(None);
        let url = wide(url.as_str());
        // SAFETY: plain data; the pointers outlive the calls; `take` frees
        // the texts that come back.
        unsafe {
            let mut options: WINHTTP_AUTOPROXY_OPTIONS = std::mem::zeroed();
            options.dwFlags = WINHTTP_AUTOPROXY_CONFIG_URL;
            options.lpszAutoConfigUrl = script.as_ptr();
            let mut info: WINHTTP_PROXY_INFO = std::mem::zeroed();
            let mut ok = WinHttpGetProxyForUrl(session.0, url.as_ptr(), &mut options, &mut info);
            if ok == 0 && GetLastError() == ERROR_WINHTTP_LOGIN_FAILURE {
                options.fAutoLogonIfChallenged = 1;
                ok = WinHttpGetProxyForUrl(session.0, url.as_ptr(), &mut options, &mut info);
            }
            if ok == 0 {
                return None;
            }
            let (list, _) = (take(info.lpszProxy), take(info.lpszProxyBypass));
            if info.dwAccessType != WINHTTP_ACCESS_TYPE_NAMED_PROXY {
                return Some(None);
            }
            let s = from_windows(&list, "");
            Some(s.other.or(s.https).or(s.http))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::io::{Read, Write};

        /// A real script, downloaded and run by WinHTTP.
        #[test]
        fn configuration_script() {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let script = format!("http://{}/proxy.pac", l.local_addr().unwrap());
            std::thread::spawn(move || {
                for mut c in l.incoming().flatten() {
                    let _ = c.read(&mut [0u8; 4096]);
                    let js = "function FindProxyForURL(url, host) {
                        if (dnsDomainIs(host, '.direct.test')) return 'DIRECT';
                        if (url.indexOf('secret') >= 0) return 'PROXY leak:1';
                        return 'PROXY proxy.test:3128; PROXY second.test:80; DIRECT';
                    }";
                    let _ = write!(
                        c,
                        "HTTP/1.1 200 OK\r\nContent-Type: application/x-ns-proxy-autoconfig\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{js}",
                        js.len()
                    );
                }
            });
            let ask = |url: &str| {
                run_script(&script, &Url::parse(url).unwrap()).map(|p| p.map(|p| p.to_string()))
            };
            let proxy = Some(Some("proxy.test:3128".to_string()));
            assert_eq!(ask("http://radio.test:8000/live"), proxy);
            assert_eq!(ask("https://radio.test/secret"), proxy);
            assert_eq!(ask("https://www.direct.test/"), Some(None));

            // a script that is not there: the next best settings count
            let s = SystemProxy {
                script: Some(script.replace("http://127.0.0.1", "http://127.0.0.1.invalid")),
                ..Default::default()
            };
            let url = Url::parse("http://radio.test/").unwrap();
            assert_eq!(by_script(&s, &url), None);
            assert_eq!(by_script(&s, &url), None);
        }

        #[test]
        fn reads_the_real_settings() {
            let _ = super::read();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(s: &SystemProxy, url: &str) -> Option<String> {
        s.fixed(&Url::parse(url).unwrap()).map(|p| p.to_string())
    }

    #[test]
    fn exceptions() {
        let yes = |rule, host, sub| assert!(is_exception(rule, host, 80, sub), "{rule} {host}");
        let no = |rule, host, sub| assert!(!is_exception(rule, host, 80, sub), "{rule} {host}");
        yes("*.example.com", "radio.example.com", false);
        no("*.example.com", "example.com", false);
        no("example.com", "radio.example.com", false);
        yes("example.com", "Radio.Example.com.", true);
        yes(".example.com", "example.com", true);
        yes("*.example.com", "example.com", true);
        no("example.com", "badexample.com", true);
        yes("192.168.*", "192.168.1.5", false);
        no("192.168.*", "192.169.1.5", false);
        yes("10.0.0.0/8", "10.2.3.4", true);
        yes("<local>", "nas", false);
        no("<local>", "radio.example", false);
        yes("example.com:80", "example.com", true);
        no("example.com:8000", "example.com", true);
        yes("[::1]", "::1", true);
        yes("*", "anything.example", true);
        yes("*", "anything.example", false);
        yes("a*b*c", "a-b-c", false);
        no("", "example.com", true);
    }

    #[test]
    fn windows_lists() {
        let all = from_windows("proxy:3128", "*.local;<local>");
        assert_eq!(pick(&all, "http://r.example/").unwrap(), "proxy:3128");
        assert_eq!(pick(&all, "https://r.example/").unwrap(), "proxy:3128");
        assert_eq!(pick(&all, "http://nas:8000/"), None);
        let each = from_windows("http=a:1;https=b:2;ftp=c:3;socks=d:4", "");
        assert_eq!(pick(&each, "http://r.example/").unwrap(), "a:1");
        assert_eq!(pick(&each, "https://r.example/").unwrap(), "b:2");
        let socks = from_windows("socks=d:4", "");
        assert_eq!(pick(&socks, "https://r.example/").unwrap(), "d:4 (SOCKS5)");
        assert!(from_windows("", "<local>").is_direct());
    }

    #[test]
    fn variables() {
        let env = |name: &str| match name {
            "http_proxy" => Some("http://a:1".to_string()),
            "ALL_PROXY" => Some("socks5://u:p@b:2".to_string()),
            "no_proxy" => Some("localhost, example.org".to_string()),
            _ => None,
        };
        let s = from_variables(env).unwrap();
        assert_eq!(pick(&s, "http://r.example/").unwrap(), "a:1");
        assert_eq!(pick(&s, "https://r.example/").unwrap(), "b:2 (SOCKS5)");
        assert_eq!(pick(&s, "https://www.example.org/"), None);
        assert!(from_variables(|_| None).is_none());
        assert!(from_variables(|n| (n == "no_proxy").then(|| "x".into())).is_none());
    }

    #[test]
    fn gnome_settings() {
        let text = "\
org.gnome.system.proxy autoconfig-url ''
org.gnome.system.proxy ignore-hosts ['localhost', '127.0.0.0/8', '::1', '*.firma.pl']
org.gnome.system.proxy mode 'manual'
org.gnome.system.proxy use-same-proxy true
org.gnome.system.proxy.ftp host ''
org.gnome.system.proxy.ftp port 0
org.gnome.system.proxy.http authentication-password 'tajne'
org.gnome.system.proxy.http authentication-user 'jan'
org.gnome.system.proxy.http enabled false
org.gnome.system.proxy.http host 'proxy.example'
org.gnome.system.proxy.http port 8080
org.gnome.system.proxy.http use-authentication true
org.gnome.system.proxy.https host ''
org.gnome.system.proxy.https port 0
org.gnome.system.proxy.socks host 'socks.example'
org.gnome.system.proxy.socks port 1080
";
        let s = from_gsettings(text);
        assert_eq!(pick(&s, "http://r.example/").unwrap(), "proxy.example:8080");
        assert_eq!(s.http.as_ref().unwrap().user.as_deref(), Some("jan"));
        assert_eq!(
            pick(&s, "https://r.example/").unwrap(),
            "socks.example:1080 (SOCKS5)"
        );
        assert_eq!(pick(&s, "http://intra.firma.pl/"), None);
        assert!(from_gsettings(&text.replace("'manual'", "'none'")).is_direct());
        let auto = from_gsettings(
            "org.gnome.system.proxy autoconfig-url 'http://x/p.pac'\norg.gnome.system.proxy mode 'auto'\n",
        );
        assert_eq!(auto.script.as_deref(), Some("http://x/p.pac"));
        assert!(from_gsettings("").is_direct());
    }

    #[test]
    fn kde_settings() {
        let text = "[$Version]\nupdate_info=x\n\n[Proxy Settings][$i]\nProxyType=2\n\n[Proxy Settings]\nNoProxyFor=localhost,example.org\nProxyType=1\nhttpProxy=http://proxy.example 8080\nhttpsProxy=http://proxy.example:8081\nsocksProxy=socks://s.example 1080\n";
        let s = from_kde(text);
        assert_eq!(pick(&s, "http://r.example/").unwrap(), "proxy.example:8080");
        assert_eq!(
            pick(&s, "https://r.example/").unwrap(),
            "proxy.example:8081"
        );
        assert_eq!(pick(&s, "http://example.org/"), None);
        assert!(from_kde(&text.replace("ProxyType=1", "ProxyType=0")).is_direct());
    }

    #[test]
    fn macos_settings() {
        let text = "\
<dictionary> {
  ExceptionsList : <array> {
    0 : *.local
    1 : 169.254/16
  }
  ExcludeSimpleHostnames : 1
  FTPPassive : 1
  HTTPEnable : 1
  HTTPPort : 8080
  HTTPProxy : proxy.example
  HTTPSEnable : 0
  SOCKSEnable : 1
  SOCKSPort : 1080
  SOCKSProxy : socks.example
}
";
        let s = from_scutil(text);
        assert_eq!(pick(&s, "http://r.example/").unwrap(), "proxy.example:8080");
        assert_eq!(
            pick(&s, "https://r.example/").unwrap(),
            "socks.example:1080 (SOCKS5)"
        );
        for direct in ["http://nas/", "http://x.local/", "http://169.254.3.3/"] {
            assert_eq!(pick(&s, direct), None, "{direct}");
        }
        assert!(from_scutil("<dictionary> {\n  FTPPassive : 1\n}\n").is_direct());
    }
}
