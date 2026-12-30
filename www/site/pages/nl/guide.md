# RadioPyra – handleiding

## Installeren

**Windows 10 en 11.** Start `RadioPyra-<versie>-setup.exe`. Beheerdersrechten zijn niet nodig, tenzij je voor alle gebruikers installeert. Zolang het programma geen handtekening van de uitgever heeft, kan Windows een blauw venster tonen met ‘Windows heeft uw pc beschermd’: kies ‘Meer informatie’ en daarna ‘Toch uitvoeren’.

Portable versie: pak `RadioPyra-<versie>-portable-win64.zip` uit in een map naar keuze, bijvoorbeeld op een usb-stick, en start `radiopyra.exe`. Instellingen en favorieten blijven in de map `data` naast het programma.

**Linux.** Download het `.AppImage`-bestand, sta in de eigenschappen van het bestand toe dat het als programma wordt uitgevoerd en dubbelklik erop. Je hebt een systeem nodig met glibc 2.35 of nieuwer, zoals Ubuntu 22.04 of Linux Mint 21.

**macOS (Apple-processors: M1 en nieuwer).** Open het `.dmg`-bestand en sleep RadioPyra naar de map Apps. Bij de eerste start houdt macOS het programma tegen, omdat het niet bij Apple is ondertekend: ga naar Systeeminstellingen → ‘Privacy en beveiliging’ en klik op ‘Open toch’.

## De eerste start

Het venster ‘Welkom bij RadioPyra’ opent in de taal van het systeem en vraagt naar de taal, de opnamemap en wat het programma mag downloaden. Staat RadioSure op de computer, dan biedt RadioPyra aan om je favorieten, geschiedenis en instellingen over te nemen. Daarna downloadt het de zenderdatabase. Dat duurt even.

## Zenders zoeken en beluisteren

* Begin gewoon te typen in het vak bovenaan: de naam van een zender, een genre, een land of een taal. Accenten maken niet uit.
* Achter de trechter naast het vak zitten de filters: land, genre, taal, codec, alleen favorieten, alleen mijn zenders.
* Dubbelklik op een zender (of druk op Enter) om hem af te spelen. Klik op een kolomkop om de lijst te sorteren.
* Via het vakje met de codec, zoals ‘MP3, 192 kbps’, kies je een ander adres van dezelfde zender.
* Klik op het spectrum om de hoes van het nummer te zien, en klik nog een keer om terug te gaan.
* Het pijltje rechtsboven klapt het venster in tot alleen de speler.
* **Klik met de rechtermuisknop** op het venster voor het hoofdmenu met alle functies, of op een zender in de lijst voor het menu van die zender.

Wil je een zender afspelen die niet in de database staat? Sleep dan een `.m3u`-, `.pls`-, `.asx`- of `.url`-bestand op het venster, of kopieer het adres en kies Klembord → ‘Stream-URL van het klembord afspelen’. Met ‘Nieuwe zender toevoegen’ bewaar je hem voorgoed.

## Favorieten

Het hartje onderaan opent je favorieten. Daar kun je de zender die nu speelt toevoegen of verwijderen, zijn plaats in de lijst veranderen en hem naar een groep verplaatsen. Als je een zender omhoog of omlaag verplaatst, gaat het alfabetisch sorteren uit. Je zet het weer aan in Opties → Geavanceerd, waar je de lijst ook kunt exporteren en importeren.

## Opnemen

De rode cirkel start en stopt een opname. Standaard slaat het programma het geluid precies zo op als de zender het verstuurt, splitst het op titel in bestanden en begint bij het begin van het nummer dat nu speelt. In Opties → Opnemen kies je de map, sla je reclame en herhalingen over of bewaar je als MP3.

HLS-zenders kun je alleen als MP3 opnemen. Splitsen in nummers werkt als de zender titels meestuurt.

Opnamen zijn voor eigen gebruik. Wat je er verder mee mag doen, hangt af van het auteursrecht in jouw land.

## Toetsenbord

| Toetsen | Wat ze doen |
|---|---|
| Ctrl+F | zoekveld |
| ↑ ↓ PgUp PgDn | door de lijst bewegen |
| Enter | de geselecteerde zender afspelen |
| F (in de lijst) | aan favorieten toevoegen of eruit verwijderen |
| mediatoetsen | starten/stoppen, volgende, vorige |

In Opties → Sneltoetsen zet je ook sneltoetsen aan die werken als het venster verborgen is: Shift+Alt+P (starten/stoppen), M (dempen), R (opnemen), N en B (volgende, vorige), H (venster tonen/verbergen), Num+ en Num− (volume).

## Taal

RadioPyra kent 17 talen en kiest bij de eerste start de taal van het systeem. Je kunt die altijd wijzigen: klik met de rechtermuisknop op het venster en kies ‘Taal’. Teksten die in een taal nog ontbreken, verschijnen in het Engels.

### Je eigen vertaling

Je kunt een vertaling verbeteren of je eigen taal toevoegen zonder op een nieuwe versie van het programma te wachten:

* Kies Taal → ‘Map met vertalingen…’. Er gaat een map open met het bestand `template.po`, waarin alle teksten staan.
* Kopieer dat bestand en geef de kopie de code van de taal als naam, bijvoorbeeld `es.po`, `uk.po` of `pt_BR.po`.
* Open de kopie in het gratis programma [Poedit](https://poedit.net), vertaal de teksten en sla het bestand op. Bij elke tekst staat de Engelse versie. Wat tussen accolades staat, zoals `{name}`, laat je ongewijzigd.
* Kies in het menu ‘Taal’ de naam van het bestand, bijvoorbeeld ‘Español - es.po’. Verbeter je daarna nog iets, sla het bestand dan op en kies die naam opnieuw.

Het teken ‘(!)’ naast een naam betekent dat er een fout in het bestand zit. Kies die naam om te zien wat er mis is en op welke regel. De taal van het programma verandert dan niet. RadioPyra leest alleen teksten uit het bestand: niets daarin wordt uitgevoerd, en adressen die niet in het origineel staan, worden niet geaccepteerd.

Een vertaling die klaar is, nemen we graag op in het programma: stuur het bestand mee in een [issue op GitHub](https://github.com/external-user-84/radiopyra/issues).

## Updates

De zenderdatabase wordt vanzelf bijgewerkt. Als er een nieuwe versie van het programma is, laat RadioPyra dat weten. Heb je het in Windows met het installatieprogramma geïnstalleerd, dan is ‘Nu bijwerken’ genoeg. In andere gevallen brengt het venster je naar de downloadpagina. Favorieten en instellingen blijven bewaard. Beide controles kun je uitzetten in Opties → Algemeen.

## Als iets niet werkt

* **Een zender speelt niet.** Probeer een ander adres via het vakje met de codec. Sommige zenders zenden alleen uit in hun eigen land.
* **Er speelt niets en er is geen zenderdatabase.** Controleer je internetverbinding en daarna Opties → Netwerk (proxy).
* **Geen geluid, terwijl het spectrum wel beweegt.** Controleer of het geluid gedempt is en welk apparaat er in Opties → Audio staat.
* **Linux: menu’s worden afgesneden door het venster.** Dat gebeurt in een Wayland-sessie. In een X11-sessie openen menu’s ook buiten het venster.

Het programma schrijft fouten in `radiopyra.log` in de gegevensmap. In Opties → Info zie je waar die staat. Het bestand wordt nooit verstuurd.

| Systeem | Gegevensmap |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Favorieten, geschiedenis en instellingen staan in het bestand `piwnica.pyra`. Wil je ze meenemen naar een andere computer, sluit RadioPyra dan af en kopieer dat bestand.

## Privacy

RadioPyra verzamelt geen statistieken en vertelt niemand waar je naar luistert. Het maakt verbinding met de zender die je afspeelt, met radiopyra.com (zenderdatabase en nieuws over een nieuwe versie) en met GitHub (het installatieprogramma van een nieuwe versie als je op ‘Nu bijwerken’ klikt, en het nieuws daarover als radiopyra.com niet antwoordt). Als jij het toestaat, maakt het ook verbinding met MusicBrainz en het Cover Art Archive voor hoezen en met de websites van de zenders voor hun logo’s.
