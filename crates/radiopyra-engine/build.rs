//! With FFmpeg inside the program (feature "ffmpeg-static"), the Windows
//! libraries it uses have to be named here: its own link information
//! (pkg-config) is not read on Windows.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let set = |name: &str| std::env::var_os(name).is_some();
    let windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    if windows && set("CARGO_FEATURE_FFMPEG_STATIC") {
        for lib in [
            "bcrypt", "crypt32", "ncrypt", "ole32", "secur32", "user32", "ws2_32",
        ] {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
}
