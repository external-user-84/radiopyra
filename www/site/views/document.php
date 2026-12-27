<section class="page-head"><div class="container"><h1><?= e($t['pages'][$page]['title']) ?></h1></div></section>
<div class="container doc-row<?= count($doc['sections']) > 3 ? ' with-contents' : '' ?>">
<?php if (count($doc['sections']) > 3): ?>
  <nav class="contents" aria-label="<?= e($t['pages']['contents']) ?>">
    <p><?= e($t['pages']['contents']) ?></p>
    <ul>
<?php foreach ($doc['sections'] as $id => $label): ?>
      <li><a href="#<?= $id ?>"><?= e($label) ?></a></li>
<?php endforeach ?>
    </ul>
  </nav>
<?php endif ?>
  <article class="doc">
<?= $lang === 'pl' ? no_orphans($doc['html']) : $doc['html'] ?>
  </article>
</div>
