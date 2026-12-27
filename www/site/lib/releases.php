<?php

/**
 * The newest release on GitHub: the only place the program's files are at.
 * The answer is kept for an hour; when GitHub does not reply the old one
 * stays, and before the first answer site/releases.json is used.
 */

declare(strict_types=1);

const RELEASES_API = 'https://api.github.com/repos/external-user-84/radiopyra/releases?per_page=10';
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
    $curl = curl_init(RELEASES_API);
    curl_setopt_array($curl, [
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_CONNECTTIMEOUT => 4,
        CURLOPT_TIMEOUT => 8,
        CURLOPT_USERAGENT => 'radiopyra.com (+' . REPO . ')',
        CURLOPT_HTTPHEADER => ['Accept: application/vnd.github+json'],
    ]);
    $body = curl_exec($curl);
    $list = curl_getinfo($curl, CURLINFO_RESPONSE_CODE) === 200 ? json_decode((string) $body, true) : null;
    if (is_array($list) && $list !== []) {
        file_put_contents($file . '.tmp', $body);
        rename($file . '.tmp', $file);
    }
}
