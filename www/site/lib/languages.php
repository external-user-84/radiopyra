<?php

/**
 * The languages of the website, in the same order as in the program. One is
 * offered as soon as its texts are there (site/text/<code>.php); until then
 * its addresses do not exist. How to add one: www/README.md.
 */

declare(strict_types=1);

/**
 * name: as its speakers write it; flag: the class in site.scss; html: the
 * lang attribute; locale: for dates, numbers, country names and og:locale;
 * currency: of the price, which is zero; country and speech (as the station
 * database calls the language): whose stations are shown before anything is
 * asked; asked: other codes a browser may use, all of them mean this one.
 */
const LANGUAGES = [
    'cs' => ['name' => 'Čeština', 'flag' => 'cz', 'html' => 'cs', 'locale' => 'cs_CZ', 'currency' => 'CZK', 'country' => 'CZ', 'speech' => 'czech'],
    'da' => ['name' => 'Dansk', 'flag' => 'dk', 'html' => 'da', 'locale' => 'da_DK', 'currency' => 'DKK', 'country' => 'DK', 'speech' => 'danish'],
    'de' => ['name' => 'Deutsch', 'flag' => 'de', 'html' => 'de', 'locale' => 'de_DE', 'currency' => 'EUR', 'country' => 'DE', 'speech' => 'german'],
    'en' => ['name' => 'English', 'flag' => 'gb', 'html' => 'en', 'locale' => 'en_GB', 'currency' => 'USD', 'country' => null, 'speech' => 'english'],
    'es' => ['name' => 'Español', 'flag' => 'es', 'html' => 'es', 'locale' => 'es_ES', 'currency' => 'EUR', 'country' => 'ES', 'speech' => 'spanish'],
    'fr' => ['name' => 'Français', 'flag' => 'fr', 'html' => 'fr', 'locale' => 'fr_FR', 'currency' => 'EUR', 'country' => 'FR', 'speech' => 'french'],
    'it' => ['name' => 'Italiano', 'flag' => 'it', 'html' => 'it', 'locale' => 'it_IT', 'currency' => 'EUR', 'country' => 'IT', 'speech' => 'italian'],
    'nl' => ['name' => 'Nederlands', 'flag' => 'nl', 'html' => 'nl', 'locale' => 'nl_NL', 'currency' => 'EUR', 'country' => 'NL', 'speech' => 'dutch'],
    'nb' => ['name' => 'Norsk bokmål', 'flag' => 'no', 'html' => 'nb', 'locale' => 'nb_NO', 'currency' => 'NOK', 'country' => 'NO', 'speech' => 'norwegian', 'asked' => ['no', 'nn']],
    'pl' => ['name' => 'Polski', 'flag' => 'pl', 'html' => 'pl', 'locale' => 'pl_PL', 'currency' => 'PLN', 'country' => 'PL', 'speech' => 'polish', 'asked' => ['szl', 'csb']],
    'pt' => ['name' => 'Português', 'flag' => 'pt', 'html' => 'pt', 'locale' => 'pt_PT', 'currency' => 'EUR', 'country' => 'PT', 'speech' => 'portuguese'],
    'sk' => ['name' => 'Slovenčina', 'flag' => 'sk', 'html' => 'sk', 'locale' => 'sk_SK', 'currency' => 'EUR', 'country' => 'SK', 'speech' => 'slovak'],
    'sv' => ['name' => 'Svenska', 'flag' => 'se', 'html' => 'sv', 'locale' => 'sv_SE', 'currency' => 'SEK', 'country' => 'SE', 'speech' => 'swedish'],
    'ru' => ['name' => 'Русский', 'flag' => 'ru', 'html' => 'ru', 'locale' => 'ru_RU', 'currency' => 'RUB', 'country' => 'RU', 'speech' => 'russian'],
    'ja' => ['name' => '日本語', 'flag' => 'jp', 'html' => 'ja', 'locale' => 'ja_JP', 'currency' => 'JPY', 'country' => 'JP', 'speech' => 'japanese'],
    'zh' => ['name' => '简体中文', 'flag' => 'cn', 'html' => 'zh-Hans', 'locale' => 'zh_CN', 'currency' => 'CNY', 'country' => 'CN', 'speech' => 'chinese'],
    'ko' => ['name' => '한국어', 'flag' => 'kr', 'html' => 'ko', 'locale' => 'ko_KR', 'currency' => 'KRW', 'country' => 'KR', 'speech' => 'korean'],
];

/** Page => its address after the language: /de/download. */
const PAGES = [
    'home' => '',
    'download' => 'download',
    'guide' => 'guide',
    'changelog' => 'changelog',
    'privacy' => 'privacy',
    'signing' => 'code-signing',
    'stations' => 'stations',
];

/** Polish was here first and has the addresses without a code. */
const POLISH_PAGES = [
    'home' => '/',
    'download' => '/pobierz',
    'guide' => '/instrukcja',
    'changelog' => '/zmiany',
    'privacy' => '/prywatnosc',
    'signing' => '/podpisywanie',
    'stations' => '/stacje',
];

/** @return list<string> codes of the languages that have their texts */
function languages(): array
{
    static $ready = null;
    return $ready ??= array_values(array_filter(array_keys(LANGUAGES), fn ($code) => is_file(SITE . "/text/$code.php")));
}

/** The address of a page in a language. */
function url(string $page, string $lang): string
{
    return $lang === 'pl' ? POLISH_PAGES[$page] : "/$lang/" . PAGES[$page];
}

/** @return array{string, string}|null page and language behind an address */
function find_page(string $path): ?array
{
    foreach (languages() as $lang) {
        foreach (PAGES as $page => $_) {
            if (url($page, $lang) === $path) {
                return [$page, $lang];
            }
        }
    }
    return null;
}

/** The language an address belongs to: /de/anything is German, if we have it. */
function address_language(string $path): ?string
{
    return preg_match('~^/([a-z]{2})(/|$)~', $path, $m) && $m[1] !== 'pl' && in_array($m[1], languages(), true) ? $m[1] : null;
}

/**
 * The language the visitor's browser asks for most, among those we have.
 * English when it asks only for others; null when it does not say.
 */
function visitor_language(): ?string
{
    $asked = [];
    foreach (explode(',', substr($_SERVER['HTTP_ACCEPT_LANGUAGE'] ?? '', 0, 400)) as $i => $part) {
        if (!preg_match('/^\s*([a-z]{2,3})(?:-[a-z0-9]+)*\s*(?:;\s*q\s*=\s*([01](?:\.\d{0,3})?)\s*)?$/i', $part, $m)) {
            continue;
        }
        if (($weight = (float) ($m[2] ?? 1)) > 0) {
            $asked[] = [-$weight, $i, strtolower($m[1])];
        }
    }
    sort($asked); // the heaviest first, then as listed
    foreach ($asked as [, , $wanted]) {
        foreach (languages() as $lang) {
            if ($wanted === $lang || in_array($wanted, LANGUAGES[$lang]['asked'] ?? [], true)) {
                return $lang;
            }
        }
    }
    return $asked ? 'en' : null;
}

/**
 * The file behind a plain page and the language it is written in: English
 * when there is no translation (nobody translates the changelog).
 *
 * @return array{string, string}
 */
function document(string $page, string $lang): array
{
    $file = DOCUMENTS[$page][$lang] ?? "pages/$lang/$page.md";
    return is_file(SITE . '/' . $file) ? [$file, $lang] : [DOCUMENTS[$page]['en'], 'en'];
}

/** @return list<string> the languages in which a page is more than an English text in a translated frame */
function written_in(string $page): array
{
    return isset(DOCUMENTS[$page]) ? array_values(array_filter(languages(), fn ($lang) => document($page, $lang)[1] === $lang)) : languages();
}
