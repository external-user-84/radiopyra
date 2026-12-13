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
