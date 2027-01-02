# RadioPyra – user guide

[Wersja polska](instrukcja.pl.md)

## Installing

**Windows 10 and 11.** Run `RadioPyra-<version>-setup.exe`. No administrator rights are needed unless you choose to install for all users. Until the program carries a publisher's signature, Windows may show a blue "Windows protected your PC" window: choose "More info", then "Run anyway".

Portable version: unpack `RadioPyra-<version>-portable-win64.zip` into any folder, for example on a USB stick, and start `radiopyra.exe`. Settings and favorites stay in the `data` folder next to the program.

**Linux.** Download the `.AppImage` file, allow running it as a program in the file's properties and double-click it. It needs a system with glibc 2.35 or newer, such as Ubuntu 22.04 or Linux Mint 21.

**macOS (Apple processors: M1 and newer).** Open the `.dmg` file and drag RadioPyra to the Applications folder. On first start macOS blocks the program, because it is not signed with Apple: go to System Settings → Privacy & Security and click "Open Anyway".

## First start

The "Welcome to RadioPyra" window opens in the system's language and asks for the language, the recordings folder and what the program may download. If RadioSure is on the computer, it offers to move your favorites, history and settings over. Then it downloads the station database, which takes a moment.

## Finding and playing stations

* Start typing in the box at the top: a station name, genre, country or language. Accents do not matter.
* The funnel next to the box holds the filters: country, genre, language, codec, only favorites, only my stations.
* Double-click a station (or press Enter) to play it. Click a column header to sort the list.
* The badge with the codec, such as "MP3, 192 kbps", lets you pick another address of the same station.
* Click the spectrum to see the song's cover, click again to go back.
* The arrow in the top right corner collapses the window to the player alone.
* **Right-click** the window for the main menu with every function, or a station in the list for that station's menu.

To play a station that is not in the database, drop a `.m3u`, `.pls`, `.asx` or `.url` file on the window, or copy its address and choose Clipboard → "Play the stream URL from the clipboard". "Add a new station" keeps it for good.

When a station breaks off, the program keeps reconnecting for about an hour; without internet it waits until the connection is back. The station database is refreshed every night, also in the running program: the music plays on and the list stays where it was.

## Favorites

The heart at the bottom opens your favorites. There you add or remove the playing station, change its place in the list and move it to a group. Moving a station up or down turns alphabetical sorting off; turn it back on in Options → Advanced, where you can also export and import the list.

**A sad potato** next to a favorite means that the station is no longer in the database. It may have stopped broadcasting, but not always. When you remove it, the program offers "Play and check": if the station plays, the sad potato goes away. This does not concern your own stations, which never were in the database.

## Recording

The red circle starts and stops a recording. By default the sound is saved exactly as the station sends it, split into files by song title, from the start of the current song. Options → Recording sets the folder, skips ads and repeats, or saves to MP3.

HLS stations are always saved as MP3. Splitting into songs works when the station sends titles. When a station drops out for a moment, recording goes on by itself in a new file.

Recordings are for your own use; what else you may do with them depends on the copyright law in your country.

## Keyboard

| Keys | What they do |
|---|---|
| Ctrl+F | search box |
| ↑ ↓ PgUp PgDn | move through the list |
| Enter | play the selected station |
| F (in the list) | add to favorites or remove |
| media keys | play/stop, next, previous |

Options → Hotkeys also turns on shortcuts that work while the window is hidden: Shift+Alt+P (play/stop), M (mute), R (record), N and B (next, previous), H (show/hide the window), Num+ and Num− (volume).

## Language

RadioPyra has 17 languages and picks the system's language on first start. You can change it at any time: right-click the window and choose Language. Texts still missing in a language are shown in English.

### Your own translation

You can improve a translation or add your language without waiting for a new version of the program:

* Choose Language → "Translations folder…". A folder opens with the file `template.po`, which holds all the texts.
* Copy that file and name the copy with the code of the language, for example `es.po`, `uk.po` or `pt_BR.po`.
* Open the copy in the free program [Poedit](https://poedit.net), translate it and save. Every text comes with its English version. Leave what is in braces, such as `{name}`, unchanged.
* In the Language menu choose the entry with the file's name, for example "Español - es.po". After further corrections save the file and choose it again.

The mark "(!)" next to a name means that the file has an error. Choose that entry to see what is wrong and in which line; the program's language does not change. RadioPyra only reads texts from the file: it never runs anything from it and does not accept addresses that are not in the original.

We will gladly add a finished translation to the program: send the file in an [issue on GitHub](https://github.com/external-user-84/radiopyra/issues).

## Updates

The station database refreshes by itself. When a new version of the program is out, an orange "Update" button appears in the top right corner of the window, and once also a notification. On Windows, in a copy set up by the installer, "Update now" does the rest; otherwise the window leads to the download page. Favorites and settings stay. Both checks can be turned off in Options → General.

## When something does not work

* **A station does not play.** Try another address under the codec badge. Some stations broadcast only in their own country.
* **Nothing plays and there is no station database.** Check your internet connection, then Options → Network (proxy).
* **No sound although the spectrum moves.** Check mute and the device in Options → Audio.
* **Linux: menus are cut off by the window.** That happens in a Wayland session; in an X11 session menus open outside the window.

The program writes errors to `radiopyra.log` in the data folder; Options → Info shows where it is. It never sends the file to anyone.

| System | Data folder |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Favorites, history and settings are in the file `piwnica.pyra`. To move them to another computer, quit RadioPyra and copy that file.

## Privacy

RadioPyra collects no statistics and tells no one what you listen to. It connects to the station you play, to radiopyra.com (station database and news of a new version), to GitHub (the installer of a new version when you click "Update now", and the news of it when radiopyra.com does not answer) and, if you allow it, to MusicBrainz and the Cover Art Archive for covers and to the stations' own sites for their logos.
