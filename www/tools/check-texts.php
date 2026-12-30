<?php

/**
 * Checks the translations of the website against the English texts:
 *
 *     php -n tools/check-texts.php            all languages
 *     php -n tools/check-texts.php de fr      only these
 *     php -n tools/check-texts.php --site=C:/some/copy/site
 *
 * (-n: no php.ini needed, no extensions either.) A "!" is a mistake that has
 * to be corrected, a "?" only something worth a look. Ends with code 1 when
 * there is a mistake.
 *
 * A translation is somebody else's file and a .php file is a program, so
 * site/text/<code>.php is never run here: it is read word by word and may
 * hold nothing but quoted texts in lists. Run this BEFORE opening the site
 * with a new translation.
 */

declare(strict_types=1);

const REPOSITORY = __DIR__ . '/../..';
const TRANSLATED_PAGES = ['guide', 'privacy', 'signing'];
/** Short texts that are the same in some languages: no remark about them. */
const SAME = ['Menu', 'Stop', 'Player', 'Volume', 'Download', 'Privacy', 'Error %d', 'Version', 'Windows', 'macOS', 'GitHub', 'radiopyra.com', '%s kbps', '%s MB', 'Berlin', 'jazz', 'SomaFM', '17 MB', '10 MB', '0.2 s', '2%', 'static'];
/** Two things only the Polish texts may do: "pyra" is a Polish word there, and links may lead to Polish chapters. */
const POLISH = ['<i lang="pl">', '</i>'];

$site = null;
$only = [];
foreach (array_slice($argv, 1) as $a) {
    str_starts_with($a, '--site=') ? $site = rtrim(substr($a, 7), '/\\') : $only[] = $a;
}
$site ??= __DIR__ . '/../site';
define('SITE', $site);
require __DIR__ . '/../site/lib/languages.php';

final class Report
{
    /** @var array<string, list<string>> */
    public static array $found = [];
    public static int $mistakes = 0;

    public static function mistake(string $where, string $what): void
    {
        self::$mistakes++;
        self::$found[] = ['!', $where, $what];
    }

    public static function remark(string $where, string $what): void
    {
        self::$found[] = ['?', $where, $what];
    }
}

/** The beginning of a text, for messages; nothing in it can disturb the terminal. */
function short(string $s): string
{
    $s = (string) preg_replace_callback('/[\p{C}\p{Zl}\p{Zp}]/u', fn ($m) => '<' . code_point($m[0]) . '>', $s);
    return iconv_strlen($s, 'UTF-8') > 60 ? iconv_substr($s, 0, 57, 'UTF-8') . '…' : $s;
}

function code_point(string $char): string
{
    return sprintf('U+%04X', hexdec(bin2hex((string) iconv('UTF-8', 'UCS-4BE', $char))));
}

/** @return ?string the content of a file, when it can be a text at all */
function read_file(string $file, string $where): ?string
{
    if (is_link($file) || filesize($file) > 200_000) {
        Report::mistake($where, 'a link to another file, or much too large');
        return null;
    }
    $s = (string) file_get_contents($file);
    if (!preg_match('//u', $s)) {
        $line = 1;
        foreach (explode("\n", $s) as $i => $row) {
            if (!preg_match('//u', $row)) {
                $line = $i + 1;
                break;
            }
        }
        Report::mistake("$where:$line", 'not UTF-8: save the file as UTF-8 (without BOM)');
        return null;
    }
    if (str_starts_with($s, "\u{feff}")) {
        Report::mistake("$where:1", 'starts with a BOM: save the file as UTF-8 without BOM');
        return null;
    }
    return str_replace("\r\n", "\n", $s);
}

// ---- the file with texts, read without running it --------------------------

final class Trouble extends Exception
{
}

/**
 * <?php return ['key' => 'text', 'list' => ['text', …], …]; and comments.
 * Anything else is refused.
 */
final class Texts
{
    /** @var list<PhpToken> */
    private array $tokens;
    private int $at = 0;
    /** @var array<string, int> key.key.key => line */
    public array $lines = [];

    public function __construct(string $source)
    {
        $this->tokens = array_values(array_filter(PhpToken::tokenize($source), fn ($t) => !$t->is([T_WHITESPACE, T_COMMENT, T_DOC_COMMENT])));
    }

    public function read(): array
    {
        $this->expect(T_OPEN_TAG, '<?php');
        $this->expect(T_RETURN, 'return');
        $all = $this->value('');
        $this->expect(';', ';');
        if ($this->peek() !== null) {
            $this->refuse();
        }
        if (!is_array($all)) {
            throw new Trouble('no list of texts after return', 1);
        }
        return $all;
    }

    private function peek(): ?PhpToken
    {
        return $this->tokens[$this->at] ?? null;
    }

    private function expect(int|string $kind, string $name): void
    {
        $t = $this->tokens[$this->at++] ?? null;
        if (!$t?->is($kind)) {
            throw new Trouble($t ? "\"$name\" expected, there is " . short($t->text) : "the file ends too early, \"$name\" expected", $t->line ?? $this->last());
        }
    }

    private function last(): int
    {
        return $this->tokens ? end($this->tokens)->line : 1;
    }

    private function refuse(): never
    {
        $t = $this->peek();
        throw new Trouble($t ? 'only texts in quotes and lists of them may be here, there is ' . short($t->text) : 'the file ends too early', $t->line ?? $this->last());
    }

    private function value(string $path): string|array
    {
        $t = $this->peek();
        $this->lines[$path] = $t->line ?? $this->last();
        if ($t?->is(T_CONSTANT_ENCAPSED_STRING)) {
            $this->at++;
            return self::unquote($t->text);
        }
        $end = $t?->is('[') ? ']' : ($t?->is(T_ARRAY) ? ')' : null);
        if ($end === null || substr_count($path, '.') > 6) {
            $this->refuse();
        }
        $this->at++;
        if ($end === ')') {
            $this->expect('(', '(');
        }
        $list = [];
        while (!$this->peek()?->is($end)) {
            $key = null;
            $line = $this->peek()->line ?? 1;
            if (($this->tokens[$this->at + 1] ?? null)?->is(T_DOUBLE_ARROW)) {
                $k = $this->peek();
                $key = $k->is(T_LNUMBER) ? (int) $k->text : ($k->is(T_CONSTANT_ENCAPSED_STRING) ? self::unquote($k->text) : $this->refuse());
                $this->at += 2;
            }
            $key ??= count(array_filter(array_keys($list), 'is_int'));
            if (array_key_exists($key, $list)) {
                throw new Trouble("\"$key\" is here twice", $line);
            }
            $list[$key] = $this->value(ltrim("$path.$key", '.'));
            if ($this->peek()?->is(',')) {
                $this->at++;
            } elseif (!$this->peek()?->is($end)) {
                $next = $this->peek();
                throw new Trouble('a comma is missing' . ($next ? ' before ' . short($next->text) : '') . ', or a quotation mark inside a text needs \\ before it', $line);
            }
        }
        $this->at++;
        return $list;
    }

    private static function unquote(string $s): string
    {
        $inside = substr($s, 1, -1);
        if ($s[0] === "'") {
            return (string) preg_replace('/\\\\([\\\\\'])/', '$1', $inside);
        }
        return (string) preg_replace_callback('/\\\\(?:u\{([0-9a-f]{1,6})\}|(.))/is', fn ($m) => ($m[1] ?? '') !== ''
            ? (string) iconv('UCS-4BE', 'UTF-8', pack('N', hexdec($m[1])))
            : match ($m[2]) { 'n' => "\n", 't' => "\t", 'r' => "\r", '"', '\\', '$' => $m[2], default => $m[0] }, $inside);
    }
}

/** @return array{array, array<string, int>}|null */
function read_texts(string $file, string $where): ?array
{
    $source = read_file($file, $where);
    if ($source === null) {
        return null;
    }
    $texts = new Texts($source);
    try {
        return [$texts->read(), $texts->lines];
    } catch (Trouble $e) {
        Report::mistake("$where:{$e->getCode()}", $e->getMessage());
        return null;
    }
}

// ---- what every text must be like ------------------------------------------

/** Characters nobody sees, and letters of an alphabet that has no business in this language. */
function check_characters(string $s, string $lang, string $where): void
{
    // tabs and line ends too: no text has any. A no-break space is fine.
    if (preg_match('/[\p{Cc}\p{Cf}\p{Co}\p{Cn}\p{Zl}\p{Zp}\x{fffd}\x{115f}\x{1160}\x{3164}\x{ffa0}\x{034f}\x{2800}]/u', $s, $m)) {
        Report::mistake($where, 'a control or invisible character ' . code_point($m[0]) . ' in: ' . short($s));
    }
    $foreign = match ($lang) {
        'ru' => '\p{Greek}\p{Han}\p{Hiragana}\p{Katakana}\p{Hangul}\p{Arabic}\p{Hebrew}',
        'ja' => '\p{Greek}\p{Cyrillic}\p{Hangul}\p{Arabic}\p{Hebrew}',
        'zh' => '\p{Greek}\p{Cyrillic}\p{Hiragana}\p{Katakana}\p{Hangul}\p{Arabic}\p{Hebrew}',
        'ko' => '\p{Greek}\p{Cyrillic}\p{Hiragana}\p{Katakana}\p{Arabic}\p{Hebrew}',
        default => '\p{Greek}\p{Cyrillic}\p{Han}\p{Hiragana}\p{Katakana}\p{Hangul}\p{Arabic}\p{Hebrew}',
    };
    if (preg_match("/(?:(?=\p{L})[$foreign])+/u", $s, $m)) {
        Report::mistake($where, "letters of another alphabet \"$m[0]\" (" . code_point(iconv_substr($m[0], 0, 1, 'UTF-8')) . ') in: ' . short($s));
    }
    if ($lang === 'ru' && preg_match('/\p{L}*(?:\p{Cyrillic}[a-z]|[a-z]\p{Cyrillic})\p{L}*/iu', $s, $m)) {
        Report::mistake($where, "Latin and Cyrillic letters in one word: \"$m[0]\"");
    }
    if (preg_match('/^\s|\s$/u', $s)) {
        Report::mistake($where, 'a space at the beginning or the end of: ' . short($s));
    }
    if (str_contains($s, '  ')) {
        Report::mistake($where, 'two spaces in a row in: ' . short($s));
    }
}

/** Web and e-mail addresses written out in a text. */
function addresses(string $s): array
{
    preg_match_all('~(?:https?:)?//[^\s"\'<>)]+|\bwww\.[^\s"\'<>)]+|[\w.+-]+@[\w-]+\.[\w.-]+|\b[a-z0-9-]+\.(?:com|net|org|info|io|ru|cn|eu|biz|xyz|top|site|online|app|me|tv|link|click|download)\b|\b(?:javascript|data|vbscript):~i', $s, $m);
    return array_map(fn ($x) => rtrim(strtolower($x), '.,;/'), $m[0]);
}

/** @return list<string> sentences of some length, without tags, addresses and code */
function sentences(string $s): array
{
    $s = trim((string) preg_replace(['/`[^`]*`|\]\([^)]*\)|<[^>]*>|[*[\]]/', '~https?://\S+~', '/\s+/u'], ['', '', ' '], $s));
    return array_values(array_filter((array) preg_split('/(?<=[.!?:;。！？：])\s*(?=\S)/u', $s), fn ($x) => preg_match_all('/\b[a-z]{2,}\b/u', (string) $x) >= 4));
}

function check_untouched(string $s, string $english, string $lang, string $where): void
{
    if ($lang === 'en') {
        return;
    }
    if ($left = array_intersect(sentences($english), sentences($s))) {
        Report::mistake($where, 'still in English: ' . short(reset($left)));
    } elseif ($s === $english && !in_array($s, SAME, true) && preg_match('/\p{L}{2}/u', $s)) {
        Report::remark($where, "the same as in English: \"" . short($s) . '" (fine if your language says it this way)');
    }
}

/** Lists what is missing and what is too much. */
function compare(array $have, array $want, string $where, string $thing): void
{
    foreach (array_count_values($want) as $x => $times) {
        $n = count(array_keys($have, (string) $x, true));
        if ($n < $times) {
            Report::mistake($where, "$thing missing: $x" . ($times > 1 ? " ($n instead of $times)" : ''));
        }
    }
    foreach (array_count_values($have) as $x => $times) {
        $n = count(array_keys($want, (string) $x, true));
        if ($n < $times) {
            Report::mistake($where, "$thing that " . ($n ? "is in the English text only $n×" : 'is not in the English text') . ': ' . short((string) $x));
        }
    }
}

/** @return list<string> "1:s", "2:d": which value goes where */
function values(string $s, string $where, bool $report): array
{
    preg_match_all('/%(?:(\d+)\$)?([sd])/', str_replace('%%', '', $s), $m, PREG_SET_ORDER);
    $numbered = count(array_filter($m, fn ($x) => $x[1] !== ''));
    if ($report && $numbered && $numbered < count($m)) {
        Report::mistake($where, 'either number all the values (%1$s, %2$s) or none: ' . short($s));
    }
    $list = [];
    foreach ($m as $i => $x) {
        $list[] = ($x[1] !== '' ? $x[1] : $i + 1) . ":$x[2]";
    }
    sort($list);
    return $list;
}

function check_text(string $s, string $english, string $lang, string $where): void
{
    if (trim($s) === '') {
        Report::mistake($where, 'empty; the English text is: ' . short($english));
        return;
    }
    check_characters($s, $lang, $where);
    check_untouched($s, $english, $lang, $where);

    // %s, %d
    $want = values($english, $where, false);
    if (values($s, $where, true) !== $want) {
        preg_match_all('/%(?:\d+\$)?[sd]/', $english, $m);
        Report::mistake($where, $want ? 'has to contain ' . implode(' ', $m[0]) . ', the same kinds in the same order (another order: %2$s %1$s): ' . short($s)
            : 'no %s or %d is filled in here: ' . short($s));
    } elseif ($want && preg_match('/%(?!%|(?:\d+\$)?[sd])/', str_replace('%%', '', $s))) {
        Report::mistake($where, 'a percent sign has to be written %% here: ' . short($s));
    }

    if (preg_match('/&#?\w+;/', $s, $m) && !str_contains($english, $m[0])) {
        Report::mistake($where, "write the character itself instead of $m[0]: " . short($s));
    }

    // {mail}, {guide#first-start}
    $braces = '/\{[^{}]*\}|[{}]/';
    preg_match_all($braces, $s, $have);
    preg_match_all($braces, $english, $wanted);
    compare($have[0], $wanted[0], $where, 'word in braces');

    // <a href="…">, <code>
    $tags = '/<[^<>]*>?|>/';
    preg_match_all($tags, $s, $have);
    preg_match_all($tags, $english, $wanted);
    if ($lang === 'pl') {
        $wanted[0] = array_diff($wanted[0], array_diff(POLISH, $have[0]));
    }
    compare($have[0], $wanted[0], $where, 'tag');
    $open = [];
    foreach ($have[0] as $tag) {
        if (preg_match('~^</(\w+)>$~', $tag, $m)) {
            if (array_pop($open) !== $m[1]) {
                Report::mistake($where, "$tag closes something that is not open: " . short($s));
                break;
            }
        } elseif (preg_match('/^<(\w+)/', $tag, $m)) {
            $open[] = $m[1];
        }
    }
    if ($open && !array_diff($have[0], $wanted[0])) {
        Report::mistake($where, '<' . end($open) . '> is not closed: ' . short($s));
    }
    foreach (['a', 'code'] as $tag) {
        if (preg_match("~<{$tag}[^>]*>\s*</$tag>~", $s)) {
            Report::mistake($where, "nothing between <$tag> and </$tag>: " . short($s));
        }
    }
    $text = fn ($x) => (string) preg_replace('/<[^>]*>/', '', $x);
    if ($new = array_diff(addresses($text($s)), addresses($text($english)))) {
        Report::mistake($where, 'an address that is not in the English text: ' . short(reset($new)));
    }
    preg_match_all('~<code>(.*?)</code>~', $s, $have);
    preg_match_all('~<code>(.*?)</code>~', $english, $wanted);
    compare($have[1], $wanted[1], $where, 'name of a file');

    $length = (int) iconv_strlen($s, 'UTF-8');
    if ($length > 3 * iconv_strlen($english, 'UTF-8') + 40) {
        Report::mistake($where, "much longer than the English text ($length characters): " . short($s));
    }
}

/** @param array<string, int> $lines */
function check_structure(mixed $t, array $english, string $lang, string $file, array $lines, string $path = ''): int
{
    $count = 0;
    foreach ($english as $key => $e) {
        $name = ltrim("$path.$key", '.');
        $where = "$file:" . ($lines[$name] ?? $lines[$path] ?? 1) . " $name";
        if (!array_key_exists($key, $t)) {
            Report::mistake($where, 'missing' . (is_string($e) ? ': ' . short($e) : ' (a list)'));
        } elseif (is_array($e) !== is_array($t[$key])) {
            Report::mistake($where, is_array($e) ? 'has to be a list in [ ], as in en.php' : 'has to be one text, not a list');
        } elseif (is_array($e)) {
            $count += check_structure($t[$key], $e, $lang, $file, $lines, $name);
        } else {
            check_text($t[$key], $e, $lang, $where);
            $count++;
        }
    }
    foreach (array_diff_key($t, $english) as $key => $_) {
        $name = ltrim("$path.$key", '.');
        Report::mistake("$file:" . ($lines[$name] ?? 1) . " $name", is_int($key) ? 'one text more than in the English list' : 'there is no such key in en.php');
    }
    return $count;
}

// ---- the pages in Markdown ---------------------------------------------------

/**
 * A page cut into chapters: what must be the same in every language.
 *
 * @return list<array{line: int, level: int, heading: string, items: int, tables: list<int>, blocks: int, paragraphs: int, links: list<string>, code: list<string>, braces: list<string>, bold: int, texts: list<array{int, string}>}>
 */
function chapters(string $source, bool $polish): array
{
    $empty = ['items' => 0, 'tables' => [], 'blocks' => 0, 'paragraphs' => 0, 'links' => [], 'code' => [], 'braces' => [], 'bold' => 0, 'texts' => []];
    $all = [];
    $now = ['line' => 1, 'level' => 0, 'heading' => ''] + $empty;
    $inside = false; // a block of code
    $before = '';
    foreach (explode("\n", $source) as $i => $line) {
        // the line that leads to the other language is not a part of the page
        if (preg_match('/^\[[^\]]+\]\([\w.\/-]+\.md\)\s*$/', $line)) {
            continue;
        }
        if (str_starts_with($line, '```')) {
            $inside = !$inside;
            $now['blocks'] += $inside ? 1 : 0;
            $before = '`';
            continue;
        }
        if ($inside) {
            $now['code'][] = $line;
            continue;
        }
        if (trim($line) === '' || preg_match('/^\|[\s|:-]+$/', $line)) {
            $before = '';
            continue;
        }
        if (preg_match('/^(#+)\s*(.*)$/', $line, $m)) {
            $all[] = $now;
            $now = ['line' => $i + 1, 'level' => strlen($m[1]), 'heading' => $m[2]] + $empty;
            $line = $m[2];
        } elseif (preg_match('/^(?:[*-]|\d+\.) /', $line)) {
            $now['items']++;
        } elseif ($line[0] === '|') {
            $now['tables'][] = count(explode('|', trim($line, "| \t")));
        } elseif ($before === '') {
            $now['paragraphs']++;
        }
        $before = $line[0] ?? '';
        $now['texts'][] = [$i + 1, $line];
        // names in code may have a translated <word>: RadioPyra-<version>.exe
        preg_match_all('/`([^`]+)`/', $line, $m);
        array_push($now['code'], ...array_map(fn ($x) => preg_replace('/<[^>]+>/', '<…>', $x), $m[1]));
        $rest = (string) preg_replace('/`[^`]+`/', '', $line);
        preg_match_all('/\]\(([^)\s]+)\)/', $rest, $m);
        array_push($now['links'], ...array_map(fn ($x) => $polish ? preg_replace('/(?<=.)#.*/', '', $x) : $x, $m[1]));
        preg_match_all('/\{[^{}]*\}/', $rest, $m);
        array_push($now['braces'], ...$m[0]);
        $now['bold'] += intdiv(substr_count($rest, '**'), 2);
    }
    $all[] = $now;
    return $all;
}

function check_page(string $source, string $english, string $lang, string $file): void
{
    $have = chapters($source, $lang === 'pl');
    $want = chapters($english, $lang === 'pl');
    if (substr_count("\n" . $source, "\n```") % 2) {
        Report::mistake($file, 'a block of code that begins with ``` and does not end');
    }
    $outline = fn (array $all) => array_map(fn ($c) => str_repeat('#', $c['level']), array_slice($all, 1));
    if ($outline($have) !== $outline($want)) {
        foreach (array_slice($want, 1) as $i => $w) {
            $h = $have[$i + 1] ?? null;
            if ($h === null || $h['level'] !== $w['level']) {
                Report::mistake("$file:" . ($h['line'] ?? substr_count($source, "\n") + 1), 'heading ' . ($i + 1) . ' has to be "' . str_repeat('#', $w['level']) . ' …" (' . short($w['heading']) . '), there is '
                    . ($h ? '"' . str_repeat('#', $h['level']) . ' ' . short($h['heading']) . '"' : 'none'));
                break;
            }
        }
        if (count($have) > count($want)) {
            Report::mistake("$file:{$have[count($want)]['line']}", 'more headings than in the English page: ' . short($have[count($want)]['heading']));
        }
        return; // nothing else can be compared
    }
    foreach ($have as $i => $h) {
        $w = $want[$i];
        $where = "$file:{$h['line']}";
        $in = $h['heading'] === '' ? '' : ' in "' . short($h['heading']) . '"';
        if ($i > 0 && $h['heading'] === '') {
            Report::mistake($where, 'an empty heading; in English: ' . short($w['heading']));
        }
        foreach (['items' => 'points in lists', 'blocks' => 'blocks of code'] as $key => $name) {
            if ($h[$key] !== $w[$key]) {
                Report::mistake($where, "$h[$key] $name$in, the English page has $w[$key]");
            }
        }
        if ($h['tables'] !== $w['tables']) {
            Report::mistake($where, 'the table' . $in . ' has other rows or columns than the English one');
        }
        if ($h['paragraphs'] !== $w['paragraphs']) {
            Report::mistake($where, "$h[paragraphs] paragraphs$in, the English page has $w[paragraphs]");
        }
        if ($h['bold'] !== $w['bold']) {
            Report::remark($where, "$h[bold] texts in bold$in, the English page has $w[bold]");
        }
        compare($h['links'], $w['links'], $where, 'link' . $in);
        compare($h['code'], $w['code'], $where, 'text in ` `' . $in);
        compare($h['braces'], $w['braces'], $where, 'word in braces' . $in);

        $left = $lang === 'en' ? [] : sentences(implode(' ', array_column($w['texts'], 1)));
        $known = array_merge(...array_map(fn ($x) => addresses($x[1]), $w['texts']), ...[[]]);
        foreach ($h['texts'] as [$line, $text]) {
            $where = "$file:$line";
            // two spaces are the indent of a longer point, or a line end in Markdown
            check_characters(trim((string) preg_replace('/ {2,}/', ' ', $text)), $lang, $where);
            $plain = (string) preg_replace('/`[^`]*`/', '', $text);
            if (preg_match('~</?[a-z][^>]*>|<!--~i', $plain, $m)) {
                Report::mistake($where, 'HTML does not work here: ' . short($m[0]));
            }
            if (preg_match('/\]\s+\(|\[[^\]]*\]\([^)]*$|\[\]\(/u', $plain)) {
                Report::mistake($where, 'a broken link, it has to be [text](address): ' . short($plain));
            }
            if (substr_count($text, '`') % 2) {
                Report::mistake($where, 'an odd number of ` in: ' . short($text));
            }
            if ($new = array_diff(addresses($plain), $known)) {
                // a different chapter of a file we link to is not a new address
                $new = $lang === 'pl' ? array_diff(array_map(fn ($x) => preg_replace('/#.*/', '', $x), $new), $known) : $new;
                if ($new) {
                    Report::mistake($where, 'an address that is not in the English page: ' . short(reset($new)));
                }
            }
            if ($same = array_intersect(sentences($text), $left)) {
                Report::mistake($where, 'still in English: ' . short(reset($same)));
            }
        }
    }
}

/** @return list<string> ids of the chapters of an English page, as in lib/markdown.php */
function ids(string $english): array
{
    return array_map(fn ($c) => trim((string) preg_replace('/[^a-z0-9]+/', '-', strtolower($c['heading'])), '-'), array_slice(chapters($english, false), 2));
}

// ---- everything together -------------------------------------------------------

/** The page as its authors keep it (Polish and English), or its translation. */
function page_file(string $page, string $lang): string
{
    return match (true) {
        $page === 'guide' && $lang === 'pl' => REPOSITORY . '/docs/instrukcja.pl.md',
        $page === 'guide' && $lang === 'en' => REPOSITORY . '/docs/user-guide.en.md',
        $page === 'signing' && $lang === 'pl' => REPOSITORY . '/CODE_SIGNING_POLICY.pl.md',
        $page === 'signing' && $lang === 'en' => REPOSITORY . '/CODE_SIGNING_POLICY.md',
        $lang === 'pl' || $lang === 'en' => SITE . "/pages/$page.$lang.md",
        default => SITE . "/pages/$lang/$page.md",
    };
}

$english = read_texts(SITE . '/text/en.php', 'site/text/en.php');
if ($english === null) {
    echo implode("\n", array_map(fn ($x) => implode(' ', $x), Report::$found)), "\n";
    exit(1);
}
$pages = [];
foreach (TRANSLATED_PAGES as $page) {
    $pages[$page] = (string) read_file(page_file($page, 'en'), "$page (English)");
}
// links from the texts into the pages: the chapter has to exist
array_walk_recursive($english[0], function (string $s) use ($pages): void {
    preg_match_all('/\{(\w+)#([^}]*)\}/', $s, $m, PREG_SET_ORDER);
    foreach ($m as [$token, $page, $id]) {
        if (!in_array($id, ids($pages[$page] ?? ''), true)) {
            Report::mistake('site/text/en.php', "$token: the English page has no such chapter; it has " . implode(', ', ids($pages[$page] ?? '')));
        }
    }
});

$codes = $only;
if (!$codes) {
    foreach (glob(SITE . '/text/*') ?: [] as $file) {
        $codes[] = basename($file, '.php');
    }
    foreach (glob(SITE . '/pages/*', GLOB_ONLYDIR) ?: [] as $folder) {
        $codes[] = basename($folder);
    }
    $codes = array_unique($codes);
}
foreach ($codes as $lang) {
    $before = Report::$mistakes;
    $done = [];
    if (!isset(LANGUAGES[$lang])) {
        Report::mistake("site/text/$lang", 'not a language from site/lib/languages.php: ' . implode(', ', array_keys(LANGUAGES)));
        continue;
    }
    $file = "site/text/$lang.php";
    if (!is_file(SITE . "/text/$lang.php")) {
        Report::mistake($file, 'missing: without it the language is not on the site');
    } elseif ($t = read_texts(SITE . "/text/$lang.php", $file)) {
        $done[] = check_structure($t[0], $english[0], $lang, $file, $t[1]) . ' texts';
        foreach (['title' => 65, 'description' => 165] as $key => $most) {
            $n = is_string($t[0][$key] ?? null) ? preg_match_all('/./us', $t[0][$key]) + preg_match_all('/[\p{Han}\p{Hiragana}\p{Katakana}\p{Hangul}]/u', $t[0][$key]) : 0;
            if ($n > $most) {
                Report::remark("$file:{$t[1][$key]} $key", "long: $n characters, search engines show about $most (Chinese, Japanese and Korean ones count twice)");
            }
        }
    }
    foreach (TRANSLATED_PAGES as $page) {
        $path = page_file($page, $lang);
        $name = str_starts_with($path, SITE) ? 'site' . substr($path, strlen(SITE)) : substr($path, strlen(REPOSITORY) + 1);
        if (!is_file($path)) {
            Report::remark($name, 'missing: the page will show the English text');
        } elseif (($source = read_file($path, $name)) !== null) {
            check_page($source, $pages[$page], $lang, $name);
            $done[] = $page;
        }
    }
    foreach (glob(SITE . "/pages/$lang/*") ?: [] as $extra) {
        if (!in_array(basename($extra), array_map(fn ($p) => "$p.md", TRANSLATED_PAGES), true)) {
            Report::mistake("site/pages/$lang/" . basename($extra), 'only guide.md, privacy.md and signing.md belong here');
        }
    }
    $n = Report::$mistakes - $before;
    echo "$lang: ", $n ? "$n mistake" . ($n > 1 ? 's' : '') : 'good', ' (', implode(', ', $done), ")\n";
}
foreach (Report::$found as [$mark, $where, $what]) {
    echo "$mark $where: $what\n";
}
exit(Report::$mistakes ? 1 : 0);
