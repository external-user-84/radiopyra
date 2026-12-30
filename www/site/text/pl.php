<?php

// The texts of the website. How to translate them: www/README.md,
// "How to add a language". %s, %d and {words in braces} are filled in by the
// program: leave them as they are.
return [
    'title' => 'RadioPyra - lekkie radio internetowe na Windows, Linux i macOS',
    'description' => 'Darmowy odtwarzacz radia internetowego: ponad 60 000 stacji, szukanie w trakcie pisania, nagrywanie, bez reklam i śledzenia. Następca RadioSure.',
    'skip' => 'Przejdź do treści',
    'up' => 'Wróć na górę',
    'menu' => 'Menu',
    'nav' => ['stacje' => 'Stacje', 'funkcje' => 'Funkcje', 'prywatnosc' => 'Prywatność', 'pytania' => 'Pytania'],
    'nav_label' => 'Główne menu',
    'guide' => 'Instrukcja',
    'get' => 'Pobierz',
    'language' => 'Język',
    'hint' => ['text' => 'RadioPyra mówi też po polsku.', 'link' => 'Przejdź na polską stronę'],
    'theme' => 'Ciemny motyw',
    'motion' => 'Zatrzymaj animacje',

    'hero' => [
        'head' => ['Radio z całego świata', 'w małym oknie'],
        'text' => 'Wpisujesz nazwę, gatunek albo miasto, klikasz dwa razy i gra. Ponad 60 000 stacji radia internetowego w lekkim, darmowym programie.',
        'button' => ['windows' => 'Pobierz na Windows', 'linux' => 'Pobierz na Linux', 'macos' => 'Pobierz na macOS', '' => 'Zobacz wersje do pobrania'],
        'source' => 'Kod źródłowy',
        'note' => 'Wersja %s, %s MB. Bez konta, reklam i śledzenia.',
        'note_plain' => 'Na Windows, Linux i macOS. Bez konta, reklam i śledzenia.',
        'window' => 'Okno RadioPyra: pole szukania z wpisanym „polskie radio”, lista znalezionych stacji, spektrum dźwięku i przyciski odtwarzania.',
        'poke' => 'Połaskocz pyrę',
        'card' => 'Darmowy i otwarty odtwarzacz radia na Windows, Linux i macOS',
    ],

    'stations' => [
        'head' => 'Jest tu Twoja stacja?',
        'text' => 'To ta sama lista, z której korzysta program: %s stacji z %s krajów, ułożona na nowo %s o %s.',
        'today' => 'dziś',
        'earlier' => '%s',
        'label' => 'Nazwa, gatunek, miasto albo kraj',
        'search' => 'Szukaj',
        'try' => 'Na przykład:',
        'examples' => ['Poznań', 'jazz', 'reggae Jamajka', 'SomaFM', 'Islandia'],
        'random' => 'Wylosuj stację',
        'popular' => 'Teraz popularne w Polsce',
        'found' => 'Znalezione: %s',
        'none' => 'Nic takiego nie ma. Spróbuj krócej albo bez miasta.',
        'offline' => 'Lista stacji jest chwilowo niedostępna. Spróbuj za kilka minut.',
        'play' => 'Włącz: %s',
        'only_app' => 'gra w programie',
        'rate' => '%s kb/s',
        'note' => 'Przeglądarka łączy się prosto ze stacją. Niektóre nadają w sposób, z którym radzi sobie tylko program.',
    ],

    'player' => [
        'label' => 'Odtwarzacz',
        'stop' => 'Zatrzymaj',
        'volume' => 'Głośność',
        'loading' => 'Łączę ze stacją',
        'playing' => 'Gra',
        'failed' => 'Tej stacji przeglądarka nie zagra. W programie może się udać.',
        'drawing' => 'Losuję stację',
    ],

    'features' => [
        'head' => 'Małe okno, które dużo potrafi',
        'compact' => ['Zwija się do paska', 'Strzałka w rogu chowa listę i zostaje sam odtwarzacz. Może stać zawsze na wierzchu, gdy robisz coś innego.', 'Okno zwinięte do samego odtwarzacza w trakcie nagrywania stacji.'],
        'recording' => ['Nagrywa to, co leci', 'Dokładnie tak, jak nadaje stacja, albo do MP3 z opisem utworu. Dzieli nagranie na utwory i zaczyna od początku tego, który właśnie gra. Krótkie wstawki i utwory, które już masz, pominie.', 'Opcje nagrywania: folder, nazwa pliku, podział na utwory, zapis do MP3.'],
        'equalizer' => ['Korektor pod Twój głośnik', 'Pięć suwaków, gotowe ustawienia i miejsce na własne. Do tego płynne przejście między stacjami.', 'Okno korektora z pięcioma suwakami.'],
        'themes' => ['Jasno albo ciemno', 'Motyw może iść za systemem. Przesuń suwak i porównaj.', 'Ile okna pokazać w ciemnym motywie', 'To samo okno RadioPyra w jasnym i ciemnym motywie.'],
        'more' => 'Jest tu też',
        'list' => [
            ['Ulubione z grupami', 'Z własną kolejnością, eksportem i importem.'],
            ['Historia utworów', 'Co to grało wczoraj wieczorem? Wpisz kawałek tytułu.'],
            ['Okładki', 'W oknie programu i w panelu multimediów systemu.'],
            ['Klawisze', 'Multimedialne i skróty, które działają, gdy okno jest schowane.'],
            ['Wyłącznik czasowy', 'Zasypiasz przy radiu, a ono samo cichnie.'],
            ['Własne stacje', 'Adres ze schowka albo plik M3U, PLS, ASX lub URL przeciągnięty na okno.'],
            ['Sieć w pracy', 'Proxy z systemu albo własne: HTTP i SOCKS5, także z hasłem.'],
            ['Wersja na pendrive', 'Ustawienia i ulubione jadą razem z programem.'],
        ],
    ],

    'radiosure' => [
        'head' => 'Brakuje Ci RadioSure?',
        'text' => 'Tu poczujesz się jak w domu. RadioPyra ma to samo małe, klasyczne okno, a przy pierwszym uruchomieniu przeniesie Twoje ulubione, historię i ustawienia. To niezależny projekt, napisany od zera.',
    ],

    'light' => [
        'head' => 'Lekka jak na pyrę',
        'big' => ['17 MB', 'tyle własnej pamięci zajmuje w trakcie grania'],
        'rest' => [
            ['10 MB', 'ma instalator dla Windows'],
            ['0,2 s', 'mija od kliknięcia do okna na ekranie'],
            ['2%', 'jednego rdzenia procesora wystarcza jej w tle'],
        ],
        'note' => 'Zmierzone w Windows 11. To mały program napisany w Ruście, a nie strona internetowa udająca aplikację.',
    ],

    'privacy' => [
        'head' => 'Nikt się nie dowie, czego słuchasz',
        'text' => 'Nie ma konta, statystyk ani identyfikatorów. To pełna lista miejsc, z którymi łączy się program:',
        'columns' => ['Dokąd', 'Po co', 'Można wyłączyć?'],
        'rows' => [
            ['Stacja, której słuchasz', 'Bez tego nie byłoby radia.', 'Wystarczy nacisnąć stop'],
            ['radiopyra.com', 'Świeża lista stacji i wiadomość o nowej wersji.', 'Tak'],
            ['GitHub', 'Nowa wersja, gdy klikniesz „Zaktualizuj teraz”.', 'Tak'],
            ['MusicBrainz i Cover Art Archive', 'Okładka utworu, który właśnie leci.', 'Tak'],
            ['Strona stacji', 'Jej logo, gdy otworzysz szczegóły stacji.', 'Tak'],
        ],
        'more' => 'Cała polityka prywatności, także tej strony',
    ],

    'story' => [
        'head' => 'Skąd ta pyra?',
        'text' => [
            'Pyra to w Poznaniu i okolicach po prostu ziemniak. Zwykły, swojski i pasuje do wszystkiego, czyli taki, jaki powinien być odtwarzacz radia.',
            'Reszta sama się potoczyła. Lista stacji to świeże pyry: wykopujemy je każdej nocy o 4:17 i pakujemy do pliku <code>fresh.pyra</code>. Ulubione i historia leżą w piwnicy, w pliku <code>piwnica.pyra</code>, jak to pyry na zimę.',
            'Kliknij ją. W oknie „O programie” robi to samo i tańczy do basów.',
        ],
    ],

    'download' => [
        'title' => 'Pobierz',
        'description' => 'Pobierz RadioPyra na Windows 10 i 11, Linux i macOS. Darmowy program z otwartym kodem, pliki prosto z GitHuba.',
        'head' => 'Pobierz RadioPyra',
        'text' => 'Wersja %s z %s. Pliki leżą na GitHubie i powstają tam na oczach wszystkich, prosto z kodu źródłowego.',
        'beta' => 'To wersja beta: wszystko już działa, zbieramy uwagi przed 1.0.',
        'soon' => 'Pliki znajdziesz na stronie wydań w serwisie GitHub.',
        'files' => [
            'windows' => ['Windows 10 i 11', 'Instalator. Nie potrzebuje uprawnień administratora.'],
            'portable' => ['Windows bez instalacji', 'Rozpakuj, choćby na pendrive, i uruchom radiopyra.exe.'],
            'linux' => ['Linux 64-bitowy', 'AppImage. We właściwościach pliku pozwól uruchamiać go jako program. Ubuntu 22.04, Mint 21, Debian 12 i nowsze.'],
            'macos' => ['macOS', 'Procesory Apple, czyli M1 i nowsze. Przeciągnij program do folderu Aplikacje.'],
        ],
        'yours' => 'Twój system',
        'verb' => 'Pobierz',
        'size' => '%s MB',
        'scan' => 'ostrzega %d z %d programów antywirusowych',
        'scan_clean' => 'żaden z %2$d programów antywirusowych nie ostrzega',
        'all' => 'Wszystkie wydania i lista zmian',
        'warn' => [
            'head' => 'Windows albo macOS ostrzega przy pierwszym uruchomieniu',
            'text' => [
                'Pliki nie mają jeszcze podpisu wydawcy, a systemy pytają wtedy, czy na pewno. W Windows kliknij „Więcej informacji”, potem „Uruchom mimo to”. Na Macu wejdź w Ustawienia systemowe, Prywatność i ochrona, i kliknij „Otwórz mimo to”.',
                'Staramy się o bezpłatny podpis dla projektów z otwartym kodem od SignPath Foundation.',
            ],
            'link' => 'Zasady podpisywania plików',
        ],
        'sums' => ['head' => 'Sumy kontrolne SHA-256', 'text' => 'Dla tych, którzy sprawdzają, czy plik dotarł cały i nietknięty.'],
    ],

    'faq' => [
        'head' => 'Pytania i odpowiedzi',
        'list' => [
            ['Ile to kosztuje?', 'Nic. RadioPyra jest wolnym oprogramowaniem na licencji GNU GPL 3 lub nowszej. Nie ma reklam, wersji płatnej ani zbierania danych.'],
            ['Skąd są stacje? Mojej brakuje.', 'Z otwartego katalogu <a href="https://www.radio-browser.info">Radio-Browser.info</a>, który tworzą słuchacze. Dodaj tam swoją stację, a RadioPyra weźmie ją następnej nocy. W samym programie możesz też dodać dowolny adres tylko dla siebie.'],
            ['Czy te pliki są bezpieczne?', 'Każdy może to sprawdzić. Pliki buduje GitHub, prosto z publicznego kodu, a ich sumy kontrolne są <a href="#pobierz">pod listą plików</a>. Nie mają jeszcze podpisu wydawcy, więc niektóre programy antywirusowe mogą przed nimi ostrzegać. Nowe pliki bez podpisu bywają oznaczane na wyrost: antywirus ocenia je automatycznie, choć nie rozpoznał znanego wirusa. Jeśli instalator Cię niepokoi, weź wersję bez instalacji. To ten sam program.'],
            ['Czy to jest RadioSure?', 'Nie. RadioSure nie jest już rozwijane, a RadioPyra to osobny program napisany od zera. Wygląda znajomo i umie przenieść Twoje ulubione, historię oraz ustawienia.'],
            ['Czy program zna mój język?', 'Całkiem możliwe, bo zna ich 17. Przy pierwszym uruchomieniu wybiera język systemu, a w menu zmienisz go, kiedy chcesz. Każdy może dodać nowy język albo poprawić tłumaczenie: <a href="{repo}/blob/main/CONTRIBUTING.md#translations">tu piszemy, jak to zrobić</a>.'],
            ['Ile internetu zużywa radio?', 'Stacja nadająca 128 kb/s to ok. 58 MB na godzinę. Lista stacji to ok. 9 MB, pobierane najwyżej raz dziennie.'],
            ['Czy wolno nagrywać radio?', 'Nagrania są do użytku własnego. Co dokładnie wolno, zależy od prawa autorskiego w Twoim kraju.'],
            ['Będzie wersja na telefon?', 'Na razie nie. RadioPyra jest programem na komputer i na tym się skupia.'],
            ['Coś nie działa. Gdzie to zgłosić?', '<a href="{repo}/issues/new/choose">Załóż zgłoszenie na GitHubie</a>, może być po polsku, albo napisz e-mail: {mail}. Często pomaga też <a href="{guide#when-something-does-not-work}">rozdział „Gdy coś nie działa”</a> w instrukcji.'],
        ],
    ],

    'pages' => [
        'guide' => ['title' => 'Instrukcja', 'description' => 'Instrukcja RadioPyra: instalacja, szukanie i słuchanie stacji, ulubione, nagrywanie, skróty klawiaturowe, gdy coś nie działa.'],
        'changelog' => ['title' => 'Co nowego', 'description' => 'Lista zmian w kolejnych wersjach RadioPyra.'],
        'privacy' => ['title' => 'Prywatność', 'description' => 'Z czym łączy się program RadioPyra i co zapisuje strona radiopyra.com. Krótko: bez statystyk, ciasteczek i kont.'],
        'signing' => ['title' => 'Podpisywanie plików', 'description' => 'Zasady podpisywania plików RadioPyra: co jest podpisywane, kto to zatwierdza i jak powstają pliki.'],
        'contents' => 'Na tej stronie',
        'only_english' => 'Ten tekst jest dostępny tylko po angielsku.',
    ],

    'missing' => [
        403 => ['title' => 'Tu nie wejdziesz', 'text' => 'To zaplecze naszego serwera, dla gości zamknięte. Za to tutaj wszystko jest otwarte:'],
        404 => ['title' => 'Tej strony nie ma', 'text' => 'Na tej częstotliwości słychać tylko szum. Może szukasz czegoś z tej listy:'],
        'code' => 'Błąd %d',
        'home' => 'Strona główna',
        'scale' => [200 => 'wszystko gra', 403 => 'zaplecze', 404 => 'szum', 500 => 'awaria'],
    ],

    'footer' => [
        'text' => 'Wolne oprogramowanie, GNU GPL 3 lub nowsza. Copyright © 2026 Jakub Górny i współtwórcy.',
        'cookies' => 'Ta strona nie używa ciasteczek i niczego nie liczy.',
        'thanks' => 'Lista stacji: Radio-Browser.info. Kroje pisma: Radio Canada, zrobione dla radia.',
        'issues' => 'Zgłoś błąd',
        'mail' => 'Napisz do nas:',
        'label' => 'Stopka',
    ],
];
