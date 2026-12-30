//! Texts of the interface in the chosen language.
//!
//! Polish texts in the code are the source. `@tr("…")` in the windows and
//! `tr!("…")` in Rust take their translation from the same table while the
//! program runs: the chosen language, then English, then the Polish source
//! (decision D20). The built-in languages come from `translations/*/…/*.po`,
//! packed by build.rs; a table can also come from a file of the user
//! (`languages.rs`). Usable from any thread.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, PoisonError, RwLock};

use radiopyra_app::lang::{self, Language};
use slint::SharedString;
use slint::private_unstable_api::re_exports::{Slice, SlintContext};

/// The template, all source texts, and for each language its texts in the
/// same order, compressed. See `pack_translations` in build.rs.
static PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/translations.zst"));

/// One part of [`PACKED`]. All of it (0.2 MB) is unpacked each time, that is
/// at the start and when the language changes: only the texts in use stay in
/// memory.
fn part(name: &str) -> Option<String> {
    let all = String::from_utf8(zstd::decode_all(PACKED).ok()?).ok()?;
    all.split('\u{2}')
        .find_map(|p| p.strip_prefix(name)?.strip_prefix('\u{1}'))
        .map(String::from)
}

/// Template for a new translation, with the English texts as comments.
pub fn template() -> String {
    part("template").unwrap_or_default()
}

static SOURCE_LIST: LazyLock<String> = LazyLock::new(|| part("sources").unwrap_or_default());

/// Source text -> its place in the tables.
static PLACES: LazyLock<HashMap<&str, usize>> =
    LazyLock::new(|| SOURCE_LIST.split('\u{1}').zip(0..).collect());

/// All source texts.
pub static SOURCES: LazyLock<HashSet<&str>> = LazyLock::new(|| PLACES.keys().copied().collect());

struct Current {
    language: &'static Language,
    /// The chosen language and the one behind it; missing or empty texts
    /// are taken from the next one, at last from the source.
    texts: Vec<String>,
    behind: Vec<String>,
}

static CURRENT: RwLock<Option<Current>> = RwLock::new(None);

/// Texts of a built-in language; an empty one is not translated yet.
fn built_in(code: &str) -> Vec<String> {
    part(code)
        .map(|texts| texts.split('\u{1}').map(String::from).collect())
        .unwrap_or_default()
}

fn set(language: &'static Language, texts: Vec<String>) {
    let behind = if language.is_polish() {
        Vec::new()
    } else {
        built_in("en")
    };
    *CURRENT.write().unwrap_or_else(PoisonError::into_inner) = Some(Current {
        language,
        texts,
        behind,
    });
    // every open window asks for its texts again
    slint::update_all_translations();
}

/// Switch the texts of all windows and messages to a built-in language.
pub fn use_built_in(language: &'static Language) {
    set(language, built_in(language.code));
}

/// Switch to texts from a checked file of the user (source and translation).
/// `nearest` is the built-in language that decides everything else.
pub fn use_own(nearest: &'static Language, own: Vec<(String, String)>) {
    let mut texts = vec![String::new(); PLACES.len()];
    for (source, text) in own {
        if let Some(place) = PLACES.get(source.as_str()) {
            texts[*place] = text;
        }
    }
    set(nearest, texts);
}

/// Developer aid (`--lang xx`): English made 40% longer, with accents on
/// every letter, to find windows with too little room.
#[cfg(debug_assertions)]
pub fn use_pseudo() {
    let texts = built_in("en").iter().map(|t| pseudo(t)).collect();
    set(lang::english(), texts);
}

/// The built-in language in use, or the nearest one to the user's file: for
/// web pages, dates, numbers and fonts.
pub fn language() -> &'static Language {
    CURRENT
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map_or_else(lang::english, |c| c.language)
}

/// The system's language, or English if the program does not have it.
pub fn system_language() -> &'static Language {
    lang::for_system(sys_locale::get_locale().as_deref())
}

/// A number written with a point, with the decimal sign of the language.
pub fn decimal(number: &str) -> String {
    number.replace('.', &language().decimal.to_string())
}

/// Day, month and time in the short form of the language.
pub fn day_and_time(t: chrono::DateTime<chrono::Local>) -> String {
    t.format(&format!("{} %H:%M", language().day_month))
        .to_string()
}

/// The text in the current language.
pub fn tr(source: &str) -> String {
    let current = CURRENT.read().unwrap_or_else(PoisonError::into_inner);
    let found = current.as_ref().zip(PLACES.get(source));
    found
        .and_then(|(c, place)| {
            let own = c.texts.get(*place).map(String::as_str);
            let behind = c.behind.get(*place).map(String::as_str);
            own.filter(|t| !t.is_empty())
                .or(behind.filter(|t| !t.is_empty()))
        })
        .unwrap_or(source)
        .to_string()
}

/// `tr!("Błąd: {e}", e = err)` – translate, then fill the named placeholders.
#[macro_export]
macro_rules! tr {
    ($s:literal) => { $crate::i18n::tr($s) };
    ($s:literal, $($k:ident = $v:expr),+ $(,)?) => {
        $crate::i18n::fill(&$crate::i18n::tr($s), &[$((stringify!($k), $v.to_string())),+])
    };
}

/// Put the values in place of `{name}`. In one pass: a value that looks like
/// a placeholder (a song title may) stays as it is.
pub fn fill(text: &str, values: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    let mut rest = text;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let value = rest.find('}').and_then(|end| {
            let name = &rest[1..end];
            let (_, v) = values.iter().find(|(k, _)| *k == name)?;
            Some((v, end))
        });
        if let Some((value, end)) = value {
            out.push_str(value);
            rest = &rest[end + 1..];
        } else {
            out.push('{');
            rest = &rest[1..];
        }
    }
    out + rest
}

/// `@tr("…")` of the windows. build.rs puts this function into the code that
/// Slint generates, in place of `slint::private_unstable_api::translate`.
///
/// Slint's `translate_from_bundle` fills the placeholders and makes the text
/// follow `slint::update_all_translations`.
pub fn slint_translate(
    ctx: &SlintContext,
    source: SharedString,
    _context: SharedString,
    _domain: SharedString,
    args: Slice<SharedString>,
    _n: i32,
    _plural: SharedString,
) -> SharedString {
    ctx.translate_from_bundle(&[Some(tr(&source))], args.as_slice())
}

#[cfg(debug_assertions)]
fn pseudo(text: &str) -> String {
    const PLAIN: &str = "aceilnorsuyzACEILNORSUYZ";
    const MARKED: &str = "áçéîłñöřšůýžÁÇÉÎŁÑÖŘŠŮÝŽ";
    let mut in_braces = false;
    let line = |line: &str| {
        let mut out: String = line
            .chars()
            .map(|c| {
                in_braces = (in_braces || c == '{') && c != '}';
                match PLAIN.chars().position(|p| p == c) {
                    Some(i) if !in_braces => MARKED.chars().nth(i).unwrap_or(c),
                    _ => c,
                }
            })
            .collect();
        let more = line.trim().chars().count() * 2 / 5;
        out.extend(" ẃörđš".chars().cycle().take(more));
        out
    };
    text.split('\n').map(line).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use radiopyra_app::po::{self, Reason};

    use super::*;

    const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/translations");

    fn catalog(code: &str) -> po::Catalog {
        let path = format!("{DIR}/{code}/LC_MESSAGES/radiopyra.po");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut c = po::read(&bytes, &SOURCES);
        // nothing translated yet is not a mistake here
        c.problems.retain(|p| p.reason != Reason::Empty);
        c
    }

    fn missing(code: &str) -> Vec<String> {
        let have: HashSet<String> = catalog(code).texts.into_iter().map(|t| t.0).collect();
        let mut list: Vec<String> = SOURCES
            .iter()
            .filter(|s| !have.contains(**s))
            .map(|s| s.to_string())
            .collect();
        list.sort();
        list
    }

    fn translated() -> impl Iterator<Item = &'static str> {
        lang::LANGUAGES
            .iter()
            .map(|l| l.code)
            .filter(|c| *c != "pl")
    }

    #[test]
    fn everything_is_packed() {
        let file = std::fs::read_to_string(format!("{DIR}/radiopyra.pot")).unwrap();
        assert_eq!(template(), file);
        assert_eq!(po::ids(&file).len(), PLACES.len());
        for code in translated() {
            assert_eq!(built_in(code).len(), PLACES.len(), "{code}");
        }
    }

    #[test]
    fn english_is_complete() {
        let missing = missing("en");
        assert!(missing.is_empty(), "no English text: {missing:#?}");
    }

    #[test]
    fn all_languages_are_complete() {
        let mut report = String::new();
        for code in translated() {
            let missing = missing(code);
            if !missing.is_empty() {
                report += &format!("{code}: {} missing: {missing:#?}\n", missing.len());
            }
        }
        assert!(report.is_empty(), "{report}");
    }

    /// The tooltips are the only place where Slint takes markdown. Our text
    /// goes in as `@markdown("\{tip}")`, and what a translation puts there
    /// stays plain text: no links, no colours.
    #[test]
    fn markup_in_a_translation_stays_text() {
        use slint::private_unstable_api::re_exports::{builtin_functions, parse_markdown};

        let text = "**B** _i_ [x](https://a.example) <font color='red'>&amp;</font>\n# 1\n- 2";
        // what the compiler makes of "\{tip}": a place in the format
        let shown = parse_markdown(
            "\u{e541}",
            &[builtin_functions::string_to_styled_text(text.into())],
        );
        assert_eq!(shown, slint::StyledText::from_plain_text(text));
        assert_ne!(
            shown,
            parse_markdown(text, &[]),
            "this comparison notices markup"
        );
    }

    /// The files that people send us obey the same rules as those that the
    /// program finds in the user's folder.
    #[test]
    fn language_files_are_sound() {
        let mut report = String::new();
        for code in translated() {
            for p in catalog(code).problems {
                let reason = p.reason.describe(false);
                report += &format!("{code}, line {}: {} ({reason})\n", p.line, p.text);
            }
        }
        assert!(report.is_empty(), "{report}");
    }

    /// Every marked text is in the list that the program is built with.
    #[test]
    fn list_of_texts_is_up_to_date() {
        let app = env!("CARGO_MANIFEST_DIR");
        let mut found = 0;
        for (dir, end, mark) in [("ui", "slint", "@tr("), ("src", "rs", "tr!(")] {
            for file in std::fs::read_dir(format!("{app}/{dir}")).unwrap() {
                let path = file.unwrap().path();
                if path.extension().is_none_or(|e| e != end) {
                    continue;
                }
                let code = std::fs::read_to_string(&path).unwrap();
                // like update-po.py: not from the tests at the end of a file and
                // not from comments
                let code = code.split("\n#[cfg(test)]\nmod ").next().unwrap();
                let code: String = code
                    .split_inclusive('\n')
                    .filter(|line| !line.trim_start().starts_with("//"))
                    .collect();
                for (at, _) in code.match_indices(mark) {
                    if code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                        continue; // `include_str!(`
                    }
                    let Some(text) = code[at + mark.len()..].trim_start().strip_prefix('"') else {
                        continue;
                    };
                    let text = &text[..text.find('"').unwrap()];
                    // one with escapes is left to update-po.py
                    if !text.contains('\\') {
                        found += 1;
                        assert!(
                            SOURCES.contains(text),
                            "run translations/update-po.py: {text:?}"
                        );
                    }
                }
            }
        }
        assert!(found > 200, "{found}");
    }

    /// The one test that changes the current language (it is shared).
    #[test]
    fn order_of_languages() {
        let by_code = |c| lang::by_code(c).unwrap();
        use_built_in(by_code("pl"));
        assert_eq!(tr("Zapisz"), "Zapisz");
        use_built_in(by_code("en"));
        assert_eq!(tr("Zapisz"), "Save");
        assert_eq!(tr("Nie ma takiego tekstu"), "Nie ma takiego tekstu");

        let own = || vec![("Zapisz".to_string(), "Guardar".to_string())];
        use_own(by_code("es"), own());
        assert_eq!(tr("Zapisz"), "Guardar");
        assert_eq!(tr("Usuń"), "Delete", "English behind the file");
        assert_eq!(language().code, "es");
        use_own(by_code("pl"), own());
        assert_eq!(tr("Zapisz"), "Guardar");
        assert_eq!(tr("Usuń"), "Usuń", "a Polish file has the source behind it");

        // from other threads as well
        use_built_in(by_code("en"));
        let there = std::thread::spawn(|| crate::tr!("Zapisz")).join().unwrap();
        assert_eq!(there, "Save");

        use_pseudo();
        assert!(tr("Zapisz").starts_with("Šávé"));
    }

    #[test]
    fn filling_placeholders() {
        let v = |s: &str| s.to_string();
        assert_eq!(
            fill("{a} i {b}!", &[("a", v("{b}")), ("b", v("x"))]),
            "{b} i x!"
        );
        assert_eq!(fill("{c} { {a", &[("a", v("x"))]), "{c} { {a");
    }

    #[test]
    fn longer_test_language() {
        let text = pseudo("    Save {name} now\nor {}");
        assert!(text.starts_with("    Šávé {name} ñöw"));
        assert!(text.contains("{}"));
        assert!(text.chars().count() > 30);
    }
}
