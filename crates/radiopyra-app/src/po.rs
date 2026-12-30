//! Strict reader of gettext `.po` files (decision D20).
//!
//! A translation may come from anybody, so a file is only ever data, and
//! everything that a wrong or hostile one could do to the program's windows
//! is refused here: broken syntax, changed placeholders, control characters
//! and invisible ones, turned writing direction, addresses that the original
//! does not have, texts much longer than the original. The files built into
//! the program have to pass the same rules.
//!
//! No dependencies: `apps/radiopyra/build.rs` includes this file as well.

use std::collections::HashSet;

/// Larger files are not read at all.
pub const MAX_SIZE: usize = 512 * 1024;
/// Reading stops here: such a file is not worth more.
const MAX_PROBLEMS: usize = 1000;

/// What is wrong with a file, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Line in the file, from 1; 0 = the whole file.
    pub line: usize,
    /// The text concerned, shortened and safe to show; may be empty.
    pub text: String,
    pub reason: Reason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    // the file
    BadName,
    NotAFile,
    Unreadable,
    TooLarge,
    Utf16,
    NotUtf8,
    Empty,
    // syntax
    Junk,
    Unterminated,
    AfterQuote,
    BadEscape,
    NoMsgid,
    NoMsgstr,
    Duplicate,
    Plural,
    // content
    /// The placeholders that the text must have.
    Placeholders(String),
    Brace,
    LineBreaks,
    Control(char),
    Direction,
    Invisible(char),
    Address,
    /// The longest allowed text, in characters.
    TooLong(usize),
}

impl Reason {
    /// In Polish or English: fixed here, so that they never depend on the
    /// file they are about.
    pub fn describe(&self, polish: bool) -> String {
        let code = |c: &char| format!("U+{:04X}", *c as u32);
        let (pl, en) = match self {
            Reason::BadName => (
                "nazwą pliku musi być kod języka, np. es.po albo pt_BR.po",
                "the file name must be a language code, such as es.po or pt_BR.po",
            ),
            Reason::NotAFile => ("to nie jest zwykły plik", "this is not a regular file"),
            Reason::Unreadable => ("pliku nie da się odczytać", "the file cannot be read"),
            Reason::TooLarge => (
                "plik jest większy niż 512 KB",
                "the file is larger than 512 KB",
            ),
            Reason::Utf16 => (
                "plik jest zapisany jako UTF-16, zapisz go jako UTF-8",
                "the file is saved as UTF-16, save it as UTF-8",
            ),
            Reason::NotUtf8 => (
                "znaki nie są zapisane jako UTF-8, zapisz plik jako UTF-8",
                "the characters are not in UTF-8, save the file as UTF-8",
            ),
            Reason::Empty => (
                "w pliku nie ma żadnego przetłumaczonego tekstu",
                "the file has no translated text",
            ),
            Reason::Junk => (
                "ten wiersz nie pasuje do pliku .po",
                "this line does not belong in a .po file",
            ),
            Reason::Unterminated => (
                "brakuje cudzysłowu na końcu tekstu",
                "the quotation mark at the end of the text is missing",
            ),
            Reason::AfterQuote => (
                "coś jest za cudzysłowem (cudzysłów w tekście zapisuje się jako \\\")",
                "there is something after the quotation mark (inside a text write it as \\\")",
            ),
            Reason::BadEscape => (
                "nieznany znak po \\ (można: \\n \\t \\r \\\" \\\\)",
                "unknown character after \\ (allowed: \\n \\t \\r \\\" \\\\)",
            ),
            Reason::NoMsgid => ("msgstr bez msgid", "msgstr without msgid"),
            Reason::NoMsgstr => ("msgid bez msgstr", "msgid without msgstr"),
            Reason::Duplicate => (
                "ten tekst jest w pliku drugi raz",
                "this text is in the file twice",
            ),
            Reason::Plural => (
                "formy liczby mnogiej (msgid_plural) nie są obsługiwane",
                "plural forms (msgid_plural) are not supported",
            ),
            Reason::Placeholders(want) if want.is_empty() => (
                "oryginał nie ma znaczników w klamrach",
                "the original has no placeholders in braces",
            ),
            Reason::Placeholders(want) => {
                return if polish {
                    format!("znaczniki muszą być takie jak w oryginale: {want}")
                } else {
                    format!("the placeholders must be the same as in the original: {want}")
                };
            }
            Reason::Brace => (
                "klamra { lub }, której nie ma w oryginale",
                "a brace { or } that the original does not have",
            ),
            Reason::LineBreaks => (
                "więcej nowych wierszy (\\n) niż w oryginale",
                "more line breaks (\\n) than in the original",
            ),
            Reason::Control(c) => {
                return if polish {
                    format!("niedozwolony znak sterujący ({})", code(c))
                } else {
                    format!("a control character that is not allowed ({})", code(c))
                };
            }
            Reason::Direction => (
                "znak zmieniający kierunek pisma",
                "a character that changes the writing direction",
            ),
            Reason::Invisible(c) => {
                return if polish {
                    format!("znak niewidoczny lub bez znaczenia ({})", code(c))
                } else {
                    format!("an invisible or meaningless character ({})", code(c))
                };
            }
            Reason::Address => (
                "adres strony lub e-mail, którego nie ma w oryginale",
                "a web or e-mail address that the original does not have",
            ),
            Reason::TooLong(max) => {
                return if polish {
                    format!("tekst jest dużo dłuższy niż oryginał (najwyżej {max} znaków)")
                } else {
                    format!("the text is much longer than the original (at most {max} characters)")
                };
            }
        };
        if polish { pl } else { en }.to_string()
    }
}

/// What a file holds.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    /// `X-Language-Name` of the header, if it is fit to be shown.
    pub name: Option<String>,
    /// Source text and its translation, only sound and non-empty ones.
    pub texts: Vec<(String, String)>,
    /// In the order of the lines. A file from outside is only used when
    /// this is empty.
    pub problems: Vec<Problem>,
}

impl Catalog {
    fn failed(reason: Reason) -> Self {
        Self {
            problems: vec![Problem {
                line: 0,
                text: String::new(),
                reason,
            }],
            ..Self::default()
        }
    }
}

/// Read a file. `sources` are the texts of the program: others may come from
/// another version, so they are skipped, as are texts marked "fuzzy".
pub fn read(bytes: &[u8], sources: &HashSet<&str>) -> Catalog {
    if bytes.len() > MAX_SIZE {
        return Catalog::failed(Reason::TooLarge);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Catalog::failed(Reason::Utf16);
    }
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t.strip_prefix('\u{FEFF}').unwrap_or(t),
        // UTF-16 without a byte order mark: every other byte is zero
        Err(_) if looks_like_utf16(bytes) => return Catalog::failed(Reason::Utf16),
        Err(e) => {
            let line = bytes[..e.valid_up_to()]
                .iter()
                .filter(|b| **b == b'\n')
                .count();
            let mut c = Catalog::failed(Reason::NotUtf8);
            c.problems[0].line = line + 1;
            return c;
        }
    };
    if text.contains('\0') && looks_like_utf16(bytes) {
        return Catalog::failed(Reason::Utf16);
    }
    let mut r = Reader {
        sources,
        seen: HashSet::new(),
        entry: Entry::default(),
        field: Field::None,
        fuzzy: false,
        out: Catalog::default(),
    };
    for (i, line) in text.split('\n').enumerate() {
        r.line(i + 1, line.trim());
        if r.out.problems.len() >= MAX_PROBLEMS {
            break;
        }
    }
    r.finish_entry();
    let mut out = r.out;
    out.problems.sort_by_key(|p| p.line);
    if out.problems.is_empty() && out.texts.is_empty() {
        let name = out.name.take();
        out = Catalog::failed(Reason::Empty);
        out.name = name;
    }
    out
}

/// The source texts of our own template, in its order.
pub fn ids(template: &str) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    let mut inside = false;
    for line in template.lines() {
        let text = match line.strip_prefix("msgid ") {
            Some(text) => {
                ids.push(String::new());
                inside = true;
                text
            }
            None => {
                inside &= line.starts_with('"');
                line
            }
        };
        if inside && let Some(id) = ids.last_mut() {
            id.push_str(&unquote(text).expect("the template is sound"));
        }
    }
    ids.retain(|id| !id.is_empty());
    ids
}

fn looks_like_utf16(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(1000)];
    let zeros = head.iter().filter(|b| **b == 0).count();
    head.len() >= 4 && zeros * 3 > head.len()
}

/// A text in quotation marks may go on over several lines of the file.
type Parts = Vec<(usize, String)>;

fn join(parts: &Parts) -> String {
    parts.iter().map(|(_, s)| s.as_str()).collect()
}

#[derive(Default)]
struct Entry {
    context: bool,
    plural: bool,
    fuzzy: bool,
    /// A syntax problem was reported: do not judge the content as well.
    broken: bool,
    id: Option<Parts>,
    msg: Option<Parts>,
}

#[derive(Clone, Copy, PartialEq)]
enum Field {
    None,
    Context,
    Id,
    Msg,
    /// Parts of plural forms: only their syntax is looked at.
    Plural,
}

struct Reader<'a> {
    sources: &'a HashSet<&'a str>,
    seen: HashSet<String>,
    entry: Entry,
    field: Field,
    /// The comments above the next entry mark it as fuzzy.
    fuzzy: bool,
    out: Catalog,
}

impl Reader<'_> {
    fn problem(&mut self, line: usize, text: &str, reason: Reason) {
        let text = if self.sources.contains(text) {
            shorten(text)
        } else {
            quote(text)
        };
        self.out.problems.push(Problem { line, text, reason });
    }

    /// `line` without the spaces around it (and without CR).
    fn line(&mut self, n: usize, line: &str) {
        if line.is_empty() {
            return;
        }
        if let Some(comment) = line.strip_prefix('#') {
            if let Some(flags) = comment.strip_prefix(',') {
                // comments belong to the entry after them
                if self.entry.msg.is_some() {
                    self.finish_entry();
                }
                self.fuzzy |= flags.split(',').any(|f| f.trim() == "fuzzy");
            }
            return;
        }
        if line.starts_with('"') {
            if self.field == Field::None {
                return self.problem(n, line, Reason::Junk);
            }
            return self.string(n, line, line);
        }
        let word = line.find([' ', '\t', '"', '[']).unwrap_or(line.len());
        let (keyword, mut rest) = line.split_at(word);
        let field = match keyword {
            "msgctxt" => Field::Context,
            "msgid" => Field::Id,
            "msgid_plural" => Field::Plural,
            "msgstr" if rest.starts_with('[') => {
                rest = rest.split_once(']').map_or("", |(_, r)| r);
                Field::Plural
            }
            "msgstr" => Field::Msg,
            _ => {
                self.field = Field::None;
                return self.problem(n, line, Reason::Junk);
            }
        };
        // a new entry begins
        let starts = match field {
            Field::Context => true,
            Field::Id => self.entry.id.is_some() || self.entry.msg.is_some(),
            _ => false,
        };
        if starts {
            self.finish_entry();
        }
        self.field = field;
        match field {
            Field::Context => {
                self.entry.context = true;
                self.entry.fuzzy |= std::mem::take(&mut self.fuzzy);
            }
            Field::Id => {
                self.entry.id = Some(Vec::new());
                self.entry.fuzzy |= std::mem::take(&mut self.fuzzy);
            }
            Field::Msg => {
                if self.entry.id.is_none() || self.entry.msg.is_some() {
                    self.entry.broken = true;
                    self.problem(n, line, Reason::NoMsgid);
                }
                self.entry.msg = Some(Vec::new());
            }
            Field::Plural => {
                if !std::mem::replace(&mut self.entry.plural, true) {
                    let id = self.entry.id.as_ref().map(join).unwrap_or_default();
                    self.problem(n, &id, Reason::Plural);
                }
            }
            Field::None => {}
        }
        self.string(n, rest.trim_start(), line);
    }

    /// One text in quotation marks; `line` is the whole line, for a message.
    fn string(&mut self, n: usize, quoted: &str, line: &str) {
        match unquote(quoted) {
            Ok(s) => {
                let parts = match self.field {
                    Field::Id => &mut self.entry.id,
                    Field::Msg => &mut self.entry.msg,
                    _ => return,
                };
                parts.get_or_insert_default().push((n, s));
            }
            Err(reason) => {
                self.entry.broken = true;
                self.problem(n, line, reason);
            }
        }
    }

    fn finish_entry(&mut self) {
        let e = std::mem::take(&mut self.entry);
        self.field = Field::None;
        let Some(id_parts) = e.id else { return };
        if e.broken || e.plural {
            return;
        }
        let line = id_parts.first().map_or(0, |p| p.0);
        let id = join(&id_parts);
        let Some(parts) = e.msg else {
            return self.problem(line, &id, Reason::NoMsgstr);
        };
        // the program has no texts with a context
        if e.context {
            return;
        }
        if !self.seen.insert(id.clone()) {
            return self.problem(line, &id, Reason::Duplicate);
        }
        if id.is_empty() {
            self.out.name = language_name(&join(&parts));
            return;
        }
        if e.fuzzy || !self.sources.contains(id.as_str()) {
            return;
        }
        let msg = join(&parts);
        let bare = msg.trim_matches(is_space);
        if bare.is_empty() {
            return;
        }
        if let Err((line, reason)) = check(&id, &msg, &parts) {
            return self.problem(line, &id, reason);
        }
        // spaces around a text are layout (menu indents): as in the source
        let start = &id[..id.len() - id.trim_start_matches(is_space).len()];
        let end = &id[id.trim_end_matches(is_space).len()..];
        self.out
            .texts
            .push((id.clone(), format!("{start}{bare}{end}")));
    }
}

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\n' | '\u{A0}' | '\u{202F}' | '\u{3000}')
}

fn unquote(s: &str) -> Result<String, Reason> {
    let Some(inner) = s.strip_prefix('"') else {
        return Err(Reason::Junk);
    };
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' if chars.as_str().trim().is_empty() => return Ok(out),
            '"' => return Err(Reason::AfterQuote),
            '\\' => out.push(match chars.next() {
                Some('n') => '\n',
                Some('t') => '\t',
                Some('r') => '\r',
                Some(c @ ('"' | '\\')) => c,
                Some(_) => return Err(Reason::BadEscape),
                None => return Err(Reason::Unterminated),
            }),
            c => out.push(c),
        }
    }
    Err(Reason::Unterminated)
}

/// The rules for one translation. `parts` give the line of a wrong character.
fn check(source: &str, msg: &str, parts: &Parts) -> Result<(), (usize, Reason)> {
    let first = parts.first().map_or(0, |p| p.0);
    let joiners = msg.chars().any(needs_joiners);
    let mut marks = 0;
    for (line, part) in parts {
        for c in part.chars() {
            marks = if is_mark(c) { marks + 1 } else { 0 };
            let reason = match c {
                '\n' => continue,
                '\t' if source.contains('\t') => continue,
                c if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') => Reason::Control(c),
                '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => Reason::Direction,
                '\u{200C}'..='\u{200F}' | '\u{61C}' if joiners => continue,
                c if is_invisible(c) => Reason::Invisible(c),
                // a pile of accents reaches over the neighbouring lines
                c if marks > 3 => Reason::Invisible(c),
                _ => continue,
            };
            return Err((*line, reason));
        }
    }
    let count = |s: &str| s.matches('\n').count();
    if count(msg) > count(source) {
        return Err((first, Reason::LineBreaks));
    }
    let want = placeholders(source).unwrap_or_default();
    match placeholders(msg) {
        None => return Err((first, Reason::Brace)),
        Some(have) if have != want => {
            return Err((first, Reason::Placeholders(want.join(" "))));
        }
        _ => {}
    }
    let max = source.chars().count() * 4 + 60;
    if msg.chars().count() > max {
        return Err((first, Reason::TooLong(max)));
    }
    if has_new_address(msg, source) {
        return Err((first, Reason::Address));
    }
    Ok(())
}

/// `{}` and `{name}` of a text, sorted; `None` if there are other braces.
fn placeholders(s: &str) -> Option<Vec<&str>> {
    let mut found = Vec::new();
    let mut rest = s;
    while let Some(at) = rest.find(['{', '}']) {
        let end = rest[at..].find('}')?;
        let token = &rest[at..=at + end];
        let name = token.strip_prefix('{')?.strip_suffix('}')?;
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return None;
        }
        found.push(token);
        rest = &rest[at + end + 1..];
    }
    found.sort_unstable();
    Some(found)
}

/// Accents that are characters of their own and pile up over a letter.
fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36F}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}'
        | '\u{20D0}'..='\u{20FF}' | '\u{FE20}'..='\u{FE2F}')
}

/// Scripts that are written with joiners and direction marks: from Hebrew
/// and Arabic to the scripts of India, Burma and Cambodia.
fn needs_joiners(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{61B}' | '\u{61D}'..='\u{109F}' | '\u{1780}'..='\u{17B3}'
        | '\u{FB1D}'..='\u{FDCF}' | '\u{FE70}'..='\u{FEFC}')
}

/// Characters that show nothing, or something else on every computer.
fn is_invisible(c: char) -> bool {
    let n = c as u32;
    matches!(n,
        0xAD | 0x34F | 0x61C | 0x115F | 0x1160 | 0x17B4 | 0x17B5 | 0x180B..=0x180F
        | 0x200B..=0x200F | 0x2060..=0x2064 | 0x206A..=0x206F | 0x2800 | 0x3164
        | 0xE000..=0xF8FF | 0xFDD0..=0xFDEF | 0xFE00..=0xFE0F | 0xFEFF | 0xFFA0
        | 0xFFF0..=0xFFFD | 0x1D173..=0x1D17A | 0xE0000..=0x10FFFF)
        || n & 0xFFFE == 0xFFFE
}

/// Chinese, Japanese and Korean write no spaces around a foreign word.
fn is_cjk(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{11FF}' | '\u{2E80}'..='\u{A4CF}' | '\u{AC00}'..='\u{D7FF}'
        | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FFEF}' | '\u{20000}'..='\u{3FFFF}')
}

/// Endings of addresses: the common ones, and those of the countries whose
/// languages the program has. No list can be complete; the point is that a
/// text of the program should not send anybody anywhere.
const ENDINGS: &[&str] = &[
    "com",
    "net",
    "org",
    "info",
    "biz",
    "io",
    "app",
    "dev",
    "eu",
    "me",
    "tv",
    "fm",
    "xyz",
    "top",
    "site",
    "website",
    "online",
    "shop",
    "store",
    "club",
    "live",
    "link",
    "click",
    "icu",
    "vip",
    "pro",
    "name",
    "mobi",
    "download",
    "zip",
    "page",
    "web",
    "cloud",
    "ai",
    "gg",
    "cc",
    "co",
    "ly",
    "to",
    "tk",
    "ml",
    "ga",
    "cf",
    "gq",
    "su",
    "ru",
    "ua",
    "by",
    "cn",
    "tw",
    "hk",
    "jp",
    "kr",
    "in",
    "uk",
    "us",
    "ca",
    "au",
    "de",
    "at",
    "ch",
    "fr",
    "be",
    "es",
    "mx",
    "ar",
    "it",
    "pl",
    "cz",
    "sk",
    "pt",
    "br",
    "nl",
    "se",
    "no",
    "dk",
    "fi",
    "ie",
    "tr",
    "рф",
    "укр",
    "бел",
    "онлайн",
    "сайт",
];
const CJK_ENDINGS: &[&str] = &["中国", "中國", "公司", "网络", "网址", "한국", "닷컴"];

/// Does `msg` have a web or e-mail address that `source` does not have?
fn has_new_address(msg: &str, source: &str) -> bool {
    if !msg.contains(['.', '．', '｡', '。', ':', '：', '@', '＠']) {
        return false;
    }
    let source = source.to_lowercase();
    // the full-width forms work as well as the plain ones
    let msg = msg
        .to_lowercase()
        .replace(['．', '｡'], ".")
        .replace('＠', "@")
        .replace('：', ":")
        .replace('／', "/");
    let count = |s: &str| s.matches('@').count();
    if count(&msg) > count(&source) {
        return true;
    }
    // compared as whole words: "pyra.com" is not in "radiopyra.com"
    let inside = |c: char| !c.is_whitespace() && !is_cjk(c) && !",;()<>\"'«»„“”".contains(c);
    let bare = |word: &str| {
        word.trim_matches(|c: char| !c.is_alphanumeric())
            .to_string()
    };
    let known: HashSet<String> = source.split(|c| !inside(c)).map(bare).collect();
    let chars: Vec<char> = msg.chars().collect();
    let is_new = |at: usize| {
        let from = chars[..at].iter().rposition(|c| !inside(*c));
        let to = chars[at..].iter().position(|c| !inside(*c));
        let word: String = chars[from.map_or(0, |i| i + 1)..to.map_or(chars.len(), |i| at + i)]
            .iter()
            .collect();
        let word = bare(&word);
        word.is_empty() || !known.contains(&word)
    };
    for (i, c) in chars.iter().enumerate() {
        let rest = &chars[i + 1..];
        let found = match c {
            ':' => rest.starts_with(&['/', '/']),
            '.' | '。' if i > 0 && chars[i - 1].is_alphanumeric() => {
                is_address_dot(&chars[..i], rest, *c)
            }
            _ => false,
        };
        if found && is_new(i) {
            return true;
        }
    }
    false
}

/// Is this dot, with a letter or digit before it, part of an address?
fn is_address_dot(before: &[char], after: &[char], dot: char) -> bool {
    let len = after
        .iter()
        .position(|c| !c.is_alphanumeric() || is_cjk(*c))
        .unwrap_or(after.len());
    let label: String = after[..len].iter().collect();
    let next = after.get(len);
    let start = before
        .iter()
        .rposition(|c| !c.is_alphanumeric() || is_cjk(*c))
        .map_or(0, |i| i + 1);
    let word: String = before[start..].iter().collect();
    if label.is_empty() {
        let rest: String = after.iter().take(2).collect();
        return dot == '.' && CJK_ENDINGS.contains(&rest.as_str());
    }
    if word == "www" {
        return true;
    }
    // "m.in." is Polish for "among others"
    if ENDINGS.contains(&label.as_str()) && next != Some(&'-') {
        return !(word == "m" && label == "in");
    }
    // unknown.ending/path
    if next == Some(&'/') && after.get(len + 1).is_some_and(|c| c.is_alphanumeric()) {
        return label.chars().count() > 1 && label.chars().all(char::is_alphabetic);
    }
    // 10.20.30.40
    let number = |s: &str| !s.is_empty() && s.len() < 4 && s.bytes().all(|b| b.is_ascii_digit());
    let mut numbers = after[..].split(|c| *c == '.').map(|p| {
        let digits = p.iter().position(|c| !c.is_ascii_digit());
        (
            p[..digits.unwrap_or(p.len())].iter().collect::<String>(),
            digits.is_none(),
        )
    });
    let mut quad = || {
        let (a, a_ends) = numbers.next()?;
        let (b, b_ends) = numbers.next()?;
        let (c, _) = numbers.next()?;
        Some(a_ends && b_ends && number(&a) && number(&b) && number(&c))
    };
    number(&word) && quad() == Some(true)
}

/// A language name from the header, if it can stand in the menu.
fn language_name(header: &str) -> Option<String> {
    let name = header.lines().find_map(|l| {
        let (key, value) = l.split_once(':')?;
        key.trim()
            .eq_ignore_ascii_case("X-Language-Name")
            .then_some(value.trim())
    })?;
    let parts = vec![(1, name.to_string())];
    let fits = !name.is_empty() && name.chars().count() <= 40;
    (fits && !name.contains(['{', '}']) && check("", name, &parts).is_ok())
        .then(|| name.to_string())
}

/// A text for a message: one line, at most 60 characters.
fn shorten(text: &str) -> String {
    let mut out = String::new();
    for (i, word) in text.split_whitespace().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    if out.chars().count() > 60 {
        out = out.chars().take(59).collect::<String>() + "…";
    }
    out
}

/// The same for a text that is not ours. A message about a damaged file must
/// not pass on what the file wants to say, so only a harmless scrap is shown.
pub fn quote(text: &str) -> String {
    let safe: String = text
        .chars()
        .take(200)
        .map(|c| match c {
            '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => '·',
            c if c.is_control() || is_invisible(c) || is_mark(c) => '·',
            c => c,
        })
        .collect();
    if has_new_address(&safe, "") {
        return String::new();
    }
    let short = shorten(&safe);
    if short.chars().count() > 40 {
        return short.chars().take(39).collect::<String>() + "…";
    }
    short
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCES: &[&str] = &[
        "Zapisz",
        "Anuluj",
        "Bufor: {}%",
        "Błąd {name}: {e}",
        "    Audio",
        "Wiersz 1\nWiersz 2",
        "Zobacz https://radiopyra.com albo napisz",
    ];

    fn sources() -> HashSet<&'static str> {
        SOURCES.iter().copied().collect()
    }

    fn entry(id: &str, msg: &str) -> String {
        format!("msgid \"{id}\"\nmsgstr \"{msg}\"\n\n")
    }

    /// Lines 1-4: the header and an empty line. Entries begin in line 5.
    fn file(body: &str) -> String {
        format!(
            "msgid \"\"\nmsgstr \"\"\n\"X-Language-Name: Kaszëbsczi\\n\"\n\n{body}{}",
            entry("Anuluj", "Cancel")
        )
    }

    fn good() -> String {
        file(
            &[
                "# comment\n#. Save\n#: ui/x.slint\n#, c-format\n",
                &entry("Zapisz", "Guardar"),
                &entry("Bufor: {}%", "Búfer: {} %"),
                &entry("Błąd {name}: {e}", "{e} - {name}: error"),
                &entry("    Audio", "Audio "),
                "msgid \"\"\n\"Wiersz 1\\n\"\n\"Wiersz 2\"\nmsgstr \"\"\n\"Línea \\\"1\\\"\\n\"\n\"Línea 2\"\n",
                &entry(
                    "Zobacz https://radiopyra.com albo napisz",
                    "Visita https://radiopyra.com, p.ej. hoy",
                ),
                // skipped: from another version, with a context, obsolete
                &entry("Nieznany tekst {}", "Texto {a} evil.com"),
                "msgctxt \"menu\"\nmsgid \"Zapisz\"\nmsgstr \"Otro\"\n\n",
                "#~ msgid \"Stary\"\n#~ msgstr \"Viejo\"\n\n",
            ]
            .concat(),
        )
    }

    #[test]
    fn a_good_file() {
        let plain = good();
        let expected = [
            ("Zapisz", "Guardar"),
            ("Bufor: {}%", "Búfer: {} %"),
            ("Błąd {name}: {e}", "{e} - {name}: error"),
            ("    Audio", "    Audio"),
            ("Wiersz 1\nWiersz 2", "Línea \"1\"\nLínea 2"),
            (
                "Zobacz https://radiopyra.com albo napisz",
                "Visita https://radiopyra.com, p.ej. hoy",
            ),
            ("Anuluj", "Cancel"),
        ];
        // also with a byte order mark and Windows line ends
        for text in [
            plain.clone(),
            format!("\u{FEFF}{plain}"),
            plain.replace('\n', "\r\n"),
        ] {
            let c = read(text.as_bytes(), &sources());
            assert_eq!(c.problems, []);
            assert_eq!(c.name.as_deref(), Some("Kaszëbsczi"));
            let texts: Vec<_> = c
                .texts
                .iter()
                .map(|(a, b)| (a.as_str(), b.as_str()))
                .collect();
            assert_eq!(texts, expected);
        }
    }

    #[test]
    fn fuzzy_and_empty_are_untranslated() {
        let body = "#, fuzzy\nmsgid \"Zapisz\"\nmsgstr \"evil.com {x\"\n\n".to_string()
            + &entry("Bufor: {}%", "")
            + &entry("    Audio", "  ");
        let c = read(file(&body).as_bytes(), &sources());
        assert_eq!(c.problems, []);
        assert_eq!(c.texts, [("Anuluj".to_string(), "Cancel".to_string())]);
    }

    /// One bad file for every rule: the body (it begins in line 5), the
    /// expected line, text and reason.
    #[test]
    fn bad_files() {
        let save = |msg: &str| entry("Zapisz", msg);
        let long = "x".repeat(6 * 4 + 61);
        let names = || Reason::Placeholders("{e} {name}".into());
        #[rustfmt::skip]
        let cases: Vec<(String, usize, &str, Reason)> = vec![
            // syntax
            ("msgid \"Zapisz\"\nmsgstr \"Save\n\n".into(), 6, "msgstr \"Save", Reason::Unterminated),
            ("msgid \"Zapisz\"\nmsgstr \"Save\\\n\n".into(), 6, "msgstr \"Save\\", Reason::Unterminated),
            ("msgid \"Zapisz\nmsgstr \"Save\"\n\n".into(), 5, "msgid \"Zapisz", Reason::Unterminated),
            (save("a \"b\" c"), 6, "msgstr \"a \"b\" c\"", Reason::AfterQuote),
            (save("a\\x41"), 6, "msgstr \"a\\x41\"", Reason::BadEscape),
            ("msgstr \"Save\"\n\n".into(), 5, "msgstr \"Save\"", Reason::NoMsgid),
            (save("Save") .trim_end().to_string() + "\nmsgstr \"B\"\n\n", 7, "msgstr \"B\"", Reason::NoMsgid),
            ("msgid \"Zapisz\"\n\n".into(), 5, "Zapisz", Reason::NoMsgstr),
            ("Zapisz = Save\n\n".into(), 5, "Zapisz = Save", Reason::Junk),
            ("msgid Zapisz\nmsgstr \"\"\n\n".into(), 5, "msgid Zapisz", Reason::Junk),
            (save("A") + &save("B"), 8, "Zapisz", Reason::Duplicate),
            ("msgid \"Zapisz\"\nmsgid_plural \"b\"\nmsgstr[0] \"c\"\nmsgstr[1] \"d\"\n\n".into(), 6, "Zapisz", Reason::Plural),
            // placeholders
            (entry("Błąd {name}: {e}", "Error {name}"), 6, "Błąd {name}: {e}", names()),
            (entry("Błąd {name}: {e}", "Error {name}: {e} {e}"), 6, "Błąd {name}: {e}", names()),
            (entry("Błąd {name}: {e}", "Error {Name}: {e}"), 6, "Błąd {name}: {e}", names()),
            (save("Save {}"), 6, "Zapisz", Reason::Placeholders(String::new())),
            (entry("Bufor: {}%", "Buffer: { }%"), 6, "Bufor: {}%", Reason::Brace),
            (entry("Bufor: {}%", "Buffer: {}% {"), 6, "Bufor: {}%", Reason::Brace),
            (entry("Bufor: {}%", "Buffer: {{}}%"), 6, "Bufor: {}%", Reason::Brace),
            (save("}Save"), 6, "Zapisz", Reason::Brace),
            // characters
            (save("Save\\nnow"), 6, "Zapisz", Reason::LineBreaks),
            (save("Save\\tnow"), 6, "Zapisz", Reason::Control('\t')),
            (save("Save\\r"), 6, "Zapisz", Reason::Control('\r')),
            (save("Save\u{7}"), 6, "Zapisz", Reason::Control('\u{7}')),
            (save("Save\u{1B}[31m"), 6, "Zapisz", Reason::Control('\u{1B}')),
            (save("Save\u{85}"), 6, "Zapisz", Reason::Control('\u{85}')),
            (save("Save\u{2028}"), 6, "Zapisz", Reason::Control('\u{2028}')),
            (save("Save\u{202E}evaS"), 6, "Zapisz", Reason::Direction),
            (save("Save\u{2066}"), 6, "Zapisz", Reason::Direction),
            (save("Sa\u{200B}ve"), 6, "Zapisz", Reason::Invisible('\u{200B}')),
            (save("Sa\u{200D}ve"), 6, "Zapisz", Reason::Invisible('\u{200D}')),
            (save("Sa\u{AD}ve"), 6, "Zapisz", Reason::Invisible('\u{AD}')),
            (save("Save\u{3164}"), 6, "Zapisz", Reason::Invisible('\u{3164}')),
            (save("Save\u{E0041}"), 6, "Zapisz", Reason::Invisible('\u{E0041}')),
            (save("Save\u{FFFD}"), 6, "Zapisz", Reason::Invisible('\u{FFFD}')),
            (save("Save\u{E000}"), 6, "Zapisz", Reason::Invisible('\u{E000}')),
            (save("Sa\u{301}\u{302}\u{303}\u{304}ve"), 6, "Zapisz", Reason::Invisible('\u{304}')),
            // the line of the character, not of msgstr
            ("msgid \"Zapisz\"\nmsgstr \"\"\n\"Save \"\n\"n\u{200B}ow\"\n\n".into(), 8, "Zapisz", Reason::Invisible('\u{200B}')),
            // length and addresses
            (save(&long), 6, "Zapisz", Reason::TooLong(84)),
            (save("Save: evil.com"), 6, "Zapisz", Reason::Address),
        ];
        for (body, line, text, reason) in cases {
            let c = read(file(&body).as_bytes(), &sources());
            let expected = Problem {
                line,
                text: text.into(),
                reason,
            };
            assert_eq!(c.problems, [expected], "{body}");
            // the text is not used, the others are (built-in files)
            assert!(c.texts.iter().any(|(s, _)| s == "Anuluj"), "{body}");
        }
    }

    #[test]
    fn whole_files() {
        let first = |bytes: &[u8]| {
            let mut c = read(bytes, &sources());
            assert!(c.texts.is_empty());
            assert_eq!(c.problems.len(), 1);
            let p = c.problems.remove(0);
            (p.line, p.reason)
        };
        let utf16: Vec<u8> = good().encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(first(&utf16), (0, Reason::Utf16));
        assert_eq!(
            first(&[&[0xFF, 0xFE][..], &utf16].concat()),
            (0, Reason::Utf16)
        );
        let mut latin = good().into_bytes();
        let at = latin.windows(2).position(|w| w == "ú".as_bytes()).unwrap();
        latin.splice(at..at + 2, [0xFA]);
        let line = latin[..at].iter().filter(|b| **b == b'\n').count() + 1;
        assert_eq!(first(&latin), (line, Reason::NotUtf8));
        assert_eq!(first(b""), (0, Reason::Empty));
        assert_eq!(
            first(entry("Zapisz", "").as_bytes()),
            (0, Reason::Empty),
            "a template that nobody has touched"
        );
        assert_eq!(first(&vec![b'#'; MAX_SIZE + 1]), (0, Reason::TooLarge));
        // a file of nothing but errors ends early
        let junk = "x\n".repeat(100_000);
        assert_eq!(
            read(junk.as_bytes(), &sources()).problems.len(),
            MAX_PROBLEMS
        );
    }

    #[test]
    fn addresses() {
        let source = "Baza: radiopyra.com, więcej na https://radiopyra.com/en i serwer 127.0.0.1";
        for bad in [
            "evil.com",
            "Zobacz EVIL.COM!",
            "http://evil",
            "https://radiopyra.com/other",
            "radiopyra.com.evil.org",
            "notradiopyra.com",
            "pyra.com",
            "radiopyra.com/virus",
            "www.evil",
            "t.me/evil",
            "jan@example",
            "jan＠example",
            "请访问evil.com查看",
            "请访问evil．com",
            "evil。com",
            "例子.中国",
            "пример.рф",
            "evil.rocks/now",
            "10.20.30.40",
            "a.co.uk",
        ] {
            assert!(has_new_address(bad, source), "{bad}");
        }
        for fine in [
            "Datenbank: radiopyra.com",
            "Siehe https://radiopyra.com/en.",
            "(https://radiopyra.com/en)",
            "请访问radiopyra.com。",
            "Server 127.0.0.1, version 1.0.0-beta.3, 2.5 MB, 44.1 kHz, 1.2.3",
            "m.in. to, z.B. das, p.ej. esto, e.g. this, t.ex. det, bl.a. den, т.е. это, s.r.o.",
            "Ende. Neu... Schluss",
            "es.po, README.txt, radiopyra.log, MP3/AAC, wł./wył.",
            "停止。中国电台。",
            "",
        ] {
            assert!(!has_new_address(fine, source), "{fine}");
        }
    }

    #[test]
    fn scripts_with_joiners() {
        for (msg, ok) in [
            ("ذخیره\u{200C}سازی", true),
            ("שמור\u{200F}", true),
            ("क\u{94D}\u{200D}ष", true),
            ("保存\u{3000}する", true),
            ("Save\u{200F}", false),
        ] {
            let c = read(file(&entry("Zapisz", msg)).as_bytes(), &sources());
            assert_eq!(c.problems.is_empty(), ok, "{msg:?}");
        }
    }

    #[test]
    fn texts_of_a_template() {
        assert_eq!(
            ids(&good())[..5],
            [
                "Zapisz",
                "Bufor: {}%",
                "Błąd {name}: {e}",
                "    Audio",
                "Wiersz 1\nWiersz 2"
            ]
        );
    }

    #[test]
    fn names_in_the_header() {
        let name = |n: &str| language_name(&format!("Language: xx\nX-Language-Name: {n}\n"));
        assert_eq!(name("Українська").as_deref(), Some("Українська"));
        for bad in ["", "evil.com", "a\u{202E}b", "a\tb", "{x}", &"x".repeat(41)] {
            assert_eq!(name(bad), None, "{bad:?}");
        }
        assert_eq!(language_name("Language: es\n"), None);
    }

    #[test]
    fn messages_do_not_repeat_the_file() {
        // not ours, so shortened, cleaned, and without its address
        assert_eq!(quote("Visit evil.com now"), "");
        assert_eq!(quote("a\u{202E}b\u{7}c"), "a·b·c");
        assert_eq!(quote(&"słowo ".repeat(50)).chars().count(), 40);
        assert_eq!(shorten("a\n b"), "a b");
    }

    /// Whatever happens to a file, reading it ends, does not panic, and what
    /// it lets through obeys the rules.
    #[test]
    fn random_damage() {
        let original = good().into_bytes();
        let mut seed = 0x5EED_u64;
        let mut random = |n: usize| {
            // xorshift
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        const BITS: &[&[u8]] = &[
            b"\"",
            b"\\",
            b"{",
            b"}",
            b"\n",
            b"\r",
            b"\0",
            b"msgid ",
            b"msgstr ",
            b"msgstr[",
            b"#,",
            b"fuzzy",
            b"://",
            b".com",
            b"\xFF",
            b"\xE2\x80\xAE",
            b"\xE2\x80\x8B",
            b"@",
            b"\xEF\xBC\x8E",
        ];
        let known = sources();
        let mut refused = 0;
        for _ in 0..3000 {
            let mut bytes = original.clone();
            for _ in 0..=random(4) {
                let at = random(bytes.len());
                let end = (at + random(12)).min(bytes.len());
                match random(4) {
                    0 => bytes[at] = random(256) as u8,
                    1 => drop(bytes.drain(at..end)),
                    2 => {
                        let copy = bytes[at..end].to_vec();
                        let to = random(bytes.len());
                        bytes.splice(to..to, copy);
                    }
                    _ => {
                        let bit = BITS[random(BITS.len())];
                        bytes.splice(at..at, bit.iter().copied());
                    }
                }
            }
            let c = read(&bytes, &known);
            refused += usize::from(!c.problems.is_empty());
            for (id, msg) in &c.texts {
                assert!(known.contains(id.as_str()));
                assert_eq!(placeholders(id), placeholders(msg));
                assert!(!has_new_address(msg, id));
                assert!(msg.chars().all(|c| c == '\n' || !c.is_control()));
            }
            for p in &c.problems {
                assert!(p.text.chars().count() <= 60);
                assert!(!p.reason.describe(true).is_empty());
                assert!(!p.reason.describe(false).is_empty());
            }
        }
        assert!(refused > 1200, "{refused}");
    }
}
