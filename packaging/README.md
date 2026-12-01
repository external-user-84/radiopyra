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

## GitHub Actions

* `.github/workflows/ci.yml` – formatowanie, clippy i testy na Windows,
  Linuksie i macOS przy każdym pushu/PR.
* `.github/workflows/release.yml` – po tagu `v*` szkic wydania z instalatorem,
  ZIP-em i sumami kontrolnymi.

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
