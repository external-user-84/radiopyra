<?php

declare(strict_types=1);

function e(string|int|null $s): string
{
    return htmlspecialchars((string) $s, ENT_QUOTES | ENT_SUBSTITUTE, 'UTF-8');
}

/** The site's texts in a language; what is not translated yet stays English. */
function texts(string $lang): array
{
    $t = require SITE . '/text/en.php';
    if ($lang !== 'en') {
        $t = with_english(require SITE . "/text/$lang.php", $t);
    }
    array_walk_recursive($t, function (&$s) use ($lang): void { $s = fill_in(typography($s, $lang), $lang); });
    return $t;
}

/** Exactly the structure of the English texts, whatever is in the translation. */
function with_english(mixed $t, array $english): array
{
    foreach ($english as $key => $s) {
        $own = is_array($t) ? $t[$key] ?? null : null;
        $english[$key] = is_array($s) ? with_english($own, $s) : (is_string($own) && trim($own) !== '' ? $own : $s);
    }
    return $english;
}

/**
 * What a text says in braces: {mail}, {repo} (the project on GitHub) and our
 * own pages, {guide} or {guide#first-start}. The chapter's id is always the
 * English one; only the Polish guide has ids of its own.
 */
function fill_in(string $s, string $lang): string
{
    return (string) preg_replace_callback('/\{(mail|repo|' . implode('|', array_keys(PAGES)) . ')(?:#([a-z0-9-]+))?\}/', fn ($m) => match ($m[1]) {
        'mail' => mail_link(),
        'repo' => REPO,
        default => url($m[1], $lang) . (isset($m[2]) ? '#' . chapter($m[1], $m[2], $lang) : ''),
    }, $s);
}

/** The id of a chapter, named by its English id, in the page of a language. */
function chapter(string $page, string $id, string $lang): string
{
    if ($lang !== 'pl' || !isset(DOCUMENTS[$page])) {
        return $id;
    }
    $ids = fn ($l) => heading_ids((string) file_get_contents(SITE . '/' . DOCUMENTS[$page][$l]));
    $place = array_search($id, $ids('en'), true);
    return $place === false ? $id : $ids('pl')[$place] ?? $id;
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

/**
 * Spaces that must not break: after one-letter words (Polish, Czech, Slovak),
 * before French punctuation, inside large numbers. Tags, code, entities and
 * {words in braces} are left alone, so it works on plain text and on HTML.
 */
function typography(string $s, string $lang): string
{
    $rules = ['/(?<=\d) (?=\d{3}(?!\d))/' => "\u{a0}"] + match ($lang) {
        'pl' => ['/(?<![\p{L}\p{N}])([aiouwz]) (?!\s)/iu' => "$1\u{a0}"],
        'cs', 'sk' => ['/(?<![\p{L}\p{N}])([aikosuvz]) (?!\s)/iu' => "$1\u{a0}"],
        'fr' => [
            '/«[ \x{a0}\x{202f}]*/u' => "«\u{202f}",
            '/(?<=\S)[ \x{a0}\x{202f}]*»/u' => "\u{202f}»",
            '/[ \x{a0}\x{202f}]+([;:!?])/u' => "\u{202f}$1",
            '/(?<=[\p{L}\p{N}%)»])([;:!?])(?=[\s»]|$)/u' => "\u{202f}$1",
        ],
        // "6 万" is one number
        'zh' => ['/(?<=\d) (?=\p{Han})/u' => "\u{a0}"],
        default => [],
    };
    $parts = preg_split('~(<(code|pre)\b.*?</\2>|<[^>]*>|&#?\w+;|\{[^{}]*\})~su', $s, -1, PREG_SPLIT_OFFSET_CAPTURE);
    if ($parts === false) {
        return $s;
    }
    $done = '';
    $at = 0;
    foreach ($parts as [$text, $start]) {
        $done .= substr($s, $at, $start - $at) . preg_replace(array_keys($rules), array_values($rules), $text);
        $at = $start + strlen($text);
    }
    return $done . substr($s, $at);
}

/** Structured data for search engines: what this page and the program are. */
function structured_data(array $view): string
{
    ['lang' => $lang, 't' => $t, 'page' => $page] = $view;
    $home = BASE . url('home', $lang);
    $html = LANGUAGES[$lang]['html'];
    // the e-mail address stays out of here, see mail_link()
    $plain = fn (string $s) => str_replace(["\u{a0}", "\u{202f}"], ' ', html_entity_decode(strip_tags(str_replace([': ' . mail_link(), mail_link()], ['', 'radiopyra.com/mail'], $s)), ENT_QUOTES));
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
            'screenshot' => array_map(fn ($i) => BASE . asset_in($i, $lang), ['window-%s-light-1482.avif', 'window-%s-dark-1482.avif', 'recording-%s-light-1248.avif']),
            'applicationCategory' => 'MultimediaApplication',
            'operatingSystem' => 'Windows 10, Windows 11, Linux, macOS',
            'inLanguage' => array_column(LANGUAGES, 'html'), // the program speaks them all
            'softwareVersion' => $release['version'],
            'datePublished' => substr($release['date'], 0, 10),
            'downloadUrl' => BASE . url('download', $lang),
            'releaseNotes' => BASE . url('changelog', $lang),
            'softwareHelp' => ['@type' => 'CreativeWork', 'url' => BASE . url('guide', $lang)],
            'featureList' => array_map(fn ($f) => $plain($f[0]), $t['features']['list']),
            'license' => 'https://www.gnu.org/licenses/gpl-3.0.html',
            'isAccessibleForFree' => true,
            'offers' => ['@type' => 'Offer', 'price' => '0', 'priceCurrency' => LANGUAGES[$lang]['currency']],
            'author' => ['@type' => 'Person', 'name' => 'Jakub Górny', 'url' => 'https://github.com/external-user-84'],
            'sameAs' => [REPO],
        ]);
    }
    if ($page === 'home') {
        $graph[] = ['@type' => 'WebSite', '@id' => BASE . '/#website', 'name' => 'RadioPyra', 'url' => $home, 'inLanguage' => $html, 'about' => ['@id' => BASE . '/#program']];
        $graph[] = ['@type' => 'FAQPage', 'inLanguage' => $html, 'mainEntity' => array_map(fn ($q) => [
            '@type' => 'Question', 'name' => $plain($q[0]), 'acceptedAnswer' => ['@type' => 'Answer', 'text' => $plain($q[1])],
        ], $t['faq']['list'])];
    } elseif (isset(PAGES[$page])) {
        $title = $plain($page === 'download' ? $t['download']['title'] : $t['pages'][$page]['title']);
        $graph[] = ['@type' => 'WebPage', 'name' => $title, 'description' => $plain($view['description']), 'url' => BASE . url($page, $lang), 'inLanguage' => LANGUAGES[$view['written'] ?? $lang]['html']];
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

/** @return array<string, string> file name => the same with the hash in it */
function assets(): array
{
    static $files = null;
    return $files ??= json_decode((string) file_get_contents(SITE . '/content/assets.json'), true);
}

function asset(string $name): string
{
    return '/assets/' . (assets()[$name] ?? $name);
}

/** A picture of the program: "window-%s-light-480.avif" in the page's language, or in English until there is one. */
function asset_in(string $name, string $lang): string
{
    $own = sprintf($name, $lang);
    return asset(isset(assets()[$own]) ? $own : sprintf($name, 'en'));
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

/** A picture of the program in several widths; %s in the name stands for the language, `$sizes` as in HTML. */
function picture(string $name, string $lang, string $alt, int $w, int $h, array $widths, string $sizes, string $extra = 'loading="lazy"'): string
{
    $set = implode(', ', array_map(fn ($x) => asset_in("$name-$x.avif", $lang) . " {$x}w", $widths));
    $last = asset_in("$name-" . end($widths) . '.avif', $lang);
    return "<img src=\"$last\" srcset=\"$set\" sizes=\"$sizes\" width=\"$w\" height=\"$h\" alt=\"" . e($alt) . "\" decoding=\"async\" $extra>";
}

/**
 * The same window in the light and the dark theme; the browser takes the
 * one that suits. site.js changes the media when the visitor picks a theme.
 */
function themed_picture(string $kind, string $lang, string $alt, int $w, int $h, array $widths, string $sizes, string $extra): string
{
    $set = fn ($theme) => implode(', ', array_map(fn ($x) => asset_in("$kind-%s-$theme-$x.avif", $lang) . " {$x}w", $widths));
    return '<picture><source data-theme="dark" media="(prefers-color-scheme: dark)" srcset="' . $set('dark') . "\" sizes=\"$sizes\">"
        . '<img src="' . asset_in("$kind-%s-light-" . end($widths) . '.avif', $lang) . '" srcset="' . $set('light') . "\" sizes=\"$sizes\" width=\"$w\" height=\"$h\" alt=\""
        . e($alt) . "\" $extra></picture>";
}

function theme_script(): string
{
    static $js = null;
    return $js ??= (string) file_get_contents(SITE . '/content/theme.js');
}

function number(int|float $n, string $lang): string
{
    return (string) (new NumberFormatter(LANGUAGES[$lang]['locale'], NumberFormatter::DECIMAL))->format((int) round($n));
}

/** sprintf() for whole sentences: a date that ends with a dot ("2026 г.") does not get another one. */
function sentence(string $pattern, string|int ...$values): string
{
    return (string) preg_replace('/(?<!\.)\.\.(?!\.)/', '.', sprintf($pattern, ...$values));
}

/** "28 December 2026" */
function day(string $iso, string $lang): string
{
    return (string) (new IntlDateFormatter(LANGUAGES[$lang]['locale'], IntlDateFormatter::LONG, IntlDateFormatter::NONE))->format(strtotime($iso) ?: time());
}

/** "4:17", without a zero in front */
function clock(int $time, string $lang): string
{
    $s = (string) (new IntlDateFormatter(LANGUAGES[$lang]['locale'], IntlDateFormatter::NONE, IntlDateFormatter::SHORT))->format($time);
    return (string) preg_replace('/(?<![\d:.])0(?=\d)/', '', $s);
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
