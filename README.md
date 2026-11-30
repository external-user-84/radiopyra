# RadioPyra

A lightweight, cross-platform internet radio player for Windows, Linux and macOS, written in Rust. A spiritual successor to the much-loved (and long abandoned) RadioSure.

> Status: **foundations**. The audio engine is tested against 300+ real stations and the signed station database (`fresh.pyra`, 51k stations) works end to end; the desktop app (milestone M1: search, browse 51k stations, play) runs.

## Repository layout

| Path | What |
|---|---|
| `apps/radiopyra` | The desktop application (Slint UI, software renderer) |
| `crates/radiopyra-app` | Application core independent of the UI: paths, database bootstrap, trusted keys |
| `crates/radiopyra-net` | Blocking HTTP/1.1 client (ICY-tolerant, HTTPS with OS certificate verification), cancellation |
| `crates/radiopyra-engine` | Audio engine: playlists, ICY metadata, recording, decoders, audio output, player |
| `crates/radiopyra-stations` | Station database `fresh.pyra`: build from Radio-Browser, search (SQLite FTS5), signed packaging and verified updates |
| `tools/engine-spike` | CLI to play a station and batch-test the engine against many stations |
| `tools/pyra-builder` | CLI to fetch, build, sign, verify, search and update the station database |
| `docs/` | Design notes and spike results |

## Building

Requires Rust (stable) and, for the FFmpeg decoder, an `ffmpeg` executable (LGPL build is sufficient).

```sh
cargo build --release
./target/release/engine-spike play "https://stream.laut.fm/clubradio24" --ffmpeg /path/to/ffmpeg --seconds 20
./target/release/engine-spike probe --list stations.tsv --out-dir results --ffmpeg /path/to/ffmpeg
```

The station list is tab-separated: `title<TAB>url<TAB>origin`.

### In-process FFmpeg (`ffmpeg-lib` decoder)

Links FFmpeg's shared libraries instead of running `ffmpeg` as a child process. Needs FFmpeg development files and libclang at build time:

```sh
# Windows example (PowerShell): FFmpeg "shared" build with include/ and lib/, LLVM installed
$env:FFMPEG_DIR = "C:\path\to\ffmpeg"
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
cargo build --release --features engine-spike/ffmpeg-inproc
# copy the FFmpeg DLLs next to the executable, then:
./target/release/engine-spike play "<url>" --decoder ffmpeg-lib
```

On Linux and macOS, install the FFmpeg development packages (found through pkg-config) and clang.

## License

RadioPyra is free software: you can redistribute it and/or modify it under the terms of the **GNU General Public License, version 3 or (at your option) any later version** (`GPL-3.0-or-later`). See [LICENSE](LICENSE).

Copyright © 2026 Jakub Górny and RadioPyra contributors.

The name **RadioPyra** and its logo are not covered by the GPL; forks must use a different name.

Third-party components keep their own licenses: FFmpeg (LGPL, linked dynamically), Symphonia (MPL-2.0), rustls/ring, SQLite (public domain), and other crates under MIT, Apache-2.0, BSD, ISC or Zlib. Station data comes from [Radio-Browser.info](https://www.radio-browser.info) (public domain).
