# Retningslinjer for kodesignering

Filene er ikke signert ennå: Disse retningslinjene gjelder så snart SignPath Foundation
har godtatt prosjektet.

Gratis kodesignering leveres av [SignPath.io](https://about.signpath.io/),
sertifikat fra [SignPath Foundation](https://signpath.org/).

## Hva som signeres

* Windows-programmet `radiopyra.exe` og installasjonsprogrammet for Windows
  `RadioPyra-<versjon>-setup.exe`, som publiseres på prosjektets side med utgivelser.
* Bare filer som prosjektets GitHub Actions-arbeidsflyt
  (`.github/workflows/release.yml`) har bygget fra den offentlige kildekoden i dette
  kodelageret, sendes til signering. FFmpeg bygges fra kildekoden i den samme
  arbeidsflyten og er en del av `radiopyra.exe`. Avinstallasjonsprogrammet inne i
  installasjonsprogrammet signeres også.

## Team og roller

* Bidragsytere med skrivetilgang og kodegranskere: [Jakub Górny og bidragsytere](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Godkjennere (godkjenner hver signeringsforespørsel i SignPath): Jakub Górny
  ([external-user-84](https://github.com/external-user-84)).

Alle i teamet bruker flerfaktorautentisering for GitHub og SignPath.

## Personvernerklæring

Dette programmet overfører ingen opplysninger til andre nettverkstilkoblede systemer,
med mindre brukeren eller den som installerer eller betjener det,
uttrykkelig ber om det. Nærmere bestemt gjelder at RadioPyra:

* kobler seg til radiostasjonen som brukeren velger å spille av;
* laster ned stasjonsdatabasen og ser etter programoppdateringer på
  `radiopyra.com`, eller på GitHub når radiopyra.com ikke svarer (begge
  deler kan slås av i innstillingene); en programoppdatering lastes ned fra GitHub
  Releases og installeres først etter at brukeren har klikket på «Oppdater nå»;
* slår opp omslaget til sangen som spilles, hos MusicBrainz og
  Cover Art Archive (og sender dem sangtittelen som stasjonen sender ut),
  slik at det kan vises i omslagsvisningen og systemets mediepanel; dette
  kan slås av i innstillingene;
* laster ned logoen til en stasjon fra adressen i stasjonsdatabasen
  når brukeren åpner detaljene om stasjonen (samme innstilling som for omslag);
* sender ingen telemetri, statistikk, installasjons-ID-er eller opplysninger
  om hva som blir lyttet til, og rapporterer ingenting til Radio-Browser.

User-Agent-feltet som sendes med hver forespørsel, inneholder bare programmets navn,
versjon og adressen til prosjektet.
