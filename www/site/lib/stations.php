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

function stations_db(): ?PDO
{
    static $db = false;
    if ($db === false) {
        $file = dirname(SITE) . '/data/stations.pyra';
        try {
            $db = is_readable($file) ? new PDO('sqlite:' . $file, null, null, [
                PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
                PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
                PDO::SQLITE_ATTR_OPEN_FLAGS => PDO::SQLITE_OPEN_READONLY,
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

/**
 * Finds a country's name (in the page's language) among the words: "jazz
 * Islandia" -> ["jazz", "IS"].
 */
function split_country(string $folded, string $lang, PDO $db): array
{
    $best = ['', null];
    foreach ($db->query("SELECT value FROM facets WHERE kind = 'country'")->fetchAll(PDO::FETCH_COLUMN) as $code) {
        $name = fold(Locale::getDisplayRegion('-' . $code, $lang) ?: '');
        if (strlen($name) > max(3, strlen($best[0])) && str_contains(" $folded ", " $name ")) {
            $best = [$name, $code];
        }
    }
    return $best[1] === null ? [$folded, null] : [trim(str_replace(" $best[0] ", ' ', " $folded ")), $best[1]];
}

/** @return array{total: int, rows: list<array<string, mixed>>} */
function stations_search(string $q, string $lang): array
{
    $db = stations_db();
    if (!$db) {
        return ['total' => 0, 'rows' => []];
    }
    $columns = 's.name, s.url, s.homepage, s.country, s.countrycode, s.codec, s.bitrate, s.tags, (' . IN_BROWSER . ') AS plays';
    [$text, $country] = split_country(fold($q), $lang, $db);
    // the same rules as in the program (crates/radiopyra-stations): every
    // word must begin some word of the station
    $words = array_slice(array_filter(explode(' ', $text), fn ($w) => $w !== ''), 0, 8);
    $from = 'stations s';
    $where = [];
    $args = [];
    $order = 's.popularity DESC';
    if ($words) {
        $from = 'stations_fts JOIN stations s ON s.id = stations_fts.rowid';
        $where[] = 'stations_fts MATCH ?';
        $args[] = implode(' ', array_map(fn ($w) => "\"$w\"*", $words));
        $order = 'bm25(stations_fts, 10.0, 4.0, 2.0, 1.0) - s.popularity * 0.3';
    }
    if ($country !== null) {
        $where[] = 's.countrycode = ?';
        $args[] = $country;
    }
    if (!$where) {
        // nothing asked: what people listen to, in Poland or in the world
        $where[] = IN_BROWSER . ($lang === 'pl' ? " AND s.countrycode = 'PL'" : " AND s.language LIKE '%english%'");
    }
    $w = implode(' AND ', $where);
    try {
        $st = $db->prepare("SELECT $columns FROM $from WHERE $w ORDER BY $order LIMIT 40");
        $st->execute($args);
        $rows = [];
        foreach ($st as $r) {
            // one address of each station is enough here
            $rows[fold($r['name']) . $r['countrycode']] ??= $r;
        }
        $n = $db->prepare("SELECT COUNT(*) FROM $from WHERE $w");
        $n->execute($args);
        return ['total' => (int) $n->fetchColumn(), 'rows' => array_slice(array_values($rows), 0, RESULTS)];
    } catch (PDOException) {
        return ['total' => 0, 'rows' => []];
    }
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
    $name = $r['countrycode'] !== '' ? Locale::getDisplayRegion('-' . $r['countrycode'], $lang) : '';
    return $name && $name !== $r['countrycode'] ? $name : $r['country'];
}

function station_facts(array $r, string $lang): string
{
    $sound = trim(($r['codec'] ?? '') . ($r['bitrate'] ? " {$r['bitrate']} " . ($lang === 'pl' ? 'kb/s' : 'kbps') : ''));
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
        echo json_encode($r ? ['name' => $r['name'], 'url' => $r['url'], 'facts' => station_facts($r, $lang)] : null, JSON_UNESCAPED_UNICODE);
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
