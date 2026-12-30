//! The languages of RadioPyra: the one list that the menus, the first-start
//! window, `--lang` and the detection of the system's language share.
//!
//! No dependencies: `apps/radiopyra/build.rs` includes this file as well.

/// One built-in language.
#[derive(Debug, PartialEq, Eq)]
pub struct Language {
    /// Code: folder of the translation, saved setting, `--lang`.
    pub code: &'static str,
    /// Name in the language itself, with one in Latin letters where needed.
    pub name: &'static str,
    /// Other system language codes that get this one.
    also: &'static [&'static str],
    /// Decimal sign.
    pub decimal: char,
    /// Day and month, for `chrono`'s `format`.
    pub day_month: &'static str,
    /// Which font family a window needs, see [`Language::font_family`].
    script: Script,
}

/// Languages that share Chinese characters draw them differently, so the font
/// has to be chosen by language. All others use the system's normal font.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Script {
    Any,
    Japanese,
    Chinese,
    Korean,
}

const fn language(
    code: &'static str,
    name: &'static str,
    also: &'static [&'static str],
    decimal: char,
    day_month: &'static str,
    script: Script,
) -> Language {
    Language {
        code,
        name,
        also,
        decimal,
        day_month,
        script,
    }
}

/// All built-in languages, in the order of the menus.
#[rustfmt::skip]
pub static LANGUAGES: [Language; 17] = {
    use Script::*;
    [
        language("cs", "Čeština", &[], ',', "%-d. %-m.", Any),
        language("da", "Dansk", &[], ',', "%d.%m.", Any),
        language("de", "Deutsch", &[], ',', "%d.%m.", Any),
        // the month in letters: 05/06 would mean two different days
        language("en", "English", &[], '.', "%-d %b", Any),
        language("es", "Español", &[], ',', "%d/%m", Any),
        language("fr", "Français", &[], ',', "%d/%m", Any),
        language("it", "Italiano", &[], ',', "%d/%m", Any),
        language("nl", "Nederlands", &[], ',', "%d-%m", Any),
        language("nb", "Norsk bokmål", &["nn", "no"], ',', "%d.%m.", Any),
        language("pl", "Polski", &["szl", "csb"], ',', "%d.%m", Any),
        language("pt", "Português", &[], ',', "%d/%m", Any),
        language("sk", "Slovenčina", &[], ',', "%-d. %-m.", Any),
        language("sv", "Svenska", &[], ',', "%-d/%-m", Any),
        language("ru", "Русский (Russian)", &[], ',', "%d.%m", Any),
        language("ja", "日本語 (Japanese)", &[], '.', "%m/%d", Japanese),
        language("zh", "简体中文 (Simplified Chinese)", &[], '.', "%m/%d", Chinese),
        language("ko", "한국어 (Korean)", &[], '.', "%m/%d", Korean),
    ]
};

/// The language with this code.
pub fn by_code(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.code == code)
}

pub fn english() -> &'static Language {
    by_code("en").expect("English is on the list")
}

/// The built-in language for a locale such as "de-AT", "pt_BR.UTF-8" or
/// "zh-Hant-TW"; `None` when there is none.
pub fn by_locale(locale: &str) -> Option<&'static Language> {
    let base = locale
        .trim()
        .split(['-', '_', '.', '@'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    by_code(&base).or_else(|| LANGUAGES.iter().find(|l| l.also.contains(&base.as_str())))
}

/// The language for a system set to `locale`: English when RadioPyra does
/// not have it.
pub fn for_system(locale: Option<&str>) -> &'static Language {
    locale.and_then(by_locale).unwrap_or_else(english)
}

impl Language {
    pub fn is_polish(&self) -> bool {
        self.code == "pl"
    }

    /// Font family for windows in this language; "" = the system's normal
    /// one. A family that is not installed does no harm: the system's font
    /// and its substitutes for missing letters come next anyway.
    pub fn font_family(&self) -> &'static str {
        let (windows, mac, other) = match self.script {
            Script::Any => return "",
            Script::Japanese => ("Yu Gothic UI", "Hiragino Sans", "Noto Sans CJK JP"),
            Script::Chinese => ("Microsoft YaHei UI", "PingFang SC", "Noto Sans CJK SC"),
            Script::Korean => ("Malgun Gothic", "Apple SD Gothic Neo", "Noto Sans CJK KR"),
        };
        if cfg!(windows) {
            windows
        } else if cfg!(target_os = "macos") {
            mac
        } else {
            other
        }
    }

    /// The start page of radiopyra.com in this language.
    pub fn home_page(&self) -> String {
        if self.is_polish() {
            SITE.to_string()
        } else {
            format!("{SITE}{}/", self.code)
        }
    }

    /// `page` of a release announcement in this language. The announcement
    /// names the Polish download page; other addresses stay as they are.
    pub fn download_page(&self, page: &str) -> String {
        let polish = page
            .strip_prefix(SITE)
            .is_some_and(|path| path.trim_end_matches('/') == "pobierz");
        if polish && !self.is_polish() {
            format!("{}download", self.home_page())
        } else {
            page.to_string()
        }
    }
}

const SITE: &str = "https://radiopyra.com/";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_locales() {
        let cases = [
            ("cs-CZ", "cs"),
            ("da-DK", "da"),
            ("de", "de"),
            ("de-AT", "de"),
            ("de_CH.UTF-8", "de"),
            ("en-US", "en"),
            ("es-419", "es"),
            ("es_MX", "es"),
            ("fr-CA", "fr"),
            ("it-IT", "it"),
            ("nl-BE", "nl"),
            ("nb-NO", "nb"),
            ("nn-NO", "nb"),
            ("no-NO", "nb"),
            ("no", "nb"),
            ("pl-PL", "pl"),
            ("PL", "pl"),
            ("szl-PL", "pl"),
            ("csb", "pl"),
            ("pt-BR", "pt"),
            ("pt-PT", "pt"),
            ("sk_SK@euro", "sk"),
            ("sv-FI", "sv"),
            ("ru-UA", "ru"),
            ("ja-JP", "ja"),
            ("ja_JP.eucJP", "ja"),
            ("zh-CN", "zh"),
            ("zh-Hant-TW", "zh"),
            ("ko-KR", "ko"),
            // everything else
            ("uk-UA", "en"),
            ("plt-MG", "en"),
            ("C", "en"),
            ("C.UTF-8", "en"),
            ("POSIX", "en"),
            ("", "en"),
            ("-", "en"),
            ("日本語", "en"),
        ];
        for (locale, code) in cases {
            assert_eq!(for_system(Some(locale)).code, code, "{locale:?}");
        }
        assert_eq!(for_system(None).code, "en");
        // every language is reached by its own code
        for l in &LANGUAGES {
            assert_eq!(for_system(Some(l.code)), l);
        }
    }

    #[test]
    fn pages() {
        let page = |code: &str| by_code(code).unwrap().home_page();
        assert_eq!(page("pl"), "https://radiopyra.com/");
        assert_eq!(page("en"), "https://radiopyra.com/en/");
        let download = |code: &str, p: &str| by_code(code).unwrap().download_page(p);
        let p = "https://radiopyra.com/pobierz";
        assert_eq!(download("pl", p), p);
        assert_eq!(download("nb", p), "https://radiopyra.com/nb/download");
        // only this page of this host
        for other in [
            "https://radiopyra.com.example.com/pobierz",
            "https://example.com/pobierz",
            "https://radiopyra.com/inne",
            "http://radiopyra.com/pobierz",
        ] {
            assert_eq!(download("de", other), other);
        }
    }
}
