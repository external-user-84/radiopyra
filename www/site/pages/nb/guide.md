# RadioPyra – veiledning

## Installasjon

**Windows 10 og 11.** Kjør `RadioPyra-<versjon>-setup.exe`. Du trenger ikke administratorrettigheter, med mindre du velger å installere for alle brukere. Så lenge programmet ikke har en utgiversignatur, kan Windows vise et blått vindu med teksten «Windows beskyttet PC-en»: Velg «Mer informasjon» og deretter «Kjør likevel».

Portabel versjon: Pakk ut `RadioPyra-<versjon>-portable-win64.zip` i en hvilken som helst mappe, for eksempel på en minnepinne, og start `radiopyra.exe`. Innstillinger og favoritter blir liggende i mappen `data` ved siden av programmet.

**Linux.** Last ned `.AppImage`-filen, tillat i filens egenskaper at den kjøres som et program, og dobbeltklikk på den. Du trenger et system med glibc 2.35 eller nyere, for eksempel Ubuntu 22.04 eller Linux Mint 21.

**macOS (Apple-prosessorer: M1 og nyere).** Åpne `.dmg`-filen og dra RadioPyra til Programmer-mappen. Ved første oppstart blokkerer macOS programmet fordi det ikke er signert hos Apple: Gå til Systeminnstillinger → Personvern og sikkerhet og klikk på «Åpne likevel».

## Første oppstart

Vinduet «Velkommen til RadioPyra» åpnes på systemets språk og spør om språket, mappen for opptak og hva programmet får laste ned. Hvis RadioSure finnes på datamaskinen, tilbyr programmet seg å overføre favorittene, historikken og innstillingene dine. Deretter laster det ned stasjonsdatabasen, noe som tar et øyeblikk.

## Finne og spille av stasjoner

* Begynn å skrive i feltet øverst: navnet på en stasjon, en sjanger, et land eller et språk. Aksenter har ingen betydning.
* Trakten ved siden av feltet inneholder filtrene: land, sjanger, språk, kodek, bare favoritter, bare mine stasjoner.
* Dobbeltklikk på en stasjon (eller trykk på Enter) for å spille den av. Klikk på en kolonneoverskrift for å sortere listen.
* Merket med kodeken, for eksempel «MP3, 192 kbps», lar deg velge en annen adresse for den samme stasjonen.
* Klikk på spektrumet for å se omslaget til sangen, og klikk igjen for å gå tilbake.
* Pilen øverst til høyre bretter vinduet sammen til bare avspilleren.
* **Høyreklikk** på vinduet for å få hovedmenyen med alle funksjonene, eller på en stasjon i listen for å få menyen til den stasjonen.

Vil du spille av en stasjon som ikke er i databasen, slipper du en `.m3u`-, `.pls`-, `.asx`- eller `.url`-fil på vinduet, eller du kopierer adressen til stasjonen og velger Utklippstavle → «Spill av URL fra utklippstavlen». Med «Legg til ny stasjon» beholder du den for godt.

## Favoritter

Hjertet nederst åpner favorittene dine. Der kan du legge til eller fjerne stasjonen som spilles, endre plasseringen i listen og flytte den til en gruppe. Når du flytter en stasjon opp eller ned, slås den alfabetiske sorteringen av. Slå den på igjen under Innstillinger → Avansert, der du også kan eksportere og importere listen.

## Opptak

Den røde sirkelen starter og stopper et opptak. Som standard lagres lyden akkurat slik stasjonen sender den, delt i filer etter sangtittel og fra starten av sangen som spilles. Under Innstillinger → Opptak kan du velge mappe, hoppe over reklame og gjentakelser eller lagre som MP3.

HLS-stasjoner kan bare tas opp som MP3. Oppdelingen i sanger fungerer når stasjonen sender titler.

Opptakene er til eget bruk. Hva du ellers har lov til å gjøre med dem, avhenger av opphavsretten i landet ditt.

## Tastatur

| Taster | Hva de gjør |
|---|---|
| Ctrl+F | søkefeltet |
| ↑ ↓ PgUp PgDn | flytter deg gjennom listen |
| Enter | spiller av den valgte stasjonen |
| F (i listen) | legger til i favoritter eller fjerner |
| medietaster | spill av/stopp, neste, forrige |

Under Innstillinger → Hurtigtaster kan du også slå på hurtigtaster som virker mens vinduet er skjult: Shift+Alt+P (spill av/stopp), M (slå av lyden), R (ta opp), N og B (neste, forrige), H (vis/skjul vinduet), Num+ og Num− (volum).

## Språk

RadioPyra har 17 språk og velger systemets språk ved første oppstart. Du kan bytte når som helst: Høyreklikk på vinduet og velg Språk. Tekster som ennå mangler på et språk, vises på engelsk.

### Din egen oversettelse

Du kan forbedre en oversettelse eller legge til språket ditt uten å vente på en ny versjon av programmet:

* Velg Språk → «Mappe med oversettelser…». Da åpnes en mappe med filen `template.po`, som inneholder alle tekstene.
* Kopier filen og gi kopien navn etter språkkoden, for eksempel `es.po`, `uk.po` eller `pt_BR.po`.
* Åpne kopien i gratisprogrammet [Poedit](https://poedit.net), oversett den og lagre. Hver tekst har med seg den engelske versjonen. La det som står i krøllparenteser, for eksempel `{name}`, stå uendret.
* Velg oppføringen med filens navn i menyen Språk, for eksempel «Español - es.po». Når du har rettet mer, lagrer du filen og velger den på nytt.

Merket «(!)» ved siden av et navn betyr at det er en feil i filen. Velg oppføringen for å se hva som er galt, og på hvilken linje. Språket i programmet endres ikke. RadioPyra leser bare tekster fra filen: Det kjører aldri noe fra den og godtar ikke adresser som ikke er i originalen.

Vi tar gjerne en ferdig oversettelse inn i programmet: Send filen i [en sak på GitHub](https://github.com/external-user-84/radiopyra/issues).

## Oppdateringer

Stasjonsdatabasen oppdaterer seg selv. Når det har kommet en ny versjon av programmet, sier RadioPyra fra. I Windows ordner «Oppdater nå» resten hvis kopien er satt opp av installasjonsprogrammet. Ellers leder vinduet til nedlastingssiden. Du beholder favorittene og innstillingene. Begge kontrollene kan slås av under Innstillinger → Generelt.

## Når noe ikke virker

* **En stasjon spilles ikke.** Prøv en annen adresse under kodekmerket. Noen stasjoner sender bare i sitt eget land.
* **Ingenting spilles, og det er ingen stasjonsdatabase.** Kontroller internettforbindelsen og deretter Innstillinger → Nettverk (proxy).
* **Ingen lyd selv om spektrumet beveger seg.** Kontroller om lyden er slått av, og hvilken enhet som er valgt under Innstillinger → Lyd.
* **Linux: Menyer kuttes av vinduskanten.** Det skjer i en Wayland-økt. I en X11-økt åpnes menyene utenfor vinduet.

Programmet logger feil i `radiopyra.log` i datamappen. Innstillinger → Info viser hvor den er. Programmet sender aldri filen til noen.

| System | Datamappe |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Favoritter, historikk og innstillinger ligger i filen `piwnica.pyra`. Vil du flytte dem til en annen datamaskin, avslutter du RadioPyra og kopierer filen.

## Personvern

RadioPyra samler ikke inn statistikk og forteller ingen hva du hører på. Programmet kobler seg til stasjonen du spiller, til radiopyra.com (stasjonsdatabasen og nytt om nye versjoner), til GitHub (installasjonsprogrammet for en ny versjon når du klikker på «Oppdater nå», og nytt om den når radiopyra.com ikke svarer) og, hvis du tillater det, til MusicBrainz og Cover Art Archive for å hente omslag og til stasjonenes egne nettsider for å hente logoene deres.
