# RadioPyra

A lightweight internet radio player for Windows, Linux and macOS, written in Rust. A spiritual successor to the much-loved (and long abandoned) RadioSure.

> Status: **1.0.0-beta.1**. Everything planned for 1.0 works on Windows, Linux (AppImage) and macOS (Apple silicon): search over 50,000 stations from Radio-Browser.info, favourites, history, recording, cover art, equaliser, sleep timer, media keys, proxies, Polish and English. What is left before 1.0: signed Windows files and a trial of the update from the beta.

How to install and use it: [user guide](docs/user-guide.en.md) · [instrukcja po polsku](docs/instrukcja.pl.md)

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
| `docs/` | User guide, design notes and test reports |

## Building

Requires Rust (stable), libclang, and FFmpeg development files (headers, libraries), because the app links FFmpeg's shared libraries in-process. Point `FFMPEG_DIR` at an FFmpeg tree with `include/`, `lib/` and `bin/`; on Linux and macOS the system packages found through pkg-config work too.

The releases use a minimal audio-only FFmpeg (about 2.5 MB of libraries) built by `tools/ffmpeg-min/build.sh` (on Windows inside the MSYS2 UCRT64 shell):

```sh
bash tools/ffmpeg-min/build.sh          # -> tools/ffmpeg-min/out
FFMPEG_DIR=tools/ffmpeg-min/out cargo build --release -p radiopyra
cargo test --workspace
```

Windows release (installer, portable ZIP, checksums): `packaging/windows/build-release.ps1`, see [packaging/README.md](packaging/README.md).

Useful for development: `RADIOPYRA_DATA=<folder>` keeps all data in that folder; a `portable.txt` next to the executable keeps it in `data/` beside it.

`tools/engine-spike` plays a single station or batch-tests the engine against a station list (`title<TAB>url<TAB>origin`):

```sh
cargo run --release -p engine-spike --features engine-spike/ffmpeg-inproc -- probe --list stations.tsv --out-dir results --decoders ffmpeg-lib
```

## Code signing

Windows releases will be signed for free by SignPath Foundation: see the [code signing policy](CODE_SIGNING_POLICY.md).

## License

RadioPyra is free software: you can redistribute it and/or modify it under the terms of the **GNU General Public License, version 3 or (at your option) any later version** (`GPL-3.0-or-later`). See [LICENSE](LICENSE).

Copyright © 2026 Jakub Górny and RadioPyra contributors.

The name **RadioPyra** and its logo are not covered by the GPL; forks must use a different name.

Third-party components keep their own licenses: FFmpeg (LGPL, linked dynamically), Symphonia (MPL-2.0), rustls/ring, SQLite (public domain), and other crates under MIT, Apache-2.0, BSD, ISC or Zlib. Station data comes from [Radio-Browser.info](https://www.radio-browser.info) (public domain).
