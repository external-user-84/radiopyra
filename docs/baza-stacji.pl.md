# Baza stacji `fresh.pyra`

Stan: działa end-to-end na prawdziwych danych (2026-11-30). Kod: `crates/radiopyra-stations`, narzędzie: `tools/pyra-builder`.

## Przepływ

```mermaid
flowchart LR
  RB[Radio-Browser.info API<br/>53 578 rekordów] -->|fetch, stronicowanie| J[(rb-stations.json)]
  J -->|build: czyszczenie,<br/>deduplikacja, FTS| DB[(fresh.pyra<br/>SQLite 26 MB)]
  DB -->|pack: zstd-19,<br/>SHA-256, podpis Ed25519| P[publish/<br/>manifest.json<br/>manifest.json.sig<br/>fresh-STAMP.pyra.zst 7,5 MB]
  P -->|HTTPS| S[radiopyra.com/db/]
  S -->|update: podpis, rozmiar,<br/>SHA-256, quick_check| A[aplikacja:<br/>fresh.pyra.new → fresh.pyra]
```

## Co robi generator (`build`)

* Pobiera **pełną** listę z Radio-Browser: wykrywa serwery przez `all.api.radio-browser.info/json/servers`, pobiera po 10 000 rekordów (domyślnie API zwraca tylko 1000) i przedstawia się jako `RadioPyra/<wersja>`.
* Odrzuca: stacje uznane przez Radio-Browser za niedziałające, wpisy bez nazwy lub adresu http(s), **strumienie wideo** (H.264/FLV itp., 71 szt.) i **duplikaty** tego samego strumienia (1 829 szt.; zostaje wpis z większą liczbą głosów i kliknięć).
* Rozpoznaje tę samą stację pod różnymi adresami (`address.rs`): `http` i `https`, końcowy `/`, `/;` starych serwerów SHOUTcast, dopiski śledzące, a w laut.fm i zeno.fm także nazwa serwera i jednorazowe znaczniki. Zostaje wpis popularniejszy.
* Kody krajów `ZZ` (nieznany) i `UN` traktuje jak brak kraju, żeby w filtrze nie było pustej pozycji.
* Normalizuje: białe znaki i znaki sterujące w nazwach, tagi i języki (małe litery, bez powtórzeń), kody krajów.
* **Bezpiecznik:** jeśli wyszło mniej niż 20 000 stacji, generator odmawia zapisu. Sprawdzone w praktyce: niepełne pobranie (1000 rekordów) zostało zatrzymane.

## Format `fresh.pyra` (wersja formatu 1)

SQLite, tylko do odczytu w aplikacji:

| Tabela | Zawartość |
|---|---|
| `stations` | uuid, nazwa, url (+ `url_alt` = adres rozwiązany przez Radio-Browser), strona, logo, tagi, kraj (+ kod), region, język, kodek, bitrate, HLS, głosy, kliknięcia, `popularity`, współrzędne, data ostatniego udanego sprawdzenia |
| `stations_fts` | indeks pełnotekstowy FTS5: nazwa, tagi, kraj, język; **bez polskich znaków i akcentów** („poznan” znajduje „Poznań”, „zurich” znajduje „Zürich”), wyszukiwanie po początku słowa |
| `facets` | gotowe liczniki do przeglądania: kraje, tagi, języki, kodeki |
| `meta` | format, wersja (czas zbudowania, UTC), liczba stacji, źródło |

Ranking wyników: trafność BM25 (nazwa ważniejsza od tagów) plus premia za popularność.

**Wydajność (51 676 stacji, Windows 11):** otwarcie bazy ~2 ms, wyszukiwanie 1–7 ms, liczenie wyników poniżej 7 ms. Budowa bazy ~2 s, kompresja ~15 s.

## Publikacja (`pack`)

* `fresh-<RRRRMMDDggmmss>.pyra.zst`: baza po kompresji zstd (poziom 19), **7,5 MB**. Nazwa zawiera wersję, więc pliki dobrze się cache'ują; 3 ostatnie wersje zostają na serwerze.
* `manifest.json`: format, wersja, liczba stacji, nazwa pliku, rozmiar i SHA-256 (spakowanego i rozpakowanego).
* `manifest.json.sig`: **podpis Ed25519** manifestu (z prefiksem domenowym `radiopyra-db-manifest-v1`). Podpis obejmuje manifest, a manifest „przypina” plik bazy sumą SHA-256, więc jeden podpis chroni całość.

## Aktualizacja w aplikacji (`update`)

1. Pobiera manifest i podpis, sprawdza podpis kluczem publicznym wbudowanym w aplikację (można mieć kilka kluczy, co pozwala na rotację).
2. Jeśli wersja jest nowsza, pobiera plik z limitem rozmiaru i liczeniem SHA-256 w locie.
3. Rozpakowuje do `fresh.pyra.new`, sprawdza SHA-256 i rozmiar, otwiera bazę, uruchamia `PRAGMA quick_check` i porównuje liczbę stacji oraz wersję z manifestem.
4. `install_pending` podmienia plik (stary zostaje jako `fresh.pyra.bak`). Na Windows otwartej bazy nie da się podmienić, więc aplikacja na chwilę zamyka swoje połączenia. Dzieje się to w działającym programie, gdy przez 20 s nikt nie używał listy, a najpóźniej przy następnym starcie. Odtwarzanie, przewinięcie listy i zaznaczenie zostają bez zmian.

Każdy błąd zostawia dotychczasową bazę nietkniętą.

### Testy bezpieczeństwa (wykonane)

| Scenariusz | Wynik |
|---|---|
| Pierwsza instalacja | OK, 0,7 s z lokalnego serwera |
| Ponowne sprawdzenie | „aktualna”, nic nie pobiera |
| Nowsza wersja | OK, poprzednia w `fresh.pyra.bak` |
| Zmieniony manifest (1 cyfra) | odrzucone: zły podpis |
| Podmieniony plik bazy przy prawdziwym manifeście | odrzucone: SHA-256 się nie zgadza, nic nie zainstalowano |
| Obcy klucz publiczny | odrzucone: zły podpis |

## Klucze

* Klucz prywatny: `db-signing.secret` w osobnym folderze **poza repozytorium**. Trzeba zrobić kopię zapasową (np. menedżer haseł lub zaszyfrowany pendrive). Kto go ma, może podpisać bazę, którą zaakceptują wszystkie aplikacje.
* Klucz publiczny (trafi do aplikacji): `40229826a69e94eb94713a7fdf76a5d7ca6aed28868615a78ad2f8192aa11805`.
* Klucz prywatny **nie powinien trafiać na współdzielony hosting**. Na serwer wysyłamy tylko gotowe, podpisane pliki.

## Polecenia

```powershell
pyra-builder fetch  --out rb-stations.json
pyra-builder build  --input rb-stations.json --out fresh.pyra      # albo: build --fetch --out fresh.pyra
pyra-builder pack   --db fresh.pyra --secret-key db-signing.secret --out-dir publish
pyra-builder verify --dir publish --public-key db-signing.pub
pyra-builder search --db fresh.pyra --country PL --tag rock "radio"
pyra-builder stats  --db fresh.pyra
pyra-builder update --manifest-url https://radiopyra.com/db/manifest.json --public-key db-signing.pub --dir <folder aplikacji>
```

## Publikacja

Działa codziennie (cron na Hostido, 4:17): `https://radiopyra.com/db/manifest.json`. Opis: `deploy/hostido/README.md`.

## Do zrobienia

* Aktualizacje różnicowe (później).
