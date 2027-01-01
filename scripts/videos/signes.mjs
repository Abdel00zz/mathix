/* Les signes de la leçon, dessinés sur le ciel du film. La lettre d'un choix est une constellation ; la coche et la croix aussi.
   Le « ? » est gravé comme dans un beau livre : un plein, deux déliés, une goutte et un point, d'une seule couleur. */
import { cree } from './outils.mjs';

/* p : les étoiles, « x y éclat » dans un carré de 24 ; la première brille le plus. t : les traits, d'une étoile à l'autre. */
const CIEL = {
  A: { p: ['12 3.4 2', '4.9 20.4 1.3', '19.1 20.4 1.5', '7.6 14 .9', '16.4 14 1.1'], t: ['1 3 0 4 2', '3 4'] },
  B: { p: ['17.7 16 1.9', '7 3.8 1.5', '13.9 4.5 .9', '16.1 8.1 1.3', '13.4 11.7 .9', '7 12 1.1', '14.2 19.9 1', '7 20.2 1.4'], t: ['7 5 1 2 3 4 5', '4 0 6 7'] },
  C: { p: ['18.7 6.9 2', '13.2 3.6 1.1', '7.4 6.4 1.4', '5.2 12 1', '7.4 17.6 1.5', '13.2 20.4 1', '18.7 17.1 1.3'], t: ['0 1 2 3 4 5 6'] },
  D: { p: ['18.9 12 2', '6.2 3.8 1.5', '12.9 4.7 1', '17.2 7.7 1', '17.2 16.3 1', '12.9 19.3 1', '6.2 20.2 1.4'], t: ['6 1 2 3 0 4 5 6'] },
  E: { p: ['17.4 3.8 1.9', '7 3.8 1.2', '7 12 1.4', '14.8 12 1.1', '7 20.2 1.2', '17.4 20.2 1.4'], t: ['0 1 2 4 5', '2 3'] },
  F: { p: ['17.4 3.8 2', '7 3.8 1.2', '7 11.8 1.4', '14.8 11.8 1.1', '7 20.6 1.5'], t: ['0 1 2 4', '2 3'] },
  juste: { p: ['20 5.6 2.2', '9.7 18 1.5', '4.2 12.3 1.3'], t: ['2 1 0'] },
  faux: { p: ['12 12 1.3', '5.6 5.6 1.5', '18.4 18.4 1.5', '5.6 18.4 1.5', '18.4 5.6 1.5'], t: ['1 0 2', '3 0 4'] },
};
const svg = (c, vue, d) => `<svg class="${c}" viewBox="${vue}" aria-hidden="true">${d}</svg>`;
/** Une étoile à quatre branches, de rayon r. */
const etoile = (x, y, r) => { const c = r * 0.2; return `M${x} ${y - r}Q${x + c / 2} ${y - c / 2} ${x + r} ${y}Q${x + c / 2} ${y + c / 2} ${x} ${y + r}Q${x - c / 2} ${y + c / 2} ${x - r} ${y}Q${x - c / 2} ${y - c / 2} ${x} ${y - r}Z`; };

/** La constellation `n`. Au-delà de F, la lettre s'écrit. */
export function constellation(n, classe = '') {
  const S = CIEL[n]; if (!S) return n;
  const P = S.p.map(s => s.split(' ').map(Number)), [[x, y, r]] = P;
  return svg(`constellation ${classe}`, '0 0 24 24',
    S.t.map(t => `<path class="fil-ciel" pathLength="1" d="M${t.split(' ').map(i => P[i].slice(0, 2).join(' ')).join('L')}"/>`).join('')
    + P.slice(1).map(([a, b, c]) => `<circle cx="${a}" cy="${b}" r="${c}"/>`).join('') + `<path class="phare" d="${etoile(x, y, 2.1 * r)}"/>`);
}

/* Le « ? » : un délié part de la goutte, s'élargit en plein sur la droite, puis s'affine jusqu'au point. Carré de 20 sur 32. */
const COURBES = [[[4.1, 9.4], [3.4, 4.9], [6.3, 2], [10.2, 2]], [[10.2, 2], [14.5, 2], [17, 4.6], [17, 8.1]], [[17, 8.1], [17, 13.3], [10.2, 13.9], [10.2, 21.6]]];
const plein = v => 0.56 + 1.62 * Math.sin(Math.PI * Math.min(1, v / 0.93) ** 1.12) ** 2.2;
const PLEIN = (() => {
  const G = [], D = [], n = 16;
  COURBES.forEach((b, k) => { for (let i = k ? 1 : 0; i <= n; i++) {
    const t = i / n, u = 1 - t, f = j => u ** 3 * b[0][j] + 3 * u * u * t * b[1][j] + 3 * u * t * t * b[2][j] + t ** 3 * b[3][j], d = j => 3 * (u * u * (b[1][j] - b[0][j]) + 2 * u * t * (b[2][j] - b[1][j]) + t * t * (b[3][j] - b[2][j]));
    const w = plein((k + t) / 3), l = Math.hypot(d(0), d(1)), x = f(0), y = f(1), a = -d(1) / l * w, c = d(0) / l * w;
    G.push(`${(x + a).toFixed(2)} ${(y + c).toFixed(2)}`); D.unshift(`${(x - a).toFixed(2)} ${(y - c).toFixed(2)}`);
  } });
  return `M${G.join('L')}L${D.join('L')}Z`;
})();
const SIGNE = svg('signe-question', '0 0 20 32', `<path d="${PLEIN}"/><circle cx="5.35" cy="9.5" r="1.72"/><circle class="pied-question" cx="10.2" cy="27.4" r="2.05"/>`);

/** Le « ? » de `e`, déjà écrit et mis en lignes, prend ce dessin. Le signe reste dans le texte, pour qui écoute ou copie la page. */
export function interroge(e) {
  const L = [], w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT, n => (n.data.includes('?') && !n.parentElement.closest('.katex,.carte') ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_REJECT)); while (w.nextNode()) L.push(w.currentNode);
  for (let n of L) for (let i; (i = n.data.indexOf('?')) >= 0;) {
    const s = n.splitText(i), suite = s.splitText(1), q = cree('span', 'interro'); s.replaceWith(q);
    cree('span', 'sr', q, '?'); q.insertAdjacentHTML('beforeend', SIGNE);
    n = suite;
  }
  return e;
}
