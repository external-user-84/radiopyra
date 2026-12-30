//! People's own translations: `.po` files in the folder `translations` of
//! the data folder (decision D20). Files are looked up only in the listing of
//! that folder, never opened by a name that comes from anywhere else, and
//! read by the strict reader in [`crate::po`].

use std::collections::HashSet;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::lang::{self, Language};
use crate::po::{self, Catalog, Problem, Reason};

pub const DIR: &str = "translations";
/// More files are not looked at.
const MAX_FILES: usize = 50;
const TEMPLATE: &str = "template.po";
const README: &str = "README.txt";

/// A file in the folder.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnFile {
    /// Its name, also the value of the saved language setting.
    pub file: String,
    /// Its entry in the menu, such as "Español - es.po" or "Español - es.po (!)".
    pub label: String,
    /// The built-in language nearest to it: for web pages, dates and so on.
    pub nearest: &'static Language,
    /// Why it cannot be used; empty = it can.
    pub problems: Vec<Problem>,
    stamp: Stamp,
}

/// Changes when the file does.
type Stamp = Option<(u64, SystemTime)>;

#[derive(Default)]
pub struct Folder {
    dir: PathBuf,
    files: Vec<OwnFile>,
}

impl Folder {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            dir: data_dir.join(DIR),
            files: Vec::new(),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn files(&self) -> &[OwnFile] {
        &self.files
    }

    pub fn find(&self, file: &str) -> Option<&OwnFile> {
        self.files.iter().find(|f| f.file == file)
    }

    /// Look at the folder again; only new and changed files are read.
    /// Returns whether anything is different now.
    pub fn refresh(&mut self, sources: &HashSet<&str>) -> bool {
        let mut names: Vec<String> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| code_of(n).is_some() && !n.eq_ignore_ascii_case(TEMPLATE))
            .take(10 * MAX_FILES)
            .collect();
        names.sort_by_key(|n| n.to_lowercase());
        names.truncate(MAX_FILES);
        let files: Vec<OwnFile> = names
            .into_iter()
            .map(|name| {
                let stamp = stamp(&self.dir.join(&name));
                match self.find(&name) {
                    Some(old) if stamp.is_some() && old.stamp == stamp => old.clone(),
                    _ => look(&self.dir, name, stamp, sources).0,
                }
            })
            .collect();
        let changed = files != self.files;
        self.files = files;
        changed
    }

    /// Read a file of the listing now. Its entry is brought up to date, and
    /// the texts are returned if they can be used.
    pub fn load(
        &mut self,
        file: &str,
        sources: &HashSet<&str>,
    ) -> Option<(&OwnFile, Vec<(String, String)>)> {
        let at = self.files.iter().position(|f| f.file == file)?;
        let stamp = stamp(&self.dir.join(file));
        let (entry, texts) = look(&self.dir, file.to_string(), stamp, sources);
        self.files[at] = entry;
        Some((&self.files[at], texts))
    }

    /// Create the folder with a fresh template and the instructions.
    pub fn prepare(&self, template: &str, sources: &HashSet<&str>) -> io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let path = self.dir.join(TEMPLATE);
        // somebody may have translated the template itself: keep that
        let used = read_file(&path).is_ok_and(|bytes| {
            let c = po::read(&bytes, sources);
            !c.texts.is_empty() || c.problems.iter().any(|p| p.reason != Reason::Empty)
        });
        if used {
            let free = (1..)
                .map(|n| self.dir.join(format!("template-{n}.po")))
                .find(|p| p.symlink_metadata().is_err())
                .expect("some number is free");
            std::fs::rename(&path, free)?;
        }
        replace(&path, template)?;
        replace(&self.dir.join(README), README_TEXT)
    }
}

/// Write a file by renaming, so that a link in its place is replaced and not
/// followed.
fn replace(path: &Path, text: &str) -> io::Result<()> {
    let new = path.with_extension("new");
    let _ = std::fs::remove_file(&new);
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&new)
        .and_then(|mut f| io::Write::write_all(&mut f, text.as_bytes()))?;
    std::fs::rename(&new, path)
}

/// The part of the name before ".po"; `None` for other files.
fn code_of(name: &str) -> Option<&str> {
    let at = name.len().checked_sub(3)?;
    let end = name.get(at..)?;
    end.eq_ignore_ascii_case(".po").then(|| &name[..at])
}

/// "es", "pt_BR", "zh-Hant-TW", "ca@valencia"
fn is_language_code(code: &str) -> bool {
    let mut parts = code.split(['_', '-', '@']);
    let base = parts.next().unwrap_or_default();
    let rest: Vec<&str> = parts.collect();
    (2..=3).contains(&base.len())
        && base.bytes().all(|b| b.is_ascii_alphabetic())
        && rest.len() <= 3
        && rest
            .iter()
            .all(|p| (2..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

fn stamp(path: &Path) -> Stamp {
    let m = path.symlink_metadata().ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// Only regular files, and never more than the limit.
fn read_file(path: &Path) -> Result<Vec<u8>, Reason> {
    let meta = path.symlink_metadata().map_err(|_| Reason::Unreadable)?;
    if !meta.is_file() {
        return Err(Reason::NotAFile);
    }
    if meta.len() > po::MAX_SIZE as u64 {
        return Err(Reason::TooLarge);
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(po::MAX_SIZE as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| Reason::Unreadable)?;
    Ok(bytes)
}

fn look(
    dir: &Path,
    file: String,
    stamp: Stamp,
    sources: &HashSet<&str>,
) -> (OwnFile, Vec<(String, String)>) {
    let code = code_of(&file).unwrap_or(&file);
    let good_name = is_language_code(code);
    let content = if good_name {
        read_file(&dir.join(&file)).map(|bytes| po::read(&bytes, sources))
    } else {
        Err(Reason::BadName)
    };
    let Catalog {
        name,
        texts,
        problems,
    } = content.unwrap_or_else(|reason| Catalog {
        problems: vec![Problem {
            line: 0,
            text: String::new(),
            reason,
        }],
        ..Catalog::default()
    });
    let label = if good_name {
        let base = code.split(['_', '-', '@']).next().unwrap_or_default();
        let known = |c: &str| lang::by_code(&c.to_ascii_lowercase()).map(|l| l.name.to_string());
        // "zh_TW" may say in the file that it is not the built-in "zh"
        let name = known(code).or(name).or_else(|| known(base));
        format!("{} - {file}", name.unwrap_or_else(|| code.to_string()))
    } else {
        po::quote(&file)
    };
    let mark = if problems.is_empty() { "" } else { " (!)" };
    let own = OwnFile {
        label: format!("{label}{mark}").trim_start().to_string(),
        nearest: lang::for_system(good_name.then_some(code)),
        file,
        problems,
        stamp,
    };
    let texts = if own.problems.is_empty() {
        texts
    } else {
        Vec::new()
    };
    (own, texts)
}

const README_TEXT: &str = "\
RadioPyra - własne tłumaczenia
==============================

1. Skopiuj plik template.po i nazwij kopię kodem języka, np. es.po, uk.po
   albo pt_BR.po.
2. Otwórz kopię w bezpłatnym programie Poedit (https://poedit.net),
   przetłumacz teksty i zapisz. Przy każdym jest jego wersja angielska.
   To, co w klamrach, np. {name}, zostaw bez zmian. Tekst bez tłumaczenia
   program pokaże po angielsku.
3. W RadioPyra kliknij okno prawym przyciskiem myszy, wybierz Język
   i pozycję z nazwą swojego pliku. Po poprawkach zapisz plik i wybierz ją
   jeszcze raz.

Znak (!) przy nazwie znaczy, że w pliku jest błąd. Wybierz tę pozycję, a
program powie, co jest nie tak i w którym wierszu.

Języka, którego program nie zna, nie nazwie sam: dopisz w nagłówku pliku
wiersz \"X-Language-Name: Українська\\n\" ze swoją nazwą.

Pliki template.po i README.txt program tworzy na nowo, więc nie zapisuj
w nich swojej pracy.

Gotowe tłumaczenie chętnie dołączymy do programu:
https://github.com/external-user-84/radiopyra/issues


RadioPyra - your own translations
=================================

1. Copy the file template.po and name the copy with the code of the
   language, for example es.po, uk.po or pt_BR.po.
2. Open the copy in the free program Poedit (https://poedit.net), translate
   the texts and save. Every text comes with its English version. Leave what
   is in braces, such as {name}, unchanged. The program shows a text without
   a translation in English.
3. In RadioPyra right-click the window, choose Language and the entry with
   the name of your file. After corrections save the file and choose it
   again.

The mark (!) next to a name means that the file has an error. Choose that
entry, and the program tells you what is wrong and in which line.

The program cannot name a language that it does not know: add the line
\"X-Language-Name: Українська\\n\" with your name to the header of the file.

The program writes template.po and README.txt anew, so do not keep your work
in them.

We will gladly add a finished translation to the program:
https://github.com/external-user-84/radiopyra/issues
";

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE_TEXT: &str = "msgid \"\"\nmsgstr \"\"\n\nmsgid \"Zapisz\"\nmsgstr \"\"\n";

    fn sources() -> HashSet<&'static str> {
        HashSet::from(["Zapisz", "Anuluj"])
    }

    fn test_folder(name: &str) -> (PathBuf, Folder) {
        let data = std::env::temp_dir().join(format!("radiopyra-po-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let f = Folder::new(&data);
        (data, f)
    }

    fn po(id: &str, msg: &str) -> String {
        format!("msgid \"{id}\"\nmsgstr \"{msg}\"\n")
    }

    #[test]
    fn codes() {
        for good in ["es", "pt_BR", "pt-br", "zh-Hant-TW", "ca@valencia", "csb"] {
            assert!(is_language_code(good), "{good}");
        }
        for bad in [
            "", "e", "espa", "es_", "es..", "../es", "es mx", "éé", "template", "es_a/b",
        ] {
            assert!(!is_language_code(bad), "{bad}");
        }
        assert_eq!(code_of("es.PO"), Some("es"));
        assert_eq!(code_of("es.mo"), None);
        assert_eq!(code_of("ó"), None);
        assert_eq!(code_of("€o"), None);
    }

    #[test]
    fn listing_and_loading() {
        let (data, mut f) = test_folder("list");
        assert!(!f.refresh(&sources()), "no folder, no files");
        f.prepare(TEMPLATE_TEXT, &sources()).unwrap();
        let write = |name: &str, text: &str| std::fs::write(f.dir().join(name), text).unwrap();
        write("es.po", &po("Zapisz", "Guardar"));
        write("pt_BR.po", &po("Zapisz", "Salvar"));
        write(
            "uk.po",
            &("msgid \"\"\nmsgstr \"X-Language-Name: Українська\\n\"\n\n".to_string()
                + &po("Zapisz", "Зберегти")),
        );
        write("eo.po", &po("Zapisz", "Konservi"));
        write("fr.po", &po("Zapisz", "Enregistrer {x}"));
        write("moje tłumaczenie.po", &po("Zapisz", "x"));
        write("es.mo", "");
        write("es.po~", "");
        std::fs::create_dir(f.dir().join("de.po")).unwrap();
        let dir = f.dir().to_path_buf();
        assert!(f.refresh(&sources()));
        assert!(!f.refresh(&sources()), "nothing new");
        let labels: Vec<_> = f.files().iter().map(|x| x.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Deutsch - de.po (!)",
                "eo - eo.po",
                "Español - es.po",
                "Français - fr.po (!)",
                "moje tłumaczenie.po (!)",
                "Português - pt_BR.po",
                "Українська - uk.po",
            ]
        );
        let reason = |f: &Folder, name: &str| f.find(name).unwrap().problems[0].reason.clone();
        assert_eq!(reason(&f, "de.po"), Reason::NotAFile);
        assert_eq!(reason(&f, "fr.po"), Reason::Placeholders(String::new()));
        assert_eq!(reason(&f, "moje tłumaczenie.po"), Reason::BadName);
        assert_eq!(f.find("pt_BR.po").unwrap().nearest.code, "pt");
        assert_eq!(f.find("uk.po").unwrap().nearest.code, "en");

        let (own, texts) = f.load("es.po", &sources()).unwrap();
        assert_eq!(own.nearest.code, "es");
        assert_eq!(texts, [("Zapisz".into(), "Guardar".into())]);
        assert!(f.load("fr.po", &sources()).unwrap().1.is_empty());
        // only names from the listing
        for name in ["template.po", "../piwnica.pyra", "it.po", ""] {
            assert!(f.load(name, &sources()).is_none(), "{name}");
        }
        // changed on disk since the listing
        std::fs::write(dir.join("es.po"), "junk").unwrap();
        let (own, texts) = f.load("es.po", &sources()).unwrap();
        assert_eq!(own.label, "Español - es.po (!)");
        assert!(texts.is_empty());
        std::fs::remove_file(dir.join("es.po")).unwrap();
        let (own, _) = f.load("es.po", &sources()).unwrap();
        assert_eq!(own.problems[0].reason, Reason::Unreadable);
        assert!(f.refresh(&sources()));
        assert!(f.find("es.po").is_none());

        let big = "#".repeat(po::MAX_SIZE + 1);
        std::fs::write(dir.join("it.po"), big).unwrap();
        for n in 0..60 {
            std::fs::write(dir.join(format!("sv_{n:02}.po")), "").unwrap();
        }
        f.refresh(&sources());
        assert_eq!(f.files().len(), MAX_FILES);
        assert_eq!(reason(&f, "it.po"), Reason::TooLarge);
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn the_template_keeps_work_done_in_it() {
        let (data, f) = test_folder("template");
        let path = f.dir().join(TEMPLATE);
        f.prepare(TEMPLATE_TEXT, &sources()).unwrap();
        f.prepare(TEMPLATE_TEXT, &sources()).unwrap();
        assert!(!f.dir().join("template-1.po").exists(), "nothing to keep");
        std::fs::write(&path, po("Zapisz", "Guardar")).unwrap();
        f.prepare(TEMPLATE_TEXT, &sources()).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), TEMPLATE_TEXT);
        let kept = std::fs::read_to_string(f.dir().join("template-1.po")).unwrap();
        assert!(kept.contains("Guardar"));
        assert!(f.dir().join(README).is_file());
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn links_are_not_followed() {
        let (data, mut f) = test_folder("links");
        f.prepare(TEMPLATE_TEXT, &sources()).unwrap();
        let target = data.join("elsewhere.txt");
        std::fs::write(&target, po("Zapisz", "Guardar")).unwrap();
        std::os::unix::fs::symlink(&target, f.dir().join("es.po")).unwrap();
        std::fs::remove_file(f.dir().join(TEMPLATE)).unwrap();
        std::os::unix::fs::symlink(&target, f.dir().join(TEMPLATE)).unwrap();
        f.refresh(&sources());
        assert_eq!(f.files()[0].problems[0].reason, Reason::NotAFile);
        f.prepare(TEMPLATE_TEXT, &sources()).unwrap();
        assert!(
            std::fs::read_to_string(&target)
                .unwrap()
                .contains("Guardar")
        );
        std::fs::remove_dir_all(&data).unwrap();
    }
}
