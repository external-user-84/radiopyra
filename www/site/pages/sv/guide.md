# RadioPyra – handbok

## Installation

**Windows 10 och 11.** Kör `RadioPyra-<version>-setup.exe`. Du behöver inga administratörsrättigheter, om du inte väljer att installera för alla användare. Så länge programmet saknar utgivarsignatur kan Windows visa ett blått fönster med texten ”Windows skyddade datorn”: välj ”Mer information” och sedan ”Kör ändå”.

Portabel version: packa upp `RadioPyra-<version>-portable-win64.zip` i valfri mapp, till exempel på ett USB-minne, och starta `radiopyra.exe`. Inställningar och favoriter ligger kvar i mappen `data` bredvid programmet.

**Linux.** Ladda ner `.AppImage`-filen, tillåt i filens egenskaper att den körs som ett program och dubbelklicka på den. Det krävs ett system med glibc 2.35 eller senare, till exempel Ubuntu 22.04 eller Linux Mint 21.

**macOS (Apple-processorer: M1 och senare).** Öppna `.dmg`-filen och dra RadioPyra till mappen Program. Vid första starten blockerar macOS programmet eftersom det inte är signerat hos Apple: gå till Systeminställningar → Integritet och säkerhet och klicka på ”Öppna ändå”.

## Första starten

Fönstret ”Välkommen till RadioPyra” öppnas på systemets språk och frågar efter språket, mappen för inspelningar och vad programmet får ladda ner. Om RadioSure finns på datorn erbjuder sig programmet att flytta över dina favoriter, din historik och dina inställningar. Sedan laddar det ner stationsdatabasen, vilket tar en liten stund.

## Hitta och spela stationer

* Börja skriva i rutan högst upp: en stations namn, en genre, ett land eller ett språk. Accenter spelar ingen roll.
* Tratten bredvid rutan innehåller filtren: land, genre, språk, kodek, bara favoriter, bara mina stationer.
* Dubbelklicka på en station (eller tryck på Enter) för att spela den. Klicka på en kolumnrubrik för att sortera listan.
* Med märket som visar kodeken, till exempel ”MP3, 192 kbps”, kan du välja en annan adress till samma station.
* Klicka på spektrumet för att se låtens omslag, och klicka igen för att gå tillbaka.
* Pilen i det övre högra hörnet fäller ihop fönstret till bara spelaren.
* **Högerklicka** på fönstret för huvudmenyn med alla funktioner, eller på en station i listan för den stationens meny.

Vill du spela en station som inte finns i databasen släpper du en `.m3u`-, `.pls`-, `.asx`- eller `.url`-fil på fönstret, eller kopierar stationens adress och väljer Urklipp → ”Spela URL från Urklipp”. Med ”Lägg till ny station” behåller du den för gott.

## Favoriter

Hjärtat längst ner öppnar dina favoriter. Där kan du lägga till eller ta bort stationen som spelas, ändra dess plats i listan och flytta den till en grupp. När du flyttar en station upp eller ner stängs den alfabetiska sorteringen av. Slå på den igen i Inställningar → Avancerat, där du också kan exportera och importera listan.

## Inspelning

Den röda cirkeln startar och stoppar en inspelning. Som standard sparas ljudet precis som stationen sänder det, uppdelat i filer efter låttitel och från början av den aktuella låten. I Inställningar → Inspelning kan du välja mapp, hoppa över reklam och upprepningar eller spara som MP3.

HLS-stationer kan bara spelas in som MP3. Uppdelningen i låtar fungerar när stationen sänder titlar.

Inspelningarna är för eget bruk. Vad du får göra med dem i övrigt beror på upphovsrätten i ditt land.

## Tangentbord

| Tangenter | Vad de gör |
|---|---|
| Ctrl+F | sökrutan |
| ↑ ↓ PgUp PgDn | flyttar dig genom listan |
| Enter | spelar den valda stationen |
| F (i listan) | lägger till i favoriter eller tar bort |
| medietangenter | spela/stoppa, nästa, föregående |

I Inställningar → Kortkommandon kan du också slå på kortkommandon som fungerar när fönstret är dolt: Shift+Alt+P (spela/stoppa), M (stäng av ljudet), R (spela in), N och B (nästa, föregående), H (visa/dölj fönstret), Num+ och Num− (volym).

## Språk

RadioPyra har 17 språk och väljer systemets språk vid första starten. Du kan byta när som helst: högerklicka på fönstret och välj Språk. Texter som ännu saknas på ett språk visas på engelska.

### Din egen översättning

Du kan förbättra en översättning eller lägga till ditt språk utan att vänta på en ny version av programmet:

* Välj Språk → ”Mapp med översättningar…”. Då öppnas en mapp med filen `template.po`, som innehåller alla texter.
* Kopiera filen och ge kopian namn efter språkets kod, till exempel `es.po`, `uk.po` eller `pt_BR.po`.
* Öppna kopian i gratisprogrammet [Poedit](https://poedit.net), översätt den och spara. Varje text har den engelska versionen med sig. Lämna det som står inom klammerparenteser, till exempel `{name}`, oförändrat.
* Välj posten med filens namn i menyn Språk, till exempel ”Español - es.po”. När du har rättat mer sparar du filen och väljer den igen.

Märket ”(!)” bredvid ett namn betyder att det finns ett fel i filen. Välj posten för att se vad som är fel och på vilken rad. Programmets språk ändras inte. RadioPyra läser bara texter från filen: det kör aldrig något från den och godtar inga adresser som inte finns i originalet.

Vi tar gärna med en färdig översättning i programmet: skicka filen i [ett ärende på GitHub](https://github.com/external-user-84/radiopyra/issues).

## Uppdateringar

Stationsdatabasen uppdaterar sig själv. När det har kommit en ny version av programmet säger RadioPyra till. I Windows sköter ”Uppdatera nu” resten, om kopian har installerats med installationsprogrammet. Annars leder fönstret till nedladdningssidan. Favoriter och inställningar finns kvar. Båda kontrollerna kan stängas av i Inställningar → Allmänt.

## När något inte fungerar

* **En station spelas inte.** Prova en annan adress under märket med kodeken. En del stationer sänder bara i sitt eget land.
* **Inget spelas och det finns ingen stationsdatabas.** Kontrollera internetanslutningen och sedan Inställningar → Nätverk (proxy).
* **Inget ljud trots att spektrumet rör sig.** Kontrollera om ljudet är avstängt och vilken enhet som är vald i Inställningar → Ljud.
* **Linux: menyer klipps av vid fönstrets kant.** Det händer i en Wayland-session. I en X11-session öppnas menyerna utanför fönstret.

Programmet loggar fel i `radiopyra.log` i datamappen. Inställningar → Info visar var den ligger. Programmet skickar aldrig filen till någon.

| System | Datamapp |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Favoriter, historik och inställningar ligger i filen `piwnica.pyra`. Vill du flytta dem till en annan dator avslutar du RadioPyra och kopierar filen.

## Integritet

RadioPyra samlar inte in någon statistik och berättar inte för någon vad du lyssnar på. Programmet ansluter till stationen du spelar, till radiopyra.com (stationsdatabasen och nytt om nya versioner), till GitHub (installationsprogrammet för en ny version när du klickar på ”Uppdatera nu”, och nytt om den när radiopyra.com inte svarar) och, om du tillåter det, till MusicBrainz och Cover Art Archive för att hämta omslag och till stationernas egna webbplatser för att hämta deras logotyper.
