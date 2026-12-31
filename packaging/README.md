# Wydania RadioPyra

## Windows (lokalnie)

Jednorazowo:

1. **MSYS2** (`winget install MSYS2.MSYS2`), a w nim:
   `pacman -S --needed make diffutils tar xz mingw-w64-ucrt-x86_64-nasm`
   (kompilator to Visual Studio Build Tools, te same, których wymaga Rust)
2. **Inno Setup 6**, co najmniej 6.5.2 (`winget install JRSoftware.InnoSetup`).
3. Minimalny FFmpeg, który staje się częścią `radiopyra.exe` (ok. 2,5 MB
   zamiast ~150 MB; ok. 10 minut):
   w powłoce *MSYS2 UCRT64* w katalogu repozytorium `bash tools/ffmpeg-min/build.sh`
   → `tools/ffmpeg-min/out`.

Wydanie (wersja z `Cargo.toml`):

```powershell
packaging\windows\build-release.ps1
```

W `target\dist` powstaje:

* `RadioPyra-<wersja>-setup.exe` – instalator (bez uprawnień administratora;
  „dla wszystkich użytkowników” do wyboru),
* `RadioPyra-<wersja>-portable-win64.zip` – wersja przenośna (`portable.txt`
  → dane w folderze `data` obok programu),
* `SHA256SUMS-win64.txt`.

Skrypt pilnuje, by `radiopyra.exe` nie potrzebował plików, których nie ma
w świeżo zainstalowanym Windowsie (np. `VCRUNTIME140.dll`).

Podpisywanie: zmienna `RADIOPYRA_SIGN` z poleceniem podpisu (np. `signtool
sign /fd sha256 /a /tr <serwer znacznika czasu> /td sha256`); skrypt dopisuje
ścieżkę pliku na końcu. Podpis dostają trzy pliki: program, deinstalator
(instalator rozpakowuje i uruchamia ten sam plik) i instalator. Bez podpisu na
którymkolwiek z nich zatrzyma go inteligentna kontrola aplikacji Windows
(Smart App Control). Z `-Program <ZIP ze szkicu wydania>` skrypt niczego nie
kompiluje, tylko podpisuje i pakuje program zbudowany przez GitHub. Kroki
w `docs/podpisywanie.pl.md`.

## Linux i macOS

Budują się w GitHub Actions (`release.yml`), ale skrypty działają też lokalnie:

* `packaging/linux/build-appimage.sh` – AppImage (FFmpeg w `usr/lib`,
  znajdowany przez RPATH). Budować na najstarszym wspieranym systemie
  (w CI Ubuntu 22.04), bo glibc nie jest dołączany. Potrzebny `appimagetool`.
* `packaging/linux/com.radiopyra.RadioPyra.yml` – Flatpak (freedesktop 25.08),
  **na razie poza wydaniami** (D12: w piaskownicy odtwarzanie staje na „Buforowanie”):
  `flatpak-builder --user --install-deps-from=flathub --force-clean build packaging/linux/com.radiopyra.RadioPyra.yml`.
  Cargo pobiera skrzynki w trakcie budowy; Flathub wymagałby źródeł offline.
* `packaging/macos/build-dmg.sh` – `RadioPyra.app` w obrazie DMG, podpis ad hoc
  (bez konta Apple Developer macOS przy pierwszym uruchomieniu pyta o zgodę:
  Ustawienia systemowe → Prywatność i ochrona → „Otwórz mimo to”). Z kontem: `RADIOPYRA_SIGN_ID="Developer ID Application: …"`,
  potem notaryzacja (`xcrun notarytool`). Na razie tylko Apple Silicon (arm64).

Ograniczenia: we Flatpaku „Uruchom wraz z systemem” nie działa (wymaga portalu
Background); w wersji przenośnej Windows panel multimediów pokazuje „Nieznana
aplikacja” (nazwę bierze ze skrótu w menu Start, który tworzy instalator).

## Języki

Instalator, wpisy w menu Linuksa i opis w sklepach z programami są w tych samych
17 językach co program.

* **Windows** (`packaging/windows/radiopyra.iss`): instalator sam bierze język
  wyświetlania Windows i o nic nie pyta; gdy takiego języka nie ma, mówi po
  angielsku (dlatego `en` jest pierwszy na liście `[Languages]`). Odmiany regionalne
  (de-AT, es-MX, pt-BR, nn-NO) trafiają do swojego języka. Język poprzedniej
  instalacji się nie liczy (`UsePreviousLanguage=no`), bo pierwsze wersje znały tylko
  polski i angielski. Inny język na próbę: `RadioPyra-<wersja>-setup.exe /LANG=cs`
  (kody jak w programie).
* Komunikaty kreatora pochodzą z plików `.isl` dołączonych do Inno Setup. Chińskiego
  uproszczonego tam nie ma, więc `packaging/windows/languages/ChineseSimplified.isl`
  to nasze własne tłumaczenie. Kompilator ostrzega, gdy nowsze Inno Setup ma komunikat,
  którego tam brakuje (do czasu dopisania będzie po angielsku). Brak któregoś pliku
  językowego albo za stare Inno Setup przerywa budowę z komunikatem.
* Licencja zostaje po angielsku: GNU GPL nie ma oficjalnych tłumaczeń.
* **Linux**: `com.radiopyra.RadioPyra.desktop` i `.metainfo.xml` (tu `zh` i `pt` bez
  kraju, żeby pasowały do wszystkich odmian).
* **macOS**: lista `CFBundleLocalizations` w `build-dmg.sh`; dzięki niej menu i okna
  dodawane przez system są w języku użytkownika.

Nowy język dopisuje się w `[Languages]` i `[CustomMessages]` skryptu instalatora,
w obu plikach dla Linuksa i na liście dla macOS.

## GitHub Actions

* `.github/workflows/ci.yml` – formatowanie, clippy i testy na wszystkich trzech
  systemach: przy pushu, w pull requestach i co tydzień (D11). Zmiany samych
  tekstów i strony WWW niczego nie uruchamiają.
* Podpis Windows: jeszcze go nie ma. Będzie z Certum, robiony ręcznie na komputerze
  autora po zbudowaniu szkicu (D23, kroki w `docs/podpisywanie.pl.md`). Kroki SignPath
  w `release.yml` są wyłączone (odmowa 2026-12-31).
* **Numer wersji** jest w jednym miejscu: `version` w głównym `Cargo.toml` (po zmianie
  `cargo update --workspace --offline`). Wersje próbne: `1.0.0-beta.1`; program uznaje
  `1.0.0` za nowszą. Do właściwości plików Windows i `Info.plist`, gdzie wolno wpisać
  tylko liczby, trafia `1.0.0`. Dopisz też wersję w
  `packaging/linux/com.radiopyra.RadioPyra.metainfo.xml` i opis w `packaging/notes/`.
* `.github/workflows/release.yml` – po tagu `v*` (musi zgadzać się z `Cargo.toml`)
  szkic wydania, z „-” w wersji oznaczony jako wydanie próbne, z instalatorem
  i ZIP-em dla Windows, AppImage, DMG oraz `SHA256SUMS.txt`.
  Każdy z tych plików dostaje potwierdzenie pochodzenia (D22), a przebieg sprawdza
  je, zanim powstanie szkic.
  Uruchomienie ręczne buduje te same pliki jako artefakty przebiegu (wybór
  platformy); opcja `flatpak` buduje tylko Flatpaka, do dalszych prób.

## Wyniki VirusTotal na stronie

Dopóki pliki nie są podpisane, wyników nie ma na stronie: `virustotal.json`
jest pusty (`{}`), a FAQ mówi ogólnie o możliwych fałszywych alarmach. Od
pierwszego podpisanego wydania robi się to tak.

Po opublikowaniu wydania każdy plik dostaje skan na https://www.virustotal.com
(zakładka „URL” z adresem pliku na GitHubie albo „File” z plikiem). Wynik
wpisuje się ręcznie w `www/site/virustotal.json`, pod sumą SHA-256 pliku:

```json
{ "<sha256>": { "bad": 0, "of": 70, "date": "2026-12-27" } }
```

i wgrywa stronę (`www/deploy.sh live`). Wpisuje się liczby takie, jakie są,
także gdy jakiś program ostrzega; fałszywy alarm zgłasza się jego producentowi
(Microsoft: https://www.microsoft.com/en-us/wdsi/filesubmission, „Software
developer”, wymaga konta). „No security vendors flagged” bez listy programów
pod spodem znaczy, że skanu jeszcze nie było: trzeba odświeżyć raport.
Sumy, których nie ma w pliku, są na stronie po prostu bez wyniku.

## Ogłoszenie nowej wersji w programie

Program co 12 h (i na żądanie w oknie „O programie”) sprawdza
`https://radiopyra.com/app/latest.json` i jego podpis `latest.json.sig`, a gdy
strona nie odpowiada, te same pliki dołączone do najnowszego wydania na GitHubie
(D19; GitHub pomija przy tym wydania próbne). Podpis
robi klucz domowy, jedyny, któremu program ufa przy wydaniach. Zapowiedź
zawiera wersję, opis zmian oraz adres, rozmiar i SHA-256 instalatora Windows.

1. Opublikuj wydanie na GitHubie (szkic robi `release.yml`) i pobierz z niego
   **gotowy, podpisany** instalator (podpis kodu zmienia plik, więc sumę liczy się
   na końcu).
2. Opis zmian jest w `packaging/notes/<wersja>.pl.txt` i `.en.txt` (ten sam trafia
   do wydania na GitHubie).
3. Przygotuj i podpisz zapowiedź:

```powershell
.\target\release\pyra-builder.exe announce --setup RadioPyra-1.0.0-setup.exe --url https://github.com/external-user-84/radiopyra/releases/download/v1.0.0/RadioPyra-1.0.0-setup.exe --page https://radiopyra.com/pobierz --notes-pl packaging\notes\1.0.0.pl.txt --notes-en packaging\notes\1.0.0.en.txt --date 2026-12-31 --out latest.json --secret-key KLUCZE\db-signing.secret
```

4. Dołącz `latest.json` i `latest.json.sig` do wydania na GitHubie i wgraj je do
   `public_html/app/`. Od tej chwili programy pokazują nową wersję.
5. Sprawdź: `cargo test -p radiopyra-app -- --ignored announcement --nocapture`
   (pyta stronę tym samym kodem co program) i `node check.mjs https://radiopyra.com`
   w `www/`.

Zapowiedź jest potrzebna po **każdym** wydaniu, także pierwszym i próbnym. Dopóki
jej nie ma, program nie wie, czy jest aktualny, i odpowiada „Nie udało się
sprawdzić, spróbuj później”.

### Aktualizacja jednym kliknięciem (Windows)

Kopia z instalatora ma w oknie nowej wersji przycisk „Zaktualizuj teraz”:
program pobiera instalator, porównuje go z podpisaną zapowiedzią i uruchamia z
`/SILENT /UPDATE=1`. Instalator prosi działający program o zamknięcie
(`--quit`), podmienia pliki i uruchamia nową wersję, która gra dalej, jeśli
stacja grała. Kopie przenośne, Linux i macOS dostają link do strony.

Próba na miejscu, bez ruszania prawdziwej instalacji: kompilacja `dev` czyta
wersję z `version.txt` obok programu, a adres i dodatkowy klucz ze zmiennych
`RADIOPYRA_UPDATE_URL` (także `http://127.0.0.1…`) i `RADIOPYRA_UPDATE_KEY`;
instalator zbudowany z `/DTestInstall` to osobny program bez skrótów i wpisów.
W wydaniach tych zmiennych nie ma.
