<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - ľahké internetové rádio pre Windows, Linux a macOS',
    'description' => 'Prehrávač internetových rádií zadarmo: vyše 60 000 staníc, hľadanie už pri písaní, nahrávanie, bez reklám a sledovania. Nástupca programu RadioSure.',
    'skip' => 'Prejsť na obsah',
    'up' => 'Späť nahor',
    'menu' => 'Menu',
    'nav' => ['stacje' => 'Stanice', 'funkcje' => 'Funkcie', 'prywatnosc' => 'Súkromie', 'pytania' => 'Otázky'],
    'nav_label' => 'Hlavné menu',
    'guide' => 'Návod',
    'get' => 'Stiahnuť',
    'language' => 'Jazyk',
    'hint' => ['text' => 'RadioPyra hovorí aj po slovensky.', 'link' => 'Prejsť na slovenskú stránku'],
    'theme' => 'Tmavý motív',
    'motion' => 'Zastaviť animácie',

    'hero' => [
        'head' => ['Rádiá z celého sveta', 'v jednom malom okne'],
        'text' => 'Napíšete názov, žáner alebo mesto, dvakrát kliknete a už to hrá. Vyše 60 000 internetových staníc v jednom ľahkom programe, ktorý je zadarmo.',
        'button' => ['windows' => 'Stiahnuť pre Windows', 'linux' => 'Stiahnuť pre Linux', 'macos' => 'Stiahnuť pre macOS', '' => 'Zobraziť súbory na stiahnutie'],
        'source' => 'Zdrojový kód',
        'note' => 'Verzia %s, %s MB. Bez účtu, bez reklám, bez sledovania.',
        'note_plain' => 'Pre Windows, Linux a macOS. Bez účtu, bez reklám, bez sledovania.',
        'window' => 'Okno programu RadioPyra: vyhľadávacie pole s napísaným „slovakia“, zoznam nájdených staníc, zvukové spektrum a tlačidlá prehrávania.',
        'poke' => 'Poštekliť pyru',
        'card' => 'Bezplatný prehrávač rádia s otvoreným kódom pre Windows, Linux a macOS',
    ],

    'stations' => [
        'head' => 'Je tu aj vaša stanica?',
        'text' => 'Toto je ten istý zoznam, ktorý používa aj program: %s staníc z %s krajín, naposledy obnovený %s o %s.',
        'today' => 'dnes',
        'earlier' => '%s',
        'label' => 'Názov, žáner, mesto alebo krajina',
        'search' => 'Hľadať',
        'try' => 'Napríklad:',
        'examples' => ['Košice', 'rock Slovensko', 'reggae Jamajka', 'SomaFM', 'Island'],
        'random' => 'Prekvapte ma',
        'popular' => 'Práve obľúbené na Slovensku',
        'found' => 'Nájdené: %s',
        'none' => 'Nič také tu nie je. Skúste menej slov alebo kratšie.',
        'offline' => 'Zoznam staníc je momentálne nedostupný. Skúste to o pár minút.',
        'play' => 'Prehrať: %s',
        'only_app' => 'hrá v programe',
        'rate' => '%s kb/s',
        'note' => 'Prehliadač sa pripája priamo k stanici. Niektoré vysielajú spôsobom, s ktorým si poradí iba program.',
    ],

    'player' => [
        'label' => 'Prehrávač',
        'stop' => 'Zastaviť',
        'volume' => 'Hlasitosť',
        'loading' => 'Pripájam sa',
        'playing' => 'Hrá',
        'failed' => 'Túto stanicu prehliadač neprehrá. Program možno áno.',
        'drawing' => 'Vyberám stanicu',
    ],

    'features' => [
        'head' => 'Malé okno, ktoré toho veľa dokáže',
        'compact' => ['Zbalí sa do pásika', 'Šípka v rohu skryje zoznam a zostane len prehrávač. Môže byť stále navrchu, kým robíte niečo iné.', 'Okno zbalené na samotný prehrávač počas nahrávania stanice.'],
        'recording' => ['Nahrá, čo práve hrá', 'Presne tak, ako to stanica vysiela, alebo do MP3 s údajmi o skladbe. Nahrávku rozdelí na skladby a začne od začiatku tej, ktorá práve hrá. Krátke zvučky a skladby, ktoré už máte, vynechá.', 'Možnosti nahrávania: priečinok, názov súboru, delenie na skladby, ukladanie do MP3.'],
        'equalizer' => ['Ekvalizér pre vaše reproduktory', 'Päť posúvačov, hotové nastavenia a miesto na vaše vlastné. A k tomu plynulý prechod z jednej stanice na druhú.', 'Okno ekvalizéra s piatimi posúvačmi.'],
        'themes' => ['Svetlý alebo tmavý', 'Motív sa môže riadiť systémom. Potiahnite posúvač a porovnajte.', 'Aká veľká časť okna sa ukáže v tmavom motíve', 'To isté okno programu RadioPyra vo svetlom a v tmavom motíve.'],
        'more' => 'A to nie je všetko',
        'list' => [
            ['Obľúbené v skupinách', 'V poradí, aké si určíte, s exportom a importom.'],
            ['História skladieb', 'Čo to včera večer hrali? Napíšte kúsok názvu.'],
            ['Obaly albumov', 'V okne programu aj v systémovom paneli médií.'],
            ['Klávesy', 'Multimediálne klávesy a skratky, ktoré fungujú, aj keď je okno skryté.'],
            ['Časovač vypnutia', 'Zaspíte pri rádiu a ono samo stíchne.'],
            ['Vlastné stanice', 'Adresa zo schránky alebo súbor M3U, PLS, ASX či URL presunutý na okno.'],
            ['Firemná sieť', 'Server proxy zo systému alebo vlastný: HTTP a SOCKS5, aj s heslom.'],
            ['Na USB kľúči', 'Prenosná verzia si nastavenia a obľúbené nosí so sebou.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Chýba vám RadioSure?',
        'text' => 'Tu sa budete cítiť ako doma. RadioPyra má rovnako malé klasické okno a pri prvom spustení prevezme vaše obľúbené, históriu aj nastavenia. Je to nezávislý projekt, napísaný úplne od začiatku.',
    ],

    'light' => [
        'head' => 'Na zemiak ľahučká',
        'big' => ['17 MB', 'vlastnej pamäte jej pri hraní stačí'],
        'rest' => [
            ['10 MB', 'má inštalátor pre Windows'],
            ['0,2 s', 'uplynie od kliknutia po otvorenie okna'],
            ['2 %', 'výkonu jedného jadra procesora jej stačia na pozadí'],
        ],
        'note' => 'Merané vo Windowse 11. Je to malý program napísaný v jazyku Rust, nie webová stránka prezlečená za aplikáciu.',
    ],

    'privacy' => [
        'head' => 'Nikto sa nedozvie, čo počúvate',
        'text' => 'Žiadny účet, žiadne štatistiky, žiadny identifikátor. Tu sú všetky miesta, ku ktorým sa program pripája:',
        'columns' => ['Kam', 'Prečo', 'Dá sa to vypnúť?'],
        'rows' => [
            ['Stanica, ktorú počúvate', 'Bez nej by to nebolo rádio.', 'Stačí zastaviť prehrávanie'],
            ['radiopyra.com', 'Čerstvý zoznam staníc a správa o novej verzii.', 'Áno'],
            ['GitHub', 'Nová verzia, keď kliknete na „Aktualizovať teraz“.', 'Áno'],
            ['MusicBrainz a Cover Art Archive', 'Obal k skladbe, ktorá práve hrá.', 'Áno'],
            ['Web stanice', 'Jej logo, keď otvoríte podrobnosti o stanici.', 'Áno'],
        ],
        'more' => 'Úplné zásady ochrany súkromia, aj pre tento web',
    ],

    'story' => [
        'head' => 'Prečo zemiak?',
        'text' => [
            'V poľskej Poznani a okolí hovoria zemiaku <i lang="pl">pyra</i>. Je obyčajný, domácky a hodí sa ku všetkému, a taký by mal byť aj prehrávač rádia.',
            'Zvyšok už prišiel sám. Zoznam staníc je čerstvá úroda: každú noc o 4:17 ju vykopeme a zabalíme do súboru <code>fresh.pyra</code>. Vaše obľúbené a história odpočívajú v pivnici, teda v súbore <code>piwnica.pyra</code>. Tak ako zemiaky v zime.',
            'Kliknite na pyru. V okne „O programe“ robí to isté a ešte aj tancuje do rytmu basov.',
        ],
    ],

    'download' => [
        'title' => 'Stiahnuť',
        'description' => 'Stiahnite si program RadioPyra pre Windows 10 a 11, Linux a macOS. Zadarmo, s otvoreným kódom, súbory priamo z GitHubu.',
        'head' => 'Stiahnuť RadioPyra',
        'text' => 'Verzia %s zo dňa %s. Súbory sú na GitHube a vznikajú tam všetkým na očiach, priamo zo zdrojového kódu.',
        'beta' => 'Toto je beta: všetko funguje a pred verziou 1.0 zbierame pripomienky.',
        'soon' => 'Súbory nájdete na GitHube, na stránke s vydaniami.',
        'files' => [
            'windows' => ['Windows 10 a 11', 'Inštalátor. Práva správcu nie sú potrebné.'],
            'portable' => ['Windows bez inštalácie', 'Rozbaľte, hoci aj na USB kľúč, a spustite radiopyra.exe.'],
            'linux' => ['Linux, 64-bitový', 'AppImage. Vo vlastnostiach súboru ho povoľte spúšťať ako program. Ubuntu 22.04, Mint 21, Debian 12 a novšie.'],
            'macos' => ['macOS', 'Procesory Apple, M1 a novšie. Presuňte program do priečinka Aplikácie.'],
        ],
        'yours' => 'Váš systém',
        'verb' => 'Stiahnuť',
        'size' => '%s MB',
        'scan' => 'poplach hlási %d z %d antivírusových programov',
        'scan_clean' => 'žiadny z %2$d antivírusových programov nehlási poplach',
        'all' => 'Všetky vydania a zoznam zmien',
        'warn' => [
            'head' => 'Varovanie systému Windows alebo macOS pri prvom spustení',
            'text' => [
                'Súbory zatiaľ nemajú podpis vydavateľa a systémy sa vtedy pýtajú, či to myslíte vážne. Vo Windowse kliknite na „Ďalšie informácie“ a potom na „Spustiť aj tak“. Na Macu otvorte Systémové nastavenia, Súkromie a bezpečnosť a kliknite na „Otvoriť aj tak“.',
                'O podpis žiadame SignPath Foundation, ktorá projekty s otvoreným kódom podpisuje zadarmo.',
            ],
            'link' => 'Zásady podpisovania kódu',
        ],
        'sums' => ['head' => 'Kontrolné súčty SHA-256', 'text' => 'Pre tých, ktorí si overujú, či súbor dorazil celý a nedotknutý.'],
    ],

    'faq' => [
        'head' => 'Otázky a odpovede',
        'list' => [
            ['Koľko to stojí?', 'Nič. RadioPyra je slobodný softvér pod licenciou GNU GPL 3 alebo novšou. Nemá reklamy ani platenú verziu a nezbiera žiadne údaje.'],
            ['Odkiaľ sú stanice? Moja chýba.', 'Z <a href="https://www.radio-browser.info">Radio-Browser.info</a>, otvoreného katalógu, ktorý tvoria poslucháči. Pridajte tam svoju stanicu a RadioPyra si ju nasledujúcu noc vezme. V programe si môžete pridať aj ľubovoľnú adresu len pre seba.'],
            ['Sú tie súbory bezpečné?', 'Overiť si to môže každý. Súbory zostavuje GitHub priamo z verejného kódu a ich kontrolné súčty nájdete <a href="#pobierz">pod zoznamom súborov</a>. Podpis vydavateľa zatiaľ nemajú, takže niektoré antivírusové programy môžu pred nimi varovať. Nové súbory bez podpisu niekedy označia až príliš horlivo: hodnotia ich automaticky bez toho, aby rozpoznali známy vírus. Ak vás inštalátor znepokojuje, vezmite si verziu bez inštalácie. Je to ten istý program.'],
            ['Je to RadioSure?', 'Nie. RadioSure sa už nevyvíja a RadioPyra je samostatný program napísaný od začiatku. Vyzerá povedome a dokáže prevziať vaše obľúbené, históriu aj nastavenia.'],
            ['Ovláda program môj jazyk?', 'Je to celkom možné: pozná ich 17. Pri prvom spustení sa riadi jazykom systému a v ponuke ho môžete kedykoľvek zmeniť. Pridať jazyk alebo opraviť preklad môže každý, <a href="{repo}/blob/main/CONTRIBUTING.md#translations">tu je návod</a>.'],
            ['Koľko dát rádio spotrebuje?', 'Stanica s dátovým tokom 128 kb/s asi 58 MB za hodinu. Zoznam staníc má asi 9 MB a sťahuje sa najviac raz denne.'],
            ['Smiem rádio nahrávať?', 'Nahrávky sú pre vašu vlastnú potrebu. Čo presne je dovolené, závisí od autorského práva vo vašej krajine.'],
            ['Bude aj verzia pre telefón?', 'Zatiaľ nie. RadioPyra je program pre počítače a pri tom zostáva.'],
            ['Niečo nefunguje. Kde to nahlásim?', '<a href="{repo}/issues/new/choose">Založte hlásenie na GitHube</a> alebo napíšte e-mail: {mail}. Často pomôže aj <a href="{guide#when-something-does-not-work}">kapitola o problémoch</a> v návode.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Návod', 'description' => 'Návod k programu RadioPyra: inštalácia, hľadanie a prehrávanie staníc, obľúbené, nahrávanie, klávesové skratky, riešenie problémov.'],
        'changelog' => ['title' => 'Čo je nové', 'description' => 'Čo sa zmenilo v jednotlivých verziách programu RadioPyra.'],
        'privacy' => ['title' => 'Súkromie', 'description' => 'Kam sa program RadioPyra pripája a čo si ukladá web radiopyra.com. Stručne: žiadne štatistiky, žiadne cookies, žiadne účty.'],
        'signing' => ['title' => 'Zásady podpisovania kódu', 'description' => 'Ako sa podpisujú súbory programu RadioPyra: čo sa podpisuje, kto to schvaľuje a ako súbory vznikajú.'],
        'contents' => 'Na tejto stránke',
        'only_english' => 'Tento text je k dispozícii iba v angličtine.',
    ],

    'missing' => [
        403 => ['title' => 'Tadiaľto cesta nevedie', 'text' => 'Toto je zázemie nášho servera a hostia sem nesmú. Tu je však všetko otvorené:'],
        404 => ['title' => 'Taká stránka tu nie je', 'text' => 'Na tejto frekvencii počuť iba šum. Možno hľadáte jednu z týchto stránok:'],
        'code' => 'Chyba %d',
        'home' => 'Úvodná stránka',
        'scale' => [200 => 'čistý príjem', 403 => 'zázemie', 404 => 'šum', 500 => 'porucha'],
    ],

    'footer' => [
        'text' => 'Slobodný softvér, GNU GPL 3 alebo novšia. Copyright © 2026 Jakub Górny a prispievatelia.',
        'cookies' => 'Tento web nepoužíva cookies a nič nepočíta.',
        'thanks' => 'Zoznam staníc: Radio-Browser.info. Písmo: Radio Canada, stvorené pre rádio.',
        'issues' => 'Nahlásiť problém',
        'mail' => 'Napíšte nám:',
        'label' => 'Päta stránky',
    ],
];
