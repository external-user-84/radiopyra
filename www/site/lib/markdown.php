<?php

/**
 * The part of Markdown the project's documents use: headings, paragraphs,
 * lists, tables, quotes, code, links, bold. Raw HTML is shown as text.
 */

declare(strict_types=1);

/**
 * `$ids` are the ids for the headings, in order; without them (or past their
 * end) an id is made from the heading itself.
 *
 * @param list<string> $ids
 * @return array{title: string, html: string, sections: array<string, string>}
 */
function markdown(string $source, string $lang, array $ids = []): array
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
        if (preg_match('/^\[[^\]]+\]\((?:docs\/)?(?:instrukcja\.pl|user-guide\.en|CHANGELOG(?:\.pl)?|CODE_SIGNING_POLICY(?:\.pl)?)\.md\)(?:\s*·.*)?\s*$/u', $line)) {
            continue;
        }
        if (preg_match('/^(#{1,4}) (.+)$/', $line, $m)) {
            $level = strlen($m[1]);
            if ($level === 1) {
                $title = $title ?: $m[2];
                continue;
            }
            $id = array_shift($ids) ?? heading_id($m[2]);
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

/** "First start" -> "first-start" */
function heading_id(string $heading): string
{
    return trim((string) preg_replace('/[^a-z0-9]+/', '-', fold($heading)), '-');
}

/** @return list<string> ids of the headings below the title, in order */
function heading_ids(string $source): array
{
    // what looks like a heading inside a code block is not one
    $source = (string) preg_replace('/^```.*?^```/ms', '', str_replace("\r", '', $source));
    preg_match_all('/^#{2,4} (.+)$/m', $source, $m);
    return array_map(heading_id(...), $m[1]);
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

/**
 * Links between the repository's files lead to the pages made from them: a
 * link to the English file means the page in the reader's language.
 */
function site_link(string $to, string $lang): string
{
    if (preg_match('/^(https?:|mailto:|#|\/)/', $to)) {
        return $to;
    }
    [$file, $chapter] = explode('#', $to, 2) + [1 => ''];
    foreach (DOCUMENTS as $page => $files) {
        $written = array_search(basename($file), array_map(basename(...), $files), true);
        if ($written !== false) {
            return url($page, $written === 'en' && $lang !== 'pl' ? $lang : $written) . ($chapter === '' ? '' : '#' . heading_id($chapter));
        }
    }
    return REPO . '/blob/main/' . ltrim((string) preg_replace('/^(\.\.?\/)+/', '', $to), '/');
}
