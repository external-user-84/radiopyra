<?php
// the files of the newest release; the visitor's system comes first
$d = $t['download'];
$h = $page === 'download' ? 'h2' : 'h3';
$kinds = array_keys($d['files']);
if ($system !== null) {
    usort($kinds, fn ($a, $b) => ($b === $system) <=> ($a === $system));
}
?>
<?php if ($release['files']): ?>
<ul class="files">
<?php foreach ($kinds as $kind): if (!isset($release['files'][$kind])) { continue; } $f = $release['files'][$kind]; [$name, $about] = $d['files'][$kind]; ?>
  <li<?= $kind === $system ? ' class="yours"' : '' ?>>
    <span class="file-icon"><?= icon(['windows' => 'windows', 'portable' => 'usb-drive-fill', 'linux' => 'tux', 'macos' => 'apple'][$kind]) ?></span>
    <div class="file-text"><<?= $h ?>><?= e($name) ?><?php if ($kind === $system): ?> <small><?= e($d['yours']) ?></small><?php endif ?></<?= $h ?>><p><?= e($about) ?></p>
<?php if ($f['scan']): ?>
      <p class="scan"><a href="https://www.virustotal.com/gui/file/<?= e($f['sha256']) ?>">VirusTotal: <?= e(sprintf($d[$f['scan']['bad'] ? 'scan' : 'scan_clean'], $f['scan']['bad'], $f['scan']['of'])) ?></a>, <?= e(day($f['scan']['date'], $lang)) ?></p>
<?php endif ?>
    </div>
    <a class="btn <?= $kind === $system ? 'btn-amber' : 'btn-dark' ?>" href="<?= e($f['url']) ?>"><?= icon('download') ?><span><?= e($d['verb']) ?><span class="visually-hidden">: <?= e($name) ?>,</span> <?= str_replace(' ', "\u{a0}", e(sprintf($d['size'], number($f['size'] / 1e6, $lang)))) ?></span></a>
  </li>
<?php endforeach ?>
</ul>
<?php endif ?>
<p class="files-all"><a href="<?= REPO ?>/releases"><?= e($d['all']) ?></a></p>
<details class="ask">
  <summary><<?= $h ?>><?= e($d['warn']['head']) ?></<?= $h ?>></summary>
  <div>
<?php foreach ($d['warn']['text'] as $p): ?>
    <p><?= e($p) ?></p>
<?php endforeach ?>
    <p><a href="<?= url('signing', $lang) ?>"><?= e($d['warn']['link']) ?></a></p>
  </div>
</details>
<?php if (array_filter(array_column($release['files'], 'sha256'))): ?>
<details class="ask">
  <summary><<?= $h ?>><?= e($d['sums']['head']) ?></<?= $h ?>></summary>
  <div>
    <p><?= e($d['sums']['text']) ?></p>
    <dl class="sums">
<?php foreach ($release['files'] as $f): ?>
      <dt><?= e($f['name']) ?></dt><dd><code><?= e($f['sha256']) ?></code></dd>
<?php endforeach ?>
    </dl>
  </div>
</details>
<?php endif ?>
