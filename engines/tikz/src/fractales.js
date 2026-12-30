/* \fractale[options]{genre} : une fractale, calculée par le cœur Rust (figure_engine/src/fractales.rs).
   Une image (mandelbrot, julia, pascal, automate, chaos, fougere) se peint sur la toile, derrière les traits.
   Un tracé (koch, flocon, sierpinski, tapis, arbre, cote, cases, relief) devient un chemin du dessin. Son ordre peut être
   un nombre à virgule : entre deux entiers, le motif pousse. Sans le cœur, la commande ne dessine rien. */
import { ErreurTikz } from './expression.js';
import { coupe, nu } from './lecture.js';
import { ap, unionBoite } from './geometrie.js';
import { fractaleRust } from './coeur.js';
import { N } from './outils-schemas.js';

const VIOLETS = ['blue!12', 'blue!45', 'violet', 'orange', 'orange!25', 'blue!12'];
const paire = (s, k, d) => { const x = s.O[k]; if (x === undefined || x === true) return d; const q = coupe(nu(x).trim().replace(/^\((.*)\)$/s, '$1'), ',').map(z => s.num(z)); if (q.length !== 2 || !q.every(Number.isFinite)) throw new ErreurTikz(`\\fractale : ${k} attend deux nombres`); return q; };
const teintes = (s, d) => (typeof s.O.teintes === 'string' ? coupe(nu(s.O.teintes), ',') : d).map(n => { const c = s.it.pal.couleur(n.trim()); if (!c) throw new ErreurTikz(`teintes : couleur inconnue « ${n.trim()} »`); return c; });
const place = (s, x, y) => { const e = s.e; return ap(e.m, [x * e.x[0] + y * e.y[0], x * e.x[1] + y * e.y[1]]); };

/* Chaque image : les nombres que le cœur attend, ses couleurs, et si une valeur vaut une couleur (« net »). */
const IMAGES = {
  mandelbrot: (s, c, l) => ({ r: [...c, l, s.opt('iterations', 300)], teintes: teintes(s, VIOLETS) }),
  julia: (s, c, l) => ({ r: [...c, l, s.opt('iterations', 200), ...paire(s, 'c', [-0.4, 0.6])], teintes: teintes(s, VIOLETS) }),
  pascal: s => ({ r: [s.opt('lignes', 32), s.opt('n', 2)], net: true, teintes: teintes(s, ['orange', 'blue!16']) }),
  automate: s => ({ r: [s.opt('lignes', 32), s.opt('regle', 90)], net: true, teintes: teintes(s, ['blue', 'blue!8']) }),
  chaos: s => ({ r: [s.opt('points', 1000), s.opt('sommets', 3), s.opt('rapport', 0.5), 'sans repeter' in s.O ? 1 : 0, s.opt('graine', 1), 0, ...paire(s, 'depart', [0.1, 0.1])], grain: 5, net: true, teintes: teintes(s, ['blue', 'violet', 'orange', 'red', 'magenta']) }),
  fougere: s => ({ r: [s.opt('points', 20000), s.opt('courbure', 0.04), s.opt('graine', 1), 0], grain: 3, teintes: teintes(s, ['blue!35', 'blue', 'violet']) }),
};
const NUMEROS = { mandelbrot: 1, julia: 2, pascal: 3, automate: 4, chaos: 5, fougere: 6 };

function image(s, genre) {
  const D = s.txt('dans', '-1:1,-1:1'), b = coupe(nu(D), ',').map(x => coupe(x, ':').map(z => s.num(z)));
  if (b.length !== 2 || b.some(x => x.length !== 2 || !(x[1] > x[0]))) throw new ErreurTikz('\\fractale : dans attend « {xmin:xmax,ymin:ymax} »');
  const [[x0, x1], [y0, y1]] = b, g = IMAGES[genre](s, paire(s, 'centre', [(x0 + x1) / 2, (y0 + y1) / 2]), s.opt('largeur', x1 - x0));
  if (!g.r.every(Number.isFinite)) throw new ErreurTikz('\\fractale : un réglage n’est pas un nombre');
  const A = place(s, x0, y0), B = place(s, x1, y1), boite = [Math.min(A[0], B[0]), Math.min(A[1], B[1]), Math.max(A[0], B[0]), Math.max(A[1], B[1])], S = s.it.sortie;
  (S.images ||= []).push({ genre: NUMEROS[genre], ...g, epais: s.opt('epaisseur', 1.2) * s.it.px, fond: genre === 'mandelbrot' || genre === 'julia' ? teintes({ ...s, O: { teintes: s.txt('fond', 'black') } })[0] : null,
    boite, op: s.e.s.op ?? 1, sous: s.txt('pinceau', '') || null, rayon: s.opt('rayon', 0.2) * Math.hypot(...s.e.x) });
  S.b = unionBoite(S.b, boite);
  return `% image « ${genre} » : calculée par le moteur, sans équivalent TikZ\n\\path (${N(x0)},${N(y0)}) rectangle (${N(x1)},${N(y1)});`;
}

/* ---------- tracés ---------- */
const ferme = L => ({ L, ferme: 1 }), ouvert = L => ({ L, ferme: 0 });
const couples = (r, i = 0, n = r.length) => { const L = []; for (; i + 1 < n; i += 2) L.push([r[i], r[i + 1]]); return L; };
const demande = (...q) => { const r = fractaleRust(q); return r ? Array.from(r) : null; };
/** Une règle de longueur d avance le long du tracé, comme un compas : les points où elle se pose. */
export function regle(L, d) {
  const R = [L[0]]; let p = L[0];
  if (!(d > 0)) return R;
  for (let i = 1; i < L.length;) {
    const q = L[i]; if (Math.hypot(q[0] - p[0], q[1] - p[1]) < d) { i++; continue; }
    // Le point du segment à la distance d de p : la dichotomie suffit, la distance y passe de moins de d à plus de d.
    let a = L[i - 1], b = q; if (Math.hypot(a[0] - p[0], a[1] - p[1]) >= d) a = p;
    for (let k = 0; k < 30; k++) { const m = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]; if (Math.hypot(m[0] - p[0], m[1] - p[1]) < d) a = m; else b = m; }
    R.push((p = b)); if (R.length > 4000) break;
  }
  return R;
}
/* Chaque tracé : les groupes à dessiner, { style, S }. Un style vide garde celui de l'auteur. */
const TRACES = {
  koch: (s, n) => [{ S: [ouvert(couples(demande(1, n, 0) || []))] }],
  flocon: (s, n) => [{ S: [ferme(couples(demande(1, n, 1) || []).slice(0, -1))] }],
  sierpinski(s, n) {
    const r = demande(2, n) || [0], k = r[0], t = i => ferme(couples(r, 1 + 6 * i, 7 + 6 * i)), G = [{ S: Array.from({ length: k }, (_, i) => t(i)) }];
    if (r.length > 1 + 6 * k) G.push({ style: 'fill=white,draw=none', S: Array.from({ length: k }, (_, i) => t(k + i)) });
    return G;
  },
  tapis(s, n) {
    const r = demande(6, n) || [0], k = r[0], c = i => { const [x, y, d] = r.slice(1 + 3 * i, 4 + 3 * i); return ferme([[x, y], [x + d, y], [x + d, y + d], [x, y + d]]); }, G = [{ S: Array.from({ length: k }, (_, i) => c(i)) }];
    if (r.length > 1 + 3 * k) G.push({ style: 'fill=white,draw=none', S: Array.from({ length: k }, (_, i) => c(k + i)) });
    return G;
  },
  arbre(s, n) {
    const A = paire(s, 'a', [-0.45, 1.7]), B = paire(s, 'b', [0.4, 1.6]), r = demande(3, n, ...A, ...B, s.opt('desordre', 0), s.opt('graine', 1)) || [], haut = Math.max(1, s.opt('ordre max', Math.ceil(n))), ep = s.opt('epaisseur', 5), C = teintes(s, ['blue!70!black', 'blue', 'violet', 'orange']), G = [];
    for (let i = 0; i < r.length; i += 5) (G[r[i + 4]] ||= { S: [] }).S.push(ouvert([[r[i], r[i + 1]], [r[i + 2], r[i + 3]]]));
    G.forEach((g, k) => { const u = (k / haut) * (C.length - 1), j = Math.min(C.length - 2, Math.floor(u)), m = v => C[v].match(/[\d.]+/g).slice(0, 3).map(Number), [a, b] = [m(j), m(j + 1)]; g.s = { trait: `rgb(${a.map((x, i) => Math.round(x + (b[i] - x) * Math.min(1, u - j))).join(',')})`, ep: Math.max(0.45, ep * 0.7 ** k), cap: 'round' }; });
    return G;
  },
  cote(s, n) {
    const L = couples(demande(4, n, s.opt('desordre', 0.3), s.opt('graine', 5)) || []); if (!L.length) return [];
    return 'regle' in s.O ? [{ S: [ouvert(regle(L, s.opt('regle', 0.5)))] }] : [{ S: [ferme(L.slice(0, -1))] }];
  },
  relief: (s, n) => { const L = couples(demande(7, n, s.opt('desordre', 0.3), s.opt('graine', 1)) || []); return L.length ? [{ S: [ferme([...L, [1, -1], [0, -1]])] }] : []; }, // plein jusqu'à y = −1
  cases(s, n) {
    const k = Math.round(s.opt('n', 8)), r = demande(5, n, s.opt('desordre', 0.3), s.opt('graine', 5), k) || [], d = 2 / k;
    return [{ S: couples(r).map(([i, j]) => { const x = i * d - 1, y = j * d - 1; return ferme([[x, y], [x + d, y], [x + d, y + d], [x, y + d]]); }) }];
  },
};
const MAX = { koch: 7, flocon: 7, sierpinski: 8, tapis: 5, arbre: 12, cote: 9, cases: 9, relief: 10 };

function trace(s, genre) {
  const n = s.opt('ordre', 4); if (!(n >= 0 && n <= MAX[genre])) throw new ErreurTikz(`\\fractale{${genre}} : ordre de 0 à ${MAX[genre]}`);
  const e = s.it.applique(s.style, { ...s.e, n: {} }, s.env), T = [];
  for (const g of TRACES[genre](s, n)) {
    if (!g?.S.length || g.S[0].L.length < 1) continue;
    const f = g.style ? s.it.applique(g.style, e, s.env) : g.s ? { ...e, s: { ...e.s, ...g.s } } : e;
    s.it.compte(g.S.reduce((q, c) => q + c.L.length, 0));
    s.it.trace(g.S.map(({ L, ferme: plein }) => { const P = L.map(p => place(s, p[0], p[1])); return { p0: P[0], g: [...P.slice(1), ...(plein ? [P[0]] : [])].map(p => ({ p })), ferme: plein }; }), f, 'draw');
    T.push(() => `\\path[${[s.style, g.style || (g.s ? `draw,line width=${N(g.s.ep)}pt` : '')].filter(Boolean).join(',') || 'draw'}] ${g.S.map(({ L, ferme: plein }) => L.map(p => `(${N(p[0])},${N(p[1])})`).join(' -- ') + (plein ? ' -- cycle' : '')).join(' ')};`);
  }
  return () => T.map(f => f()).join('\n');
}

export const FRACTALES = {
  fractale: { o: ['dans', 'centre', 'largeur', 'iterations', 'teintes', 'fond', 'c', 'lignes', 'n', 'regle', 'points', 'sommets', 'rapport', 'sans repeter', 'graine', 'depart', 'courbure', 'epaisseur', 'pinceau', 'rayon', 'ordre', 'ordre max', 'a', 'b', 'desordre'], f(s) {
    const genre = nu(s.arg(0)).trim(); if (!(genre in IMAGES) && !(genre in TRACES)) throw new ErreurTikz(`\\fractale : « ${genre} » inconnue. Écrivez ${[...Object.keys(IMAGES), ...Object.keys(TRACES)].join(', ')}.`);
    s.effet = genre in IMAGES ? image(s, genre) : trace(s, genre);
    return '';
  } },
};
