<?php

/**
 * The live station search: the same database the program downloads
 * (a copy made every night by deploy/hostido/build-db.sh), read only.
 */

declare(strict_types=1);

const RESULTS = 8;

/** Can a browser play it? Secure address, a plain stream, a known codec. */
const IN_BROWSER = "s.url LIKE 'https://%' AND s.hls = 0 AND s.codec IN ('MP3', 'AAC', 'AAC+', 'OGG', 'FLAC')"
    . " AND s.url NOT LIKE '%.m3u%' AND s.url NOT LIKE '%.pls%' AND s.url NOT LIKE '%.asx%'";

const STATION = 's.name, s.url, s.homepage, s.country, s.countrycode, s.codec, s.bitrate, s.tags, (' . IN_BROWSER . ') AS plays';

function stations_db(): ?PDO
{
    static $db = false;
    if ($db === false) {
        $file = dirname(SITE) . '/data/stations.pyra';
        try {
            $db = is_readable($file) ? new PDO('sqlite:' . $file, null, null, [
                PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
                PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
                Pdo\Sqlite::ATTR_OPEN_FLAGS => Pdo\Sqlite::OPEN_READONLY,
            ]) : null;
        } catch (PDOException) {
            $db = null;
        }
    }
    return $db;
}

/** @return array{count: int, countries: int, built: int}|null */
function stations_info(): ?array
{
    $db = stations_db();
    if (!$db) {
        return null;
    }
    $meta = $db->query("SELECT key, value FROM meta WHERE key IN ('stations', 'generated_at')")->fetchAll(PDO::FETCH_KEY_PAIR);
    return [
        'count' => (int) $meta['stations'],
        'countries' => (int) $db->query("SELECT COUNT(*) FROM facets WHERE kind = 'country'")->fetchColumn(),
        'built' => (int) strtotime($meta['generated_at']),
    ];
}

function query_text(): string
{
    $q = $_GET['q'] ?? '';
    return is_string($q) ? trim(mb_substr(mb_scrub($q), 0, 80)) : '';
}

/** Lower case, no accents: "Łódź" -> "lodz". */
function fold(string $s): string
{
    $s = strtr(mb_strtolower($s), ['ł' => 'l', 'đ' => 'd', 'ø' => 'o', 'ß' => 'ss']);
    return trim((string) preg_replace('/[^\p{L}\p{N}]+/u', ' ', (string) preg_replace('/\p{Mn}/u', '', Normalizer::normalize($s, Normalizer::FORM_D) ?: $s)));
}

/** Letters of the scripts that write without spaces between words. */
const CJK = '\p{Han}\p{Hiragana}\p{Katakana}\p{Hangul}ー々';

/**
 * The words of a question, in small letters: "ŁÓDŹ, jazz日本" -> "łódź",
 * "jazz", "日本".
 *
 * @return list<string>
 */
function words(string $q): array
{
    $q = mb_strtolower(Normalizer::normalize($q, Normalizer::FORM_C) ?: $q);
    preg_match_all('/[' . CJK . ']+|(?:(?![' . CJK . '])[\p{L}\p{N}\p{M}])+/u', $q, $m);
    return array_slice($m[0], 0, 8);
}

function is_cjk(string $word): bool
{
    return (bool) preg_match('/^[' . CJK . ']/u', $word);
}

/**
 * What a country is called in a language, folded: the usual name and the
 * shorter or older ones (USA, Czech Republic).
 *
 * @return array<string, string> name => code
 */
function country_names(string $lang, PDO $db): array
{
    $locale = LANGUAGES[$lang]['locale'];
    $more = ResourceBundle::create($lang, 'ICUDATA-region', true);
    $names = $lang === 'ko' ? ['한국' => 'KR'] : []; // everyday Korean, unlike the official name
    foreach ($db->query("SELECT value FROM facets WHERE kind = 'country'")->fetchAll(PDO::FETCH_COLUMN) as $code) {
        $known = [Locale::getDisplayRegion('-' . $code, $locale)];
        foreach (['Countries%short', 'Countries%variant'] as $kind) {
            $known[] = $more?->get($kind)?->get($code);
        }
        foreach ($known as $name) {
            $name = is_string($name) ? implode(' ', words($name)) : '';
            $name = is_cjk($name) ? $name : fold($name);
            // "UK" or "VS" would be found in too many places
            if (mb_strlen(str_replace(' ', '', $name)) >= (is_cjk($name) ? 2 : 3)) {
                $names[$name] ??= $code;
            }
        }
    }
    return $names;
}

/**
 * Finds a country (in the page's language) among the words: "jazz Islandia"
 * -> [["jazz"], "IS"]. The longest name wins: Niger is not Nigeria.
 *
 * @param list<string> $words
 * @return array{list<string>, ?string}
 */
function split_country(array $words, string $lang, PDO $db): array
{
    $folded = array_map(fold(...), $words);
    $best = [0, null, $words];
    foreach (country_names($lang, $db) as $name => $code) {
        $size = strlen($name);
        if ($size <= $best[0]) {
            continue;
        }
        if (is_cjk($name)) {
            // no spaces to go by: 冰岛音乐, 日本のジャズ, 한국의; Korean has them, and puts endings on words
            foreach ($words as $i => $word) {
                $at = is_cjk($word) ? mb_strpos($word, $name) : false;
                if ($at === false || ($at > 0 && preg_match('/^\p{Hangul}/u', $name))) {
                    continue;
                }
                // what is left, without the "of" between the two
                $left = preg_replace('/[の的]$/u', '', mb_substr($word, 0, $at));
                $right = preg_replace('/^[の的의]/u', '', mb_substr($word, $at + mb_strlen($name)));
                $best = [$size, $code, [...array_slice($words, 0, $i), ...words("$left $right"), ...array_slice($words, $i + 1)]];
                break;
            }
            continue;
        }
        $parts = explode(' ', $name);
        for ($i = 0; $i + count($parts) <= count($folded); $i++) {
            if (array_slice($folded, $i, count($parts)) === $parts) {
                $best = [$size, $code, [...array_slice($words, 0, $i), ...array_slice($words, $i + count($parts))]];
                break;
            }
        }
    }
    return [$best[2], $best[1]];
}

/** @return array{total: int, rows: list<array<string, mixed>>} */
function stations_search(string $q, string $lang): array
{
    $db = stations_db();
    if (!$db) {
        return ['total' => 0, 'rows' => []];
    }
    $words = words($q);
    if (!$words) {
        return $q === '' ? stations_popular($lang, $db) : ['total' => 0, 'rows' => []];
    }
    [$rest, $country] = split_country($words, $lang, $db);
    $found = stations_find($rest, $country, $db);
    // the country may have been a part of a name after all
    return $found['total'] || $country === null ? $found : stations_find($words, null, $db);
}

/** What people listen to in the country of the language, or, where that is too little, in the language, or anywhere. */
function stations_popular(string $lang, PDO $db): array
{
    ['country' => $country, 'speech' => $speech] = LANGUAGES[$lang];
    $rows = [];
    foreach (array_filter([$country ? "s.countrycode = '$country'" : null, "s.language LIKE '%$speech%'", '1']) as $where) {
        $rows += stations_rows($db->query('SELECT ' . STATION . ' FROM stations s WHERE ' . IN_BROWSER . " AND $where ORDER BY s.popularity DESC LIMIT 40"));
        if (count($rows) >= RESULTS) {
            break;
        }
    }
    return ['total' => count($rows), 'rows' => array_slice(array_values($rows), 0, RESULTS)];
}

/**
 * The same rules as in the program (crates/radiopyra-stations): every word
 * must begin some word of the station. Where words are not separated, the
 * word may be anywhere in the name.
 *
 * @param list<string> $words
 */
function stations_find(array $words, ?string $country, PDO $db): array
{
    $from = 'stations s';
    $order = 's.popularity DESC';
    $where = $args = $match = [];
    foreach ($words as $word) {
        if (is_cjk($word)) {
            $where[] = '(s.name LIKE ? OR s.tags LIKE ?)';
            array_push($args, "%$word%", "%$word%");
        } else {
            // also without the letters that are more than an accent: Łódź, Lodz
            $match[] = '(' . implode(' OR ', array_map(fn ($w) => "\"$w\"*", array_unique([$word, str_replace(' ', '', fold($word))]))) . ')';
        }
    }
    if ($match) {
        $from = 'stations_fts JOIN stations s ON s.id = stations_fts.rowid';
        array_unshift($where, 'stations_fts MATCH ?');
        array_unshift($args, implode(' AND ', $match));
        $order = 'bm25(stations_fts, 10.0, 4.0, 2.0, 1.0) - s.popularity * 0.3';
    }
    if ($country !== null) {
        $where[] = 's.countrycode = ?';
        $args[] = $country;
    }
    $w = implode(' AND ', $where);
    try {
        $st = $db->prepare('SELECT ' . STATION . " FROM $from WHERE $w ORDER BY $order LIMIT 40");
        $st->execute($args);
        $rows = stations_rows($st);
        $n = $db->prepare("SELECT COUNT(*) FROM $from WHERE $w");
        $n->execute($args);
        return ['total' => (int) $n->fetchColumn(), 'rows' => array_slice(array_values($rows), 0, RESULTS)];
    } catch (PDOException) {
        return ['total' => 0, 'rows' => []];
    }
}

/** One address of each station is enough here. */
function stations_rows(PDOStatement $found): array
{
    $rows = [];
    foreach ($found as $r) {
        $rows[fold($r['name']) . $r['countrycode']] ??= $r;
    }
    return $rows;
}

/** A station drawn by lot from those with a name for playing well. */
function stations_random(): ?array
{
    $sql = 'SELECT s.name, s.url, s.homepage, s.country, s.countrycode, s.codec, s.bitrate, s.tags, 1 AS plays FROM stations s'
        . ' WHERE s.popularity > 2 AND s.countrycode != \'\' AND ' . IN_BROWSER . ' ORDER BY random() LIMIT 1';
    return stations_db()?->query($sql)->fetch() ?: null;
}

function country_name(array $r, string $lang): string
{
    $name = $r['countrycode'] !== '' ? Locale::getDisplayRegion('-' . $r['countrycode'], LANGUAGES[$lang]['locale']) : '';
    return $name && $name !== $r['countrycode'] ? $name : $r['country'];
}

/** "Iceland, Jazz, MP3 128 kbps"; `$rate` is "%s kbps" in the language of the page */
function station_facts(array $r, string $lang, string $rate): string
{
    $sound = trim(($r['codec'] ?? '') . ' ' . ($r['bitrate'] ? sprintf($rate, $r['bitrate']) : ''));
    $facts = array_filter([country_name($r, $lang), ucfirst(current(array_diff(explode(',', $r['tags']), ['misc', 'other', 'radio', 'music', 'various'])) ?: ''), $sound]);
    return implode(', ', $facts);
}

/** /stacje: pieces of the page for site.js, or a jump to the front page. */
function stations_reply(string $lang): void
{
    header('Cache-Control: no-store');
    header('X-Robots-Tag: noindex');
    header('X-Content-Type-Options: nosniff');
    if (isset($_GET['los'])) {
        header('Content-Type: application/json');
        $r = stations_random();
        echo json_encode($r ? ['name' => $r['name'], 'url' => $r['url'], 'facts' => station_facts($r, $lang, texts($lang)['stations']['rate'])] : null, JSON_UNESCAPED_UNICODE);
        return;
    }
    if (!isset($_GET['czesc'])) {
        header('Location: ' . url('home', $lang) . '?q=' . rawurlencode(query_text()) . '#stacje', true, 302);
        return;
    }
    header('Content-Type: text/html; charset=utf-8');
    header("Content-Security-Policy: default-src 'none'");
    $t = texts($lang);
    echo render('stations', ['lang' => $lang, 't' => $t, 'q' => query_text()]);
}
