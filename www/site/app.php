<?php

/**
 * radiopyra.com: a few pages in many languages, the live station search and
 * the list of files to download. No framework, no cookies, no statistics.
 */

declare(strict_types=1);

const SITE = __DIR__;
const BASE = 'https://radiopyra.com';
const REPO = 'https://github.com/external-user-84/radiopyra';

require SITE . '/lib/languages.php';
require SITE . '/lib/view.php';
require SITE . '/lib/markdown.php';
require SITE . '/lib/releases.php';
require SITE . '/lib/stations.php';

mb_internal_encoding('UTF-8');
date_default_timezone_set('Europe/Warsaw');

/**
 * Markdown behind the plain pages. The translations are in
 * pages/<code>/<page>.md, see document().
 */
const DOCUMENTS = [
    'guide' => ['pl' => 'content/instrukcja.pl.md', 'en' => 'content/user-guide.en.md'],
    'changelog' => ['pl' => 'content/CHANGELOG.pl.md', 'en' => 'content/CHANGELOG.md'],
    'privacy' => ['pl' => 'pages/privacy.pl.md', 'en' => 'pages/privacy.en.md'],
    'signing' => ['pl' => 'content/CODE_SIGNING_POLICY.pl.md', 'en' => 'content/CODE_SIGNING_POLICY.md'],
];

(function (): void {
    $path = rawurldecode((string) parse_url($_SERVER['REQUEST_URI'] ?? '/', PHP_URL_PATH));
    if (!in_array($_SERVER['REQUEST_METHOD'] ?? 'GET', ['GET', 'HEAD'], true)) {
        header('Allow: GET, HEAD', true, 405);
        return;
    }
    // refusals of the server itself (a folder, a file that is not there) come
    // here as well, see public/.htaccess
    $refused = (int) ($_SERVER['REDIRECT_STATUS'] ?? 200);
    if ($refused === 403 || $refused === 404) {
        failure($refused, $path);
        return;
    }
    if ($path === '/sitemap.xml') {
        sitemap();
        return;
    }
    if ($path === '/mail') {
        // opens the visitor's mail program; see mail_link()
        header('Location: mailto:' . 'app' . '@' . parse_url(BASE, PHP_URL_HOST), true, 302);
        header('Cache-Control: no-store');
        header('X-Robots-Tag: noindex, nofollow');
        return;
    }
    // one address for each page: no trailing slash, except the front pages
    $clean = rtrim($path, '/');
    $found = find_page($clean) ?? find_page($clean . '/');
    if ($found !== null) {
        [$page, $lang] = $found;
        if (url($page, $lang) !== $path) {
            header('Location: ' . url($page, $lang), true, 301);
            return;
        }
        show($page, $lang);
        return;
    }
    failure(404, $path);
})();

function failure(int $code, string $path): void
{
    http_response_code($code);
    show('missing', address_language($path) ?? visitor_language() ?? 'pl', $code);
}

function show(string $page, string $lang, int $code = 200): void
{
    if ($page === 'stations') {
        stations_reply($lang);
        return;
    }
    $t = texts($lang);
    $view = ['lang' => $lang, 't' => $t, 'page' => $page, 'code' => $code];
    if ($page === 'home' || $page === 'download') {
        $view['release'] = release();
        $view['system'] = visitor_system();
    }
    if ($page === 'home') {
        $view += ['q' => query_text(), 'db' => stations_info()];
        $view['title'] = $t['title'];
        $view['description'] = $t['description'];
        $view['body'] = render('home', $view);
    } elseif ($page === 'download') {
        $view['title'] = $t['download']['title'] . ' - RadioPyra';
        $view['description'] = $t['download']['description'];
        $view['body'] = render('download-page', $view);
    } elseif (isset(DOCUMENTS[$page])) {
        [$file, $written] = document($page, $lang);
        $source = (string) file_get_contents(SITE . '/' . $file);
        // translations keep the English ids of the chapters, so that links to
        // them work in every language and every alphabet
        $ids = in_array($written, ['pl', 'en'], true) ? [] : heading_ids((string) file_get_contents(SITE . '/' . DOCUMENTS[$page]['en']));
        $view['doc'] = markdown($source, $lang, $ids);
        $view['written'] = $written;
        $view['title'] = $t['pages'][$page]['title'] . ' - RadioPyra';
        $view['description'] = $t['pages'][$page]['description'];
        $view['body'] = render('document', $view);
    } else {
        $view['title'] = $t['missing'][$code]['title'] . " ($code) - RadioPyra";
        $view['description'] = $t['missing'][$code]['text'];
        $view['body'] = render('missing', $view);
    }
    page_headers($view);
    echo render('layout', $view);
    after_reply();
}

function page_headers(array $view): void
{
    $script = base64_encode(hash('sha256', theme_script(), true));
    header('Content-Type: text/html; charset=utf-8');
    header('Content-Language: ' . LANGUAGES[$view['lang']]['html']);
    header('Cache-Control: no-cache');
    header('Vary: Accept-Language, User-Agent');
    header("Content-Security-Policy: default-src 'none'; script-src 'self' 'sha256-$script'; style-src 'self'; img-src 'self'; font-src 'self'; "
        . "connect-src 'self'; media-src https:; manifest-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'");
    header('Referrer-Policy: strict-origin-when-cross-origin');
    header('Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()');
    header('Cross-Origin-Opener-Policy: same-origin');
    header('Strict-Transport-Security: max-age=31536000');
    header('X-Content-Type-Options: nosniff');
    header_remove('X-Powered-By');
}

/**
 * Every page in every language it is written in, for search engines (named in
 * robots.txt).
 * The language versions are named in the pages themselves; the same links here
 * would only make browsers show the file as one lump of text.
 */
function sitemap(): void
{
    header('Content-Type: application/xml; charset=utf-8');
    header('Cache-Control: max-age=3600');
    $release = strtotime(release()['date']) ?: 0;
    $changed = fn (string ...$files) => max(array_map(fn ($f) => (int) @filemtime(SITE . '/' . $f), $files));
    echo '<?xml version="1.0" encoding="UTF-8"?>', "\n",
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">', "\n";
    foreach (languages() as $lang) {
        foreach (array_keys(PAGES) as $page) {
            if ($page === 'stations' || !in_array($lang, written_in($page), true)) {
                continue;
            }
            $day = isset(DOCUMENTS[$page])
                ? $changed(document($page, $lang)[0])
                : max($release, $changed("text/$lang.php", $page === 'home' ? 'views/home.php' : 'views/files.php'));
            echo "<url>\n  <loc>", BASE, url($page, $lang), "</loc>\n  <lastmod>", date('Y-m-d', $day), "</lastmod>\n";
            foreach ($page === 'home' ? ['window-%s-light-1482.avif', 'compact-%s-dark-1482.avif', 'recording-%s-light-1248.avif', 'equalizer-%s-light-1092.avif'] : [] as $image) {
                echo '  <image:image><image:loc>', BASE, asset_in($image, $lang), "</image:loc></image:image>\n";
            }
            echo "</url>\n";
        }
    }
    echo '</urlset>', "\n";
}
