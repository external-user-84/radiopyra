<?php

/**
 * The part of Markdown the project's documents use: headings, paragraphs,
 * lists, tables, quotes, code, links, bold. Raw HTML is shown as text.
 */

declare(strict_types=1);

/** @return array{title: string, html: string, sections: array<string, string>} */
function markdown(string $source, string $lang): array
{
    $lines = explode("\n", str_replace("\r", '', $source));
    $title = '';
    $sections = [];
    $html = '';
    $n = count($lines);
    for ($i = 0; $i < $n; $i++) {
        $line = $lines[$i];
        if (trim($line) === '') {
            continue;
        }
        // links between the language versions: the site's header has them
        if (preg_match('/^\[(In English|Po polsku|English version|Wersja polska|Polska wersja|Polish version)\]\([^)]*\)/', $line)) {
            continue;
        }
        if (preg_match('/^(#{1,4}) (.+)$/', $line, $m)) {
            $level = strlen($m[1]);
            if ($level === 1) {
                $title = $title ?: $m[2];
                continue;
            }
            $id = trim((string) preg_replace('/[^a-z0-9]+/', '-', fold($m[2])), '-');
            if ($level === 2) {
                $sections[$id] = $m[2];
            }
            $html .= "<h$level id=\"$id\">" . inline($m[2], $lang) . "</h$level>\n";
        } elseif (str_starts_with($line, '```')) {
            $code = [];
            while (++$i < $n && !str_starts_with($lines[$i], '```')) {
                $code[] = $lines[$i];
            }
            $html .= '<pre tabindex="0"><code>' . e(implode("\n", $code)) . "</code></pre>\n";
        } elseif ($line[0] === '|') {
            $rows = [$line];
            while ($i + 1 < $n && str_starts_with($lines[$i + 1], '|')) {
                $rows[] = $lines[++$i];
            }
            $html .= table($rows, $lang);
        } elseif ($line[0] === '>') {
            $text = [];
            for (; $i < $n && str_starts_with($lines[$i], '>'); $i++) {
                $row = trim(substr($lines[$i], 1));
                if (!preg_match('/^\[!\w+\]$/', $row)) {
                    $text[] = $row;
                }
            }
            $i--;
            $html .= '<div class="note"><p>' . inline(implode(' ', $text), $lang) . "</p></div>\n";
        } elseif (preg_match('/^([*-]|\d+\.) /', $line, $m)) {
            $tag = ctype_digit($m[1][0]) ? 'ol' : 'ul';
            $items = [];
            for (; $i < $n; $i++) {
                if (preg_match('/^([*-]|\d+\.) (.*)$/', $lines[$i], $m)) {
                    $items[] = $m[2];
                } elseif (preg_match('/^\s+\S/', $lines[$i])) {
                    $items[array_key_last($items)] .= ' ' . trim($lines[$i]);
                } else {
                    break;
                }
            }
            $i--;
            $html .= "<$tag>\n" . implode('', array_map(fn ($x) => '<li>' . inline($x, $lang) . "</li>\n", $items)) . "</$tag>\n";
        } else {
            $text = [$line];
            while ($i + 1 < $n && trim($lines[$i + 1]) !== '' && !preg_match('/^(#|```|\||>|[*-] |\d+\. )/', $lines[$i + 1])) {
                $text[] = trim($lines[++$i]);
            }
            $html .= '<p>' . inline(implode(' ', $text), $lang) . "</p>\n";
        }
    }
    return ['title' => $title, 'html' => $html, 'sections' => $sections];
}

function table(array $rows, string $lang): string
{
    $cells = fn (string $row): array => array_map('trim', explode('|', trim($row, "| \t")));
    $html = '<div class="table-wrap" tabindex="0"><table class="table"><thead><tr>';
    foreach ($cells($rows[0]) as $c) {
        $html .= '<th scope="col">' . inline($c, $lang) . '</th>';
    }
    $html .= '</tr></thead><tbody>';
    foreach (array_slice($rows, 2) as $row) {
        $html .= '<tr>';
        foreach ($cells($row) as $c) {
            $html .= '<td>' . inline($c, $lang) . '</td>';
        }
        $html .= '</tr>';
    }
    return $html . "</tbody></table></div>\n";
}

function inline(string $s, string $lang): string
{
    // code first, so nothing inside it is touched
    $kept = [];
    $s = (string) preg_replace_callback('/`([^`]+)`/', function ($m) use (&$kept) {
        $kept[] = '<code>' . e($m[1]) . '</code>';
        return "\x01" . (count($kept) - 1) . "\x02";
    }, $s);
    $s = e($s);
    $s = (string) preg_replace_callback('/\[([^\]]+)\]\(([^)\s]+)\)/', fn ($m) => '<a href="' . e(site_link(html_entity_decode($m[2], ENT_QUOTES), $lang)) . "\">$m[1]</a>", $s);
    $s = (string) preg_replace('/(?<![">])(https?:\/\/[^\s<)]+[^\s<).,;])/', '<a href="$1">$1</a>', $s);
    $s = (string) preg_replace('/\*\*(.+?)\*\*/', '<strong>$1</strong>', $s);
    $s = (string) preg_replace('/(?<![\w*])\*([^*\s][^*]*)\*(?![\w*])/', '<em>$1</em>', $s);
    return (string) preg_replace_callback('/\x01(\d+)\x02/', fn ($m) => $kept[(int) $m[1]], $s);
}

/** Links between the repository's files lead to the pages made from them. */
function site_link(string $to, string $lang): string
{
    if (preg_match('/^(https?:|mailto:|#|\/)/', $to)) {
        return $to;
    }
    foreach (DOCUMENTS as $page => $files) {
        foreach ($files as $l => $file) {
            if (basename($file) === basename(strtok($to, '#'))) {
                return url($page, $l);
            }
        }
    }
    return REPO . '/blob/main/' . ltrim((string) preg_replace('/^(\.\.?\/)+/', '', $to), '/');
}
