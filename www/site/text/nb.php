<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - lett nettradio for Windows, Linux og macOS',
    'description' => 'Gratis avspiller for nettradio: over 60 000 stasjoner, søk mens du skriver, opptak, ingen reklame og ingen sporing. Etterfølgeren til RadioSure.',
    'skip' => 'Gå til innholdet',
    'up' => 'Til toppen',
    'menu' => 'Meny',
    'nav' => ['stacje' => 'Stasjoner', 'funkcje' => 'Funksjoner', 'prywatnosc' => 'Personvern', 'pytania' => 'Spørsmål'],
    'nav_label' => 'Hovedmeny',
    'guide' => 'Veiledning',
    'get' => 'Last ned',
    'language' => 'Språk',
    'hint' => ['text' => 'RadioPyra snakker norsk også.', 'link' => 'Gå til den norske siden'],
    'theme' => 'Mørkt tema',
    'motion' => 'Stopp animasjoner',

    'hero' => [
        'head' => ['Radio fra hele verden', 'i et lite vindu'],
        'text' => 'Skriv et navn, en sjanger eller en by. Dobbeltklikk, så spiller stasjonen. Over 60 000 nettradiostasjoner i ett lett og gratis program.',
        'button' => ['windows' => 'Last ned for Windows', 'linux' => 'Last ned for Linux', 'macos' => 'Last ned for macOS', '' => 'Se alle versjonene'],
        'source' => 'Kildekode',
        'note' => 'Versjon %s, %s MB. Uten konto, reklame og sporing.',
        'note_plain' => 'For Windows, Linux og macOS. Uten konto, reklame og sporing.',
        'window' => 'Vinduet til RadioPyra: et søkefelt med teksten «somafm», listen over stasjoner som ble funnet, et lydspektrum og avspillingsknapper.',
        'poke' => 'Kil pyraen',
        'card' => 'Gratis radiospiller med åpen kildekode for Windows, Linux og macOS',
    ],

    'stations' => [
        'head' => 'Er stasjonen din her?',
        'text' => 'Dette er den samme listen som programmet bruker: %s stasjoner fra %s land, satt sammen på nytt %s kl. %s polsk tid.',
        'today' => 'i dag',
        'earlier' => '%s',
        'label' => 'Navn, sjanger, by eller land',
        'search' => 'Søk',
        'try' => 'For eksempel:',
        'examples' => ['Oslo', 'jazz', 'reggae Jamaica', 'SomaFM', 'Island'],
        'random' => 'Velg en for meg',
        'popular' => 'Populært akkurat nå',
        'found' => 'Funnet: %s',
        'none' => 'Noe sånt har vi ikke. Prøv med færre eller kortere ord.',
        'offline' => 'Stasjonslisten er utenfor rekkevidde for øyeblikket. Prøv igjen om noen minutter.',
        'play' => 'Spill av: %s',
        'only_app' => 'spilles i programmet',
        'rate' => '%s kbit/s',
        'note' => 'Nettleseren din kobler seg rett til stasjonen. Noen stasjoner sender på måter som bare programmet takler.',
    ],

    'player' => [
        'label' => 'Avspiller',
        'stop' => 'Stopp',
        'volume' => 'Volum',
        'loading' => 'Kobler til',
        'playing' => 'Spiller',
        'failed' => 'Nettleseren klarer ikke å spille denne stasjonen. Programmet klarer det kanskje.',
        'drawing' => 'Velger en stasjon',
    ],

    'features' => [
        'head' => 'Et lite vindu som kan mye',
        'compact' => ['Brettes sammen til en stripe', 'Pilen i hjørnet skjuler listen, så bare avspilleren er igjen. Den kan ligge øverst mens du gjør noe annet.', 'Vinduet brettet sammen til bare avspilleren, mens en stasjon tas opp.'],
        'recording' => ['Tar opp det som spilles', 'Akkurat slik stasjonen sender det, eller til MP3 med opplysninger om sangen. Opptaket deles i sanger og begynner fra starten av den som spilles nå. Korte jingler og sanger du allerede har, hoppes over.', 'Innstillinger for opptak: mappe, filnavn, oppdeling i sanger, lagring som MP3.'],
        'equalizer' => ['En equalizer til høyttalerne dine', 'Fem glidebrytere, ferdige innstillinger og plass til dine egne. Og en myk overgang fra den ene stasjonen til den neste.', 'Equalizer-vinduet med fem glidebrytere.'],
        'themes' => ['Lyst eller mørkt', 'Temaet kan følge systemet. Dra i glidebryteren og sammenlign.', 'Hvor mye av vinduet som vises i mørkt tema', 'Det samme RadioPyra-vinduet i lyst og mørkt tema.'],
        'more' => 'Det er ikke alt',
        'list' => [
            ['Favoritter i grupper', 'I din egen rekkefølge, med eksport og import.'],
            ['Sanghistorikk', 'Hva var den sangen i går kveld? Skriv en bit av tittelen.'],
            ['Albumomslag', 'I programvinduet og i systemets mediepanel.'],
            ['Taster', 'Medietaster, og hurtigtaster som virker mens vinduet er skjult.'],
            ['Innsovningstimer', 'Du sovner til radioen, og den blir stille av seg selv.'],
            ['Dine egne stasjoner', 'En adresse fra utklippstavlen, eller en M3U-, PLS-, ASX- eller URL-fil som du slipper på vinduet.'],
            ['Nettverket på jobben', 'Systemets proxy eller din egen: HTTP og SOCKS5, også med passord.'],
            ['På en minnepinne', 'Den portable versjonen har med seg innstillingene og favorittene dine.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Savner du RadioSure?',
        'text' => 'Da vil du føle deg hjemme her. RadioPyra har det samme lille, klassiske vinduet, og første gang du starter det, tar det med seg favorittene, historikken og innstillingene dine. Det er et uavhengig prosjekt, skrevet helt fra bunnen av.',
    ],

    'light' => [
        'head' => 'Lett til å være en potet',
        'big' => ['17 MB', 'eget minne er alt den bruker mens den spiller'],
        'rest' => [
            ['10 MB', 'er størrelsen på installasjonsprogrammet for Windows'],
            ['0,2 s', 'går det fra klikket til vinduet er på skjermen'],
            ['2 %', 'av én prosessorkjerne er nok i bakgrunnen'],
        ],
        'note' => 'Målt i Windows 11. Dette er et lite program skrevet i Rust, ikke en nettside utkledd som program.',
    ],

    'privacy' => [
        'head' => 'Ingen får vite hva du hører på',
        'text' => 'Det finnes ingen konto, ingen statistikk og ingen ID. Her er alle stedene programmet kobler seg til:',
        'columns' => ['Hvor', 'Hvorfor', 'Kan det slås av?'],
        'rows' => [
            ['Stasjonen du hører på', 'Uten den ble det ingen radio.', 'Bare trykk på stopp'],
            ['radiopyra.com', 'En fersk stasjonsliste og nytt om nye versjoner.', 'Ja'],
            ['GitHub', 'Den nye versjonen, når du klikker på «Oppdater nå».', 'Ja'],
            ['MusicBrainz og Cover Art Archive', 'Omslaget til sangen som spilles nå.', 'Ja'],
            ['Stasjonens egen nettside', 'Logoen, når du åpner detaljene om stasjonen.', 'Ja'],
        ],
        'more' => 'Hele personvernerklæringen, også for dette nettstedet',
    ],

    'story' => [
        'head' => 'Hvorfor en potet?',
        'text' => [
            '<i lang="pl">Pyra</i> er det folk i og rundt Poznań i Polen kaller en potet. Enkel, hjemmekoselig og god til alt, akkurat slik en radiospiller bør være.',
            'Resten ga seg selv. Stasjonslisten er nypoteter: Vi graver dem opp hver natt klokken 4.17 og pakker dem i filen <code>fresh.pyra</code>. Favorittene og historikken din ligger i kjelleren, <code>piwnica.pyra</code>, slik poteter gjør om vinteren.',
            'Klikk på den. I vinduet «Om RadioPyra» gjør den det samme, og danser til bassen.',
        ],
    ],

    'download' => [
        'title' => 'Last ned',
        'description' => 'Last ned RadioPyra for Windows 10 og 11, Linux og macOS. Gratis program med åpen kildekode, filene kommer rett fra GitHub.',
        'head' => 'Last ned RadioPyra',
        'text' => 'Versjon %s fra %s. Filene ligger på GitHub og bygges der for åpen scene, rett fra kildekoden.',
        'beta' => 'Dette er en betaversjon: Alt virker, og vi samler inn tilbakemeldinger før 1.0.',
        'soon' => 'Du finner filene på siden med utgivelser på GitHub.',
        'files' => [
            'windows' => ['Windows 10 og 11', 'Installasjonsprogram. Krever ikke administratorrettigheter.'],
            'portable' => ['Windows uten installasjon', 'Pakk den ut, gjerne på en minnepinne, og start radiopyra.exe.'],
            'linux' => ['Linux, 64-biters', 'AppImage. Tillat i filens egenskaper at den kjøres som et program. Ubuntu 22.04, Mint 21, Debian 12 og nyere.'],
            'macos' => ['macOS', 'Apple-prosessorer, M1 og nyere. Dra programmet til Programmer-mappen.'],
        ],
        'yours' => 'Ditt system',
        'verb' => 'Last ned',
        'size' => '%s MB',
        'scan' => '%d av %d antivirusprogrammer slår alarm',
        'scan_clean' => 'ingen av %2$d antivirusprogrammer slår alarm',
        'all' => 'Alle utgivelser og endringer',
        'warn' => [
            'head' => 'Windows eller macOS advarer deg ved første oppstart',
            'text' => [
                'Filene har ikke noen utgiversignatur ennå, og da spør systemet om du er sikker. I Windows klikker du på «Mer informasjon» og deretter på «Kjør likevel». På en Mac åpner du Systeminnstillinger, Personvern og sikkerhet, og klikker på «Åpne likevel».',
                'Vi søker om signering hos SignPath Foundation, som signerer prosjekter med åpen kildekode gratis.',
            ],
            'link' => 'Retningslinjer for kodesignering',
        ],
        'sums' => ['head' => 'SHA-256-kontrollsummer', 'text' => 'For dem som sjekker at filen kom frem hel og urørt.'],
    ],

    'faq' => [
        'head' => 'Spørsmål og svar',
        'list' => [
            ['Hva koster det?', 'Ingenting. RadioPyra er fri programvare under GNU GPL 3 eller nyere. Det er ingen reklame, ingen betalingsversjon og ingen innsamling av data.'],
            ['Hvor kommer stasjonene fra? Min mangler.', 'Fra <a href="https://www.radio-browser.info">Radio-Browser.info</a>, en åpen katalog som lages av lytterne. Legg til stasjonen din der, så er den med i RadioPyra neste natt. I programmet kan du også legge til en hvilken som helst adresse bare for deg selv.'],
            ['Er disse filene trygge?', 'Det kan alle sjekke. GitHub bygger filene rett fra den offentlige koden, og kontrollsummene står <a href="#pobierz">under listen over filer</a>. De har ingen utgiversignatur ennå, så noen antivirusprogrammer kan advare mot dem. Nye filer uten signatur blir av og til merket litt for ivrig: Antivirusprogrammet vurderer dem automatisk, uten å ha gjenkjent noe kjent virus. Hvis installasjonsprogrammet gjør deg urolig, tar du versjonen uten installasjon. Det er det samme programmet.'],
            ['Er dette RadioSure?', 'Nei. RadioSure utvikles ikke lenger, og RadioPyra er et eget program skrevet fra bunnen av. Det ser kjent ut og kan ta med seg favorittene, historikken og innstillingene dine.'],
            ['Snakker programmet mitt språk?', 'Godt mulig, for det kan 17 språk. Ved første oppstart følger det språket i systemet ditt, og du kan når som helst bytte i menyen. Alle kan legge til et språk eller rette en oversettelse: <a href="{repo}/blob/main/CONTRIBUTING.md#translations">Slik gjør du det</a>.'],
            ['Hvor mye data bruker radioen?', 'En stasjon på 128 kbit/s bruker ca. 58 MB i timen. Stasjonslisten er på ca. 9 MB og lastes ned høyst én gang om dagen.'],
            ['Har jeg lov til å ta opp radio?', 'Opptakene er til eget bruk. Nøyaktig hva som er tillatt, avhenger av opphavsretten i landet ditt.'],
            ['Kommer det en versjon for mobil?', 'Ikke foreløpig. RadioPyra er et program for datamaskiner og holder seg til det.'],
            ['Noe virker ikke. Hvor melder jeg fra?', '<a href="{repo}/issues/new/choose">Opprett en sak på GitHub</a>, eller skriv en e-post: {mail}. Ofte hjelper det også å se i veiledningens <a href="{guide#when-something-does-not-work}">kapittel om problemer</a>.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Veiledning', 'description' => 'Veiledning for RadioPyra: installasjon, søk og avspilling, favoritter, opptak, hurtigtaster og hjelp når noe ikke virker.'],
        'changelog' => ['title' => 'Nyheter', 'description' => 'Hva som er endret i hver versjon av RadioPyra.'],
        'privacy' => ['title' => 'Personvern', 'description' => 'Hva programmet RadioPyra kobler seg til, og hva radiopyra.com lagrer. Kort sagt: ingen statistikk, informasjonskapsler eller kontoer.'],
        'signing' => ['title' => 'Retningslinjer for kodesignering', 'description' => 'Slik signeres filene til RadioPyra: hva som signeres, hvem som godkjenner det, og hvordan filene bygges.'],
        'contents' => 'På denne siden',
        'only_english' => 'Denne teksten finnes bare på engelsk.',
    ],

    'missing' => [
        403 => ['title' => 'Ingen adgang her', 'text' => 'Dette er bakrommet på serveren vår, og det er stengt for gjester. Her er det derimot åpent:'],
        404 => ['title' => 'Siden finnes ikke', 'text' => 'Det er bare skurring på denne frekvensen. Kanskje du leter etter en av disse:'],
        'code' => 'Feil %d',
        'home' => 'Forside',
        'scale' => [200 => 'klart signal', 403 => 'bakrom', 404 => 'skurring', 500 => 'driftsstans'],
    ],

    'footer' => [
        'text' => 'Fri programvare, GNU GPL 3 eller nyere. Copyright © 2026 Jakub Górny og bidragsytere.',
        'cookies' => 'Dette nettstedet bruker ingen informasjonskapsler og teller ingenting.',
        'thanks' => 'Stasjonsliste: Radio-Browser.info. Skrifttyper: Radio Canada, laget for radio.',
        'issues' => 'Meld fra om en feil',
        'mail' => 'Skriv til oss:',
        'label' => 'Bunntekst',
    ],
];
