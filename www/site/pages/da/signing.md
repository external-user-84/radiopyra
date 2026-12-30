# Politik for kodesignering

Filerne er ikke signeret endnu: Denne politik gælder, så snart SignPath Foundation
har godkendt projektet.

Gratis kodesignering leveres af [SignPath.io](https://about.signpath.io/),
certifikat fra [SignPath Foundation](https://signpath.org/).

## Hvad der signeres

* Windows-programmet `radiopyra.exe` og installationsprogrammet til Windows
  `RadioPyra-<version>-setup.exe`, som offentliggøres på projektets side med udgivelser.
* Kun filer, som projektets GitHub Actions-workflow
  (`.github/workflows/release.yml`) har bygget ud fra den offentlige kildekode i dette
  repository, sendes til signering. FFmpeg bygges fra kildekoden i samme workflow og
  er en del af `radiopyra.exe`. Afinstallationsprogrammet inde i
  installationsprogrammet signeres også.

## Team og roller

* Committers og reviewers: [Jakub Górny og bidragydere](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Godkendere (godkender hver anmodning om signering i SignPath): Jakub Górny
  ([external-user-84](https://github.com/external-user-84)).

Alle medlemmer af teamet bruger multifaktorgodkendelse til GitHub og SignPath.

## Privatlivspolitik

Dette program overfører ingen oplysninger til andre netværksforbundne systemer,
medmindre brugeren eller den person, der installerer eller betjener
det, udtrykkeligt beder om det. Helt konkret gælder, at RadioPyra:

* opretter forbindelse til den radiostation, som brugeren vælger at afspille;
* henter stationsdatabasen og søger efter opdateringer af programmet på
  `radiopyra.com`, eller på GitHub, når radiopyra.com ikke svarer (begge
  dele kan slås fra i indstillingerne); en opdatering af programmet hentes fra GitHub
  Releases og installeres først, når brugeren har klikket på ”Opdater nu”;
* slår coveret til den sang, der spiller, op hos MusicBrainz og
  Cover Art Archive (og sender dem den sangtitel, som stationen udsender),
  så det kan vises i covervisningen og systemets mediepanel; det kan slås
  fra i indstillingerne;
* henter en stations logo fra adressen i stationsdatabasen,
  når brugeren åbner stationens detaljer (samme indstilling som for covere);
* sender ingen telemetri, statistik, installations-id'er eller oplysninger
  om, hvad der lyttes til, og melder ikke noget tilbage til Radio-Browser.

Den User-Agent, der sendes med hver forespørgsel, indeholder kun programmets navn,
version og projektets adresse.
