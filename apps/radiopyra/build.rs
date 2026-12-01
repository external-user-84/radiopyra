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
}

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
    // OUT_DIR = target/<profile>/build/<pkg>-<hash>/out
    let Some(profile_dir) = std::path::Path::new(&out).ancestors().nth(3) else {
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
            if !dest.exists() {
                let _ = std::fs::copy(&p, &dest);
            }
        }
    }
}
