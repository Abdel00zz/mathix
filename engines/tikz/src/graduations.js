/* Les graduations d'un axe : un pas rond, assez large pour que deux nombres voisins ne se touchent pas,
   et des nombres écrits à la française. Partagé par \\repere et par les repères de pgfplots. */

/** Pas « rond » : 1, 2 ou 5 fois une puissance de 10, pour n intervalles au plus. */
export function pasRond(etendue, n) { const b = etendue / Math.max(1, n), p = 10 ** Math.floor(Math.log10(b)), m = b / p; return (m <= 1.0001 ? 1 : m <= 2.0001 ? 2 : m <= 5.0001 ? 5 : 10) * p; }

/** Le pas rond le plus proche de n intervalles, un peu plus ou un peu moins : celui que choisit pgfplots. */
export function pasProche(etendue, n) { const b = etendue / Math.max(1, n), p = 10 ** Math.floor(Math.log10(b)), m = b / p; return (m < Math.SQRT2 ? 1 : m < Math.sqrt(10) ? 2 : m < Math.sqrt(50) ? 5 : 10) * p; }

/** Douze chiffres au plus, sans exposant : 0.30000000000000004 redevient 0.3. */
export const rond = x => { const t = String(+(+x).toPrecision(12)); return /e/.test(t) ? (+x).toFixed(12).replace(/0+$/, '').replace(/\.$/, '') : t; };

/** Un nombre d'axe, en LaTeX : virgule décimale, milliers séparés, puissance de 10 pour les très grands et les très petits. */
export function nombreAxe(x) {
  x = +x; const a = Math.abs(x);
  if (a && (a >= 1e6 || a < 1e-4)) { const e = Math.floor(Math.log10(a) + 1e-9), m = +(x / 10 ** e).toPrecision(6); return `${Math.abs(m) === 1 ? (m < 0 ? '-' : '') : `${String(m).replace('.', '{,}')}\\cdot `}10^{${e}}`; }
  const [e, d] = rond(x).split('.'); return (a >= 1e4 ? e.replace(/\B(?=(\d{3})+$)/g, '\\,') : e) + (d ? `{,}${d}` : '');
}
/** Nombre de signes que prend ce nombre à l'écran. */
export const longueurNombre = x => { const a = Math.abs(x); return a && (a >= 1e6 || a < 1e-4) ? 6 : rond(x).length + (x < 0 ? 0.6 : 0) + (a >= 1e4 ? 1 : 0); };
export const largeurNombres = (a, b, p) => Math.max(...[a, b].map(z => longueurNombre(Math.trunc(z / p) * p)));

/** Le pas d'un axe de a à b. `place(p)` : l'écart qu'il faut entre deux graduations de pas p, dans l'unité de l'axe.
    Le pas 1 reste la règle : on n'en change que si les nombres se touchent, et alors on les espace vraiment, ou si aucun entier ne tombe sur l'axe.
    `serre` : dans une vue que l'on agrandit, il en faut trois. */
export function pasAxe(a, b, serre, place) {
  const entiers = Math.floor(b + 1e-9) - Math.ceil(a - 1e-9) + 1 - (a <= 0 && b >= 0 ? 1 : 0);
  let p = entiers > (serre ? 2 : 0) ? 1 : pasRond(b - a, 5);
  if (p === 1 && place(1, 0) <= 1) return 1;
  for (let i = 0; i < 60 && p < place(p, 1); i++) p = pasRond(p * 1.5, 1);
  return p;
}
/** En combien de parts couper ce pas : 1 et 5 en cinq, 2 en quatre. */
export const divise = p => (Math.round(p / 10 ** Math.floor(Math.log10(p) + 1e-9)) === 2 ? 4 : 5);
