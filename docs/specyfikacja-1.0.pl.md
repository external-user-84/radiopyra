# RadioPyra 1.0 – specyfikacja

Wersja dokumentu: 0.1 (szkic do akceptacji), 2026-11-30.
Powiązane: `decyzje.md` (D1–D7), `spike-raport.pl.md`, `baza-stacji.pl.md`.

Oznaczenia priorytetów: **M** = musi być w 1.0, **S** = powinno być w 1.0 (wypada tylko przy poważnych kłopotach), **C** = może być w 1.0 (jeśli starczy czasu), **P** = później (po 1.0).

---

## 1. Cel i zasady

RadioPyra to lekki, szybki odtwarzacz radia internetowego na Windows, Linux i macOS. Ma być naturalnym następcą RadioSure: ten sam duch, czyli tysiące stacji pod ręką, natychmiastowe wyszukiwanie i nagrywanie, ale współcześnie, bezpiecznie i otwarcie.

Zasady, które rozstrzygają spory przy projektowaniu:

1. **Lekkość.** Start poniżej 1 s, wyszukiwanie „w trakcie pisania”, niskie zużycie pamięci i procesora. Każda funkcja, która spowalnia start, idzie do tła.
2. **Słuchanie bez przeszkód.** Jedno kliknięcie i gra. Żadnych kont, reklam ani ekranów powitalnych poza pierwszym uruchomieniem.
3. **Prywatność.** Zero telemetrii. Wszystko, co wysyła dane poza pobieranie strumieni i bazy, jest wyłączone domyślnie i opisane.
4. **Bezpieczeństwo.** Podpisane aktualizacje bazy i programu, HTTPS z weryfikacją przez system, żadnego kodu pobieranego z sieci.
5. **Odporność.** Zła stacja nie może zawiesić ani wyłączyć programu. Każdy błąd ma czytelny komunikat.
6. **Szacunek dla danych użytkownika.** Ulubione, historia i własne stacje są w osobnym pliku (`piwnica.pyra`) i żadna aktualizacja ich nie dotyka. Łatwy eksport i import.

## 2. Zakres w skrócie

| Obszar | 1.0 | Później |
|---|---|---|
| Wyszukiwanie i przeglądanie | pełne (M) | wyszukiwanie „na żywo” w API Radio-Browser |
| Odtwarzanie | pełne, crossfade, wyłącznik czasowy (M); korektor (S); spektrum (C) | normalizacja głośności |
| Metadane | tytuł utworu, historia utworów, kopiowanie (M); okładki (S) | teksty piosenek |
| Ulubione, historia, własne stacje | M | grupy ulubionych (S), synchronizacja między komputerami |
| Import z RadioSure | ulubione, historia, filtry, własne stacje (M) | – |
| Nagrywanie | bezpośredni zapis, podział na utwory, nazwy z tytułów (M); tagi (S); pomijanie reklam i duplikatów (S) | przekodowanie do MP3, harmonogram nagrań |
| Integracja z systemem | zasobnik, powiadomienia, klawisze multimedialne, jedna instancja, parametry wiersza poleceń (M); globalne skróty, autostart (S) | Jump List / menu Docka |
| Wygląd | motyw jasny i ciemny, widok kompaktowy i rozszerzony (M); motywy użytkownika (C) | edytor motywów |
| Języki | polski i angielski (M) | tłumaczenia społeczności |
| Aktualizacje | baza: codziennie (M); program: powiadomienie (M), instalacja jednym kliknięciem (S) | aktualizacje różnicowe bazy |
| Platformy | Windows 10/11 x64 (M), Linux x64 (M), macOS Apple Silicon i Intel (S) | ARM Linux, Windows ARM |

Świadomie **poza zakresem**: konta użytkowników, rejestracja i klucze licencyjne (projekt jest GPL), linki afiliacyjne (Amazon), scraping wyszukiwarek, podcasty, telewizja i wideo.

---

## 3. Wymagania funkcjonalne

### F1. Wyszukiwanie i przeglądanie stacji

| ID | Wymaganie | Prio |
|---|---|---|
| F1.1 | Pole wyszukiwania filtruje listę **w trakcie pisania** (wynik ≤ 50 ms dla całej bazy). Szuka po nazwie, gatunkach, kraju i języku; ignoruje polskie znaki i akcenty; dopasowuje początki słów. | M |
| F1.2 | Historia wyszukiwań: ostatnie 20 fraz w rozwijanym polu, z możliwością usunięcia pojedynczej i całej historii. | M |
| F1.3 | Filtry: kraj, gatunek (tag), język, kodek. Lista wartości z licznikami (np. „Polska (662)”), najczęstsze na górze. | M |
| F1.4 | Lista wyników z kolumnami: nazwa, kraj (flaga + kod), gatunki, język, kodek, bitrate. Sortowanie po kolumnie, domyślnie trafność, a bez frazy popularność. Licznik „Znaleziono: N stacji”. | M |
| F1.5 | Lista płynnie przewija 50 000 pozycji (wirtualizacja); pełna obsługa klawiaturą: strzałki, Enter = graj, F = ulubione, Ctrl+F = szukaj. | M |
| F1.6 | Przełącznik „tylko moje stacje” i „tylko ulubione”. | M |
| F1.7 | Szczegóły stacji: logo (z bazy, pobierane leniwie i cache'owane), strona WWW, wszystkie adresy, gatunki, data ostatniego sprawdzenia. | S |
| F1.8 | Stacje oznaczone w bazie jako HLS lub o nietypowym kodeku są normalnie odtwarzane (FFmpeg); nie ma osobnego oznaczenia. | M |

### F2. Odtwarzanie

| ID | Wymaganie | Prio |
|---|---|---|
| F2.1 | Graj/Stop, poprzednia/następna stacja (w obrębie bieżącej listy: wyników, ulubionych albo historii). | M |
| F2.2 | Głośność (suwak, kółko myszy, klawisze), wyciszenie. Głośność pamiętana między uruchomieniami. | M |
| F2.3 | **Crossfade** przy zmianie stacji (0–5 s, domyślnie 1,5 s), z możliwością wyłączenia. | M |
| F2.4 | Status: łączenie / buforowanie (z procentem) / gra / błąd. Czas od startu słuchania. | M |
| F2.5 | **Automatyczne ponowne łączenie** po zerwaniu (5 prób z rosnącą przerwą, potem co 30 s przez godzinę); przy braku sieci czeka na jej powrót. | M |
| F2.6 | Przy błędzie adresu podstawowego próbuje kolejno adresu alternatywnego i dodatkowych źródeł stacji. | M |
| F2.7 | Wybór urządzenia wyjściowego (lista urządzeń systemu, „domyślne systemowe” śledzi zmiany np. podłączenie słuchawek). | M |
| F2.8 | **Wyłącznik czasowy**: 5, 10, 15, 30, 45, 60, 90, 120 min lub „po bieżącym utworze”; łagodne wyciszenie przez ostatnie 30 s. | M |
| F2.9 | Korektor: wył., presety (Jazz, Pop, Rock, Klasyka, Mowa) i 5 suwaków własnych. | S |
| F2.10 | Wizualizacja spektrum w oknie (do wyłączenia, nie zużywa CPU, gdy okno jest schowane). | C |
| F2.11 | Odtwarzanie adresu wklejonego lub przeciągniętego na okno (URL, plik .pls/.m3u/.m3u8/.asx). | M |
| F2.12 | Zapamiętanie ostatniej stacji; opcja „graj po uruchomieniu”. | M |

### F3. Metadane i utwory

| ID | Wymaganie | Prio |
|---|---|---|
| F3.1 | Wyświetlanie bieżącego tytułu („wykonawca – tytuł”) z ICY/Vorbis/WMA/HLS ID3; poprawne polskie znaki (UTF-8 i Windows-1250/1252). | M |
| F3.2 | **Historia utworów** z godzinami: dla bieżącej sesji i zapisywana (ostatnie 1000), z wyszukiwaniem. | M |
| F3.3 | Kopiuj tytuł / kopiuj adres stacji do schowka. | M |
| F3.4 | „Szukaj utworu”: otwiera wyszukiwanie w przeglądarce (do wyboru: YouTube, Spotify, Tidal, DuckDuckGo). Bez linków afiliacyjnych. | S |
| F3.5 | Okładka bieżącego utworu z MusicBrainz + Cover Art Archive (oficjalne, otwarte API; cache lokalny; do wyłączenia). | S |
| F3.6 | Powiadomienie systemowe przy zmianie utworu (do wyłączenia, domyślnie wyłączone). | M |

### F4. Ulubione, historia, własne stacje (`piwnica.pyra`)

| ID | Wymaganie | Prio |
|---|---|---|
| F4.1 | Dodaj/usuń z ulubionych (gwiazdka, klawisz F, menu kontekstowe); kolejność ręczna („Przenieś wyżej/niżej”, D15) lub alfabetyczna. | M |
| F4.2 | Ulubione powiązane ze stacją przez UUID z bazy; gdy stacja zniknie z bazy, zostaje w ulubionych z ostatnimi znanymi danymi (oznaczona „poza bazą”). | M |
| F4.3 | Historia stacji: ostatnie 50, z datą; czyszczenie. | M |
| F4.4 | Własne stacje: nazwa*, adresy źródła* (do 5), strona WWW, gatunki, kraj, język, opis. Edycja i usuwanie. Własne stacje są wyszukiwane razem z bazą. | M |
| F4.5 | Grupy (foldery) ulubionych. | S |
| F4.6 | Eksport/import ulubionych i własnych stacji: własny format JSON (pełny) oraz M3U/PLS (zgodność z innymi programami). | M |
| F4.7 | **Import z RadioSure** (z lokalnego `RadioSure.xml` i `mystations.rsd`): ulubione, historia, frazy wyszukiwania, własne stacje; dopasowanie do bazy po adresie, a niedopasowane jako własne stacje. Kreator przy pierwszym uruchomieniu, jeśli wykryje RadioSure. | M |
| F4.8 | Kopia zapasowa `piwnica.pyra` przy każdym starcie (ostatnie 5). | M |

### F5. Nagrywanie

| ID | Wymaganie | Prio |
|---|---|---|
| F5.1 | Nagrywanie bieżącej stacji jednym przyciskiem / skrótem; wskaźnik czasu i rozmiaru. | M |
| F5.2 | **Zapis bezpośredni** (bez przekodowania, oryginalna jakość, zerowe CPU) dla MP3, AAC, Ogg, Opus; HLS przez remux FFmpeg. Opcjonalnie **przekodowanie do MP3** (LAME, 128–320 kb/s, z tagami ID3; działa też dla HLS) – D13. | M |
| F5.3 | **Podział na utwory** według zmiany tytułu, z cięciem na granicy ramek; nazwa pliku z szablonu (domyślnie `{artist} - {title}`), bezpieczna dla wszystkich systemów. | M |
| F5.4 | „Nagraj tylko bieżący utwór” (kończy przy zmianie tytułu). | M |
| F5.5 | **Bufor wsteczny**: nagrywanie od początku bieżącego utworu (bufor ostatnich 5 minut w pamięci, do wyłączenia). | S |
| F5.6 | Pomijanie utworów krótszych niż N s (reklamy, domyślnie 90 s) i utworów już nagranych. | S |
| F5.7 | Tagi w plikach (ID3v2 dla MP3, Vorbis comments dla Ogg/Opus): tytuł, wykonawca, stacja, data, komentarz „Recorded by RadioPyra”, okładka (jeśli F3.5). | S |
| F5.8 | Folder nagrań (domyślnie systemowy folder Muzyka/RadioPyra), przycisk „otwórz folder”. | M |
| F5.9 | Brak miejsca lub błąd zapisu zatrzymuje nagrywanie z komunikatem, **nigdy** nie przerywa odtwarzania. | M |
| F5.10 | Nagrywanie w tle bez słuchania (np. jednej stacji, słuchając innej). | P |

### F6. Integracja z systemem

| ID | Wymaganie | Prio |
|---|---|---|
| F6.1 | Ikona w zasobniku / pasku menu z menu (graj/stop, ulubione, wycisz, nagrywaj, pokaż, zakończ) i tytułem w podpowiedzi. Minimalizacja/zamknięcie do zasobnika (opcja). | M |
| F6.2 | **Klawisze multimedialne i systemowy widżet „teraz odtwarzane”** (Windows SMTC, Linux MPRIS, macOS Now Playing) z nazwą stacji, tytułem i okładką. | M |
| F6.3 | Jedna instancja: ponowne uruchomienie pokazuje działające okno i przekazuje parametry. | M |
| F6.4 | Parametry wiersza poleceń: `--play`, `--stop`, `--station <nazwa|uuid>`, `--url <adres>`, `--record`, `--mute`, `--hidden`, `--duration <min>`, `--quit`. | M |
| F6.5 | Globalne skróty klawiszowe (konfigurowalne): graj/stop, następna/poprzednia, głośniej/ciszej, wycisz, nagrywaj, pokaż/ukryj. Domyślnie wyłączone. | S |
| F6.6 | Uruchamianie razem z systemem (opcja, domyślnie wyłączona). | S |
| F6.7 | Wyciszanie przy blokadzie ekranu / uśpieniu (opcja); po wybudzeniu ponowne połączenie. | S |
| F6.8 | Proxy: systemowe (domyślnie) lub ręczne HTTP/SOCKS5 z uwierzytelnianiem (hasło w systemowym magazynie haseł). | S |
| F6.9 | „Zawsze na wierzchu”, nazwa stacji w tytule okna. | M |

### F7. Wygląd i okno

| ID | Wymaganie | Prio |
|---|---|---|
| F7.1 | **Klasyczne okno jak w RadioSure** (D9): stały rozmiar 490×346 z listą stacji i zwinięty 490×100; przełączanie przyciskiem; zapamiętana pozycja. Szczegóły: `todo-wyglad-klasyczny.pl.md`. | M |
| F7.2 | Motyw jasny, ciemny i „jak system” (kolor akcentu usunięty, D15). | M |
| F7.3 | Skalowanie HiDPI, poprawne na wielu monitorach o różnej skali. | M |
| F7.4 | Motywy użytkownika (pliki motywu instalowane przeciągnięciem). | C |
| F7.5 | Dostępność: pełna obsługa klawiaturą, czytniki ekranu (nazwy kontrolek), kontrast WCAG AA w obu motywach. | M |

### F8. Języki

| ID | Wymaganie | Prio |
|---|---|---|
| F8.1 | Interfejs po polsku i angielsku; język systemu domyślnie, zmiana bez restartu. | M |
| F8.2 | Teksty w plikach tłumaczeń (Fluent), gotowe na tłumaczenia społeczności. | M |

### F9. Aktualizacje

| ID | Wymaganie | Prio |
|---|---|---|
| F9.1 | Baza stacji: sprawdzanie przy starcie i co 6 godzin, pobieranie w tle, weryfikacja podpisu, podmiana przy następnym starcie lub od razu, gdy baza nie jest używana (mechanizm gotowy). | M |
| F9.2 | Program: sprawdzanie nowej wersji (podpisany manifest na radiopyra.com), powiadomienie z listą zmian. | M |
| F9.3 | Program: pobranie i instalacja jednym kliknięciem (Windows/macOS); na Linuksie informacja (aktualizacje przez Flatpak/pakiet). | S |
| F9.4 | Możliwość wyłączenia obu sprawdzeń w ustawieniach. | M |

### F10. Ustawienia

Okno ustawień z sekcjami: **Ogólne** (język, start z systemem, graj po uruchomieniu, zasobnik, powiadomienia, aktualizacje), **Odtwarzanie** (urządzenie, crossfade, bufor 2–15 s, korektor), **Nagrywanie** (folder, szablon nazw, podział, bufor wsteczny, pomijanie krótkich i duplikatów, tagi), **Skróty**, **Sieć** (proxy, User-Agent bez zmian), **Prywatność** (F11), **Wygląd** (motyw, widok), **Dane** (import RadioSure, eksport/import, kopie zapasowe, folder danych).

Ustawienia w pliku `settings.toml` (czytelnym dla człowieka); błędny plik nie blokuje startu, tylko przywraca wartości domyślne z komunikatem.

### F11. Prywatność

| ID | Wymaganie | Prio |
|---|---|---|
| F11.1 | Brak telemetrii, statystyk i identyfikatorów instalacji. | M |
| F11.2 | ~~Zgłaszanie kliknięć i głosów do Radio-Browser~~ – **usunięte** (D13): program nie wysyła do Radio-Browser niczego; bazę pobiera nasz serwer. | – |
| F11.3 | Logo stacji i okładki pobierane tylko przy wyświetlaniu, z cache; opcja „nie pobieraj obrazów”. | S |
| F11.4 | Dziennik błędów lokalnie (rotowany, ≤ 5 MB), bez wysyłania. | M |

---

## 4. Wymagania niefunkcjonalne

| Obszar | Cel 1.0 |
|---|---|
| Start do gotowego okna | ≤ 1 s (zimny start ≤ 2 s) |
| Wyszukiwanie | ≤ 50 ms na pełnej bazie, bez blokowania interfejsu |
| Start dźwięku po kliknięciu | mediana ≤ 1,5 s (spike: ~0,9 s) |
| Zużycie w trakcie gry | CPU (rdzeń przy częstotliwości bazowej): ≤ 2% w tle (zasobnik, okno zminimalizowane), ≤ 4% z widocznym animowanym spektrum (D14); RAM: zależnie od technologii UI (rozdz. 5) |
| Stabilność | żaden błąd stacji, dekodera ani sieci nie kończy programu; wyjątki (panic) w wątkach odtwarzania są przechwytywane i raportowane jako błąd stacji |
| Jakość kodu | testy jednostkowe dla logiki, testy zbiorcze na ≥ 300 stacjach przed każdym wydaniem (≥ 97% odtwarzalnych osiągalnych stacji), clippy bez ostrzeżeń, CI na 3 systemach |
| Bezpieczeństwo | podpisane bazy (gotowe) i paczki programu; podpisany kod na Windows (SmartScreen) i notaryzacja na macOS; brak wykonywania kodu z sieci |
| Rozmiar instalatora | Windows ≤ 25 MB (z minimalnym FFmpeg) |
| Dane użytkownika | Windows `%APPDATA%\RadioPyra`, Linux `~/.local/share/radiopyra` (+ `~/.config`), macOS `~/Library/Application Support/RadioPyra`; tryb przenośny (Windows) gdy obok programu leży `portable.txt` |
| Licencje | okno „O programie” z listą komponentów i licencji; źródła FFmpeg wskazane zgodnie z LGPL |

## 5. Architektura

```mermaid
flowchart TB
  subgraph UI[Warstwa interfejsu]
    W[Okno: kompakt / rozszerzone]
    T[Zasobnik, powiadomienia]
  end
  subgraph APP[radiopyra-app – rdzeń aplikacji]
    ST[Stan aplikacji + komendy]
    PL[PlayerController<br/>crossfade, reconnect, sleep timer]
    RC[Recorder<br/>split, bufor wsteczny, tagi]
    LB[Library<br/>wyszukiwanie: fresh.pyra + piwnica.pyra]
    UP[Updater<br/>baza + program]
    SYS[Integracja systemowa<br/>media keys, hotkeys, autostart, single instance]
    CFG[Ustawienia, i18n, logi]
  end
  subgraph CR[Istniejące biblioteki]
    EN[radiopyra-engine]
    STA[radiopyra-stations]
    NET[radiopyra-net]
    FF[(FFmpeg LGPL)]
  end
  W <-->|komendy / zdarzenia| ST
  T <--> ST
  ST --> PL & RC & LB & UP & SYS & CFG
  PL --> EN --> FF
  RC --> EN
  LB --> STA
  UP --> STA & NET
  EN --> NET
```

* **Rdzeń (`crates/radiopyra-app`)** jest niezależny od technologii interfejsu: stan, komendy („graj stację X”, „szukaj Y”) i zdarzenia („zmienił się tytuł”). Interfejs tylko wyświetla stan i wysyła komendy. Dzięki temu logikę testujemy bez okna, a technologię UI można zmienić bez przepisywania programu.
* **Wątki:** UI (główny), odtwarzacz (jeden na stację, dwa w trakcie crossfade), nagrywanie, aktualizacje i pobieranie obrazów w tle. Interfejs nigdy nie czeka na sieć.
* **Dane:** `fresh.pyra` (tylko odczyt, z serwera), `piwnica.pyra` (SQLite użytkownika, migracje schematu), `settings.toml`, cache obrazów, logi.

### 5.1 Technologia interfejsu – **wybrano Slint** (D8, 2026-11-30)

| | **Slint** (rekomendacja) | **Tauri 2** (HTML/CSS + Rust) |
|---|---|---|
| Język | wszystko w Rust + deklaratywny `.slint` | Rust + TypeScript/HTML/CSS |
| Pamięć w trakcie gry (typowo) | ~30–50 MB | ~100–180 MB (silnik przeglądarki WebView2 / WebKit) |
| Start | bardzo szybki, jeden plik wykonywalny | szybki, ale zależny od WebView |
| Lista 50 000 stacji | wbudowana wirtualizacja (ListView) | trzeba dodać bibliotekę wirtualizacji |
| Motywy/skórki | style i kolory w kodzie; motywy użytkownika możliwe przez ładowanie `.slint` w czasie działania | CSS – najłatwiejsze motywy, ogromne możliwości |
| Zasobnik, skróty, autostart | biblioteki `tray-icon`, `global-hotkey`, `auto-launch` (te same, których używa Tauri) | gotowe wtyczki |
| Dostępność | AccessKit (czytniki ekranu) | dojrzała (HTML/ARIA) |
| Linux | natywnie | WebKitGTK – bywają różnice w wyglądzie i wydajności |
| Licencja | GPL-3 (zgodna z projektem) lub darmowa licencja royalty-free | MIT/Apache |

**Rekomendacja: Slint.** Najlepiej spełnia zasadę nr 1 (lekkość, jak RadioSure: ~20 MB) i daje jeden język w całym projekcie. Ryzyko: mniej gotowych komponentów niż w świecie WWW i trudniejsze rozbudowane skórki. Zabezpieczenie: rdzeń jest niezależny od UI (rozdz. 5), a pierwszy kamień milowy (M1) to szkielet okna z listą 50 000 stacji i pomiarem pamięci. Jeśli Slint zawiedzie, przechodzimy na Tauri bez straty logiki.

## 6. Ekrany

> Zmiana (D9, 2026-12-01): okno główne odwzorowuje klasyczny układ RadioSure (490×346 / 490×100). Poniższe makiety są nieaktualne; obowiązuje `todo-wyglad-klasyczny.pl.md`.

**Widok kompaktowy** (domyślny po pierwszym uruchomieniu, ~480×110 px):

```
┌──────────────────────────────────────────────────────────────┐
│ [logo] RauteMusik Club                       ★  ⏺  ─  ▢  ✕   │
│        ♪ Darren Styles – Sweetheart                         │
│ ⏮  ⏯  ⏭   🔊 ━━━━━●───   ▂▃▅▇▅▃ (spektrum)   buf 100%  ⤢     │
└──────────────────────────────────────────────────────────────┘
```

**Widok rozszerzony** (~900×600 px): na górze ten sam pasek odtwarzacza; pod nim pole wyszukiwania z historią i filtrami (kraj, gatunek, język, kodek), zakładki **Wszystkie / Ulubione / Historia / Moje stacje**, lista stacji, a po prawej panel szczegółów stacji i historii utworów (do zwinięcia). Na dole pasek statusu: liczba stacji, wersja bazy, stan nagrywania.

Dodatkowe okna: Ustawienia (sekcje z F10), Szczegóły / edycja stacji, Kreator pierwszego uruchomienia (język, import RadioSure, prywatność F11.2, folder nagrań), O programie (wersje, licencje, źródło danych Radio-Browser).

Projekt graficzny (makiety) powstanie w kamieniu M1, zanim zaczniemy dopracowywać wygląd.

## 7. Kamienie milowe

Szacunki zakładają pracę jak dotąd (Ty decydujesz, ja implementuję), w tygodniach kalendarzowych.

| Kamień | Zawartość | Wynik |
|---|---|---|
| **M0** ✅ | silnik audio, baza stacji, publikacja codzienna, licencja, repozytorium | gotowe |
| **M1** (1–2 tyg.) | `radiopyra-app` (rdzeń), szkielet okna w wybranej technologii, lista 50 000 stacji, wyszukiwanie, granie, pomiar pamięci, makiety | „grająca wyszukiwarka” – pierwsza wersja do przetestowania przez Ciebie |
| **M2** (2 tyg.) | `piwnica.pyra`: ulubione, historia, własne stacje, import RadioSure, eksport/import; widok kompaktowy/rozszerzony; motywy; ustawienia | codzienne używanie zamiast RadioSure |
| **M3** (2 tyg.) | nagrywanie (F5), metadane i historia utworów, okładki, powiadomienia, wyłącznik czasowy, crossfade, ponowne łączenie | parytet funkcji z RadioSure |
| **M4** (1–2 tyg.) | integracja systemowa (F6), aktualizacje programu (F9), języki, kreator pierwszego uruchomienia, korektor | wersja beta |
| **M5** (1–2 tyg.) | minimalny FFmpeg dla 3 systemów, instalatory (Windows MSI/EXE, Linux Flatpak + AppImage, macOS DMG), podpisy, CI, testy zbiorcze, dokumentacja | **RadioPyra 1.0** |

Strona projektu (PHP + Markdown + ładne adresy URL) – po 1.0, według wzoru, który pokażesz.

## 8. Kryteria akceptacji 1.0

1. Wszystkie wymagania **M** działają na Windows 11 i Linux (Ubuntu LTS / Fedora), a **S** w ≥ 80%.
2. Test zbiorczy ≥ 300 losowych stacji: ≥ 97% osiągalnych stacji gra, mediana startu ≤ 1,5 s.
3. 8 godzin ciągłego słuchania z nagrywaniem bez wycieku pamięci (wzrost ≤ 10 MB) i bez zawieszenia.
4. Import Twojego `RadioSure.xml` przenosi wszystkie ulubione i historię.
5. Cele z rozdz. 4 spełnione i zmierzone.
6. Instalatory podpisane, aktualizacja z wersji 1.0-beta na 1.0 działa automatycznie.

## 9. Pytania otwarte (do Twojej decyzji)

1. ~~D8 – technologia interfejsu~~ → **Slint** (rozstrzygnięte 2026-11-30).
2. ~~macOS w 1.0~~ → **podpis i notaryzacja Apple później**; 1.0 dla macOS z podpisem ad hoc (D13).
3. ~~Podpis kodu na Windows~~ → **od 1.0**; sposób do wyboru, bo Azure nie obsługuje osób prywatnych z Polski (D13).
4. ~~Zgłaszanie kliknięć do Radio-Browser~~ → **wcale**; F11.2 usunięte (D13).
5. ~~Przekodowanie nagrań do MP3~~ → **opcjonalnie** (Opcje → Nagrywanie, LAME), domyślnie zapis bezpośredni (D13).
6. ~~Pierwszy widok~~ → **rozszerzony** (D13).
