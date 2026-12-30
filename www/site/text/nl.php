<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - lichte internetradio voor Windows, Linux en macOS',
    'description' => 'Gratis speler voor internetradio: ruim 60.000 zenders, zoeken terwijl je typt, opnemen, geen reclame, geen tracking. De opvolger van RadioSure.',
    'skip' => 'Naar de inhoud',
    'up' => 'Terug naar boven',
    'menu' => 'Menu',
    'nav' => ['stacje' => 'Zenders', 'funkcje' => 'Functies', 'prywatnosc' => 'Privacy', 'pytania' => 'Vragen'],
    'nav_label' => 'Hoofdmenu',
    'guide' => 'Handleiding',
    'get' => 'Download',
    'language' => 'Taal',
    'hint' => ['text' => 'RadioPyra spreekt ook Nederlands.', 'link' => 'Naar de Nederlandse pagina'],
    'theme' => 'Donker thema',
    'motion' => 'Animaties stoppen',

    'hero' => [
        'head' => ['Radio uit de hele wereld', 'in één klein venster'],
        'text' => 'Typ een naam, een genre of een stad, dubbelklik en luister. Ruim 60.000 internetradiozenders in één licht en gratis programma.',
        'button' => ['windows' => 'Download voor Windows', 'linux' => 'Download voor Linux', 'macos' => 'Download voor macOS', '' => 'Bekijk de downloads'],
        'source' => 'Broncode',
        'note' => 'Versie %s, %s MB. Geen account, geen reclame, geen tracking.',
        'note_plain' => 'Voor Windows, Linux en macOS. Geen account, geen reclame, geen tracking.',
        'window' => 'Het venster van RadioPyra: een zoekveld met daarin ‘Amsterdam’, de lijst met gevonden zenders, een geluidsspectrum en afspeelknoppen.',
        'poke' => 'Kietel de pyra',
        'card' => 'Gratis radiospeler met open broncode voor Windows, Linux en macOS',
    ],

    'stations' => [
        'head' => 'Staat jouw zender erbij?',
        'text' => 'Dit is de lijst die het programma zelf ook gebruikt: %s zenders uit %s landen, voor het laatst samengesteld %s om %s uur Poolse tijd.',
        'today' => 'vandaag',
        'earlier' => 'op %s',
        'label' => 'Naam, genre, stad of land',
        'search' => 'Zoeken',
        'try' => 'Bijvoorbeeld:',
        'examples' => ['Amsterdam', 'piratenhits', 'reggae Jamaica', 'SomaFM', 'IJsland'],
        'random' => 'Kies er een voor me',
        'popular' => 'Nu populair',
        'found' => 'Gevonden: %s',
        'none' => 'Zoiets hebben we hier niet. Probeer minder of kortere woorden.',
        'offline' => 'De zenderlijst is even niet bereikbaar. Probeer het over een paar minuten opnieuw.',
        'play' => 'Afspelen: %s',
        'only_app' => 'speelt in het programma',
        'rate' => '%s kbps',
        'note' => 'Je browser maakt rechtstreeks verbinding met de zender. Sommige zenden uit op een manier waar alleen het programma mee overweg kan.',
    ],

    'player' => [
        'label' => 'Speler',
        'stop' => 'Stop',
        'volume' => 'Volume',
        'loading' => 'Verbinden',
        'playing' => 'Speelt nu',
        'failed' => 'De browser kan deze zender niet afspelen. Het programma misschien wel.',
        'drawing' => 'We kiezen een zender',
    ],

    'features' => [
        'head' => 'Een klein venster dat veel kan',
        'compact' => ['Klapt in tot een balkje', 'Het pijltje in de hoek verbergt de lijst, en dan blijft alleen de speler over. Die kan op de voorgrond blijven terwijl jij iets anders doet.', 'Het venster, ingeklapt tot alleen de speler, neemt een zender op.'],
        'recording' => ['Neemt op wat er speelt', 'Precies zoals de zender het uitzendt, of als MP3 met de gegevens van het nummer. De opname wordt in nummers gesplitst en begint bij het begin van het nummer dat nu speelt. Korte jingles en nummers die je al hebt, worden overgeslagen.', 'Opties voor opnemen: map, bestandsnaam, splitsen in nummers, opslaan als MP3.'],
        'equalizer' => ['Een equalizer voor jouw luidsprekers', 'Vijf schuifregelaars, kant-en-klare instellingen en ruimte voor die van jezelf. En een vloeiende overgang van de ene zender naar de andere.', 'Het equalizervenster met vijf schuifregelaars.'],
        'themes' => ['Licht of donker', 'Het thema kan het systeem volgen. Versleep de schuif en vergelijk.', 'Hoeveel van het venster in het donkere thema te zien is', 'Hetzelfde RadioPyra-venster in het lichte en het donkere thema.'],
        'more' => 'En er is nog meer',
        'list' => [
            ['Favorieten in groepen', 'In je eigen volgorde, en je kunt ze exporteren en importeren.'],
            ['Afgespeelde nummers', 'Wat was dat nummer gisteravond ook alweer? Typ een stukje van de titel.'],
            ['Albumhoezen', 'In het venster van het programma en in het mediapaneel van het systeem.'],
            ['Toetsen', 'Mediatoetsen, en sneltoetsen die ook werken als het venster verborgen is.'],
            ['Slaaptimer', 'Je dommelt in bij de radio en het wordt vanzelf stil.'],
            ['Je eigen zenders', 'Een adres van het klembord, of een M3U-, PLS-, ASX- of URL-bestand dat je op het venster sleept.'],
            ['Bedrijfsnetwerken', 'De proxy van het systeem of een eigen proxy: HTTP en SOCKS5, ook met wachtwoord.'],
            ['Op een usb-stick', 'De portable versie neemt je instellingen en favorieten mee.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Mis je RadioSure?',
        'text' => 'Dan voel je je hier meteen thuis. RadioPyra heeft hetzelfde kleine, klassieke venster en neemt bij de eerste start je favorieten, geschiedenis en instellingen over. Het is een onafhankelijk project, vanaf nul geschreven.',
    ],

    'light' => [
        'head' => 'Best licht voor een aardappel',
        'big' => ['17 MB', 'eigen geheugen, meer is er niet nodig tijdens het afspelen'],
        'rest' => [
            ['10 MB', 'is het installatieprogramma voor Windows groot'],
            ['0,2 s', 'van de klik tot het venster op je scherm'],
            ['2%', 'van één processorkern is op de achtergrond genoeg'],
        ],
        'note' => 'Gemeten op Windows 11. Het is een klein programma, geschreven in Rust, en geen webpagina die zich als app heeft verkleed.',
    ],

    'privacy' => [
        'head' => 'Niemand hoort waar je naar luistert',
        'text' => 'Er is geen account, er zijn geen statistieken en je krijgt geen identificatienummer. Dit is alles waar het programma verbinding mee maakt:',
        'columns' => ['Waarmee', 'Waarvoor', 'Kan het uit?'],
        'rows' => [
            ['De zender waar je naar luistert', 'Zonder zender geen radio.', 'Gewoon op stop drukken'],
            ['radiopyra.com', 'Een verse zenderlijst en nieuws over een nieuwe versie.', 'Ja'],
            ['GitHub', 'De nieuwe versie, als je op ‘Nu bijwerken’ klikt.', 'Ja'],
            ['MusicBrainz en Cover Art Archive', 'De hoes van het nummer dat nu speelt.', 'Ja'],
            ['De website van de zender', 'Het logo, als je de details van de zender opent.', 'Ja'],
        ],
        'more' => 'Het volledige privacybeleid, ook van deze website',
    ],

    'story' => [
        'head' => 'Waarom een aardappel?',
        'text' => [
            '<i lang="pl">Pyra</i>, zo noemen ze een aardappel in en rond de Poolse stad Poznań. Gewoon, vertrouwd en overal lekker bij, en zo hoort een radiospeler ook te zijn.',
            'De rest ging vanzelf. De zenderlijst is de verse oogst: die rooien we elke nacht om 4:17 uur en stoppen we in een bestand met de naam <code>fresh.pyra</code>. Je favorieten en geschiedenis liggen in de kelder, in <code>piwnica.pyra</code>, net als aardappels in de winter.',
            'Klik hem maar aan. In het venster ‘Over RadioPyra’ doet hij hetzelfde, en danst hij op de bas.',
        ],
    ],

    'download' => [
        'title' => 'Download',
        'description' => 'Download RadioPyra voor Windows 10 en 11, Linux en macOS. Gratis en met open broncode, de bestanden komen rechtstreeks van GitHub.',
        'head' => 'RadioPyra downloaden',
        'text' => 'Versie %s van %s. De bestanden staan op GitHub en worden daar voor ieders ogen gebouwd, rechtstreeks uit de broncode.',
        'beta' => 'Dit is een bèta: alles werkt, en we verzamelen nog opmerkingen vóór 1.0.',
        'soon' => 'Je vindt de bestanden op de pagina met releases op GitHub.',
        'files' => [
            'windows' => ['Windows 10 en 11', 'Installatieprogramma. Je hebt geen beheerdersrechten nodig.'],
            'portable' => ['Windows, zonder installatie', 'Pak het uit, eventueel op een usb-stick, en start radiopyra.exe.'],
            'linux' => ['Linux, 64-bits', 'AppImage. Sta in de eigenschappen van het bestand toe dat het als programma wordt uitgevoerd. Ubuntu 22.04, Mint 21, Debian 12 en nieuwer.'],
            'macos' => ['macOS', 'Apple-processors, M1 en nieuwer. Sleep het programma naar de map Apps.'],
        ],
        'yours' => 'Jouw systeem',
        'verb' => 'Downloaden',
        'size' => '%s MB',
        'scan' => 'alarm bij %d van de %d virusscanners',
        'scan_clean' => 'geen van de %2$d virusscanners slaat alarm',
        'all' => 'Alle versies en wat er veranderd is',
        'warn' => [
            'head' => 'Windows of macOS waarschuwt bij de eerste start',
            'text' => [
                'De bestanden hebben nog geen handtekening van de uitgever, en dan vragen de systemen of je het zeker weet. Klik in Windows op ‘Meer informatie’ en daarna op ‘Toch uitvoeren’. Open op een Mac Systeeminstellingen, ga naar ‘Privacy en beveiliging’ en klik op ‘Open toch’.',
                'We zijn bezig met een aanvraag bij SignPath Foundation, die opensourceprojecten gratis ondertekent.',
            ],
            'link' => 'Beleid voor codeondertekening',
        ],
        'sums' => ['head' => 'SHA-256-controlesommen', 'text' => 'Voor wie wil controleren of een bestand heel en onveranderd is aangekomen.'],
    ],

    'faq' => [
        'head' => 'Vragen en antwoorden',
        'list' => [
            ['Wat kost het?', 'Niets. RadioPyra is vrije software onder de GNU GPL 3 of nieuwer. Er is geen reclame, geen betaalde versie en er worden geen gegevens verzameld.'],
            ['Waar komen de zenders vandaan? De mijne ontbreekt.', 'Van <a href="https://www.radio-browser.info">Radio-Browser.info</a>, een open catalogus die door luisteraars wordt gemaakt. Voeg je zender daar toe en RadioPyra neemt hem de volgende nacht over. In het programma zelf kun je ook elk adres toevoegen, alleen voor jezelf.'],
            ['Zijn deze bestanden veilig?', 'Dat kan iedereen nagaan. GitHub bouwt de bestanden rechtstreeks uit de openbare code, en hun controlesommen staan <a href="#pobierz">onder de lijst met bestanden</a>. Ze hebben nog geen handtekening van de uitgever, dus sommige virusscanners kunnen ervoor waarschuwen. Nieuwe bestanden zonder handtekening worden soms te snel als verdacht aangemerkt: de virusscanner beoordeelt ze automatisch, zonder dat er een bekend virus is herkend. Vertrouw je het installatieprogramma niet, neem dan de versie zonder installatie. Dat is hetzelfde programma.'],
            ['Is dit RadioSure?', 'Nee. RadioSure wordt niet meer ontwikkeld, en RadioPyra is een apart programma dat vanaf nul is geschreven. Het ziet er vertrouwd uit en kan je favorieten, geschiedenis en instellingen overnemen.'],
            ['Spreekt het programma mijn taal?', 'Grote kans, want het kent er 17. Bij de eerste start volgt het de taal van je systeem, en in het menu kun je die altijd wijzigen. Iedereen kan een taal toevoegen of een vertaling verbeteren, en <a href="{repo}/blob/main/CONTRIBUTING.md#translations">zo werkt dat</a>.'],
            ['Hoeveel data verbruikt radio?', 'Een zender van 128 kbps verbruikt ongeveer 58 MB per uur. De zenderlijst is ongeveer 9 MB en wordt hooguit één keer per dag gedownload.'],
            ['Mag ik radio opnemen?', 'Opnamen zijn voor eigen gebruik. Wat er precies mag, hangt af van het auteursrecht in jouw land.'],
            ['Komt er een versie voor de telefoon?', 'Voorlopig niet. RadioPyra is een programma voor computers en daar houden we het bij.'],
            ['Er werkt iets niet. Waar meld ik dat?', '<a href="{repo}/issues/new/choose">Maak een issue aan op GitHub</a> of stuur een e-mail: {mail}. Vaak helpt ook het <a href="{guide#when-something-does-not-work}">hoofdstuk over problemen</a> in de handleiding.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Handleiding', 'description' => 'De handleiding van RadioPyra: installeren, zenders zoeken en beluisteren, favorieten, opnemen, sneltoetsen, problemen oplossen.'],
        'changelog' => ['title' => 'Wat is er nieuw?', 'description' => 'Wat er in elke versie van RadioPyra is veranderd.'],
        'privacy' => ['title' => 'Privacy', 'description' => 'Waarmee RadioPyra verbinding maakt en wat radiopyra.com bewaart. Kort gezegd: geen statistieken, geen cookies, geen accounts.'],
        'signing' => ['title' => 'Beleid voor codeondertekening', 'description' => 'Hoe de bestanden van RadioPyra worden ondertekend: wat er wordt ondertekend, wie dat goedkeurt en hoe de bestanden worden gebouwd.'],
        'contents' => 'Op deze pagina',
        'only_english' => 'Deze tekst is er alleen in het Engels.',
    ],

    'missing' => [
        403 => ['title' => 'Hier kom je niet in', 'text' => 'Dit is de achterkamer van onze server, gesloten voor gasten. Hier is juist alles open:'],
        404 => ['title' => 'Deze pagina bestaat niet', 'text' => 'Op deze frequentie hoor je alleen ruis. Misschien zoek je een van deze pagina’s:'],
        'code' => 'Fout %d',
        'home' => 'Startpagina',
        'scale' => [200 => 'luid en duidelijk', 403 => 'achterkamer', 404 => 'ruis', 500 => 'storing'],
    ],

    'footer' => [
        'text' => 'Vrije software, GNU GPL 3 of nieuwer. Copyright © 2026 Jakub Górny en bijdragers.',
        'cookies' => 'Deze website gebruikt geen cookies en telt niets.',
        'thanks' => 'Zenderlijst: Radio-Browser.info. Lettertypen: Radio Canada, gemaakt voor de radio.',
        'issues' => 'Meld een probleem',
        'mail' => 'Schrijf ons:',
        'label' => 'Voettekst',
    ],
];
