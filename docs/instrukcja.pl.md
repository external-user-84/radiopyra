# RadioPyra – instrukcja

[English version](user-guide.en.md)

## Instalacja

**Windows 10 i 11.** Uruchom `RadioPyra-<wersja>-setup.exe`. Nie trzeba uprawnień administratora, chyba że wybierzesz instalację dla wszystkich użytkowników. Dopóki program nie ma podpisu wydawcy, Windows może pokazać niebieskie okno „System Windows ochronił ten komputer”: wybierz „Więcej informacji”, potem „Uruchom mimo to”.

Wersja przenośna: rozpakuj `RadioPyra-<wersja>-portable-win64.zip` w dowolnym folderze, np. na pendrivie, i uruchom `radiopyra.exe`. Ustawienia i ulubione zostają w folderze `data` obok programu.

**Linux.** Pobierz plik `.AppImage`, we właściwościach pliku pozwól uruchamiać go jako program i kliknij go dwa razy. Potrzebny jest system z glibc 2.35 lub nowszym, np. Ubuntu 22.04 albo Linux Mint 21.

**macOS (procesory Apple: M1 i nowsze).** Otwórz plik `.dmg` i przeciągnij RadioPyra do folderu Aplikacje. Przy pierwszym uruchomieniu macOS zablokuje program, bo nie ma on podpisu Apple: wejdź w Ustawienia systemowe → Prywatność i ochrona i kliknij „Otwórz mimo to”.

## Pierwsze uruchomienie

Okno „Witaj w RadioPyra” otwiera się w języku systemu i pyta o język, folder nagrań i to, co program może pobierać. Jeśli masz na komputerze RadioSure, zaproponuje przeniesienie ulubionych, historii i ustawień. Potem pobierze bazę stacji; to chwila.

## Szukanie i słuchanie

* Zacznij pisać w polu na górze: nazwę stacji, gatunek, kraj lub język. Polskie znaki nie mają znaczenia.
* Lejek obok pola to filtry: kraj, gatunek, język, kodek, tylko ulubione, tylko moje stacje.
* Dwuklik na stacji (albo Enter) włącza ją. Kliknięcie nagłówka kolumny sortuje listę.
* Plakietka z kodekiem, np. „MP3, 192 kbps”, pozwala wybrać inny adres tej samej stacji.
* Kliknięcie w spektrum pokazuje okładkę utworu, kolejne wraca do spektrum.
* Strzałka w prawym górnym rogu zwija okno do samego odtwarzacza.
* **Prawy przycisk myszy** na oknie otwiera główne menu ze wszystkimi funkcjami, a na stacji z listy menu tej stacji.

Stację spoza bazy włączysz, przeciągając na okno plik `.m3u`, `.pls`, `.asx` lub `.url` albo kopiując jej adres i wybierając Schowek → „Włącz radiostację z adresu URL w schowku”. Na stałe dodasz ją przez „Dodaj nową radiostację”.

Gdy stacja przerwie, program łączy się z nią ponownie przez około godzinę, a bez internetu czeka, aż wróci. Baza stacji odświeża się co noc, także w działającym programie: muzyka gra dalej, a lista zostaje w tym samym miejscu.

## Ulubione

Serce na dole okna otwiera listę ulubionych. Stamtąd dodasz lub usuniesz graną stację, zmienisz jej miejsce na liście i przeniesiesz ją do grupy. Przeniesienie stacji wyżej lub niżej wyłącza sortowanie alfabetyczne; włączysz je z powrotem w Opcje → Zaawansowane. Tam też jest eksport i import listy.

**Smutna pyra** przy ulubionej stacji znaczy, że nie ma jej już w bazie. Możliwe, że przestała nadawać, ale nie zawsze tak jest. Gdy będziesz ją usuwać, program zaproponuje „Włącz i sprawdź”: jeśli zagra, smutna pyra zniknie. Własnych stacji to nie dotyczy, bo w bazie nigdy ich nie było.

## Nagrywanie

Czerwone kółko zaczyna i kończy nagranie. Domyślnie program zapisuje dźwięk dokładnie tak, jak nadaje stacja, dzieli go na pliki według tytułów i zaczyna od początku bieżącego utworu. W Opcje → Nagrywanie zmienisz folder, włączysz pomijanie reklam i powtórek albo zapis do MP3.

Stacje HLS zapisują się zawsze do MP3. Podział na utwory działa, gdy stacja nadaje tytuły. Gdy stacja na chwilę zniknie, nagrywanie ruszy dalej samo, w nowym pliku.

Nagrania są do użytku własnego; to, co wolno z nimi zrobić, zależy od prawa autorskiego w Twoim kraju.

## Klawiatura

| Klawisze | Działanie |
|---|---|
| Ctrl+F | pole szukania |
| ↑ ↓ PgUp PgDn | poruszanie się po liście |
| Enter | włącz zaznaczoną stację |
| F (na liście) | dodaj do ulubionych lub usuń |
| klawisze multimedialne | włącz/wyłącz, następna, poprzednia |

W Opcje → Klawisze skrótu włączysz też skróty działające, gdy okno jest ukryte: Shift+Alt+P (włącz/wyłącz), M (wycisz), R (nagrywanie), N i B (następna, poprzednia), H (pokaż/ukryj okno), Num+ i Num− (głośność).

## Język

RadioPyra ma 17 języków i przy pierwszym uruchomieniu wybiera język systemu. Zmienisz go w każdej chwili: kliknij okno prawym przyciskiem myszy i wybierz Język. Teksty, których w danym języku jeszcze brakuje, są po angielsku.

### Własne tłumaczenie

Możesz poprawić tłumaczenie albo dodać swój język bez czekania na nową wersję programu:

* Wybierz Język → „Folder tłumaczeń…”. Otworzy się folder z plikiem `template.po`, w którym są wszystkie teksty.
* Skopiuj ten plik i nazwij kopię kodem języka, np. `es.po`, `uk.po` albo `pt_BR.po`.
* Otwórz kopię w bezpłatnym programie [Poedit](https://poedit.net), przetłumacz i zapisz. Przy każdym tekście jest jego wersja angielska. To, co w klamrach, np. `{name}`, zostaw bez zmian.
* W menu Język wybierz pozycję z nazwą pliku, np. „Español - es.po”. Po następnych poprawkach zapisz plik i wybierz ją jeszcze raz.

Znak „(!)” przy nazwie znaczy, że w pliku jest błąd. Po wybraniu takiej pozycji zobaczysz, co jest nie tak i w którym wierszu, a język programu się nie zmieni. RadioPyra tylko czyta teksty z pliku: niczego z niego nie uruchamia i nie przyjmuje adresów, których nie ma w oryginale.

Gotowe tłumaczenie chętnie dołączymy do programu: prześlij plik w [zgłoszeniu na GitHubie](https://github.com/external-user-84/radiopyra/issues).

## Aktualizacje

Baza stacji odświeża się sama. Gdy wyjdzie nowa wersja programu, w prawym górnym rogu okna pojawi się pomarańczowy przycisk „Aktualizacja”, a raz także powiadomienie. Na Windowsie, w kopii z instalatora, wystarczy „Zaktualizuj teraz”; w pozostałych przypadkach okno prowadzi do strony pobierania. Ulubione i ustawienia zostają. Oba sprawdzenia wyłączysz w Opcje → Ogólne.

## Gdy coś nie działa

* **Stacja nie gra.** Spróbuj innego adresu pod plakietką kodeka. Niektóre stacje nadają tylko w swoim kraju.
* **Nic nie gra i nie ma bazy stacji.** Sprawdź internet, potem Opcje → Sieć (proxy).
* **Nie słychać dźwięku, choć spektrum się rusza.** Sprawdź wyciszenie i urządzenie w Opcje → Audio.
* **Linux: menu ucięte przez okno.** Tak jest w sesji Wayland; w sesji X11 menu otwierają się poza oknem.

Błędy program zapisuje w pliku `radiopyra.log` w folderze danych. Jego położenie pokazuje Opcje → Info. Program sam nikomu go nie wysyła.

| System | Folder danych |
|---|---|
| Windows | `%APPDATA%\RadioPyra` |
| Linux | `~/.local/share/radiopyra` |
| macOS | `~/Library/Application Support/RadioPyra` |

Ulubione, historia i ustawienia są w pliku `piwnica.pyra`. Żeby przenieść je na inny komputer, zamknij RadioPyra i skopiuj ten plik.

## Prywatność

RadioPyra nie zbiera statystyk i nikomu nie przekazuje, czego słuchasz. Łączy się ze stacją, której słuchasz, z radiopyra.com (baza stacji i wiadomość o nowej wersji), z GitHubem (instalator nowej wersji, gdy klikniesz „Zaktualizuj teraz”, a gdy radiopyra.com nie odpowiada, także wiadomość o nowej wersji) oraz, jeśli na to pozwolisz, z MusicBrainz i Cover Art Archive po okładki i ze stronami stacji po ich logo.
