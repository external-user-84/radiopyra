# What is new

[Po polsku](CHANGELOG.pl.md) · files to download: [Releases](https://github.com/external-user-84/radiopyra/releases)

## 1.0.0-beta.2 (2026-12-28)

- Changing an HLS station while its next piece is being fetched no longer closes the program (a bug in FFmpeg 9.1).
- Windows: the shortcuts on the desktop and in the Start menu have a description, shown when the mouse rests on them.
- When FFmpeg ends the program, the reason is written to the log `radiopyra.log`.

## 1.0.0-beta.1 (2026-12-27)

The first public version.

**Stations**

- More than 60,000 stations from Radio-Browser.info, in a database rebuilt and signed every night.
- Search as you type, filters by country, genre, language and codec.
- Your own stations, addresses from the clipboard, `.m3u`, `.pls`, `.asx` and `.url` files dropped on the window.

**Listening**

- MP3, AAC, HE-AAC, Ogg, Opus, FLAC and HLS; reconnects by itself when a station drops.
- Favorites with groups, station history, searchable song history.
- Equalizer, smooth transition between stations, sleep timer.
- Album covers, the system's media panel, media keys and global shortcuts.

**Recording**

- Without quality loss or to MP3 with tags, split into songs, from the start of the current song.

**The program**

- Favorites, history and settings moved over from RadioSure on the first start.
- Polish and English, light and dark theme.
- Proxy from the system or your own (HTTP, SOCKS5).
- One-click updates on Windows, from signed announcements; the installers come from GitHub.

**Known limits**

- The files do not carry a publisher's signature yet, so Windows and macOS ask on the first start.
- macOS: only Apple silicon (M1 and newer).
- Linux in a Wayland session: menus stay inside the program's window.
