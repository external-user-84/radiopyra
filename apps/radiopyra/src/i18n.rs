//! Interface language (Polish is the source language, English the
//! translation).
//!
//! One gettext file, `translations/en/LC_MESSAGES/radiopyra.po`, holds the
//! English text both for the Slint windows (bundled at build time, `@tr()`)
//! and for the messages produced in Rust (the `tr!` macro below).

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);
static PO_EN: &str = include_str!("../translations/en/LC_MESSAGES/radiopyra.po");

/// Switch the language of Rust messages and of all Slint windows.
pub fn set_language(lang: &str) {
    let english = lang == "en";
    ENGLISH.store(english, Ordering::Relaxed);
    let _ = slint::select_bundled_translation(if english { "en" } else { "" });
}

/// The current language code, "pl" or "en".
pub fn current() -> &'static str {
    if ENGLISH.load(Ordering::Relaxed) {
        "en"
    } else {
        "pl"
    }
}

/// Language for a first start: Polish on a Polish system, English otherwise.
pub fn system_language() -> &'static str {
    match sys_locale::get_locale() {
        Some(l) if l.to_lowercase().starts_with("pl") => "pl",
        _ => "en",
    }
}

fn table() -> &'static HashMap<String, String> {
    static TABLE: OnceLock<HashMap<String, String>> = OnceLock::new();
    TABLE.get_or_init(|| parse_po(PO_EN))
}

/// The text in the current language (the Polish text if no translation).
pub fn tr(pl: &str) -> String {
    if ENGLISH.load(Ordering::Relaxed)
        && let Some(en) = table().get(pl)
        && !en.is_empty()
    {
        return en.clone();
    }
    pl.to_string()
}

/// `tr!("Błąd: {e}", e = err)` – translate, then fill the named placeholders.
#[macro_export]
macro_rules! tr {
    ($s:literal) => { $crate::i18n::tr($s) };
    ($s:literal, $($k:ident = $v:expr),+ $(,)?) => {{
        let mut out = $crate::i18n::tr($s);
        $( out = out.replace(concat!("{", stringify!($k), "}"), &$v.to_string()); )+
        out
    }};
}

/// Minimal .po reader: `msgid`/`msgstr` pairs with continuation lines.
fn parse_po(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let (mut id, mut msg) = (String::new(), String::new());
    let mut in_str = false;
    let mut flush = |id: &mut String, msg: &mut String| {
        if !id.is_empty() {
            map.insert(std::mem::take(id), std::mem::take(msg));
        }
        id.clear();
        msg.clear();
    };
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("msgid ") {
            flush(&mut id, &mut msg);
            id = unquote(rest);
            in_str = false;
        } else if let Some(rest) = line.strip_prefix("msgstr ") {
            msg = unquote(rest);
            in_str = true;
        } else if line.starts_with('"') {
            if in_str {
                msg.push_str(&unquote(line));
            } else {
                id.push_str(&unquote(line));
            }
        }
    }
    flush(&mut id, &mut msg);
    map
}

fn unquote(s: &str) -> String {
    let s = s.trim().trim_start_matches('"').trim_end_matches('"');
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn po_parsing() {
        let m = parse_po(
            "msgid \"\"\nmsgstr \"x\"\n\nmsgid \"Ala\\n\"\n\"ma\"\nmsgstr \"Ann\\n\"\n\"has\"\n",
        );
        assert_eq!(m.get("Ala\nma").map(String::as_str), Some("Ann\nhas"));
    }

    #[test]
    fn every_message_translated() {
        let missing: Vec<_> = table()
            .iter()
            .filter(|(_, v)| v.is_empty())
            .map(|(k, _)| k.clone())
            .collect();
        assert!(missing.is_empty(), "untranslated: {missing:?}");
    }
}
