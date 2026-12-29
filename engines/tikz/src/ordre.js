/* Ordre de peinture, après l'exécution du programme. Deux habitudes du dessin
   à la main, que l'ordre d'écriture du code ne donne pas toujours :
     - une surface pâle passe sous les axes de \repere, qui gardent leur trait ;
     - un petit rond vide (valeur exclue) passe sur le trait qu'il arrête.
   Rien d'autre ne bouge : un objet peint à dessein sur un autre y reste. */
import { lignes, lumi } from './coeur.js';

const BOITES = new WeakMap(), COUPES = new WeakMap();
const peint = c => c && c !== 'none';
const feuilles = n => (n.t === 'g' && !n.a?.transform && !n.a?.['clip-path'] && !n.a?.mask ? (n.e || []).flatMap(feuilles) : [n]);

/** Boîte d'un élément, en pixels ; null si elle n'est pas connue. */
function boite(n) {
  let b = BOITES.get(n); if (b !== undefined) return b;
  b = null;
  if (n.t !== 'g') {
    const m = (+n.a?.['stroke-width'] || 0) * (peint(n.a?.stroke) ? 0.5 : 0);
    for (const L of lignes(n)) for (const [x, y] of L) b = b ? [Math.min(b[0], x - m), Math.min(b[1], y - m), Math.max(b[2], x + m), Math.max(b[3], y + m)] : [x - m, y - m, x + m, y + m];
  }
  BOITES.set(n, b); return b;
}
const touche = (a, b) => !a || !b || (a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]);
const contient = (a, b) => b && a[0] <= b[0] && a[1] <= b[1] && a[2] >= b[2] && a[3] >= b[3];

/** Une surface sans contour, plus proche du papier que de l'encre. */
function pale(n, papier, blanc) {
  const a = n.a || {}; if (n.t !== 'path' || !peint(a.fill) || peint(a.stroke) || a.fill === blanc || a.fill.startsWith('url')) return false;
  const l = lumi(a.fill); return l !== null && Math.abs(papier - l) * (a['fill-opacity'] ?? 1) < 0.45;
}

/** Le quadrillage d'un côté, les axes de l'autre. */
function coupe(n) {
  let r = COUPES.get(n);
  if (!r) { const i = n.e.findIndex(x => x.axe); r = [i ? [{ t: 'g', a: {}, e: n.e.slice(0, i) }] : [], { t: 'g', a: {}, e: n.e.slice(i) }]; COUPES.set(n, r); }
  return r;
}

export function ordonne(G, blanc) {
  const axes = G.findIndex(n => n.t === 'g' && n.e?.some(x => x.axe)), vides = G.filter(n => n.vide);
  if (axes < 0 && !vides.length) return G;
  const papier = lumi(blanc) ?? 1; let R = G;
  if (axes >= 0) {
    const sous = [], reste = [];
    for (const n of G.slice(axes + 1)) {
      const F = feuilles(n);
      if (F.length && F.every(f => pale(f, papier, blanc)) && !reste.some(r => feuilles(r).some(x => (x.t === 'g' || peint(x.a?.fill)) && F.some(f => touche(boite(f), boite(x)))))) sous.push(n); else reste.push(n);
    }
    if (sous.length) { const [sol, traits] = coupe(G[axes]); R = [...G.slice(0, axes), ...sol, ...sous, traits, ...reste]; }
  }
  for (const v of vides) {
    const i = R.indexOf(v), b = boite(v); let j = i;
    for (let k = i + 1; k < R.length; k++) {
      const F = feuilles(R[k]).filter(f => touche(boite(f), b)); if (!F.length) continue;
      if (F.some(f => f.t === 'g' || peint(f.a?.fill) || contient(b, boite(f)))) break; /* un objet posé dans le rond, ou par-dessus */
      j = k;
    }
    if (j > i) R = [...R.slice(0, i), ...R.slice(i + 1, j + 1), v, ...R.slice(j + 1)];
  }
  return R;
}
