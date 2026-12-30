# Beleid voor codeondertekening

De bestanden zijn nog niet ondertekend: dit beleid geldt zodra SignPath Foundation het project heeft geaccepteerd.

Gratis codeondertekening verzorgd door [SignPath.io](https://about.signpath.io/), certificaat van [SignPath Foundation](https://signpath.org/).

## Wat er wordt ondertekend

* Het Windows-programma `radiopyra.exe` en het Windows-installatieprogramma `RadioPyra-<versie>-setup.exe` die op de releasepagina van het project worden gepubliceerd.
* Alleen bestanden die door de GitHub Actions-workflow van het project (`.github/workflows/release.yml`) zijn gebouwd uit de openbare broncode in deze repository, worden ter ondertekening aangeboden. FFmpeg wordt in dezelfde workflow uit de broncode gebouwd en is een onderdeel van `radiopyra.exe`. Ook het verwijderprogramma dat in het installatieprogramma zit, wordt ondertekend.

## Team en rollen

* Committers en reviewers: [Jakub Górny en bijdragers](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Goedkeuring (van elk verzoek tot ondertekening in SignPath): Jakub Górny ([external-user-84](https://github.com/external-user-84)).

Alle teamleden gebruiken meervoudige verificatie voor GitHub en SignPath.

## Privacybeleid

Dit programma stuurt geen informatie naar andere systemen in een netwerk, tenzij de gebruiker of de persoon die het installeert of beheert daar uitdrukkelijk om vraagt. Concreet doet RadioPyra het volgende:

* het maakt verbinding met de radiozender die je kiest om af te spelen;
* het downloadt de zenderdatabase en controleert op programma-updates bij `radiopyra.com`, of bij GitHub als die niet antwoordt (beide kun je in de opties apart uitzetten); een programma-update wordt pas van GitHub Releases gedownload en geïnstalleerd nadat je op ‘Nu bijwerken’ hebt geklikt;
* het zoekt bij MusicBrainz en het Cover Art Archive de hoes op van het nummer dat nu speelt (daarbij wordt de titel verstuurd die de zender uitzendt), voor de hoesweergave en het mediapaneel van het systeem; dit kun je uitzetten in de opties;
* het downloadt het logo van een zender van het adres in de zenderdatabase als je de details van die zender opent (dezelfde optie als voor de hoezen);
* het verstuurt geen telemetrie, statistieken, installatienummers of luistergegevens, en meldt niets aan Radio-Browser.

De User-Agent die met elk verzoek wordt meegestuurd, bevat alleen de naam en de versie van het programma en het adres van het project.
