<?php

declare(strict_types=1);

function e(string|int|null $s): string
{
    return htmlspecialchars((string) $s, ENT_QUOTES | ENT_SUBSTITUTE, 'UTF-8');
}

/** The site's texts in a language. */
function texts(string $lang): array
{
    $t = require SITE . "/text/$lang.php";
    if ($lang === 'pl') {
        array_walk_recursive($t, function (&$s): void { $s = is_string($s) ? no_orphans($s) : $s; });
    }
    return with_mail($t);
}

/**
 * Our e-mail address, readable for people and useless for programs that
 * collect addresses: site.css hides the <b> parts (from screen readers and
 * from copying too), and the link leads to /mail, which sends the browser on
 * to the mail program. Works without JavaScript. Never write the address in
 * one piece in this repository: it is public and gets searched as well.
 */
function mail_link(): string
{
    return '<a class="mail" href="/mail" rel="nofollow">app<b>.spam</b>@radio<b>.invalid </b>pyra.com</a>';
}

/** Puts the address where a text says {mail}. Only for our own texts. */
function with_mail(string|array $text): string|array
{
    return is_array($text) ? array_map(fn ($x) => is_string($x) || is_array($x) ? with_mail($x) : $x, $text) : str_replace('{mail}', mail_link(), $text);
}

/** Polish does not leave a one-letter word at the end of a line. The "a" of `<a href>` is not a word. */
function no_orphans(string $s): string
{
    return (string) preg_replace('/(?<![\p{L}\p{N}&;<])([aiouwzAIOUWZ]) (?=\S)/u', "$1\u{a0}", $s);
}

/** Structured data for search engines: what this page and the program are. */
function structured_data(array $view): string
{
    ['lang' => $lang, 't' => $t, 'page' => $page] = $view;
    $home = BASE . url('home', $lang);
    $plain = fn (string $html) => str_replace("\u{a0}", ' ', html_entity_decode(strip_tags(str_replace(': ' . mail_link(), '', $html)), ENT_QUOTES));
    $graph = [];
    if ($page === 'home' || $page === 'download') {
        $release = $view['release'];
        $graph[] = array_filter([
            '@type' => 'SoftwareApplication',
            '@id' => BASE . '/#program',
            'name' => 'RadioPyra',
            'description' => $plain($t['description']),
            'url' => $home,
            'image' => BASE . '/icon-512.png',
            'screenshot' => array_map(fn ($i) => BASE . asset($i), ["window-$lang-light-1482.avif", "window-$lang-dark-1482.avif", "recording-$lang-light-1248.avif"]),
            'applicationCategory' => 'MultimediaApplication',
            'operatingSystem' => 'Windows 10, Windows 11, Linux, macOS',
            'inLanguage' => ['pl', 'en'],
            'softwareVersion' => $release['version'],
            'datePublished' => substr($release['date'], 0, 10),
            'downloadUrl' => BASE . url('download', $lang),
            'releaseNotes' => BASE . url('changelog', $lang),
            'softwareHelp' => ['@type' => 'CreativeWork', 'url' => BASE . url('guide', $lang)],
            'featureList' => array_map(fn ($f) => $plain($f[0]), $t['features']['list']),
            'license' => 'https://www.gnu.org/licenses/gpl-3.0.html',
            'isAccessibleForFree' => true,
            'offers' => ['@type' => 'Offer', 'price' => '0', 'priceCurrency' => $lang === 'pl' ? 'PLN' : 'USD'],
            'author' => ['@type' => 'Person', 'name' => 'Jakub Górny', 'url' => 'https://github.com/external-user-84'],
            'sameAs' => [REPO],
        ]);
    }
    if ($page === 'home') {
        $graph[] = ['@type' => 'WebSite', '@id' => BASE . '/#website', 'name' => 'RadioPyra', 'url' => $home, 'inLanguage' => $lang, 'about' => ['@id' => BASE . '/#program']];
        $graph[] = ['@type' => 'FAQPage', 'inLanguage' => $lang, 'mainEntity' => array_map(fn ($q) => [
            '@type' => 'Question', 'name' => $plain($q[0]), 'acceptedAnswer' => ['@type' => 'Answer', 'text' => $plain($q[1])],
        ], $t['faq']['list'])];
    } elseif (isset(ROUTES[$page])) {
        $title = $plain($page === 'download' ? $t['download']['title'] : $t['pages'][$page]['title']);
        $graph[] = ['@type' => 'WebPage', 'name' => $title, 'description' => $plain($view['description']), 'url' => BASE . url($page, $lang), 'inLanguage' => $lang];
        $graph[] = ['@type' => 'BreadcrumbList', 'itemListElement' => [
            ['@type' => 'ListItem', 'position' => 1, 'name' => 'RadioPyra', 'item' => $home],
            ['@type' => 'ListItem', 'position' => 2, 'name' => $title, 'item' => BASE . url($page, $lang)],
        ]];
    }
    return $graph ? '<script type="application/ld+json">'
        . json_encode(['@context' => 'https://schema.org', '@graph' => $graph], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_HEX_TAG) . '</script>' : '';
}

function render(string $name, array $view): string
{
    // the view sees only its own variables, whatever their names
    return (static function () {
        extract(func_get_arg(1));
        ob_start();
        require SITE . '/views/' . func_get_arg(0) . '.php';
        return (string) ob_get_clean();
    })($name, $view);
}

/** The address of a page in a language. */
function url(string $page, string $lang): string
{
    return ROUTES[$page][$lang];
}

function asset(string $name): string
{
    static $files = null;
    $files ??= json_decode((string) file_get_contents(SITE . '/content/assets.json'), true);
    return '/assets/' . ($files[$name] ?? $name);
}

function icon(string $name): string
{
    static $icons = null;
    $icons ??= json_decode((string) file_get_contents(SITE . '/content/icons.json'), true);
    return '<svg class="icon" viewBox="0 0 16 16" aria-hidden="true">' . ($icons[$name] ?? '') . '</svg>';
}

/** The mascot; `$mood` is one of the other faces drawn in build.mjs. */
function pyra(string $class, string $mood = ''): string
{
    static $parts = null, $moods = null;
    $parts ??= (string) file_get_contents(SITE . '/content/pyra.svg');
    $moods ??= json_decode((string) file_get_contents(SITE . '/content/moods.json'), true);
    return '<svg class="pyra ' . $class . '" viewBox="0 0 1254 1254" aria-hidden="true"><g class="p-all">' . $parts . ($moods[$mood] ?? '') . '</g></svg>';
}

/** A picture in several widths; `$sizes` as in HTML. */
function picture(string $name, string $alt, int $w, int $h, array $widths, string $sizes, string $extra = 'loading="lazy"'): string
{
    $set = implode(', ', array_map(fn ($x) => asset("$name-$x.avif") . " {$x}w", $widths));
    $last = asset("$name-" . end($widths) . '.avif');
    return "<img src=\"$last\" srcset=\"$set\" sizes=\"$sizes\" width=\"$w\" height=\"$h\" alt=\"" . e($alt) . "\" decoding=\"async\" $extra>";
}

/**
 * The same window in the light and the dark theme; the browser takes the
 * one that suits. site.js changes the media when the visitor picks a theme.
 */
function themed_picture(string $kind, string $lang, string $alt, int $w, int $h, array $widths, string $sizes, string $extra): string
{
    $set = fn ($theme) => implode(', ', array_map(fn ($x) => asset("$kind-$lang-$theme-$x.avif") . " {$x}w", $widths));
    return '<picture><source data-theme="dark" media="(prefers-color-scheme: dark)" srcset="' . $set('dark') . "\" sizes=\"$sizes\">"
        . '<img src="' . asset("$kind-$lang-light-" . end($widths) . '.avif') . '" srcset="' . $set('light') . "\" sizes=\"$sizes\" width=\"$w\" height=\"$h\" alt=\""
        . e($alt) . "\" $extra></picture>";
}

function theme_script(): string
{
    static $js = null;
    return $js ??= (string) file_get_contents(SITE . '/content/theme.js');
}

function number(int|float $n, string $lang, int $decimals = 0): string
{
    return $lang === 'pl' ? number_format($n, $decimals, ',', "\u{a0}") : number_format($n, $decimals, '.', ',');
}

function day(string $iso, string $lang): string
{
    $time = strtotime($iso) ?: time();
    if ($lang === 'en') {
        return date('j F Y', $time);
    }
    $months = ['stycznia', 'lutego', 'marca', 'kwietnia', 'maja', 'czerwca', 'lipca', 'sierpnia', 'września', 'października', 'listopada', 'grudnia'];
    return date('j ', $time) . $months[(int) date('n', $time) - 1] . date(' Y', $time);
}

/** windows, linux, macos, or null for phones and anything unknown. */
function visitor_system(): ?string
{
    $ua = $_SERVER['HTTP_USER_AGENT'] ?? '';
    return match (true) {
        (bool) preg_match('/Android|iPhone|iPad|Mobile/i', $ua) => null,
        str_contains($ua, 'Windows') => 'windows',
        str_contains($ua, 'Mac OS X') => 'macos',
        (bool) preg_match('/Linux|X11/', $ua) => 'linux',
        default => null,
    };
}

/** Does the browser ask for another language than Polish? */
function prefers_english(): bool
{
    $wanted = strtolower($_SERVER['HTTP_ACCEPT_LANGUAGE'] ?? '');
    return $wanted !== '' && !preg_match('/(^|,)\s*(pl|szl|csb)\b/', $wanted);
}
