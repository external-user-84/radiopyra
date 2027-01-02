# What is new

[Po polsku](CHANGELOG.pl.md) · files to download: [Releases](https://github.com/external-user-84/radiopyra/releases)

## 1.0.0-beta.6 (in preparation)

- A new station database works at once, without restarting the program. The music plays on and the list stays where it was.
- A sad potato next to a favorite station: it is no longer in the database, so it may have stopped broadcasting. When you remove it, the program offers to play it first and check. If it plays, the sad potato goes away.
- When a station breaks off, the program keeps reconnecting for about an hour (it used to be half a minute), and without internet it waits until the connection is back. A recording then goes on by itself, in a new file.
- When headphones or a speaker are unplugged, the station plays on through another device. Before, it could fall silent without a word.
- HLS stations with several qualities fetch only the one you listen to, not all at once, so they use less data.
- HLS stations can be recorded without changing an option. They are saved as MP3.
- Correct letters in titles from stations in Hungary and other countries that do not use UTF-8, and in the tags of MP3 recordings (such as "Żółć").
- The title disappears when the station says that no song is playing.
- When a station does not play, the program says what happened in a plain sentence, in your language.
- Fewer repeated stations in the database, and no empty entry in the country filter.

## 1.0.0-beta.5 (2026-12-31)

- When there is a new version, an orange "Update" button appears in the top line of the window. It opens the window with the list of changes. Before, it was a small link that was easy to miss.
- Windows: a click on the notification about a new version opens the update window, and a click on any other one shows the program's window.
- On first start the welcome window no longer hides behind the main one.

## 1.0.0-beta.4 (2026-12-31)

- Windows: the program also starts on a freshly installed Windows. It needed a Microsoft file, `VCRUNTIME140.dll`, that usually comes with other programs.
- Windows: the whole program is one file, `radiopyra.exe`. The separate FFmpeg libraries are gone; the installer removes the old ones.

## 1.0.0-beta.3 (2026-12-30)

- The program, the installer and the website in 17 languages: new are Czech, Danish, Dutch, French, German, Italian, Japanese, Korean, Norwegian, Portuguese, Russian, Simplified Chinese, Slovak, Spanish and Swedish. On first start the program and the installer pick the system's language.
- Your own translation without waiting for a new version: Language menu → "Translations folder…". The program checks every file, marks a damaged one with "(!)" and shows the line with the error.
- Names of stations and songs in Japanese, Chinese and Korean are shown in full, without empty boxes or missing letters.
- Closing the program while it downloads a new station database no longer breaks the list, and a damaged database is replaced by a good one.
- The buttons under the station list show what they do when the mouse rests on them.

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
