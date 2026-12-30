const root = document.documentElement;
const $ = (s, from = document) => from.querySelector(s);
const $$ = (s, from = document) => [...from.querySelectorAll(s)];
const keep = (key, value) => { try { localStorage.setItem(key, value); } catch { /* storage is off */ } };

// ---- theme and movement
const themeButton = $('[data-act=theme]');
const motionButton = $('[data-act=motion]');

function showTheme(picked) {
  const dark = root.dataset.bsTheme === 'dark';
  themeButton.setAttribute('aria-pressed', dark);
  if (!picked) return;
  $$('source[data-theme=dark]').forEach((s) => { s.media = dark ? 'all' : 'not all'; });
  $$('meta[name=theme-color]').forEach((m) => { m.content = dark ? '#4a1d06' : '#f7b54b'; });
}
themeButton.addEventListener('click', () => {
  root.dataset.bsTheme = root.dataset.bsTheme === 'dark' ? 'light' : 'dark';
  keep('theme', root.dataset.bsTheme);
  showTheme(true);
});
showTheme(root.dataset.bsTheme === 'dark' !== matchMedia('(prefers-color-scheme: dark)').matches);

const calm = () => root.classList.contains('calm');
motionButton.setAttribute('aria-pressed', calm());
motionButton.addEventListener('click', () => {
  root.classList.toggle('calm');
  motionButton.setAttribute('aria-pressed', calm());
  keep('motion', calm() ? 'off' : 'on');
});

// ---- menu on small screens
const menuButton = $('.menu-button');
const menu = $('.menu');
const openMenu = (open) => {
  menu.classList.toggle('open', open);
  menuButton.setAttribute('aria-expanded', open);
};
menuButton.addEventListener('click', () => openMenu(!menu.classList.contains('open')));
menu.addEventListener('click', (e) => { if (e.target.closest('a')) openMenu(false); });
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && menu.classList.contains('open')) { openMenu(false); menuButton.focus(); }
});

// ---- list of languages: a <details>, so it also works without this
const langs = $('.langs');
const closeLangs = (back) => {
  if (!langs.open) return;
  langs.open = false;
  if (back) $('summary', langs).focus();
};
langs.addEventListener('toggle', () => { if (langs.open) openMenu(false); });
langs.addEventListener('focusout', (e) => { if (e.relatedTarget && !langs.contains(e.relatedTarget)) closeLangs(); });
langs.addEventListener('keydown', (e) => {
  const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
  if (!step) return;
  e.preventDefault();
  const links = $$('a', langs);
  const i = links.indexOf(document.activeElement);
  langs.open = true;
  (i < 0 ? $('[aria-current]', langs) : links[(i + step + links.length) % links.length]).focus();
});
document.addEventListener('click', (e) => { if (!langs.contains(e.target)) closeLangs(); });
document.addEventListener('keydown', (e) => { if (e.key === 'Escape') closeLangs(true); });

// ---- parts of a section come in one after another
const groups = new Map();
const reveal = new IntersectionObserver((seen) => {
  for (const { target, isIntersecting } of seen) {
    if (isIntersecting) { target.classList.add('in'); reveal.unobserve(target); }
  }
}, { rootMargin: '0px 0px -8% 0px' });
$$('[data-in]').forEach((el) => {
  if (el.getBoundingClientRect().top < innerHeight) { el.classList.add('in'); return; }
  const i = groups.get(el.parentElement) ?? 0;
  groups.set(el.parentElement, i + 1);
  el.style.setProperty('--wait', `${Math.min(i, 4) * 70}ms`);
  reveal.observe(el);
});
root.classList.add('reveal');

// ---- back to the top
const far = () => root.classList.toggle('scrolled', scrollY > innerHeight * 0.8);
addEventListener('scroll', far, { passive: true });
far();
$('[data-act=up]').addEventListener('click', () => {
  scrollTo({ top: 0 });
  $('.brand').focus({ preventScroll: true });
});

// ---- the pyra: rests out of sight, looks at the cursor, laughs when poked
const pyras = $$('.pyra:not(.still)');
const rest = new IntersectionObserver((seen) => seen.forEach((s) => s.target.classList.toggle('away', !s.isIntersecting)));
pyras.forEach((p) => rest.observe(p));

let cursor = null;
let tired = 0;
addEventListener('pointermove', (e) => {
  if (e.pointerType !== 'mouse') return;
  if (!cursor) requestAnimationFrame(follow);
  cursor = e;
}, { passive: true });
function follow() {
  const { clientX, clientY } = cursor;
  cursor = null;
  for (const p of pyras) {
    if (p.classList.contains('away')) continue;
    const box = p.getBoundingClientRect();
    const dx = clientX - (box.left + box.width / 2);
    const dy = clientY - (box.top + box.height * .59);
    const far = Math.hypot(dx, dy) || 1;
    const k = Math.min(far / 300, 1);
    p.style.setProperty('--lx', (dx / far * 26 * k - 14 * k).toFixed(1));
    p.style.setProperty('--ly', (dy / far * 34 * k + 20 * k).toFixed(1));
    p.classList.add('watch');
  }
  clearTimeout(tired);
  tired = setTimeout(() => pyras.forEach((p) => p.classList.remove('watch')), 2500);
}

function laugh(pyra) {
  clearTimeout(pyra.laughing);
  pyra.classList.remove('laugh');
  void pyra.getBoundingClientRect();
  pyra.classList.add('laugh');
  pyra.laughing = setTimeout(() => pyra.classList.remove('laugh'), 1500);
}
$$('[data-act=poke]').forEach((b) => b.addEventListener('click', () => laugh($('.pyra', b))));

// ---- light and dark window side by side
$('[data-act=compare]')?.addEventListener('input', (e) => e.target.parentElement.style.setProperty('--x', e.target.value / 100));

// ---- station search
const form = $('.search');
if (form) {
  const field = form.elements.q;
  const results = $('.results');
  let asked = field.value.trim();
  let request = null;
  let timer = 0;

  async function search(remember) {
    const q = field.value.trim();
    if (q === asked) return;
    asked = q;
    request?.abort();
    request = new AbortController();
    results.classList.add('busy');
    try {
      const reply = await fetch(`${form.dataset.parts}?czesc=1&q=${encodeURIComponent(q)}`, { signal: request.signal });
      if (!reply.ok) throw new Error(reply.status);
      results.innerHTML = await reply.text();
      mark();
      results.classList.remove('busy');
      if (remember) history.replaceState(null, '', q ? `?q=${encodeURIComponent(q)}` : location.pathname);
    } catch (error) {
      if (error.name !== 'AbortError') { asked = null; results.classList.remove('busy'); }
    }
  }
  field.addEventListener('input', () => { clearTimeout(timer); timer = setTimeout(search, 180); });
  form.addEventListener('submit', (e) => { e.preventDefault(); clearTimeout(timer); search(true); });
  $('.examples').addEventListener('click', (e) => {
    const link = e.target.closest('[data-q]');
    if (!link) return;
    e.preventDefault();
    field.value = link.dataset.q;
    search(true);
  });

  // ---- player
  const player = $('.player');
  const name = $('.player-name');
  const state = $('.player-state');
  const say = (what) => { state.textContent = player.dataset[what]; };
  let audio = null;
  let now = null; // { url, name }
  let waiting = 0;

  function mark() {
    for (const b of $$('.play[data-url]')) {
      const on = now?.url === b.dataset.url;
      b.classList.toggle('on', on);
      b.setAttribute('aria-pressed', on);
    }
  }
  function silence() {
    clearTimeout(waiting);
    if (audio) { audio.onplaying = audio.onerror = null; audio.pause(); audio.removeAttribute('src'); audio.load(); audio = null; }
    root.classList.remove('playing');
  }
  function stop() {
    silence();
    now = null;
    player.hidden = true;
    mark();
  }
  function play(station, onFail) {
    silence();
    now = station;
    player.hidden = false;
    name.textContent = station.name;
    say('loading');
    mark();
    const failed = () => {
      if (now !== station) return;
      silence();
      if (onFail) { onFail(); return; }
      now = null;
      mark();
      say('failed');
    };
    audio = new Audio(station.url);
    audio.volume = volume.value / 100;
    audio.onplaying = () => { clearTimeout(waiting); root.classList.add('playing'); say('playing'); };
    audio.onerror = failed;
    audio.play().catch((e) => { if (e.name !== 'AbortError') failed(); });
    waiting = setTimeout(failed, 12000);
    if ('mediaSession' in navigator) {
      navigator.mediaSession.metadata = new MediaMetadata({ title: station.name, artist: 'RadioPyra' });
      navigator.mediaSession.setActionHandler('stop', stop);
      navigator.mediaSession.setActionHandler('pause', stop);
    }
  }
  const volume = $('input', player);
  volume.addEventListener('input', () => { if (audio) audio.volume = volume.value / 100; });
  $('[data-act=stop]').addEventListener('click', () => {
    const from = $('.play.on') ?? $('[data-act=random]');
    stop();
    from.focus({ preventScroll: true });
  });
  results.addEventListener('click', (e) => {
    const b = e.target.closest('.play[data-url]');
    if (!b) return;
    if (now?.url === b.dataset.url) stop();
    else play({ url: b.dataset.url, name: b.dataset.name });
  });

  // one by lot; when it does not play, another one, up to four times
  async function draw(left) {
    silence();
    player.hidden = false;
    name.textContent = '';
    say('drawing');
    try {
      const station = await (await fetch(`${form.dataset.parts}?los=1`)).json();
      if (!station) throw new Error('no stations');
      play({ url: station.url, name: `${station.name}, ${station.facts}` }, left > 1 ? () => draw(left - 1) : null);
    } catch { say('failed'); }
  }
  $('[data-act=random]').addEventListener('click', () => { draw(4); pyras.forEach(laugh); });
}
