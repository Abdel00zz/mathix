/* « %! montre A -- (3,0) » : une main fait le geste attendu, en transparence. Elle s'en va au premier geste de l'élève. */
import { calme, h } from './outils.js';

const MAIN = '<svg viewBox="0 0 32 32" aria-hidden="true"><path d="M12.2 17.5V6.6a2.4 2.4 0 0 1 4.8 0v7.2l6.3 1.3c1.9.4 3.1 2.1 2.9 4l-.6 5.2a5.4 5.4 0 0 1-5.4 4.8h-3.4a6 6 0 0 1-4.7-2.3l-5-6.4a2.2 2.2 0 0 1 3.3-2.9z"/></svg>';

export function construisGuide(figure) {
  figure.main?.remove();
  figure.main = null;
  if (!figure.D.montre || figure.o.fixe || figure.touchee) return;
  const m = (figure.main = h('div', 'mt-guide', figure.r.boite, MAIN));
  const part = () => {
    if (figure.main !== m) return;
    figure.main = null;
    m.remove();
  };
  figure.racine.addEventListener('pointerdown', part, { once: true });
  figure.sur('change', part);
}
/** La main suit le cadrage : ses deux bouts se comptent en pixels de la figure. */
export function poseGuide(figure) {
  const m = figure.main;
  if (!m) return;
  const L = figure.D.montre.map((s) => {
    const p = figure.repere(s);
    return [p[0] * figure.k - figure.ox, -p[1] * figure.D.ey * figure.k - figure.oy].map((x) => Math.round(x * 10) / 10);
  });
  const [a, b = a] = L,
    cle = L.join();
  if (m.cle === cle) return;
  m.cle = cle;
  const en = (p, e = 1) => `translate(${p[0]}px,${p[1]}px) scale(${e})`;
  m.style.transform = en(a);
  m.geste?.cancel();
  if (calme() || !m.animate) return void m.classList.add('mt-immobile');
  const vu = (offset, p, e, opacity = 1) => ({ offset, opacity, transform: en(p, e) });
  m.geste = m.animate(
    L.length > 1
      ? [vu(0, a, 1.15, 0), vu(0.14, a, 1), vu(0.22, a, 1), vu(0.7, b, 1), vu(0.8, b, 1), vu(0.94, b, 1.15, 0), vu(1, b, 1.15, 0)]
      : [vu(0, a, 1.2, 0), vu(0.25, a, 1.1), vu(0.45, a, 0.9), vu(0.7, a, 1.1), vu(1, a, 1.2, 0)],
    { duration: 2800, delay: 800, iterations: Infinity, easing: 'linear' }
  );
}
