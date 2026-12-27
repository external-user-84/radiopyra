# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

RadioPyra: a lightweight internet radio player (Rust + Slint) for Windows, Linux and macOS, an independent successor to RadioSure. GPL-3.0-or-later. Design docs and the decision log are in Polish (`docs/decyzje.md`, `docs/specyfikacja-1.0.pl.md`, `docs/baza-stacji.pl.md`); code, comments and commit messages are in English.

## Hard rules

- **Never use RB2RS / radiosure.fr resources** (servers, files, scripts, mirrors). Station data comes only from Radio-Browser.info, through our own server (decision D4). Importing from an old RadioSure install is allowed only from the user's local files (`RadioSure.xml`, `.rsd`).
- Signing keys never enter the repo (`*.secret`/`*.key` are gitignored). The home key lives in `../radiopyra-secrets/`; the server key never leaves the Hostido server.
- The User-Agent (`radiopyra_net::USER_AGENT`) carries only the project URL, no user data.
- Git: after each piece of work commit and push to both remotes: `hostido` (private bare repo on Hostido, backup) and `github` (github.com/external-user-84/radiopyra, **public** since 1.0.0-beta.1, runs CI; decision D19). Everything pushed is visible to everyone: no hosting login, server or port, no local paths, no private data. Commits use the GitHub noreply address (repo-local `user.email`), never a personal e-mail.

## Build, lint, test

FFmpeg is linked in-process (`ffmpeg-next`, feature `radiopyra-engine/ffmpeg-inproc`, which the app always enables), so a build needs FFmpeg dev files plus libclang:

- `FFMPEG_DIR` → an FFmpeg tree with `include/`, `lib/`, `bin/`. Locally, `.cargo/config.toml` (machine-specific, not committed) sets `FFMPEG_DIR=../tools/ffmpeg` (full FFmpeg) and `LIBCLANG_PATH`. `apps/radiopyra/build.rs` copies the FFmpeg DLLs next to the executable.
- Releases and CI use the minimal audio-only FFmpeg from `tools/ffmpeg-min/build.sh` (on Windows run it in the MSYS2 UCRT64 shell) → `tools/ffmpeg-min/out`.

```powershell
cargo build -p radiopyra                      # the desktop app
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p radiopyra-engine upsampling_keeps_length   # a single test
packaging\windows\build-release.ps1           # installer + portable ZIP + SHA256SUMS in target\dist (needs MSYS2-built FFmpeg and Inno Setup 6)
```

The website radiopyra.com is in `www/` (plain PHP, Bootstrap 5.3 parts, see `www/README.md`); guides, changelog and signing policy on it are the Markdown files of this repository. Program files are only on GitHub Releases, never on the hosting.

CI (`.github/workflows/ci.yml`) runs fmt, then clippy with `-D warnings` and tests on Windows, Linux and macOS. Keep all three green. `release.yml` builds a draft release on `v*` tags.

Running the app against test data: `RADIOPYRA_DATA=<folder>` overrides the data directory. A `portable.txt` next to the exe switches to portable mode (`data\` beside it). A second instance forwards its command line to the running one (`instance.rs`), e.g. `radiopyra --url <stream>`, `--stop`, `--quit`.

## Architecture

Workspace crates, from the bottom up:

- `crates/radiopyra-net`: a small blocking HTTP/1.1 client tolerant of old SHOUTcast/ICY servers (HTTPS with OS certificate checks), proxies (`proxy.rs`: HTTP, SOCKS5; `system_proxy.rs`: the OS settings; `relay.rs`: local relay so that FFmpeg's HLS requests take the same way; D18) and cooperative cancellation. Never open connections past `proxy::open`. Shared by the player, the database updater and the server-side builder.
- `crates/radiopyra-engine`: everything from a URL to the sound card. `player.rs` runs one background thread per station: source → playlist resolution (PLS/M3U/HLS/ASX/XSPF) → ICY metadata demux → optional raw-stream recorder (tee) → decoder → resampler/EQ/spectrum tap → cpal output. The UI only talks to it through `PlayerHandle` and receives `PlayerEvent`s over a channel. Decoders: `decode_lib.rs` (in-process FFmpeg, the one the app uses), Symphonia and an FFmpeg subprocess (spike leftovers, used by `tools/engine-spike`).
- `crates/radiopyra-stations`: the station database `fresh.pyra` (SQLite + FTS5). `build`/`package` run on the server (fetch Radio-Browser, de-duplicate, compress, sign with Ed25519, write the manifest). `update`/`db` run in the app (verify signature and hash, swap atomically, search and browse). `fresh.pyra` is read-only and replaced as a whole. `FORMAT_VERSION` must be bumped on schema changes. `package.rs` also signs and verifies program release manifests, using a separate signing context.
- `crates/radiopyra-app`: UI-independent core. It holds paths, the trusted keys (`DB_TRUSTED_KEYS`: server key plus home key; `app_update::APP_TRUSTED_KEYS`: home key only), `piwnica.rs` (the user's own SQLite data: favourites, history, own stations, settings, never touched by database updates), `library.rs`, and `app_update.rs` (checks `radiopyra.com/app/latest.json` and its signature for new versions). Logic belongs here, not in the UI, so it stays testable.
- `apps/radiopyra`: the Slint desktop app, using the software renderer only. The UI is in `ui/*.slint` (`main.slint` is the classic 490×346 RadioSure-style window, decision D9; `dialogs.slint` holds the dialogs). `src/main.rs` wires callbacks and owns the app state through `thread_local!`, and Slint timers drive per-frame (spectrum) and per-second updates. Background work (network, database) runs on threads and returns to the UI with `slint::invoke_from_event_loop`. Other modules cover dialogs, tray/titlebar, global hotkeys, autostart, cover art and single-instance IPC. `build.rs` embeds the icon, version info and manifest on Windows (`winresource`).
- `tools/pyra-builder`: CLI used on the server and at home: `keygen`, `fetch`, `build`, `pack`, `verify`, `search`, `stats`, `update`, `announce`, `sign-app`. `deploy/hostido/` holds the daily cron script that builds and publishes the database to `radiopyra.com/db/`.
- `tools/engine-spike`: CLI to play a station or batch-test the engine against many stations.

## Translations

Polish is the source language. Mark texts with `@tr("…")` in `.slint` and `tr!("…")` in Rust. English lives in a single gettext file, `apps/radiopyra/translations/en/LC_MESSAGES/radiopyra.po`, which serves both. After adding or changing texts, run `python apps/radiopyra/translations/update-po.py` and fill in the new `msgstr`s. The `every_message_translated` test fails while any text is untranslated.

## Packaging

- `packaging/windows/radiopyra.iss`: the Inno Setup installer. It is bilingual (pl/en), installs per user by default and uses the pyra colours. The file must stay UTF-8 with BOM, and Inno colours are `$BBGGRR`. Never change `AppId`.
- `assets/brand/make-installer-images.py` regenerates the wizard images; `assets/brand/make-ico.py` regenerates the exe icon.
- `packaging/README.md` covers the release steps and the `latest.json` format.
