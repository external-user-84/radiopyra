<?php

/**
 * radiopyra.com: a few pages in two languages, the live station search and
 * the list of files to download. No framework, no cookies, no statistics.
 */

declare(strict_types=1);

const SITE = __DIR__;
const BASE = 'https://radiopyra.com';
const REPO = 'https://github.com/external-user-84/radiopyra';

require SITE . '/lib/view.php';
require SITE . '/lib/markdown.php';
require SITE . '/lib/releases.php';
require SITE . '/lib/stations.php';

mb_internal_encoding('UTF-8');
date_default_timezone_set('Europe/Warsaw');

/** Page => its address in each language. */
const ROUTES = [
    'home' => ['pl' => '/', 'en' => '/en/'],
    'download' => ['pl' => '/pobierz', 'en' => '/en/download'],
    'guide' => ['pl' => '/instrukcja', 'en' => '/en/guide'],
    'changelog' => ['pl' => '/zmiany', 'en' => '/en/changelog'],
    'privacy' => ['pl' => '/prywatnosc', 'en' => '/en/privacy'],
    'signing' => ['pl' => '/podpisywanie', 'en' => '/en/code-signing'],
    'stations' => ['pl' => '/stacje', 'en' => '/en/stations'],
];

/** Markdown behind the plain pages. */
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
    // one address for each page: no trailing slash, except the two front pages
    $clean = $path === '/en' ? '/en/' : (in_array($path, ['/', '/en/'], true) ? $path : rtrim($path, '/'));
    foreach (ROUTES as $page => $addresses) {
        $lang = array_search($clean, $addresses, true);
        if ($lang === false) {
            continue;
        }
        if ($clean !== $path) {
            header('Location: ' . $clean, true, 301);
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
    show('missing', str_starts_with($path, '/en/') || prefers_english() ? 'en' : 'pl', $code);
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
        $doc = markdown((string) file_get_contents(SITE . '/' . DOCUMENTS[$page][$lang]), $lang);
        $doc = with_mail($doc);
        $view['doc'] = $doc;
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
    header('Content-Language: ' . $view['lang']);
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
 * Every page in both languages, for search engines (named in robots.txt).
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
    foreach (ROUTES as $page => $addresses) {
        if ($page === 'stations') {
            continue;
        }
        foreach ($addresses as $lang => $address) {
            $day = isset(DOCUMENTS[$page])
                ? $changed(DOCUMENTS[$page][$lang])
                : max($release, $changed("text/$lang.php", $page === 'home' ? 'views/home.php' : 'views/files.php'));
            echo "<url>\n  <loc>", BASE, $address, "</loc>\n  <lastmod>", date('Y-m-d', $day), "</lastmod>\n";
            foreach ($page === 'home' ? ["window-$lang-light-1482.avif", "compact-$lang-dark-1482.avif", "recording-$lang-light-1248.avif", "equalizer-$lang-light-1092.avif"] : [] as $image) {
                echo '  <image:image><image:loc>', BASE, asset($image), "</image:loc></image:image>\n";
            }
            echo "</url>\n";
        }
    }
    echo '</urlset>', "\n";
}
