# Zasady podpisywania plików

[English version](CODE_SIGNING_POLICY.md)

Pliki nie są jeszcze podpisane: te zasady obowiązują od chwili, gdy SignPath Foundation przyjmie projekt.

Bezpłatny podpis kodu zapewnia [SignPath.io](https://about.signpath.io/), a certyfikat [SignPath Foundation](https://signpath.org/).

## Co jest podpisywane

* Program dla Windows `radiopyra.exe` i instalator `RadioPyra-<wersja>-setup.exe` ze strony wydań projektu.
* Do podpisu trafiają wyłącznie pliki zbudowane przez GitHub Actions (`.github/workflows/release.yml`) z publicznego kodu źródłowego w tym repozytorium. FFmpeg jest kompilowany ze źródeł w tym samym przebiegu i jest częścią `radiopyra.exe`. Podpis dostaje też deinstalator, który siedzi w instalatorze.

## Zespół i role

* Autorzy zmian i recenzenci: [Jakub Górny i współtwórcy](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Osoba zatwierdzająca każde podpisanie w SignPath: Jakub Górny ([external-user-84](https://github.com/external-user-84)).

Wszyscy członkowie zespołu używają uwierzytelniania wieloskładnikowego w GitHubie i SignPath.

## Prywatność

Program nie przesyła żadnych informacji do innych systemów w sieci, chyba że poprosi o to osoba, która go instaluje lub używa. Dokładniej: RadioPyra

* łączy się ze stacją radiową, którą wybierzesz;
* pobiera bazę stacji i sprawdza, czy jest nowa wersja, w `radiopyra.com`, a gdy strona nie odpowiada, w GitHubie (oba sprawdzenia można wyłączyć w opcjach); nową wersję pobiera z GitHub Releases i instaluje dopiero po kliknięciu „Zaktualizuj teraz”;
* szuka okładki utworu w MusicBrainz i Cover Art Archive (wysyła tytuł, który podaje stacja), do widoku okładki i panelu multimediów systemu; można to wyłączyć w opcjach;
* pobiera logo stacji z adresu zapisanego w bazie, gdy otworzysz szczegóły stacji (ta sama opcja co okładki);
* nie wysyła telemetrii, statystyk, identyfikatorów instalacji ani danych o słuchaniu i niczego nie zgłasza do Radio-Browser.

W każdym zapytaniu program przedstawia się tylko nazwą, wersją i adresem projektu.
