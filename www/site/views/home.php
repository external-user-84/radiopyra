<?php
$h = $t['hero'];
$s = $t['stations'];
$f = $t['features'];
$file = $system ? ($release['files'][$system] ?? null) : null;
$window = [480, 760, 1482];
// a headline longer than the Polish one is set smaller, in steps
$long = (int) (max(array_map(mb_strwidth(...), $h['head'])) * ($lang === 'ru' ? 1.25 : 1)); // the system's letters are wider
$fit = $long > 22 ? ' class="fit-' . min(5, intdiv($long - 19, 4)) . '"' : '';
?>
<section class="hero">
  <div class="container hero-row">
    <h1<?= $fit ?>><span><?= e($h['head'][0]) ?></span> <span><?= e($h['head'][1]) ?></span></h1>
    <div class="hero-text">
      <p class="lead"><?= e($h['text']) ?></p>
      <p class="hero-buttons">
        <a class="btn btn-dark btn-lg" href="<?= e($file['url'] ?? '#pobierz') ?>"><?= icon($file ? ['windows' => 'windows', 'linux' => 'tux', 'macos' => 'apple'][$system] : 'download') ?><?= e($h['button'][$file ? $system : '']) ?></a>
        <a class="btn btn-quiet btn-lg" href="<?= REPO ?>"><?= icon('github') ?><?= e($h['source']) ?></a>
      </p>
      <p class="hero-note"><?= e($file ? sprintf($h['note'], $release['version'], number($file['size'] / 1e6, $lang)) : $h['note_plain']) ?></p>
    </div>
    <div class="hero-scene">
      <button class="poke" type="button" data-act="poke"><?= pyra('hero-pyra') ?><span class="visually-hidden"><?= e($h['poke']) ?></span></button>
      <div class="hero-window"><?= themed_picture('window', $lang, $h['window'], 1482, 1146, $window, '(max-aspect-ratio: 1/1) 112vw, (min-width: 1200px) 740px, (min-width: 768px) 60vw, 112vw', 'fetchpriority="high"') ?></div>
    </div>
  </div>
</section>

<section id="stacje" class="stations">
  <div class="container">
    <h2><?= e($s['head']) ?></h2>
<?php if ($db): ?>
    <p class="lead"><?= e(sentence($s['text'], number($db['count'], $lang), number($db['countries'], $lang), date('Ymd') === date('Ymd', $db['built']) ? $s['today'] : sprintf($s['earlier'], day(date('c', $db['built']), $lang)), clock($db['built'], $lang))) ?></p>
<?php endif ?>
    <form class="search" action="<?= url('home', $lang) ?>#stacje" method="get" role="search" data-parts="<?= url('stations', $lang) ?>">
      <label for="q"><?= e($s['label']) ?></label>
      <div class="search-row">
        <input class="form-control" id="q" name="q" type="search" maxlength="80" autocomplete="off" autocapitalize="off" spellcheck="false" enterkeyhint="search" value="<?= e($q) ?>">
        <button class="btn btn-dark" type="submit"><?= icon('search') ?><span><?= e($s['search']) ?></span></button>
        <button class="btn btn-amber js-only" type="button" data-act="random"><?= icon('shuffle') ?><span><?= e($s['random']) ?></span></button>
      </div>
      <p class="examples"><?= e($s['try']) ?>
<?php foreach ($s['examples'] as $x): ?>
        <a href="?q=<?= rawurlencode($x) ?>#stacje" data-q="<?= e($x) ?>" rel="nofollow"><?= e($x) ?></a>
<?php endforeach ?>
      </p>
    </form>
    <div class="results"><?= render('stations', get_defined_vars()) ?></div>
    <p class="aside"><?= e($s['note']) ?></p>
  </div>
</section>

<section id="funkcje" class="features">
  <div class="strip">
    <div class="container strip-row">
      <h2 data-in><?= e($f['head']) ?></h2>
      <div class="strip-text" data-in><h3><?= e($f['compact'][0]) ?></h3><p><?= e($f['compact'][1]) ?></p></div>
      <div class="strip-picture"><?= picture('compact-%s-dark', $lang, $f['compact'][2], 1482, 408, $window, '(min-width: 1200px) 900px, 96vw') ?></div>
    </div>
  </div>
  <div class="pair-band"><div class="container pair">
    <div class="pair-a">
      <div data-in><?= picture('recording-%s-light', $lang, $f['recording'][2], 1248, 1012, [480, 760, 1248], '(min-width: 992px) 620px, 92vw') ?></div>
      <h3 data-in><?= e($f['recording'][0]) ?></h3>
      <p data-in><?= e($f['recording'][1]) ?></p>
    </div>
    <div class="pair-b">
      <h3 data-in><?= e($f['equalizer'][0]) ?></h3>
      <p data-in><?= e($f['equalizer'][1]) ?></p>
      <div data-in><?= picture('equalizer-%s-light', $lang, $f['equalizer'][2], 1092, 858, [400, 700, 1092], '(min-width: 992px) 440px, 86vw') ?></div>
    </div>
  </div></div>
  <div class="container themes">
    <div class="themes-text">
      <h3 data-in><?= e($f['themes'][0]) ?></h3>
      <p data-in><?= e($f['themes'][1]) ?></p>
    </div>
    <div class="compare" data-in>
      <?= picture('window-%s-light', $lang, $f['themes'][3], 1482, 1146, $window, '(min-width: 992px) 640px, 92vw') ?>
      <?= picture('window-%s-dark', $lang, '', 1482, 1146, $window, '(min-width: 992px) 640px, 92vw') ?>
      <input class="form-range js-only" type="range" min="0" max="100" value="50" data-act="compare" aria-label="<?= e($f['themes'][2]) ?>">
    </div>
  </div>
  <div class="container more">
    <h3 class="more-head" data-in><?= e($f['more']) ?></h3>
    <dl>
<?php foreach ($f['list'] as [$name, $about]): ?>
      <div data-in><dt><?= e($name) ?></dt><dd><?= e($about) ?></dd></div>
<?php endforeach ?>
    </dl>
  </div>
</section>

<section class="radiosure">
  <div class="container">
    <h2 data-in><?= e($t['radiosure']['head']) ?></h2>
    <p class="statement" data-in><?= e($t['radiosure']['text']) ?></p>
  </div>
</section>

<section class="light">
  <div class="container light-row">
    <h2 data-in><?= e($t['light']['head']) ?></h2>
    <p class="light-big" data-in><strong><?= str_replace(' ', "\u{a0}", e($t['light']['big'][0])) ?></strong> <span><?= e($t['light']['big'][1]) ?></span></p>
    <ul>
<?php foreach ($t['light']['rest'] as [$value, $about]): ?>
      <li data-in><strong><?= str_replace(' ', "\u{a0}", e($value)) ?></strong> <span><?= e($about) ?></span></li>
<?php endforeach ?>
    </ul>
    <p class="aside"><?= e($t['light']['note']) ?></p>
  </div>
</section>

<section id="prywatnosc" class="privacy">
  <div class="container">
    <h2 data-in><?= e($t['privacy']['head']) ?></h2>
    <p class="lead" data-in><?= e($t['privacy']['text']) ?></p>
    <table class="places" data-in>
      <thead><tr><?php foreach ($t['privacy']['columns'] as $c): ?><th scope="col"><?= e($c) ?></th><?php endforeach ?></tr></thead>
      <tbody>
<?php foreach ($t['privacy']['rows'] as [$where, $why, $off]): ?>
        <tr><th scope="row"><?= e($where) ?></th><td><?= e($why) ?></td><td data-label="<?= e($t['privacy']['columns'][2]) ?>"><?= e($off) ?></td></tr>
<?php endforeach ?>
      </tbody>
    </table>
    <p><a href="<?= url('privacy', $lang) ?>"><?= e($t['privacy']['more']) ?></a></p>
  </div>
</section>

<section class="story">
  <div class="container story-row">
    <button class="poke" type="button" data-act="poke"><?= pyra('story-pyra') ?><span class="visually-hidden"><?= e($h['poke']) ?></span></button>
    <div>
      <h2 data-in><?= e($t['story']['head']) ?></h2>
<?php foreach ($t['story']['text'] as $p): ?>
      <p data-in><?= $p ?></p>
<?php endforeach ?>
    </div>
  </div>
</section>

<section id="pobierz" class="download">
  <div class="container">
    <h2 data-in><?= e($t['download']['head']) ?></h2>
    <p class="lead" data-in><?= e($release['version'] ? sentence($t['download']['text'], $release['version'], day($release['date'], $lang)) : $t['download']['soon']) ?><?= $release['beta'] ? ' ' . e($t['download']['beta']) : '' ?></p>
    <?= render('files', get_defined_vars()) ?>
  </div>
</section>

<section id="pytania" class="faq">
  <div class="container faq-row">
    <h2 data-in><?= e($t['faq']['head']) ?></h2>
    <div>
<?php foreach ($t['faq']['list'] as [$question, $answer]): ?>
      <details class="ask">
        <summary><h3><?= e($question) ?></h3></summary>
        <div><p><?= $answer ?></p></div>
      </details>
<?php endforeach ?>
    </div>
  </div>
</section>
