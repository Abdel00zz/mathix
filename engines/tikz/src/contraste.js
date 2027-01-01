/* Un texte posé sur une surface colorée : se lit-il encore ? Le contraste est mesuré comme le voit l'élève, toutes les
   couches transparentes comprises. La couleur choisie par l'auteur ne change jamais ; sous le seuil, un liseré détache les lettres. */
import { lignes, matrice, mul } from './coeur.js';
import { nappeFond } from './gpu.js';

/* Regardé à l'écran, à la taille d'une fiche : du blanc sur un bleu moyen (2,9) se lit, du rouge sur ce même bleu (2,1) ne se lit plus. */
const SEUIL = 2.7, LU = new Map();
/* « rgb(37,78,190) », « #fff » → [37, 78, 190] ; null pour un dégradé ou un motif */
function rvb(c) {
  let r = LU.get(c); if (r !== undefined) return r;
  const m = /^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)/.exec(c || ''), h = /^#([\da-f]{3}|[\da-f]{6})$/i.exec(c || '');
  r = m ? [+m[1], +m[2], +m[3]] : h ? (h[1].length === 3 ? [...h[1]].map(x => x + x) : h[1].match(/../g)).map(x => parseInt(x, 16)) : null;
  if (LU.size > 500) LU.clear(); LU.set(c, r); return r;
}
const clarte = c => { const [r, v, b] = c.map(x => (x /= 255) <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4); return 0.2126 * r + 0.7152 * v + 0.0722 * b; };
/** Rapport de contraste de deux couleurs [r, v, b] : de 1, invisible, à 21. */
export function contraste(a, b) { const x = clarte(a), y = clarte(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); }

/** Les surfaces colorées du dessin, de la plus profonde à la plus haute. */
export function surfaces(svg) {
  const R = [];
  (function visite(N, m, op) {
    for (const n of N) {
      const a = n.a || {}, o = op * (a.opacity ?? 1), M = a.transform ? mul(m, matrice(a.transform)) : m; if (o < 0.03) continue;
      if (n.t === 'g') { visite(n.e || [], M, o); continue; }
      const f = o * (a['fill-opacity'] ?? 1); if (n.filet || !a.fill || a.fill === 'none' || f < 0.03) continue; // un filet est un trait, pas une surface
      const L = lignes(n).filter(l => l.length > 2).map(l => l.map(p => [M[0] * p[0] + M[2] * p[1] + M[4], M[1] * p[0] + M[3] * p[1] + M[5]])); if (!L.length) continue;
      const b = [Infinity, Infinity, -Infinity, -Infinity]; for (const l of L) for (const [x, y] of l) { if (x < b[0]) b[0] = x; if (y < b[1]) b[1] = y; if (x > b[2]) b[2] = x; if (y > b[3]) b[3] = y; }
      if (Math.max(b[2] - b[0], b[3] - b[1]) > 16) R.push({ L, b, c: rvb(a.fill), f });
    }
  })(svg, [1, 0, 0, 1, 0, 0], 1);
  return R;
}
const dedans = ({ L, b }, x, y) => {
  if (x < b[0] || x > b[2] || y < b[1] || y > b[3]) return false; let r = false;
  for (const l of L) for (let i = 0, j = l.length - 1; i < l.length; j = i++) if (l[i][1] > y !== l[j][1] > y && x < ((l[j][0] - l[i][0]) * (y - l[i][1])) / (l[j][1] - l[i][1]) + l[i][0]) r = !r;
  return r;
};
/** Le plus faible contraste d'une étiquette avec les surfaces qui la portent ; null sur le papier nu ou sous un dégradé. */
export function contrasteSur(e, S, papier) {
  const t = rvb(e.coul), p = rvb(papier); if (!t || !p) return null;
  const a = ((e.rot || 0) * Math.PI) / 180, w = 0.3 * e.w * (e.z ?? 1); let pire = null;
  for (const u of [-w, 0, w]) {
    const x = e.x + u * Math.cos(a), y = e.y + u * Math.sin(a); let c = p, pose = false;
    for (const s of S) if (dedans(s, x, y)) { if (!s.c) return null; c = c.map((v, i) => v + (s.c[i] - v) * s.f); pose = true; }
    if (pose) { const k = contraste(t, c); if (pire === null || k < pire) pire = k; }
  }
  return pire;
}
/** La scène, où chaque étiquette illisible sur sa surface reçoit un liseré : papier ou encre, le plus loin de la couleur des lettres. */
export function detache(s, papier, encre) {
  if (!s.etiquettes.length || nappeFond(s.svg)) return s;
  const S = surfaces(s.svg); if (!S.length) return s; let change = false;
  const E = s.etiquettes.map(e => {
    const k = (e.op ?? 1) > 0 ? contrasteSur(e, S, papier) : null; if (k === null || k >= SEUIL) return e;
    const c = rvb(e.coul); change = true; return { ...e, lisere: contraste(c, rvb(papier)) >= contraste(c, rvb(encre)) ? papier : encre };
  });
  return change ? { ...s, etiquettes: E } : s;
}
