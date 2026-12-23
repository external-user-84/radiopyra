# Wdrożenie: codzienna baza stacji na Hostido

Serwer: hosting współdzielony Hostido (CloudLinux 8, LiteSpeed), dostęp przez SSH.

W poleceniach poniżej `KONTO`, `SERWER`, `PORT`, `KLUCZ_SSH` i `KLUCZE` to nazwy
zastępcze. Prawdziwe wartości są poza repozytorium, w pliku `hostido.md` w
folderze z kluczami podpisu.

## Co działa na serwerze

| Ścieżka | Zawartość |
|---|---|
| `~/radiopyra/bin/pyra-builder` | statyczna kompilacja Linux (musl) narzędzia `tools/pyra-builder` |
| `~/radiopyra/bin/build-db.sh` | skrypt crona (kopia: `deploy/hostido/build-db.sh`) |
| `~/radiopyra/keys/server.secret` | **klucz podpisu serwera**, `chmod 600`, wygenerowany na serwerze i nigdy go nie opuszcza |
| `~/radiopyra/keys/server.pub` | klucz publiczny serwera (`31f44a7e…1103`) |
| `~/radiopyra/work/` | pobrany JSON z Radio-Browser i zbudowana baza |
| `~/radiopyra/logs/build.log` | dziennik (ostatnie 2000 linii) |
| `~/domains/radiopyra.com/public_html/db/` | publikacja: `manifest.json`, `manifest.json.sig`, `fresh-*.pyra.zst` (3 ostatnie), `.htaccess` (kopia: `deploy/hostido/db.htaccess`) |
| `~/git/radiopyra.git` | prywatne repozytorium git projektu (remote `hostido`) |

Cron (crontab użytkownika, DirectAdmin „direct_crons”):

```
17 4 * * * /home/KONTO/radiopyra/bin/build-db.sh >/dev/null 2>&1
```

Pierwsze uruchomienie (2026-11-30): 51 685 stacji, 24 s łącznie, 7,5 MB do pobrania.

## Klucze, którym ufa aplikacja

Aplikacja będzie miała wbudowane **dwa** klucze publiczne:

* `31f44a7ee3657acac54918c30ca1e7c6bfe6aa03eaaf7042c01510b0da8b1103` – serwerowy (podpisuje codzienne bazy);
* `40229826a69e94eb94713a7fdf76a5d7ca6aed28868615a78ad2f8192aa11805` – domowy, zapasowy (klucz prywatny w `KLUCZE`).

Jeśli konto na Hostido zostanie przejęte: wygenerować nowy klucz serwera, wydać wersję aplikacji, która nie ufa już staremu, a do tego czasu podpisywać bazy kluczem domowym.

## Typowe czynności

Sprawdzenie ostatniego przebiegu:

```powershell
ssh -i KLUCZ_SSH -p PORT KONTO@SERWER "tail -n 20 ~/radiopyra/logs/build.log"
```

Ręczne uruchomienie:

```powershell
ssh -i KLUCZ_SSH -p PORT KONTO@SERWER "~/radiopyra/bin/build-db.sh; tail -n 12 ~/radiopyra/logs/build.log"
```

Aktualizacja programu na serwerze (po zmianach w `pyra-builder` lub `radiopyra-stations`). Kompilacja z Windows przez zig:

```powershell
$env:PATH = "C:\narzedzia\zig-venv\Lib\site-packages\ziglang;$env:PATH"
cargo zigbuild --release --target x86_64-unknown-linux-musl -p pyra-builder
scp -i KLUCZ_SSH -P PORT target\x86_64-unknown-linux-musl\release\pyra-builder deploy\hostido\build-db.sh KONTO@SERWER:radiopyra/bin/
```

Test z perspektywy aplikacji:

```powershell
.\target\release\pyra-builder.exe update --manifest-url https://radiopyra.com/db/manifest.json --public-key KLUCZE\server.pub --dir $env:TEMP\pyra-test
```
