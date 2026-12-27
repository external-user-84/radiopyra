// Builds everything the website serves: styles, script, fonts, pictures and
// the texts taken from the repository's Markdown files.
//   npm ci && npm run build
// Results: public/assets/ (file names carry a hash of the content, so they
// can be cached for a year), public/icon.svg, public/500.html and site/content/.
// None is committed.
import { createHash } from 'node:crypto';
import { cpSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { basename, dirname, extname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as sass from 'sass';
import { build, transform } from 'esbuild';

const here = dirname(fileURLToPath(import.meta.url));
const at = (...p) => resolve(here, ...p);
const assets = at('public/assets');
const content = at('site/content');
for (const dir of [assets, content]) {
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
}

const manifest = {};
function put(name, body) {
  const hash = createHash('sha256').update(body).digest('hex').slice(0, 10);
  const file = `${basename(name, extname(name))}.${hash}${extname(name)}`;
  writeFileSync(resolve(assets, file), body);
  manifest[name] = file;
  return file;
}

for (const file of readdirSync(at('src/fonts')).filter((f) => f.endsWith('.woff2'))) put(file, readFileSync(at('src/fonts', file)));
for (const file of readdirSync(at('src/img'))) put(file, readFileSync(at('src/img', file)));

const { css } = sass.compile(at('src/scss/site.scss'), {
  loadPaths: [at('node_modules')],
  quietDeps: true,
  silenceDeprecations: ['import', 'global-builtin', 'color-functions', 'if-function'],
});
const linked = css.replace(/url\("?([\w.-]+)"?\)/g, (_, f) => {
  if (!manifest[f]) throw new Error(`the styles mention an unknown file: ${f}`);
  return `url(${manifest[f]})`;
});
const small = await transform(linked, { loader: 'css', minify: true, target: ['chrome111', 'firefox113', 'safari16.4'] });
put('site.css', small.code);

const js = await build({ entryPoints: [at('src/js/site.js')], bundle: true, minify: true, format: 'iife', target: 'es2022', write: false });
put('site.js', js.outputFiles[0].contents);
writeFileSync(resolve(content, 'theme.js'), (await transform(readFileSync(at('src/js/theme.js'), 'utf8'), { minify: true, target: 'es2022' })).code.trim());

// the mascot, cut into parts that styles can move (compare apps/radiopyra/src/pyra.rs)
const svg = readFileSync(at('../assets/brand/radiopyra.svg'), 'utf8').split('</g>')[1];
const shapes = [...svg.matchAll(/<(path|ellipse)[\s\S]*?\/>/g)].map((m) => m[0]
  .replace(/ fill-opacity="[^"]*"/, '')
  .replace(/fill="#(\w+)"/, (_, c) => `class="${{ 531802: 'pl', f4b349: 'ps', a2541b: 'pt' }[c]}"`)
  .replace(/ d="([\s\S]*?)"/, (_, d) => ` d="${d.replace(/-?\d+\.\d+/g, (n) => Math.round(n)).replace(/\s+/g, ' ').replace(/ ?([A-Za-z]) ?/g, '$1').trim()}"`)
  .replace(/(\d+\.\d)\d/g, '$1'));
if (shapes.length !== 14) throw new Error('the logo has other shapes than expected');
writeFileSync(at('public/icon.svg'), `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1254 1254">${shapes.join('')
  .replace(/class="p(\w)"/g, (_, c) => `fill="${{ l: '#531802', s: '#f4b349', t: '#a2541b' }[c]}"`)}</svg>`);
const pick = (...n) => n.map((i) => shapes[i]).join('');
const patch = (...n) => n.map((i) => shapes[i].replace('class="pl"', 'class="ps pp"')).join('');
const pyra = `<g class="p-wo">${pick(0, 1)}</g><g class="p-wi">${pick(2, 3)}</g>${pick(4, 5, 6, 7, 11, 12, 13)}\
<g class="p-shut">${pick(8, 9)}</g><g class="p-open">${patch(8, 9)}<g class="p-eyes"><ellipse class="pf" cx="487" cy="742" rx="50" ry="62"/><ellipse class="pf" cx="767" cy="742" rx="50" ry="62"/><g class="p-look"><ellipse class="pw" cx="501" cy="720" rx="17" ry="19"/><ellipse class="pw" cx="781" cy="720" rx="17" ry="19"/></g></g></g>\
<g class="p-smile">${pick(10)}</g><g class="p-laugh">${patch(10)}<path class="pf" d="M512 832Q629 880 746 832Q752 975 629 978Q506 975 512 832Z"/><path class="pm" d="M562 942Q629 896 696 942Q670 966 629 966Q588 966 562 942Z"/></g>`;
writeFileSync(resolve(content, 'pyra.svg'), pyra);

// faces for the error pages: looking for a signal, keeping watch, out of order;
// the usual eyes and smile are holes in the skin, so they get covered first
const cover = patch(8, 9, 10);
const twice = (draw) => draw(487) + draw(767);
const moods = {
  lost: `${cover}<path class="pk" d="M416 640Q472 578 548 612"/><g class="p-scan"><g class="p-eyes">${twice((x) => `<ellipse class="pf" cx="${x}" cy="742" rx="54" ry="66"/><ellipse class="pw" cx="${x + 14}" cy="716" rx="19" ry="21"/>`)}</g></g><ellipse class="pf" cx="629" cy="892" rx="31" ry="38"/>`,
  guard: `${cover}${twice((x) => `<path class="pf" d="M${x - 56} 726H${x + 56}Q${x + 56} 806 ${x} 806Q${x - 56} 806 ${x - 56} 726Z"/><ellipse class="pw" cx="${x + 16}" cy="752" rx="14" ry="14"/><path class="pk" d="M${x - 70} 724H${x + 70}"/>`)}<path class="pk" d="M558 890H700"/>`
    + '<g class="p-lock"><path class="pk" d="M764 990V936a70 70 0 0 1 140 0V990"/><rect class="pf" x="714" y="976" width="240" height="190" rx="40"/><path class="pw" d="M834 1022a30 30 0 0 1 15 56V1114a15 15 0 0 1-30 0V1078a30 30 0 0 1 15-56Z"/></g>',
  broken: `${cover}<g class="p-zap"><path class="pz" d="M462 62L398 160L470 172L408 282"/><path class="pz" d="M792 62L856 160L784 172L846 282"/></g>${twice((x) => `<path class="pk" d="M${x - 46} 696L${x + 46} 788M${x + 46} 696L${x - 46} 788"/>`)}<path class="pk" d="M539 896q30-46 60 0t60 0t60 0"/>`
    + '<g transform="rotate(-22 400 1010)"><rect class="pw" x="300" y="972" width="204" height="78" rx="39"/><path class="pt" d="M382 992h40v38h-40z"/></g>',
};
writeFileSync(resolve(content, 'moods.json'), JSON.stringify(moods));
const theme = readFileSync(resolve(content, 'theme.js'), 'utf8');
const parts = { css: manifest['site.css'], theme, hash: createHash('sha256').update(theme).digest('base64'), pyra, broken: moods.broken };
writeFileSync(at('public/500.html'), readFileSync(at('src/500.html'), 'utf8').replace(/\{\{(\w+)\}\}/g, (_, name) => parts[name]));

const views = readdirSync(at('site/views')).map((f) => readFileSync(at('site/views', f), 'utf8')).join('');
const names = new Set(['windows', 'tux', 'apple', 'usb-drive-fill', ...[...views.matchAll(/icon\('([\w-]+)'/g)].map((m) => m[1])]);
const drawn = {};
for (const n of names) drawn[n] = readFileSync(at('node_modules/bootstrap-icons/icons', `${n}.svg`), 'utf8').match(/<svg[^>]*>([\s\S]*)<\/svg>/)[1].trim().replace(/\s*\n\s*/g, '');
writeFileSync(resolve(content, 'icons.json'), JSON.stringify(drawn));

for (const f of ['CHANGELOG.md', 'CHANGELOG.pl.md', 'CODE_SIGNING_POLICY.md', 'CODE_SIGNING_POLICY.pl.md', 'docs/instrukcja.pl.md', 'docs/user-guide.en.md']) {
  cpSync(at('..', f), resolve(content, basename(f)));
}
cpSync(at('src/assets.htaccess'), resolve(assets, '.htaccess'));
writeFileSync(resolve(content, 'assets.json'), JSON.stringify(manifest, null, 1));
for (const n of ['site.css', 'site.js']) console.log(n, `${(readFileSync(resolve(assets, manifest[n])).length / 1024).toFixed(1)} kB`);
console.log(Object.keys(manifest).length, 'files');
