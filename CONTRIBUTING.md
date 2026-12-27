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

The program's texts are in `apps/radiopyra/translations/`, one gettext file (`.po`) per language. Polish texts in the code are the source. To add a language, copy the English file, translate it in [Poedit](https://poedit.net) and open a pull request, or attach the file to an issue and we will do the rest.

## Code

For a larger change, open an issue first, so that we can agree whether it fits. How to build: [docs/building.en.md](docs/building.en.md).

The rules the code follows:

- **Small and light.** One native program, no web view, no background services. The goals are in the [specification](docs/specyfikacja-1.0.pl.md) (in Polish).
- **Privacy.** No statistics and no identifiers. The program connects only to what the [privacy section](docs/user-guide.en.md#privacy) lists.
- **Independent sources.** Stations come only from Radio-Browser.info, through our own server. No data or code from RadioSure or its successors. Reading a user's own local RadioSure files is fine.
- **Every text can be translated:** `@tr()` in Slint, `tr!` in Rust; a test checks that nothing is missing.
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
- Tłumaczenia: jeden plik `.po` na język w `apps/radiopyra/translations/`, najwygodniej w programie Poedit.
- Kod: przy większej zmianie najpierw załóż zgłoszenie. Zasady i polecenia są wyżej, po angielsku.
