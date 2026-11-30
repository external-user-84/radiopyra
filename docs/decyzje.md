# RadioPyra – rejestr decyzji

Krótkie zapisy ustaleń projektowych: co, dlaczego i od kiedy.

## D1. Nazwa i domeny (2026-11-30)

**RadioPyra** (pyra = ziemniak po wielkopolsku). Domeny: radiopyra.com, .eu, .app. Projekt jest niezależny i nie nawiązuje do nazwy RadioSure. Sprawdzono TMview: brak znaków „RadioPyra”.

## D2. Język i platformy (2026-11-30)

Rust, aplikacja na Windows, Linux i macOS.

## D3. Dekoder audio: FFmpeg wbudowany w proces (2026-11-30)

`ffmpeg-next` + biblioteki współdzielone FFmpeg (LGPL, linkowane dynamicznie), z minimalną kompilacją „tylko audio”. Własna warstwa HTTP/ICY, nagrywanie i playlisty po stronie Rust.

Uzasadnienie (spike, 307 stacji): FFmpeg odtwarza 98–99% stacji. Czysty Rust (symphonia) traci HE-AAC (16%), Opus i HLS. FFmpeg w procesie zużywa mniej zasobów niż podproces przy tej samej skuteczności. Szczegóły: `spike-raport.pl.md`.

## D4. Baza stacji: własna i niezależna (2026-11-30)

* **Źródło danych:** Radio-Browser.info (dane w domenie publicznej), pobierane bezpośrednio przez nasz serwer.
* **Brak jakiejkolwiek zależności od RB2RS / radiosure.fr** (serwery, pliki, skrypty, mirrory). Rozwiązanie ma być niezależne i oryginalne.
* **Serwer radiopyra.com:** raz dziennie pobiera dane z Radio-Browser, odrzuca martwe stacje i duplikaty, buduje `fresh.pyra`, kompresuje i podpisuje cyfrowo, publikuje przez HTTPS z manifestem (wersja, suma kontrolna, podpis).
* **Aplikacja:** raz dziennie sprawdza manifest, weryfikuje podpis i podmienia bazę atomowo (stara zostaje przy błędzie). Zapasowo korzysta z API Radio-Browser (wyszukiwanie na żywo, zgłaszanie kliknięć i głosów zgodnie z ich wytycznymi).
* **Pliki w aplikacji:** `fresh.pyra` to baza stacji (SQLite z wyszukiwaniem pełnotekstowym), aktualizowana z serwera. `piwnica.pyra` to dane użytkownika (ulubione, historia, własne stacje) i aktualizacja bazy nigdy jej nie dotyka.
* **Import ze starego RadioSure:** dozwolony wyłącznie z lokalnych plików użytkownika (`RadioSure.xml`, własne `.rsd`), bez pobierania czegokolwiek z serwerów RB2RS.
* **Później:** aktualizacje różnicowe.

## D5. Podpis bazy stacji (2026-11-30)

Ed25519. Klucz publiczny `40229826a69e94eb94713a7fdf76a5d7ca6aed28868615a78ad2f8192aa11805` będzie wbudowany w aplikację. Klucz prywatny jest poza repozytorium (`radiopyra-secrets/`) i nie trafia na hosting współdzielony: na serwer wysyłamy wyłącznie gotowe, podpisane pliki. Opis formatu i procesu: `baza-stacji.pl.md`.
