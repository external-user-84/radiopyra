# Podpisywanie programu na Windows (SignPath Foundation)

Decyzja D13: instalator i `radiopyra.exe` podpisuje bezpłatnie SignPath Foundation (program dla projektów open source). Wydawca w okienkach Windows: „SignPath Foundation”. Polityka podpisywania: [`CODE_SIGNING_POLICY.md`](../CODE_SIGNING_POLICY.md).

## Warunki SignPath Foundation

* Publiczne repozytorium na licencji OSI (GPL-3.0 ✓) ✓ (od 2026-12-27, D19).
* Pliki budowane wyłącznie przez GitHub Actions na maszynach GitHuba ✓ (`release.yml`).
* Brak kodu zamkniętego ✓. Biblioteki innych autorów (FFmpeg) nie są podpisywane przez nas.
* Uwierzytelnianie dwuskładnikowe (2FA) na GitHubie i w SignPath dla wszystkich członków zespołu.
* Strona „Code signing policy” podlinkowana na stronie projektu i przy pobieraniu ✓ (README i https://radiopyra.com/en/code-signing).

## Kroki (do zrobienia przez autora)

1. ~~Upublicznić repozytorium~~ (zrobione 2026-12-27, D19).
2. Złożyć wniosek: https://signpath.org/apply (gotowe teksty niżej).
3. Po akceptacji, w SignPath:
   * w organizacji dodać zaufany system budowania **GitHub.com** i połączyć go z projektem `radiopyra`;
   * opcjonalnie zainstalować aplikację GitHub **SignPath** (https://github.com/apps/signpath) dla repozytorium;
   * w projekcie utworzyć dwie konfiguracje artefaktów (poniżej) o slugach `app` i `installer`;
   * utworzyć token API użytkownika z prawem „submitter”.
4. W GitHubie: Settings → Secrets and variables → Actions:
   * sekret `SIGNPATH_API_TOKEN` (token z SignPath),
   * zmienna `SIGNPATH_ORGANIZATION_ID`,
   * opcjonalnie zmienne `SIGNPATH_PROJECT_SLUG` (domyślnie `radiopyra`) i `SIGNPATH_POLICY_SLUG` (domyślnie `release-signing`).

Od tej chwili każde wydanie (tag `v*` lub ręczne uruchomienie Release dla Windows) wysyła do SignPath najpierw program, potem instalator. Zasada `release-signing` wymaga zatwierdzenia każdego żądania w SignPath (e-mail od SignPath → „Approve”); przebieg czeka na to do godziny. Bez zmiennej `SIGNPATH_ORGANIZATION_ID` pliki budują się bez podpisu, jak dotąd.

## Teksty do wniosku

Formularz jest po angielsku. Pola z gwiazdką są obowiązkowe.

| Pole | Co wpisać |
|---|---|
| Project Name * | `RadioPyra` |
| Repository URL * | `https://github.com/external-user-84/radiopyra` |
| Homepage URL | `https://radiopyra.com/en/` |
| Download URL | `https://radiopyra.com/en/download` |
| Privacy Policy URL | `https://radiopyra.com/en/privacy` |
| Wikipedia URL | puste |
| Category * | `Audio` |
| Maintainer Type | osoba prywatna (najbliższa pozycja z listy) |
| Build System * | `GitHub Actions` |
| Company Name | puste |
| Primary Discovery Channel * | zgodnie z prawdą, np. wyszukiwarka |

**Tagline \***

> A light, free internet radio player for Windows, Linux and macOS, with search as you type and recording.

**Description \***

> RadioPyra is a small desktop program for listening to internet radio. It keeps a list of tens of thousands of stations from the community project Radio-Browser.info, finds them as you type, plays them, records them and remembers favourites and history. It is written in Rust, licensed under GPL-3.0-or-later, has no ads, accounts or telemetry, and works in English and Polish. It is an independent successor to RadioSure, a Windows player that is no longer developed, and can import its favourites and settings.

**Reputation \***

> RadioPyra is a new project: its first public beta was released in December 2026, so there is no press coverage yet. All releases are built by GitHub Actions from the public source code, with tests on Windows, Linux and macOS, published checksums and VirusTotal results for every file. Download counts: https://github.com/external-user-84/radiopyra/releases

To pole jest naszym słabym punktem: SignPath pyta w nim o popularność. Przed wysłaniem dopisz to, co już jest: liczbę pobrań, gwiazdki, wątki na forach, artykuły.

Zaznacz zgodę na „Code of Conduct” i na przetwarzanie danych; zgoda na inne wiadomości („other communications”) nie jest potrzebna.

## Konfiguracje artefaktów

`app` – folder programu (ZIP z artefaktu GitHuba), podpisywany jest tylko nasz plik wykonywalny:

```xml
<?xml version="1.0" encoding="utf-8"?>
<artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
  <zip-file>
    <pe-file path="radiopyra.exe" product-name="RadioPyra">
      <authenticode-sign />
    </pe-file>
  </zip-file>
</artifact-configuration>
```

`installer` – ZIP z instalatorem:

```xml
<?xml version="1.0" encoding="utf-8"?>
<artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
  <zip-file>
    <pe-file-set product-name="RadioPyra">
      <include path="RadioPyra-*-setup.exe" />
      <for-each>
        <authenticode-sign />
      </for-each>
    </pe-file-set>
  </zip-file>
</artifact-configuration>
```

## Ograniczenia

* Deinstalator (`unins000.exe`) zostaje niepodpisany – Inno Setup podpisuje go w trakcie kompilacji, a SignPath działa dopiero na gotowych plikach.
* SmartScreen i tak może ostrzegać przy pierwszych wydaniach, dopóki program nie zbierze „reputacji” pobrań; podpis znacznie to skraca.
* macOS: podpis Apple później (D13).
