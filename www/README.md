# radiopyra.com and radiosure.eu

The project's website: Polish at `/`, English at `/en/`, the other languages of the program at `/<code>/` as soon as their texts are here. Plain PHP 8.4+ with `intl` and `pdo_sqlite` (no framework, no database of its own), Bootstrap 5.3 (only the parts in use), everything served from our own server: fonts, pictures, icons, scripts. No cookies, no statistics. Only the program's files are elsewhere, on GitHub Releases.

| Path | What |
|---|---|
| `public/` | the web root: `index.php`, `.htaccess`, icons, `robots.txt`; `assets/` is made by the build |
| `src/500.html` | the page for a breakdown: a plain file in Polish and English, needs no PHP; 403 and 404 are `site/views/missing.php` |
| `site/app.php` | addresses of the pages, headers, `sitemap.xml`, `/mail` (opens the mail program) |
| `site/lib/languages.php` | the list of languages (name, flag, codes, currency), addresses of pages, the visitor's language |
| `site/text/` | all texts of the front page and the menus, one file per language; `en.php` is the pattern |
| `site/pages/` | the privacy policy; in `site/pages/<code>/` the translated guide, privacy policy and signing policy |
| `site/views/`, `site/lib/` | templates; station search, list of files from GitHub, Markdown, typography |
| `site/virustotal.json` | results of the scans shown next to the files; empty until the files are signed (see [packaging](../packaging/README.md)) |
| `src/` | styles (SCSS), script, fonts and pictures before the build |
| `tools/` | check of translations, pictures from window captures, fonts, flags, README badges, speed test |
| `radiosure.eu/` | the single page of radiosure.eu |

The guide, the changelog and the signing policy come from the repository's Markdown files (`docs/`, `CHANGELOG*.md`, `CODE_SIGNING_POLICY*.md`): change them there and publish the site again. The station search reads a copy of the nightly database that `deploy/hostido/build-db.sh` puts next to the web root.

```sh
npm ci
npm run build                                   # -> public/assets, site/content
HOST=user@server PORT=22 KEY=key ./deploy.sh preview     # a private copy on the server
HOST=user@server PORT=22 KEY=key ./deploy.sh live        # radiopyra.com
HOST=user@server PORT=22 KEY=key ./deploy.sh radiosure   # radiosure.eu
npm run check -- https://radiopyra.com          # WCAG 2.2 AA (axe), 320 px and up, keyboard, search, player, first screen, all languages
php -n tools/check-texts.php                    # translations compared with the English texts; `check` runs it too
node tools/speed.mjs https://radiopyra.com/     # Lighthouse
```

The preview runs with `php -S 127.0.0.1:PORT index.php` in `public/` on the server, seen through an SSH tunnel. `check` and `speed` need Chrome (`CHROME=path` when it is not in the usual place), the check of texts needs PHP (`PHP=path`).

## How to add a language

The 17 languages of the program are already in `site/lib/languages.php`. A language is on the site when `site/text/<code>.php` exists; until then it is in no menu, not in the sitemap, and its addresses answer 404. Translate from the English files:

| File | From | What |
|---|---|---|
| `site/text/<code>.php` | `site/text/en.php` | front page, menus, titles, descriptions |
| `site/pages/<code>/guide.md` | `docs/user-guide.en.md` | the user guide |
| `site/pages/<code>/privacy.md` | `site/pages/privacy.en.md` | the privacy policy |
| `site/pages/<code>/signing.md` | `CODE_SIGNING_POLICY.md` | the code signing policy |

`<code>` is one of `cs da de es fr it nl nb pt sk sv ru ja zh ko`. The changelog stays in Polish and English; other languages show the English one with a note. A text or a page that is missing shows in English.

- UTF-8 without BOM. In `.php` translate only the words after `=>`, never the keys before it. An apostrophe inside a text is `’`, or `\'`.
- Leave as they are: `%s` and `%d` (in another order: `%2$s ... %1$s`), `{words in braces}`, tags with everything in them (`<a href="...">`, `<code>`), names of files, addresses.
- `stations.examples` are searches: choose things people in your country look for, and make sure each finds something. Names of countries work in your language.
- `hint` is what visitors see on a page in another language: the whole sentence and the link in your language, about your language ("RadioPyra speaks German too.").
- `hero.head` is two short lines; `hero.card` is one line for the picture shown with shared links. `title` up to 65 characters, `description` up to 165.
- In `.md` keep the same headings, lists, tables, links and names in code, in the same order. Leave out the line that links to the other language version. Links to chapters of the guide use the English ids (`{guide#when-something-does-not-work}`); they work in every language.
- Spaces that must not break (before `:` in French, after `a`, `i`, `v` in Czech, in numbers) are put in by the site.

Then run the check. It needs only `php`, no extensions:

```sh
php -n tools/check-texts.php de      # "!" has to be corrected, "?" is worth a look
```

**Always run it before opening the site with a translation somebody sent.** A `.php` file is a program: the check reads it without running it and refuses anything but quoted texts, and it finds foreign addresses, HTML and invisible characters.

A language that is not in the list needs a line in `LANGUAGES` (`site/lib/languages.php`), a flag in `tools/flags.py`, its letters in `tools/fonts.py` (it says which are missing), and, for another alphabet, typefaces in `src/scss/site.scss`.

## Pictures

Pictures of the program in each language are `src/img/<window|compact|recording|equalizer>-<code>-<theme>-<width>.avif`, the one shown with shared links is `src/img/og-<code>.jpg`. A language without its own shows the English ones. They are made from captures of the program's windows; the names of the captures are in `tools/images.mjs`:

```sh
node tools/images.mjs <folder with captures>    # -> tools/out/*.png, for every language in the folder
python tools/site_images.py                     # -> src/img
```

The headline on the shared picture comes from `site/text/<code>.php`, titles of windows from the translation of the program.

## Fonts and flags

Radio Canada and Radio Canada Big, SIL Open Font License (texts of the licences in `src/fonts/`), cut by `tools/fonts.py` into three parts: Western letters, Polish, the rest of Europe; browsers take only the parts a page needs. Russian, Japanese, Chinese and Korean use the typefaces of the visitor's system. The flags in `src/img/flags.svg` are our own drawings, made by `tools/flags.py`.
