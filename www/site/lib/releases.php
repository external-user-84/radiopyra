<?php

/**
 * The newest release on GitHub: the only place the program's files are at.
 * The answer is kept for an hour; when GitHub does not reply the old one
 * stays, and before the first answer site/releases.json is used.
 *
 * Not through GitHub's API: it allows 60 questions an hour from one address,
 * and on shared hosting other sites use them up. The list of releases, the
 * checksums and the files themselves have no such limit.
 */

declare(strict_types=1);

const RELEASES_MAX_AGE = 3600;

function cache_file(): string
{
    return SITE . '/cache/releases.json';
}

/** @return array{version: string, date: string, page: string, beta: bool, files: array<string, array{name: string, url: string, size: int, sha256: string, scan: ?array{bad: int, of: int, date: string}}>} */
function release(): array
{
    $file = is_file(cache_file()) ? cache_file() : SITE . '/releases.json';
    $list = json_decode((string) @file_get_contents($file), true);
    $chosen = null;
    foreach (is_array($list) ? $list : [] as $r) {
        if ($r['draft'] ?? false) {
            continue;
        }
        // the newest finished version, or the newest beta before there is one
        if (!($r['prerelease'] ?? false)) {
            $chosen = $r;
            break;
        }
        $chosen ??= $r;
    }
    // results of VirusTotal scans, noted by hand after a release
    $scans = json_decode((string) @file_get_contents(SITE . '/virustotal.json'), true) ?: [];
    $files = [];
    foreach ($chosen['assets'] ?? [] as $a) {
        $kind = match (true) {
            str_ends_with($a['name'], '-setup.exe') => 'windows',
            str_ends_with($a['name'], '-portable-win64.zip') => 'portable',
            str_ends_with($a['name'], '.AppImage') => 'linux',
            str_ends_with($a['name'], '.dmg') => 'macos',
            default => null,
        };
        // only addresses of our own repository
        if ($kind !== null && str_starts_with($a['browser_download_url'], REPO . '/releases/download/')) {
            $files[$kind] = [
                'name' => $a['name'],
                'url' => $a['browser_download_url'],
                'size' => (int) $a['size'],
                'sha256' => $sum = (string) preg_replace('/^sha256:/', '', (string) ($a['digest'] ?? '')),
                'scan' => $scans[$sum] ?? null,
            ];
        }
    }
    return [
        'version' => ltrim((string) ($chosen['tag_name'] ?? ''), 'v'),
        'date' => (string) ($chosen['published_at'] ?? ''),
        'page' => isset($chosen['tag_name']) ? REPO . '/releases/tag/' . rawurlencode($chosen['tag_name']) : REPO . '/releases',
        'beta' => (bool) ($chosen['prerelease'] ?? false),
        'files' => $files,
    ];
}

/** Once the visitor has the page: ask GitHub again if the answer is old,
 * one visitor at a time and at most every five minutes. */
function after_reply(): void
{
    $file = cache_file();
    $lock = $file . '.lock'; // its date says when GitHub was last asked
    if ((is_file($file) && time() - filemtime($file) < RELEASES_MAX_AGE) || (is_file($lock) && time() - filemtime($lock) < 300)) {
        return;
    }
    @mkdir(dirname($file), 0700, true);
    $handle = fopen($lock, 'c');
    if (!$handle || !flock($handle, LOCK_EX | LOCK_NB)) {
        return;
    }
    touch($lock);
    if (function_exists('litespeed_finish_request')) {
        litespeed_finish_request();
    } elseif (function_exists('fastcgi_finish_request')) {
        fastcgi_finish_request();
    }
    $release = ask_github();
    if ($release !== null) {
        file_put_contents($file . '.tmp', json_encode([$release], JSON_UNESCAPED_SLASHES | JSON_PRETTY_PRINT));
        rename($file . '.tmp', $file);
    }
}

/** The newest finished release, or the newest beta before there is one, in
 * the shape of an entry of GitHub's API; null when anything is missing. */
function ask_github(): ?array
{
    $feed = @simplexml_load_string(fetch(REPO . '/releases.atom')['body']);
    $found = [];
    foreach ($feed ? $feed->entry : [] as $entry) {
        $tag = basename(rawurldecode((string) $entry->link['href']));
        if (preg_match('/^v\d+\.\d+\.\d+(-[\w.]+)?$/', $tag)) {
            $found[] = ['tag_name' => $tag, 'draft' => false, 'prerelease' => str_contains($tag, '-'), 'published_at' => (string) $entry->updated];
        }
    }
    usort($found, fn ($a, $b) => $a['prerelease'] <=> $b['prerelease']); // keeps the order of dates
    foreach (array_slice($found, 0, 3) as $release) {
        $from = REPO . '/releases/download/' . rawurlencode($release['tag_name']) . '/';
        $sums = fetch($from . 'SHA256SUMS.txt')['body'];
        $assets = [];
        foreach (preg_match_all('/^([0-9a-f]{64}) [ *]([\w.-]+)$/m', $sums, $lines, PREG_SET_ORDER) ? $lines : [] as [, $sum, $name]) {
            $size = fetch($from . $name, true)['size'];
            if ($size <= 0) {
                return null; // GitHub is in trouble: keep the old answer
            }
            $assets[] = ['name' => $name, 'size' => $size, 'digest' => 'sha256:' . $sum, 'browser_download_url' => $from . $name];
        }
        if ($assets !== []) {
            return $release + ['assets' => $assets];
        }
    }
    return null;
}

/** @return array{body: string, size: int} */
function fetch(string $url, bool $only_size = false): array
{
    static $curl = null;
    $curl ??= curl_init();
    curl_setopt_array($curl, [
        CURLOPT_URL => $url,
        CURLOPT_NOBODY => $only_size,
        CURLOPT_HTTPGET => !$only_size,
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_FOLLOWLOCATION => true,
        CURLOPT_PROTOCOLS_STR => 'https',
        CURLOPT_REDIR_PROTOCOLS_STR => 'https',
        CURLOPT_CONNECTTIMEOUT => 4,
        CURLOPT_TIMEOUT => 8,
        CURLOPT_USERAGENT => 'radiopyra.com (+' . REPO . ')',
    ]);
    $body = curl_exec($curl);
    $good = curl_getinfo($curl, CURLINFO_RESPONSE_CODE) === 200;
    return ['body' => $good ? (string) $body : '', 'size' => $good ? (int) curl_getinfo($curl, CURLINFO_CONTENT_LENGTH_DOWNLOAD) : 0];
}
