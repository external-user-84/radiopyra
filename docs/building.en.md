# Building RadioPyra

## What you need

* stable Rust ([rustup](https://rustup.rs)),
* libclang (Windows: LLVM, with `LIBCLANG_PATH` pointing at its `bin` folder),
* FFmpeg development files: headers and libraries. RadioPyra calls FFmpeg in its own process; on Linux and macOS it uses shared libraries, the Windows releases have FFmpeg inside `radiopyra.exe`.

`FFMPEG_DIR` tells the build where FFmpeg is; it expects `include/`, `lib/` and `bin/` there. On Linux and macOS the system packages found through pkg-config work too.

System packages on Ubuntu or Debian:

```sh
sudo apt install nasm pkg-config libclang-dev libgnutls28-dev libasound2-dev \
  libfontconfig-dev libxkbcommon-dev libgtk-3-dev libxdo-dev libayatana-appindicator3-dev
```

On macOS: `brew install nasm pkg-config`. On Windows: Visual Studio Build Tools, and MSYS2 (UCRT64, with `make diffutils tar xz mingw-w64-ucrt-x86_64-nasm`) if you want to build the small FFmpeg yourself.

## Building and testing

The releases use a small, audio-only FFmpeg (about 2.5 MB of libraries), built by `tools/ffmpeg-min/build.sh`, on Windows inside the MSYS2 UCRT64 shell:

```sh
bash tools/ffmpeg-min/build.sh          # -> tools/ffmpeg-min/out
export FFMPEG_DIR=$PWD/tools/ffmpeg-min/out
cargo run --release -p radiopyra
cargo test --workspace
```

On Windows that FFmpeg is a set of static libraries. It becomes a part of the program, together with the C runtime, so the build needs a feature and a flag (PowerShell):

```powershell
$env:FFMPEG_DIR = "$PWD\tools\ffmpeg-min\out"
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo run --release -p radiopyra --features ffmpeg-static
```

Without them you can use any FFmpeg with DLLs, such as a ready-made "shared" package.

Useful while developing:

* `RADIOPYRA_DATA=<folder>` keeps all data in that folder instead of your own,
* `--new-instance` starts a separate copy next to the one you listen to,
* a `portable.txt` file next to the program keeps its data in `data/` beside it.

## Installers

Everything about installers, the AppImage, the disk image and releases is in [packaging/README.md](../packaging/README.md) (in Polish). In short: `packaging/windows/build-release.ps1`, `packaging/linux/build-appimage.sh`, `packaging/macos/build-dmg.sh`; pushing a tag `v<version>` makes GitHub Actions build all of them and prepare a draft release.

## Repository layout

| Path | What |
|---|---|
| `apps/radiopyra` | the desktop program (Slint, software renderer) |
| `crates/radiopyra-app` | the program's core without the interface: paths, user data, database, updates |
| `crates/radiopyra-net` | HTTP client that also understands old radio servers, proxies, cancelling |
| `crates/radiopyra-engine` | sound: playlists, titles, decoding, recording, output |
| `crates/radiopyra-stations` | the station database: building, search (SQLite FTS5), signing, updates |
| `tools/pyra-builder` | command line tool that builds and signs the station database, runs on the server every night |
| `tools/engine-spike` | command line tool that plays a station or tests the engine against a list of stations |
| `third_party` | patched copies of libraries, each with a note on what was changed and why |
| `packaging` | installers and release notes |
| `deploy` | what runs on the server |
| `www` | the website radiopyra.com |
| `docs` | guides, decisions, specification, test reports (mostly in Polish) |

Testing the engine against a list of stations (`title<TAB>address<TAB>origin`):

```sh
cargo run --release -p engine-spike --features engine-spike/ffmpeg-inproc -- probe --list stations.tsv --out-dir results --decoders ffmpeg-lib
```
