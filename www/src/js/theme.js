// Inline in <head>, before anything is drawn: the theme and the wish for
// calm, either chosen here before or taken from the system.
{
  const root = document.documentElement;
  const system = (query) => matchMedia(query).matches;
  let saved = {};
  try { saved = { theme: localStorage.getItem('theme'), motion: localStorage.getItem('motion') }; } catch { /* storage is off */ }
  root.classList.add('js');
  root.dataset.bsTheme = saved.theme || (system('(prefers-color-scheme: dark)') ? 'dark' : 'light');
  if (saved.motion ? saved.motion === 'off' : system('(prefers-reduced-motion: reduce)')) root.classList.add('calm');
}
