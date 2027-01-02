'use strict';
const film = document.querySelector('#film');
const jump = document.querySelector('.jump');
const buttons = [...jump.querySelectorAll('button')];
const motion = matchMedia('(prefers-reduced-motion: reduce)');

function highlight() {
  const t = film.currentTime;
  const active = t < 3.2 ? 0 : t < 6.2 ? 1 : t < 9.2 ? 2 : t < 11.68 ? 3 : -1;
  buttons.forEach((b, i) => {
    if (i === active) b.setAttribute('aria-current', 'true');
    else b.removeAttribute('aria-current');
  });
}
buttons.forEach(b => b.addEventListener('click', () => {
  film.currentTime = Number(b.dataset.time);
  highlight();
  film.play().catch(() => film.focus());
}));
film.addEventListener('timeupdate', highlight);
film.addEventListener('error', () => { jump.hidden = true; });
motion.addEventListener('change', () => { if (motion.matches) film.pause(); });
jump.hidden = !!film.error;
highlight();
if (!motion.matches) film.play().catch(() => {});
