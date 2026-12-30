<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - let internetradio til Windows, Linux og macOS',
    'description' => 'Gratis afspiller til internetradio: over 60.000 stationer, søgning, mens du skriver, optagelse, ingen reklamer og ingen sporing. Afløseren for RadioSure.',
    'skip' => 'Gå til indholdet',
    'up' => 'Til toppen',
    'menu' => 'Menu',
    'nav' => ['stacje' => 'Stationer', 'funkcje' => 'Funktioner', 'prywatnosc' => 'Privatliv', 'pytania' => 'Spørgsmål'],
    'nav_label' => 'Hovedmenu',
    'guide' => 'Vejledning',
    'get' => 'Hent',
    'language' => 'Sprog',
    'hint' => ['text' => 'RadioPyra taler også dansk.', 'link' => 'Gå til den danske side'],
    'theme' => 'Mørkt tema',
    'motion' => 'Stop animationer',

    'hero' => [
        'head' => ['Radio fra hele verden', 'i et lille vindue'],
        'text' => 'Skriv et navn, en genre eller en by. Dobbeltklik, og så spiller stationen. Over 60.000 internetradiostationer i ét let og gratis program.',
        'button' => ['windows' => 'Hent til Windows', 'linux' => 'Hent til Linux', 'macos' => 'Hent til macOS', '' => 'Se alle versioner'],
        'source' => 'Kildekode',
        'note' => 'Version %s, %s MB. Uden konto, reklamer og sporing.',
        'note_plain' => 'Til Windows, Linux og macOS. Uden konto, reklamer og sporing.',
        'window' => 'RadioPyras vindue: et søgefelt med teksten ”somafm”, listen over fundne stationer, et lydspektrum og knapper til afspilning.',
        'poke' => 'Kild pyraen',
        'card' => 'Gratis radioafspiller med åben kildekode til Windows, Linux og macOS',
    ],

    'stations' => [
        'head' => 'Er din station med?',
        'text' => 'Det er den samme liste, som programmet bruger: %s stationer fra %s lande, samlet på ny %s kl. %s polsk tid.',
        'today' => 'i dag',
        'earlier' => 'den %s',
        'label' => 'Navn, genre, by eller land',
        'search' => 'Søg',
        'try' => 'For eksempel:',
        'examples' => ['København', 'jazz', 'reggae Jamaica', 'SomaFM', 'Færøerne'],
        'random' => 'Vælg en for mig',
        'popular' => 'Populært lige nu',
        'found' => 'Fundet: %s',
        'none' => 'Sådan en har vi ikke. Prøv med færre eller kortere ord.',
        'offline' => 'Listen over stationer er lige gået i sort. Prøv igen om et par minutter.',
        'play' => 'Afspil: %s',
        'only_app' => 'spiller i programmet',
        'rate' => '%s kbit/s',
        'note' => 'Din browser forbinder direkte til stationen. Nogle stationer sender på måder, som kun programmet kan klare.',
    ],

    'player' => [
        'label' => 'Afspiller',
        'stop' => 'Stop',
        'volume' => 'Lydstyrke',
        'loading' => 'Forbinder',
        'playing' => 'Spiller',
        'failed' => 'Browseren kan ikke afspille denne station. Det kan programmet måske.',
        'drawing' => 'Vælger en station',
    ],

    'features' => [
        'head' => 'Et lille vindue, der kan en hel del',
        'compact' => ['Folder sig sammen til en stribe', 'Pilen i hjørnet skjuler listen, så kun afspilleren er tilbage. Den kan ligge øverst, mens du laver noget andet.', 'Vinduet foldet sammen til selve afspilleren, mens en station optages.'],
        'recording' => ['Optager det, der spiller', 'Præcis som stationen sender det, eller til MP3 med oplysninger om sangen. Optagelsen deles op i sange og begynder ved starten af den, der spiller nu. Korte jingler og sange, du allerede har, springes over.', 'Indstillinger for optagelse: mappe, filnavn, opdeling i sange, lagring som MP3.'],
        'equalizer' => ['En equalizer til dine højttalere', 'Fem skydere, færdige indstillinger og plads til dine egne. Og en blød overgang fra den ene station til den næste.', 'Equalizerens vindue med fem skydere.'],
        'themes' => ['Lyst eller mørkt', 'Temaet kan følge systemet. Flyt skyderen, og sammenlign.', 'Hvor meget af vinduet der vises i mørkt tema', 'Det samme RadioPyra-vindue i lyst og mørkt tema.'],
        'more' => 'Der er mere endnu',
        'list' => [
            ['Favoritter i grupper', 'I din egen rækkefølge, og de kan både eksporteres og importeres.'],
            ['Sanghistorik', 'Hvad var det for en sang i går aftes? Skriv en bid af titlen.'],
            ['Albumcovere', 'I programmets vindue og i systemets mediepanel.'],
            ['Taster', 'Medietaster og genveje, der virker, mens vinduet er skjult.'],
            ['Sleeptimer', 'Du falder i søvn til radioen, og den bliver stille af sig selv.'],
            ['Dine egne stationer', 'En adresse fra udklipsholderen eller en M3U-, PLS-, ASX- eller URL-fil, som du slipper på vinduet.'],
            ['Netværket på jobbet', 'Systemets proxy eller din egen: HTTP og SOCKS5, også med adgangskode.'],
            ['På et USB-stik', 'Den portable version har dine indstillinger og favoritter med sig.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Savner du RadioSure?',
        'text' => 'Så vil du føle dig hjemme her. RadioPyra har det samme lille, klassiske vindue, og ved den første start tager den dine favoritter, din historik og dine indstillinger med over. Det er et uafhængigt projekt, skrevet helt fra bunden.',
    ],

    'light' => [
        'head' => 'Let af en kartoffel at være',
        'big' => ['17 MB', 'hukommelse er alt, hvad den selv bruger, mens den spiller'],
        'rest' => [
            ['10 MB', 'fylder installationsprogrammet til Windows'],
            ['0,2 s', 'går der fra klikket, til vinduet er på skærmen'],
            ['2 %', 'af én processorkerne er nok i baggrunden'],
        ],
        'note' => 'Målt i Windows 11. Det er et lille program skrevet i Rust, ikke en hjemmeside klædt ud som et program.',
    ],

    'privacy' => [
        'head' => 'Ingen får at vide, hvad du lytter til',
        'text' => 'Der er ingen konto, ingen statistik og intet id. Her er alle de steder, programmet opretter forbindelse til:',
        'columns' => ['Hvorhen', 'Hvorfor', 'Kan det slås fra?'],
        'rows' => [
            ['Stationen, du lytter til', 'Uden den var der ingen radio.', 'Bare tryk på stop'],
            ['radiopyra.com', 'En frisk liste over stationer og nyt om nye versioner.', 'Ja'],
            ['GitHub', 'Den nye version, når du klikker på ”Opdater nu”.', 'Ja'],
            ['MusicBrainz og Cover Art Archive', 'Coveret til den sang, der spiller nu.', 'Ja'],
            ['Stationens egen side', 'Dens logo, når du åbner stationens detaljer.', 'Ja'],
        ],
        'more' => 'Hele privatlivspolitikken, også for denne hjemmeside',
    ],

    'story' => [
        'head' => 'Hvorfor en kartoffel?',
        'text' => [
            '<i lang="pl">Pyra</i> er, hvad folk i og omkring Poznań i Polen kalder en kartoffel. Jævn, hjemlig og god til det hele, præcis som en radioafspiller skal være.',
            'Resten gav sig selv. Listen over stationer er de nye kartofler: Vi graver dem op hver nat kl. 4.17 og pakker dem i filen <code>fresh.pyra</code>. Dine favoritter og din historik ligger i kælderen, <code>piwnica.pyra</code>, som kartofler gør om vinteren.',
            'Klik på den. I vinduet ”Om RadioPyra” gør den det samme, og den danser til bassen.',
        ],
    ],

    'download' => [
        'title' => 'Hent',
        'description' => 'Hent RadioPyra til Windows 10 og 11, Linux og macOS. Gratis program med åben kildekode, filerne kommer direkte fra GitHub.',
        'head' => 'Hent RadioPyra',
        'text' => 'Version %s fra %s. Filerne ligger på GitHub og bliver bygget dér for åbent tæppe, direkte ud fra kildekoden.',
        'beta' => 'Det er en betaversion: Alt virker, og vi indsamler tilbagemeldinger frem mod 1.0.',
        'soon' => 'Du finder filerne på siden med udgivelser på GitHub.',
        'files' => [
            'windows' => ['Windows 10 og 11', 'Installationsprogram. Kræver ikke administratorrettigheder.'],
            'portable' => ['Windows uden installation', 'Pak den ud, gerne på et USB-stik, og start radiopyra.exe.'],
            'linux' => ['Linux, 64-bit', 'AppImage. Tillad i filens egenskaber, at den må køres som et program. Ubuntu 22.04, Mint 21, Debian 12 og nyere.'],
            'macos' => ['macOS', 'Apple-processorer, M1 og nyere. Træk programmet til mappen Programmer.'],
        ],
        'yours' => 'Dit system',
        'verb' => 'Hent',
        'size' => '%s MB',
        'scan' => '%d ud af %d antivirusprogrammer slår alarm',
        'scan_clean' => 'ingen af %2$d antivirusprogrammer slår alarm',
        'all' => 'Alle udgivelser og ændringer',
        'warn' => [
            'head' => 'Windows eller macOS advarer dig ved den første start',
            'text' => [
                'Filerne har endnu ikke en udgiversignatur, og så spørger systemet, om du er sikker. I Windows skal du klikke på ”Flere oplysninger” og derefter på ”Kør alligevel”. På en Mac skal du åbne Systemindstillinger, Anonymitet og sikkerhed, og klikke på ”Åbn alligevel”.',
                'Vi er ved at søge om signering hos SignPath Foundation, som gratis signerer projekter med åben kildekode.',
            ],
            'link' => 'Politik for kodesignering',
        ],
        'sums' => ['head' => 'SHA-256-kontrolsummer', 'text' => 'Til dem, der tjekker, om filen er nået frem hel og urørt.'],
    ],

    'faq' => [
        'head' => 'Spørgsmål og svar',
        'list' => [
            ['Hvad koster det?', 'Ingenting. RadioPyra er fri software under GNU GPL 3 eller nyere. Der er ingen reklamer, ingen betalingsversion og ingen indsamling af data.'],
            ['Hvor kommer stationerne fra? Min mangler.', 'Fra <a href="https://www.radio-browser.info">Radio-Browser.info</a>, et åbent katalog, som lytterne selv laver. Tilføj din station dér, så er den med i RadioPyra næste nat. I programmet kan du også tilføje en hvilken som helst adresse kun til dig selv.'],
            ['Er filerne sikre?', 'Det kan alle efterprøve. GitHub bygger filerne direkte ud fra den offentlige kode, og kontrolsummerne står <a href="#pobierz">under listen over filer</a>. De har endnu ingen udgiversignatur, så nogle antivirusprogrammer advarer måske om dem. Nye filer uden signatur bliver nogle gange markeret lidt for ivrigt: Antivirusprogrammet vurderer dem automatisk uden at have genkendt en kendt virus. Hvis installationsprogrammet gør dig utryg, så tag versionen uden installation. Det er det samme program.'],
            ['Er det RadioSure?', 'Nej. RadioSure udvikles ikke længere, og RadioPyra er et selvstændigt program skrevet fra bunden. Det ser velkendt ud og kan tage dine favoritter, din historik og dine indstillinger med over.'],
            ['Taler programmet mit sprog?', 'Det er meget muligt, for det kan 17 sprog. Ved den første start følger det systemets sprog, og du kan altid skifte i menuen. Alle kan tilføje et sprog eller rette en oversættelse: <a href="{repo}/blob/main/CONTRIBUTING.md#translations">Sådan gør du</a>.'],
            ['Hvor meget data bruger radioen?', 'En station med 128 kbit/s bruger ca. 58 MB i timen. Listen over stationer fylder ca. 9 MB og hentes højst én gang om dagen.'],
            ['Må jeg optage radio?', 'Optagelserne er til dit eget brug. Præcis hvad der er tilladt, afhænger af loven om ophavsret i dit land.'],
            ['Kommer der en version til telefonen?', 'Ikke lige nu. RadioPyra er et program til computere, og det holder vi os til.'],
            ['Noget virker ikke. Hvor melder jeg det?', '<a href="{repo}/issues/new/choose">Opret en sag på GitHub</a>, eller skriv en e-mail: {mail}. Ofte hjælper det også at kigge i vejledningens <a href="{guide#when-something-does-not-work}">kapitel om problemer</a>.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Vejledning', 'description' => 'Vejledning til RadioPyra: installation, søgning og afspilning, favoritter, optagelse, genvejstaster og hjælp, når noget driller.'],
        'changelog' => ['title' => 'Nyheder', 'description' => 'Hvad der er ændret i hver version af RadioPyra.'],
        'privacy' => ['title' => 'Privatliv', 'description' => 'Hvad programmet RadioPyra opretter forbindelse til, og hvad radiopyra.com gemmer. Kort sagt: ingen statistik, cookies eller konti.'],
        'signing' => ['title' => 'Politik for kodesignering', 'description' => 'Sådan signeres RadioPyras filer: hvad der signeres, hvem der godkender det, og hvordan filerne bygges.'],
        'contents' => 'På denne side',
        'only_english' => 'Denne tekst findes kun på engelsk.',
    ],

    'missing' => [
        403 => ['title' => 'Her er der ingen adgang', 'text' => 'Det er baglokalet på vores server, og der må gæster ikke komme. Til gengæld er der åbent her:'],
        404 => ['title' => 'Siden findes ikke', 'text' => 'Der er kun sus og skrat på denne frekvens. Måske leder du efter en af disse:'],
        'code' => 'Fejl %d',
        'home' => 'Forside',
        'scale' => [200 => 'klart signal', 403 => 'baglokale', 404 => 'sus', 500 => 'nedbrud'],
    ],

    'footer' => [
        'text' => 'Fri software, GNU GPL 3 eller nyere. Copyright © 2026 Jakub Górny og bidragydere.',
        'cookies' => 'Denne side bruger ingen cookies og tæller ingenting.',
        'thanks' => 'Stationsliste: Radio-Browser.info. Skrifttyper: Radio Canada, skabt til radio.',
        'issues' => 'Meld en fejl',
        'mail' => 'Skriv til os:',
        'label' => 'Sidefod',
    ],
];
