<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - lätt internetradio för Windows, Linux och macOS',
    'description' => 'Gratis spelare för internetradio: över 60 000 stationer, sökning medan du skriver, inspelning, ingen reklam och ingen spårning. Efterföljaren till RadioSure.',
    'skip' => 'Hoppa till innehållet',
    'up' => 'Till toppen',
    'menu' => 'Meny',
    'nav' => ['stacje' => 'Stationer', 'funkcje' => 'Funktioner', 'prywatnosc' => 'Integritet', 'pytania' => 'Frågor'],
    'nav_label' => 'Huvudmeny',
    'guide' => 'Handbok',
    'get' => 'Ladda ner',
    'language' => 'Språk',
    'hint' => ['text' => 'RadioPyra pratar svenska också.', 'link' => 'Gå till den svenska sidan'],
    'theme' => 'Mörkt tema',
    'motion' => 'Stoppa animationer',

    'hero' => [
        'head' => ['Hela världens radio', 'i ett litet fönster'],
        'text' => 'Skriv ett namn, en genre eller en stad, dubbelklicka och lyssna. Över 60 000 internetradiostationer i ett enda lätt och gratis program.',
        'button' => ['windows' => 'Ladda ner för Windows', 'linux' => 'Ladda ner för Linux', 'macos' => 'Ladda ner för macOS', '' => 'Se alla versioner'],
        'source' => 'Källkod',
        'note' => 'Version %s, %s MB. Utan konto, reklam och spårning.',
        'note_plain' => 'För Windows, Linux och macOS. Utan konto, reklam och spårning.',
        'window' => 'RadioPyras fönster: en sökruta med texten ”Sveriges”, listan över hittade stationer, ett ljudspektrum och uppspelningsknappar.',
        'poke' => 'Kittla pyran',
        'card' => 'Gratis radiospelare med öppen källkod för Windows, Linux och macOS',
    ],

    'stations' => [
        'head' => 'Finns din station här?',
        'text' => 'Det här är samma lista som programmet använder: %s stationer från %s länder, sammanställd på nytt %s kl. %s polsk tid.',
        'today' => 'i dag',
        'earlier' => 'den %s',
        'label' => 'Namn, genre, stad eller land',
        'search' => 'Sök',
        'try' => 'Till exempel:',
        'examples' => ['Stockholm', 'jazz', 'reggae Jamaica', 'SomaFM', 'Island'],
        'random' => 'Välj en åt mig',
        'popular' => 'Populärt just nu',
        'found' => 'Träffar: %s',
        'none' => 'Något sådant har vi inte. Prova med färre eller kortare ord.',
        'offline' => 'Stationslistan är utom räckhåll för tillfället. Försök igen om några minuter.',
        'play' => 'Spela: %s',
        'only_app' => 'spelas i programmet',
        'rate' => '%s kbit/s',
        'note' => 'Din webbläsare ansluter direkt till stationen. En del stationer sänder på sätt som bara programmet klarar av.',
    ],

    'player' => [
        'label' => 'Spelare',
        'stop' => 'Stoppa',
        'volume' => 'Volym',
        'loading' => 'Ansluter',
        'playing' => 'Spelar',
        'failed' => 'Webbläsaren kan inte spela den här stationen. Programmet kanske kan.',
        'drawing' => 'Väljer en station',
    ],

    'features' => [
        'head' => 'Ett litet fönster som kan mycket',
        'compact' => ['Fälls ihop till en remsa', 'Pilen i hörnet döljer listan så att bara spelaren blir kvar. Den kan ligga överst medan du gör något annat.', 'Fönstret ihopfällt till bara spelaren medan en station spelas in.'],
        'recording' => ['Spelar in det som hörs', 'Precis som stationen sänder det, eller till MP3 med uppgifter om låten. Inspelningen delas upp i låtar och börjar från början av den som spelas nu. Korta jinglar och låtar som du redan har hoppas över.', 'Inställningar för inspelning: mapp, filnamn, uppdelning i låtar, spara som MP3.'],
        'equalizer' => ['En equalizer för dina högtalare', 'Fem reglage, färdiga inställningar och plats för dina egna. Och en mjuk övergång från den ena stationen till den andra.', 'Equalizerns fönster med fem reglage.'],
        'themes' => ['Ljust eller mörkt', 'Temat kan följa systemet. Dra i reglaget och jämför.', 'Hur mycket av fönstret som visas i mörkt tema', 'Samma RadioPyra-fönster i ljust och mörkt tema.'],
        'more' => 'Det finns mer',
        'list' => [
            ['Favoriter i grupper', 'I din egen ordning, med export och import.'],
            ['Låthistorik', 'Vad var det för låt i går kväll? Skriv en bit av titeln.'],
            ['Skivomslag', 'I programmets fönster och i systemets mediepanel.'],
            ['Tangenter', 'Medietangenter, och kortkommandon som fungerar när fönstret är dolt.'],
            ['Insomningstimer', 'Du somnar till radion och den tystnar av sig själv.'],
            ['Dina egna stationer', 'En adress från Urklipp, eller en M3U-, PLS-, ASX- eller URL-fil som du släpper på fönstret.'],
            ['Nätverket på jobbet', 'Systemets proxy eller din egen: HTTP och SOCKS5, även med lösenord.'],
            ['På ett USB-minne', 'Den portabla versionen har med sig dina inställningar och favoriter.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Saknar du RadioSure?',
        'text' => 'Då kommer du att känna dig hemma här. RadioPyra har samma lilla, klassiska fönster, och vid första starten tar det med sig dina favoriter, din historik och dina inställningar. Det är ett fristående projekt, skrivet helt från grunden.',
    ],

    'light' => [
        'head' => 'Lätt för att vara en potatis',
        'big' => ['17 MB', 'eget minne är allt den använder när den spelar'],
        'rest' => [
            ['10 MB', 'är storleken på installationsprogrammet för Windows'],
            ['0,2 s', 'går det från klicket tills fönstret är på skärmen'],
            ['2 %', 'av en processorkärna räcker i bakgrunden'],
        ],
        'note' => 'Uppmätt i Windows 11. Det är ett litet program skrivet i Rust, inte en webbsida utklädd till program.',
    ],

    'privacy' => [
        'head' => 'Ingen får veta vad du lyssnar på',
        'text' => 'Det finns inget konto, ingen statistik och inget id. Här är alla ställen som programmet ansluter till:',
        'columns' => ['Vart', 'Varför', 'Går det att stänga av?'],
        'rows' => [
            ['Stationen du lyssnar på', 'Utan den blir det ingen radio.', 'Tryck bara på stopp'],
            ['radiopyra.com', 'En färsk stationslista och nytt om nya versioner.', 'Ja'],
            ['GitHub', 'Den nya versionen, när du klickar på ”Uppdatera nu”.', 'Ja'],
            ['MusicBrainz och Cover Art Archive', 'Omslaget till låten som spelas nu.', 'Ja'],
            ['Stationens egen webbplats', 'Dess logotyp, när du öppnar detaljerna om stationen.', 'Ja'],
        ],
        'more' => 'Hela integritetspolicyn, även för den här webbplatsen',
    ],

    'story' => [
        'head' => 'Varför en potatis?',
        'text' => [
            '<i lang="pl">Pyra</i> är vad folk i och kring Poznań i Polen kallar en potatis. Enkel, hemtrevlig och god till allt, precis som en radiospelare ska vara.',
            'Resten gav sig självt. Stationslistan är färskpotatis: vi gräver upp den varje natt klockan 4.17 och packar den i filen <code>fresh.pyra</code>. Dina favoriter och din historik ligger i källaren, <code>piwnica.pyra</code>, som potatis gör på vintern.',
            'Klicka på den. I fönstret ”Om RadioPyra” gör den samma sak, och dansar till basen.',
        ],
    ],

    'download' => [
        'title' => 'Ladda ner',
        'description' => 'Ladda ner RadioPyra för Windows 10 och 11, Linux och macOS. Gratis program med öppen källkod, filerna kommer direkt från GitHub.',
        'head' => 'Ladda ner RadioPyra',
        'text' => 'Version %s från %s. Filerna ligger på GitHub och byggs där för öppen ridå, direkt från källkoden.',
        'beta' => 'Det här är en betaversion: allt fungerar, och vi samlar in synpunkter inför 1.0.',
        'soon' => 'Du hittar filerna på sidan med utgåvor på GitHub.',
        'files' => [
            'windows' => ['Windows 10 och 11', 'Installationsprogram. Kräver inga administratörsrättigheter.'],
            'portable' => ['Windows utan installation', 'Packa upp den, gärna på ett USB-minne, och starta radiopyra.exe.'],
            'linux' => ['Linux, 64-bitars', 'AppImage. Tillåt i filens egenskaper att den körs som ett program. Ubuntu 22.04, Mint 21, Debian 12 och senare.'],
            'macos' => ['macOS', 'Apple-processorer, M1 och senare. Dra programmet till mappen Program.'],
        ],
        'yours' => 'Ditt system',
        'verb' => 'Ladda ner',
        'size' => '%s MB',
        'scan' => '%d av %d antivirusprogram slår larm',
        'scan_clean' => 'inget av %2$d antivirusprogram slår larm',
        'all' => 'Alla utgåvor och ändringar',
        'warn' => [
            'head' => 'Windows eller macOS varnar dig vid första starten',
            'text' => [
                'Filerna har ännu ingen utgivarsignatur, och då frågar systemet om du är säker. I Windows klickar du på ”Mer information” och sedan på ”Kör ändå”. På en Mac öppnar du Systeminställningar, Integritet och säkerhet, och klickar på ”Öppna ändå”.',
                'Vi ansöker om signering hos SignPath Foundation, som gratis signerar projekt med öppen källkod.',
            ],
            'link' => 'Policy för kodsignering',
        ],
        'sums' => ['head' => 'SHA-256-kontrollsummor', 'text' => 'För den som vill kontrollera att filen kom fram hel och orörd.'],
    ],

    'faq' => [
        'head' => 'Frågor och svar',
        'list' => [
            ['Vad kostar det?', 'Ingenting. RadioPyra är fri programvara under GNU GPL 3 eller senare. Det finns ingen reklam, ingen betalversion och ingen datainsamling.'],
            ['Var kommer stationerna ifrån? Min saknas.', 'Från <a href="https://www.radio-browser.info">Radio-Browser.info</a>, en öppen katalog som lyssnarna själva skapar. Lägg till din station där, så finns den med i RadioPyra nästa natt. I programmet kan du också lägga till vilken adress som helst bara för dig själv.'],
            ['Är filerna säkra?', 'Det kan alla kontrollera. GitHub bygger filerna direkt från den öppna koden, och kontrollsummorna står <a href="#pobierz">under listan med filer</a>. De har ännu ingen utgivarsignatur, så en del antivirusprogram kan varna för dem. Nya filer utan signatur flaggas ibland lite för ivrigt: antivirusprogrammet bedömer dem automatiskt, utan att ha känt igen något känt virus. Om installationsprogrammet gör dig orolig kan du ta versionen utan installation. Det är samma program.'],
            ['Är det här RadioSure?', 'Nej. RadioSure utvecklas inte längre, och RadioPyra är ett eget program skrivet från grunden. Det ser bekant ut och kan ta med sig dina favoriter, din historik och dina inställningar.'],
            ['Pratar programmet mitt språk?', 'Mycket möjligt, för det kan 17 språk. Vid första starten följer det systemets språk, och du kan när som helst byta i menyn. Vem som helst kan lägga till ett språk eller rätta en översättning: <a href="{repo}/blob/main/CONTRIBUTING.md#translations">så här gör du</a>.'],
            ['Hur mycket data drar radion?', 'En station på 128 kbit/s drar ungefär 58 MB i timmen. Stationslistan är på ungefär 9 MB och laddas ner högst en gång om dagen.'],
            ['Får jag spela in radio?', 'Inspelningarna är för eget bruk. Exakt vad som är tillåtet beror på upphovsrätten i ditt land.'],
            ['Kommer det en version för mobilen?', 'Inte just nu. RadioPyra är ett program för datorer och håller sig till det.'],
            ['Något fungerar inte. Var anmäler jag det?', '<a href="{repo}/issues/new/choose">Skapa ett ärende på GitHub</a> eller skriv ett mejl: {mail}. Ofta hjälper det också att titta i handbokens <a href="{guide#when-something-does-not-work}">kapitel om problem</a>.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Handbok', 'description' => 'Handbok för RadioPyra: installation, sökning och uppspelning, favoriter, inspelning, kortkommandon och hjälp när något inte fungerar.'],
        'changelog' => ['title' => 'Nyheter', 'description' => 'Vad som har ändrats i varje version av RadioPyra.'],
        'privacy' => ['title' => 'Integritet', 'description' => 'Vad programmet RadioPyra ansluter till och vad radiopyra.com sparar. Kort sagt: ingen statistik, inga kakor, inga konton.'],
        'signing' => ['title' => 'Policy för kodsignering', 'description' => 'Så signeras RadioPyras filer: vad som signeras, vem som godkänner det och hur filerna byggs.'],
        'contents' => 'På den här sidan',
        'only_english' => 'Den här texten finns bara på engelska.',
    ],

    'missing' => [
        403 => ['title' => 'Hit kommer du inte in', 'text' => 'Det här är personalrummet på vår server, stängt för gäster. Här är det däremot öppet:'],
        404 => ['title' => 'Sidan finns inte', 'text' => 'Det hörs bara brus på den här frekvensen. Du kanske letar efter något av det här:'],
        'code' => 'Fel %d',
        'home' => 'Startsida',
        'scale' => [200 => 'klar signal', 403 => 'personalrum', 404 => 'brus', 500 => 'haveri'],
    ],

    'footer' => [
        'text' => 'Fri programvara, GNU GPL 3 eller senare. Copyright © 2026 Jakub Górny och bidragsgivare.',
        'cookies' => 'Den här webbplatsen använder inga kakor och räknar ingenting.',
        'thanks' => 'Stationslista: Radio-Browser.info. Typsnitt: Radio Canada, gjorda för radio.',
        'issues' => 'Rapportera ett fel',
        'mail' => 'Skriv till oss:',
        'label' => 'Sidfot',
    ],
];
