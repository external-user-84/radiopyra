<?php
$known = isset(PAGES[$page]);
$here = $known ? $page : 'home';
$home = $page === 'home' ? '' : url('home', $lang);
// an English text in a translated frame is for search engines the English page
$written = $written ?? $lang;
$address = BASE . url($here, $written);
$versions = $known && $written === $lang ? written_in($page) : [];
$og = fn ($code) => LANGUAGES[$code]['locale'];
// no automatic switching: a line that says the page exists in the visitor's language
$visitor = $page === 'home' ? visitor_language() : null;
$hint = $visitor !== null && $visitor !== $lang ? texts($visitor) : null;
// long words in the menu: it folds into the button on wider screens too, or on all
$letters = mb_strwidth(implode('', $t['nav']) . $t['guide'] . $t['get']) * ($lang === 'ru' ? 1.08 : 1);
$long = $letters > 78 ? ' longest' : ($letters > 54 ? ' long' : '');
?>
<!doctype html>
<html lang="<?= LANGUAGES[$lang]['html'] ?>">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title><?= e($title) ?></title>
<meta name="description" content="<?= e($description) ?>">
<script><?= theme_script() ?></script>
<link rel="preload" href="<?= asset('big-latin.woff2') ?>" as="font" type="font/woff2" crossorigin>
<?php if ($lang !== 'ru'): // Cyrillic is set in the system's typeface, see site.scss ?>
<link rel="preload" href="<?= asset('text-latin.woff2') ?>" as="font" type="font/woff2" crossorigin>
<?php endif ?>
<link rel="stylesheet" href="<?= asset('site.css') ?>">
<script src="<?= asset('site.js') ?>" defer></script>
<?php if ($known): ?>
<meta name="robots" content="max-image-preview:large">
<link rel="canonical" href="<?= $address ?>">
<?php foreach ($versions as $code): ?>
<link rel="alternate" hreflang="<?= LANGUAGES[$code]['html'] ?>" href="<?= BASE . url($page, $code) ?>">
<?php endforeach ?>
<?php if ($versions): ?>
<link rel="alternate" hreflang="x-default" href="<?= BASE . url($page, 'en') ?>">
<?php endif ?>
<?php else: ?>
<meta name="robots" content="noindex">
<?php endif ?>
<link rel="icon" href="/favicon.ico" sizes="32x32">
<link rel="icon" href="/icon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<link rel="manifest" href="/site.webmanifest">
<meta name="theme-color" content="#f7b54b" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#2b0e03" media="(prefers-color-scheme: dark)">
<meta property="og:type" content="website">
<meta property="og:site_name" content="RadioPyra">
<meta property="og:title" content="<?= e($title) ?>">
<meta property="og:description" content="<?= e($description) ?>">
<meta property="og:url" content="<?= $address ?>">
<meta property="og:image" content="<?= BASE . asset_in('og-%s.jpg', $lang) ?>">
<meta property="og:image:width" content="1280">
<meta property="og:image:height" content="640">
<meta property="og:locale" content="<?= $og($written) ?>">
<?php foreach (array_diff($versions, [$lang]) as $code): ?>
<meta property="og:locale:alternate" content="<?= $og($code) ?>">
<?php endforeach ?>
<meta property="og:image:alt" content="<?= e(implode(' ', $t['hero']['head'])) ?>">
<meta name="twitter:card" content="summary_large_image">
<?= structured_data(get_defined_vars()) ?>
</head>
<body class="page-<?= $page ?>">
<a class="skip" href="#tresc"><?= e($t['skip']) ?></a>
<?php if ($hint): ?>
<aside class="hint" lang="<?= LANGUAGES[$visitor]['html'] ?>" aria-label="<?= e($hint['language']) ?>"><?= e($hint['hint']['text']) ?> <a href="<?= url('home', $visitor) ?>" hreflang="<?= LANGUAGES[$visitor]['html'] ?>"><?= e($hint['hint']['link']) ?></a></aside>
<?php endif ?>
<header class="top<?= $long ?>">
  <div class="container top-row">
    <a class="brand" href="<?= $home ?: '#tresc' ?>"><?= pyra('small still') ?><span>RadioPyra</span></a>
    <button class="tool menu-button" type="button" aria-expanded="false" aria-controls="menu"><?= icon('list') ?><span class="visually-hidden"><?= e($t['menu']) ?></span></button>
    <nav id="menu" class="menu" aria-label="<?= e($t['nav_label']) ?>">
      <ul>
<?php foreach ($t['nav'] as $id => $label): ?>
        <li><a href="<?= $home ?>#<?= $id ?>"><?= e($label) ?></a></li>
<?php endforeach ?>
        <li><a href="<?= url('guide', $lang) ?>"<?= $page === 'guide' ? ' aria-current="page"' : '' ?>><?= e($t['guide']) ?></a></li>
      </ul>
    </nav>
    <div class="tools">
      <details class="langs">
        <summary title="<?= e($t['language']) ?>"><i class="flag flag-<?= LANGUAGES[$lang]['flag'] ?>"></i><span class="visually-hidden"><?= e($t['language']) ?> </span><?= strtoupper($lang) ?></summary>
        <div><ul>
<?php foreach (languages() as $code): $l = LANGUAGES[$code]; ?>
          <li><a href="<?= url($here, $code) ?>" hreflang="<?= $l['html'] ?>" lang="<?= $l['html'] ?>"<?= $code === $lang ? ' aria-current="true"' : '' ?>><i class="flag flag-<?= $l['flag'] ?>"></i><?= $l['name'] ?></a></li>
<?php endforeach ?>
        </ul></div>
      </details>
      <button class="tool js-only" type="button" data-act="motion" aria-pressed="false" title="<?= e($t['motion']) ?>"><?= icon('pause-fill') ?><?= icon('play-fill') ?><span class="visually-hidden"><?= e($t['motion']) ?></span></button>
      <button class="tool js-only" type="button" data-act="theme" aria-pressed="false" title="<?= e($t['theme']) ?>"><?= icon('moon-fill') ?><?= icon('sun-fill') ?><span class="visually-hidden"><?= e($t['theme']) ?></span></button>
      <a class="btn btn-dark btn-get" href="<?= $page === 'home' ? '#pobierz' : url('download', $lang) ?>"><?= e($t['get']) ?></a>
    </div>
  </div>
</header>
<main id="tresc" tabindex="-1">
<?= $body ?>
</main>
<footer class="foot">
  <div class="container">
    <nav aria-label="<?= e($t['footer']['label']) ?>">
      <ul>
        <li><a href="<?= url('download', $lang) ?>"><?= e($t['get']) ?></a></li>
        <li><a href="<?= url('guide', $lang) ?>"><?= e($t['guide']) ?></a></li>
        <li><a href="<?= url('changelog', $lang) ?>"><?= e($t['pages']['changelog']['title']) ?></a></li>
        <li><a href="<?= url('privacy', $lang) ?>"><?= e($t['pages']['privacy']['title']) ?></a></li>
        <li><a href="<?= url('signing', $lang) ?>"><?= e($t['pages']['signing']['title']) ?></a></li>
        <li><a href="<?= REPO ?>"><?= e($t['hero']['source']) ?></a></li>
        <li><a href="<?= REPO ?>/issues/new/choose"><?= e($t['footer']['issues']) ?></a></li>
      </ul>
    </nav>
    <div class="foot-text">
      <p><?= e($t['footer']['mail']) ?> <?= mail_link() ?></p>
      <p><?= e($t['footer']['cookies']) ?></p>
      <p><?= e($t['footer']['text']) ?></p>
      <p><?= e($t['footer']['thanks']) ?></p>
    </div>
    <?= pyra('foot-pyra') ?>
  </div>
  <button class="btn btn-dark to-top js-only" type="button" data-act="up" title="<?= e($t['up']) ?>"><?= icon('arrow-up') ?><span class="visually-hidden"><?= e($t['up']) ?></span></button>
</footer>
<?php if ($page === 'home'): ?>
<section class="player" aria-label="<?= e($t['player']['label']) ?>" hidden data-loading="<?= e($t['player']['loading']) ?>" data-playing="<?= e($t['player']['playing']) ?>" data-failed="<?= e($t['player']['failed']) ?>" data-drawing="<?= e($t['player']['drawing']) ?>">
  <div class="container player-row">
    <?= pyra('player-pyra') ?>
    <div class="player-text"><strong class="player-name"></strong><span class="player-state" role="status"></span></div>
    <div class="bars" aria-hidden="true"><?= str_repeat('<i></i>', 24) ?></div>
    <label class="player-volume"><?= icon('volume-up-fill') ?><span class="visually-hidden"><?= e($t['player']['volume']) ?></span><input type="range" class="form-range" min="0" max="100" value="80"></label>
    <button class="btn btn-light" type="button" data-act="stop"><?= icon('stop-fill') ?><?= e($t['player']['stop']) ?></button>
  </div>
</section>
<?php endif ?>
</body>
</html>
