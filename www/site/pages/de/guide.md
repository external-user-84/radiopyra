# RadioPyra – Anleitung

## Installation

**Windows 10 und 11.** Starte `RadioPyra-<Version>-setup.exe`. Administratorrechte sind nicht nötig, außer du wählst die Installation für alle Benutzer. Solange das Programm keine Signatur des Herausgebers hat, zeigt Windows möglicherweise ein blaues Fenster „Der Computer wurde durch Windows geschützt“: Klick auf „Weitere Informationen“ und dann auf „Trotzdem ausführen“.

Portable Version: Entpacke `RadioPyra-<Version>-portable-win64.zip` in einen beliebigen Ordner, zum Beispiel auf einem USB-Stick, und starte `radiopyra.exe`. Einstellungen und Favoriten bleiben im Ordner `data` neben dem Programm.

**Linux.** Lade die `.AppImage`-Datei herunter, erlaube in ihren Eigenschaften, sie als Programm auszuführen, und klick sie doppelt an. Nötig ist ein System mit glibc 2.35 oder neuer, etwa Ubuntu 22.04 oder Linux Mint 21.

**macOS (Apple-Prozessoren: M1 und neuer).** Öffne die `.dmg`-Datei und zieh RadioPyra in den Ordner „Programme“. Beim ersten Start blockiert macOS das Programm, weil es nicht bei Apple signiert ist: Geh zu Systemeinstellungen → „Datenschutz & Sicherheit“ und klick auf „Dennoch öffnen“.

## Erster Start

Das Fenster „Willkommen bei RadioPyra“ öffnet sich in der Sprache des Systems. Es fragt nach der Sprache, dem Aufnahmeordner und danach, was das Programm herunterladen darf. Ist RadioSure auf dem Computer, bietet RadioPyra an, deine Favoriten, den Verlauf und die Einstellungen zu übernehmen. Danach lädt es die Senderdatenbank herunter, das dauert einen Moment.

## Sender finden und hören

* Tipp einfach in das Feld ganz oben: Sendername, Genre, Land oder Sprache. Auf Akzente kommt es nicht an.
* Der Trichter neben dem Feld enthält die Filter: Land, Genre, Sprache, Codec, nur Favoriten, nur meine Sender.
* Ein Doppelklick auf einen Sender (oder Enter) startet ihn. Ein Klick auf eine Spaltenüberschrift sortiert die Liste.
* Über das Feld mit dem Codec, etwa „MP3, 192 kbps“, wählst du eine andere Adresse desselben Senders.
* Ein Klick auf das Spektrum zeigt das Cover des Songs, ein weiterer Klick führt zurück.
* Der Pfeil oben rechts klappt das Fenster bis auf den Player ein.
* Ein **Rechtsklick** auf das Fenster öffnet das Hauptmenü mit allen Funktionen, ein Rechtsklick auf einen Sender in der Liste dessen eigenes Menü.

Um einen Sender zu hören, der nicht in der Datenbank ist, zieh eine `.m3u`-, `.pls`-, `.asx`- oder `.url`-Datei auf das Fenster. Oder kopiere seine Adresse und wähle Zwischenablage → „Stream-URL aus der Zwischenablage abspielen“. Mit „Neuen Sender hinzufügen“ behältst du ihn dauerhaft.

## Favoriten

Das Herz unten im Fenster öffnet deine Favoriten. Dort fügst du den laufenden Sender hinzu oder entfernst ihn, änderst seinen Platz in der Liste und verschiebst ihn in eine Gruppe. Wenn du einen Sender nach oben oder unten verschiebst, schaltet sich die alphabetische Sortierung aus. Wieder einschalten kannst du sie unter Optionen → Erweitert, und dort lässt sich die Liste auch exportieren und importieren.

## Aufnahme

Der rote Kreis startet und stoppt eine Aufnahme. Normalerweise speichert das Programm den Ton genau so, wie der Sender ihn schickt, teilt ihn nach Songtiteln in Dateien auf und beginnt am Anfang des laufenden Songs. Unter Optionen → Aufnahme legst du den Ordner fest, überspringst Werbung und Wiederholungen oder speicherst als MP3.

HLS-Sender lassen sich nur als MP3 aufnehmen. Das Aufteilen in Songs klappt, wenn der Sender Titel mitschickt.

Aufnahmen sind für den eigenen Gebrauch. Was du sonst damit tun darfst, hängt vom Urheberrecht in deinem Land ab.

## Tastatur

| Tasten | Was sie tun |
|---|---|
| Strg+F | Suchfeld |
| ↑ ↓ PgUp PgDn | durch die Liste gehen |
| Enter | ausgewählten Sender starten |
| F (in der Liste) | zu Favoriten hinzufügen oder daraus entfernen |
| Medientasten | starten/stoppen, nächster, vorheriger |

Unter Optionen → Tastenkürzel schaltest du außerdem Kürzel ein, die auch bei ausgeblendetem Fenster funktionieren: Umschalt+Alt+P (starten/stoppen), M (stummschalten), R (aufnehmen), N und B (nächster, vorheriger), H (Fenster ein-/ausblenden), Num+ und Num− (Lautstärke).

## Sprache

RadioPyra kann 17 Sprachen und nimmt beim ersten Start die des Systems. Ändern kannst du sie jederzeit: Klick mit der rechten Maustaste auf das Fenster und wähle „Sprache“. Texte, die in einer Sprache noch fehlen, erscheinen auf Englisch.

### Deine eigene Übersetzung

Du kannst eine Übersetzung verbessern oder deine Sprache hinzufügen, ohne auf eine neue Version des Programms zu warten:

* Wähle Sprache → „Übersetzungsordner…“. Es öffnet sich ein Ordner mit der Datei `template.po`, in der alle Texte stehen.
* Kopiere diese Datei und benenne die Kopie nach dem Code der Sprache, zum Beispiel `es.po`, `uk.po` oder `pt_BR.po`.
* Öffne die Kopie im kostenlosen Programm [Poedit](https://poedit.net), übersetze sie und speichere sie. Bei jedem Text steht die englische Fassung. Was in geschweiften Klammern steht, etwa `{name}`, bleibt unverändert.
* Wähle im Menü „Sprache“ den Eintrag mit dem Namen der Datei, zum Beispiel „Español - es.po“. Nach weiteren Korrekturen speicherst du die Datei und wählst ihn noch einmal.

Das Zeichen „(!)“ neben einem Namen bedeutet, dass die Datei einen Fehler hat. Wähle den Eintrag, dann siehst du, was nicht stimmt und in welcher Zeile. Die Sprache des Programms ändert sich dabei nicht. RadioPyra liest aus der Datei nur Texte: Nichts darin wird ausgeführt, und Adressen, die nicht im Original stehen, werden nicht akzeptiert.

Eine fertige Übersetzung nehmen wir gern ins Programm auf: Schick die Datei in einem [Issue auf GitHub](https://github.com/external-user-84/radiopyra/issues).

## Updates

Die Senderdatenbank aktualisiert sich von selbst. Wenn es eine neue Version des Programms gibt, sagt RadioPyra Bescheid. Hast du es unter Windows mit dem Installationsprogramm eingerichtet, genügt ein Klick auf „Jetzt aktualisieren“. Sonst führt das Fenster zur Downloadseite. Favoriten und Einstellungen bleiben erhalten. Beide Prüfungen lassen sich unter Optionen → Allgemein ausschalten.

## Wenn etwas nicht funktioniert

* **Ein Sender läuft nicht.** Probier eine andere Adresse über das Feld mit dem Codec. Manche Sender senden nur im eigenen Land.
* **Es läuft nichts, und es gibt keine Senderdatenbank.** Prüfe die Internetverbindung, danach Optionen → Netzwerk (Proxy).
* **Kein Ton, obwohl sich das Spektrum bewegt.** Prüfe, ob der Ton stummgeschaltet ist und welches Gerät unter Optionen → Audio ausgewählt ist.
* **Linux: Das Fenster schneidet Menüs ab.** Das passiert in einer Wayland-Sitzung. In einer X11-Sitzung öffnen sich Menüs auch außerhalb des Fensters.

Das Programm schreibt Fehler in die Datei `radiopyra.log` im Datenordner. Wo er liegt, steht unter Optionen → Info. Verschickt wird die Datei nie.

| System | Datenordner |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Favoriten, Verlauf und Einstellungen stehen in der Datei `piwnica.pyra`. Um sie auf einen anderen Computer mitzunehmen, beende RadioPyra und kopiere diese Datei.

## Datenschutz

RadioPyra erhebt keine Statistiken und verrät niemandem, was du hörst. Es verbindet sich mit dem Sender, den du hörst, mit radiopyra.com (Senderdatenbank und Nachricht von einer neuen Version) und mit GitHub (das Installationsprogramm einer neuen Version, wenn du auf „Jetzt aktualisieren“ klickst, und die Nachricht darüber, wenn radiopyra.com nicht antwortet). Wenn du es erlaubst, verbindet es sich außerdem mit MusicBrainz und dem Cover Art Archive für Cover und mit den Websites der Sender für ihre Logos.
