# RadioPyra – rejestr decyzji

Krótkie zapisy ustaleń projektowych: co, dlaczego i od kiedy.

## D1. Nazwa i domeny (2026-11-30)

**RadioPyra** (pyra = ziemniak po wielkopolsku). Domeny: radiopyra.com, .eu, .app. Projekt jest niezależny i nie nawiązuje do nazwy RadioSure. Sprawdzono TMview: brak znaków „RadioPyra”.

## D2. Język i platformy (2026-11-30)

Rust, aplikacja na Windows, Linux i macOS.

## D3. Dekoder audio: FFmpeg wbudowany w proces (2026-11-30)

`ffmpeg-next` + biblioteki współdzielone FFmpeg (LGPL, linkowane dynamicznie; od 2026-12-30 w Windows wkompilowane w program, D21), z minimalną kompilacją „tylko audio”. Własna warstwa HTTP/ICY, nagrywanie i playlisty po stronie Rust.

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

## D6. Licencja: open source, GPL-3.0-or-later (2026-11-30)

Kod jest otwarty na licencji GNU GPL w wersji 3 lub nowszej (plik `LICENSE`, oficjalny tekst z gnu.org). Prawa autorskie należą do Jakuba Górnego i współtwórców. Nazwa i logo RadioPyra nie są objęte GPL: kopie projektu (forki) muszą nosić inną nazwę.

Sprawdzone: wszystkie zależności są zgodne z GPL-3 (MIT, Apache-2.0, MPL-2.0, BSD, ISC, Zlib, Unicode-3.0, CDLA-Permissive-2.0, WTFPL). FFmpeg w kompilacji `--enable-version3` jest na LGPL-3, zgodnej z GPL-3 (nie z GPL-2, dlatego „3 lub nowsza”).

Obowiązki przy dystrybucji: udostępnić kod źródłowy RadioPyra (repozytorium publiczne) i FFmpeg (link do źródeł użytej wersji), dołączyć teksty licencji i informację o komponentach w oknie „O programie”.

Repozytorium było prywatne do pierwszej wersji beta; publiczne od 2026-12-27 (D19).

## D7. Codzienna baza: cron na Hostido, repozytorium na Hostido (2026-11-30)

* Cron na koncie Hostido codziennie o 4:17 uruchamia `build-db.sh`: pobranie z Radio-Browser, budowa, podpis kluczem **serwerowym**, publikacja na `https://radiopyra.com/db/`. Szczegóły i polecenia: `deploy/hostido/README.md`.
* Klucz serwerowy wygenerowany na serwerze (nie opuszcza go). Świadomie zaakceptowane ryzyko klucza na hostingu współdzielonym, ograniczone drugim, domowym kluczem zapasowym, któremu aplikacja też ufa.
* Repozytorium git: prywatne, „gołe” repozytorium na Hostido (`~/git/radiopyra.git`, remote `hostido`). Commity wypychamy tam. (Od 2026-12-02 także na GitHub, zob. D11.)

## D8. Interfejs: Slint (2026-11-30)

Interfejs w **Slint** (licencja GPL-3, zgodna z projektem): całość w Rust, niskie zużycie pamięci (cel ~30–50 MB), wbudowana wirtualizacja list. Rdzeń aplikacji (`radiopyra-app`) jest niezależny od UI, więc w razie problemów można przejść na Tauri bez przepisywania logiki. Kryterium weryfikacji w M1: lista 50 000 stacji, płynne przewijanie i pomiar pamięci.

## D9. Klasyczny wygląd okna jak w RadioSure (2026-12-01)

Na życzenie: okno główne odwzorowuje układ RadioSure – stały rozmiar 490×346 (zwinięty 490×100), te same położenia elementów, lista Tytuł/Kraj/Typ/Język, spektrum, bufor, 8 przycisków, menu kontekstowe. Grafiki są własne (wektorowe), bez kopiowania skórek RadioSure. Dodatkowo motyw jasny/ciemny/automatyczny. Pozostałe elementy (opcje, okna dialogowe, menu) w `todo-wyglad-klasyczny.pl.md`. Zastępuje „widok kompaktowy/rozszerzony 900×600” ze specyfikacji (F7.1, rozdz. 6).

## D10. Tłumaczenia w gettext, ustawienia w `piwnica.pyra` (2026-12-02)

> Od 2026-12-30 języków jest 17, a teksty okien nie są już wkompilowane przez Slint: zob. D20. Format `.po` zostaje.

Dwa odstępstwa od specyfikacji, które wyszły w trakcie pracy:

* **Tłumaczenia: gettext (`.po`) zamiast Fluent (F8.2).** Slint ma wbudowane tłumaczenia `@tr()` oparte na gettext. Jeden plik `translations/en/LC_MESSAGES/radiopyra.po` obsługuje okna i komunikaty z Rust. Format `.po` jest tak samo przyjazny dla tłumaczy społeczności (Poedit, Weblate), a test `every_message_translated` pilnuje kompletności.
* **Ustawienia w `piwnica.pyra` zamiast `settings.toml` (F10).** Jeden plik danych użytkownika z zapisem transakcyjnym i 5 kopiami zapasowymi, eksport/import razem z ulubionymi. Błędna lub brakująca wartość daje wartość domyślną, więc start nigdy nie jest blokowany.

## D11. GitHub: prywatne repozytorium i oszczędne CI (2026-12-02)

> Od 2026-12-27 repozytorium jest publiczne, a CI sprawdza trzy systemy przy każdym pushu (D19).

* Repozytorium `github.com/external-user-84/radiopyra` (konto prywatne autora, nie organizacja), **prywatne** zgodnie z D6. Hostido zostaje jako kopia zapasowa; commity trafiają na oba remote'y (`hostido`, `github`).
* Commity podpisane adresem noreply GitHuba; historia została przepisana, by nie zawierała prywatnego adresu e-mail.
* CI w prywatnym repozytorium ma limit 2000 minut/mies. (Windows ×2, macOS ×10): każdy push sprawdza tylko Linuksa, a Windows i macOS – pull requesty, cotygodniowy przebieg i uruchomienie ręczne. Pełny przebieg na 3 systemach kosztuje ok. 85 minut z limitu.
* Przed upublicznieniem: usunąć z dokumentacji szczegóły konta Hostido (login, port SSH, ścieżki kluczy). **Zrobione 2026-12-23**, także w całej historii: identyfikatory commitów sprzed tej daty są inne niż wcześniej (w starszych notatkach i przebiegach CI).

## D12. Linux: na razie tylko AppImage (2026-12-12)

* Oficjalną paczką linuksową jest **AppImage** (jeden plik, budowany na Ubuntu 22.04, działa na systemach z glibc ≥ 2.35). Sprawdzone na Linux Mint: gra.
* **Flatpak wyłączony z wydań.** W piaskownicy połączenie z PipeWire się udaje (po poprawce pustego „ciasteczka” PulseAudio), ale odtwarzanie staje na „Buforowanie” bez błędu; przyczyna nieznana. Manifest zostaje w `packaging/linux/`, a ręczne uruchomienie `release.yml` z opcją `flatpak` buduje go do dalszych prób.
* Wracamy do Flatpaka przed zgłoszeniem na Flathub (po upublicznieniu, D6). Zastępuje „Linux Flatpak + AppImage” w M5 specyfikacji.

## D13. Odpowiedzi na pytania otwarte specyfikacji (2026-12-12)

* **macOS: podpis i notaryzacja Apple później.** 1.0 dla macOS ma podpis ad hoc; przy pierwszym uruchomieniu użytkownik wybiera „Otwórz mimo to” (Ustawienia systemowe → Prywatność i ochrona). Konto Apple Developer (99 USD/rok), gdy będzie więcej użytkowników Maca.
* **Windows: podpis od 1.0 przez SignPath Foundation** (bezpłatnie dla projektów open source; jako wydawca widnieje „SignPath Foundation”). Azure Artifact Signing przyjmuje osoby prywatne tylko z USA i Kanady, a płatny Certum odrzucono. Wymaga publicznego repozytorium, więc wniosek składamy po upublicznieniu. `release.yml` ma już kroki podpisywania, włączane zmiennymi repozytorium; instrukcja w `docs/podpisywanie.pl.md`, polityka w `CODE_SIGNING_POLICY.md`. **2026-12-31: SignPath odmówił**, bo projekt jest za mało znany; można spróbować ponownie. Zamiast tego Certum w chmurze (D23).
* **Zgłaszanie kliknięć do Radio-Browser: wcale.** F11.2 usunięte; program nie wysyła do Radio-Browser niczego (bazę pobiera nasz serwer, D4).
* **Nagrania: opcjonalne przekodowanie do MP3.** Domyślnie zapis bezpośredni (F5.2). W Opcjach → Nagrywanie można włączyć MP3 128–320 kb/s: dźwięk po zdekodowaniu (przed korektorem i głośnością) trafia do kodera LAME (`mp3lame-encoder`, LGPL, kompilowany ze źródeł i linkowany statycznie; pełne źródła RadioPyra są dostępne, więc wymogi LGPL są spełnione). Pliki dostają tagi ID3 (wykonawca, tytuł, stacja jako album, rok, komentarz). Tak da się nagrywać też stacje HLS.
* **Pierwszy widok: rozszerzony** (lista stacji widoczna od razu); tak już działa domyślnie.

## D14. Cel CPU: osobno w tle i z widocznym spektrum (2026-12-13)

* Cel „CPU ≤ 2% jednego rdzenia” z rozdz. 4 dotyczy słuchania w tle (zasobnik, okno zminimalizowane): zmierzone 1,6–2,1%. Z widocznym, animowanym spektrum celem jest **≤ 4%**: zmierzone 3,3–4,2% (laptop z i5-10310U, w cyklach procesora przeliczonych na rdzeń przy częstotliwości bazowej; `docs/akceptacja-1.0.pl.md`, kryterium 5).
* Powód: sam silnik (dekodowanie, przepróbkowanie, wyjście) zajmuje ~1,2% rdzenia, a klatka spektrum ~1,1 ms, prawie w całości stały koszt renderera Slint i wyświetlenia klatki. W 2% zmieściłyby się ~3 klatki na sekundę, czyli koniec płynnej animacji. Zostaje 20 kl./s; widok okładki (kliknięcie w spektrum) wyłącza animację.

## D15. Filtry, kolejność ulubionych, bez koloru akcentu (2026-12-13)

* **Filtry (F1.3, F1.6): przycisk obok pola szukania** otwiera menu Kraj ▸, Gatunek ▸, Język ▸, Kodek ▸ (najczęstsze wartości z licznikami) oraz „Tylko ulubione” i „Tylko moje stacje”. Aktywny filtr widać przy liczniku wyników. Klasyczne okno (D9) nie ma miejsca na listy filtrów.
* **Ręczna kolejność ulubionych (F4.1): „Przenieś wyżej” / „Przenieś niżej”** w menu ulubionych zamiast przeciągania (działa z klawiatury i czytnikiem ekranu).
* **Kolor akcentu (F7.2) usunięty:** klasyczny wygląd ma stałe kolory; zostają motywy jasny, ciemny i systemowy.

## D16. Menu na Linuksie: poprawiony backend Slint w repozytorium (2026-12-23)

* Slint 1.19 rysuje na Linuksie swoje menu wewnątrz okna programu. Przy klasycznym oknie 490×346 menu główne (17 pozycji) było ucięte, a podmenu nachodziły na siebie.
* Rozwiązanie: kopia `i-slint-backend-winit` 1.19.1 w `third_party/`, podstawiana przez `[patch.crates-io]`, z jednym dodatkiem (`popup.rs`): na X11 każde menu i podmenu ma własne okno, jak w GTK i Qt. Menu odwraca się przy krawędzi ekranu, a wyższe niż ekran przewija się kółkiem myszy.
* **Wayland:** winit 0.30 nie ma tam okien typu popup, więc menu zostają wewnątrz okna. Slint 1.20 obsłuży je na Waylandzie, ale nie na X11 (slint-ui/slint#14701), więc przy aktualizacji Slint dodatek trzeba przenieść (`third_party/i-slint-backend-winit/RADIOPYRA.md`).
* `packaging/linux/test-menus.sh` sprawdza menu na wirtualnym ekranie X11 przy każdym uruchomieniu CI. Na Windowsie to samo menu można zobaczyć ze zmienną `SLINT_NO_MUDA=1`.

## D17. Aktualizacja programu jednym kliknięciem (2026-12-23)

* **Windows, kopia z instalatora:** okno „Nowa wersja RadioPyra” pokazuje, co nowego, a „Zaktualizuj teraz” pobiera instalator i go uruchamia. Nic nie dzieje się bez kliknięcia; samo sprawdzanie wersji można wyłączyć w Opcjach.
* **Bezpieczeństwo:** instalator rusza tylko wtedy, gdy jego rozmiar i SHA-256 zgadzają się z zapowiedzią podpisaną kluczem domowym (Ed25519), który nie leży na serwerze. Przejęcie strony nie wystarczy więc, żeby podsunąć program. Podpis kodu (SignPath) jest osobną, drugą warstwą.
* **Program zamyka instalator, nie na odwrót:** gdy instalacja nie ruszy (np. odmowa uprawnień), RadioPyra działa dalej w starej wersji.
* **Kopia przenośna, Linux, macOS:** informacja i link do strony (jak w F9.3).
* **Przycisk zamiast linku (2026-12-31):** o nowej wersji mówi stały przycisk „Aktualizacja” w kolorze pyry, obok strzałki zwijania. Wcześniej był to link w górnej linii, na zmianę ze stroną i nazwą stacji, łatwy do przeoczenia. To jedyny kolorowy element klasycznego okna (por. D15) i znika po aktualizacji. Pasek tytułu należy do systemu, więc przycisku tam nie ma.
* **Kliknięcie powiadomienia (Windows)** o nowej wersji otwiera okno aktualizacji, a każdego innego pokazuje okno programu, także schowane w zasobniku. Sprawdzone przez autora na prawdziwym powiadomieniu (2026-12-31).

## D18. Proxy (F6.8, 2026-12-23)

* **Trzy możliwości w Opcje → Sieć:** jak w systemie (domyślnie), bez proxy, własny serwer (HTTP albo SOCKS5, także z nazwą i hasłem).
* **Wszystko idzie tą samą drogą:** strumienie, playlisty, baza, okładki, aktualizacje. Stacje HLS otwiera FFmpeg, który SOCKS5 nie zna, dlatego łączy się przez mały pośrednik w samym programie (`radiopyra-net/src/relay.rs`: tylko 127.0.0.1, z losowym kluczem na każde uruchomienie). Do tej wersji HLS omijało proxy.
* **Nic bokiem:** nazwy serwerów rozwiązuje proxy, a gdy proxy nie działa, program nie łączy się bezpośrednio. Wyjątek: adresy tego komputera (`localhost`). Przy własnym proxy certyfikaty sprawdza najpierw wbudowana lista urzędów, bo Windows pyta o unieważnione certyfikaty z pominięciem proxy; do systemu program zwraca się dopiero, gdy lista nie wystarczy (niepełny łańcuch, urząd firmowy).
* **Ustawienia systemu:** Windows (z wyjątkami, skryptem PAC i wykrywaniem WPAD), macOS (`scutil --proxy`), Linux (zmienne `http_proxy` i pokrewne, potem KDE albo GNOME/Cinnamon/MATE/Xfce). Skrypt PAC to JavaScript, więc działa tylko na Windowsie, gdzie wykonuje go system.
* **Hasło** leży w magazynie systemu (Menedżer poświadczeń, Pęk kluczy, Secret Service), biblioteka `keyring`. Hasło ze starszych wersji przenosi się tam samo, a jego ślad w `piwnica.pyra` jest nadpisywany. Po zmianie serwera lub użytkownika trzeba je wpisać od nowa, żeby nie trafiło do obcego serwera. Bez magazynu (np. Linux bez menedżera haseł) działa do zamknięcia programu.
* **Poza zakresem:** logowanie NTLM/Kerberos, SOCKS4 i proxy przez HTTPS.

## D19. Publiczne repozytorium, pobieranie i aktualizacje (2026-12-27)

* **Repozytorium publiczne** od wersji 1.0.0-beta.1: `github.com/external-user-84/radiopyra`. Założone na nowo, z historią oczyszczoną z danych hostingu, lokalnych ścieżek i listy stacji użytej w pierwszych próbach dekodera (pochodziła z lokalnej bazy starego RadioSure, a nie z Radio-Browser). Poprzednie repozytorium zostało prywatne.
* **Instalatory tylko w GitHub Releases.** Strona i program do nich prowadzą, niczego nie kopiujemy na hosting. Powody: jedno miejsce z historią wydań i sumami SHA-256, pliki zbudowane jawnie przez GitHub Actions (tego wymaga też SignPath), brak obciążenia hostingu współdzielonego.
* **Zapowiedź nowej wersji: radiopyra.com, a w zapasie GitHub.** Program pyta o mały plik `latest.json` pod `https://radiopyra.com/app/`; gdy strona nie odpowiada, bierze ten sam plik dołączony do najnowszego wydania na GitHubie. Własna domena jest pierwsza, bo adres w już zainstalowanych programach musi działać zawsze, także po zmianie nazwy repozytorium lub serwisu.
* **Miejsce nie ma znaczenia dla bezpieczeństwa:** zapowiedź jest podpisana kluczem domowym (D5, D17), którego nie ma na żadnym serwerze, a instalator musi zgadzać się z nią rozmiarem i SHA-256.
* **CI** w publicznym repozytorium nie ma limitu minut, więc każdy push sprawdza Windows, Linux i macOS.
* **Strona** jest w `www/`: PHP bez frameworka, Bootstrap 5.3 (tylko używane części), wszystko z własnego serwera, bez ciasteczek i statystyk. Instrukcje, listę zmian i zasady podpisywania czyta z plików Markdown w repozytorium.

## D20. Siedemnaście języków i własne tłumaczenia z folderu (2026-12-30)

* **Języki:** czeski, duński, niemiecki, angielski, hiszpański, francuski, włoski, niderlandzki, norweski, polski, portugalski, słowacki, szwedzki, rosyjski, japoński, chiński uproszczony, koreański. Lista jest w jednym miejscu (`crates/radiopyra-app/src/lang.rs`) i korzystają z niej menu, okno powitalne, `--lang` i wykrywanie języka systemu. Czego brak w danym języku, jest po angielsku, nigdy po polsku.
* **Jeden mechanizm dla okien i komunikatów.** Slint 1.19 umie wkompilować tłumaczenia `@tr()`, ale nie da się wtedy dodać języka po uruchomieniu. Jego drugi sposób (`set_external_translator`) wymaga nowej biblioteki `tr`. Dlatego `build.rs` po wygenerowaniu kodu okien podmienia jedno wywołanie, `translate`, na funkcję z `apps/radiopyra/src/i18n.rs`, która bierze tekst z tej samej tabeli co `tr!`. Gdy po aktualizacji Slint tego wywołania nie będzie, budowanie się zatrzyma i powie dlaczego.
* **W programie są tylko teksty,** po jednej liście na język w kolejności wspólnej listy polskich źródeł, spakowane zstd (tak jak baza stacji). W pamięci jest wybrany język i angielski.
* **Własne tłumaczenia:** plik `<kod>.po` w folderze `translations` w danych użytkownika dodaje pozycję w menu Język. Nie zastępuje wbudowanej.
* **Plik od obcej osoby to tylko dane.** Czytnik (`crates/radiopyra-app/src/po.rs`) odrzuca cały plik, gdy coś się nie zgadza: składnia, znaczniki `{}`, znaki sterujące i niewidoczne, zmiana kierunku pisma, adres WWW lub e-mail, którego nie ma w oryginale, tekst wielokrotnie dłuższy od oryginału. Taki plik ma w menu dopisek „(!)”, a po wybraniu program pokazuje wiersze z błędami i zostaje przy dotychczasowym języku. Żaden przetłumaczony tekst nie służy jako ścieżka, adres ani polecenie. Te same reguły sprawdzają pliki wbudowane.
* **Czcionki:** dla japońskiego, chińskiego i koreańskiego program wskazuje czcionkę systemową danego języka, bo te same znaki mają w nich inne kształty. Reszta używa zwykłej czcionki systemu. System podaje dla znaków chińskich tylko jedną czcionkę zastępczą, zwykle japońską, bez części znaków uproszczonych, więc program dokłada pozostałe (funkcja `unstable-fontique-012` w Slint). Dotyczy to też nazw stacji i utworów.

## D21. Windows: jeden plik programu, bez osobnych bibliotek (2026-12-30)

* **Powód:** beta 3 nie uruchamiała się w Windows Sandbox. Po pierwsze, `radiopyra.exe` potrzebował `VCRUNTIME140.dll`, którego świeży Windows nie ma (zwykle przynoszą go inne programy). Po drugie, Smart App Control nie wpuszcza niepodpisanych plików, także bibliotek DLL, a SignPath podpisuje tylko pliki projektu, nie cudze biblioteki.
* **Rozwiązanie:** biblioteka C (`crt-static`) i FFmpeg (`--features ffmpeg-static`, biblioteki statyczne z `tools/ffmpeg-min/build.sh`, kompilator Microsoftu) są w środku `radiopyra.exe`, tak jak wcześniej LAME. Jeden podpis obejmuje cały program. `build-release.ps1` przerywa pracę, gdy program potrzebuje biblioteki spoza Windows.
* **Licencja:** LGPL pozwala na to, bo cały kod RadioPyra jest publiczny i program można zbudować ze zmienionym FFmpeg. Linux i macOS zostają przy osobnych bibliotekach.
* **Sprawdzone:** 1.0.0-beta.4 startuje i gra w Windows Sandbox bez `VCRUNTIME140.dll` (2026-12-31, przy wyłączonym Smart App Control, bo bez podpisu).
* **Deinstalator też jest podpisywany** (`SignedUninstaller` w Inno Setup): instalator rozpakowuje i uruchamia ten sam plik.

## D22. Potwierdzenie pochodzenia plików z GitHuba (2026-12-31)

* **Co:** `release.yml` dołącza do każdego pliku wydania podpisane potwierdzenie (`actions/attest`, Sigstore), że zbudował go ten przebieg z tego commita. Od pierwszego wydania po 1.0.0-beta.5. Sprawdza się je przez `gh attestation verify`, opis jest w README.
* **Dlaczego:** za darmo, bez klucza do pilnowania, dla wszystkich systemów naraz. AppImage i DMG nie mają na razie innego podpisu (`docs/podpisywanie.pl.md`).
* **Czego nie daje:** nie usuwa ostrzeżeń Windows ani macOS i nie zastępuje podpisu wydawcy.
* **Przy okazji:** wydanie bierze z przebiegu tylko paczki `radiopyra-*`. Wcześniej brałoby też niepodpisane pliki przekazywane do SignPath, w tym instalator o tej samej nazwie co podpisany.

## D23. Podpis Windows z Certum, ręcznie, na programie z GitHuba (2026-12-31)

* **Co:** certyfikat Certum Open Source Code Signing w chmurze. Wydawca w Windows: „Open Source Developer, <imię i nazwisko>”. Kupuje go i potwierdza tożsamość autor.
* **Jak:** `release.yml` buduje szkic wydania jak dotąd. Autor bierze z niego ZIP, a `build-release.ps1 -Program` na jego komputerze podpisuje program, deinstalator i instalator. Podpisane pliki zastępują w szkicu niepodpisane.
* **Dlaczego nie w GitHub Actions:** Certum tego nie wspiera, każda sesja wymaga kodu z telefonu wpisanego ręcznie. Przy okazji klucz do kodów nigdy nie opuszcza telefonu.
* **Dlaczego nie cała budowa na komputerze autora:** program ma pochodzić z publicznego kodu i jawnego przebiegu GitHuba, tak jak obiecuje `CODE_SIGNING_POLICY.md`.
* **Cena:** potwierdzenie z D22 nie pasuje do podpisanych plików dla Windows, bo podpis zmienia ich sumę. Zostaje dla AppImage i DMG.

## D24. Baza bez restartu, smutna pyra i cierpliwsze łączenie (2027-01-02)

* **Nowa baza stacji działa od razu.** Dotąd pobrana baza czekała na następny start, czyli czasem tygodniami. Teraz program podmienia ją, gdy lista przez 20 s jest nieużywana (`replace_database` w `main.rs`). Gra dalej ta sama stacja, a lista zostaje w tym samym miejscu.
* **Smutna pyra** oznacza ulubioną stację, której nie ma w bazie ani pod jej identyfikatorem, ani pod adresem. Nie dostają jej stacje własne i te, które zagrały w ostatnich 30 dniach (`heard_at` w `piwnica.pyra`), bo brak w Radio-Browser nie znaczy, że stacja milczy. Przy usuwaniu takiej stacji program proponuje „Włącz i sprawdź”. Nic nie usuwa się samo i program nie łączy się z ulubionymi stacjami w tle.
* **Ponowne łączenie:** stacja, która już grała, dostaje 5 szybkich prób, a potem próbę co 30 s przez godzinę. Wybrana ręcznie, która nie zagrała ani razu, tylko 2, żeby szybko było wiadomo, że nie działa. Bez sieci (system nie ma trasy; nic nie wysyłamy) program czeka bez limitu.
* **Nagrywanie HLS bez osobnej opcji:** fragmentów HLS nie da się zapisać jako zwykłego pliku, więc program sam koduje je do MP3 192 kb/s zamiast pokazywać błąd.
* **HLS z kilkoma jakościami:** FFmpeg pobierał wszystkie naraz. Program wybiera najlepszy dźwięk, a przy równym dźwięku wariant z najmniejszym obrazem, i resztę wyłącza.
* **Komunikaty:** silnik podaje rodzaj błędu (`ErrorKind`), a okno zamienia go na zdanie w języku użytkownika. Techniczny opis trafia do dziennika.
