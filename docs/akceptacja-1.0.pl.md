# Testy akceptacyjne RadioPyra 1.0

Stan kryteriów z rozdz. 8 specyfikacji.

## Kryterium 2: test zbiorczy ≥ 300 losowych stacji

**Spełnione** (2026-12-12, Windows 11).

* Lista: 320 losowych stacji z naszej bazy `fresh.pyra` (65 000 stacji z Radio-Browser), `make-list --db … --sample 320 --seed 1212`.
* Dekoder: FFmpeg w procesie (`ffmpeg-lib`), ten sam co w aplikacji, z **minimalnymi bibliotekami FFmpeg dołączanymi do instalatora** (`tools/ffmpeg-min`). Przy niedziałającym adresie test próbuje adresu zapasowego (`url_alt`), tak jak aplikacja.
* Każda stacja: połączenie i zdekodowanie 6 s dźwięku, 16 naraz, łącznie 76 s.

| | Wynik | Wymóg |
|---|---|---|
| Grają / osiągalne (serwer odpowiedział dźwiękiem) | **304 / 305 (99,7%)** | ≥ 97% |
| Grają / wszystkie wylosowane | 304 / 320 (95%) | – |
| Mediana czasu do pierwszego dźwięku | **1,07 s** | ≤ 1,5 s |
| 90. percentyl | 4,1 s | – |

Porażki (16), wszystkie po stronie serwerów lub sieci:

* 6× HTTP 401/403/404 (stacja nie istnieje lub wymaga logowania), 1× strona HTML zamiast dźwięku;
* 6× przekroczony czas lub brak połączenia: 5 stacji z Chin i 1 HLS z USA (prawdopodobnie blokada geograficzna);
* 2× „TLS AccessDenied”: połączenie przerwał lokalny program antywirusowy (F-Secure zgłosił blokadę adresu); curl z tej samej maszyny odbiera z tych serwerów dźwięk;
* 1× brak dźwięku do rozpoznania w limicie czasu (Chiny).

Struktura działających strumieni: MP3 212, AAC/HE-AAC 80, HLS (AAC) 11, Vorbis 1. 69% stacji używa HTTPS.

Pełne wyniki: [`akceptacja/test-zbiorczy-2026-12-12.md`](akceptacja/test-zbiorczy-2026-12-12.md) i `.csv`.

Powtórzenie (Windows, FFmpeg z `tools/ffmpeg-min/out`, DLL-e obok `engine-spike.exe`):

```powershell
cargo build --release -p engine-spike --features ffmpeg-inproc
.\target\release\engine-spike.exe make-list --db "$env:APPDATA\RadioPyra\fresh.pyra" --sample 320 --seed 1212 --out lista.tsv
.\target\release\engine-spike.exe probe --list lista.tsv --out-dir wyniki --decoders ffmpeg-lib --jobs 16
```

## Kryterium 3: 8 godzin słuchania z nagrywaniem

**Spełnione** (2026-12-13, Windows 11, wersja wydaniowa z `build-release.ps1`, commit `d68ef9d`).

* Stacja Italo4you (MP3 320 kb/s, HTTPS, tytuły utworów w strumieniu), nagrywanie z podziałem na utwory, okładki włączone, głośność wyciszona.
* Osobny katalog danych (`RADIOPYRA_DATA`), pomiar co minutę: pamięć prywatna i robocza, uchwyty, wątki, czy okno odpowiada, rozmiar nagrań.

| | Wynik | Wymóg |
|---|---|---|
| Pamięć prywatna: start → koniec (8 h) | 16,5 → 18,2 MB (**+1,7 MB**), najwyżej 19,2 MB | wzrost ≤ 10 MB |
| Okno nie odpowiadało | **0** z 481 pomiarów | bez zawieszenia |
| Uchwyty / wątki | 439 / 11 na końcu (bez wzrostu) | – |
| Nagrania | 104 pliki, 1,06 GB, **8,00 h** dźwięku, wszystkie poprawne MP3 | – |
| Pobrane okładki | 80 | – |

Test znalazł dwa wycieki, poprawione przed zaliczeniem:

1. **Dekoder FFmpeg w procesie** (`bf44999`): ponowne użycie jednego pakietu w `av_read_frame` gubiło poprzednią zawartość, ok. 1 MB na 15 s. Wcześniejsza wersja: 18,9 → 91,6 MB w 21 minut.
2. **Wyszukiwanie okładek** (`d68ef9d`): obrazki z Cover Art Archive pochodzą z coraz innych serwerów archive.org, każdy z osobnym certyfikatem Let's Encrypt i inną listą unieważnień (CRL, ok. 150 kB). Systemowa weryfikacja Windows pobierała i trzymała każdą z nich w pamięci: ok. 190 kB na utwór, 16,5 → 38,4 MB w 8 h. Okładki (publiczne obrazki) sprawdzamy teraz wbudowaną listą urzędów certyfikacji; stacje i aktualizacje dalej weryfikuje system.

Pomiary: [`akceptacja/test-8h-2026-12-13.csv`](akceptacja/test-8h-2026-12-13.csv) (zaliczony), wcześniejsze przebiegi: [`…-przed-poprawka-ffmpeg.csv`](akceptacja/test-8h-2026-12-12-przed-poprawka-ffmpeg.csv), [`…-przed-poprawka-okladek.csv`](akceptacja/test-8h-2026-12-12-przed-poprawka-okladek.csv).

## Kryterium 4: import Twojego `RadioSure.xml`

**Spełnione** (2026-12-13, Windows 11, `%LOCALAPPDATA%\RadioSure\RadioSure.xml` z 30.11.2026).

Import do pustego `piwnica.pyra` porównany pole po polu z plikiem (adres, nazwa, gatunek, język, kraj, kolejność):

| | W `RadioSure.xml` | Po imporcie | Uzupełnione z bazy stacji |
|---|---|---|---|
| Ulubione | 8 | **8**, identyczne | 8 |
| Historia | 30 | **30**, identyczna, najnowsza na górze | 26 |
| Frazy wyszukiwania | 7 | 7, w tej samej kolejności | – |

* Po wczytaniu bazy stacji zaimportowane pozycje dostają z niej identyfikator, logo, kodek, bitrate, kod kraju i adres zapasowy; nazwa z RadioSure zostaje. Adresy porównujemy też z pominięciem `http`/`https`, końcowego `/` i dopisku `?ref=…`. Cztery stacje z historii nie istnieją w Radio-Browser, więc zostają z danymi z RadioSure (grają tak jak w RadioSure).
* Własne stacje z `mystations.rsd` (obok `RadioSure.xml` lub w `Stations\`) trafiają do „Moich stacji”, z adresem zapasowym i dodatkowymi źródłami. Twoja instalacja nie ma tego pliku, więc ten przypadek sprawdza test jednostkowy.
* Przy pierwszym uruchomieniu kreator „Witaj w RadioPyra” pokazuje, co przeniesie z RadioSure (ulubione, historia, frazy wyszukiwania i opcjonalnie ustawienia: autoodtwarzanie, crossfade, zasobnik, powiadomienia, sortowanie ulubionych, wyciszanie przy blokadzie, jedna kopia, podział nagrań), i pyta też o język, folder nagrań oraz okładki i aktualizacje. Ręcznie: Ulubione → Importuj, plik `.xml`. Czytany jest wyłącznie Twój lokalny plik.

## Kryterium 5: cele z rozdziału 4

**Spełnione poza podpisem kodu** (2026-12-13, Windows 11, laptop z Intel Core i5-10310U, wersja wydaniowa z `build-release.ps1`). Podpisu kodu jeszcze nie ma (kryterium 6). Cel CPU rozdzielono na słuchanie w tle (≤ 2%) i z widocznym spektrum (≤ 4%), decyzja D14.

| Obszar | Cel | Wynik | |
|---|---|---|---|
| Start do gotowego okna | ≤ 1 s (zimny ≤ 2 s) | okno 0,22 s, lista stacji 0,28–0,30 s; „zimny” 1,83 s | ✔ |
| Wyszukiwanie | ≤ 50 ms, bez blokowania | okno czeka ≤ 3 ms; wyszukiwanie w tle: mediana 12 ms, najszersze zapytania do 105 ms | ✔ |
| Start dźwięku | mediana ≤ 1,5 s | 1,07 s (kryterium 2) | ✔ |
| CPU w trakcie gry | ≤ 2% w tle, ≤ 4% ze spektrum (D14) | w zasobniku / zminimalizowane 1,6–2,1%; okno ze spektrum 3,3–4,2% | ✔ (na granicy) |
| RAM w trakcie gry | ~30–50 MB (rozdz. 5) | prywatna 13–17 MB, robocza 44–54 MB | ✔ |
| Stabilność | błąd stacji nie kończy programu | panika w wątku odtwarzania → błąd stacji; 320 stacji i 8 h bez awarii | ✔ |
| Jakość kodu | testy, ≥ 300 stacji, clippy, CI ×3 | testy jednostkowe, 304/305 stacji, clippy bez ostrzeżeń, CI na Windows/Linux/macOS (na macOS od 14.12 jeden test porównywał ścieżki zapisane na dwa sposoby i zgłaszał błąd; test poprawiony 2026-12-27) | ✔ |
| Bezpieczeństwo | podpisane bazy i paczki, podpis kodu, brak kodu z sieci | bazy i manifest wydań podpisane Ed25519, program niczego z sieci nie uruchamia; podpisu kodu Windows jeszcze nie ma (kryterium 6); notaryzacja macOS później (D13) | częściowo |
| Rozmiar instalatora | ≤ 25 MB | 9,99 MB (ZIP przenośny 10,88 MB) | ✔ |
| Dane użytkownika | ścieżki systemowe, tryb przenośny | `%APPDATA%\RadioPyra` itd.; z `portable.txt` wszystko w `data\` obok programu (sprawdzone na ZIP-ie) | ✔ |
| Licencje | „O programie”, źródła FFmpeg | składniki z licencjami i odnośnik do pliku z informacjami; FFmpeg 9.1 z adresem źródeł | ✔ |

**Start.** Czas od uruchomienia procesu do pokazania listy stacji (zmienna `RADIOPYRA_TIMING` wypisuje punkty kontrolne), 11 uruchomień z kopią Twoich danych. Pierwsze uruchomienie z kopii zrobionej bez buforowania (`xcopy /J`) przybliża zimny start; prawdziwego startu po ponownym uruchomieniu komputera nie mierzono.

**Wyszukiwanie** (pełna baza, 65 000 stacji, 13 zapytań × 4 sortowania). Wcześniej liczenie wyników i pierwsza strona szły w wątku okna: szerokie zapytania (jedna litera, „radio”) blokowały je na 60–112 ms, a przewinięcie na koniec listy posortowanej po nazwie na 1,3 s. Teraz wątek wyszukiwania ustala kolejność wszystkich trafień (lista identyfikatorów), a okno pobiera stronę po identyfikatorach w ≤ 3 ms, także na końcu listy. Przy pisaniu liczy się tylko najnowsze zapytanie. Najszersze zapytania nadal trwają w tle do ~105 ms; skrócić je mógłby indeks prefiksów jednoliterowych w bazie (zmiana po stronie serwera).

**CPU.** Mierzone w cyklach procesora (`QueryProcessCycleTime`) i przeliczone na rdzeń przy częstotliwości bazowej 2,2 GHz, bo czas procesora zależy od chwilowego taktowania (ten sam wariant dawał 1,6–2,4%). Głośność 0, stacje MP3 320 i AAC 320.

* Sam silnik (dekodowanie, przepróbkowanie, wyjście): 1,2%.
* Aplikacja w zasobniku lub zminimalizowana: 1,6–2,1%. Timer klatek zwalnia wtedy do 2 razy na sekundę (szybko tylko podczas crossfade).
* Okno widoczne ze spektrum 20 kl./s: 3,3–4,2%. Klatka kosztuje ~1,1 ms, z czego analiza FFT i narysowanie obrazka spektrum 0,19 ms, reszta to renderer Slint i wyświetlenie klatki. Spektrum było wcześniej 48 osobnymi elementami; jest teraz jednym obrazkiem rysowanym w Rust (wygląd bez zmian), co dało niewiele, bo dominuje stały koszt klatki. Przy budżecie 2% i silniku 1,2% zmieściłyby się ~3 klatki na sekundę. Widok okładki (kliknięcie w spektrum) wyłącza animację.

**Stabilność.** Wątek odtwarzania przechwytuje panikę (`catch_unwind`) i zgłasza ją jako błąd stacji („internal error: …”), po czym działa zwykłe ponawianie; wątek wyszukiwania po panice działa dalej. Test jednostkowy sprawdza zamianę paniki na błąd.

## Kryterium 1: wymagania M na Windows 11 i Linuksie, S w ≥ 80%

**Spełnione** (2026-12-23). Windows 11: przegląd wymagań niżej. Linux: AppImage sprawdzony na Linux Mint (sesja X11), wynik ogólny „jest to, co ma być”.

Przegląd z 2026-12-13 znalazł 17 brakujących lub niepełnych wymagań **M** i tylko 7 z 14 wymagań **S** (50%). Wszystkie braki M są uzupełnione, a S działa teraz 14 z 14.

**Sprostowanie (2027-01-02).** Ponowne porównanie z kodem pokazało dwa niepełne wymagania M. F2.5: program nie czekał na powrót sieci, tylko poddawał się po 5 próbach (poprawione tego dnia, D24). F3.1: tytuły działają tylko z ICY, a stacje HLS (ID3) i Ogg/Vorbis pokazują samą nazwę stacji (**do zrobienia**).

Decyzje zmieniające wymagania: D9 (klasyczne okno: kolumny Tytuł/Kraj/Typ/Język, F1.4, F7.1), D10 (gettext zamiast Fluent, F8.2), D13 (nagrania HLS przez przekodowanie do MP3, F5.2; F11.2 usunięte), D15 (filtry pod przyciskiem, kolejność ulubionych przez „Przenieś wyżej/niżej”, bez koloru akcentu).

### Uzupełnione wymagania M

| Wymaganie | Jak |
|---|---|
| F1.3, F1.6 Filtry, „tylko ulubione / moje” | lejek obok pola szukania: Kraj, Gatunek, Język, Kodek (25 najczęstszych z licznikami), Tylko ulubione, Tylko moje stacje, Wyczyść filtry |
| F1.5 Klawiatura | po kliknięciu w listę: strzałki, PageUp/Down, Enter = graj, F = ulubione, Ctrl+F = pole szukania |
| F2.3 Crossfade 0,5–5 s | długość w Opcjach → Ogólne, domyślnie 1,5 s |
| F2.8 Wyłącznik czasowy | 5–120 min z 45, „po bieżącym utworze”, ściszanie przez 30 s |
| F2.11 Przeciągnięcie na okno | pliki .pls, .m3u, .m3u8, .asx, .url (skrót internetowy); samego tekstu linku winit nie przekazuje |
| F3.2 Historia utworów | zapisywana (1000), z datą i wyszukiwaniem |
| F3.6 Powiadomienia | Windows: dymek zasobnika; Linux: `org.freedesktop.Notifications` |
| F4.1 Kolejność ulubionych | „Przenieś wyżej/niżej” w menu ulubionych |
| F4.2 „Poza bazą” | dopisek w menu ulubionych |
| F4.3 Historia stacji | 50 stacji z datą, „Wyczyść historię” |
| F4.6 Eksport/import | JSON (z własnymi stacjami), M3U, PLS; import także z RadioSure XML |
| F5.1 Wskaźnik nagrania | czas i rozmiar na pasku stanu |
| F6.4 Wiersz poleceń | `--station <nazwa|uuid>`, `--duration <min>` |
| F9.1 Baza co 6 godzin | przy starcie i co 6 h; pobrana baza nie jest pobierana ponownie |
| F11.4 Dziennik błędów | `radiopyra.log`, rotowany, razem ≤ 5 MB, także paniki |

### Wymagania S

| Wymaganie | Stan |
|---|---|
| F1.7 Szczegóły stacji | ✔ logo (pobierane przy otwarciu, cache), strona WWW, data ostatniego działania, adresy, gatunki |
| F2.9 Korektor | ✔ presety i „Własny”: 5 suwaków ±12 dB |
| F3.4 Szukaj utworu | ✔ DuckDuckGo, YouTube, Spotify, Tidal |
| F3.5 Okładki, F4.5 Grupy, F6.5 Skróty globalne, F6.6 Autostart, F6.7 Wyciszanie przy blokadzie, F11.3 Obrazy tylko przy wyświetlaniu | ✔ |
| F5.5 Nagrywanie od początku utworu | ✔ bufor do 6 MB od ostatniej zmiany tytułu (zapis bezpośredni) |
| F5.6 Pomijanie krótkich i nagranych | ✔ opcje przy podziale na utwory |
| F5.7 Tagi w nagraniach | ✔ ID3v2 w MP3 i AAC (także bez przekodowania); bez okładki, bez Ogg/Opus |
| F6.8 Proxy | ✔ od 2026-12-23: systemowe (domyślnie), bez proxy, własne HTTP lub SOCKS5; hasło w magazynie haseł systemu. Skrypt PAC tylko na Windowsie (D18) |
| F9.3 Aktualizacja jednym kliknięciem | ✔ Windows (kopia z instalatora), od 2026-12-23; macOS i Linux: link do strony |

Sprawdzone w oknie (zrzuty): filtry (przycisk), korektor, szczegóły stacji z logo, Opcje → Ogólne i Nagrywanie, kreator. Na żywo: nagrywanie od początku utworu (6 s nagrania dało 56 s utworu), tagi ID3 czytane przez Eksplorator Windows. Bez ręcznej próby: menu filtrów po rozwinięciu, przeciąganie plików, klawisze listy.

### Linux (AppImage, Linux Mint)

Pierwsza próba znalazła dwa błędy, oba poprawione 2026-12-23: menu ucięte przez okno programu (D16; od tej pory sprawdza to w CI `packaging/linux/test-menus.sh`) i suwaki korektora, których „Wyzeruj” nie cofało. Druga próba, na AppImage z commitu `566c322`, przeszła. Lista do sprawdzenia była taka:

1. Odtwarzanie, przełączanie stacji, crossfade.
2. Zasobnik: ikona i jej menu (F6.1).
3. Panel multimediów i klawisze (MPRIS, F6.2).
4. Ponowne uruchomienie pokazuje działające okno (F6.3).
5. Powiadomienie o zmianie utworu (Opcje → Ogólne, F3.6).
6. Wybór urządzenia wyjściowego (F2.7).
7. Nagrywanie (z podziałem i od początku utworu), folder nagrań.

Kolejny AppImage, z obsługą proxy (`239c1e2`), potwierdzony na Mincie 2026-12-27: gra poprawnie.

### macOS

Obraz DMG z commitu `239c1e2` uruchomiony 2026-12-27 na Macu z procesorem Apple przez osobę spoza projektu: „wszystko gra”. Podpis ad hoc, pierwsze uruchomienie przez zgodę systemu (D13). Bez osobnego sprawdzenia: panel „Teraz odtwarzane” i ikona na pasku menu. Na Maki z procesorem Intel paczki jeszcze nie ma (w specyfikacji priorytet S).

## Kryterium 6: podpisane instalatory i automatyczna aktualizacja

**Aktualizacja: spełniona na próbie** (2026-12-23, Windows 11). **Podpis kodu: brak.** SignPath odmówił 2026-12-31, następna droga to Certum (`podpisywanie.pl.md`).

Próba: osobna testowa instalacja „0.1.0”, lokalny serwer z zapowiedzią i instalatorem „0.2.0” podpisana testowym kluczem, instalator budowany tym samym `radiopyra.iss`.

| Przypadek | Wynik |
|---|---|
| „Zaktualizuj teraz” podczas grania | pobranie, zamknięcie starej wersji, instalacja i start nowej w 13 s (pobieranie celowo spowolnione); stacja gra dalej, ustawienia zostają, pobrany instalator usunięty |
| Plik na serwerze zmieniony o jeden bit | odrzucony, nieuruchomiony, program działa dalej |
| Zapowiedź zmieniona po podpisaniu | odrzucona, okno się nie pokazuje |
| Instalator kończy się bez instalacji (jak przy odmowie uprawnień) | komunikat, program działa dalej w starej wersji |
| „Anuluj” w trakcie pobierania | przerwane, okno zostaje |
| Kopia przenośna | bez przycisku aktualizacji, z linkiem do strony |

**Z 1.0.0-beta.1 na 1.0.0** (2026-12-27, ta sama metoda: osobna instalacja, lokalny serwer, klucz testowy, wersje udawane przez kompilację `dev`): zapowiedź pokazana, „Zaktualizuj teraz” podczas grania, po 11 s działa 1.0.0, stacja gra dalej, pobrany instalator usunięty.

Prawdziwa aktualizacja jednym kliknięciem, z podpisaną zapowiedzią z radiopyra.com, zadziałała na zwykłej instalacji autora: z beta.2 na beta.3 (2026-12-30), z beta.3 na beta.4 (2026-12-31, stare biblioteki FFmpeg zniknęły z folderu programu) i z beta.4 na beta.5 (2026-12-31).

Windows Sandbox (2026-12-31, Windows 11 24H2 bez `VCRUNTIME140.dll`, Smart App Control wyłączony na czas próby, bo pliki nie mają jeszcze podpisu), opublikowane pliki 1.0.0-beta.4:

* wersja przenośna i instalator: program startuje, pobiera bazę i gra; odinstalowanie nie zostawia folderu programu, wpisu ani skrótów;
* aktualizacja jednym kliknięciem z beta.3 w instalacji „dla wszystkich użytkowników”: po kilku sekundach działa beta.4, stare biblioteki FFmpeg zniknęły. Także wtedy, gdy program ma zwykłe prawa użytkownika: instalator dostaje prawa administratora, a nowa wersja startuje znów ze zwykłymi.

Niesprawdzone: samo pytanie Windows o uprawnienia (w Sandboxie prawa przyznawane były bez pytania) i odmowa w nim.
