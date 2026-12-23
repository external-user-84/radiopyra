//! The proxy from the options (F6.8): how it is stored and put into force.
//!
//! The password is kept in the system's password store (Windows Credential
//! Manager, macOS Keychain, Secret Service on Linux), never in
//! `piwnica.pyra`. The settings only remember which proxy it belongs to.

use radiopyra_app::piwnica::Piwnica;
use radiopyra_engine::http::HttpError;
use radiopyra_engine::proxy::{self, Proxy, ProxyKind, ProxyMode};
use radiopyra_engine::system_proxy;
use slint::ComponentHandle;

use crate::{MainWindow, STATE, tr};

const SERVICE: &str = "RadioPyra (proxy)";

/// The options page, as numbers and texts the dialog understands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choice {
    /// 0 = as the system, 1 = directly, 2 = own proxy.
    pub mode: i32,
    pub socks: bool,
    pub host: String,
    pub port: String,
    pub user: String,
}

impl Choice {
    pub fn load(p: &Piwnica) -> Self {
        let get = |k: &str| p.get(k).unwrap_or_default();
        Self {
            mode: match get("proxy_mode").as_str() {
                "system" => 0,
                "direct" => 1,
                "manual" => 2,
                // versions with nothing but an on/off switch
                _ if p.get_bool("proxy_on", false) => 2,
                _ => 0,
            },
            socks: get("proxy_kind") == "socks5",
            host: get("proxy_host"),
            port: get("proxy_port"),
            user: get("proxy_user"),
        }
    }

    fn save(&self, p: &Piwnica) {
        let mode = ["system", "direct", "manual"][usize::try_from(self.mode).unwrap_or(0).min(2)];
        let _ = p.set("proxy_mode", mode);
        let _ = p.set("proxy_kind", if self.socks { "socks5" } else { "http" });
        let _ = p.set("proxy_host", &self.host);
        let _ = p.set("proxy_port", &self.port);
        let _ = p.set("proxy_user", &self.user);
    }

    fn proxy(&self) -> Option<Proxy> {
        // users paste whole addresses: "http://proxy:8080/"
        let kind = if self.socks {
            ProxyKind::Socks5
        } else {
            ProxyKind::Http
        };
        let port: u16 = self.port.trim().parse().ok().filter(|&p| p != 0)?;
        let mut proxy = Proxy::parse(self.host.trim(), kind)?;
        proxy.kind = kind;
        proxy.port = port;
        proxy.user = Some(self.user.clone()).filter(|u| !u.is_empty());
        proxy.password = None;
        Some(proxy)
    }

    /// Name of the password in the store.
    pub fn account(&self) -> String {
        if self.user.is_empty() {
            String::new()
        } else {
            format!("{}@{}:{}", self.user, self.host, self.port)
        }
    }
}

fn entry(account: &str) -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new(SERVICE, account)
}

/// Put the saved settings into force when the program starts.
pub fn start(p: &Piwnica) {
    let choice = Choice::load(p);
    // earlier versions kept the password in the settings
    let old = p.get("proxy_password").filter(|v| !v.is_empty());
    if let Some(password) = old
        && !choice.account().is_empty()
    {
        let account = choice.account();
        put_in_force(&choice, Some(password.clone()));
        std::thread::spawn(move || {
            let stored = entry(&account).and_then(|e| e.set_password(&password));
            let _ = slint::invoke_from_event_loop(move || match stored {
                Ok(()) => with_piwnica(|p| {
                    let _ = p.set("proxy_password_for", &account);
                    let _ = p.forget("proxy_password");
                }),
                Err(e) => radiopyra_app::log::error(&format!("password store: {e}")),
            });
        });
        return;
    }
    if p.get("proxy_password").is_some() {
        let _ = p.forget("proxy_password");
    }
    put_in_force(&choice, None);
}

fn with_piwnica(f: impl FnOnce(&Piwnica)) {
    STATE.with(|s| {
        if let Some(p) = &s.borrow().piwnica {
            f(p);
        }
    });
}

/// `password`: when it is already known; otherwise it is read from the store.
fn put_in_force(choice: &Choice, password: Option<String>) {
    match (choice.mode, choice.proxy()) {
        (2, Some(mut proxy)) => {
            if password.is_some() || proxy.user.is_none() {
                proxy.password = password;
                proxy::set_mode(ProxyMode::Manual(proxy));
                return;
            }
            // the system may ask the user to unlock the store
            let account = choice.account();
            proxy::set_mode_later(move || {
                proxy.password = match entry(&account).and_then(|e| e.get_password()) {
                    Ok(p) => Some(p),
                    Err(keyring::Error::NoEntry) => None,
                    Err(e) => {
                        radiopyra_app::log::error(&format!("password store: {e}"));
                        None
                    }
                };
                ProxyMode::Manual(proxy)
            });
        }
        (1, _) => proxy::set_mode(ProxyMode::Direct),
        _ => proxy::set_mode(ProxyMode::System),
    }
}

/// Save and apply the options page. `password` is what was typed in; empty
/// leaves the stored one alone. An error leaves everything as it was.
pub fn apply(main: &MainWindow, choice: Choice, password: String) -> Result<(), String> {
    if choice.mode == 2 && choice.proxy().is_none() {
        return Err(tr!("Proxy: podaj serwer i port."));
    }
    let mut before = Choice::default();
    let mut stored_for = String::new();
    with_piwnica(|p| {
        before = Choice::load(p);
        stored_for = p.get("proxy_password_for").unwrap_or_default();
        choice.save(p);
    });
    let account = choice.account();
    if before == choice && password.is_empty() {
        return Ok(());
    }

    // a password is never passed on to another server or user
    let outdated = (!stored_for.is_empty() && stored_for != account).then_some(stored_for);
    let new = (!password.is_empty() && !account.is_empty()).then_some(password);
    put_in_force(&choice, new.clone());
    if outdated.is_none() && new.is_none() {
        return Ok(());
    }
    with_piwnica(|p| {
        let _ = p.set("proxy_password_for", "");
    });
    let main = main.as_weak();
    std::thread::spawn(move || {
        if let Some(old) = outdated {
            let _ = entry(&old).and_then(|e| e.delete_credential());
        }
        let Some(password) = new else { return };
        let stored = entry(&account).and_then(|e| e.set_password(&password));
        let _ = slint::invoke_from_event_loop(move || match stored {
            Ok(()) => with_piwnica(|p| {
                let _ = p.set("proxy_password_for", &account);
            }),
            Err(e) => {
                radiopyra_app::log::error(&format!("password store: {e}"));
                if let Some(ui) = main.upgrade() {
                    ui.set_status_text(
                        tr!("Nie udało się zapisać hasła proxy w systemie. Będzie działać do zamknięcia programu.")
                            .into(),
                    );
                }
            }
        });
    });
    Ok(())
}

/// What to do about a playback error, if the proxy is the trouble.
pub fn explain(error: &str) -> Option<String> {
    if error == HttpError::ProxyLogin.to_string() {
        Some(tr!(
            "Błąd: serwer proxy nie przyjął nazwy lub hasła. Sprawdź Opcje → Sieć."
        ))
    } else if error.starts_with("proxy: cannot connect") {
        Some(tr!(
            "Błąd: brak połączenia z serwerem proxy. Sprawdź Opcje → Sieć."
        ))
    } else {
        None
    }
}

/// What "as in the system" means at the moment.
pub fn system_text() -> String {
    let s = system_proxy::current();
    if s.is_direct() {
        return tr!("Teraz w systemie nie ma ustawionego proxy.");
    }
    let mut parts = Vec::new();
    if s.script.is_some() || s.detect {
        if cfg!(windows) {
            parts.push(tr!("skrypt konfiguracji (PAC)"));
        } else {
            return tr!(
                "System używa skryptu konfiguracji (PAC), którego RadioPyra tu nie obsługuje. Wpisz proxy poniżej."
            );
        }
    }
    for p in [&s.http, &s.https, &s.other].into_iter().flatten() {
        let p = p.to_string();
        if !parts.contains(&p) {
            parts.push(p);
        }
    }
    tr!("Teraz w systemie: {proxy}", proxy = parts.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_with_advice() {
        assert!(explain(&HttpError::ProxyLogin.to_string()).is_some());
        let away = HttpError::Proxy("cannot connect: proxy:1: refused".into());
        assert!(explain(&away.to_string()).is_some());
        assert!(explain("cannot connect: DNS radio.example").is_none());
    }

    #[test]
    fn typed_addresses() {
        let c = |host: &str, port: &str| Choice {
            mode: 2,
            host: host.into(),
            port: port.into(),
            user: "jan".into(),
            ..Default::default()
        };
        let p = c("proxy.example", "8080").proxy().unwrap();
        assert_eq!((p.host.as_str(), p.port), ("proxy.example", 8080));
        assert_eq!(p.user.as_deref(), Some("jan"));
        assert_eq!(
            c("http://proxy.example/", "8080").proxy().unwrap().host,
            "proxy.example"
        );
        assert!(c("", "8080").proxy().is_none());
        assert!(c("proxy.example", "").proxy().is_none());
        assert!(c("proxy.example", "99999").proxy().is_none());
        assert_eq!(c("p", "1").account(), "jan@p:1");
    }

    #[test]
    fn settings_of_earlier_versions() {
        let dir = std::env::temp_dir().join(format!("pyra-proxy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = Piwnica::open(&dir.join("test.pyra")).unwrap();
        assert_eq!(Choice::load(&p), Choice::default());
        p.set("proxy_on", "1").unwrap();
        p.set("proxy_host", "h").unwrap();
        assert_eq!(Choice::load(&p).mode, 2);
        let new = Choice {
            mode: 1,
            socks: true,
            host: "h".into(),
            ..Default::default()
        };
        new.save(&p);
        assert_eq!(Choice::load(&p), new);
        drop(p);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
