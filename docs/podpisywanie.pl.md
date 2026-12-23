# Podpisywanie programu na Windows (SignPath Foundation)

Decyzja D13: instalator i `radiopyra.exe` podpisuje bezpłatnie SignPath Foundation (program dla projektów open source). Wydawca w okienkach Windows: „SignPath Foundation”. Polityka podpisywania: [`CODE_SIGNING_POLICY.md`](../CODE_SIGNING_POLICY.md).

## Warunki SignPath Foundation

* Publiczne repozytorium na licencji OSI (GPL-3.0 ✓) – czyli **dopiero po upublicznieniu** (D6, przed 1.0).
* Pliki budowane wyłącznie przez GitHub Actions na maszynach GitHuba ✓ (`release.yml`).
* Brak kodu zamkniętego ✓. Biblioteki innych autorów (FFmpeg) nie są podpisywane przez nas.
* Uwierzytelnianie dwuskładnikowe (2FA) na GitHubie i w SignPath dla wszystkich członków zespołu.
* Strona „Code signing policy” podlinkowana na stronie projektu i przy pobieraniu ✓ (README, później radiopyra.com).

## Kroki (do zrobienia przez autora)

1. Upublicznić repozytorium (szczegóły konta Hostido usunięto 2026-12-23, D11). Nie wystarczy przełączyć obecnego: stare przebiegi Actions prowadzą do commitów sprzed czyszczenia. Trzeba założyć nowe repozytorium `radiopyra` i wysłać do niego historię, a obecne zostawić prywatne pod inną nazwą.
2. Złożyć wniosek: https://signpath.org/apply (projekt: RadioPyra, repozytorium github.com/external-user-84/radiopyra).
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

## Konfiguracje artefaktów

`app` – folder programu (ZIP z artefaktu GitHuba), podpisywany jest tylko nasz plik wykonywalny:

```xml
<?xml version="1.0" encoding="utf-8"?>
<artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
  <zip-file>
    <pe-file path="radiopyra.exe">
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
    <pe-file-set>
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
