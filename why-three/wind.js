'use strict';
const byId = id => document.getElementById(id);
const rotor = byId('rotor');
const geometry = byId('rotorScale');
const motion = byId('motion');
const reach = byId('reach');
const price = byId('price');
const reduce = matchMedia('(prefers-reduced-motion: reduce)');
const fmt = new Intl.NumberFormat('en-IE', { maximumFractionDigits: 0 });
const spin = rotor.animate([{ transform: 'rotate(0deg)' }, { transform: 'rotate(360deg)' }],
  { duration: 9200, iterations: Infinity, easing: 'linear' });
function setMotion(on) {
  if (on) spin.play();
  else spin.pause();
  motion.setAttribute('aria-pressed', String(on));
  motion.textContent = on ? 'Ⅱ  Pause' : '▶  Play';
}
setMotion(!reduce.matches);
motion.addEventListener('click', () => setMotion(motion.getAttribute('aria-pressed') !== 'true'));
reduce.addEventListener('change', () => { if (reduce.matches) setMotion(false); });
function render() {
  const count = Number(document.querySelector('input[name="blades"]:checked').value);
  const r = Number(reach.value);
  const delta = Math.round(((r / 50) ** 2 - 1) * 100);
  rotor.replaceChildren();
  for (let i = 0; i < count; i++) {
    const blade = document.createElementNS('http://www.w3.org/2000/svg', 'use');
    blade.setAttribute('href', '#airfoil');
    blade.setAttribute('transform', 'rotate(' + i * 360 / count + ')');
    rotor.append(blade);
  }
  const radius = 3.75 * r;
  byId('disc').setAttribute('r', radius);
  byId('radius').setAttribute('d', 'M0 0H' + radius);
  byId('measurement').setAttribute('transform', 'translate(' + radius * 0.53 + ' 0)');
  geometry.setAttribute('transform', 'scale(' + radius / 200 + ')');
  byId('metres').textContent = byId('length').textContent = r + ' m';
  reach.setAttribute('aria-valuetext', r + ' metres');
  byId('area').textContent = fmt.format(Math.PI * r * r) + ' m²';
  byId('change').textContent = delta === 0
    ? 'At a 50 m radius, all three blade counts sweep this same circle.'
    : Math.abs(delta) + '% ' + (delta > 0 ? 'more' : 'less') + ' area than at 50 m. The blade count leaves the circle unchanged.';
  byId('insight').textContent = ({
    2: 'With two blades, one reaches the top just as the other passes the tower. Different winds at those heights can make the load uneven.',
    3: 'Three blades spaced 120° apart spread the load more evenly as they turn.' + (r === 50 ? ' Try four, then stretch the radius to 55 m.' : ''),
    4: 'One more blade to build and carry. Same circle at the same radius. A fourth can capture a little more energy, but is it worth the cost?'
  })[count];
}
function money() {
  const n = Number(price.value), diff = 80 - n;
  byId('market').textContent = '€' + n;
  price.setAttribute('aria-valuetext', n + ' euros per megawatt-hour');
  byId('direction').textContent = diff > 0 ? '→ €' + diff + ' →' : diff < 0 ? '← €' + (-diff) + ' ←' : '€0';
  byId('balance').textContent = diff > 0
    ? 'The consumer-funded scheme pays the project €' + diff + '.'
    : diff < 0 ? 'The project pays €' + (-diff) + ' back through the scheme for electricity customers.'
    : 'The prices match. Neither side pays a difference.';
}
for (const el of document.querySelectorAll('input[name="blades"]')) el.addEventListener('change', render);
reach.addEventListener('input', render);
price.addEventListener('input', money);
byId('reset').addEventListener('click', () => {
  reach.value = 50;
  document.querySelector('input[value="3"]').checked = true;
  render();
});
for (const input of [reach, price]) input.addEventListener('dblclick', () => {
  input.value = input.defaultValue;
  input.dispatchEvent(new Event('input'));
});
render();
money();
document.querySelectorAll('[hidden]').forEach(el => { el.hidden = false; });
