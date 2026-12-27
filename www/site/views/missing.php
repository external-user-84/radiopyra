<section class="page-head missing"><div class="container">
  <div>
    <h1><?= e($t['missing']['title']) ?></h1>
    <p class="lead"><?= e($t['missing']['text']) ?></p>
    <ul>
      <li><a href="<?= url('home', $lang) ?>"><?= e($t['missing']['home']) ?></a></li>
      <li><a href="<?= url('download', $lang) ?>"><?= e($t['download']['head']) ?></a></li>
      <li><a href="<?= url('guide', $lang) ?>"><?= e($t['guide']) ?></a></li>
    </ul>
  </div>
  <?= pyra('missing-pyra') ?>
</div></section>
