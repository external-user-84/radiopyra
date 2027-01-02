# Co nowego

[In English](CHANGELOG.md) · pliki do pobrania: [Releases](https://github.com/external-user-84/radiopyra/releases)

## 1.0.0-beta.6 (w przygotowaniu)

- Nowa baza stacji działa od razu, bez ponownego uruchamiania programu. Muzyka gra dalej, a lista zostaje w tym samym miejscu.
- Smutna pyra przy ulubionej stacji: nie ma jej już w bazie, więc możliwe, że przestała nadawać. Przy usuwaniu program zaproponuje, żeby ją najpierw włączyć i sprawdzić. Jeśli zagra, smutna pyra zniknie.
- Gdy stacja przerwie, program łączy się z nią przez około godzinę (wcześniej pół minuty), a bez internetu czeka, aż wróci. Nagrywanie rusza wtedy dalej samo, w nowym pliku.
- Po odłączeniu słuchawek lub głośnika stacja gra dalej przez inne urządzenie. Wcześniej mogła zapaść cisza bez żadnego komunikatu.
- Stacje HLS z kilkoma jakościami pobierają tylko tę, której słuchasz, a nie wszystkie naraz. Zużywają więc mniej internetu.
- Stacje HLS da się nagrywać bez zmiany opcji. Zapisują się do MP3.
- Poprawne litery w tytułach stacji z Węgier i innych krajów, które nie używają UTF-8, oraz w opisach nagrań MP3 (np. „Żółć”).
- Tytuł znika, gdy stacja poda, że żaden utwór nie gra.
- Gdy stacja nie gra, program mówi zwykłym zdaniem, co się stało, w Twoim języku.
- W bazie jest mniej powtórzonych stacji, a w filtrze krajów nie ma już pustej pozycji.

## 1.0.0-beta.5 (2026-12-31)

- Gdy jest nowa wersja, w górnej linii okna pojawia się pomarańczowy przycisk „Aktualizacja”. Otwiera okno z opisem zmian. Wcześniej był tam mały link, który łatwo było przeoczyć.
- Windows: kliknięcie powiadomienia o nowej wersji otwiera okno aktualizacji, a kliknięcie każdego innego pokazuje okno programu.
- Przy pierwszym uruchomieniu okno powitalne nie chowa się już za głównym.

## 1.0.0-beta.4 (2026-12-31)

- Windows: program uruchamia się też na świeżo zainstalowanym systemie. Potrzebował pliku Microsoftu, `VCRUNTIME140.dll`, który zwykle przynoszą inne programy.
- Windows: cały program to jeden plik, `radiopyra.exe`. Osobnych bibliotek FFmpeg już nie ma, a stare usuwa instalator.

## 1.0.0-beta.3 (2026-12-30)

- Program, instalator i strona w 17 językach: doszły czeski, duński, francuski, hiszpański, japoński, koreański, niderlandzki, niemiecki, norweski, portugalski, rosyjski, słowacki, szwedzki, włoski i chiński uproszczony. Przy pierwszym uruchomieniu program i instalator wybierają język systemu.
- Własne tłumaczenie bez czekania na nową wersję: menu Język → „Folder tłumaczeń…”. Program sprawdza każdy plik, a uszkodzony oznacza „(!)” i pokazuje, w którym wierszu jest błąd.
- Nazwy stacji i utworów po japońsku, chińsku i koreańsku pokazują się w całości, bez pustych kwadracików i brakujących liter.
- Zamknięcie programu w chwili pobierania nowej bazy stacji nie psuje już listy, a uszkodzoną bazę program sam zastępuje dobrą.
- Przyciski pod listą stacji pokazują podpowiedzi po najechaniu myszką.

## 1.0.0-beta.2 (2026-12-28)

- Zmiana stacji HLS w chwili pobierania kolejnego fragmentu nie zamyka już programu (błąd w FFmpeg 9.1).
- Windows: skróty na pulpicie i w menu Start mają opis, który widać po najechaniu myszką.
- Gdy FFmpeg przerwie działanie programu, powód trafia do dziennika `radiopyra.log`.

## 1.0.0-beta.1 (2026-12-27)

Pierwsza publiczna wersja.

**Stacje**

- Ponad 60 000 stacji z Radio-Browser.info, w bazie budowanej i podpisywanej na nowo każdej nocy.
- Wyniki w trakcie pisania, filtry: kraj, gatunek, język, kodek.
- Własne stacje, adresy ze schowka, pliki `.m3u`, `.pls`, `.asx` i `.url` przeciągnięte na okno.

**Słuchanie**

- MP3, AAC, HE-AAC, Ogg, Opus, FLAC i HLS; gdy stacja zniknie, program łączy się ponownie.
- Ulubione z grupami, historia stacji, historia utworów z wyszukiwaniem.
- Korektor, płynne przejście między stacjami, wyłącznik czasowy.
- Okładki utworów, systemowy panel multimediów, klawisze multimedialne i skróty globalne.

**Nagrywanie**

- Bez utraty jakości albo do MP3 z opisem utworu, z podziałem na utwory, od początku bieżącego utworu.

**Program**

- Przeniesienie ulubionych, historii i ustawień z RadioSure przy pierwszym uruchomieniu.
- Język polski i angielski, motyw jasny i ciemny.
- Proxy z systemu albo własne (HTTP, SOCKS5).
- Aktualizacja jednym kliknięciem na Windowsie, na podstawie podpisanej zapowiedzi; instalatory pochodzą z GitHuba.

**Znane ograniczenia**

- Pliki nie mają jeszcze podpisu wydawcy, więc Windows i macOS pytają przy pierwszym uruchomieniu.
- macOS: tylko procesory Apple (M1 i nowsze).
- Linux w sesji Wayland: menu zostają wewnątrz okna programu.
