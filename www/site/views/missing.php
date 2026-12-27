<?php $m = $t['missing'] ?>
<section class="page-head missing"><div class="container">
  <div class="missing-text">
    <h1><?= e($m[$code]['title']) ?></h1>
    <p class="lead"><?= e($m[$code]['text']) ?></p>
    <ul>
      <li><a href="<?= url('home', $lang) ?>"><?= e($m['home']) ?></a></li>
      <li><a href="<?= url('download', $lang) ?>"><?= e($t['download']['head']) ?></a></li>
      <li><a href="<?= url('guide', $lang) ?>"><?= e($t['guide']) ?></a></li>
    </ul>
  </div>
  <div class="missing-code" role="img" aria-label="<?= e(sprintf($m['code'], $code)) ?>"><?= intdiv($code, 100) ?><?= pyra('mood ' . ($code === 403 ? 'guard' : 'lost'), $code === 403 ? 'guard' : 'lost') ?><?= $code % 10 ?></div>
</div></section>
<div class="dial"><div class="container"><div class="dial-scale at-<?= $code ?>">
<?php foreach ($m['scale'] as $number => $name): ?>
<?php if ($number === 200): ?>
  <a class="on-200" href="<?= url('home', $lang) ?>"><span class="visually-hidden"><?= e($m['home']) ?>: </span><b>200</b> <span><?= e($name) ?></span></a>
<?php else: ?>
  <span class="on-<?= $number ?><?= $number === $code ? ' now' : '' ?>" aria-hidden="true"><b><?= $number ?></b> <span><?= e($name) ?></span></span>
<?php endif ?>
<?php endforeach ?>
  <i class="needle"></i>
</div></div></div>
