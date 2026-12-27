// Pictures for the README files and the website, from raw window captures:
//   node tools/images.mjs <folder with captures>
// Needs Chrome or Edge (CHROME=path) and writes PNG files to www/tools/out/,
// which tools/webp.py turns into the final WebP files.
import { readFileSync, mkdirSync, existsSync } from 'node:fs';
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
body{font-family:Big,sans-serif;background:transparent}
.win{border-radius:9px;overflow:hidden;background:var(--w);box-shadow:0 0 0 1px var(--e)}
.bar{height:32px;display:flex;align-items:center;gap:9px;padding-left:12px;font:12px "Segoe UI",sans-serif;color:var(--t);background:var(--b)}
.bar img{height:18px}.bar span{flex:1}
.bar svg{width:46px;height:32px;stroke:var(--t);fill:none;stroke-width:1}
.win>img{display:block;width:100%}
.light{--w:#fff;--b:#f3f3f3;--t:#1b1b1b;--e:#0003}.dark{--w:#1f1f1f;--b:#202020;--t:#f0f0f0;--e:#fff3}`;

const windowHtml = (name, width, title, theme) => `<div class="win ${theme}" style="width:${width}px">
<div class="bar"><img src="${pyra}" alt=""><span>${title}</span>
<svg viewBox="0 0 46 32"><path d="M18 16.5h10"/></svg><svg viewBox="0 0 46 32"><rect x="18.5" y="11.5" width="9" height="9" rx="1.5"/></svg><svg viewBox="0 0 46 32"><path d="M18.5 11.5l9 9m0-9l-9 9"/></svg></div>
<img src="${shot(name)}" alt=""></div>`;

const lead = {
  pl: ['Radio z całego świata<br>w małym oknie', 'Darmowy i otwarty odtwarzacz radia<br>na Windows, Linux i macOS'],
  en: ['The world’s radio<br>in one small window', 'A free, open source radio player<br>for Windows, Linux and macOS'],
};

const browser = await puppeteer.launch({ executablePath: chrome, headless: true });
const jobs = [];
const render = (file, html, width, height, scale, clip) => jobs.push(async () => {
  const page = await browser.newPage();
  await page.setViewport({ width, height, deviceScaleFactor: scale });
  await page.setContent(`<!doctype html><style>${css}</style>${html}`, { waitUntil: 'load' });
  await page.evaluate(() => document.fonts.ready);
  const target = clip ? await page.$(clip) : page;
  await target.screenshot({ path: resolve(out, `${file}.png`), omitBackground: true });
  await page.close();
});

for (const lang of ['pl', 'en']) {
  for (const [theme, dir] of [['light', 'jasny'], ['dark', 'ciemny']]) {
    const one = (kind, file, i, width, title, scale) =>
      render(`${file}-${lang}-${theme}`, `<div style="padding:2px;width:${width + 4}px" id="w">${windowHtml(`${kind}-${lang}-${dir}-${i}`, width, title, theme)}</div>`, width + 4, 700, scale, '#w');
    one('okno', 'window', 0, 490, 'RadioPyra', 3);
    if (theme === 'dark') one('maly', 'compact', 0, 490, 'RadioPyra', 3);
    if (theme === 'light') {
      one('korektor', 'equalizer', 1, 360, lang === 'pl' ? 'Korektor - ustawienia własne' : 'Equalizer - custom settings', 3);
      one('nagrywanie', 'recording', 1, 620, lang === 'pl' ? 'Opcje' : 'Options', 2);
    }
    const [head, sub] = lead[lang];
    const [ground, ink] = theme === 'light' ? ['#f7b54b', '#3d1000'] : ['#2b0e03', '#ffe3b3'];
    const banner = (w, h, k) => `<div style="position:relative;width:${w}px;height:${h}px;background:${ground};color:${ink};overflow:hidden">
<div style="position:absolute;left:${64 * k}px;top:50%;transform:translateY(-50%)">
<p style="font-weight:700;font-size:${30 * k}px;letter-spacing:-.02em">RadioPyra</p>
<p style="font-weight:700;font-size:${46 * k}px;line-height:1.02;letter-spacing:-.035em;margin:${18 * k}px 0 ${18 * k}px">${head}</p>
<p style="font-size:${20 * k}px;line-height:1.35">${sub}</p></div>
<img src="${theme === 'dark' ? pyraDark : pyra}" alt="" style="position:absolute;left:${535 * k}px;bottom:${-26 * k}px;height:${(h > 420 ? 330 : 300) * k}px">
<div style="position:absolute;right:${-120 * k}px;top:${h > 420 ? 130 * k : 44 * k}px;zoom:${k * 1.16}">${windowHtml(`okno-${lang}-${dir}-0`, 490, 'RadioPyra', theme)}</div></div>`;
    render(`banner-${lang}-${theme}`, banner(1280, 420, 1), 1280, 420, 2);
    if (theme === 'light') render(`og-${lang}`, banner(1280, 640, 1.06), 1280, 640, 1);
  }
}
await Promise.all(jobs.map((j) => j()));
await browser.close();
console.log(`${jobs.length} pictures in ${out}`);
