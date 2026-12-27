# radiopyra.com and radiosure.eu

The project's website: Polish at `/`, English at `/en/`. Plain PHP 8.1+ (no framework, no database of its own), Bootstrap 5.3 (only the parts in use), everything served from our own server: fonts, pictures, icons, scripts. No cookies, no statistics. Only the program's files are elsewhere, on GitHub Releases.

| Path | What |
|---|---|
| `public/` | the web root: `index.php`, `.htaccess`, icons, `robots.txt`; `assets/` is made by the build |
| `src/500.html` | the page for a breakdown: a plain file in both languages, needs no PHP; 403 and 404 are `site/views/missing.php` |
| `site/app.php` | addresses of the pages, headers, `sitemap.xml`, `/mail` (opens the mail program) |
| `site/text/` | all texts of the front page and the menus, one file per language |
| `site/pages/` | the privacy policy |
| `site/views/`, `site/lib/` | templates; station search, list of files from GitHub, Markdown |
| `site/virustotal.json` | results of the scans shown next to the files; empty until the files are signed (see [packaging](../packaging/README.md)) |
| `src/` | styles (SCSS), script, fonts and pictures before the build |
| `tools/` | pictures from window captures, fonts, README badges, speed test |
| `radiosure.eu/` | the single page of radiosure.eu |

The guide, the changelog and the signing policy come from the repository's Markdown files (`docs/`, `CHANGELOG*.md`, `CODE_SIGNING_POLICY*.md`): change them there and publish the site again. The station search reads a copy of the nightly database that `deploy/hostido/build-db.sh` puts next to the web root.

```sh
npm ci
npm run build                                   # -> public/assets, site/content
HOST=user@server PORT=22 KEY=key ./deploy.sh preview     # a private copy on the server
HOST=user@server PORT=22 KEY=key ./deploy.sh live        # radiopyra.com
HOST=user@server PORT=22 KEY=key ./deploy.sh radiosure   # radiosure.eu
npm run check -- https://radiopyra.com          # WCAG 2.2 AA (axe), 320 px and up, keyboard, search, player
node tools/speed.mjs https://radiopyra.com/     # Lighthouse
```

The preview runs with `php -S 127.0.0.1:PORT index.php` in `public/` on the server, seen through an SSH tunnel. `check` and `speed` need Chrome (`CHROME=path` when it is not in the usual place).

Fonts: Radio Canada and Radio Canada Big, SIL Open Font License (texts of the licences in `src/fonts/`).
