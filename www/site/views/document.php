<?php $foreign = $written === $lang ? '' : ' lang="' . LANGUAGES[$written]['html'] . '"' ?>
<section class="page-head"><div class="container"><h1><?= e($t['pages'][$page]['title']) ?></h1><?php if ($foreign): ?><p class="lead"><?= e($t['pages']['only_english']) ?></p><?php endif ?></div></section>
<div class="container doc-row<?= count($doc['sections']) > 3 ? ' with-contents' : '' ?>">
<?php if (count($doc['sections']) > 3): ?>
  <nav class="contents" aria-label="<?= e($t['pages']['contents']) ?>">
    <p><?= e($t['pages']['contents']) ?></p>
    <ul<?= $foreign ?>>
<?php foreach ($doc['sections'] as $id => $label): ?>
      <li><a href="#<?= $id ?>"><?= e(typography($label, $written)) ?></a></li>
<?php endforeach ?>
    </ul>
  </nav>
<?php endif ?>
  <article class="doc"<?= $foreign ?>>
<?= fill_in(typography($doc['html'], $written), $lang) ?>
  </article>
</div>
