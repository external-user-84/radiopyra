# TODO: klasyczny wygląd i zachowanie (wzór: RadioSure)

Na podstawie zrzutów oryginalnej aplikacji (2026-12-01). Układ i proporcje odwzorowujemy, grafiki rysujemy własne (ikony wektorowe), bez kopiowania skórek RadioSure.

Legenda: ✅ zrobione · ⏳ zaplanowane (kamień milowy) · 💡 do decyzji

## Okno główne

| Element | Stan |
|---|---|
| Stały rozmiar 490×346, brak maksymalizacji i zmiany rozmiaru | ✅ |
| Widok zwinięty 490×100 (przycisk w prawym górnym rogu, menu Okno, `--compact`) | ✅ |
| Tytuł okna = bieżący utwór (lub stacja) | ✅ |
| Górna linia rotująca co 5 s: strona WWW stacji (link) / nazwa stacji / utwór | ✅ |
| Pole wyszukiwania 126×21 z lupą, „Znaleziono radiostacji: N” | ✅ |
| Historia wyszukiwań w rozwijanej liście (strzałka w polu) | ✅ (`piwnica.pyra`) |
| Plakietka kodeka „MP3, 192 kbps” | ✅ |
| Plakietka jako przycisk „Wybierz źródło” (lista adresów stacji) | ✅ |
| Lista: Tytuł 262 / Kraj 63 / Typ 63 / Język 63, wiersz 17 px, zaznaczenie na niebiesko | ✅ |
| Zmiana szerokości kolumn i sortowanie po kliknięciu nagłówka | ⏳ M2 |
| Klawiatura: ↑/↓/PgUp/PgDn w polu wyszukiwania, Enter = graj | ✅ |
| „Bufor: N%” + zielony pasek, status „Odtwarzanie (mm:ss)” | ✅ |
| Spektrum 200×56 (24 pasma, opadające szczyty, szklany efekt) | ✅ |
| Suwak głośności z pionowym uchwytem, kółko myszy | ✅ |
| Przyciski: Stop/Play, Poprzednia, Następna, Nagrywanie · Ulubione, Wycisz, Opcje, Wyłącz | ✅ (Nagrywanie: czerwona ramka w trakcie) |
| Podpowiedzi (tooltips) na przyciskach | ✅ (Slint `Tooltip`) |
| Motyw jasny / ciemny / automatyczny (menu Okno → Motyw, `--theme`) | ✅ (zapamiętywany) |
| Ciemny pasek tytułu w trybie ciemnym (Windows DWM), także w oknach dialogowych | ✅ |
| Zapamiętywanie trybu zwiniętego, „na wierzchu”, głośności, motywu | ✅ (`piwnica.pyra`), także pozycja okna (gdy nadal na ekranie) |
| Ikona w zasobniku systemowym (menu, podpowiedź z utworem), minimalizacja do zasobnika, `--hidden` | ✅ |

## Menu główne (prawy przycisk na oknie)

| Pozycja | Stan |
|---|---|
| Włącz/Wyłącz radiostację, Wycisz | ✅ |
| Rozpocznij nagrywanie, Nagraj tylko bieżący utwór | ✅ |
| Szczegóły, Dodaj nową radiostację | ✅ |
| Historia utworów („Played Songs”) | ✅ (czas, utwór, stacja; kopiuj, szukaj w sieci) |
| Ulubione ▸ (lista ulubionych), Poprzednia radiostacja ▸ (historia) | ✅ |
| Korektor ▸ (Wył., presety) | ✅ 10 pasm, presety: Wył., Jazz, Pop, Rock, Klasyka, Więcej basu, Mowa; `--eq N` |
| Okno ▸ Zwiń/Rozwiń, Ukryj w zasobniku, Zawsze na wierzchu, Motyw | ✅ |
| Schowek ▸ Kopiuj adres, Kopiuj tytuł, Odtwórz adres ze schowka | ✅ |
| Wyłącznik czasowy ▸ | ✅ (5–120 min, ściszanie w ostatniej minucie, `--sleep N`) |
| Język ▸ (Polski/English) | ✅ przełączanie na żywo, `--lang pl|en`, domyślnie wg języka systemu |
| Opcje, O programie | ✅ |
| Zamknij | ✅ |

## Menu kontekstowe listy

| Pozycja | Stan |
|---|---|
| Włącz radiostację | ✅ |
| Wybierz źródło ▸ (adres główny / alternatywny) | ✅ (wszystkie źródła stacji użytkownika ⏳ M2) |
| Szczegóły, Dodaj nową radiostację | ✅ |
| Dodaj do ulubionych / Usuń z ulubionych | ✅ |
| Usuń radiostację (tylko własne) | ✅ |

## Okno „Opcje” (drzewko po lewej, przyciski OK / Anuluj / Zastosuj / Pomoc) – ✅ Ogólne, Wygląd, Nagrywanie (folder, podział), Zaawansowane/Ulubione, Info; reszta ⏳ M4

| Strona | Zawartość (jak w RadioSure, z naszymi uzupełnieniami) |
|---|---|
| Ogólne | uruchom z systemem; włącz ostatnią stację przy starcie; crossfade; sprawdzaj aktualizacje; minimalizuj do zasobnika; powiadomienia; usuń historię wyszukiwania; **+ motyw**, **+ język** |
| Skórki → **Wygląd** | motyw jasny/ciemny/automatyczny, widok startowy (zwinięty/rozwinięty); skórki użytkownika – 💡 później |
| Nagrywanie | folder + „Otwórz folder”; jakość (auto = oryginał); dziel na utwory; nie nagrywaj duplikatów; nagrywaj od początku utworu (bufor wsteczny); pomijaj reklamy < 90 s; zapis bezpośredni (u nas domyślny); fade-in/out – 💡 tylko przy przekodowaniu |
| Zaawansowane | zdjęcia/okładki utworów; nazwa stacji na pasku; wycisz przy blokadzie sesji; jedna kopia programu; Ulubione: sortuj alfabetycznie, grupuj, synchronizuj z bazą, Eksport / Import / Usuń wszystkie |
| Audio | lista urządzeń (Standardowe + konkretne), automatyczne dostosowanie głośności (normalizacja) |
| Sieć | proxy (systemowe / ręczne HTTP/SOCKS, uwierzytelnianie) |
| Klawisze skrótu | włącz globalne skróty; Włącz/Wyłącz (Shift+Alt+P), Wycisz (M), Nagrywanie (R), Głośniej (Num +), Ciszej (Num −), Następna (N), Poprzednia (B), Ukryj/Pokaż (H); Przywróć domyślne |
| Info | parametry wiersza poleceń (`--play`, `--record`, `--search`, `--station`, `--url`, `--hidden`, `--mute`, `--duration`, `--compact`, `--theme`) |

## Okno „O programie” – ✅

Ikona pyry, „RadioPyra, wersja X”, prawa autorskie i licencja GPL-3, „Dekodowanie: FFmpeg (LGPL)”, „Dane stacji: Radio-Browser.info”, tłumaczenie, informacja o nowej wersji („Posiadasz najnowszą wersję!”), link do radiopyra.com. Bez rejestracji ani kluczy.

## Wydajność widoku

* Renderer programowy Slint przerysowuje całe okno przy każdej klatce spektrum (~1 ms/klatkę). Teraz: 20 kl./s ≈ 2,9% CPU, a przy zminimalizowanym oknie animacja stoi (~1,25%). 💡 M5: sprawdzić częściowe odświeżanie (tylko obszar spektrum), by zejść do ≤ 2%.

## Uzupełnienie ze zrzutów (2026-12-01, druga partia)

| Element | Opis z oryginału | Stan |
|---|---|---|
| **Szczegóły radiostacji** (okno) | pola: *Tytuł, Opis radiostacji, Typ, Kraj; **6 × Źródłowy URL**, przy każdym 2 listy rozwijane (format i bitrate); Save / Cancel. Stacje z bazy – tylko do odczytu, własne – edytowalne | ⏳ M2 |
| **Dodawanie nowej radiostacji** | ten sam formularz, pusty | ⏳ M2 |
| **Songs History** (osobne okno ~300×400) | lista „Song / Time”, zamykane krzyżykiem | ⏳ M3 |
| Przycisk ❤ (Ulubione) | menu z listą ulubionych (✓ przy granej), separator, „Usuń z ulubionych”; to samo w menu głównym Ulubione ▸ | ⏳ M2 |
| Plakietka kodeka (klik) | menu z adresami źródeł stacji, ✓ przy używanym | ⏳ M2 |
| Pole wyszukiwania (strzałka) | lista ostatnich fraz (raute, eldo, fest, jarre…) | ⏳ M2 |
| Okno ▸ | Zawsze na wierzchu · Rozwiń/Zwiń listę radiostacji · Ukryj w Tray'u | ✅ (Ukryj w zasobniku ⏳ M4) |
| Schowek ▸ | Skopiuj URL do schowka · Kopiuj tytuł aktualnie granego utworu · Włącz radiostację z adresu URL w schowku | ✅ |
| Equalizer ▸ | Off ✓ · Jazz · Pop · Rock · Classic | menu ✅, działanie ⏳ M4 |
| Sleep timer ▸ | wył. · 5/10/15/20/30/60/90/120 min | menu ✅, działanie ⏳ M3 |
| Język ▸ | lista języków z flagami (42 w oryginale) | ✅ PL + EN (bez flag); kolejne języki = nowy plik `translations/<kod>/LC_MESSAGES/radiopyra.po` |
| Opcje → Skórki | wybór skórki z podglądem, upuszczanie paczki ZIP, link „Więcej skórek” | 💡 u nas „Wygląd” (motyw); skórki później |
| Opcje → Sieć | „Użyj proxy” (Serwer, Port), „Zezwól na użycie serwera proxy” (Nazwa, Hasło) – pola nieaktywne do zaznaczenia | ⏳ M2 (hasło w systemowym magazynie haseł) |

Uwaga: część etykiet oryginału była nieprzetłumaczona (Played Songs, Equalizer, Sleep timer, Save/Cancel) – u nas wszystko po polsku: Historia utworów, Korektor, Wyłącznik czasowy, Zapisz/Anuluj.

## Stan po M2 (2026-12-01)

Zrobione: `piwnica.pyra` (ulubione, historia 50 stacji, historia 20 wyszukiwań, własne stacje z 6 źródłami, ustawienia, 5 kopii zapasowych), import z `RadioSure.xml` przy pierwszym uruchomieniu (ulubione, historia, frazy, autoodtwarzanie), autoodtwarzanie ostatniej stacji, menu ❤ i Ulubione ▸ z listą i dodawaniem/usuwaniem, Poprzednia radiostacja ▸, historia wyszukiwań pod strzałką, wybór źródła pod plakietką kodeka, okna Szczegóły / Dodaj radiostację / Opcje (Ogólne, Wygląd, Zaawansowane z eksportem/importem/usuwaniem ulubionych, Info) / O programie, zapamiętywanie głośności, motywu, widoku i „na wierzchu”.

Pozostałości M2 zrobione później: zmiana szerokości kolumn i sortowanie, proxy (strona Sieć; od 2026-12-23 także systemowe i SOCKS5, hasło w magazynie systemu, D18), grupy ulubionych.

## M4 – integracja z systemem (2026-12-01)

| Funkcja | Stan |
|---|---|
| Jedna kopia programu; kolejne uruchomienie przekazuje parametry działającej kopii (`--toggle`, `--next`, `--quit`…) | ✅ |
| Klawisze multimedialne (domyślnie wł.) i globalne skróty Shift+Alt+… (domyślnie wył.) | ✅ |
| Uruchom wraz z systemem (Windows: HKCU\…\Run, Linux: XDG autostart, macOS: LaunchAgent) | ✅ |
| Ciemny pasek tytułu | ✅ |
| Wyciszanie przy zablokowanej sesji (Windows) | ✅ |
| Wersja angielska, korektor | ✅ |
| Wybór urządzenia audio | ✅ |
| Powiadomienie przy zmianie utworu (Windows: dymek/toast z ikony w zasobniku; Linux/macOS później) | ✅ |
| Okładki (MusicBrainz + Cover Art Archive, pamięć podręczna `covers/`): kliknięcie wizualizera przełącza na widok „teraz gra” | ✅ |
| Pikselowa pyra w wizualizerze, gdy otwarte jest dowolne menu okna | ✅ |
| Systemowy panel „Teraz odtwarzane” (F6.2): Windows SMTC, Linux MPRIS, macOS Now Playing – stacja, wykonawca, tytuł, okładka (pyra, gdy jej brak), przyciski odtwórz/pauza/następna/poprzednia. Gdy panel działa, klawisze multimedialne dostarcza system (bez przechwytywania ich innym odtwarzaczom). Sprawdzone na Windows; Linux/macOS tylko kompilacja w CI | ✅ |
