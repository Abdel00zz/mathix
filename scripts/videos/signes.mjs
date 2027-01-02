/* Les signes de la leçon, gravés comme les capitales d'un beau livre : des pleins, des déliés, des empattements fins, d'une seule couleur.
   La lettre d'un choix, la coche, la croix et le « ? » viennent de la même main. */
import { cree } from './outils.mjs';

/** Un fût de `l` de large, posé sur ses deux empattements. */
const fut = (x, l, bas = 20) => `M${x - 1.5} 4H${x + l + 1.5}v.46Q${x + l} 4.6 ${x + l} 6.3V${bas - 2.3}Q${x + l} ${bas - 0.6} ${x + l + 1.5} ${bas - 0.46}V${bas}H${x - 1.5}v-.46Q${x} ${bas - 0.6} ${x} ${bas - 2.3}V6.3Q${x} 4.6 ${x - 1.5} 4.46Z`;
/** Les bras de E et de F : un délié, et sa petite voile au bout. */
const BRAS = ['M8.6 4H17.5L17.9 8.1H17.42C17 5.9 16 4.74 13.7 4.74H8.6Z', 'M8.6 11.5H13C14.1 11.5 14.5 10.9 14.6 9.7H15.06V14.06H14.6C14.5 12.8 14.1 12.24 13 12.24H8.6Z'];
/* Une capitale par ligne, dans un carré de 24, hautes de 16. Chaque morceau se remplit seul : un œil se découpe dans sa panse. */
const GRAVES = {
  A: ['M11.2 3.5H12.7L18.7 18C19.1 19 19.6 19.46 20.5 19.54V20H14.3V19.54C15.7 19.46 16.1 19 15.7 18L10.51 5.47Z', 'M11.2 3.5L11.55 5.9L7.35 18C6.95 19 7.4 19.46 8.7 19.54V20H3.8V19.54C5 19.46 5.75 19 6.15 18Z', 'M8.3 13.9H15V14.66H8Z'],
  B: [fut(6.3, 2.6), 'M7.4 4H12.4C15.8 4 17.6 5.5 17.6 7.8C17.6 10 16 11.5 12.9 11.78H7.4ZM8.9 4.74V11.06H11.8C13.9 11.06 14.8 10 14.8 7.86C14.8 5.8 13.9 4.74 11.9 4.74Z', 'M7.4 11.06H12.9C17 11.2 19.1 12.9 19.1 15.6C19.1 18.5 16.8 20 12.9 20H7.4ZM8.9 11.8V19.26H12.2C14.9 19.26 16.1 18.1 16.1 15.6C16.1 13.1 14.9 11.8 12.1 11.8Z'],
  C: ['M19.1 8.9H18.6C17.8 6.1 16 4.44 13.3 4.44C9.6 4.44 7.7 7.3 7.7 12C7.7 16.7 9.6 19.56 13.3 19.56C16 19.56 18 18 19 15.2L19.56 15.4C18.6 18.6 16.4 20.36 13 20.36C7.9 20.36 4.5 17 4.5 12C4.5 7 7.9 3.64 13 3.64C14.9 3.64 16.4 4.1 17.6 4.9L18.4 3.8H19.1Z'],
  D: [fut(5.3, 2.6), 'M6.4 4H11.2C17 4 20.3 7 20.3 12C20.3 17 17 20 11.2 20H6.4ZM7.9 4.74V19.26H10.9C15 19.26 17.2 16.8 17.2 12C17.2 7.2 15 4.74 10.9 4.74Z'],
  E: [fut(6.5, 2.6), ...BRAS, 'M8.6 20H17.9L18.7 15.5H18.2C17.6 18 16.6 19.26 14 19.26H8.6Z'],
  F: [fut(6.9, 2.6), ...BRAS],
  juste: ['M4.3 12.6C6.6 13 8.3 14.6 9.5 16.9C11.9 11.8 15.2 7.7 19.9 4.3L20.4 4.9C16.2 8.9 13 13.9 10.7 20H8.9C7.7 17 6.2 14.9 4 13.6Z'],
  faux: ['M4.9 5.5C5.3 4.9 5.9 4.5 6.7 4.4C10.4 9.7 14.4 14.3 19.2 18.3C18.8 18.9 18.2 19.4 17.4 19.6C12.7 15.5 8.5 10.8 4.9 5.5Z', 'M18.1 4.4L18.9 5.1C13.9 9.4 9.7 14.3 6.1 19.7L5.1 19C8.9 13.5 13.1 8.6 18.1 4.4Z'],
};
const svg = (c, vue, d) => `<svg class="${c}" viewBox="${vue}" aria-hidden="true">${d}</svg>`;

/** La lettre `n` d'un choix, la coche (`juste`) ou la croix (`faux`). Au-delà de F, la lettre s'écrit. */
export const grave = n => (GRAVES[n] ? svg('grave', '0 0 24 24', GRAVES[n].map(d => `<path fill-rule="evenodd" d="${d}"/>`).join('')) : n);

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
