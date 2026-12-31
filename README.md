<p align="center">
  <a href="https://radiopyra.com/en/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/img/banner-en-dark.webp">
      <img src=".github/img/banner-en-light.webp" alt="RadioPyra - the world's radio in one small window. For Windows, Linux and macOS." width="100%">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/external-user-84/radiopyra/actions/workflows/ci.yml"><img src="https://github.com/external-user-84/radiopyra/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src=".github/img/badge-systems.svg" alt="Windows, Linux, macOS">
  <img src=".github/img/badge-rust.svg" alt="Written in Rust">
  <img src=".github/img/badge-languages-en.svg" alt="17 languages">
  <a href="LICENSE"><img src=".github/img/badge-license-en.svg" alt="License GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="https://radiopyra.com/en/"><b>Website</b></a> &nbsp;|&nbsp;
  <a href="https://github.com/external-user-84/radiopyra/releases"><b>Download</b></a> &nbsp;|&nbsp;
  <a href="docs/user-guide.en.md"><b>User guide</b></a> &nbsp;|&nbsp;
  <a href="CHANGELOG.md"><b>What is new</b></a> &nbsp;|&nbsp;
  <a href="README.pl.md"><b>Po polsku</b></a>
</p>

# RadioPyra

RadioPyra is a free internet radio player for Windows, Linux and macOS. Type a name, a genre, a city or a country, double-click a station and it plays. There are more than 60,000 stations to choose from, and the list is rebuilt every night.

It is a small native program written in Rust: a 10 MB installer, about 17 MB of its own memory while playing. No account, no ads, no telemetry, no web page pretending to be an app.

If you miss **RadioSure**, you will feel at home. RadioPyra keeps the small classic window and can move your favorites, history and settings over on the first start. It is an independent project, written from scratch.

*Pyra* is what people around Poznań in Poland call a potato. Hence the logo.

> [!NOTE]
> The current version is **1.0.0-beta.5**. Everything planned for 1.0 is in place and works; what is left is the publisher's signature on the Windows files and feedback from more people. [Tell us](https://github.com/external-user-84/radiopyra/issues/new/choose) what does not work for you.

## What it looks like

| Light | Dark |
|:---:|:---:|
| ![RadioPyra in the light theme: search box, list of stations, spectrum and playback buttons](.github/img/window-en-light.webp) | ![The same window in the dark theme](.github/img/window-en-dark.webp) |

<details>
<summary><b>Small window, equalizer and recording options</b></summary>

<br>

<p align="center">
  <img src=".github/img/compact-en.webp" alt="The window collapsed to the player alone, recording a station" width="60%">
</p>
<p align="center">
  <img src=".github/img/equalizer-en.webp" alt="Equalizer with five sliders" width="46%">
  &nbsp;&nbsp;
  <img src=".github/img/recording-en.webp" alt="Recording options: folder, splitting into songs, MP3" width="50%">
</p>

</details>

## What is inside

**Finding stations**

- more than 60,000 stations from [Radio-Browser.info](https://www.radio-browser.info), refreshed every day, dead ones and duplicates removed,
- search as you type, also without accents, and filters by country, genre, language and codec,
- your own stations, `.m3u`, `.pls`, `.asx` and `.url` files dropped on the window, addresses from the clipboard.

**Listening**

- MP3, AAC, HE-AAC, Ogg, Opus, FLAC and HLS, also from old SHOUTcast servers,
- favorites with groups, station history and a searchable history of songs,
- equalizer with presets and your own setting, smooth transition between stations, sleep timer,
- album covers, the system's media panel, media keys and global shortcuts.

**Recording**

- exactly as broadcast, without quality loss, or to MP3 with tags,
- split into songs, from the start of the song that is playing now,
- skipping short pieces and songs you already have.

**Light and private**

- one native program: about 17 MB of its own memory and around 2% of one processor core in the background,
- no statistics, no identifiers, nobody learns what you listen to,
- works through a proxy: the system's, HTTP or SOCKS5, also with a password,
- speaks 17 languages, and you can add your own translation without waiting for a new version,
- can be portable: unpack it onto a USB stick and all data stays next to the program.

## Installing

Take the file for your system from the [Releases](https://github.com/external-user-84/radiopyra/releases) page:

| System | File | Remarks |
|---|---|---|
| Windows 10, 11 | `RadioPyra-…-setup.exe` | no administrator rights needed |
| Windows, portable | `RadioPyra-…-portable-win64.zip` | unpack and run `radiopyra.exe` |
| Linux, 64-bit | `RadioPyra-…-x86_64.AppImage` | allow running it as a program; glibc 2.35 or newer (Ubuntu 22.04, Mint 21, Debian 12…) |
| macOS, Apple silicon | `RadioPyra-…-macos-arm64.dmg` | M1 and newer |

> [!IMPORTANT]
> The files do not carry a publisher's signature yet, so on first start Windows may show "Windows protected your PC" ("More info" → "Run anyway"), and macOS asks for permission in System Settings → Privacy & Security ("Open Anyway"). Checksums are in `SHA256SUMS.txt` next to every release. Windows files will be signed by SignPath Foundation, see the [code signing policy](CODE_SIGNING_POLICY.md).

"Source code" on the release page is only the source, not the program.

Releases newer than 1.0.0-beta.5 also carry GitHub's signed statement that each file was built from the public source code, by which commit and which workflow. To check a downloaded file with [GitHub CLI](https://cli.github.com):

```
gh attestation verify RadioPyra-…-setup.exe --repo external-user-84/radiopyra
```

## Updates

The station list refreshes by itself. When a new version of the program is out, RadioPyra tells you; on Windows one click downloads and installs it. The announcement is signed (Ed25519), and the installer starts only if its size and SHA-256 match the signed ones. Both checks can be turned off in the options.

## Documentation

| Document | For whom |
|---|---|
| [User guide](docs/user-guide.en.md) | everyone: installing, searching, recording, shortcuts, troubleshooting |
| [What is new](CHANGELOG.md) | everyone |
| [Contributing](CONTRIBUTING.md) | people who want to report a bug, translate or write code |
| [Security](SECURITY.md) | people who found a vulnerability |
| [Building and packaging](docs/building.en.md) | developers |
| [Station database](docs/baza-stacji.pl.md), [decisions](docs/decyzje.md), [specification](docs/specyfikacja-1.0.pl.md) | developers (in Polish) |

## Building from source

You need stable Rust, libclang and the FFmpeg development files.

```sh
git clone https://github.com/external-user-84/radiopyra.git
cd radiopyra
bash tools/ffmpeg-min/build.sh          # small audio-only FFmpeg -> tools/ffmpeg-min/out
FFMPEG_DIR=tools/ffmpeg-min/out cargo run --release -p radiopyra
```

That is for Linux and macOS; Windows needs two more settings. They, the system packages, the repository layout and making installers are described in [docs/building.en.md](docs/building.en.md).

## Help and contributing

Found a bug, miss a feature, want to translate RadioPyra into your language? [Open an issue](https://github.com/external-user-84/radiopyra/issues/new/choose). You do not have to be a programmer: a good description of what went wrong is as valuable as code. See [CONTRIBUTING.md](CONTRIBUTING.md).

A station is missing or has a wrong address? Add or correct it at [Radio-Browser.info](https://www.radio-browser.info); RadioPyra picks the change up the next night.

## License

RadioPyra is free software under the **GNU General Public License, version 3 or later** ([LICENSE](LICENSE)). Copyright © 2026 Jakub Górny and contributors.

The name **RadioPyra** and its logo are not covered by the GPL; forks must use a different name.

Third-party components keep their own licenses: FFmpeg (LGPL), LAME (LGPL), Slint (GPL), Symphonia (MPL-2.0), rustls, SQLite (public domain) and other libraries under MIT, Apache-2.0, BSD, ISC or Zlib. Station data comes from Radio-Browser.info (public domain).
