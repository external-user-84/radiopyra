<p align="center">
  <a href="https://radiopyra.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/img/banner-pl-dark.webp">
      <img src=".github/img/banner-pl-light.webp" alt="RadioPyra - radio z całego świata w małym oknie. Na Windows, Linux i macOS." width="100%">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/external-user-84/radiopyra/actions/workflows/ci.yml"><img src="https://github.com/external-user-84/radiopyra/actions/workflows/ci.yml/badge.svg" alt="Sprawdzanie kodu"></a>
  <img src=".github/img/badge-systems.svg" alt="Windows, Linux, macOS">
  <img src=".github/img/badge-rust.svg" alt="Napisane w Ruście">
  <img src=".github/img/badge-languages-pl.svg" alt="17 języków">
  <a href="LICENSE"><img src=".github/img/badge-license-pl.svg" alt="Licencja GPL-3.0 lub nowsza"></a>
</p>

<p align="center">
  <a href="https://radiopyra.com/"><b>Strona projektu</b></a> &nbsp;|&nbsp;
  <a href="https://github.com/external-user-84/radiopyra/releases"><b>Pobierz</b></a> &nbsp;|&nbsp;
  <a href="docs/instrukcja.pl.md"><b>Instrukcja</b></a> &nbsp;|&nbsp;
  <a href="CHANGELOG.pl.md"><b>Co nowego</b></a> &nbsp;|&nbsp;
  <a href="README.md"><b>In English</b></a>
</p>

# RadioPyra

RadioPyra to darmowy odtwarzacz radia internetowego na Windows, Linux i macOS. Wpisujesz nazwę, gatunek, miasto albo kraj, klikasz dwa razy stację i gra. Do wyboru jest ponad 60 000 stacji, a lista powstaje na nowo każdej nocy.

To mały, natywny program napisany w Ruście: instalator ma 10 MB, a podczas grania program zajmuje ok. 17 MB własnej pamięci. Bez konta, bez reklam, bez telemetrii i bez strony internetowej udającej aplikację.

Jeśli brakuje Ci **RadioSure**, poczujesz się jak w domu. RadioPyra ma to samo małe, klasyczne okno i przy pierwszym uruchomieniu przeniesie Twoje ulubione, historię i ustawienia. To niezależny projekt, napisany od zera.

*Pyra* to w Poznaniu i okolicach po prostu ziemniak. Stąd logo.

> [!NOTE]
> Obecna wersja to **1.0.0-beta.5**. Wszystko, co zaplanowano na 1.0, już jest i działa. Zostały podpis wydawcy na plikach dla Windows i uwagi od większej liczby osób. [Napisz](https://github.com/external-user-84/radiopyra/issues/new/choose), co u Ciebie nie działa.

## Jak to wygląda

| Motyw jasny | Motyw ciemny |
|:---:|:---:|
| ![RadioPyra w jasnym motywie: pole szukania, lista stacji, spektrum i przyciski odtwarzania](.github/img/window-pl-light.webp) | ![To samo okno w ciemnym motywie](.github/img/window-pl-dark.webp) |

<details>
<summary><b>Małe okno, korektor i opcje nagrywania</b></summary>

<br>

<p align="center">
  <img src=".github/img/compact-pl.webp" alt="Okno zwinięte do samego odtwarzacza w trakcie nagrywania stacji" width="60%">
</p>
<p align="center">
  <img src=".github/img/equalizer-pl.webp" alt="Korektor z pięcioma suwakami" width="46%">
  &nbsp;&nbsp;
  <img src=".github/img/recording-pl.webp" alt="Opcje nagrywania: folder, podział na utwory, MP3" width="50%">
</p>

</details>

## Co jest w środku

**Szukanie stacji**

- ponad 60 000 stacji z [Radio-Browser.info](https://www.radio-browser.info), odświeżanych codziennie, bez martwych i powtórzonych,
- wyniki w trakcie pisania, także bez polskich znaków, i filtry: kraj, gatunek, język, kodek,
- własne stacje, pliki `.m3u`, `.pls`, `.asx` i `.url` przeciągnięte na okno, adresy ze schowka.

**Słuchanie**

- MP3, AAC, HE-AAC, Ogg, Opus, FLAC i HLS, także ze starych serwerów SHOUTcast,
- ulubione z grupami, historia stacji i historia utworów z wyszukiwaniem,
- korektor z gotowymi i własnymi ustawieniami, płynne przejście między stacjami, wyłącznik czasowy,
- okładki utworów, systemowy panel multimediów, klawisze multimedialne i skróty globalne.

**Nagrywanie**

- dokładnie tak, jak nadaje stacja, bez utraty jakości, albo do MP3 z opisem utworu,
- z podziałem na utwory i od początku tego, który właśnie leci,
- z pomijaniem krótkich fragmentów i utworów, które już masz.

**Lekkość i prywatność**

- jeden natywny program: ok. 17 MB własnej pamięci i ok. 2% jednego rdzenia procesora w tle,
- żadnych statystyk ani identyfikatorów, nikt się nie dowie, czego słuchasz,
- działa przez proxy: systemowe, HTTP lub SOCKS5, także z hasłem,
- mówi w 17 językach, a własne tłumaczenie dodasz bez czekania na nową wersję,
- może być przenośny: rozpakuj go na pendrive, a wszystkie dane zostaną obok programu.

## Instalacja

Pobierz plik dla swojego systemu ze strony [Releases](https://github.com/external-user-84/radiopyra/releases):

| System | Plik | Uwagi |
|---|---|---|
| Windows 10 i 11 | `RadioPyra-…-setup.exe` | nie wymaga uprawnień administratora |
| Windows, wersja przenośna | `RadioPyra-…-portable-win64.zip` | rozpakuj i uruchom `radiopyra.exe` |
| Linux 64-bitowy | `RadioPyra-…-x86_64.AppImage` | pozwól uruchamiać plik jako program; glibc 2.35 lub nowsza (Ubuntu 22.04, Mint 21, Debian 12…) |
| macOS, procesory Apple | `RadioPyra-…-macos-arm64.dmg` | M1 i nowsze |

> [!IMPORTANT]
> Pliki nie mają jeszcze podpisu wydawcy, więc przy pierwszym uruchomieniu Windows może pokazać okno „System Windows ochronił ten komputer” („Więcej informacji” → „Uruchom mimo to”), a macOS poprosi o zgodę w Ustawienia systemowe → Prywatność i ochrona („Otwórz mimo to”). Sumy kontrolne są w pliku `SHA256SUMS.txt` przy każdym wydaniu. Pliki dla Windows podpisze SignPath Foundation, zobacz [zasady podpisywania](CODE_SIGNING_POLICY.pl.md).

„Source code” na stronie wydania to same źródła, nie program.

Wydania nowsze niż 1.0.0-beta.5 mają też podpisane potwierdzenie GitHuba, że każdy plik powstał z publicznego kodu, z podaniem commita i przebiegu budowania. Pobrany plik sprawdzisz programem [GitHub CLI](https://cli.github.com):

```
gh attestation verify RadioPyra-…-setup.exe --repo external-user-84/radiopyra
```

## Aktualizacje

Lista stacji odświeża się sama. Gdy wyjdzie nowa wersja programu, RadioPyra o tym powie, a na Windowsie pobierze ją i zainstaluje po jednym kliknięciu. Zapowiedź jest podpisana (Ed25519), a instalator rusza tylko wtedy, gdy jego rozmiar i SHA-256 zgadzają się z podpisanymi. Oba sprawdzenia można wyłączyć w opcjach.

## Dokumentacja

| Dokument | Dla kogo |
|---|---|
| [Instrukcja](docs/instrukcja.pl.md) | dla wszystkich: instalacja, szukanie, nagrywanie, skróty, gdy coś nie działa |
| [Co nowego](CHANGELOG.pl.md) | dla wszystkich |
| [Jak pomóc](CONTRIBUTING.md#po-polsku) | dla osób, które chcą zgłosić błąd, tłumaczyć lub programować |
| [Bezpieczeństwo](SECURITY.md#po-polsku) | dla osób, które znalazły lukę |
| [Budowanie i paczki](docs/building.en.md) | dla programistów (po angielsku) |
| [Baza stacji](docs/baza-stacji.pl.md), [decyzje](docs/decyzje.md), [specyfikacja](docs/specyfikacja-1.0.pl.md) | dla programistów |

## Budowanie ze źródeł

Potrzebne są stabilny Rust, libclang i pliki deweloperskie FFmpeg.

```sh
git clone https://github.com/external-user-84/radiopyra.git
cd radiopyra
bash tools/ffmpeg-min/build.sh          # mały FFmpeg, tylko dźwięk -> tools/ffmpeg-min/out
FFMPEG_DIR=tools/ffmpeg-min/out cargo run --release -p radiopyra
```

Tak jest na Linuksie i macOS; na Windowsie potrzebne są dwa ustawienia więcej. Te ustawienia, pakiety systemowe, układ repozytorium i tworzenie instalatorów opisuje [docs/building.en.md](docs/building.en.md).

## Pomoc i współpraca

Coś nie działa, czegoś brakuje, chcesz przetłumaczyć RadioPyra na swój język? [Załóż zgłoszenie](https://github.com/external-user-84/radiopyra/issues/new/choose), może być po polsku. Nie trzeba umieć programować: dobry opis błędu jest równie cenny jak kod. Więcej w [CONTRIBUTING.md](CONTRIBUTING.md#po-polsku).

Brakuje stacji albo ma zły adres? Dodaj ją lub popraw w [Radio-Browser.info](https://www.radio-browser.info), a RadioPyra przejmie zmianę następnej nocy.

## Licencja

RadioPyra to wolne oprogramowanie na licencji **GNU GPL w wersji 3 lub nowszej** ([LICENSE](LICENSE)). Copyright © 2026 Jakub Górny i współtwórcy.

Nazwa **RadioPyra** i logo nie są objęte GPL: kopie projektu muszą nosić inną nazwę.

Składniki innych autorów mają własne licencje: FFmpeg (LGPL), LAME (LGPL), Slint (GPL), Symphonia (MPL-2.0), rustls, SQLite (domena publiczna) i inne biblioteki na licencjach MIT, Apache-2.0, BSD, ISC lub Zlib. Dane stacji pochodzą z Radio-Browser.info (domena publiczna).
