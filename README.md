# RadioPyra

A lightweight, cross-platform internet radio player for Windows, Linux and macOS, written in Rust. A spiritual successor to the much-loved (and long abandoned) RadioSure.

> Status: **engine spike**. The audio engine works and has been tested against 300+ real stations; the application itself is not built yet.

## Repository layout

| Path | What |
|---|---|
| `crates/radiopyra-engine` | Audio engine: HTTP/ICY client, playlists, metadata, recording, decoders, audio output, player |
| `tools/engine-spike` | CLI to play a station and batch-test the engine against many stations |
| `docs/` | Design notes and spike results |

## Building

Requires Rust (stable) and, for the FFmpeg decoder, an `ffmpeg` executable (LGPL build is sufficient).

```sh
cargo build --release
./target/release/engine-spike play "https://stream.laut.fm/clubradio24" --ffmpeg /path/to/ffmpeg --seconds 20
./target/release/engine-spike probe --list stations.tsv --out-dir results --ffmpeg /path/to/ffmpeg
```

The station list is tab-separated: `title<TAB>url<TAB>origin`.

## License

Proposed: GPL-3.0-or-later (not final yet).
