# RadioPyra – vejledning

## Installation

**Windows 10 og 11.** Kør `RadioPyra-<version>-setup.exe`. Du behøver ikke administratorrettigheder, medmindre du vælger at installere for alle brugere. Så længe programmet ikke har en udgiversignatur, kan Windows vise et blåt vindue med teksten ”Windows beskyttede din pc”: Vælg ”Flere oplysninger” og derefter ”Kør alligevel”.

Portabel version: Pak `RadioPyra-<version>-portable-win64.zip` ud i en mappe efter eget valg, for eksempel på et USB-stik, og start `radiopyra.exe`. Indstillinger og favoritter bliver i mappen `data` ved siden af programmet.

**Linux.** Hent `.AppImage`-filen, tillad i filens egenskaber, at den må køres som et program, og dobbeltklik på den. Det kræver et system med glibc 2.35 eller nyere, for eksempel Ubuntu 22.04 eller Linux Mint 21.

**macOS (Apple-processorer: M1 og nyere).** Åbn `.dmg`-filen, og træk RadioPyra til mappen Programmer. Ved den første start blokerer macOS programmet, fordi det ikke er signeret hos Apple: Gå til Systemindstillinger → Anonymitet og sikkerhed, og klik på ”Åbn alligevel”.

## Første start

Vinduet ”Velkommen til RadioPyra” åbner på systemets sprog og spørger om sproget, mappen til optagelser og om, hvad programmet må hente. Hvis RadioSure findes på computeren, tilbyder programmet at overføre dine favoritter, din historik og dine indstillinger. Derefter henter det stationsdatabasen, og det tager et øjeblik.

## Find og afspil stationer

* Begynd at skrive i feltet øverst: stationens navn, en genre, et land eller et sprog. Accenter er ligegyldige.
* Tragten ved siden af feltet indeholder filtrene: land, genre, sprog, codec, kun favoritter, kun mine stationer.
* Dobbeltklik på en station (eller tryk på Enter) for at afspille den. Klik på en kolonneoverskrift for at sortere listen.
* Mærkatet med codec, for eksempel ”MP3, 192 kbps”, lader dig vælge en anden adresse til den samme station.
* Klik på spektret for at se sangens cover, og klik igen for at komme tilbage.
* Pilen i øverste højre hjørne folder vinduet sammen til kun afspilleren.
* **Højreklik** på vinduet for at få hovedmenuen med alle funktioner, eller på en station på listen for at få menuen til den station.

Vil du afspille en station, der ikke er i databasen, så slip en `.m3u`-, `.pls`-, `.asx`- eller `.url`-fil på vinduet, eller kopiér stationens adresse, og vælg Udklipsholder → ”Afspil URL fra udklipsholderen”. Med ”Tilføj ny station” gemmer du den for altid.

## Favoritter

Hjertet nederst åbner dine favoritter. Der kan du tilføje eller fjerne den station, der spiller, ændre dens plads på listen og flytte den til en gruppe. Når du flytter en station op eller ned, bliver den alfabetiske sortering slået fra. Slå den til igen under Indstillinger → Avanceret, hvor du også kan eksportere og importere listen.

## Optagelse

Den røde cirkel starter og stopper en optagelse. Som standard gemmes lyden præcis, som stationen sender den, delt op i filer efter sangtitel og fra begyndelsen af den aktuelle sang. Under Indstillinger → Optagelse kan du vælge mappen, springe reklamer og gentagelser over eller gemme som MP3.

HLS-stationer kan kun optages som MP3. Opdelingen i sange virker, når stationen sender titler.

Optagelserne er til dit eget brug. Hvad du ellers må gøre med dem, afhænger af loven om ophavsret i dit land.

## Tastatur

| Taster | Hvad de gør |
|---|---|
| Ctrl+F | søgefeltet |
| ↑ ↓ PgUp PgDn | bevæger dig gennem listen |
| Enter | afspiller den valgte station |
| F (på listen) | føjer til favoritter eller fjerner |
| medietaster | afspil/stop, næste, forrige |

Under Indstillinger → Genvejstaster kan du også slå genveje til, som virker, mens vinduet er skjult: Shift+Alt+P (afspil/stop), M (slå lyden fra), R (optag), N og B (næste, forrige), H (vis/skjul vinduet), Num+ og Num− (lydstyrke).

## Sprog

RadioPyra har 17 sprog og vælger systemets sprog ved den første start. Du kan altid skifte: Højreklik på vinduet, og vælg Sprog. Tekster, der endnu mangler på et sprog, vises på engelsk.

### Din egen oversættelse

Du kan forbedre en oversættelse eller tilføje dit sprog uden at vente på en ny version af programmet:

* Vælg Sprog → ”Mappe med oversættelser…”. Der åbnes en mappe med filen `template.po`, som indeholder alle teksterne.
* Kopiér filen, og giv kopien navn efter sprogets kode, for eksempel `es.po`, `uk.po` eller `pt_BR.po`.
* Åbn kopien i det gratis program [Poedit](https://poedit.net), oversæt den, og gem. Hver tekst har sin engelske version med. Det, der står i tuborgklammer, for eksempel `{name}`, må ikke ændres.
* Vælg punktet med filens navn i menuen Sprog, for eksempel ”Español - es.po”. Når du har rettet mere, så gem filen, og vælg den igen.

Mærket ”(!)” ved siden af et navn betyder, at der er en fejl i filen. Vælg punktet for at se, hvad der er galt, og på hvilken linje. Programmets sprog ændres ikke. RadioPyra læser kun tekster fra filen: Programmet kører aldrig noget fra den og godtager ikke adresser, der ikke er i originalen.

Vi vil meget gerne have en færdig oversættelse med i programmet: Send filen i [en sag på GitHub](https://github.com/external-user-84/radiopyra/issues).

## Opdateringer

Stationsdatabasen opdaterer sig selv. Når der er kommet en ny version af programmet, siger RadioPyra til. I Windows klarer ”Opdater nu” resten, hvis kopien er installeret med installationsprogrammet. Ellers fører vinduet til downloadsiden. Favoritter og indstillinger bliver, hvor de er. Begge kontroller kan slås fra under Indstillinger → Generelt.

## Når noget ikke virker

* **En station spiller ikke.** Prøv en anden adresse under mærkatet med codec. Nogle stationer sender kun i deres eget land.
* **Ingenting spiller, og der er ingen stationsdatabase.** Kontrollér internetforbindelsen og derefter Indstillinger → Netværk (proxy).
* **Ingen lyd, selvom spektret bevæger sig.** Kontrollér, om lyden er slået fra, og hvilken enhed der er valgt under Indstillinger → Lyd.
* **Linux: Menuer skæres af ved vinduets kant.** Det sker i en Wayland-session. I en X11-session åbnes menuerne uden for vinduet.

Programmet logger fejl i `radiopyra.log` i datamappen. Indstillinger → Info viser, hvor den er. Programmet sender aldrig filen til nogen.

| System | Datamappe |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Favoritter, historik og indstillinger ligger i filen `piwnica.pyra`. Vil du flytte dem til en anden computer, så afslut RadioPyra, og kopiér filen.

## Privatliv

RadioPyra indsamler ingen statistik og fortæller ingen, hvad du lytter til. Programmet opretter forbindelse til den station, du afspiller, til radiopyra.com (stationsdatabasen og nyt om nye versioner), til GitHub (installationsprogrammet til en ny version, når du klikker på ”Opdater nu”, og nyt om den, når radiopyra.com ikke svarer) og, hvis du tillader det, til MusicBrainz og Cover Art Archive for at hente covere og til stationernes egne sider for at hente deres logoer.
