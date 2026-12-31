'use strict';

const film = document.querySelector('#film');
const shortcuts = document.querySelector('#shortcuts');
const chapters = Array.from(document.querySelectorAll('[data-time]'));
const slow = document.querySelector('#slow');
const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

function highlightChapter() {
  const active = chapters.filter(button => Number(button.dataset.time) <= film.currentTime).pop();
  for (const button of chapters) {
    if (button === active) button.setAttribute('aria-current', 'true');
    else button.removeAttribute('aria-current');
  }
}

function play() {
  // Native controls stay available if the browser blocks automatic playback.
  film.play().catch(() => {});
}

function showFallback() {
  shortcuts.hidden = true;
  document.querySelector('#fallback').hidden = false;
}

for (const button of chapters) {
  button.addEventListener('click', () => {
    film.currentTime = Number(button.dataset.time);
    highlightChapter();
    play();
    const box = film.getBoundingClientRect();
    if (box.top < 0 || box.bottom > window.innerHeight) {
      film.scrollIntoView({block: 'center', behavior: 'instant'});
    }
  });
}
slow.addEventListener('click', () => {
  film.playbackRate = film.playbackRate === 0.5 ? 1 : 0.5;
});
film.addEventListener('ratechange', () => {
  slow.setAttribute('aria-pressed', String(film.playbackRate === 0.5));
});
film.addEventListener('timeupdate', highlightChapter);
film.addEventListener('seeked', highlightChapter);
film.addEventListener('error', showFallback);
film.querySelector('source').addEventListener('error', showFallback);
highlightChapter();
if (film.error || film.networkState === HTMLMediaElement.NETWORK_NO_SOURCE) {
  showFallback();
} else {
  shortcuts.hidden = false;
  if (!reducedMotion.matches && !navigator.connection?.saveData) play();
}
