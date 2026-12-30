<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - a light internet radio for Windows, Linux and macOS',
    'description' => 'A free internet radio player: more than 60,000 stations, search as you type, recording, no ads, no tracking. The successor to RadioSure.',
    'skip' => 'Skip to content',
    'up' => 'Back to top',
    'menu' => 'Menu',
    // here and further on: only the words after => are translated, never the ones before
    'nav' => ['stacje' => 'Stations', 'funkcje' => 'Features', 'prywatnosc' => 'Privacy', 'pytania' => 'Questions'],
    'nav_label' => 'Main menu',
    'guide' => 'User guide',
    'get' => 'Download',
    'language' => 'Language',
    'hint' => ['text' => 'RadioPyra speaks English too.', 'link' => 'Go to the English page'],
    'theme' => 'Dark theme',
    'motion' => 'Stop animations',

    'hero' => [
        'head' => ['The world’s radio', 'in one small window'],
        'text' => 'Type a name, a genre or a city, double-click and it plays. More than 60,000 internet radio stations in one light, free program.',
        'button' => ['windows' => 'Download for Windows', 'linux' => 'Download for Linux', 'macos' => 'Download for macOS', '' => 'See the downloads'],
        'source' => 'Source code',
        'note' => 'Version %s, %s MB. No account, no ads, no tracking.',
        'note_plain' => 'For Windows, Linux and macOS. No account, no ads, no tracking.',
        'window' => 'The RadioPyra window: a search box with “somafm” typed in, the list of stations found, a sound spectrum and playback buttons.',
        'poke' => 'Tickle the pyra',
        // under the headline in the picture people see when somebody shares a link
        'card' => 'A free, open source radio player for Windows, Linux and macOS',
    ],

    'stations' => [
        'head' => 'Is your station here?',
        'text' => 'This is the list the program itself uses: %s stations from %s countries, rebuilt %s at %s Polish time.',
        'today' => 'today',
        'earlier' => 'on %s', // a date, when it was not today
        'label' => 'Name, genre, city or country',
        'search' => 'Search',
        'try' => 'For example:',
        'examples' => ['Berlin', 'jazz', 'reggae Jamaica', 'SomaFM', 'Iceland'],
        'random' => 'Pick one for me',
        'popular' => 'Popular right now',
        'found' => 'Found: %s',
        'none' => 'Nothing like that here. Try fewer or shorter words.',
        'offline' => 'The station list is out of reach for a moment. Try again in a few minutes.',
        'play' => 'Play: %s',
        'only_app' => 'plays in the app',
        'rate' => '%s kbps',
        'note' => 'Your browser connects straight to the station. Some of them broadcast in ways only the program can handle.',
    ],

    'player' => [
        'label' => 'Player',
        'stop' => 'Stop',
        'volume' => 'Volume',
        'loading' => 'Connecting',
        'playing' => 'Playing',
        'failed' => 'The browser cannot play this station. The program might.',
        'drawing' => 'Picking a station',
    ],

    'features' => [
        'head' => 'A small window that does a lot',
        'compact' => ['Folds into a strip', 'The arrow in the corner hides the list and leaves just the player. It can stay on top while you do something else.', 'The window folded down to the player, recording a station.'],
        'recording' => ['Records what is on', 'Exactly as the station sends it, or to MP3 with the song details. It splits the recording into songs and starts from the beginning of the one playing now. Short jingles and songs you already have are skipped.', 'Recording options: folder, file name, splitting into songs, saving to MP3.'],
        'equalizer' => ['An equalizer for your speakers', 'Five sliders, ready-made settings and room for your own. And a smooth fade from one station to the next.', 'The equalizer window with five sliders.'],
        'themes' => ['Light or dark', 'The theme can follow the system. Move the slider and compare.', 'How much of the window to show in the dark theme', 'The same RadioPyra window in the light and the dark theme.'],
        'more' => 'There is more',
        'list' => [
            ['Favourites in groups', 'In your own order, with export and import.'],
            ['Song history', 'What was that song last night? Type a piece of the title.'],
            ['Cover art', 'In the program’s window and the system’s media panel.'],
            ['Keys', 'Media keys, and shortcuts that work while the window is hidden.'],
            ['Sleep timer', 'You doze off to the radio and it goes quiet by itself.'],
            ['Your own stations', 'An address from the clipboard, or an M3U, PLS, ASX or URL file dropped on the window.'],
            ['Networks at work', 'The system’s proxy or your own: HTTP and SOCKS5, with a password too.'],
            ['On a USB stick', 'The portable version carries your settings and favourites along.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Do you miss RadioSure?',
        'text' => 'You will feel at home here. RadioPyra has the same small, classic window, and on its first start it brings over your favourites, history and settings. It is an independent project, written from scratch.',
    ],

    'light' => [
        'head' => 'Light, for a potato',
        'big' => ['17 MB', 'of its own memory is all it takes while playing'],
        'rest' => [
            ['10 MB', 'is the size of the Windows installer'],
            ['0.2 s', 'from the click to the window on your screen'],
            ['2%', 'of one processor core is enough in the background'],
        ],
        'note' => 'Measured on Windows 11. It is a small program written in Rust, not a web page dressed up as an app.',
    ],

    'privacy' => [
        'head' => 'Nobody learns what you listen to',
        'text' => 'There is no account, no statistics and no identifier. This is every place the program connects to:',
        'columns' => ['Where', 'What for', 'Can you turn it off?'],
        'rows' => [
            ['The station you play', 'There would be no radio without it.', 'Just press stop'],
            ['radiopyra.com', 'A fresh station list and news of a new version.', 'Yes'],
            ['GitHub', 'The new version, when you click “Update now”.', 'Yes'],
            ['MusicBrainz and Cover Art Archive', 'The cover of the song playing now.', 'Yes'],
            ['The station’s own site', 'Its logo, when you open the station’s details.', 'Yes'],
        ],
        'more' => 'The full privacy policy, this website included',
    ],

    'story' => [
        'head' => 'Why a potato?',
        'text' => [
            '<i lang="pl">Pyra</i> is what people in and around Poznań, Poland, call a potato. Plain, homely and good with everything, which is what a radio player should be.',
            'The rest followed. The station list is the fresh crop: we dig it up every night at 4:17 and pack it into a file called <code>fresh.pyra</code>. Your favourites and history rest in the cellar, <code>piwnica.pyra</code>, as potatoes do in winter.',
            'Click it. In the “About” window it does the same, and dances to the bass.',
        ],
    ],

    'download' => [
        'title' => 'Download',
        'description' => 'Download RadioPyra for Windows 10 and 11, Linux and macOS. Free and open source, files straight from GitHub.',
        'head' => 'Download RadioPyra',
        'text' => 'Version %s of %s. The files are on GitHub and are built there in plain sight, straight from the source code.',
        'beta' => 'This is a beta: everything works, and we are collecting remarks before 1.0.',
        'soon' => 'You will find the files on the releases page on GitHub.',
        'files' => [
            'windows' => ['Windows 10 and 11', 'Installer. No administrator rights needed.'],
            'portable' => ['Windows, no installation', 'Unpack it, on a USB stick if you like, and start radiopyra.exe.'],
            'linux' => ['Linux, 64-bit', 'AppImage. In the file’s properties, allow it to run as a program. Ubuntu 22.04, Mint 21, Debian 12 and newer.'],
            'macos' => ['macOS', 'Apple processors, M1 and newer. Drag the program to the Applications folder.'],
        ],
        'yours' => 'Your system',
        'verb' => 'Download',
        'size' => '%s MB',
        'scan' => '%d of %d antivirus programs raise an alarm',
        'scan_clean' => 'none of %2$d antivirus programs raises an alarm',
        'all' => 'All releases and what changed',
        'warn' => [
            'head' => 'Windows or macOS warns you on the first start',
            'text' => [
                'The files do not have a publisher’s signature yet, and then the systems ask if you are sure. On Windows click “More info”, then “Run anyway”. On a Mac open System Settings, Privacy & Security, and click “Open Anyway”.',
                'We are applying to SignPath Foundation, which signs open source projects free of charge.',
            ],
            'link' => 'Code signing policy',
        ],
        'sums' => ['head' => 'SHA-256 checksums', 'text' => 'For those who check that a file arrived whole and untouched.'],
    ],

    'faq' => [
        'head' => 'Questions and answers',
        'list' => [
            ['What does it cost?', 'Nothing. RadioPyra is free software under the GNU GPL 3 or later. There are no ads, no paid version and no data collection.'],
            ['Where do the stations come from? Mine is missing.', 'From <a href="https://www.radio-browser.info">Radio-Browser.info</a>, an open directory made by listeners. Add your station there and RadioPyra picks it up the next night. In the program you can also add any address just for yourself.'],
            ['Are these files safe?', 'Anyone can check. GitHub builds the files straight from the public code, and their checksums are <a href="#pobierz">below the list of files</a>. They have no publisher’s signature yet, so some antivirus programs may warn about them. New files without a signature are sometimes flagged too eagerly: the antivirus rates them automatically, without recognising a known virus. If the installer worries you, take the version without installation. It is the same program.'],
            ['Is this RadioSure?', 'No. RadioSure is no longer developed, and RadioPyra is a separate program written from scratch. It looks familiar and can bring over your favourites, history and settings.'],
            ['Does the program speak my language?', 'Quite possibly: it knows 17 of them. On its first start it follows the language of your system, and you can change it in the menu at any time. Anyone can add a language or correct a translation, and <a href="{repo}/blob/main/CONTRIBUTING.md#translations">here is how</a>.'],
            ['How much data does radio use?', 'A station at 128 kbps takes about 58 MB an hour. The station list is about 9 MB, downloaded at most once a day.'],
            ['Am I allowed to record radio?', 'Recordings are for your own use. What exactly is allowed depends on the copyright law of your country.'],
            ['Will there be a phone version?', 'Not for now. RadioPyra is a program for computers and sticks to that.'],
            ['Something does not work. Where do I report it?', '<a href="{repo}/issues/new/choose">Open an issue on GitHub</a> or write an e-mail: {mail}. The guide’s <a href="{guide#when-something-does-not-work}">chapter on trouble</a> often helps too.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'User guide', 'description' => 'The RadioPyra guide: installation, finding and playing stations, favourites, recording, keyboard shortcuts, troubleshooting.'],
        'changelog' => ['title' => 'What is new', 'description' => 'What changed in each version of RadioPyra.'],
        'privacy' => ['title' => 'Privacy', 'description' => 'What the RadioPyra program connects to and what radiopyra.com keeps. In short: no statistics, no cookies, no accounts.'],
        'signing' => ['title' => 'Code signing policy', 'description' => 'How RadioPyra files are signed: what is signed, who approves it and how the files are built.'],
        'contents' => 'On this page',
        'only_english' => 'This text is only available in English.',
    ],

    'missing' => [
        403 => ['title' => 'No way in here', 'text' => 'This is the back room of our server, closed to guests. Everything here is open, though:'],
        404 => ['title' => 'No such page', 'text' => 'There is only static on this frequency. Maybe you are looking for one of these:'],
        'code' => 'Error %d',
        'home' => 'Front page',
        // short words for the marks on the dial of a radio
        'scale' => [200 => 'loud and clear', 403 => 'back room', 404 => 'static', 500 => 'breakdown'],
    ],

    'footer' => [
        'text' => 'Free software, GNU GPL 3 or later. Copyright © 2026 Jakub Górny and contributors.',
        'cookies' => 'This site uses no cookies and counts nothing.',
        'thanks' => 'Station list: Radio-Browser.info. Typefaces: Radio Canada, made for radio.',
        'issues' => 'Report a problem',
        'mail' => 'Write to us:',
        'label' => 'Footer',
    ],
];
