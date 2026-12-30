// Pictures of the pages for looking at: node tools/look.mjs <base> <folder> 'name|path|width[xheight]|theme[|full or langs]'...
// (langs: with the list of languages open)
import { mkdirSync } from 'node:fs';
import puppeteer from 'puppeteer-core';

const [base, folder, ...jobs] = process.argv.slice(2);
mkdirSync(folder, { recursive: true });
const browser = await puppeteer.launch({ executablePath: process.env.CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
await Promise.all(jobs.map(async (job) => {
  const [name, path, size, theme, how] = job.split('|');
  const [width, tall] = size.split('x');
  const context = await browser.createBrowserContext();
  const page = await context.newPage();
  page.on('console', (m) => { if (m.type() === 'error') console.log(name, m.text()); });
  page.on('pageerror', (e) => console.log(name, e.message));
  await page.setViewport({ width: +width, height: +(tall ?? (+width < 700 ? 844 : 900)), deviceScaleFactor: 1, isMobile: +width < 700, hasTouch: +width < 700 });
  await page.emulateMediaFeatures([{ name: 'prefers-color-scheme', value: theme }]);
  await page.setExtraHTTPHeaders({ 'Accept-Language': path.match(/^\/([a-z]{2})(\/|$)/)?.[1] ?? 'pl' });
  await page.goto(base + path, { waitUntil: 'networkidle0' });
  if (how === 'full') {
    await page.evaluate(async () => {
      for (let y = 0; y < document.body.scrollHeight; y += 500) { scrollTo({ top: y, behavior: 'instant' }); await new Promise((r) => setTimeout(r, 120)); }
      scrollTo({ top: 0, behavior: 'instant' }); await new Promise((r) => setTimeout(r, 900));
    });
  }
  if (how === 'langs') await page.click('.langs summary');
  const wide = await page.evaluate(() => [document.documentElement.scrollWidth, innerWidth]);
  if (wide[0] > wide[1]) console.log(name, 'wider than the window:', wide);
  await page.screenshot({ path: `${folder}/${name}.png`, fullPage: how === 'full' });
  await context.close();
}));
await browser.close();
