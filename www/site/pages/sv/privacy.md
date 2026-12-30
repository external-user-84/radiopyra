# Integritet

Kort sagt: varken programmet eller den här webbplatsen samlar in statistik, ber om ett konto eller använder kakor.

## Programmet RadioPyra

Programmet skickar ingen telemetri, inga id:n och ingenting om vad du lyssnar på. Det här är de enda ställen som det ansluter till:

| Vart | När | Så stänger du av det |
|---|---|---|
| Radiostationen | medan du spelar eller spelar in den | stoppa uppspelningen |
| radiopyra.com | en gång om dagen för att hämta stationslistan och nytt om en ny version | Inställningar → Allmänt |
| GitHub | när du klickar på ”Uppdatera nu” och när radiopyra.com inte svarar | Inställningar → Allmänt |
| MusicBrainz och Cover Art Archive | för att hitta omslaget till en låt; titeln som stationen sänder skickas med | Inställningar → Allmänt |
| Stationens egen webbplats | för att hämta dess logotyp när du öppnar detaljerna om stationen | Inställningar → Allmänt |

Varje server som du ansluter till ser din IP-adress, precis som när du surfar på webben. Programmet presenterar sig med namn, version och projektets adress, utan uppgifter om dig.

Dina favoriter, din historik och dina inställningar stannar på din dator, i filen `piwnica.pyra`.

## Webbplatsen radiopyra.com

* Här finns inga kakor, ingen statistik, ingen reklam och inga skript från andra servrar.
* Om du byter tema eller stoppar animationerna kommer din webbläsare ihåg det hos dig. Webbplatsen får inte veta det.
* Det du skriver i stationssökningen skickas till vår server så att den kan visa träffar. Vi sparar det inte separat.
* När du spelar en station på webbplatsen ansluter din webbläsare direkt till stationens server.
* Du laddar ner programmet från GitHub, där [GitHubs integritetspolicy](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement) gäller.

Precis som andra servrar sparar vår en logg: IP-adress, tid, sidans adress och webbläsarens namn. Den ligger hos webbhotellet Hostido och används bara för säkerhet och för att rätta fel. Det gäller även när programmet laddar ner stationslistan.

## Kontakt

Skicka frågor om integritet till {mail} eller ställ dem öppet i [ett ärende på GitHub](https://github.com/external-user-84/radiopyra/issues/new/choose). Rapportera säkerhetsproblem privat, på det sätt som [säkerhetssidan](https://github.com/external-user-84/radiopyra/blob/main/SECURITY.md) beskriver.
