// Lighthouse, the tool behind PageSpeed Insights:
//   node tools/speed.mjs https://radiopyra.com/ [more addresses]
// One page after another: parallel runs would slow each other down.
import lighthouse, { desktopConfig } from 'lighthouse';
import puppeteer from 'puppeteer-core';

const browser = await puppeteer.launch({ executablePath: process.env.CHROME ?? 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
const port = +new URL(browser.wsEndpoint()).port;
for (const url of process.argv.slice(2)) {
  for (const [name, config] of [['mobile', undefined], ['desktop', desktopConfig]]) {
    const { lhr } = await lighthouse(url, { port, logLevel: 'error' }, config);
    const points = Object.values(lhr.categories).map((c) => `${c.title} ${Math.round(c.score * 100)}`).join(', ');
    const m = (id) => lhr.audits[id].displayValue;
    console.log(`${url} ${name}: ${points} | FCP ${m('first-contentful-paint')}, LCP ${m('largest-contentful-paint')}, TBT ${m('total-blocking-time')}, CLS ${m('cumulative-layout-shift')}`);
    for (const c of Object.values(lhr.categories)) {
      for (const ref of c.auditRefs) {
        const a = lhr.audits[ref.id];
        if (a.score !== null && a.score < 1 && (ref.weight > 0 || a.details?.overallSavingsMs > 50)) console.log(`   ${a.id}: ${a.displayValue ?? a.title}`, JSON.stringify(a.details?.items?.slice(0, 2) ?? '').slice(0, 300));
      }
    }
  }
}
await browser.close();
