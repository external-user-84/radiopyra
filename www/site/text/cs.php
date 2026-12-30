<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - lehké internetové rádio pro Windows, Linux a macOS',
    'description' => 'Přehrávač internetových rádií zdarma: přes 60 000 stanic, hledání už při psaní, nahrávání, bez reklam a bez sledování. Nástupce programu RadioSure.',
    'skip' => 'Přejít k obsahu',
    'up' => 'Zpět nahoru',
    'menu' => 'Menu',
    'nav' => ['stacje' => 'Stanice', 'funkcje' => 'Funkce', 'prywatnosc' => 'Soukromí', 'pytania' => 'Otázky'],
    'nav_label' => 'Hlavní menu',
    'guide' => 'Návod',
    'get' => 'Stáhnout',
    'language' => 'Jazyk',
    'hint' => ['text' => 'RadioPyra mluví i česky.', 'link' => 'Přejít na českou stránku'],
    'theme' => 'Tmavý motiv',
    'motion' => 'Zastavit animace',

    'hero' => [
        'head' => ['Rádia z celého světa', 'v jednom malém okně'],
        'text' => 'Napíšete název, žánr nebo město, dvakrát kliknete a hraje to. Přes 60 000 internetových stanic v jednom lehkém programu, který je zdarma.',
        'button' => ['windows' => 'Stáhnout pro Windows', 'linux' => 'Stáhnout pro Linux', 'macos' => 'Stáhnout pro macOS', '' => 'Zobrazit soubory ke stažení'],
        'source' => 'Zdrojový kód',
        'note' => 'Verze %s, %s MB. Bez účtu, bez reklam, bez sledování.',
        'note_plain' => 'Pro Windows, Linux a macOS. Bez účtu, bez reklam, bez sledování.',
        'window' => 'Okno programu RadioPyra: vyhledávací pole s napsaným „český rozhlas“, seznam nalezených stanic, zvukové spektrum a tlačítka přehrávání.',
        'poke' => 'Polechtat pyru',
        'card' => 'Bezplatný přehrávač rádia s otevřeným kódem pro Windows, Linux a macOS',
    ],

    'stations' => [
        'head' => 'Je tu i vaše stanice?',
        'text' => 'Tohle je stejný seznam, jaký používá i program: %s stanic ze %s zemí. Poslední obnovení: %s, %s.',
        'today' => 'dnes',
        'earlier' => '%s',
        'label' => 'Název, žánr, město nebo země',
        'search' => 'Hledat',
        'try' => 'Například:',
        'examples' => ['Brno', 'jazz', 'reggae Jamajka', 'SomaFM', 'Island'],
        'random' => 'Překvapte mě',
        'popular' => 'Právě oblíbené v Česku',
        'found' => 'Nalezeno: %s',
        'none' => 'Nic takového tu není. Zkuste méně slov nebo kratší.',
        'offline' => 'Seznam stanic je momentálně nedostupný. Zkuste to za pár minut.',
        'play' => 'Přehrát: %s',
        'only_app' => 'hraje v programu',
        'rate' => '%s kb/s',
        'note' => 'Prohlížeč se připojuje přímo ke stanici. Některé vysílají způsobem, se kterým si poradí jen program.',
    ],

    'player' => [
        'label' => 'Přehrávač',
        'stop' => 'Zastavit',
        'volume' => 'Hlasitost',
        'loading' => 'Připojuji se',
        'playing' => 'Hraje',
        'failed' => 'Tuhle stanici prohlížeč nepřehraje. Program možná ano.',
        'drawing' => 'Vybírám stanici',
    ],

    'features' => [
        'head' => 'Malé okno, které toho hodně umí',
        'compact' => ['Sbalí se do proužku', 'Šipka v rohu schová seznam a zůstane jen přehrávač. Může být pořád navrchu, zatímco děláte něco jiného.', 'Okno sbalené jen na přehrávač při nahrávání stanice.'],
        'recording' => ['Nahraje, co právě hraje', 'Přesně tak, jak to stanice vysílá, nebo do MP3 s údaji o skladbě. Nahrávku rozdělí na skladby a začne od začátku té, která právě hraje. Krátké znělky a skladby, které už máte, vynechá.', 'Možnosti nahrávání: složka, název souboru, dělení na skladby, ukládání do MP3.'],
        'equalizer' => ['Ekvalizér pro vaše reproduktory', 'Pět posuvníků, hotová nastavení a místo na vaše vlastní. A k tomu plynulý přechod z jedné stanice na druhou.', 'Okno ekvalizéru s pěti posuvníky.'],
        'themes' => ['Světlý, nebo tmavý', 'Motiv se může řídit systémem. Potáhněte posuvník a porovnejte.', 'Jak velká část okna se ukáže v tmavém motivu', 'Stejné okno programu RadioPyra ve světlém a tmavém motivu.'],
        'more' => 'A to není všechno',
        'list' => [
            ['Oblíbené ve skupinách', 'V pořadí, jaké si určíte, s exportem a importem.'],
            ['Historie skladeb', 'Co to včera večer hráli? Napište kousek názvu.'],
            ['Obaly alb', 'V okně programu i v systémovém panelu médií.'],
            ['Klávesy', 'Multimediální klávesy a zkratky, které fungují, i když je okno skryté.'],
            ['Časovač vypnutí', 'Usnete u rádia a ono samo ztichne.'],
            ['Vlastní stanice', 'Adresa ze schránky nebo soubor M3U, PLS, ASX či URL přetažený na okno.'],
            ['Firemní síť', 'Proxy server ze systému, nebo vlastní: HTTP i SOCKS5, také s heslem.'],
            ['Na flash disku', 'Přenosná verze si nastavení a oblíbené nosí s sebou.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Chybí vám RadioSure?',
        'text' => 'Tady se budete cítit jako doma. RadioPyra má stejně malé klasické okno a při prvním spuštění převezme vaše oblíbené, historii i nastavení. Je to nezávislý projekt, napsaný úplně od začátku.',
    ],

    'light' => [
        'head' => 'Na bramboru lehounká',
        'big' => ['17 MB', 'vlastní paměti jí při hraní stačí'],
        'rest' => [
            ['10 MB', 'má instalátor pro Windows'],
            ['0,2 s', 'uplyne od kliknutí do otevření okna'],
            ['2 %', 'výkonu jednoho jádra procesoru jí stačí na pozadí'],
        ],
        'note' => 'Měřeno ve Windows 11. Je to malý program napsaný v jazyce Rust, ne webová stránka převlečená za aplikaci.',
    ],

    'privacy' => [
        'head' => 'Nikdo se nedozví, co posloucháte',
        'text' => 'Žádný účet, žádné statistiky, žádný identifikátor. Tady jsou všechna místa, ke kterým se program připojuje:',
        'columns' => ['Kam', 'Proč', 'Dá se to vypnout?'],
        'rows' => [
            ['Stanice, kterou posloucháte', 'Bez ní by to nebylo rádio.', 'Stačí zastavit přehrávání'],
            ['radiopyra.com', 'Čerstvý seznam stanic a zpráva o nové verzi.', 'Ano'],
            ['GitHub', 'Nová verze, když kliknete na „Aktualizovat nyní“.', 'Ano'],
            ['MusicBrainz a Cover Art Archive', 'Obal ke skladbě, která právě hraje.', 'Ano'],
            ['Web stanice', 'Její logo, když otevřete podrobnosti o stanici.', 'Ano'],
        ],
        'more' => 'Úplné zásady ochrany soukromí, i pro tento web',
    ],

    'story' => [
        'head' => 'Proč brambora?',
        'text' => [
            'V polské Poznani a okolí říkají bramboře <i lang="pl">pyra</i>. Je obyčejná, domácká a hodí se ke všemu, a takový by měl být i přehrávač rádia.',
            'Zbytek už přišel sám. Seznam stanic je čerstvá úroda: každou noc ve 4:17 ji vykopeme a zabalíme do souboru <code>fresh.pyra</code>. Vaše oblíbené a historie odpočívají ve sklepě (polsky piwnica), tedy v souboru <code>piwnica.pyra</code>. Tak jako brambory v zimě.',
            'Klikněte na pyru. V okně „O programu“ dělá totéž a ještě tancuje do rytmu basů.',
        ],
    ],

    'download' => [
        'title' => 'Stáhnout',
        'description' => 'Stáhněte si program RadioPyra pro Windows 10 a 11, Linux a macOS. Zdarma, s otevřeným kódem, soubory přímo z GitHubu.',
        'head' => 'Stáhnout RadioPyra',
        'text' => 'Verze %s ze dne %s. Soubory jsou na GitHubu a vznikají tam všem na očích, přímo ze zdrojového kódu.',
        'beta' => 'Tohle je beta: všechno funguje a před verzí 1.0 sbíráme připomínky.',
        'soon' => 'Soubory najdete na GitHubu, na stránce s vydáními.',
        'files' => [
            'windows' => ['Windows 10 a 11', 'Instalátor. Práva správce nejsou potřeba.'],
            'portable' => ['Windows bez instalace', 'Rozbalte, třeba na flash disk, a spusťte radiopyra.exe.'],
            'linux' => ['Linux, 64bitový', 'AppImage. Ve vlastnostech souboru ho povolte spouštět jako program. Ubuntu 22.04, Mint 21, Debian 12 a novější.'],
            'macos' => ['macOS', 'Procesory Apple, M1 a novější. Přetáhněte program do složky Aplikace.'],
        ],
        'yours' => 'Váš systém',
        'verb' => 'Stáhnout',
        'size' => '%s MB',
        'scan' => 'poplach hlásí %d z %d antivirových programů',
        'scan_clean' => 'žádný z %2$d antivirových programů nehlásí poplach',
        'all' => 'Všechna vydání a seznam změn',
        'warn' => [
            'head' => 'Varování Windows nebo macOS při prvním spuštění',
            'text' => [
                'Soubory zatím nemají podpis vydavatele a systémy se pak ptají, jestli to myslíte vážně. Ve Windows klikněte na „Další informace“ a potom na „Přesto spustit“. Na Macu otevřete Nastavení systému, Soukromí a zabezpečení a klikněte na „Přesto otevřít“.',
                'O podpis žádáme SignPath Foundation, která projekty s otevřeným kódem podepisuje zdarma.',
            ],
            'link' => 'Zásady podepisování kódu',
        ],
        'sums' => ['head' => 'Kontrolní součty SHA-256', 'text' => 'Pro ty, kdo si ověřují, že soubor dorazil celý a nedotčený.'],
    ],

    'faq' => [
        'head' => 'Otázky a odpovědi',
        'list' => [
            ['Kolik to stojí?', 'Nic. RadioPyra je svobodný software pod licencí GNU GPL 3 nebo novější. Nemá reklamy ani placenou verzi a nesbírá žádná data.'],
            ['Odkud jsou stanice? Moje chybí.', 'Z <a href="https://www.radio-browser.info">Radio-Browser.info</a>, otevřeného katalogu, který tvoří posluchači. Přidejte tam svou stanici a RadioPyra si ji příští noc vezme. V programu si také můžete přidat libovolnou adresu jen pro sebe.'],
            ['Jsou ty soubory bezpečné?', 'Ověřit si to může každý. Soubory sestavuje GitHub přímo z veřejného kódu a jejich kontrolní součty najdete <a href="#pobierz">pod seznamem souborů</a>. Podpis vydavatele zatím nemají, takže před nimi některé antivirové programy můžou varovat. Nové soubory bez podpisu někdy označí až příliš horlivě: hodnotí je automaticky, aniž by rozpoznaly známý virus. Pokud vás instalátor znepokojuje, vezměte si verzi bez instalace. Je to stejný program.'],
            ['Je to RadioSure?', 'Ne. RadioSure se už nevyvíjí a RadioPyra je samostatný program napsaný od začátku. Vypadá povědomě a umí převzít vaše oblíbené, historii i nastavení.'],
            ['Umí program můj jazyk?', 'Dost možná: zná jich 17. Při prvním spuštění se řídí jazykem systému a v nabídce ho můžete kdykoli změnit. Přidat jazyk nebo opravit překlad může každý, <a href="{repo}/blob/main/CONTRIBUTING.md#translations">tady je návod</a>.'],
            ['Kolik dat rádio spotřebuje?', 'Stanice s datovým tokem 128 kb/s asi 58 MB za hodinu. Seznam stanic má asi 9 MB a stahuje se nejvýš jednou denně.'],
            ['Smím rádio nahrávat?', 'Nahrávky jsou pro vaši vlastní potřebu. Co přesně je dovoleno, záleží na autorském právu ve vaší zemi.'],
            ['Bude verze pro telefon?', 'Zatím ne. RadioPyra je program pro počítače a u toho zůstává.'],
            ['Něco nefunguje. Kde to nahlásím?', '<a href="{repo}/issues/new/choose">Založte hlášení na GitHubu</a> nebo napište e-mail: {mail}. Často pomůže i <a href="{guide#when-something-does-not-work}">kapitola o potížích</a> v návodu.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Návod', 'description' => 'Návod k programu RadioPyra: instalace, hledání a přehrávání stanic, oblíbené, nahrávání, klávesové zkratky, řešení potíží.'],
        'changelog' => ['title' => 'Co je nového', 'description' => 'Co se změnilo v jednotlivých verzích programu RadioPyra.'],
        'privacy' => ['title' => 'Soukromí', 'description' => 'Kam se program RadioPyra připojuje a co si ukládá web radiopyra.com. Ve zkratce: žádné statistiky, žádné cookies, žádné účty.'],
        'signing' => ['title' => 'Zásady podepisování kódu', 'description' => 'Jak se podepisují soubory programu RadioPyra: co se podepisuje, kdo to schvaluje a jak soubory vznikají.'],
        'contents' => 'Na této stránce',
        'only_english' => 'Tento text je k dispozici jen v angličtině.',
    ],

    'missing' => [
        403 => ['title' => 'Tudy cesta nevede', 'text' => 'Tohle je zázemí našeho serveru a hosté sem nesmějí. Tady je ale všechno otevřené:'],
        404 => ['title' => 'Taková stránka tu není', 'text' => 'Na této frekvenci je slyšet jen šum. Možná hledáte jednu z těchto stránek:'],
        'code' => 'Chyba %d',
        'home' => 'Úvodní stránka',
        'scale' => [200 => 'čistý příjem', 403 => 'zázemí', 404 => 'šum', 500 => 'porucha'],
    ],

    'footer' => [
        'text' => 'Svobodný software, GNU GPL 3 nebo novější. Copyright © 2026 Jakub Górny a přispěvatelé.',
        'cookies' => 'Tento web nepoužívá cookies a nic nepočítá.',
        'thanks' => 'Seznam stanic: Radio-Browser.info. Písmo: Radio Canada, stvořené pro rádio.',
        'issues' => 'Nahlásit problém',
        'mail' => 'Napište nám:',
        'label' => 'Zápatí',
    ],
];
