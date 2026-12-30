<?php $d = $t['download']; ?>
<section class="page-head"><div class="container">
  <h1><?= e($d['head']) ?></h1>
  <p class="lead"><?= e($release['version'] ? sentence($d['text'], $release['version'], day($release['date'], $lang)) : $d['soon']) ?><?= $release['beta'] ? ' ' . e($d['beta']) : '' ?></p>
</div></section>
<section class="band"><div class="container"><?= render('files', get_defined_vars()) ?></div></section>
