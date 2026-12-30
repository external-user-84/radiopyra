<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - schlankes Internetradio für Windows, Linux und macOS',
    'description' => 'Kostenloser Internetradio-Player: über 60.000 Sender, Suche schon beim Tippen, Aufnahme, ohne Werbung und Tracking. Der Nachfolger von RadioSure.',
    'skip' => 'Zum Inhalt springen',
    'up' => 'Nach oben',
    'menu' => 'Menü',
    'nav' => ['stacje' => 'Sender', 'funkcje' => 'Funktionen', 'prywatnosc' => 'Datenschutz', 'pytania' => 'Fragen'],
    'nav_label' => 'Hauptmenü',
    'guide' => 'Anleitung',
    'get' => 'Download',
    'language' => 'Sprache',
    'hint' => ['text' => 'RadioPyra spricht auch Deutsch.', 'link' => 'Zur deutschen Seite'],
    'theme' => 'Dunkles Design',
    'motion' => 'Animationen anhalten',

    'hero' => [
        'head' => ['Radio aus aller Welt', 'in einem kleinen Fenster'],
        'text' => 'Name, Genre oder Stadt eintippen, doppelklicken, schon läuft es. Über 60.000 Internetradiosender in einem schlanken, kostenlosen Programm.',
        'button' => ['windows' => 'Download für Windows', 'linux' => 'Download für Linux', 'macos' => 'Download für macOS', '' => 'Zu den Downloads'],
        'source' => 'Quellcode',
        'note' => 'Version %s, %s MB. Ohne Konto, ohne Werbung, ohne Tracking.',
        'note_plain' => 'Für Windows, Linux und macOS. Ohne Konto, ohne Werbung, ohne Tracking.',
        'window' => 'Das Fenster von RadioPyra: ein Suchfeld mit der Eingabe „Hamburg“, die Liste der gefundenen Sender, ein Klangspektrum und Tasten für die Wiedergabe.',
        'poke' => 'Pyra kitzeln',
        'card' => 'Kostenloser Open-Source-Radioplayer für Windows, Linux und macOS',
    ],

    'stations' => [
        'head' => 'Ist dein Sender dabei?',
        'text' => 'Mit dieser Liste arbeitet auch das Programm selbst: %s Sender aus %s Ländern, frisch zusammengestellt %s um %s Uhr polnischer Zeit.',
        'today' => 'heute',
        'earlier' => 'am %s',
        'label' => 'Name, Genre, Stadt oder Land',
        'search' => 'Suchen',
        'try' => 'Zum Beispiel:',
        'examples' => ['Hamburg', 'Schlager', 'Reggae Jamaika', 'SomaFM', 'Island'],
        'random' => 'Such mir einen aus',
        'popular' => 'Gerade beliebt',
        'found' => 'Gefunden: %s',
        'none' => 'So etwas gibt es hier nicht. Versuch es mit weniger oder kürzeren Wörtern.',
        'offline' => 'Die Senderliste ist gerade nicht erreichbar. Versuch es in ein paar Minuten noch einmal.',
        'play' => 'Abspielen: %s',
        'only_app' => 'läuft im Programm',
        'rate' => '%s kbit/s',
        'note' => 'Dein Browser verbindet sich direkt mit dem Sender. Manche senden auf eine Art, mit der nur das Programm zurechtkommt.',
    ],

    'player' => [
        'label' => 'Player',
        'stop' => 'Stopp',
        'volume' => 'Lautstärke',
        'loading' => 'Verbindung wird aufgebaut',
        'playing' => 'Läuft',
        'failed' => 'Der Browser kann diesen Sender nicht abspielen. Das Programm vielleicht schon.',
        'drawing' => 'Ein Sender wird ausgesucht',
    ],

    'features' => [
        'head' => 'Ein kleines Fenster, das viel kann',
        'compact' => ['Lässt sich zur Leiste einklappen', 'Der Pfeil in der Ecke blendet die Liste aus, und übrig bleibt nur der Player. Er kann im Vordergrund bleiben, während du etwas anderes machst.', 'Das bis auf den Player eingeklappte Fenster, während es einen Sender aufnimmt.'],
        'recording' => ['Nimmt auf, was läuft', 'Genau so, wie der Sender es ausstrahlt, oder als MP3 mit den Angaben zum Song. Die Aufnahme wird in Songs aufgeteilt und beginnt am Anfang des Songs, der gerade läuft. Kurze Jingles und Songs, die du schon hast, werden übersprungen.', 'Optionen für die Aufnahme: Ordner, Dateiname, Aufteilen in Songs, Speichern als MP3.'],
        'equalizer' => ['Ein Equalizer für deine Lautsprecher', 'Fünf Regler, fertige Einstellungen und Platz für eigene. Dazu ein sanfter Übergang von einem Sender zum nächsten.', 'Das Equalizer-Fenster mit fünf Reglern.'],
        'themes' => ['Hell oder dunkel', 'Das Design kann sich nach dem System richten. Zieh am Regler und vergleiche.', 'Wie viel vom Fenster im dunklen Design zu sehen ist', 'Dasselbe RadioPyra-Fenster im hellen und im dunklen Design.'],
        'more' => 'Und das ist noch nicht alles',
        'list' => [
            ['Favoriten in Gruppen', 'In deiner eigenen Reihenfolge, mit Export und Import.'],
            ['Songverlauf', 'Was lief da gestern Abend noch mal? Tipp einfach ein Stück vom Titel ein.'],
            ['Cover', 'Im Programmfenster und in der Medienanzeige des Systems.'],
            ['Tasten', 'Medientasten und Tastenkürzel, die auch bei ausgeblendetem Fenster funktionieren.'],
            ['Einschlaftimer', 'Du döst beim Radiohören ein, und es wird von selbst still.'],
            ['Eigene Sender', 'Eine Adresse aus der Zwischenablage oder eine M3U-, PLS-, ASX- oder URL-Datei, die du auf das Fenster ziehst.'],
            ['Firmennetze', 'Der Proxy des Systems oder ein eigener: HTTP und SOCKS5, auch mit Passwort.'],
            ['Auf dem USB-Stick', 'Die portable Version nimmt deine Einstellungen und Favoriten mit.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Fehlt dir RadioSure?',
        'text' => 'Dann wirst du dich hier zu Hause fühlen. RadioPyra hat das gleiche kleine, klassische Fenster und übernimmt beim ersten Start deine Favoriten, den Verlauf und die Einstellungen. Es ist ein unabhängiges Projekt, von Grund auf neu geschrieben.',
    ],

    'light' => [
        'head' => 'Ganz schön leicht für eine Kartoffel',
        'big' => ['17 MB', 'eigener Arbeitsspeicher, mehr braucht es beim Abspielen nicht'],
        'rest' => [
            ['10 MB', 'ist das Installationsprogramm für Windows groß'],
            ['0,2 s', 'vom Klick bis zum Fenster auf dem Bildschirm'],
            ['2 %', 'eines Prozessorkerns reichen im Hintergrund'],
        ],
        'note' => 'Gemessen unter Windows 11. Es ist ein kleines, in Rust geschriebenes Programm und keine Webseite, die sich als App verkleidet.',
    ],

    'privacy' => [
        'head' => 'Niemand erfährt, was du hörst',
        'text' => 'Es gibt kein Konto, keine Statistik und keine Kennung. Hier stehen alle Stellen, mit denen sich das Programm verbindet:',
        'columns' => ['Wohin', 'Wozu', 'Abschaltbar?'],
        'rows' => [
            ['Der Sender, den du hörst', 'Ohne ihn gäbe es kein Radio.', 'Einfach auf Stopp drücken'],
            ['radiopyra.com', 'Eine frische Senderliste und die Nachricht von einer neuen Version.', 'Ja'],
            ['GitHub', 'Die neue Version, wenn du auf „Jetzt aktualisieren“ klickst.', 'Ja'],
            ['MusicBrainz und Cover Art Archive', 'Das Cover des Songs, der gerade läuft.', 'Ja'],
            ['Die Website des Senders', 'Sein Logo, wenn du die Details des Senders öffnest.', 'Ja'],
        ],
        'more' => 'Die vollständige Datenschutzerklärung, auch für diese Website',
    ],

    'story' => [
        'head' => 'Warum eine Kartoffel?',
        'text' => [
            '<i lang="pl">Pyra</i> nennt man im polnischen Poznań und Umgebung die Kartoffel. Sie ist schlicht, bodenständig und passt zu allem, und genau so sollte ein Radioplayer sein.',
            'Der Rest ergab sich von selbst. Die Senderliste ist die frische Ernte: Wir graben sie jede Nacht um 4:17 Uhr aus und packen sie in eine Datei namens <code>fresh.pyra</code>. Deine Favoriten und dein Verlauf lagern im Keller, in <code>piwnica.pyra</code>, wie Kartoffeln im Winter.',
            'Klick sie an. Im Fenster „Über RadioPyra“ macht sie dasselbe und tanzt zum Bass.',
        ],
    ],

    'download' => [
        'title' => 'Download',
        'description' => 'RadioPyra für Windows 10 und 11, Linux und macOS herunterladen. Kostenlos und Open Source, die Dateien kommen direkt von GitHub.',
        'head' => 'RadioPyra herunterladen',
        'text' => 'Version %s vom %s. Die Dateien liegen auf GitHub und entstehen dort vor aller Augen, direkt aus dem Quellcode.',
        'beta' => 'Das ist eine Beta: Alles funktioniert, und vor der 1.0 sammeln wir noch Rückmeldungen.',
        'soon' => 'Die Dateien findest du auf GitHub, auf der Seite mit den Releases.',
        'files' => [
            'windows' => ['Windows 10 und 11', 'Installationsprogramm. Administratorrechte sind nicht nötig.'],
            'portable' => ['Windows, ohne Installation', 'Entpacken, gern auch auf einen USB-Stick, und radiopyra.exe starten.'],
            'linux' => ['Linux, 64 Bit', 'AppImage. Erlaube in den Eigenschaften der Datei, sie als Programm auszuführen. Ubuntu 22.04, Mint 21, Debian 12 und neuer.'],
            'macos' => ['macOS', 'Apple-Prozessoren, M1 und neuer. Zieh das Programm in den Ordner „Programme“.'],
        ],
        'yours' => 'Dein System',
        'verb' => 'Herunterladen',
        'size' => '%s MB',
        'scan' => 'Alarm bei %d von %d Virenscannern',
        'scan_clean' => 'keiner von %2$d Virenscannern schlägt Alarm',
        'all' => 'Alle Versionen und ihre Änderungen',
        'warn' => [
            'head' => 'Windows oder macOS warnt beim ersten Start',
            'text' => [
                'Die Dateien haben noch keine Signatur des Herausgebers, und dann fragen die Systeme nach, ob du sicher bist. Klick unter Windows auf „Weitere Informationen“ und dann auf „Trotzdem ausführen“. Auf dem Mac öffnest du in den Systemeinstellungen „Datenschutz & Sicherheit“ und klickst auf „Dennoch öffnen“.',
                'Wir bewerben uns gerade bei der SignPath Foundation, die Open-Source-Projekte kostenlos signiert.',
            ],
            'link' => 'Richtlinie zur Codesignatur',
        ],
        'sums' => ['head' => 'SHA-256-Prüfsummen', 'text' => 'Für alle, die prüfen, ob eine Datei vollständig und unverändert angekommen ist.'],
    ],

    'faq' => [
        'head' => 'Fragen und Antworten',
        'list' => [
            ['Was kostet das?', 'Nichts. RadioPyra ist freie Software unter der GNU GPL 3 oder neuer. Es gibt keine Werbung, keine Bezahlversion und keine Datensammlung.'],
            ['Woher kommen die Sender? Meiner fehlt.', 'Aus <a href="https://www.radio-browser.info">Radio-Browser.info</a>, einem offenen Verzeichnis, das Hörerinnen und Hörer selbst pflegen. Trag deinen Sender dort ein, und RadioPyra übernimmt ihn in der nächsten Nacht. Im Programm kannst du außerdem jede Adresse nur für dich selbst hinzufügen.'],
            ['Sind diese Dateien sicher?', 'Das kann jeder nachprüfen. GitHub baut die Dateien direkt aus dem öffentlichen Code, und ihre Prüfsummen stehen <a href="#pobierz">unter der Dateiliste</a>. Sie haben noch keine Signatur des Herausgebers, deshalb warnen manche Virenscanner vielleicht vor ihnen. Neue Dateien ohne Signatur werden mitunter vorschnell gemeldet: Der Virenscanner bewertet sie automatisch, ohne einen bekannten Virus erkannt zu haben. Wenn dir das Installationsprogramm nicht geheuer ist, nimm die Version ohne Installation. Es ist dasselbe Programm.'],
            ['Ist das RadioSure?', 'Nein. RadioSure wird nicht mehr weiterentwickelt, und RadioPyra ist ein eigenständiges Programm, das von Grund auf neu geschrieben wurde. Es sieht vertraut aus und kann deine Favoriten, den Verlauf und die Einstellungen übernehmen.'],
            ['Spricht das Programm meine Sprache?', 'Gut möglich, denn es kann 17 davon. Beim ersten Start richtet es sich nach der Sprache deines Systems, und im Menü kannst du sie jederzeit ändern. Jeder kann eine Sprache hinzufügen oder eine Übersetzung verbessern, und <a href="{repo}/blob/main/CONTRIBUTING.md#translations">so geht es</a>.'],
            ['Wie viele Daten verbraucht das Radio?', 'Ein Sender mit 128 kbit/s braucht etwa 58 MB pro Stunde. Die Senderliste ist etwa 9 MB groß und wird höchstens einmal am Tag heruntergeladen.'],
            ['Darf ich Radio aufnehmen?', 'Die Aufnahmen sind für den eigenen Gebrauch. Was genau erlaubt ist, hängt vom Urheberrecht in deinem Land ab.'],
            ['Kommt eine Version fürs Handy?', 'Vorerst nicht. RadioPyra ist ein Programm für den Computer, und dabei bleibt es.'],
            ['Etwas funktioniert nicht. Wo melde ich das?', '<a href="{repo}/issues/new/choose">Erstell ein Issue auf GitHub</a> oder schreib eine E-Mail: {mail}. Oft hilft auch das <a href="{guide#when-something-does-not-work}">Kapitel über Probleme</a> in der Anleitung.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Anleitung', 'description' => 'Die Anleitung zu RadioPyra: Installation, Sender finden und hören, Favoriten, Aufnahme, Tastenkürzel, Hilfe bei Problemen.'],
        'changelog' => ['title' => 'Was ist neu?', 'description' => 'Was sich in den einzelnen Versionen von RadioPyra geändert hat.'],
        'privacy' => ['title' => 'Datenschutz', 'description' => 'Womit sich RadioPyra verbindet und was radiopyra.com speichert. Kurz gesagt: keine Statistiken, keine Cookies, keine Konten.'],
        'signing' => ['title' => 'Richtlinie zur Codesignatur', 'description' => 'Wie die Dateien von RadioPyra signiert werden: was signiert wird, wer es freigibt und wie die Dateien entstehen.'],
        'contents' => 'Auf dieser Seite',
        'only_english' => 'Diesen Text gibt es nur auf Englisch.',
    ],

    'missing' => [
        403 => ['title' => 'Hier geht es nicht weiter', 'text' => 'Das ist das Hinterzimmer unseres Servers, für Gäste geschlossen. Hier dagegen steht alles offen:'],
        404 => ['title' => 'Diese Seite gibt es nicht', 'text' => 'Auf dieser Frequenz rauscht es nur. Vielleicht suchst du etwas davon:'],
        'code' => 'Fehler %d',
        'home' => 'Startseite',
        'scale' => [200 => 'klarer Empfang', 403 => 'Hinterzimmer', 404 => 'Rauschen', 500 => 'Störung'],
    ],

    'footer' => [
        'text' => 'Freie Software, GNU GPL 3 oder neuer. Copyright © 2026 Jakub Górny und Mitwirkende.',
        'cookies' => 'Diese Website verwendet keine Cookies und zählt nichts.',
        'thanks' => 'Senderliste: Radio-Browser.info. Schriften: Radio Canada, fürs Radio gemacht.',
        'issues' => 'Problem melden',
        'mail' => 'Schreib uns:',
        'label' => 'Fußzeile',
    ],
];
