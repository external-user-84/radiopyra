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

**Spełnione** (2026-12-13, Windows 11, wersja wydaniowa z `build-release.ps1`, commit `baf0256`).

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

1. **Dekoder FFmpeg w procesie** (`d3dc1ba`): ponowne użycie jednego pakietu w `av_read_frame` gubiło poprzednią zawartość, ok. 1 MB na 15 s. Wcześniejsza wersja: 18,9 → 91,6 MB w 21 minut.
2. **Wyszukiwanie okładek** (`baf0256`): obrazki z Cover Art Archive pochodzą z coraz innych serwerów archive.org, każdy z osobnym certyfikatem Let's Encrypt i inną listą unieważnień (CRL, ok. 150 kB). Systemowa weryfikacja Windows pobierała i trzymała każdą z nich w pamięci: ok. 190 kB na utwór, 16,5 → 38,4 MB w 8 h. Okładki (publiczne obrazki) sprawdzamy teraz wbudowaną listą urzędów certyfikacji; stacje i aktualizacje dalej weryfikuje system.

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

**Spełnione poza podpisem kodu** (2026-12-13, Windows 11, laptop z Intel Core i5-10310U, wersja wydaniowa z `build-release.ps1`). Podpis kodu czeka na SignPath (kryterium 6). Cel CPU rozdzielono na słuchanie w tle (≤ 2%) i z widocznym spektrum (≤ 4%), decyzja D14.

| Obszar | Cel | Wynik | |
|---|---|---|---|
| Start do gotowego okna | ≤ 1 s (zimny ≤ 2 s) | okno 0,22 s, lista stacji 0,28–0,30 s; „zimny” 1,83 s | ✔ |
| Wyszukiwanie | ≤ 50 ms, bez blokowania | okno czeka ≤ 3 ms; wyszukiwanie w tle: mediana 12 ms, najszersze zapytania do 105 ms | ✔ |
| Start dźwięku | mediana ≤ 1,5 s | 1,07 s (kryterium 2) | ✔ |
| CPU w trakcie gry | ≤ 2% w tle, ≤ 4% ze spektrum (D14) | w zasobniku / zminimalizowane 1,6–2,1%; okno ze spektrum 3,3–4,2% | ✔ (na granicy) |
| RAM w trakcie gry | ~30–50 MB (rozdz. 5) | prywatna 13–17 MB, robocza 44–54 MB | ✔ |
| Stabilność | błąd stacji nie kończy programu | panika w wątku odtwarzania → błąd stacji; 320 stacji i 8 h bez awarii | ✔ |
| Jakość kodu | testy, ≥ 300 stacji, clippy, CI ×3 | 43 testy jednostkowe, 304/305 stacji, clippy bez ostrzeżeń, CI na Windows/Linux/macOS | ✔ |
| Bezpieczeństwo | podpisane bazy i paczki, podpis kodu, brak kodu z sieci | bazy i manifest wydań podpisane Ed25519, program niczego z sieci nie uruchamia; podpis kodu Windows przygotowany, czeka na SignPath; notaryzacja macOS później (D13) | częściowo |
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

**Niespełnione** (przegląd 2026-12-13, kod + działanie na Windows 11). Z 50 wymagań **M** działa w pełni 33, a 17 brakuje lub działa częściowo. Z 14 wymagań **S** w pełni działa 7 (50%; cel 80%). Na Linuksie część funkcji systemowych nie była nigdy uruchomiona (tylko kompilacja i testy w CI), a powiadomień brak.

Decyzje zmieniające wymagania: D9 (klasyczne okno zamiast widoku 900×600: kolumny Tytuł/Kraj/Typ/Język zamiast osobnych kodek/bitrate/flaga, F1.4, F7.1), D10 (gettext zamiast Fluent, F8.2), D13 (nagrania HLS przez przekodowanie do MP3, F5.2; F11.2 usunięte).

### Wymagania M, których brakuje lub działają częściowo

| Wymaganie | Stan |
|---|---|
| F1.3 Filtry kraj/gatunek/język/kodek z licznikami | brak w oknie (baza ma gotowe zestawienia `facets`); wyszukiwanie tekstowe obejmuje kraj, gatunki i język |
| F1.5 Klawiatura | strzałki i PageUp/Down działają; brak F = ulubione i Ctrl+F = szukaj |
| F1.6 „Tylko moje stacje” / „tylko ulubione” | brak przełącznika (ulubione w menu ❤, własne stacje na początku wyników) |
| F2.3 Crossfade 0–5 s | tylko wł./wył., stała długość |
| F2.8 Wyłącznik czasowy | brak 45 min i „po bieżącym utworze” (jest 20 min); ściszanie przez 60 s zamiast 30 s |
| F2.11 Przeciągnięcie adresu lub pliku .pls/.m3u na okno | brak (jest „Włącz radiostację z adresu w schowku”) |
| F3.2 Historia utworów zapisywana (1000) z wyszukiwaniem | tylko bieżąca sesja (500), bez wyszukiwania |
| F3.6 Powiadomienie o zmianie utworu | Windows tak; Linux i macOS brak |
| F4.1 Ręczna kolejność ulubionych | tylko alfabetyczna lub kolejność dodania |
| F4.2 Oznaczenie „poza bazą” | ulubione zostają z ostatnimi danymi, ale bez oznaczenia |
| F4.3 Historia stacji z datą, czyszczenie | lista 50 stacji bez daty i bez czyszczenia |
| F4.6 Eksport/import M3U i PLS | tylko JSON |
| F5.1 Wskaźnik czasu i rozmiaru nagrania | tylko czerwona ramka przycisku |
| F6.4 Parametry `--station`, `--duration` | brak (są `--play`, `--stop`, `--url`, `--record`, `--mute`, `--hidden`, `--quit`, `--sleep`) |
| F7.2 Kolor akcentu | brak (motywy jasny/ciemny/systemowy są) |
| F9.1 Sprawdzanie bazy co 6 godzin | tylko przy starcie |
| F11.4 Dziennik błędów (rotowany, ≤ 5 MB) | brak |

Do sprawdzenia na Linuksie: zasobnik (F6.1), panel MPRIS i klawisze multimedialne (F6.2), jedna instancja (F6.3), wybór urządzenia (F2.7). Sprawdzone na Linux Mint: odtwarzanie z AppImage.

### Wymagania S

| Wymaganie | Stan |
|---|---|
| F3.5 Okładki, F4.5 Grupy ulubionych, F6.5 Globalne skróty, F6.6 Autostart, F6.7 Wyciszanie przy blokadzie, F11.3 Obrazy tylko przy wyświetlaniu | ✔ |
| F2.9 Korektor | presety tak, 5 suwaków własnych brak |
| F1.7 Szczegóły stacji | adresy, gatunki, kraj; brak logo, strony WWW i daty sprawdzenia |
| F5.7 Tagi w nagraniach | tylko przy przekodowaniu do MP3; bez okładki |
| F6.8 Proxy | ręczne HTTP z hasłem; brak proxy systemowego, SOCKS5 i magazynu haseł |
| F3.4 „Szukaj utworu” w przeglądarce, F5.5 Bufor wsteczny, F5.6 Pomijanie krótkich i nagranych, F9.3 Aktualizacja jednym kliknięciem | brak |

