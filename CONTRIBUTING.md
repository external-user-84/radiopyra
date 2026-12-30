# Contributing to RadioPyra

Thank you for wanting to help. You do not have to be a programmer: a well described bug or a note from someone who listens every day is as valuable as code.

[Po polsku](#po-polsku)

## Reports

- [Bug](https://github.com/external-user-84/radiopyra/issues/new/choose): what happens, what you expected, how to repeat it. Add the version (menu → About), the system, and the station's name or address if it is about a station.
- Idea: describe the situation in which something is missing.
- Vulnerability: privately, see [SECURITY.md](SECURITY.md).

The program keeps a log, `radiopyra.log`, in the data folder (Options → Info shows where). It may contain addresses of the stations you listened to, so look through it before you attach it.

**Wrong or missing station?** The list comes from [Radio-Browser.info](https://www.radio-browser.info). Add or correct the station there; RadioPyra picks the change up the next night.

## Translations

The program speaks 17 languages. Its texts are in `apps/radiopyra/translations/<code>/LC_MESSAGES/radiopyra.po`, one gettext file per language. You do not need to know Polish, the source language: every text has its English version in a comment, which [Poedit](https://poedit.net) shows next to it.

- **Correcting a language:** edit its `radiopyra.po` and open a pull request, or attach the file to an issue and we will do the rest.
- **A new language:** start from `apps/radiopyra/translations/radiopyra.pot` and send the file the same way.
- **Trying it out** needs no build: in the program choose Language → "Translations folder…" and put your file there as `<code>.po`. The [user guide](docs/user-guide.en.md#your-own-translation) has the details.
- **The website** has its own texts: `www/site/text/<code>.php` and `www/site/pages/<code>/`. After a change run `php www/tools/check-texts.php <code>`.

What to keep in mind: leave the placeholders (`{}`, `{name}`) exactly as they are, keep a text about as long as the original, do not add web or e-mail addresses, and leave a text empty rather than guess (the program then shows it in English). The program checks all this in every file, ours and yours, and names the line with the problem.

If you change texts in the code, run `python apps/radiopyra/translations/update-po.py`, which refreshes the files of all languages, and fill in the new texts. A test expects them in every language: for those you do not speak, say so in the pull request and we will add them.

## Code

For a larger change, open an issue first, so that we can agree whether it fits. How to build: [docs/building.en.md](docs/building.en.md).

The rules the code follows:

- **Small and light.** One native program, no web view, no background services. The goals are in the [specification](docs/specyfikacja-1.0.pl.md) (in Polish).
- **Privacy.** No statistics and no identifiers. The program connects only to what the [privacy section](docs/user-guide.en.md#privacy) lists.
- **Independent sources.** Stations come only from Radio-Browser.info, through our own server. No data or code from RadioSure or its successors. Reading a user's own local RadioSure files is fine.
- **Every text can be translated:** `@tr()` in Slint, `tr!` in Rust; tests check that nothing is missing in any language and that every language file is sound.
- **Works on three systems.** Checks on Windows, Linux and macOS run for every pull request.

Before you send it:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Contributions are licensed under [GPL-3.0-or-later](LICENSE), like the whole program.

## Po polsku

Dziękuję, że chcesz pomóc. Nie trzeba umieć programować: dobrze opisany błąd jest równie cenny jak kod. Zgłoszenia i rozmowy mogą być po polsku.

- [Błąd](https://github.com/external-user-84/radiopyra/issues/new/choose): napisz, co się dzieje, czego się spodziewasz i jak to powtórzyć. Podaj wersję (menu → O programie), system oraz nazwę lub adres stacji, jeśli chodzi o stację.
- Pomysł: opisz sytuację, w której czegoś brakuje.
- Luka bezpieczeństwa: tylko prywatnie, zobacz [SECURITY.md](SECURITY.md#po-polsku).
- Dziennik `radiopyra.log` (gdzie leży, pokazuje Opcje → Info) może zawierać adresy słuchanych stacji, więc przejrzyj go przed wysłaniem.
- Zła lub brakująca stacja: popraw ją w [Radio-Browser.info](https://www.radio-browser.info), a RadioPyra przejmie zmianę następnej nocy.
- Tłumaczenia: jeden plik na język, `apps/radiopyra/translations/<kod>/LC_MESSAGES/radiopyra.po`, najwygodniej w programie [Poedit](https://poedit.net). Przy każdym tekście jest jego wersja angielska.
  - Poprawkę lub nowy język (z szablonu `radiopyra.pot`) prześlij jako pull request albo plik w zgłoszeniu.
  - Plik wypróbujesz bez kompilowania: w programie wybierz Język → „Folder tłumaczeń…” i włóż go tam jako `<kod>.po` ([instrukcja](docs/instrukcja.pl.md#własne-tłumaczenie)).
  - Teksty strony są osobno: `www/site/text/<kod>.php` i `www/site/pages/<kod>/`, sprawdza je `php www/tools/check-texts.php <kod>`.
  - Znaczniki `{}` i `{name}` zostaw bez zmian, nie dodawaj adresów stron ani e-mail, a tekst, którego nie jesteś pewien, zostaw pusty (program pokaże go po angielsku). Program sprawdza to w każdym pliku i podaje wiersz z błędem.
- Kod: przy większej zmianie najpierw załóż zgłoszenie. Zasady i polecenia są wyżej, po angielsku.
