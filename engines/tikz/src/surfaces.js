/* Surfaces paramétrées : \solide[x={…},y={…},z={…},domaine u={…},domaine v={…},nom=S]{nappe}, puis ce
   qui s'y trace. Le cœur Rust (surface.rs) donne le contour apparent, la courbure, les géodésiques et
   ce qui est caché. Sans lui, la surface se dessine en facettes et les courbes d'un seul trait. */
import { compile, ErreurTikz } from './expression.js';
import { coupe, nu } from './lecture.js';
import { ap } from './geometrie.js';
import { traduit, avecValeurs } from './programme.js';
import { coeurPret, nappeRust, courbesRust, repereRust, frenetRust } from './coeur.js';
import { peintFacettes } from './nappe.js';
import { add, sub, pdt, vec, unite } from './vecteurs3.js';
import { N } from './outils-schemas.js';

/* ---------- décrire une surface ---------- */
const programmes = new Map();
function programme(source, variables, env) {
  const cle = variables.join() + '|' + source;
  let p = programmes.get(cle);
  if (p === undefined) { if (programmes.size > 400) programmes.clear(); programmes.set(cle, (p = traduit(source, variables))); }
  if (!p) throw new ErreurTikz(`Surface : « ${source} » sort des opérations et fonctions usuelles.`);
  const code = avecValeurs(p, env);
  if (!code) throw new ErreurTikz(`Surface : une variable n’a pas de valeur dans « ${source} ».`);
  return code;
}
const ecrit = l => l.flatMap(c => [c.length, ...c]);

const TYPES = {
  nappe: s => ({ variables: ['u', 'v'], sources: ['x', 'y', 'z'].map(k => s.O[k] ?? '0'), domaines: [s.domaine('domaine u', 0, 1), s.domaine('domaine v', 0, 1)], maille: [48, 30], reseau: [12, 8] }),
  surface: s => ({ variables: ['x', 'y'], sources: ['\\x', '\\y', s.O.z || '0'], domaines: [s.domaine('domaine x', -2, 2), s.domaine('domaine y', -2, 2)], maille: [36, 36], reseau: [10, 10] }),
  tore: s => {
    const r = s.num('rayon', 1), q = s.num('petit rayon', r * 0.35), d = `(${N(r)}+${N(q)}*cos(\\v))`;
    return { variables: ['u', 'v'], sources: [`${d}*cos(\\u)`, `${d}*sin(\\u)`, `${N(q)}*sin(\\v)`], domaines: [[0, 360], [0, 360]], maille: [60, 30], reseau: [18, 9] };
  },
  // La sphère a son propre dessin ; ici, seulement ses coordonnées : longitude, puis latitude.
  sphere: s => {
    const r = N(s.num('rayon', 1));
    return { variables: ['u', 'v'], sources: [`${r}*cos(\\u)*cos(\\v)`, `${r}*sin(\\u)*cos(\\v)`, `${r}*sin(\\v)`], domaines: [[0, 360], [-90, 90]], maille: [60, 30], reseau: [12, 6] };
  },
};
const OPTIONS = ['nom', 'contour', 'bord', 'reseau', 'couleur', 'teintes', 'derriere'];
export const estNappe = s => s.type === 'nappe' || (s.type in TYPES && OPTIONS.some(k => k in s.O));
/** Le maillage simple de la même surface, quand le cœur manque. */
export function mailleSimple(s) {
  const { variables: [a, b], sources, domaines: [[u0, u1], [v0, v1]], maille } = TYPES[s.type](s);
  const F = sources.map(x => compile(nu(x))), w = s.env.enfant(), [k, l = k] = s.liste('maille', maille);
  return s.nappe(k, l, (p, q) => { w.v[a] = u0 + (u1 - u0) * p; w.v[b] = v0 + (v1 - v0) * q; return F.map(f => f(w)); });
}

/** Ce qu'on garde d'une surface pour y tracer ensuite. */
function definition(s) {
  const T = TYPES[s.type](s);
  s.place({ V: [] }); // calcule s.T : axe, rotation, centre
  const o = s.T([0, 0, 0]), colonnes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]].map(p => sub(s.T(p), o));
  const [k, l = k] = s.liste('maille', T.maille).map(Math.round);
  if (!(k >= 2 && l >= 2 && k <= 120 && l <= 120 && k * l <= 6400)) throw new ErreurTikz('maille : de 2 à 120 de chaque côté, 6400 facettes au plus.');
  const sources = T.sources.map(x => nu(x)), w = s.env.enfant(), F = sources.map(x => compile(x));
  if (T.domaines.some(([a, b]) => !(Math.abs(b - a) > 0))) throw new ErreurTikz('Surface : un domaine est vide.');
  return {
    ...T, maille: [k, l], sources, o, colonnes,
    codes: coeurPret() ? sources.map(x => programme(x, T.variables, s.env)) : null,
    place: p => [0, 1, 2].map(i => o[i] + colonnes[0][i] * p[0] + colonnes[1][i] * p[1] + colonnes[2][i] * p[2]),
    tourne: p => [0, 1, 2].map(i => colonnes[0][i] * p[0] + colonnes[1][i] * p[1] + colonnes[2][i] * p[2]),
    point(u, v) { w.v[T.variables[0]] = u; w.v[T.variables[1]] = v; return this.place(F.map(f => f(w))); },
  };
}
/** Vue en cours : abscisse, ordonnée et profondeur d'un point de l'espace. */
function vueDe({ x, y, z }) {
  const v = unite(vec([x[0], y[0], z[0]], [x[1], y[1], z[1]]));
  return [[x[0], y[0], z[0]], [x[1], y[1], z[1]], v];
}
const bloc = (d, vue) => [...d.maille, ...d.domaines[0], ...d.domaines[1],
  ...vue.flatMap(l => [...d.colonnes.map(c => pdt(l, c)), pdt(l, d.o)]), ...ecrit(d.codes)];
const echelle = (it, e) => it.k * Math.sqrt(Math.abs(e.m[0] * e.m[3] - e.m[1] * e.m[2]) || 1);

function trouve(it, nom) {
  const d = it.lisPoint('§nappe' + nom.trim());
  if (!d) throw new ErreurTikz(`Surface inconnue : « ${nom.trim()} ». Nommez-la avec nom=${nom.trim() || 'S'}.`);
  return d;
}
const listeNoms = x => (typeof x === 'string' ? coupe(nu(x), ',').map(z => z.trim()).filter(Boolean) : []);

/** Morceaux rendus par le cœur : { genre, vu, p0, g } en cm, dans le repère de la vue. */
function lisMorceaux(r, i = 0) {
  const M = [];
  while (i + 5 <= r.length) {
    const n = r[i + 2], z = { genre: r[i], vu: !!r[i + 1], p0: [r[i + 3], r[i + 4]], g: [] };
    i += 5;
    for (let j = 0; j < n; j++, i += 6) z.g.push({ c1: [r[i], r[i + 1]], c2: [r[i + 2], r[i + 3]], p: [r[i + 4], r[i + 5]] });
    M.push(z);
  }
  return M;
}

/* ---------- dessiner la surface ---------- */
const rvb = c => c.match(/[\d.]+/g).slice(0, 3).map(Number);
const mel = (a, b, t) => a.map((x, i) => x + (b[i] - x) * t);
const non = x => x === 'non' || x === 'none' || x === 'false';

/** Teinte de chaque sommet, de 0 à 1, selon la hauteur, la courbure ou une expression ; sa couleur ; le nombre de nuances. */
function coloriste(s, d, P, K) {
  const { it, O, fond } = s, uni = rvb(fond || it.pal.couleur('white'));
  if (O.couleur === undefined || O.couleur === true) return { teinte: () => 0.5, couleur: () => uni, nuances: 1 };
  const brut = nu(O.couleur).trim(), signe = brut === 'courbure';
  let val;
  if (signe) val = i => K[i];
  else if (brut === 'hauteur') val = i => P[i][2];
  else { const f = compile(brut), w = s.env.enfant(); val = i => { [w.v.x, w.v.y, w.v.z] = P[i]; return f(w); }; }
  const Z = P.map((_, i) => val(i)).map(z => (Number.isFinite(z) ? z : 0)), tri = Z.map(z => (signe ? Math.abs(z) : z)).sort((a, b) => a - b);
  // Un pic isolé (une pointe) ne doit pas effacer les nuances du reste.
  const bas = signe ? -(tri[Math.floor(tri.length * 0.9)] || 0) : tri[0], haut = signe ? -bas : tri.at(-1), plat = haut - bas < 1e-9 * (1 + Math.abs(haut));
  const noms = typeof O.teintes === 'string' ? coupe(nu(O.teintes), ',') : signe ? ['blue!42', 'gray!12', 'orange!52'] : ['blue!34', 'teal!16', 'orange!36'];
  const C = noms.map(n => { const c = it.pal.couleur(n.trim()); if (!c) throw new ErreurTikz(`teintes : couleur inconnue « ${n.trim()} »`); return rvb(c); });
  return {
    nuances: C.length < 2 || plat ? 1 : 40,
    teinte: i => (plat ? 0.5 : Math.min(1, Math.max(0, (Z[i] - bas) / (haut - bas)))),
    couleur: t => { const x = t * (C.length - 1), j = Math.min(C.length - 2, Math.floor(x)); return C.length < 2 ? C[0] : mel(C[j], C[j + 1], x - j); },
  };
}

function traitDe(s, cle, defaut) {
  const x = s.O[cle];
  if (typeof x === 'string' && non(x)) return null;
  return typeof x === 'string' ? s.it.applique(x, { ...s.f, s: { ...s.f.s, ...defaut } }, s.env).s : { ...s.f.s, ...defaut };
}

/** Une sphère nommée porte aussi des points, des courbes et des géodésiques. */
export function retientSphere(s) { if (typeof s.O.nom === 'string') s.it.ecrisPoint('§nappe' + s.O.nom.trim(), definition(s)); }
export function dessineNappe(s, teinte) {
  const { it, O, f } = s, d = definition(s), vue = vueDe(f);
  if (typeof O.nom === 'string') it.ecrisPoint('§nappe' + O.nom.trim(), d);
  if (!d.codes) return false;
  const devant = listeNoms(O.derriere).map(n => trouve(it, n));
  const [lu, lv = lu] = O.reseau === undefined ? d.reseau : non(O.reseau) ? [0, 0] : s.liste('reseau', d.reseau).map(Math.round);
  const r = nappeRust([echelle(it, f), lu, lv, 1, 1 + devant.length, ...bloc(d, vue), ...devant.flatMap(x => bloc(x, vue))]);
  if (!r) throw new ErreurTikz('Surface : la formule n’a pas de valeur sur ce domaine.');
  it.compte(r[0]);
  const nv = r[0], colonnes = d.maille[1] + 1, P = [], K = [], jour = [], cote = [];
  for (let n = 0, i = 2; n < nv; n++, i += 8) {
    P.push(d.place([r[i], r[i + 1], r[i + 2]]));
    const n3 = d.tourne([r[i + 3], r[i + 4], r[i + 5]]);
    jour.push(pdt(n3, s.L)); cote.push(pdt(n3, s.v)); K.push(r[i + 6]);
  }
  const base = coloriste(s, d, P, K), ombre = !non(O.ombrage), sombre = it.pal.theme === 'sombre', T = [];
  let i = 2 + 8 * nv;
  for (let n = 0; n < r[1]; n++) {
    const a = r[i] * colonnes + r[i + 1], m = r[i + 2], reste = [];
    i += 3;
    for (let j = 0; j < m; j++, i += 2) reste.push(ap(f.m, [r[i], r[i + 1]]));
    T.push({ f: { i: [a, a + colonnes, a + colonnes + 1, a + 1] }, reste });
  }
  // Une couleur dépend de la teinte t du sommet et de la lumière l que reçoit la face vue.
  const couleur = (t, l) => {
    const c = base.couleur(t);
    return !ombre ? c : l > 0.5 ? mel(c, [255, 255, 255], (l - 0.5) * (sombre ? 0.3 : 0.75)) : mel(c, [0, 0, 0], (0.5 - l) * (sombre ? 0.4 : 0.2));
  };
  if (s.fond || O.couleur) s.exportNappe = peintFacettes(s, P, T, { couleur, jour, cote, teintes: P.map((_, i) => base.teinte(i)), nuances: [base.nuances, !ombre ? 1 : base.nuances > 1 ? 24 : 48] });
  if (!s.trait || non(s.trait)) return true;
  // Le trait du contour porte la forme ; les lignes de coordonnées ne font que la suggérer.
  const ep = f.s.ep === 0.4 ? 0.8 : f.s.ep, pale = teinte(s.trait, s.fond || it.pal.couleur('white'), 0.62), M = lisMorceaux(r, i);
  const S = (genre, vu) => M.filter(z => z.genre === genre && z.vu === vu).map(z => ({ p0: ap(f.m, z.p0), g: z.g.map(b => ({ c1: ap(f.m, b.c1), c2: ap(f.m, b.c2), p: ap(f.m, b.p) })), ferme: 0 }));
  const trace = (l, st) => { if (st) s.peint(l, { ...st, fond: null, g2: null, motif: null, of: null, cap: 'round', join: 'round' }); };
  trace(S(2, true), traitDe(s, 'reseau trait', { trait: pale, ep: 0.36 }));
  for (const [genre, cle] of [[1, 'bord'], [0, 'contour']]) {
    const st = traitDe(s, cle, { trait: s.trait, ep });
    if (typeof O.cachees === 'string' && !non(O.cachees) && st) trace(S(genre, false), it.applique(O.cachees, { ...f, s: { ...st, tir: [2.4, 2], ep: 0.5, trait: teinte(s.trait, it.pal.couleur('white'), 0.45) } }, s.env).s);
    trace(S(genre, true), st);
  }
  return true;
}

/* ---------- tracer sur une surface, ou près d'elle ---------- */
const PROPRES = ['derriere', 'cachees', 'avance', '->'];
const P3 = p => `(${p.map(N).join(',')})`;
const chemin = z => `(${N(z.p0[0])}cm,${N(z.p0[1])}cm)` + z.g.map(b => ` .. controls (${N(b.c1[0])}cm,${N(b.c1[1])}cm) and (${N(b.c2[0])}cm,${N(b.c2[1])}cm) .. (${N(b.p[0])}cm,${N(b.p[1])}cm)`).join('');

/** Demande une courbe au cœur ; `porte` la surface qui la porte. */
function morceaux(s, porte, courbe, seules) {
  const noms = [...new Set([...(porte ? [porte] : []), ...listeNoms(s.O.derriere)])], D = noms.map(n => trouve(s.it, n)), vue = vueDe(s.e);
  const r = courbesRust([echelle(s.it, s.e), ...vue.flatMap(l => [...l, 0]), porte ? 1 : 0, D.length, ...D.flatMap(d => bloc(d, vue)), ...courbe, ...(seules ? [1] : [])]);
  return r ? lisMorceaux(r) : [];
}
/** Écrit les morceaux : traits pleins, puis pointillés pâles pour ce qui est caché. */
function dessine(s, M, base, fleche = s.O['->']) {
  const R = [], style = `${base}${s.plus}`, x = s.O.cachees, caches = M.filter(z => !z.vu);
  if (caches.length && !(typeof x === 'string' && non(x))) R.push(`\\draw[${style},${typeof x === 'string' ? x : 'opacity=.42,dash pattern=on 2.6pt off 2.2pt'}] ${caches.map(chemin).join(' ')};`);
  const bout = fleche ? M.filter((z, i) => z.vu && M[i + 1]?.genre !== z.genre) : [], plein = M.filter(z => z.vu && !bout.includes(z));
  if (plein.length) R.push(`\\draw[${style},line join=round] ${plein.map(chemin).join(' ')};`);
  for (const z of bout) R.push(`\\draw[${style},line join=round,->] ${chemin(z)};`);
  return R.join('\n');
}
const part = s => Math.min(1, Math.max(0, s.opt('avance', 1)));
const paire = (s, i, n) => { const q = coupe(nu(s.arg(i)).trim().replace(/^\((.*)\)$/s, '$1'), ',').map(z => nu(z)); if (q.length !== n) throw new ErreurTikz(`\\${s.n} : ${n} expressions attendues dans « ${s.arg(i)} »`); return q; };
const temps = (s, i) => { const q = coupe(s.arg(i), ':').map(z => s.num(z)); if (q.length !== 2 || !q.every(Number.isFinite)) throw new ErreurTikz(`\\${s.n} : écrivez {début:fin}`); return [q[0], q[0] + (q[1] - q[0]) * part(s)]; };
/* Sans le cœur : la courbe entière, d'un trait. */
function simple(s, base, f, [a, b], n = 80) {
  const L = Array.from({ length: n + 1 }, (_, i) => f(a + ((b - a) * i) / n)).filter(p => p.every(Number.isFinite));
  return L.length > 1 ? `\\draw[${base}${s.plus}${s.O['->'] ? ',->' : ''}] ${L.map(P3).join(' -- ')};` : '';
}
const suitT = (s, L) => { const F = L.map(x => compile(x)), w = s.env.enfant(); return t => { w.v.t = t; return F.map(f => f(w)); }; };

/** Repère mobile : [{ u, v, p, xu, xv, n, w, K, H }] dans l'espace. */
function reperes(s, d, courbe, n, angle = 0) {
  const vue = [[1, 0, 0], [0, 1, 0], [0, 0, 1]], r = d.codes && repereRust([n, angle, ...bloc({ ...d, o: [0, 0, 0], colonnes: vue }, vue), ...courbe]);
  if (!r) return null;
  return Array.from({ length: r.length / 19 }, (_, i) => {
    const q = r.subarray(19 * i, 19 * i + 19), v = (j, f) => d[f]([q[j], q[j + 1], q[j + 2]]);
    return { u: q[0], v: q[1], p: v(2, 'place'), xu: v(5, 'tourne'), xv: v(8, 'tourne'), n: v(11, 'tourne'), w: v(14, 'tourne'), K: q[17], H: q[18] };
  });
}
function auPoint(s, d, [u, v]) {
  const r = reperes(s, d, [0, 0, 1, 2, 2, 0, u, 2, 0, v], 1);
  if (r) return r[0];
  // Sans le cœur : dérivées par différences.
  const h = d.domaines.map(([a, b]) => (b - a) * 1e-4), p = d.point(u, v), xu = sub(d.point(u + h[0], v), p).map(x => x / h[0]), xv = sub(d.point(u, v + h[1]), p).map(x => x / h[1]);
  return { u, v, p, xu, xv, n: unite(vec(xu, xv)), w: unite(xu), K: 0, H: 0 };
}

export const SURFACES = {
  /* \courbenappe[red,->,avance=\a]{S}{\t,30}{0:360} : la courbe u = \t, v = 30 de la surface S */
  courbenappe: { o: PROPRES, f(s) {
    const nom = s.arg(0), d = trouve(s.it, nom), q = paire(s, 1, 2), t = temps(s, 2);
    if (t[0] === t[1]) return '';
    if (!d.codes) return simple(s, 'blue,thick', (f => x => d.point(...f(x)))(suitT(s, q)), t);
    return dessine(s, morceaux(s, nom, [0, ...t, 200, ...ecrit(q.map(x => programme(x, ['t'], s.env)))]), 'blue,thick');
  } },
  /* \courbeespace[blue,derriere=S]{cos(\t),sin(\t),\t/90}{0:720} : une courbe de l'espace, cachée par S */
  courbeespace: { o: PROPRES, f(s) {
    const q = paire(s, 0, 3), t = temps(s, 1);
    if (t[0] === t[1]) return '';
    if (!coeurPret()) return simple(s, 'blue,thick', suitT(s, q), t);
    return dessine(s, morceaux(s, null, [1, ...t, 320, ...ecrit(q.map(x => programme(x, ['t'], s.env)))]), 'blue,thick');
  } },
  /* \geodesique[orange]{S}{0,30}{45}{5} : part du point (0 ; 30), à 45° de la direction de u, sur une longueur 5 */
  geodesique: { o: PROPRES, f(s) {
    const nom = s.arg(0), d = trouve(s.it, nom), q = paire(s, 1, 2).map(z => s.num(z)), a = s.num(s.arg(2)), l = s.num(s.arg(3)) * part(s);
    return d.codes && l ? dessine(s, morceaux(s, nom, [2, ...q, a, l]), 'orange,thick') : '';
  } },
  /* \lignesniveau[sol=-1.5]{S}{0.5,1,1.5} : sur la surface, ou posées à plat ; fonction={…} en \x, \y (ou \u, \v) */
  lignesniveau: { o: [...PROPRES, 'sol', 'fonction'], f(s) {
    const nom = s.arg(0), d = trouve(s.it, nom), V = coupe(s.arg(1), ',').map(z => s.num(z)), sol = 'sol' in s.O;
    if (!d.codes) return '';
    const g = typeof s.O.fonction === 'string' ? programme(nu(s.O.fonction), d.variables, s.env) : d.codes[2];
    return dessine(s, morceaux(s, nom, [3, sol ? 1 : 0, sol ? s.opt('sol', 0) : 0, V.length, ...V, ...ecrit([g])]), 'blue,semithick');
  } },
  /* \pointnappe[taille=1,courbure=\K]{S}{30,45}{M} : le point M, puis M-u, M-v (tangentes) et M-n (normale) */
  pointnappe: { o: ['taille', 'courbure', 'sans point'], f(s) {
    const d = trouve(s.it, s.arg(0)), q = paire(s, 1, 2).map(z => s.num(z)), M = s.arg(2).trim(), l = s.opt('taille', 1), r = auPoint(s, d, q);
    if (typeof s.O.courbure === 'string') s.it.ecrisVar(s.env, s.O.courbure.replace('\\', '').trim(), +r.K.toFixed(6));
    const c = (n, w) => `\\coordinate (${n}) at ${P3(add(r.p, w, l))};`;
    return [c(M, [0, 0, 0]), c(M + '-u', unite(r.xu)), c(M + '-v', unite(r.xv)), c(M + '-n', r.n), 'sans point' in s.O ? '' : `\\fill[black${s.plus}] (${M}) circle (1.9pt);`].join('\n');
  } },
  /* \plantangent[taille=1.2]{S}{30,45} : le plan qui touche S en ce point ; S le cache là où il passe derrière */
  plantangent: { o: ['taille', 'derriere'], f(s) {
    const nom = s.arg(0).trim(), d = trouve(s.it, nom), r = auPoint(s, d, paire(s, 1, 2).map(z => s.num(z))), l = s.opt('taille', 1);
    const a = unite(r.xu), b = unite(vec(r.n, a)), x = i => `{${N(r.p[i])}+(${N(l * a[i])})*\\u+(${N(l * b[i])})*\\v}`;
    return `\\solide[x=${x(0)},y=${x(1)},z=${x(2)},domaine u={-1:1},domaine v={-1:1},maille={28},reseau=non,ombrage=non,derriere={${[nom, ...listeNoms(s.O.derriere)].join(',')}},fill=orange!30,fill opacity=.62,draw=orange,line width=.7pt${s.plus}]{nappe}`;
  } },
  /* \transport[nombre=9,taille=.6]{S}{\t,40}{0:360}{90} : un vecteur transporté parallèlement le long d'une courbe ; normale : le vecteur normal */
  transport: { o: [...PROPRES, 'nombre', 'taille', 'normale'], f(s) {
    const nom = s.arg(0), d = trouve(s.it, nom), q = paire(s, 1, 2), t = temps(s, 2), n = Math.round(s.opt('nombre', 9)), l = s.opt('taille', 0.6);
    if (!(n >= 1 && n <= 60)) throw new ErreurTikz('\\transport : nombre de 1 à 60');
    const R = d.codes && reperes(s, d, [0, ...t, 200, ...ecrit(q.map(x => programme(x, ['t'], s.env)))], n, s.a[3] === undefined ? 0 : s.num(s.a[3]));
    if (!R) return '';
    // La flèche décolle à peine de la surface : elle ne s'y enfonce pas quand la surface se creuse.
    const v = vueDe(s.e)[2], L = R.map(r => { const p = add(r.p, r.n, pdt(r.n, v) < 0 ? -0.004 : 0.004); return [p, add(p, 'normale' in s.O ? r.n : r.w, l)]; });
    return dessine(s, morceaux(s, nom, [4, L.length, ...L.flatMap(p => [2, ...p.flat()])], true), 'orange,thick', true);
  } },
  /* \frenet[nom=F,taille=1,cercle]{cos(\t),sin(\t),\t/200}{120} : tangente, normale, binormale, cercle osculateur */
  frenet: { o: ['nom', 'taille', 'cercle', 'sans noms', 'courbure', 'rayon'], f(s) {
    const q = coupe(nu(s.arg(0)), ',').map(z => nu(z)), t = s.num(s.arg(1)), l = s.opt('taille', 1), F = s.txt('nom', 'mt-f'), plan = q.length === 2;
    if (q.length < 2 || q.length > 3) throw new ErreurTikz('\\frenet : deux ou trois expressions de \\t');
    const f = suitT(s, plan ? [...q, '0'] : q);
    let r = coeurPret() && frenetRust([1, t, t, ...ecrit((plan ? [...q, '0'] : q).map(x => programme(x, ['t'], s.env)))]);
    if (!r) { const h = 1e-3, [a, b, c] = [t - h, t, t + h].map(f), d1 = sub(c, a).map(x => x / 2 / h), d2 = add(add(a, c), b, -2).map(x => x / h / h), T = unite(d1), B = unite(vec(d1, d2)); r = [...b, ...T, ...vec(B, T), ...B, Math.hypot(...vec(d1, d2)) / Math.hypot(...d1) ** 3, 0]; }
    const v = i => [r[i], r[i + 1], r[i + 2]], p = v(0), [T, Nn, B, k] = [v(3), v(6), v(9), r[12]], c = x => P3(plan ? x.slice(0, 2) : x), R = [`\\coordinate (${F}) at ${c(p)};`];
    if (typeof s.O.courbure === 'string') s.it.ecrisVar(s.env, s.O.courbure.replace('\\', '').trim(), +k.toFixed(6));
    if ('cercle' in s.O && k > 1e-3) {
      const o = add(p, Nn, 1 / k), a = i => { const x = (i * Math.PI) / 24; return add(add(o, T, Math.sin(x) / k), Nn, -Math.cos(x) / k); };
      R.push(`\\coordinate (${F}-c) at ${c(o)};`, `\\filldraw[fill=orange!14,fill opacity=.55,draw=orange,semithick${s.plus}] plot[smooth cycle] coordinates {${Array.from({ length: 48 }, (_, i) => c(a(i))).join(' ')}};`);
      if ('rayon' in s.O) R.push(`\\draw[orange,densely dashed] (${F}) -- (${F}-c); \\fill[orange] (${F}-c) circle (1.5pt);`);
    }
    for (const [w, n, col] of [[T, 'T', 'blue'], [Nn, 'N', 'orange'], ...(plan ? [] : [[B, 'B', 'teal']])]) {
      R.push(`\\coordinate (${F}-${n.toLowerCase()}) at ${c(add(p, w, l))};`, `\\draw[->,very thick,${col}] (${F}) -- (${F}-${n.toLowerCase()});`);
      if (!('sans noms' in s.O)) R.push(`\\node[${col}] at ${c(add(p, w, l + 13 * s.u))} {$\\vec{${n}}$};`);
    }
    R.push(`\\fill (${F}) circle (1.9pt);`);
    return R.join('\n');
  } },
  /* \axesespace[derriere=S,noms={$x$,$y$,$z$}]{3,3,2} ou {-1:3,-1:3,0:2} : les trois axes, en pointillés derrière S */
  axesespace: { o: [...PROPRES, 'noms'], f(s) {
    const A = coupe(s.arg(0), ',').map(z => coupe(nu(z), ':').map(x => s.num(x))).map(q => (q.length > 1 ? q : [0, q[0]])), noms = s.O.noms === undefined ? ['$x$', '$y$', '$z$'] : coupe(s.txt('noms'), ',').map(z => nu(z));
    if (A.length !== 3) throw new ErreurTikz('\\axesespace attend {x,y,z}');
    const L = A.map((q, i) => q.map(x => [0, 1, 2].map(j => (j === i ? x : 0)))), base = 'darkgray,semithick', vue = vueDe(s.e);
    const R = [coeurPret() ? dessine(s, morceaux(s, null, [4, 3, ...L.flatMap(p => [2, ...p.flat()])], true), base, true) : L.map(([p, q]) => `\\draw[${base}${s.plus},->] ${P3(p)} -- ${P3(q)};`).join('\n')];
    // Le nom prolonge l'axe, à la même distance de sa pointe à l'écran quelle que soit la vue.
    L.forEach(([, q], i) => { const e = [pdt(vue[0], q), pdt(vue[1], q)], l = Math.hypot(...e), d = 9 * s.u; if (noms[i] && l > 0.05) R.push(`\\node[darkgray,inner sep=0pt] at (${N(e[0] * (1 + d / l))}cm,${N(e[1] * (1 + d / l))}cm) {${noms[i]}};`); });
    return R.join('\n');
  } },
};
