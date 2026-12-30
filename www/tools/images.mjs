// Pictures for the README files and the website, from raw window captures:
//   node tools/images.mjs <folder with captures>
// The captures are of the inside of the window, without its title bar, named
//   okno-<code>-jasny-0.png          the main window, light
//   okno-<code>-ciemny-0.png         the main window, dark
//   maly-<code>-ciemny-0.png         folded into a strip, dark
//   korektor-<code>-jasny-1.png      equalizer, custom settings
//   nagrywanie-<code>-jasny-1.png    options, the page about recording
// Every language found in the folder gets its pictures; one that is not there
// is left out (the website then shows the English one).
// Needs Chrome or Edge (CHROME=path) and writes PNG files to www/tools/out/;
// tools/site_images.py turns them into the pictures of the website, and
// tools/webp.py into those of the README files.
import { readFileSync, readdirSync, mkdirSync, existsSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import puppeteer from 'puppeteer-core';

const here = dirname(fileURLToPath(import.meta.url));
const shots = resolve(process.argv[2]);
const out = resolve(here, 'out');
mkdirSync(out, { recursive: true });
const chrome = [process.env.CHROME, 'C:/Program Files/Google/Chrome/Application/chrome.exe', '/usr/bin/google-chrome']
  .find((p) => p && existsSync(p));

const data = (file, type) => `data:${type};base64,${readFileSync(file).toString('base64')}`;
const shot = (name) => data(resolve(shots, `${name}.png`), 'image/png');
const pyraFile = resolve(here, '../../assets/brand/radiopyra.svg');
const pyra = data(pyraFile, 'image/svg+xml');
// on a dark ground the antenna, its waves and the outline need a lighter brown;
// the face (after the body's skin) stays dark
const [outline, face] = readFileSync(pyraFile, 'utf8').split(/(?=<path fill="#f4b349")/);
const pyraDark = `data:image/svg+xml;base64,${Buffer.from(outline.replaceAll('#531802', '#c9772e') + face).toString('base64')}`;
const font = (dir, file) => data(resolve(here, `../node_modules/@fontsource-variable/${dir}/files/${file}`), 'font/woff2');

const css = `
@font-face{font-family:Big;src:url(${font('radio-canada-big', 'radio-canada-big-latin-wght-normal.woff2')});font-weight:400 700}
@font-face{font-family:Big;src:url(${font('radio-canada-big', 'radio-canada-big-latin-ext-wght-normal.woff2')});font-weight:400 700;unicode-range:U+0100-02BA}
*{box-sizing:border-box;margin:0}
body{font-family:Big,"Segoe UI",sans-serif;background:transparent}
:lang(ja) body{font-family:Big,"Yu Gothic UI",Meiryo,"Noto Sans CJK JP",sans-serif}
:lang(zh) body{font-family:Big,"Microsoft YaHei UI","Noto Sans CJK SC",sans-serif}
:lang(ko) body{font-family:Big,"Malgun Gothic","Noto Sans CJK KR",sans-serif;word-break:keep-all}
.win{border-radius:9px;overflow:hidden;background:var(--w);box-shadow:0 0 0 1px var(--e)}
.bar{height:32px;display:flex;align-items:center;gap:9px;padding-left:12px;font-size:12px;font-family:"Segoe UI","Yu Gothic UI","Microsoft YaHei UI","Malgun Gothic",sans-serif;color:var(--t);background:var(--b)}
.bar img{height:18px}.bar span{flex:1}
.bar svg{width:46px;height:32px;stroke:var(--t);fill:none;stroke-width:1}
.win>img{display:block;width:100%}
.light{--w:#fff;--b:#f3f3f3;--t:#1b1b1b;--e:#0003}.dark{--w:#1f1f1f;--b:#202020;--t:#f0f0f0;--e:#fff3}`;

const windowHtml = (name, width, title, theme) => `<div class="win ${theme}" style="width:${width}px">
<div class="bar"><img src="${pyra}" alt=""><span>${title}</span>
<svg viewBox="0 0 46 32"><path d="M18 16.5h10"/></svg><svg viewBox="0 0 46 32"><rect x="18.5" y="11.5" width="9" height="9" rx="1.5"/></svg><svg viewBox="0 0 46 32"><path d="M18.5 11.5l9 9m0-9l-9 9"/></svg></div>
<img src="${shot(name)}" alt=""></div>`;

// words on the pictures: the headline and the line under it from the texts of
// the website, titles of windows from the translation of the program
const quoted = "'((?:[^'\\\\]|\\\\.)*)'";
const plain = (s) => s.replace(/\\(.)/g, '$1').replace(/&/g, '&amp;').replace(/</g, '&lt;');
function lead(lang) {
  const file = [lang, 'en'].map((code) => resolve(here, `../site/text/${code}.php`)).find((p) => existsSync(p));
  const hero = readFileSync(file, 'utf8').split("'hero' =>")[1];
  const head = hero.match(new RegExp(`'head' =>[^']*${quoted}[^']*${quoted}`));
  return [`${plain(head[1])}<br>${plain(head[2])}`, plain(hero.match(new RegExp(`'card' => ${quoted}`))[1])];
}
function title(lang, polish) {
  if (lang === 'pl') return polish.replace(' – ', ' - ');
  for (const code of [lang, 'en']) {
    const file = resolve(here, `../../apps/radiopyra/translations/${code}/LC_MESSAGES/radiopyra.po`);
    const found = existsSync(file) && readFileSync(file, 'utf8').replaceAll('\r', '').split(`\nmsgid "${polish}"\nmsgstr "`)[1]?.split('"\n')[0];
    if (found) return plain(found).replace(' – ', ' - ');
  }
  return polish;
}

const languages = [...new Set(readdirSync(shots).map((f) => f.match(/^okno-([a-z]+)-/)?.[1]).filter(Boolean))].sort();
const missing = [];
const browser = await puppeteer.launch({ executablePath: chrome, headless: true });
const jobs = [];
const render = (lang, file, html, width, height, scale, clip) => jobs.push(async () => {
  const page = await browser.newPage();
  await page.setViewport({ width, height, deviceScaleFactor: scale });
  await page.setContent(`<!doctype html><html lang="${lang === 'zh' ? 'zh-Hans' : lang}"><style>${css}</style>${html}`, { waitUntil: 'load' });
  await page.evaluate(async () => {
    await document.fonts.ready;
    // long headlines get smaller, and very long ones take more lines, so that
    // they do not reach the pyra
    for (const p of document.querySelectorAll('[data-most]')) {
      const full = parseFloat(p.style.fontSize);
      for (let size = full; size > full * 0.7 && p.scrollWidth > p.dataset.most; size -= 0.5) p.style.fontSize = `${size}px`;
      p.style.maxWidth = `${p.dataset.most}px`;
    }
  });
  const target = clip ? await page.$(clip) : page;
  await target.screenshot({ path: resolve(out, `${file}.png`), omitBackground: true });
  await page.close();
});

for (const lang of languages) {
  const [head, sub] = lead(lang);
  const tight = ['ru', 'ja', 'zh', 'ko'].includes(lang) ? [0, 1.25] : [-.035, 1.02]; // space between letters, height of a line
  for (const [theme, dir] of [['light', 'jasny'], ['dark', 'ciemny']]) {
    const one = (kind, file, i, width, title, scale) => {
      const name = `${kind}-${lang}-${dir}-${i}`;
      if (!existsSync(resolve(shots, `${name}.png`))) { missing.push(name); return; }
      render(lang, `${file}-${lang}-${theme}`, `<div style="padding:2px;width:${width + 4}px" id="w">${windowHtml(name, width, title, theme)}</div>`, width + 4, 700, scale, '#w');
    };
    one('okno', 'window', 0, 490, 'RadioPyra', 3);
    if (theme === 'dark') one('maly', 'compact', 0, 490, 'RadioPyra', 3);
    if (theme === 'light') {
      one('korektor', 'equalizer', 1, 360, title(lang, 'Korektor – ustawienia własne'), 3);
      one('nagrywanie', 'recording', 1, 620, title(lang, 'Opcje'), 2);
    }
    if (missing.includes(`okno-${lang}-${dir}-0`)) continue;
    const [ground, ink] = theme === 'light' ? ['#f7b54b', '#3d1000'] : ['#2b0e03', '#ffe3b3'];
    const banner = (w, h, k) => `<div style="position:relative;width:${w}px;height:${h}px;background:${ground};color:${ink};overflow:hidden">
<div style="position:absolute;left:${64 * k}px;top:50%;transform:translateY(-50%)">
<p style="font-weight:700;font-size:${30 * k}px;letter-spacing:-.02em">RadioPyra</p>
<p data-most="${470 * k}" style="width:max-content;font-weight:700;font-size:${46 * k}px;line-height:${tight[1]};letter-spacing:${tight[0]}em;margin:${18 * k}px 0 ${18 * k}px">${head}</p>
<p style="max-width:${400 * k}px;text-wrap:balance;word-break:${lang === 'zh' ? 'keep-all' : 'normal'};font-size:${20 * k}px;line-height:1.35">${sub}</p></div>
<img src="${theme === 'dark' ? pyraDark : pyra}" alt="" style="position:absolute;left:${535 * k}px;bottom:${-26 * k}px;height:${(h > 420 ? 330 : 300) * k}px">
<div style="position:absolute;right:${-120 * k}px;top:${h > 420 ? 130 * k : 44 * k}px;zoom:${k * 1.16}">${windowHtml(`okno-${lang}-${dir}-0`, 490, 'RadioPyra', theme)}</div></div>`;
    if (lang === 'pl' || lang === 'en') render(lang, `banner-${lang}-${theme}`, banner(1280, 420, 1), 1280, 420, 2);
    if (theme === 'light') render(lang, `og-${lang}`, banner(1280, 640, 1.06), 1280, 640, 1);
  }
}
const total = jobs.length;
await Promise.all([1, 2, 3, 4].map(async () => { while (jobs.length) await jobs.shift()(); }));
await browser.close();
console.log(`${total} pictures in ${out} (${languages.join(', ')})${missing.length ? `; no captures: ${missing.join(', ')}` : ''}`);
