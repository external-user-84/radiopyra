use std::collections::HashSet;
use std::path::Path;

// the list of languages and the reader of .po files, as in the program
#[allow(dead_code)]
#[path = "../../crates/radiopyra-app/src/lang.rs"]
mod lang;
#[allow(dead_code)]
#[path = "../../crates/radiopyra-app/src/po.rs"]
mod po;

fn main() {
    // No per-component context, so that the same texts also serve the Rust
    // messages (src/i18n.rs).
    let config = slint_build::CompilerConfiguration::new()
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/main.slint", config).expect("Slint UI must compile");
    own_translate_function();
    pack_translations();
    copy_ffmpeg_dlls();
    windows_resources();
}

/// `@tr()` asks `crate::i18n` for its text.
///
/// Slint can bundle translations, but then no language can be added while
/// the program runs, and its interface for other translators needs a crate
/// that we do not have (decision D20). So the one function that the generated
/// code calls for every `@tr()` is replaced by ours, which takes the same
/// arguments. If a new Slint generates something else, the build stops here.
fn own_translate_function() {
    const SLINTS: &str = "slint::private_unstable_api::translate";
    let out = std::env::var("OUT_DIR").expect("set by Cargo");
    let path = Path::new(&out).join("main.rs");
    let code = std::fs::read_to_string(&path).expect("written by slint_build");
    // the tokens are separated by spaces
    let spaced = SLINTS.replace("::", " :: ");
    let calls = code.matches(&format!("{spaced} (")).count();
    let code = code.replace(&format!("{spaced} ("), "crate :: i18n :: slint_translate (");
    let marked = std::fs::read_dir("ui")
        .expect("the ui folder")
        .flatten()
        .filter_map(|f| std::fs::read_to_string(f.path()).ok())
        .any(|text| text.contains("@tr("));
    assert!(
        marked && calls > 100 && !code.contains("translate_from_bundle") && !code.contains(&spaced),
        "Slint no longer calls {SLINTS} for @tr() ({calls} calls found): \
         see own_translate_function in build.rs and src/i18n.rs"
    );
    std::fs::write(&path, code).expect("OUT_DIR is writable");
}

/// Pack the `.po` files into `translations.zst`. Its parts are separated by
/// U+0002, and a part's name and its texts by U+0001; no text contains these.
/// There is the template, the source texts, which are those of the template,
/// and for each language its texts in the same order.
fn pack_translations() {
    println!("cargo:rerun-if-changed=translations");
    println!("cargo:rerun-if-changed=../../crates/radiopyra-app/src/lang.rs");
    println!("cargo:rerun-if-changed=../../crates/radiopyra-app/src/po.rs");
    let template = std::fs::read_to_string("translations/radiopyra.pot")
        .expect("run translations/update-po.py");
    let sources = po::ids(&template);
    let known: HashSet<&str> = sources.iter().map(String::as_str).collect();
    let mut parts = vec![
        format!("template\u{1}{template}"),
        format!("sources\u{1}{}", sources.join("\u{1}")),
    ];
    for l in lang::LANGUAGES.iter().filter(|l| !l.is_polish()) {
        let path = format!("translations/{}/LC_MESSAGES/radiopyra.po", l.code);
        // a missing file is an empty one: everything in English
        let catalog = po::read(&std::fs::read(&path).unwrap_or_default(), &known);
        for p in catalog.problems {
            // the tests refuse such a file, but it can be tried out
            if p.reason != po::Reason::Empty {
                let reason = p.reason.describe(false);
                println!("cargo:warning={path}, line {}, left out: {reason}", p.line);
            }
        }
        let texts: Vec<&str> = sources
            .iter()
            .map(|s| catalog.texts.iter().find(|(id, _)| id == s))
            .map(|t| t.map_or("", |(_, text)| text))
            .collect();
        parts.push(format!("{}\u{1}{}", l.code, texts.join("\u{1}")));
    }
    let packed = zstd::encode_all(parts.join("\u{2}").as_bytes(), 19).expect("in memory");
    let dir = std::env::var("OUT_DIR").expect("set by Cargo");
    std::fs::write(Path::new(&dir).join("translations.zst"), packed).expect("OUT_DIR is writable");
}

/// Icon, file properties (name, version, author) and manifest of the exe.
#[cfg(windows)]
fn windows_resources() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=radiopyra.ico");
    println!("cargo:rerun-if-changed=radiopyra.manifest");
    let version = env!("CARGO_PKG_VERSION");
    let year = 2026;
    let mut res = winresource::WindowsResource::new();
    res.set_icon("radiopyra.ico")
        .set_manifest_file("radiopyra.manifest")
        .set("ProductName", "RadioPyra")
        .set("FileDescription", "RadioPyra – radio internetowe")
        .set("CompanyName", "Jakub Górny i współtwórcy")
        .set(
            "LegalCopyright",
            &format!("© {year} Jakub Górny i współtwórcy. Licencja GPL-3.0-or-later."),
        )
        .set("OriginalFilename", "radiopyra.exe")
        .set("InternalName", "radiopyra")
        .set("Comments", "https://radiopyra.com")
        .set("ProductVersion", version)
        .set("FileVersion", version)
        // Polish (Poland), Unicode
        .set_language(0x0415);
    if let Err(e) = res.compile() {
        println!("cargo:warning=no Windows resources (icon, version): {e}");
    }
}

#[cfg(not(windows))]
fn windows_resources() {}

/// On Windows, copy the FFmpeg DLLs from `FFMPEG_DIR/bin` next to the built
/// executable so `cargo run` works without touching PATH.
fn copy_ffmpeg_dlls() {
    println!("cargo:rerun-if-env-changed=FFMPEG_DIR");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let Ok(ffmpeg) = std::env::var("FFMPEG_DIR") else {
        return;
    };
    let Ok(out) = std::env::var("OUT_DIR") else {
        return;
    };
    // OUT_DIR = target/<profile>/build/<pkg>-<hash>/out, or since Cargo
    // 1.100 target/<profile>/build/<pkg>/<hash>/out: the profile folder is
    // the one holding "build"
    let Some(profile_dir) = std::path::Path::new(&out)
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "build"))
        .and_then(|p| p.parent())
    else {
        return;
    };
    let bin = std::path::Path::new(&ffmpeg).join("bin");
    let Ok(entries) = std::fs::read_dir(&bin) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dll")) {
            let dest = profile_dir.join(e.file_name());
            // copy again when FFMPEG_DIR points at another build
            let same = |a: &std::path::Path, b: &std::path::Path| matches!((a.metadata(), b.metadata()), (Ok(x), Ok(y)) if x.len() == y.len());
            if !same(&p, &dest) {
                let _ = std::fs::copy(&p, &dest);
            }
            // copy again if someone deletes it from the target folder
            println!("cargo:rerun-if-changed={}", dest.display());
        }
    }
}
