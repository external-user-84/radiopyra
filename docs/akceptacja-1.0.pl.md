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

W toku.
