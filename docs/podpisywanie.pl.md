# Podpisywanie programu na Windows

Pliki nie są jeszcze podpisane. Polityka podpisywania: [`CODE_SIGNING_POLICY.md`](../CODE_SIGNING_POLICY.md).

## Stan po odmowie SignPath (2026-12-31)

Decyzja D13 zakładała bezpłatny podpis od SignPath Foundation. 31 grudnia 2026 przyszła odmowa: projekt jest za mało znany. Zastrzeżeń do programu ani do sposobu budowania nie ma. SignPath patrzy na gwiazdki, forki i współtwórców na GitHubie, artykuły, dyskusje (Reddit, Stack Overflow, YouTube) i dłuższą aktywność. Wniosek można złożyć ponownie, gdy projekt będzie bardziej rozpoznawalny.

| Droga | Koszt | Czy dla nas |
|---|---|---|
| **Certum Open Source w chmurze** | 244,77 zł rocznie | tak, od razu; opis niżej |
| SignPath Foundation, drugi raz | 0 zł | później, gdy projekt będzie bardziej znany |
| OSSign (ossign.org, Szwecja) | 0 zł | najwcześniej latem 2027: wymaga co najmniej 6 miesięcy aktywności i społeczności, a teraz nie przyjmuje wniosków |
| Płatny SignPath | od 500 USD rocznie | nie: certyfikat wystawiają tylko zarejestrowanym organizacjom |
| Azure Artifact Signing | ok. 10 USD miesięcznie | nie: osoby prywatne tylko z USA i Kanady |
| Microsoft Store (MSIX) | 0 zł | jako dodatek po 1.0: podpis Microsoftu, bez ostrzeżeń, ale osobna paczka i osobny sposób aktualizacji |

## Certum Open Source Code Signing

Polski urząd, certyfikat tylko dla osób prywatnych z projektem open source, na rok. Ceny brutto ze sklepu Certum, stan na 2026-12-31:

* **w chmurze, 244,77 zł rocznie**: podpis przez SimplySign (kod z telefonu), bez sprzętu, do 5000 podpisów miesięcznie. Pierwszy wybór;
* **zestaw z kartą i czytnikiem, 367,77 zł**, potem sam certyfikat na tę kartę 121,77 zł rocznie. Po dwóch latach wychodzi tyle samo co chmura, taniej dopiero od trzeciego. Karta działa tylko na własnym komputerze.

Potrzebne: potwierdzenie tożsamości (automatyczne, w punkcie, u notariusza albo zdjęcia z dokumentem), rachunek za media na swoje nazwisko i publiczna strona projektu, z której wynika związek z tą osobą (`https://github.com/external-user-84/radiopyra`). Wydawca w Windows: „Open Source Developer, <imię i nazwisko>”. Programu nie wolno udostępniać komercyjnie, bo Certum unieważni certyfikat.

### Jak podpisywać

Trzy pliki w dwóch krokach, bo podpisany program i deinstalator wchodzą do środka instalatora. Są dwa sposoby:

1. **Na własnym komputerze** (od tego zaczynamy): `RADIOPYRA_SIGN` w `build-release.ps1` i SimplySign Desktop, oficjalny program Certum. Kod z telefonu przy każdym wydaniu, więc klucz do kodów nie opuszcza telefonu. Wada: pliki dla Windows nie powstają wtedy w GitHubie i nie mają potwierdzenia pochodzenia (D22).
2. **W GitHub Actions** (dopiero po pisemnej zgodzie Certum): pliki dalej powstają tylko w `release.yml`, a potwierdzenie pochodzenia obejmuje podpisane pliki. Certum nie ma na to własnego narzędzia. Robi to `ssign` (https://github.com/Le-Syl21/ssign, MIT, Rust), nieoficjalny klient SimplySign. Wymaga zapisania w GitHubie stałego klucza do kodów jednorazowych: kto ma ten klucz i adres e-mail konta, może podpisywać w imieniu autora. Dlatego:
   * sekrety tylko w środowisku `signing` z wymaganą zgodą autora (Settings → Environments → Required reviewers), nigdy jako zwykłe sekrety repozytorium. Wpisuje je autor;
   * narzędzie w ustalonej wersji, zbudowane ze źródeł, po przejrzeniu kodu;
   * gdyby klucz wyciekł: nowy kod QR w SimplySign, a w razie nadużycia unieważnienie certyfikatu.

### Czy Certum pozwala podpisywać automatycznie

Sprawdzone 2026-12-31. Wprost nie ma ani zgody, ani zakazu:

* [Warunki użytkowania certyfikatów niekwalifikowanych](https://files.certum.eu/documents/repo_pl/PL_14_warunki_uzyt_cert_niekw/War_uzyt_certyf_NQ.pdf), 5.2: subskrybent kontroluje używanie klucza, chroni związane z nim informacje, a certyfikatu używa tylko osoba uprawniona. O automatach nic.
* Kodeks Postępowania Certyfikacyjnego 8.5, 6.4.2 i 6.4.3: dane aktywujące klucz najlepiej pamiętać, a nie zapisywać; zapisane trzeba chronić tak jak sam klucz i trzymać w jednej kopii. Klucz do kodów w GitHubie byłby drugą kopią obok telefonu. O telefonie „pod wyłączną kontrolą” Kodeks mówi przy certyfikatach wystawianych w trakcie podpisywania, czyli przy innej usłudze.
* [Zasady CA/Browser Forum](https://cabforum.org/working-groups/code-signing/requirements/), 9.6.3: wyłącznej kontroli nad kluczem i hasłami wymagają tam, gdzie klucz jest dostępny poza usługą podpisującą. Przy każdym certyfikacie trzeba zapobiegać nadużyciom.

Osobnego regulaminu SimplySign dla certyfikatów Code Signing nie znaleziono. Za złamanie warunków Certum może unieważnić certyfikat, więc o zgodę trzeba zapytać (infolinia@certum.pl).

### Przegląd kodu `ssign`

Wersja 0.1.13, commit `4b6978436e7c86b0b82542ae2a486a28040316cc`, przeczytane 2026-12-31. Bez modułu `ssign-pkcs11`, którego nie potrzebujemy, i bez kodu bibliotek zewnętrznych. Narzędzie nie było uruchamiane.

* Łączy się tylko z `cloudsign.webnotarius.pl` (SimplySign) i `time.certum.pl` (znacznik czasu). Przekierowania i odnośniki poza serwer Certum odrzuca, więc dane logowania nie wyjdą gdzie indziej.
* Do Certum wysyła skrót pliku, a nie sam plik. Otrzymany podpis sprawdza z certyfikatem, zanim go wstawi.
* Kod jednorazowy liczy na miejscu, sekrety czyści z pamięci. Nie uruchamia innych programów.
* Zostawia na dysku plik sesji (`ssign/session.json`), którym przez około pół godziny można podpisywać bez kodu. Na maszynach GitHuba znika razem z maszyną, na własnym komputerze trzeba go usunąć po podpisaniu.
* Przedstawia się serwerowi jako SimplySign Desktop, bez umowy z Certum. Zmiana po stronie Certum może je zepsuć z dnia na dzień.

Niczego podejrzanego nie ma. Przy innej wersji przejrzeć różnice od tego commita.

## Co daje podpis, a czego nie

Sprawdzone 2026-12-30 w Windows Sandbox (Windows 11 24H2):

* **Inteligentna kontrola aplikacji (Smart App Control)** jest tam włączona i nie wpuszcza niepodpisanych plików, których Microsoft nie zna: ani programów, ani bibliotek DLL („Zasady kontroli aplikacji zablokowały ten plik”, błąd 4551, zdarzenie 3077 w dzienniku CodeIntegrity). Nie ma przy tym przycisku „Uruchom mimo to”. Tak samo może być na świeżo zainstalowanym Windows 11. Podpis zaufanego urzędu rozwiązuje to od razu.
* **SmartScreen i Edge** („Windows ochronił ten komputer”, „rzadko pobierany plik”) patrzą na reputację. Podpis jej nie zastępuje, ale sprawia, że zbiera się na konto wydawcy i przechodzi na kolejne wersje. Przy pierwszych podpisanych wydaniach ostrzeżenie może się jeszcze pojawiać. Certyfikat EV od 2024 r. tego nie omija.

Podpis musi mieć **każdy** plik wykonywalny, który uruchamia się u użytkownika:

| Plik | Skąd |
|---|---|
| `radiopyra.exe` | nasz program; FFmpeg i biblioteka C są w środku (D21), więc nie ma osobnych DLL |
| `uninst-*.exe` | deinstalator z Inno Setup. Instalator rozpakowuje ten sam plik do folderu tymczasowego i z niego działa, więc bez podpisu zatrzyma się zaraz po starcie |
| `RadioPyra-<wersja>-setup.exe` | instalator |

## SignPath Foundation: przy ponownym wniosku

Do użycia, gdy projekt będzie bardziej znany. Kroki podpisywania przez SignPath są w `release.yml`, wyłączone, dopóki nie ma zmiennej `SIGNPATH_ORGANIZATION_ID`. Wydawca w okienkach Windows: „SignPath Foundation”.

### Warunki

* Publiczne repozytorium na licencji OSI (GPL-3.0 ✓) ✓ (od 2026-12-27, D19).
* Pliki budowane wyłącznie przez GitHub Actions na maszynach GitHuba ✓ (`release.yml`).
* Brak kodu zamkniętego ✓. Podpisujemy tylko to, co sami budujemy ze źródeł.
* Program był już wydany w takiej postaci, w jakiej ma być podpisywany (publiczne bety na GitHubie) ✓.
* Strona pobierania wspomina o SignPath Foundation: wzmianki usunięte po odmowie, przywrócić przed nowym wnioskiem (stare teksty w 17 językach są w commicie `b79bb82`, tak samo w `CODE_SIGNING_POLICY.md`).
* Uwierzytelnianie dwuskładnikowe (2FA) na GitHubie i w SignPath dla wszystkich członków zespołu.
* Strona „Code signing policy” podlinkowana na stronie projektu i przy pobieraniu ✓ (README i https://radiopyra.com/en/code-signing).

### Kroki (do zrobienia przez autora)

1. ~~Upublicznić repozytorium~~ (zrobione 2026-12-27, D19).
2. ~~Złożyć wniosek: https://signpath.org/apply~~ (wysłany i odrzucony 2026-12-31, teksty niżej).
3. Po akceptacji, w SignPath:
   * w organizacji dodać zaufany system budowania **GitHub.com** i połączyć go z projektem `radiopyra`;
   * opcjonalnie zainstalować aplikację GitHub **SignPath** (https://github.com/apps/signpath) dla repozytorium;
   * w projekcie utworzyć dwie konfiguracje artefaktów (poniżej) o slugach `app` i `installer`;
   * utworzyć token API użytkownika z prawem „submitter”.
4. W GitHubie: Settings → Secrets and variables → Actions:
   * sekret `SIGNPATH_API_TOKEN` (token z SignPath),
   * zmienna `SIGNPATH_ORGANIZATION_ID`,
   * opcjonalnie zmienne `SIGNPATH_PROJECT_SLUG` (domyślnie `radiopyra`) i `SIGNPATH_POLICY_SLUG` (domyślnie `release-signing`).

Od tej chwili każde wydanie (tag `v*` lub ręczne uruchomienie Release dla Windows) wysyła do SignPath najpierw program z deinstalatorem, potem instalator: dwa żądania na wydanie. Zasada `release-signing` wymaga zatwierdzenia każdego żądania w SignPath (e-mail od SignPath → „Approve”); przebieg czeka na to do godziny. Bez zmiennej `SIGNPATH_ORGANIZATION_ID` pliki budują się bez podpisu, jak dotąd.

### Teksty do wniosku

Formularz jest po angielsku. Pola z gwiazdką są obowiązkowe.

| Pole | Co wpisać |
|---|---|
| Project Name * | `RadioPyra` |
| Repository URL * | `https://github.com/external-user-84/radiopyra` |
| Homepage URL * | `https://radiopyra.com/en/` |
| Download URL | `https://radiopyra.com/en/download` |
| Privacy Policy URL | `https://radiopyra.com/en/privacy` |
| Wikipedia URL | puste |
| Category * | `Audio` |
| Maintainer Type | `Individual maintainer(s)` |
| Build System * | `GitHub Actions` |
| First Name, Last Name * | imię i nazwisko; na nie powstanie konto w SignPath |
| Email * | adres do konta i powiadomień, np. adres kontaktowy projektu |
| Company Name | puste |
| Primary Discovery Channel * | zgodnie z prawdą, np. wyszukiwarka albo asystent AI |
| Please specify the exact source | można zostawić puste |

**Tagline \***

> A light, free internet radio player for Windows, Linux and macOS, with search as you type and recording.

**Description \***

> RadioPyra is a small desktop program for listening to internet radio. It keeps a list of tens of thousands of stations from the community project Radio-Browser.info, finds them as you type, plays them, records them and remembers favourites and history. It is written in Rust, licensed under GPL-3.0-or-later, has no ads, accounts or telemetry, and speaks 17 languages. It is an independent successor to RadioSure, a Windows player that is no longer developed, and can import its favourites and settings.

**Reputation \***

> RadioPyra is a young project: the first public beta came out on 27 December 2026 and three more followed by 31 December, so there is no press coverage yet. Everything can be verified: the whole development history is public, all releases are built by GitHub Actions from the public source code, with tests on Windows, Linux and macOS and with published checksums, and the station database is rebuilt and signed every night. The program and its website are available in 17 languages. Download statistics: https://github.com/external-user-84/radiopyra/releases. We apply this early because Smart App Control in Windows 11 blocks unsigned programs completely, so without a signature some users cannot even try it.

To pole zdecydowało o odmowie: SignPath pyta w nim o popularność, a projekt miał parę dni. Przy nowym wniosku trzeba dopisać to, co przybędzie: gwiazdki, wątki na forach, artykuły (np. wpis na LinkedInie). Liczb pobrań lepiej nie podawać wprost, bo część to nasze własne testy i automaty.

Zaznacz zgodę na „Code of Conduct” i na przetwarzanie danych; zgoda na inne wiadomości („other communications”) nie jest potrzebna.

### Konfiguracje artefaktów

`app` – ZIP z artefaktu GitHuba: program i deinstalator:

```xml
<?xml version="1.0" encoding="utf-8"?>
<artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
  <zip-file>
    <directory path="RadioPyra">
      <pe-file path="radiopyra.exe" product-name="RadioPyra">
        <authenticode-sign />
      </pe-file>
    </directory>
    <directory path="uninstaller">
      <pe-file path="uninst-*.exe" product-name="RadioPyra">
        <authenticode-sign />
      </pe-file>
    </directory>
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

## Linux i macOS (sprawdzone 2026-12-31)

Certyfikaty SignPath Foundation i Certum przydają się tylko na Windowsie.

* **Linux (AppImage):** podpis nie jest potrzebny, system o niego nie pyta. AppImage może mieć w środku podpis kluczem GPG (darmowym, robionym samemu), ale przy uruchomieniu nikt go nie sprawdza, trzeba do tego osobnego narzędzia. Dziś wystarcza `SHA256SUMS.txt`.
* **macOS (DMG):** Gatekeeper ufa tylko certyfikatowi Developer ID od Apple, a notaryzacja go wymaga. `codesign` przyjmie też obcy certyfikat, ale blokada przy pierwszym uruchomieniu zostaje. Potrzebne konto Apple Developer (99 USD rocznie); zwolnienie z opłaty jest dla organizacji non-profit, szkół i urzędów, nie dla osób prywatnych. Po wygaśnięciu konta podpisane wcześniej wersje działają dalej. `build-dmg.sh` podpisze program, gdy dostanie `RADIOPYRA_SIGN_ID`; notaryzację trzeba by dopisać do `release.yml`.

## Ograniczenia

* Podpisanych plików nie da się sprawdzić w całości przed pierwszym podpisanym wydaniem: Smart App Control uznaje tylko certyfikaty zaufanych urzędów. Pierwsze takie wydanie trzeba przejść w Windows Sandbox.
* Deinstalator to gotowy plik Inno Setup z naszą ikoną i danymi wersji, tak samo jak sam instalator. Gdyby SignPath nie chciał go podpisywać, instalator nie ruszy na komputerach ze Smart App Control i zostanie tam wersja przenośna (jeden podpisany `radiopyra.exe`).
* macOS: podpis Apple później (D13).
