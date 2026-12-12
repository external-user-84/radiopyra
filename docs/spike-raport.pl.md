# RadioPyra – raport z prototypu silnika audio (spike)

Data: 2026-11-30 · Rust 1.100.1 · FFmpeg 9.1 (LGPL) · symphonia 0.6.1 · cpal 0.18.2 · rustls 0.23

## Cel

Przed budową aplikacji sprawdzić jedyną rzecz, która może wywrócić projekt: czy Rust na trzech systemach odtworzy wszystko, co dziś gra w starym RadioSure. Chodzi o MP3, AAC/HE-AAC, Opus/Vorbis, HLS, playlisty, przekierowania, HTTPS i metadane ICY, przy szybkim starcie i bez awarii.

## Co zbudowano

Repozytorium `radiopyra` (workspace Cargo):

| Moduł (`crates/radiopyra-engine`) | Rola |
|---|---|
| `http` | Własny klient HTTP/1.1. Obsługuje odpowiedź `ICY 200 OK` starych serwerów SHOUTcast (zwykłe biblioteki ją odrzucają), przekierowania, `chunked`, HTTPS (rustls + weryfikacja certyfikatów przez system) i timeouty |
| `playlist` | Rozpoznawanie i parsowanie PLS, M3U, HLS, ASX, `[Reference]`, XSPF, także zagnieżdżonych i źle opisanych |
| `source` | URL stacji → strumień audio (lub adres HLS), z opisem strumienia (icy-name, bitrate, typ) |
| `icy` | Wycinanie metadanych ICY z audio, dekodowanie tytułów UTF-8 i Windows-1252 |
| `record` | Nagrywanie surowego strumienia (bez przekodowania), opcjonalny podział na utwory, bezpieczne nazwy plików |
| `decode` | Dwa wymienne dekodery: **symphonia** (czysty Rust) i **FFmpeg** (podproces) |
| `output` | Wyjście audio cpal (WASAPI / CoreAudio / ALSA-Pulse-PipeWire), głośność, licznik przerw |
| `player` | Wątek stacji: źródło → ICY → nagrywanie → dekoder → wyjście, z komunikatami zdarzeń dla UI |
| `cancel` | Natychmiastowe zatrzymanie (zamyka gniazda, zabija podproces) |

`tools/engine-spike`: narzędzie CLI z poleceniami `play`, `make-list` (lista testowa z `RadioSure.xml` i bazy stacji; w spike'u była to lokalna baza `.rsd`, od 2026-12-12 nasza baza `fresh.pyra` z Radio-Browser) oraz `probe` (test zbiorczy z raportem CSV i Markdown).

14 testów jednostkowych przechodzi, clippy nie zgłasza uwag.

## Wyniki

### Test 1: 100 stacji (30 z Twojej historii i ulubionych + 70 losowych z bazy)

* FFmpeg: **95/100**, symphonia: 92/100.
* Wszystkie 5 porażek to **martwe lub zabezpieczone serwery** (brak DNS, HTTP 400, 401, 502, 504). Sprawdziłem je curl-em z przeglądarkowym User-Agentem i wynik jest ten sam.
* Wszystkie Twoje działające stacje z historii grają.

### Test 2: 307 stacji (300 losowych z bazy + 8 celowo dobranych Opus)

| Dekoder | Gra | Nie gra | Mediana czasu do dźwięku |
|---|---|---|---|
| FFmpeg | **301 (98%)** | 6 | ~1,0 s |
| symphonia | 276 (90%) | 32 | ~0,7 s |

Porażki FFmpeg: 3× błąd HTTP serwera, 3× TLS, 1× zerwane połączenie. **Dwa z trzech błędów TLS były winą naszego klienta**: serwery wysyłają niepełny łańcuch certyfikatów, który Windows i przeglądarki uzupełniają. Po przejściu na weryfikację przez system operacyjny (`rustls-platform-verifier`) obie stacje grają, a zerwane połączenie przy ponownej próbie też gra. Realnie gra więc **~303–304/307 (≈99%)**, a reszta to problemy po stronie serwerów.

Struktura działających strumieni (301):

| Format | Stacji | Uwagi |
|---|---|---|
| MP3 | 202 (67%) | symphonia i FFmpeg bez różnicy |
| HE-AAC / HE-AACv2 (AAC+) | 48 (16%) | patrz niżej |
| AAC-LC | 38 (13%) | |
| Opus | 9 | 8 dobranych celowo; w losowej próbie ~0,3% |
| Vorbis | 3 | |
| FLAC | 1 | |
| HLS (strumień segmentowy) | 15 (5%) | |

Fakty protokołowe: 65% stacji kończy na HTTPS, 87% podaje metadane ICY (tytuły utworów), 10% jest za playlistą, 1 serwer odpowiada starym `ICY 200 OK`.

### Kluczowe odkrycie: symphonia a HE-AAC

Symphonia ma tylko AAC-LC. Strumienie **HE-AAC „gra”, ale z połową częstotliwości próbkowania** (22/24 kHz zamiast 44,1/48 kHz, więc bez wysokich tonów), a **HE-AACv2 zamienia w mono**. Test uznaje to za „OK”, ale dla słuchacza to wyraźnie gorszy dźwięk na **~16% stacji**. Do tego symphonia nie obsługuje Opus ani HLS (kolejne ~5–6%).

### Zasoby

Odtwarzanie stacji 128 kb/s przez 15 s:

| Dekoder | CPU | RAM |
|---|---|---|
| symphonia (w procesie) | ~0,6% jednego rdzenia | ~20 MB |
| FFmpeg (podproces) | ~0,7% jednego rdzenia | ~42 MB łącznie |

Oba warianty są lekkie, porównywalnie ze starym RadioSure.

## Wnioski i rekomendacje

1. **Projekt jest technicznie wykonalny w Rust.** Silnik odtwarza praktycznie wszystko, co jest osiągalne w sieci.
2. **Dekoder: FFmpeg dla wszystkich formatów.** Sam czysty Rust traci ~10% stacji i pogarsza kolejne ~16%. Jedna ścieżka dekodowania jest też prostsza w utrzymaniu niż dwie. Symphonię można zostawić jako zapas albo usunąć.
3. **Sposób integracji FFmpeg (wstępnie): podproces** – zmienione, patrz sekcja „Aktualizacja” niżej – (tak jak w spike'u), z **własną minimalną kompilacją FFmpeg „tylko audio”** (szacunkowo kilka MB zamiast ~80 MB pełnej paczki). Uzasadnienie:
   * izolacja: awaria dekodera nie wyłącza aplikacji (stary RadioSure miał takie awarie w logach);
   * najczystsze spełnienie licencji LGPL (osobny program);
   * brak dodatkowych narzędzi do kompilacji (wariant w procesie, `ffmpeg-next`, wymaga LLVM/libclang u programisty i w CI).

   Wariant w procesie zostaje opcją na później, jeśli będzie potrzebny (np. do precyzyjnego crossfade).
4. **Własna warstwa HTTP/ICY zostaje.** Daje tytuły utworów (87% stacji), nagrywanie bez strat i obsługę starych serwerów.
5. **TLS przez system operacyjny** (już wdrożone).
6. Do poprawy w aplikacji (oznaczone `SPIKE:` w kodzie): resampler wyższej jakości (z FFmpeg i tak dostajemy dźwięk w częstotliwości urządzenia), podział nagrań na granicy ramek + tagi ID3, nagrywanie HLS (`ffmpeg -c copy`), automatyczne ponowne łączenie po zerwaniu, crossfade.

## Aktualizacja: FFmpeg wbudowany w proces (po instalacji LLVM)

Dodałem trzeci dekoder, `ffmpeg-lib` (moduł `decode_lib.rs`, flaga kompilacji `ffmpeg-inproc`). Biblioteki FFmpeg (libavformat/libavcodec/libswresample) są podlinkowane przez `ffmpeg-next` 9.1. Nasz strumień trafia do nich przez własny kanał wejścia (`StreamIo`), więc metadane ICY i nagrywanie zostają po naszej stronie. HLS otwiera bezpośrednio libavformat. Zatrzymanie działa przez callback przerwania.

Porównanie na tych samych 307 stacjach:

| | FFmpeg jako podproces | FFmpeg w procesie |
|---|---|---|
| Gra | 304/307 | 303/307 (różnica: zerwane połączenie przed odpowiedzią serwera, losowy przypadek sieciowy) |
| Mediana czasu do dźwięku | 941 ms | 924 ms |
| CPU (stacja 128 kb/s) | ~0,7% jednego rdzenia | **~0,3%** |
| RAM | ~42 MB (2 procesy) | **~30 MB** |

### Zmieniona rekomendacja

Skoro LLVM jest dostępny (u programisty i w CI), **na wersję 1.0 rekomenduję FFmpeg w procesie** jako jedyny dekoder:

* mniej zasobów, jeden proces, prostsza dystrybucja (bez dodatkowego `ffmpeg.exe`);
* pełna kontrola nad dekodowaniem (crossfade, zmiana stacji bez przerw, dokładne metadane kodeka);
* LGPL jest spełnione przez dynamiczne linkowanie bibliotek współdzielonych (DLL/.so/.dylib wymienne przez użytkownika) i dołączenie informacji o licencji.

Wariant z podprocesem zostaje w kodzie jako zapasowy. Minimalna kompilacja FFmpeg „tylko audio” jest potrzebna w obu wariantach, bo pełna paczka bibliotek waży ~154 MB.

## Czego nie zweryfikowano

* Podziału nagrań przy zmianie utworu na prawdziwej stacji (logika ma testy, ale nie czekałem na zmianę utworu na żywo).
* Kompilacji i działania na Linuksie i macOS: kod jest przenośny, ale testowany tylko na Windows 11.
* Wielogodzinnej stabilności i ponownego łączenia po zerwaniu sieci.
* Starego serwera `ICY 200 OK` w odtwarzaniu ręcznym (1 taki serwer w teście zbiorczym przeszedł).

## Jak powtórzyć

```powershell
cargo build --release
.\target\release\engine-spike.exe play "https://stream.laut.fm/clubradio24" --ffmpeg C:\narzedzia\ffmpeg\bin\ffmpeg.exe --seconds 20 --volume 0.3
.\target\release\engine-spike.exe make-list --db "%APPDATA%\RadioPyra\fresh.pyra" --sample 300 --out spike-data\lista.tsv
.\target\release\engine-spike.exe probe --list spike-data\lista.tsv --out-dir spike-data\wyniki --ffmpeg <ffmpeg.exe> --jobs 16
```

Wyniki testu 2 (wyłącznie stacje z publicznej bazy) są w `docs/spike/`. Lista testowa z Twoją historią słuchania zostaje lokalnie w `spike-data/` i jest wykluczona z gita.
