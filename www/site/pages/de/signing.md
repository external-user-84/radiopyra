# Richtlinie zur Codesignatur

Die Dateien sind noch nicht signiert: Diese Richtlinie gilt, sobald die SignPath Foundation das Projekt angenommen hat.

Kostenlose Codesignatur bereitgestellt von [SignPath.io](https://about.signpath.io/), Zertifikat von der [SignPath Foundation](https://signpath.org/).

## Was signiert wird

* Das Windows-Programm `radiopyra.exe` und das Windows-Installationsprogramm `RadioPyra-<Version>-setup.exe`, die auf der Release-Seite des Projekts veröffentlicht werden.
* Zur Signatur eingereicht werden nur Dateien, die der GitHub-Actions-Workflow des Projekts (`.github/workflows/release.yml`) aus dem öffentlichen Quellcode in diesem Repository gebaut hat. FFmpeg wird im selben Workflow aus dem Quellcode gebaut und ist Teil von `radiopyra.exe`. Auch das Deinstallationsprogramm, das im Installationsprogramm steckt, wird signiert.

## Team und Rollen

* Committer und Reviewer: [Jakub Górny und Mitwirkende](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Freigabe (jeder einzelnen Signaturanfrage in SignPath): Jakub Górny ([external-user-84](https://github.com/external-user-84)).

Alle Mitglieder des Teams verwenden für GitHub und SignPath eine Multi-Faktor-Authentifizierung.

## Datenschutz

Dieses Programm überträgt keine Informationen an andere vernetzte Systeme, es sei denn, die Person, die es benutzt, installiert oder betreibt, fordert das ausdrücklich an. Im Einzelnen gilt für RadioPyra:

* Es verbindet sich mit dem Radiosender, den du zum Hören auswählst.
* Es lädt die Senderdatenbank herunter und sucht nach Programm-Updates auf `radiopyra.com` oder, wenn die Seite nicht antwortet, auf GitHub (beides lässt sich in den Optionen einzeln ausschalten). Ein Programm-Update wird erst von GitHub Releases heruntergeladen und installiert, nachdem du auf „Jetzt aktualisieren“ geklickt hast.
* Es sucht das Cover des laufenden Songs bei MusicBrainz und im Cover Art Archive (dabei wird der Songtitel gesendet, den der Sender ausstrahlt), für die Coveransicht und die Medienanzeige des Systems. Das lässt sich in den Optionen ausschalten.
* Es lädt das Logo eines Senders von der Adresse aus der Senderdatenbank herunter, wenn du die Details dieses Senders öffnest (dieselbe Option wie bei den Covern).
* Es sendet keine Telemetrie, keine Statistiken, keine Installationskennungen und keine Daten darüber, was du hörst, und meldet nichts an Radio-Browser.

Der User-Agent, der mit jeder Anfrage gesendet wird, enthält nur den Namen und die Version des Programms und die Adresse des Projekts.
