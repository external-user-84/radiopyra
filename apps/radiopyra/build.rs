fn main() {
    // English text for the windows lives in translations/en/LC_MESSAGES/radiopyra.po
    // (Polish is the source language). No per-component context, so the same
    // file also serves the Rust messages (src/i18n.rs).
    let config = slint_build::CompilerConfiguration::new()
        .with_bundled_translations("translations")
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/main.slint", config).expect("Slint UI must compile");
    println!("cargo:rerun-if-changed=translations");
    copy_ffmpeg_dlls();
    windows_resources();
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
