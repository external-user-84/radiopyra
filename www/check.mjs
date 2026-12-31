// Checks a running copy of the site in all its languages: accessibility
// (axe-core, WCAG 2.2 AA), layout from 320 px up, keyboard use, the search,
// the switches, addresses for search engines and letters nobody can draw.
//   npm run check -- https://radiopyra.com
// The texts of this working copy are compared by tools/check-texts.php (PHP=path).
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import puppeteer from 'puppeteer-core';

const base = (process.argv[2] ?? 'http://127.0.0.1:8990').replace(/\/$/, '');
const axe = readFileSync(new URL('node_modules/axe-core/axe.min.js', import.meta.url), 'utf8');
const home = 'https://radiopyra.com'; // in the addresses for search engines, wherever the copy runs
const names = ['', 'download', 'guide', 'changelog', 'privacy', 'code-signing'];
const problems = [];
const bad = (where, what) => problems.push(`${where}: ${what}`);

const compared = spawnSync(process.env.PHP ?? 'php', ['-n', fileURLToPath(new URL('tools/check-texts.php', import.meta.url))], { encoding: 'utf8' });
if (compared.error) console.log('the texts were not compared: no PHP (PHP=path)');
else if (compared.status) compared.stdout.split('\n').filter((line) => line.startsWith('!')).forEach((line) => bad('texts', line.slice(2)));

// every page once, with the language of its address
const read = new Map();
const text = (path) => {
  if (!read.has(path)) read.set(path, fetch(base + path).then(async (r) => ({ status: r.status, html: await r.text() })));
  return read.get(path);
};
const attribute = (html, pattern) => [...html.matchAll(pattern)].map((m) => m[1]);

// the languages of this copy, from its own menu: a language is there as soon as its texts are
const all = ['cs', 'da', 'de', 'en', 'es', 'fr', 'it', 'nl', 'nb', 'pl', 'pt', 'sk', 'sv', 'ru', 'ja', 'zh', 'ko'];
const offered = attribute((await text('/')).html.match(/<details class="langs">.*?<\/details>/s)[0], /href="([^"]+)"/g).map((path) => path.split('/')[1] || 'pl');
const tag = (code) => ({ zh: 'zh-Hans' })[code] ?? code;
const front = (code) => code === 'pl' ? '/' : `/${code}/`;
const others = offered.filter((code) => code !== 'pl' && code !== 'en');
const address = (code) => code === 'pl' ? ['/', '/pobierz', '/instrukcja', '/zmiany', '/prywatnosc', '/podpisywanie'] : names.map((name) => `/${code}/${name}`);
const pages = [...address('pl'), ...address('en'), '/nie-ma-takiej', '/db/', '/500.html'];
const languageOf = (path) => offered.find((code) => code !== 'pl' && path.startsWith(`/${code}/`)) ?? 'pl';

const browser = await puppeteer.launch({ executablePath: process.env.CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true, args: ['--autoplay-policy=no-user-gesture-required', '--mute-audio'] });
async function open(path, width, theme, more = {}) {
  const context = await browser.createBrowserContext();
  const page = await context.newPage();
  await page.setBypassCSP(!more.motion);
  // some stations refuse the name of a headless browser
  await page.setUserAgent({ userAgent: (await browser.userAgent()).replace('Headless', '') });
  await page.setViewport({ width, height: width < 700 ? 800 : 900 });
  await page.emulateMediaFeatures([{ name: 'prefers-color-scheme', value: theme }, { name: 'prefers-reduced-motion', value: more.motion ? 'no-preference' : 'reduce' }]);
  await page.setExtraHTTPHeaders({ 'Accept-Language': more.language ?? tag(languageOf(path)) });
  const where = `${path} ${width} ${theme}`;
  page.on('pageerror', (e) => bad(where, e.message));
  page.on('console', (m) => {
    // what the server of a random station answers is not our fault
    const from = m.location().url ?? '';
    const station = /^Failed to load resource/.test(m.text()) && /^http/.test(from) && !from.startsWith(base);
    if (m.type() === 'error' && !station && !/40[34]|media/i.test(m.text())) bad(where, m.text());
  });
  if (more.script === false) await page.setJavaScriptEnabled(false);
  await page.goto(base + path, { waitUntil: 'load' });
  page.where = where;
  page.done = () => context.close();
  return page;
}

async function axeFinds(page, part) {
  await page.evaluate(axe);
  const found = await page.evaluate((only) => window.axe.run(only ?? document, { runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'], resultTypes: ['violations'], preload: false }), part);
  for (const v of found.violations) bad(page.where, `${v.id}: ${v.nodes.slice(0, 3).map((n) => n.target.join(' ')).join(' | ')} (${v.nodes[0].failureSummary.split('\n')[1]?.trim()})`);
}

// long words and wide letters: nothing sticks out of the window or its button, no text lies on another one
async function layout(page) {
  const found = await page.evaluate(() => {
    const out = [];
    const lines = [];
    const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const range = document.createRange();
    // hidden for the eyes only, or in a box that scrolls sideways
    const aside = (el) => {
      for (let x = el; x !== document.body; x = x.parentElement) if (x.clientHeight === 1 || (x.scrollWidth > x.clientWidth && /auto|scroll/.test(getComputedStyle(x).overflowX))) return true;
      return false;
    };
    for (let n = walk.nextNode(); n; n = walk.nextNode()) {
      const el = n.parentElement;
      if (!n.data.trim() || el.closest('script, style, pre, .skip, .station-list, .player, [aria-hidden=true], [role=img]') || !el.checkVisibility({ visibilityProperty: true }) || aside(el)) continue;
      const block = el.closest('h1, h2, h3, h4, p, li, td, th, dt, dd, summary, a.btn, button, label, div');
      range.selectNodeContents(n);
      for (const r of range.getClientRects()) {
        if (r.width < 2) continue;
        if (r.right > innerWidth + 1 || r.left < -1) out.push(`out of the window: ${n.data.trim().slice(0, 40)}`);
        lines.push({ block, r, text: n.data.trim().slice(0, 30) });
      }
    }
    lines.sort((a, b) => a.r.top - b.r.top);
    lines.forEach((a, i) => {
      for (let j = i + 1; j < lines.length && lines[j].r.top < a.r.bottom; j++) {
        const b = lines[j];
        if (a.block === b.block || a.block.contains(b.block) || b.block.contains(a.block)) continue;
        const high = Math.min(a.r.bottom, b.r.bottom) - b.r.top;
        const wide = Math.min(a.r.right, b.r.right) - Math.max(a.r.left, b.r.left);
        if (wide > 3 && high > Math.min(a.r.height, b.r.height) * 0.35) out.push(`"${a.text}" and "${b.text}" lie on each other`);
      }
    });
    for (const b of document.querySelectorAll('.btn, .menu a, .langs summary, td, th')) if (b.checkVisibility() && !aside(b) && b.scrollWidth > b.clientWidth + 1 && b.clientWidth) out.push(`too wide for its place: ${b.innerText.slice(0, 40)}`);
    return [...new Set(out)].slice(0, 5);
  });
  for (const what of found) bad(page.where, what);
}

async function accessible(path, width, theme) {
  const page = await open(path, width, theme, { language: path === '/' && theme === 'dark' ? 'en' : undefined });
  await page.evaluate(() => document.querySelectorAll('details:not(.langs)').forEach((d) => { d.open = true; }));
  await axeFinds(page);
  await sound(page);
  await page.done();
}

// tags, width and long words of an open page
async function sound(page) {
  const broken = await page.evaluate(() => [...document.querySelectorAll('body *')].filter((x) => !/^[a-z][a-z0-9]*$/i.test(x.localName)).map((x) => x.outerHTML.slice(0, 80)));
  if (broken.length) bad(page.where, `broken tags: ${broken.join(' | ')}`);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
  if (wide > 0) bad(page.where, `${wide}px wider than the window`);
  await layout(page);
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

// the other pages of a translation have templates already checked: one visit with several widths, axe-core on one of them
async function tour(code, i) {
  const page = await open(front(code), 1200, i % 2 ? 'dark' : 'light');
  await squares(page);
  for (const [n, path] of [...address(code).slice(1), `${front(code)}nothing`].entries()) {
    const width = [320, 768, 1024, 1440][(i + n) % 4];
    await page.setViewport({ width, height: 900 });
    await page.goto(base + path, { waitUntil: 'load' });
    page.where = `${path} ${width}`;
    await page.evaluate(() => document.querySelectorAll('details:not(.langs)').forEach((d) => { d.open = true; }));
    await sound(page);
    await squares(page);
    if (n === i % 5) await axeFinds(page);
  }
  await page.done();
}

// one line with everything in it, at every width, however long the words are
async function header(code) {
  const page = await open(front(code), 1440, 'light');
  for (const width of [320, 360, 767, 991, 992, 1100, 1199, 1200, 1440]) {
    await page.setViewport({ width, height: 800 });
    const found = await page.evaluate(() => {
      const parts = [...document.querySelectorAll('.brand, .menu-button, .menu a, .langs summary, .tools button, .btn-get')].filter((x) => x.checkVisibility({ visibilityProperty: true })).map((x) => ({ name: x.innerText.trim() || x.className, r: x.getBoundingClientRect() }));
      const out = [];
      const high = Math.round(document.querySelector('.top').getBoundingClientRect().height);
      if (high > 72) out.push(`${high}px high`);
      if (document.documentElement.scrollWidth > innerWidth) out.push('wider than the window');
      for (const [i, a] of parts.entries()) {
        if (a.r.width < 24 || a.r.height < 24) out.push(`${a.name} is too small to hit`);
        if (a.r.right > innerWidth || a.r.left < 0) out.push(`${a.name} is out of the window`);
        for (const b of parts.slice(i + 1)) if (Math.min(a.r.right, b.r.right) - Math.max(a.r.left, b.r.left) > 1) out.push(`${a.name} is on ${b.name}`);
      }
      return out;
    });
    if (found.length) bad(`header ${code} ${width}`, found.join(', '));
  }
  await page.done();
}

// the list of languages with a mouse, with keys and without scripts
async function languages() {
  const seen = (page) => page.evaluate(() => {
    const list = document.querySelector('.langs ul');
    if (!list.checkVisibility()) return null;
    if (list.scrollWidth > list.parentElement.clientWidth) return []; // columns beside the window
    return [...list.querySelectorAll('a')].map((a) => {
      a.scrollIntoView({ block: 'nearest' });
      const r = a.getBoundingClientRect();
      return { path: a.getAttribute('href'), lang: a.lang, now: a.hasAttribute('aria-current'), big: r.width >= 24 && r.height >= 24, flag: a.querySelector('.flag').getBoundingClientRect().width > 12, onTop: a.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)) };
    });
  });
  const isOpen = (page) => page.$eval('.langs', (d) => d.open);
  for (const [path, width, height, theme] of [['/', 320, 560, 'light'], ['/en/', 768, 1024, 'dark'], ['/pobierz', 1440, 900, 'light'], ['/en/guide', 1280, 420, 'dark']]) {
    const page = await open(path, width, theme);
    page.where += ' list of languages';
    await page.setViewport({ width, height });
    await page.click('.langs summary');
    const links = await seen(page);
    if (!links) { bad(page.where, 'does not open'); await page.done(); continue; }
    if (!links.length) bad(page.where, 'goes on beside its frame');
    else if (links.map((l) => l.lang).join() !== offered.map(tag).join()) bad(page.where, `shows ${links.map((l) => l.lang)}`);
    for (const l of links) if (!l.big || !l.flag || !l.onTop) bad(page.where, `${l.path}: ${l.big ? '' : 'too small '}${l.flag ? '' : 'no flag '}${l.onTop ? '' : 'cannot be reached'}`);
    if (links.filter((l) => l.now).map((l) => l.lang).join() !== languageOf(path)) bad(page.where, 'the present language is not marked');
    await page.evaluate(() => scrollTo(0, 0));
    await axeFinds(page, '.top');
    await page.mouse.click(5, height - 5);
    if (await isOpen(page)) bad(page.where, 'a click beside it does not close it');
    await page.focus('.langs summary');
    await page.keyboard.press('Enter');
    if (!(await isOpen(page))) bad(page.where, 'Enter does not open it');
    await page.keyboard.press('ArrowDown');
    if (await page.evaluate(() => document.activeElement.lang) !== languageOf(path)) bad(page.where, 'arrow keys do not go into the list');
    await page.keyboard.press('Escape');
    if (await isOpen(page) || !(await page.evaluate(() => document.activeElement.matches('.langs summary')))) bad(page.where, 'Escape does not close it');
    await page.keyboard.press('Space');
    await page.keyboard.press('Tab');
    if (!(await page.evaluate(() => document.activeElement.matches('.langs a')))) bad(page.where, 'Tab does not go into the list');
    await page.done();
  }
  // without scripts: opens, and leads to the same page in the other language
  const plain = await open('/pobierz', 1200, 'light', { script: false });
  await plain.click('.langs summary');
  await Promise.all([plain.waitForNavigation(), plain.click('.langs a[lang=en]')]).catch((e) => bad('list of languages without scripts', e.message));
  if (new URL(plain.url()).pathname !== '/en/download') bad('list of languages without scripts', `leads to ${plain.url()}`);
  await plain.done();
}

// a line about the visitor's own language; never a jump to another address
async function hints() {
  const list = [['/', 'pl-PL,pl;q=0.9,en;q=0.8', null], ['/en/', 'pl', 'pl'], ['/', 'en-GB,en;q=0.9,pl;q=0.5', 'en'], ['/', 'uk,en;q=0.1', 'en'], ['/', '', null], ['/en/guide', 'pl', null]];
  for (const code of others) list.push(['/', `${tag(code)},en;q=0.5`, code], [front(code), tag(code), null]);
  if (offered.includes('nb')) list.push(['/', 'nn-NO,en;q=0.8', 'nb'], ['/en/', 'no', 'nb']);
  if (offered.includes('zh')) list.push(['/', 'zh-TW', 'zh']);
  if (offered.includes('pt')) list.push(['/', 'en;q=0.3, pt-BR;q=0.7', 'pt']);
  for (const [path, language, wanted] of list) {
    const answer = await fetch(base + path, { headers: { 'Accept-Language': language }, redirect: 'manual' });
    const hint = (await answer.text()).match(/<aside class="hint" lang="([^"]+)".*?href="([^"]+)"/s);
    if (answer.status !== 200) bad(`${path} (${language})`, `${answer.status}: nobody is sent to another page`);
    if ((hint?.[1] ?? null) !== (wanted && tag(wanted)) || (hint && hint[2] !== front(wanted))) bad(`${path} (${language})`, `the hint is ${hint?.[1] ?? 'missing'}, expected ${wanted ?? 'none'}`);
  }
}

// examples below the search and names of countries find stations in every language
async function searches(code) {
  const { html } = await text(front(code));
  const parts = html.match(/data-parts="([^"]+)"/)?.[1];
  const country = new Intl.DisplayNames([tag(code)], { type: 'region' });
  const examples = attribute(html, /data-q="([^"]+)"/g).map((q) => q.replace(/&#0?39;/g, "'").replace(/&amp;/g, '&'));
  if (examples.length < 3) bad(front(code), 'examples of searches are missing');
  for (const q of [...examples, country.of('IS'), country.of('DE'), country.of('JP'), `jazz ${country.of('FR')}`]) {
    const found = await (await fetch(`${base}${parts}?czesc=1&q=${encodeURIComponent(q)}`)).text();
    if (!/<ul class="station-list">\s*<li>/.test(found)) bad(front(code), `nothing found for "${q}"`);
  }
}

// a letter no typeface has is drawn as a box: the same box for all of them
async function squares(page) {
  const found = await page.evaluate(async () => {
    await document.fonts.ready;
    const c = Object.assign(document.createElement('canvas'), { width: 48, height: 48 }).getContext('2d', { willReadFrequently: true });
    const draw = (char, font) => {
      c.clearRect(0, 0, 48, 48);
      c.font = font;
      c.fillText(char, 8, 34);
      return c.getImageData(0, 0, 48, 48).data.join();
    };
    const boxes = new Map();
    const isBox = (char, font) => {
      if (!boxes.has(font)) boxes.set(font, draw('\u0378', font));
      return draw(char, font) === boxes.get(font);
    };
    if (!isBox('\u0379', getComputedStyle(document.body).font)) return ['this check does not work here'];
    const seen = new Set();
    const missing = new Set();
    const walk = document.createTreeWalker(document.documentElement, NodeFilter.SHOW_TEXT);
    for (let n = walk.nextNode(); n; n = walk.nextNode()) {
      const el = n.parentElement;
      if (el.closest('head, script, style, .station-list')) continue;
      const s = getComputedStyle(el);
      const font = `${s.fontStyle} ${s.fontWeight} 24px ${s.fontFamily}`;
      for (const char of n.data) {
        if (/[\s\u00a0\u202f\u200b]/u.test(char) || seen.has(font + char)) continue;
        seen.add(font + char);
        if (isBox(char, font)) missing.add(char);
      }
    }
    return [...missing];
  });
  if (found.length) bad(page.where, `letters nobody can draw: ${found.join(' ')}`);
}

// what search engines and links in messages get, on every page of every language
async function addresses() {
  const map = await text('/sitemap.xml');
  const listed = attribute(map.html, /<loc>([^<]+)<\/loc>/g);
  const own = [];
  await Promise.all(offered.flatMap((code) => address(code).map(async (path, i) => {
    const { status, html } = await text(path);
    if (status !== 200) return bad(path, `answers ${status}`);
    const canonical = html.match(/<link rel="canonical" href="([^"]+)"/)?.[1];
    if (canonical === home + path) own.push(canonical);
    else if (names[i] !== 'changelog' || canonical !== `${home}/en/changelog`) bad(path, `calls itself ${canonical}`);
    if (html.match(/<html lang="([^"]+)"/)[1] !== tag(code)) bad(path, 'wrong language of the page');
    if (!/<title>[^<]{5,}<\/title>\s*<meta name="description" content="[^"]{10,}"/.test(html)) bad(path, 'no title or description');
    const versions = [...html.matchAll(/<link rel="alternate" hreflang="([^"]+)" href="([^"]+)"/g)].map((m) => `${m[1]} ${m[2]}`);
    const written = names[i] === 'changelog' ? ['en', 'pl'] : offered;
    const expected = canonical === home + path ? [...written.map((c) => `${tag(c)} ${home}${address(c)[i]}`), `x-default ${home}${address('en')[i]}`] : [];
    if (versions.sort().join() !== expected.sort().join()) bad(path, `language versions: ${versions.join(', ') || 'none'}`);
    for (const json of attribute(html, /<script type="application\/ld\+json">(.*?)<\/script>/gs)) try { JSON.parse(json); } catch (e) { bad(path, `structured data: ${e.message}`); }
    if (/%[sd]\b|\{(?:mail|repo|guide|home|download|privacy|signing|changelog)[^}]*\}/.test(html.replace(/<script.*?<\/script>/gs, ''))) bad(path, 'a value was not filled in');
    for (const link of new Set(attribute(html, /<(?:link rel="(?:stylesheet|preload|icon)"|script|img|source)[^>]* (?:href|src|srcset)="([^" ]+)/g))) if (!link.startsWith('/')) bad(path, `takes ${link} from another place`);
    for (const link of new Set([...attribute(html, /<(?:img|script)[^>]* src="([^"]+)"/g), ...attribute(html, /og:image" content="https:\/\/radiopyra\.com([^"]+)"/g)])) if ((await text(link)).status !== 200) bad(path, `${link} is missing`);
  })));
  if (listed.toSorted().join() !== own.toSorted().join()) bad('/sitemap.xml', `lists ${listed.length} pages, there are ${own.length}`);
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
  const whole = ['app', new URL(base).hostname === '127.0.0.1' ? 'radiopyra.com' : new URL(base).hostname].join('@');
  for (const path of [...pages, ...others.flatMap(address)]) {
    const raw = (await text(path)).html;
    const decoded = raw.replace(/&#(x?)([0-9a-f]+);/gi, (_, x, n) => String.fromCodePoint(parseInt(n, x ? 16 : 10)));
    for (const text of [raw, decoded, decoded.replace(/<[^>]*>/g, ''), decoded.replace(/<[^>]*>|\s/g, '')]) if (text.includes(whole) || /mailto:/i.test(text)) bad(path, 'the e-mail address can be collected');
  }
  for (const [path, places] of [['/', 2], ['/en/', 2], ['/prywatnosc', 2], ['/en/privacy', 2], ['/pobierz', 1], ...others.slice(-2).map((code) => [`/${code}/privacy`, 2])]) {
    const page = await open(path, 1200, 'light');
    const found = await page.evaluate(() => { document.querySelectorAll('details').forEach((d) => { d.open = true; }); return [...document.querySelectorAll('.mail')].map((a) => { getSelection().selectAllChildren(a); return [a.innerText, String(getSelection()).trim()]; }).flat(); });
    if (found.length !== places * 2 || found.some((t) => t !== whole)) bad(path, `the e-mail address shows as ${found.join(', ')}`);
    await page.done();
  }
  const answer = await fetch(`${base}/mail`, { redirect: 'manual' });
  if (answer.status !== 302 || answer.headers.get('location') !== `mailto:${whole}`) bad('/mail', `${answer.status} ${answer.headers.get('location')}`);
}

// the server's own refusals and a breakdown get our pages, with the right number
async function errors() {
  for (const [path, status, language, words] of [['/nie-ma-takiej', 404, 'pl', 'Tej strony nie ma'], ['/nie-ma-takiej', 404, 'uk', 'No such page'], ['/en/nothing', 404, 'pl', 'No such page'], ['/db/nie-ma', 404, 'pl', 'Tej strony nie ma'], ['/app/', 403, 'en', 'No way in here'], ['/db/', 403, 'pl', 'Tu nie wejdziesz'], ['/db/', 403, 'en', 'No way in here'], ['/500.html', 200, 'pl', 'Something broke on our side'], ['/db/manifest.json', 200, 'pl', '"']]) {
    const answer = await fetch(base + path, { headers: { 'Accept-Language': language } });
    const text = (await answer.text()).replaceAll('\u00a0', ' ');
    if (answer.status !== status || !text.includes(words)) bad(`${path} (${language})`, `${answer.status}, expected ${status} with "${words}"`);
  }
  // the address says the language; where it does not, the browser does
  const list = all.filter((code) => !offered.includes(code)).map((code) => [`/${code}/`, 404, tag(code), 'en']);
  for (const code of offered) {
    if (code !== 'pl') list.push([`/${code}/nothing`, 404, code === 'en' ? 'pl' : 'en', code]);
    list.push(['/nothing', 404, `${tag(code)},en;q=0.5`, code], ['/db/', 403, tag(code), code]);
  }
  await Promise.all(list.map(async ([path, status, language, wanted]) => {
    const answer = await fetch(base + path, { headers: { 'Accept-Language': language } });
    const lang = (await answer.text()).match(/<html lang="([^"]+)"/)?.[1];
    if (answer.status !== status || lang !== tag(wanted)) bad(`${path} (${language})`, `${answer.status} in ${lang}, expected ${status} in ${tag(wanted)}`);
  }));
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

// the first screen ends where the window ends, also under the bar about another language
async function firstScreen(code) {
  for (const language of [tag(code), code === 'pl' ? 'en' : 'pl']) {
    const page = await open(front(code), 1920, 'light', { language });
    for (const [width, height] of [[1920, 889], [2560, 1300], [1440, 900], [1536, 730], [390, 844]]) {
      await page.setViewport({ width, height });
      const { below, lines, bar } = await page.evaluate(async () => {
        await document.fonts.ready;
        const h1 = document.querySelector('.hero h1');
        return { below: Math.round(document.querySelector('.hero').getBoundingClientRect().bottom - innerHeight), lines: Math.round(h1.offsetHeight / parseFloat(getComputedStyle(h1).lineHeight)), bar: !!document.querySelector('.hint') };
      });
      const where = `${front(code)} ${width}x${height}${bar ? ' with the bar' : ''}`;
      if (Math.abs(below) > 1) bad(where, `the first screen ends ${below} px below the window`);
      if (lines > 2) bad(where, `the headline has ${lines} lines`);
    }
    await page.done();
  }
}

const jobs = [works, mail, errors, announcement, languages, hints, addresses, () => keyboard('/', 1280), () => keyboard('/', 360), () => keyboard('/instrukcja', 1280)];
for (const code of ['de', 'ja']) if (offered.includes(code)) jobs.push(() => keyboard(front(code), code === 'de' ? 360 : 1280));
for (const path of pages) for (const [width, theme] of [[320, 'light'], [768, 'dark'], [1440, 'light'], [1440, 'dark']]) jobs.push(() => accessible(path, width, theme));
// the other languages have the same templates: the front page narrow and wide, the rest in tour()
for (const [i, code] of others.entries()) {
  const [light, dark] = i % 2 ? ['dark', 'light'] : ['light', 'dark'];
  jobs.push(() => accessible(front(code), 320, light), () => accessible(front(code), 1440, dark));
}
for (const [i, code] of offered.entries()) jobs.push(() => tour(code, i), () => header(code), () => searches(code), () => firstScreen(code));
const total = jobs.length;
await Promise.all(Array.from({ length: 5 }, async () => { while (jobs.length) { const job = jobs.shift(); try { await job(); } catch (e) { bad(job.name || 'check', e.message); } } }));
await browser.close();
console.log(problems.length ? [...new Set(problems)].join('\n') : 'no problems', `(${total} checks)`);
process.exitCode = problems.length ? 1 : 0;
