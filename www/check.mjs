// Checks a running copy of the site: accessibility (axe-core, WCAG 2.2 AA),
// layout from 320 px up, keyboard use, the search and the switches.
//   npm run check -- https://radiopyra.com
import { readFileSync } from 'node:fs';
import puppeteer from 'puppeteer-core';

const base = (process.argv[2] ?? 'http://127.0.0.1:8990').replace(/\/$/, '');
const axe = readFileSync(new URL('node_modules/axe-core/axe.min.js', import.meta.url), 'utf8');
const pages = ['/', '/pobierz', '/instrukcja', '/zmiany', '/prywatnosc', '/podpisywanie', '/en/', '/en/download', '/en/guide', '/en/changelog', '/en/privacy', '/en/code-signing', '/nie-ma-takiej', '/db/', '/500.html'];
const problems = [];
const bad = (where, what) => problems.push(`${where}: ${what}`);

const browser = await puppeteer.launch({ executablePath: process.env.CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true, args: ['--autoplay-policy=no-user-gesture-required', '--mute-audio'] });
async function open(path, width, theme, more = {}) {
  const context = await browser.createBrowserContext();
  const page = await context.newPage();
  await page.setBypassCSP(!more.motion);
  // some stations refuse the name of a headless browser
  await page.setUserAgent({ userAgent: (await browser.userAgent()).replace('Headless', '') });
  await page.setViewport({ width, height: width < 700 ? 800 : 900 });
  await page.emulateMediaFeatures([{ name: 'prefers-color-scheme', value: theme }, { name: 'prefers-reduced-motion', value: more.motion ? 'no-preference' : 'reduce' }]);
  await page.setExtraHTTPHeaders({ 'Accept-Language': more.language ?? (path.startsWith('/en') ? 'en' : 'pl') });
  const where = `${path} ${width} ${theme}`;
  page.on('pageerror', (e) => bad(where, e.message));
  page.on('console', (m) => { if (m.type() === 'error' && !/40[34]|media/i.test(m.text())) bad(where, m.text()); });
  await page.goto(base + path, { waitUntil: 'load' });
  page.where = where;
  page.done = () => context.close();
  return page;
}

async function accessible(path, width, theme) {
  const page = await open(path, width, theme, { language: path === '/' && theme === 'dark' ? 'en' : undefined });
  await page.evaluate(() => document.querySelectorAll('details').forEach((d) => { d.open = true; }));
  await page.evaluate(axe);
  const found = await page.evaluate(() => window.axe.run(document, { runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'] }));
  for (const v of found.violations) bad(page.where, `${v.id}: ${v.nodes.slice(0, 3).map((n) => n.target.join(' ')).join(' | ')} (${v.nodes[0].failureSummary.split('\n')[1]?.trim()})`);
  const broken = await page.evaluate(() => [...document.querySelectorAll('body *')].filter((x) => !/^[a-z][a-z0-9]*$/i.test(x.localName)).map((x) => x.outerHTML.slice(0, 80)));
  if (broken.length) bad(page.where, `broken tags: ${broken.join(' | ')}`);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
  if (wide > 0) bad(page.where, `${wide}px wider than the window`);
  await page.done();
}

async function keyboard(path, width) {
  const page = await open(path, width, 'light');
  const seen = new Set();
  for (let i = 0; i < 90; i++) {
    await page.keyboard.press('Tab');
    const f = await page.evaluate(() => {
      const a = document.activeElement;
      if (!a || a === document.body) return null;
      const box = a.getBoundingClientRect();
      const top = document.querySelector('.top').getBoundingClientRect();
      const style = getComputedStyle(a);
      return { id: a.outerHTML.slice(0, 90), ring: parseFloat(style.outlineWidth) >= 2 && style.outlineStyle !== 'none', hidden: !a.closest('.top, .skip') && box.bottom <= top.bottom && top.bottom > 0, off: box.bottom < 0 || box.top > innerHeight };
    });
    if (!f) break;
    if (seen.has(f.id)) continue;
    seen.add(f.id);
    if (!f.ring) bad(page.where, `no visible focus: ${f.id}`);
    if (f.hidden || f.off) bad(page.where, `focus is out of sight: ${f.id}`);
  }
  if (seen.size < 15) bad(page.where, `only ${seen.size} places to tab to`);
  await page.done();
}

async function works() {
  const page = await open('/', 1200, 'light', { motion: true });
  const shown = () => page.$eval('.results', (r) => r.innerText);
  const before = await shown();
  await page.type('#q', 'somafm');
  await page.waitForFunction((b) => document.querySelector('.results').innerText !== b, { timeout: 5000 }, before);
  if (!/soma/i.test(await shown())) bad('search', 'no SomaFM');
  await page.click('.examples a:last-child');
  await page.waitForFunction(() => /Islandia/.test(document.querySelector('.station-list').innerText), { timeout: 5000 }).catch(() => bad('search', 'no stations from Iceland'));
  const theme = () => page.$eval('html', (h) => h.dataset.bsTheme);
  await page.click('[data-act=theme]');
  if (await theme() !== 'dark') bad('theme', 'did not change');
  await page.waitForFunction(() => /-dark-/.test(document.querySelector('.hero-window img').currentSrc), { timeout: 4000 }).catch(() => bad('theme', 'the picture did not change'));
  await page.click('[data-act=motion]');
  if (await page.evaluate(() => document.getAnimations().length)) bad('motion', 'something still moves');
  await page.reload();
  if (await theme() !== 'dark' || !(await page.$('html.calm'))) bad('switches', 'not remembered');
  await page.$eval('#q', (q) => { q.value = ''; });
  await page.type('#q', 'somafm groove');
  await page.waitForFunction(() => /groove/i.test(document.querySelector('.station-list').innerText), { timeout: 5000 });
  await page.click('.play[data-url]');
  await page.waitForFunction(() => /Gra$/.test(document.querySelector('.player-state').textContent), { timeout: 15000 }).catch(async () => bad('player', await page.$eval('.player-state', (s) => s.textContent)));
  await page.evaluate(() => scrollTo({ top: 3000, behavior: 'instant' }));
  await page.waitForFunction(() => getComputedStyle(document.querySelector('.to-top')).opacity === '1', { timeout: 3000 }).catch(() => bad('back to top', 'does not show'));
  if (await page.evaluate(() => document.querySelector('.to-top').getBoundingClientRect().bottom > document.querySelector('.player').getBoundingClientRect().top)) bad('back to top', 'covers the player');
  await page.click('.to-top');
  await page.waitForFunction(() => scrollY === 0 && document.activeElement.matches('.brand') && getComputedStyle(document.querySelector('.to-top')).visibility === 'hidden', { timeout: 4000 }).catch(() => bad('back to top', 'does not go up'));
  await page.click('[data-act=stop]');
  if (!(await page.$eval('.player', (p) => p.hidden))) bad('player', 'did not stop');
  await page.click('[data-act=random]');
  await page.waitForFunction(() => /Gra$/.test(document.querySelector('.player-state').textContent), { timeout: 25000 }).catch(async () => bad('random station', await page.$eval('.player-state', (s) => s.textContent)));
  await page.done();

  const phone = await open('/', 360, 'light');
  await phone.click('.menu-button');
  if (!(await phone.$eval('.menu', (m) => m.offsetHeight > 100))) bad('menu', 'does not open');
  await phone.keyboard.press('Escape');
  if (await phone.$eval('.menu', (m) => m.offsetHeight > 0)) bad('menu', 'does not close');
  await phone.done();
}

// the address reads well for people and is nowhere in one piece in the source
async function mail() {
  const address = ['app', new URL(base).hostname === '127.0.0.1' ? 'radiopyra.com' : new URL(base).hostname].join('@');
  for (const path of pages) {
    const raw = await (await fetch(base + path)).text();
    const decoded = raw.replace(/&#(x?)([0-9a-f]+);/gi, (_, x, n) => String.fromCodePoint(parseInt(n, x ? 16 : 10)));
    for (const text of [raw, decoded, decoded.replace(/<[^>]*>/g, ''), decoded.replace(/<[^>]*>|\s/g, '')]) if (text.includes(address) || /mailto:/i.test(text)) bad(path, 'the e-mail address can be collected');
  }
  for (const [path, places] of [['/', 2], ['/en/', 2], ['/prywatnosc', 2], ['/en/privacy', 2], ['/pobierz', 1]]) {
    const page = await open(path, 1200, 'light');
    const found = await page.evaluate(() => { document.querySelectorAll('details').forEach((d) => { d.open = true; }); return [...document.querySelectorAll('.mail')].map((a) => { getSelection().selectAllChildren(a); return [a.innerText, String(getSelection()).trim()]; }).flat(); });
    if (found.length !== places * 2 || found.some((t) => t !== address)) bad(path, `the e-mail address shows as ${found.join(', ')}`);
    await page.done();
  }
  const answer = await fetch(`${base}/mail`, { redirect: 'manual' });
  if (answer.status !== 302 || answer.headers.get('location') !== `mailto:${address}`) bad('/mail', `${answer.status} ${answer.headers.get('location')}`);
}

// the server's own refusals and a breakdown get our pages, with the right number
async function errors() {
  for (const [path, status, language, words] of [['/nie-ma-takiej', 404, 'pl', 'Tej strony nie ma'], ['/nie-ma-takiej', 404, 'de', 'No such page'], ['/en/nothing', 404, 'pl', 'No such page'], ['/db/nie-ma', 404, 'pl', 'Tej strony nie ma'], ['/app/', 403, 'en', 'No way in here'], ['/db/', 403, 'pl', 'Tu nie wejdziesz'], ['/db/', 403, 'en', 'No way in here'], ['/500.html', 200, 'pl', 'Something broke on our side'], ['/db/manifest.json', 200, 'pl', '"']]) {
    const answer = await fetch(base + path, { headers: { 'Accept-Language': language } });
    const text = (await answer.text()).replaceAll('\u00a0', ' ');
    if (answer.status !== status || !text.includes(words)) bad(`${path} (${language})`, `${answer.status}, expected ${status} with "${words}"`);
  }
}

// the signed announcement that installed copies ask for: there, and about the same file as the download page
async function announcement() {
  if (new URL(base).hostname === '127.0.0.1') return;
  const answers = await Promise.all(['/app/latest.json', '/app/latest.json.sig', '/pobierz'].map((path) => fetch(base + path)));
  if (answers.some((a) => a.status !== 200)) return bad('/app/latest.json', `answers ${answers.map((a) => a.status).join(', ')}: programs cannot check for a new version`);
  const [release, signature, page] = [await answers[0].json(), (await answers[1].text()).trim(), await answers[2].text()];
  if (!/^[0-9a-f]{128}$/i.test(signature)) bad('/app/latest.json.sig', 'not a signature');
  if (!page.includes(release.windows.url) || !page.includes(release.windows.sha256)) bad('/app/latest.json', `announces ${release.version}, the download page offers another file`);
}

const jobs = [works, mail, errors, announcement, () => keyboard('/', 1280), () => keyboard('/', 360), () => keyboard('/instrukcja', 1280)];
for (const path of pages) for (const [width, theme] of [[320, 'light'], [768, 'dark'], [1440, 'light'], [1440, 'dark']]) jobs.push(() => accessible(path, width, theme));
const total = jobs.length;
await Promise.all(Array.from({ length: 5 }, async () => { while (jobs.length) { const job = jobs.shift(); try { await job(); } catch (e) { bad(job.name || 'check', e.message); } } }));
await browser.close();
console.log(problems.length ? [...new Set(problems)].join('\n') : 'no problems', `(${total} checks)`);
process.exitCode = problems.length ? 1 : 0;
