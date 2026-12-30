<?php
$found = stations_search($q, $lang);
$s = $t['stations'];
?>
<p class="found" role="status"><?= e(stations_db() === null ? $s['offline'] : ($q === '' ? $s['popular'] : ($found['total'] ? sprintf($s['found'], number($found['total'], $lang)) : $s['none']))) ?></p>
<ul class="station-list">
<?php foreach ($found['rows'] as $r): ?>
  <li>
<?php if ($r['plays']): ?>
    <button class="play" type="button" data-url="<?= e($r['url']) ?>" data-name="<?= e($r['name']) ?>"><?= icon('play-fill') ?><?= icon('stop-fill') ?><span class="visually-hidden"><?= e(sprintf($s['play'], $r['name'])) ?></span></button>
<?php else: ?>
    <span class="play off"><?= icon('pc-display') ?></span>
<?php endif ?>
    <div><strong><?= e($r['name']) ?></strong><span><?= e(station_facts($r, $lang, $s['rate'])) ?><?= $r['plays'] ? '' : ', ' . e($s['only_app']) ?></span></div>
  </li>
<?php endforeach ?>
</ul>
