# Policy för kodsignering

Filerna är inte signerade ännu: den här policyn gäller så snart SignPath Foundation
har godkänt projektet.

Kostnadsfri kodsignering tillhandahålls av [SignPath.io](https://about.signpath.io/),
certifikat från [SignPath Foundation](https://signpath.org/).

## Vad som signeras

* Windowsprogrammet `radiopyra.exe` och installationsprogrammet för Windows
  `RadioPyra-<version>-setup.exe`, som publiceras på projektets sida med utgåvor.
* Bara filer som har byggts av projektets arbetsflöde i GitHub Actions
  (`.github/workflows/release.yml`) från den öppna källkoden i det här
  kodförrådet skickas för signering. FFmpeg byggs från källkoden i samma arbetsflöde
  och är en del av `radiopyra.exe`. Även avinstallationsprogrammet inuti
  installationsprogrammet signeras.

## Team och roller

* Utvecklare med skrivrättigheter och kodgranskare: [Jakub Górny och bidragsgivare](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Godkännare (godkänner varje begäran om signering i SignPath): Jakub Górny
  ([external-user-84](https://github.com/external-user-84)).

Alla i teamet använder multifaktorautentisering för GitHub och SignPath.

## Integritetspolicy

Det här programmet överför ingen information till andra nätverksanslutna system
om inte användaren, eller den som installerar eller sköter programmet,
uttryckligen begär det. Mer bestämt gäller att RadioPyra:

* ansluter till den radiostation som användaren väljer att spela;
* laddar ner stationsdatabasen och söker efter programuppdateringar på
  `radiopyra.com`, eller på GitHub när radiopyra.com inte svarar (båda
  kan stängas av i inställningarna); en programuppdatering laddas ner från GitHub
  Releases och installeras först när användaren har klickat på ”Uppdatera nu”;
* söker hos MusicBrainz och Cover Art Archive efter omslaget till låten
  som spelas (och skickar dit låttiteln som stationen sänder) så att det
  kan visas i omslagsvyn och systemets mediepanel; detta kan stängas av i
  inställningarna;
* laddar ner en stations logotyp från adressen i stationsdatabasen
  när användaren öppnar detaljerna om stationen (samma inställning som för omslag);
* skickar ingen telemetri, ingen statistik, inga installations-id:n och inga uppgifter
  om vad någon lyssnar på, och rapporterar ingenting till Radio-Browser.

User-Agent-fältet som skickas med varje begäran innehåller bara programmets namn,
version och projektets adress.
