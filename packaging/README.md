# Wydania RadioPyra

## Windows (lokalnie)

Jednorazowo:

1. **MSYS2** (`winget install MSYS2.MSYS2`), a w nim:
   `pacman -S --needed make diffutils tar xz mingw-w64-ucrt-x86_64-gcc mingw-w64-ucrt-x86_64-nasm mingw-w64-ucrt-x86_64-pkgconf`
2. **Inno Setup 6** (`winget install JRSoftware.InnoSetup`).
3. Minimalny FFmpeg (ok. 2,5 MB zamiast ~150 MB; kilka minut):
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

Podpisywanie: zmienna `RADIOPYRA_SIGN` z poleceniem podpisu (np. `signtool
sign /fd sha256 /a /tr <serwer znacznika czasu> /td sha256`); skrypt dopisuje
ścieżkę pliku na końcu.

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
  prawy klik → Otwórz). Z kontem: `RADIOPYRA_SIGN_ID="Developer ID Application: …"`,
  potem notaryzacja (`xcrun notarytool`). Na razie tylko Apple Silicon (arm64).

Ograniczenia: we Flatpaku „Uruchom wraz z systemem” nie działa (wymaga portalu
Background); w wersji przenośnej Windows panel multimediów pokazuje „Nieznana
aplikacja” (nazwę bierze ze skrótu w menu Start, który tworzy instalator).

## GitHub Actions

* `.github/workflows/ci.yml` – formatowanie, clippy i testy na Windows,
  Linuksie i macOS przy każdym pushu/PR.
* Podpis Windows: SignPath Foundation, kroki w `release.yml` włączane zmiennymi
  repozytorium – zob. `docs/podpisywanie.pl.md`.
* `.github/workflows/release.yml` – po tagu `v*` szkic wydania z instalatorem
  i ZIP-em dla Windows, AppImage, DMG oraz `SHA256SUMS.txt`.
  Uruchomienie ręczne buduje te same pliki jako artefakty przebiegu (wybór
  platformy); opcja `flatpak` buduje tylko Flatpaka, do dalszych prób.

## Ogłoszenie nowej wersji w programie

Program co 12 h sprawdza `https://radiopyra.com/app/latest.json` i jego podpis
`latest.json.sig` (klucz domowy – jedyny, któremu program ufa przy wydaniach):

```json
{
  "version": "1.0.0",
  "date": "2026-12-20",
  "page": "https://radiopyra.com/pobierz",
  "notes": { "pl": "Co nowego…", "en": "What's new…" },
  "windows": { "url": "https://…/RadioPyra-1.0.0-setup.exe", "sha256": "…", "size": 10160000 }
}
```

```powershell
.\target\release\pyra-builder.exe sign-app --manifest latest.json --secret-key KLUCZE\db-signing.secret
```

Oba pliki trafiają do `public_html/app/` na serwerze.
