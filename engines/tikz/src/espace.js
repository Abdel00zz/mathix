/* Solides, surfaces et sections : \solide[options]{type}.
   Le solide est un maillage à trois dimensions ; la base (x, y, z) en cours le projette. Les arêtes
   cachées, le contour apparent, la section par un plan et le patron s'en déduisent. */
import { compile, ErreurTikz, DEG } from './expression.js';
import { options, coupe, nu } from './lecture.js';
import { ap, a2, f2 } from './geometrie.js';
import { noteNappe } from './gpu.js';
import { STYLE } from './etat.js';

const add = (a, b, k = 1) => [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const pdt = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const vec = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unite = a => { const n = Math.hypot(...a) || 1; return [a[0] / n, a[1] / n, a[2] / n]; };
const milieu = L => { const n = L.length; return L.reduce((s, p) => [s[0] + p[0] / n, s[1] + p[1] / n, s[2] + p[2] / n], [0, 0, 0]); };
const mel3 = (a, b, t) => add(a, sub(b, a), t);
const cle = p => p.map(x => Math.round(x * 1e5) || 0).join();
/** Rotation d'angle t (radians) autour de l'axe unitaire u passant par o. */
const autour = (o, u, t) => { const c = Math.cos(t), s = Math.sin(t); return p => { const v = sub(p, o), w = vec(u, v), k = pdt(u, v) * (1 - c); return [0, 1, 2].map(i => o[i] + v[i] * c + w[i] * s + u[i] * k); }; };
const tour = (n, r, z, dec = 0) => Array.from({ length: n }, (_, i) => { const a = (2 * Math.PI * i) / n + dec; return [r * Math.cos(a), r * Math.sin(a), z]; });

/* ---------- maillages : { V: sommets, F: [{ i: indices vus de dehors dans le sens direct, l: face courbe }] } ---------- */
const memoPolyedres = new Map();
/** Faces de l'enveloppe convexe d'un petit nombre de points. */
function enveloppe(V) {
  if (V.length < 4 || V.length > 60) throw new ErreurTikz('Un solide convexe a de 4 à 60 sommets.');
  const F = [], vu = new Set(), c = milieu(V);
  for (let a = 0; a < V.length; a++) for (let b = a + 1; b < V.length; b++) for (let d = b + 1; d < V.length; d++) {
    let n = vec(sub(V[b], V[a]), sub(V[d], V[a])); if (Math.hypot(...n) < 1e-9) continue; n = unite(n); if (pdt(n, sub(V[a], c)) < 0) n = n.map(x => -x);
    const I = []; let ok = true; for (let j = 0; j < V.length && ok; j++) { const h = pdt(n, sub(V[j], V[a])); if (h > 1e-6) ok = false; else if (h > -1e-6) I.push(j); }
    if (!ok || vu.has(I.join())) continue; vu.add(I.join());
    const m = milieu(I.map(j => V[j])), u = unite(sub(V[I[0]], m)), w = vec(n, u), t = j => Math.atan2(pdt(sub(V[j], m), w), pdt(sub(V[j], m), u)); F.push({ i: I.sort((x, y) => t(x) - t(y)) });
  }
  return { V, F };
}
function regulier(nom) {
  let M = memoPolyedres.get(nom); if (M) return M;
  const g = (1 + Math.sqrt(5)) / 2, S = [-1, 1], V = [];
  if (nom === 'octaedre') for (const s of S) V.push([s, 0, 0], [0, s, 0], [0, 0, s]);
  else { if (nom === 'dodecaedre') for (const x of S) for (const y of S) for (const z of S) V.push([x, y, z]); const [a, b] = nom === 'icosaedre' ? [1, g] : [1 / g, g]; for (const x of S) for (const y of S) V.push([0, x * a, y * b], [x * a, y * b, 0], [y * b, 0, x * a]); }
  /* posé sur une face */
  M = enveloppe(V); const n = unite(milieu(M.F[0].i.map(j => V[j]))), ax = vec(n, [0, 0, -1]), t = Math.acos(Math.max(-1, Math.min(1, -n[2]))), f = Math.hypot(...ax) < 1e-9 ? (n[2] > 0 ? p => [p[0], -p[1], -p[2]] : p => p) : autour([0, 0, 0], unite(ax), t);
  M = { V: V.map(f), F: M.F }; const k = Math.hypot(...sub(M.V[M.F[0].i[0]], M.V[M.F[0].i[1]])); M.V = M.V.map(p => p.map(x => x / k)); memoPolyedres.set(nom, M); return M;
}
/** Deux polygones superposés (ou un polygone et une pointe) réunis par leurs faces latérales. */
function colonne(bas, haut, l) {
  const n = bas.length, V = [...bas, ...haut], F = [{ i: bas.map((_, i) => n - 1 - i) }], pointe = haut.length === 1;
  for (let i = 0; i < n; i++) { const j = (i + 1) % n; F.push({ i: pointe ? [i, j, n] : [i, j, n + j, n + i], l }); }
  if (!pointe) F.push({ i: haut.map((_, i) => n + i) });
  return { V, F };
}
/** Coupe un solide convexe par n·p = d et garde le côté n·p ≤ d. */
function tranche(M, n, d) {
  const V = [], F = [], K = new Map(), S = [], i = p => { const c = cle(p); let j = K.get(c); if (j === undefined) { j = V.push(p) - 1; K.set(c, j); } return j; };
  for (const f of M.F) {
    const L = f.i.map(j => M.V[j]), R = [], T = [];
    L.forEach((p, k) => { const q = L[(k + 1) % L.length], a = pdt(n, p) - d, b = pdt(n, q) - d; if (a <= 0) R.push(p); if (a <= 0 !== b <= 0) { const x = mel3(p, q, a / (a - b)); R.push(x); T.push(x); } });
    const I = [...new Set(R.map(i))]; if (I.length > 2) F.push({ i: I, l: f.l }); if (T.length === 2) S.push(T);
  }
  const P = contourPlan(S.flat(), n); if (P.length > 2) F.push({ i: P.map(i) });
  return { V, F };
}
/** Points d'un plan, sans doublon, rangés dans le sens direct autour de leur centre. */
function contourPlan(L, n) {
  const K = new Map(); L.forEach(p => K.set(cle(p), p)); const P = [...K.values()]; if (P.length < 3) return P;
  const m = milieu(P), u = unite(sub(P[0], m)), w = vec(unite(n), u), t = p => Math.atan2(pdt(sub(p, m), w), pdt(sub(p, m), u)); return P.sort((a, b) => t(a) - t(b));
}
/** Patron : chaque face tourne autour de l'arête qui la rattache, jusqu'à être à plat (u = 1). */
function deplie(M, u) {
  const A = new Map(), n = M.F.map(f => normale(M, f)), T = new Array(M.F.length), l = M.F.findIndex(f => f.l), r = l < 0 ? 0 : l;
  M.F.forEach((f, k) => f.i.forEach((a, j) => { const b = f.i[(j + 1) % f.i.length], c = a < b ? a + ',' + b : b + ',' + a; if (!A.has(c)) A.set(c, []); A.get(c).push([k, a, b]); }));
  T[r] = p => p; const file = [r], soude = new Set();
  while (file.length) {
    const k = file.shift(); if (l >= 0 && !M.F[k].l) continue; /* les disques d'un cylindre ou d'un cône ne portent rien */
    for (let j = 0; j < M.F[k].i.length; j++) {
      const a = M.F[k].i[j], b = M.F[k].i[(j + 1) % M.F[k].i.length], v = A.get(a < b ? a + ',' + b : b + ',' + a).find(x => x[0] !== k); if (!v || T[v[0]]) continue;
      const q = v[0], e = unite(sub(M.V[b], M.V[a])), t = Math.atan2(pdt(vec(n[k], n[q]), e), pdt(n[k], n[q])), R = autour(M.V[a], e, -t * u), P = T[k]; T[q] = p => P(R(p)); soude.add(Math.min(k, q) + '-' + Math.max(k, q)); file.push(q);
    }
  }
  /* arêtes à dessiner d'une face courbe : toutes, sauf celles qui la soudent à sa voisine courbe */
  const V = [], F = M.F.map((f, k) => ({ ...f, bords: f.l && f.i.map((a, j) => { const b = f.i[(j + 1) % f.i.length], v = A.get(a < b ? a + ',' + b : b + ',' + a).find(x => x[0] !== k); return !(v && M.F[v[0]].l && soude.has(Math.min(k, v[0]) + '-' + Math.max(k, v[0]))); }), i: f.i.map(j => V.push((T[k] || (p => p))(M.V[j])) - 1) }));
  return { V, F };
}
const normale = (M, f) => { const L = f.i.map(j => M.V[j]); let n = [0, 0, 0]; for (let i = 1; i < L.length - 1; i++) n = add(n, vec(sub(L[i], L[0]), sub(L[i + 1], L[0]))); return unite(n); };

/* ---------- lecture ---------- */
const PROPRES = new Set(['arete', 'dims', 'rayon', 'rayon haut', 'petit rayon', 'hauteur', 'cotes', 'centre', 'base', 'coin', 'axe', 'tourne', 'sommets', 'etiquettes', 'cachees', 'ombrage', 'patron', 'coupe', 'garde', 'style coupe', 'nom coupe', 'maille', 'z', 'domaine x', 'domaine y', 'profil', 'domaine', 'angle', 'points', 'faces', 'paralleles', 'meridiens']);
const A_HAUTEUR = new Set(['prisme', 'pyramide', 'tronc', 'cylindre', 'cone', 'revolution']);
const LISSE = 72;

class Solide {
  constructor(it, c, e, env) {
    this.it = it; this.e = e; this.env = env; it.envC = env; this.type = it.subst(c.type, env).trim(); this.O = {};
    const reste = []; for (const [k, x] of options(it.subst(c.o, env))) if (PROPRES.has(k)) this.O[k] = x; else reste.push(x === true ? k : `${k}={${x}}`);
    const f = it.applique(reste.join(','), { ...e, n: {} }, env), s = f.s; this.f = f; this.fill = /(?:^|,)fill=/.test(reste.join(',')); this.fond = s.fond || (this.fill ? null : teinte(s.col, it.pal.couleur('white'), 0.9)); this.trait = s.trait === 'none' ? null : s.trait || s.col; this.dessine = /(?:^|,)draw(?:=|,|$)/.test(reste.join(','));
    const { x, y, z } = f; /* direction du regard : ce que la projection écrase */
    this.v = unite(vec([x[0], y[0], z[0]], [x[1], y[1], z[1]])); const d = unite([x[0], y[0], z[0]]), h = unite([x[1], y[1], z[1]]); this.L = unite(add(add(this.v, h, 0.75), d, -0.45));
    this.sorties = [];
  }
  num(k, d) { const x = this.O[k]; return x === undefined || x === true ? d : compile(x)(this.env); }
  liste(k, d) { const x = this.O[k]; return x === undefined || x === true ? d : coupe(nu(x), ',').map(z => compile(nu(z))(this.env)); }
  domaine(k, a, b) { const x = this.O[k]; return x === undefined || x === true ? [a, b] : coupe(x, ':').map(z => compile(nu(z))(this.env)); }
  /** « (1,2,3) », ou le nom d'un sommet déjà placé. */
  point(s) {
    s = s.trim(); if (s[0] !== '(' && s[0] !== '{') { const q = this.it.lisPoint('§3' + s); if (!q) throw new ErreurTikz(`Point de l’espace inconnu : « ${s} »`); return q; }
    const v = coupe(s.slice(1, -1), ',').map(z => compile(nu(z))(this.env)); if (v.length !== 3) throw new ErreurTikz(`Trois coordonnées attendues : « ${s} »`); return v;
  }
  P(p) { const { x, y, z, m } = this.f; return ap(m, [p[0] * x[0] + p[1] * y[0] + p[2] * z[0], p[0] * x[1] + p[1] * y[1] + p[2] * z[1]]); }
  maille() {
    const O = this.O, r = this.num('rayon', 1), h = this.num('hauteur', 2), n = Math.round(this.num('cotes', 4)), rh = this.num('rayon haut', r / 2); if (!(n >= 3 && n <= 40)) throw new ErreurTikz('cotes : de 3 à 40.');
    const poly = k => { const a = 'arete' in O ? this.num('arete', 1) / (2 * Math.sin(Math.PI / k)) : r; return z => tour(k, a, z, k === 4 ? -0.75 * Math.PI : -Math.PI / 2 - Math.PI / k); };
    switch (this.type) {
      case 'cube': case 'pave': { const [a, b, c] = this.type === 'cube' ? Array(3).fill(this.num('arete', 2)) : this.liste('dims', [3, 2, 1.5]), q = z => [[-a / 2, -b / 2, z], [a / 2, -b / 2, z], [a / 2, b / 2, z], [-a / 2, b / 2, z]]; return colonne(q(-c / 2), q(c / 2)); }
      case 'tetraedre': { const a = this.num('arete', 2), M = colonne(tour(3, a / Math.sqrt(3), 0, -Math.PI / 2 - Math.PI / 3), [[0, 0, a * Math.sqrt(2 / 3)]]), g = a * Math.sqrt(2 / 3) / 4; M.V = M.V.map(p => add(p, [0, 0, -g])); return M; }
      case 'octaedre': case 'dodecaedre': case 'icosaedre': { const M = regulier(this.type), a = this.num('arete', this.type === 'dodecaedre' ? 1.1 : 2), k = 'rayon' in O ? r / Math.hypot(...M.V[0]) : a; return { V: M.V.map(p => p.map(x => x * k)), F: M.F }; }
      case 'prisme': { const q = poly(n); return colonne(q(0), q(h)); }
      case 'pyramide': return colonne(poly(n)(0), [[0, 0, h]]);
      case 'tronc': { const q = poly(n)(0), k = rh / r; return colonne(q, q.map(p => [p[0] * k, p[1] * k, h])); }
      case 'cylindre': return colonne(tour(LISSE, r, 0, -Math.PI / 2 - Math.PI / LISSE), tour(LISSE, 'rayon haut' in O ? rh : r, h, -Math.PI / 2 - Math.PI / LISSE), 1);
      case 'cone': return colonne(tour(LISSE, r, 0, -Math.PI / 2 - Math.PI / LISSE), [[0, 0, h]], 1);
      case 'convexe': case 'polyedre': {
        const V = (O.points || '').match(/\([^()]*(?:\([^()]*\)[^()]*)*\)/g); if (!V) throw new ErreurTikz('points={(0,0,0) (1,0,0) …} attendu'); const S = V.map(p => this.point(p));
        if (!O.faces) return enveloppe(S); const M = { V: S, F: coupe(O.faces, ',').map(f => ({ i: f.trim().split(/\s+/).map(z => { const j = +z - 1; if (!S[j]) throw new ErreurTikz(`faces : sommet ${z} inconnu`); return j; }) })) }; M.libre = true; return M;
      }
      case 'plan': { const [a, b] = this.liste('dims', [4, 3]); return { V: [[-a / 2, -b / 2, 0], [a / 2, -b / 2, 0], [a / 2, b / 2, 0], [-a / 2, b / 2, 0]], F: [{ i: [0, 1, 2, 3] }], libre: true }; }
      case 'surface': { const [a, b] = this.domaine('domaine x', -2, 2), [c, d] = this.domaine('domaine y', -2, 2), [k, l = k] = this.liste('maille', [18]), f = compile(O.z || '0'), w = this.env.enfant(); return this.nappe(k, l, (s, t) => { w.v.x = a + (b - a) * s; w.v.y = c + (d - c) * t; return [w.v.x, w.v.y, f(w)]; }); }
      case 'tore': { const q = this.num('petit rayon', r * 0.35), [k, l = Math.ceil(k / 2)] = this.liste('maille', [32, 16]); return this.nappe(k, l, (s, t) => { const a = 2 * Math.PI * s, b = 2 * Math.PI * t, d = r + q * Math.cos(b); return [d * Math.cos(a), d * Math.sin(a), q * Math.sin(b)]; }); }
      case 'revolution': { const [a, b] = this.domaine('domaine', 0, 2), t = this.num('angle', 360) * DEG, [k, l = 14] = this.liste('maille', [32, 14]), f = compile(O.profil || '1'), w = this.env.enfant(); if (Math.abs(t) < 1e-3) return { V: [], F: [], libre: true }; return this.nappe(Math.max(1, Math.ceil(k * Math.min(1, Math.abs(t) / 2 / Math.PI))), l, (s, q) => { const z = a + (b - a) * q; w.v.t = w.v.x = w.v.z = z; const d = f(w); return [d * Math.cos(t * s), d * Math.sin(t * s), z]; }); }
      default: throw new ErreurTikz(`Solide inconnu : ${this.type}`);
    }
  }
  nappe(k, l, f) {
    k = Math.round(k); l = Math.round(l); if (!(k >= 1 && l >= 1 && k * l <= 2500)) throw new ErreurTikz('maille : 2500 facettes au plus.'); this.it.compte(k * l);
    const V = [], F = []; for (let i = 0; i <= k; i++) for (let j = 0; j <= l; j++) V.push(f(i / k, j / l)); const n = (i, j) => i * (l + 1) + j;
    for (let i = 0; i < k; i++) for (let j = 0; j < l; j++) { const q = [n(i, j), n(i + 1, j), n(i + 1, j + 1), n(i, j + 1)]; if (q.every(z => isFinite(V[z][2]) && isFinite(V[z][0]) && Math.abs(V[z][2]) < 1e4)) F.push({ i: q }); }
    return { V, F, libre: true, nappe: true };
  }
  /** Place du solide dans l'espace : axe, rotation, puis translation. */
  place(M) {
    const O = this.O, T = [];
    if (typeof O.centre === 'string' && A_HAUTEUR.has(this.type)) { const Z = M.V.map(p => p[2]), m = (Math.min(...Z) + Math.max(...Z)) / 2; T.push(p => [p[0], p[1], p[2] - m]); }
    if (typeof O.base === 'string' && !A_HAUTEUR.has(this.type)) { const m = Math.min(...M.V.map(p => p[2])); T.push(p => [p[0], p[1], p[2] - m]); }
    if (typeof O.coin === 'string') { const o = M.V[0]; T.push(p => sub(p, o)); }
    if (O.axe) { const a = O.axe.trim(); if (a === 'x') T.push(p => [p[2], p[0], p[1]]); else if (a === 'y') T.push(p => [p[1], p[2], p[0]]); else if (a !== 'z') { const u = unite(this.point(a)), w = vec([0, 0, 1], u); if (Math.hypot(...w) > 1e-9) T.push(autour([0, 0, 0], unite(w), Math.acos(u[2]))); else if (u[2] < 0) T.push(p => [p[0], -p[1], -p[2]]); } }
    if (O.tourne) { const i = coupe(O.tourne, ':'); if (i.length < 2) throw new ErreurTikz('tourne attend « {(x,y,z):angle} »'); T.push(autour([0, 0, 0], unite(this.point(nu(i[0]))), compile(nu(i[1]))(this.env) * DEG)); }
    const o = O.coin || O.centre || O.base; this.o = o ? this.point(o) : [0, 0, 0]; T.push(p => add(p, this.o)); this.T = p => T.reduce((q, f) => f(q), p);
    return { ...M, V: M.V.map(this.T) };
  }
  plan() {
    const x = this.O.coupe; if (x === undefined || x === true) return null; const q = coupe(x, ':');
    if (q.length === 2) { const n = this.point(q[0]); return [n, compile(nu(q[1]))(this.env)]; }
    const L = coupe(x, ',').map(z => this.point(z)); if (L.length !== 3) throw new ErreurTikz('coupe attend « {(a,b,c):d} » ou trois points'); const n = vec(sub(L[1], L[0]), sub(L[2], L[0])); if (Math.hypot(...n) < 1e-9) throw new ErreurTikz('coupe : les trois points sont alignés.'); return [n, pdt(n, L[0])];
  }
  /* ---------- dessin ---------- */
  nuance(n) { if (!this.fond) return null; if ('ombrage' in this.O && (this.O.ombrage === 'false' || this.O.ombrage === 'non')) return this.fond; const l = pdt(n, this.L); return l > 0.55 ? teinte(this.fond, 'rgb(255,255,255)', (l - 0.55) * 0.75) : teinte(this.fond, 'rgb(0,0,0)', (0.55 - l) * 0.16); }
  peint(S, s) { if (S.length) { const f = { ...this.f, n: {}, s: { ...this.f.s, fl: null, ...s } }; this.sorties.push([S, f]); this.it.trace(S, f, 'path'); } }
  face(L, plein = 1) { const P = L.map(p => this.P(p)); return { p0: P[0], g: [...P.slice(1), P[0]].map(p => ({ p })), ferme: plein }; }
  ligne(L) { const P = L.map(p => this.P(p)), f = Math.hypot(P[0][0] - P.at(-1)[0], P[0][1] - P.at(-1)[1]) < 1e-7 && P.length > 2; return { p0: P[0], g: P.slice(1).map(p => ({ p })), ferme: f ? 1 : 0 }; }
  aretes(S, cachees) {
    if (!S.length || !this.trait) return; const s = this.f.s;
    if (!cachees) { this.peint(S, { trait: this.trait, fond: null, g2: null, motif: null, cap: 'round', join: 'round' }); return; }
    const x = this.O.cachees; if (x === 'none' || x === 'non' || x === 'false') return;
    const f = typeof x === 'string' ? this.it.applique(x, { ...this.f, s: { ...s, trait: this.trait, fond: null } }, this.env).s : { tir: [2.4, 2], trait: teinte(this.trait, this.it.pal.couleur('white'), 0.45), ep: Math.min(s.ep, 0.6) }; this.peint(S, { ...f, fond: null, g2: null, motif: null });
  }
  convexe(M) {
    const E = new Map(), v = this.v, F = M.F.map(f => { const n = normale(M, f); return { ...f, n, a: pdt(n, v) > 1e-6 }; });
    for (const f of F) f.i.forEach((a, j) => { const p = M.V[a], q = M.V[f.i[(j + 1) % f.i.length]], x = cle(p), y = cle(q), k = x < y ? x + '|' + y : y + '|' + x; if (!E.has(k)) E.set(k, { p, q, f: [] }); E.get(k).f.push(f); });
    const s = this.f.s, vu = [], cache = [], vuA = [], cacheA = [];
    if (this.fond || s.g2 || s.motif) {
      const C = F.filter(f => f.a && f.l), plates = F.filter(f => f.a && !f.l);
      if (C.length) { /* faces courbes : un seul aplat, dégradé en travers de l'axe */
        const S = C.map(f => this.face(f.i.map(j => M.V[j]))), o = this.P(this.T([0, 0, 0])), h = this.P(this.T([0, 0, 1])), a = Math.atan2(h[1] - o[1], h[0] - o[0]) / DEG - 90; let g = {};
        if (this.fond && !s.g2 && this.O.ombrage !== 'non' && this.O.ombrage !== 'false') g = { g1: teinte(this.fond, 'rgb(0,0,0)', 0.05), gm: teinte(this.fond, 'rgb(255,255,255)', 0.5), g2: teinte(this.fond, 'rgb(0,0,0)', 0.13), gd: 'l', ga: a };
        this.peint(S, { trait: 'none', fond: this.fond, ...g });
      }
      for (const f of plates) this.peint([this.face(f.i.map(j => M.V[j]))], { trait: 'none', fond: this.nuance(f.n) });
    }
    for (const { p, q, f } of E.values()) {
      const [a, b] = f, l = a.l || (b && b.l), doux = a.l && b && b.l; if (doux) { if (a.a !== b.a) vu.push([p, q]); continue; }
      (a.a || (b && b.a) ? (l ? vuA : vu) : (l ? cacheA : cache)).push([p, q]);
    }
    this.aretes([...cache.map(L => this.ligne(L)), ...enchaine(cacheA).map(L => this.ligne(L))], true); this.section(F, M);
    this.aretes([...vu.map(L => this.ligne(L)), ...enchaine(vuA).map(L => this.ligne(L))], false);
  }
  /** Section : le polygone, puis ses côtés, en pointillés s'ils sont sur une face cachée. */
  section(F, M) {
    const pl = this.O.garde ? null : this.plan(); if (!pl) return; const [n, d0] = pl, d = d0 + 1e-7 * Math.hypot(...n), vu = [], cache = [], T = [];
    for (const f of F) { const L = f.i.map(j => M.V[j]), X = []; L.forEach((p, k) => { const q = L[(k + 1) % L.length], a = pdt(n, p) - d, b = pdt(n, q) - d; if (a < 0 !== b < 0) X.push(mel3(p, q, a / (a - b))); }); if (X.length === 2) { T.push(...X); (f.a ? vu : cache).push(X); } }
    this.dessineSection(contourPlan(T, n), enchaine(vu), enchaine(cache));
  }
  dessineSection(P, vu, cache) {
    if (P.length < 3) return; const it = this.it, f = it.applique(typeof this.O['style coupe'] === 'string' ? this.O['style coupe'] : '', { ...this.f, s: { ...STYLE, col: this.f.s.col, ep: Math.max(0.8, this.f.s.ep), an: this.f.s.an } }, this.env), s = f.s, c = s.trait === 'none' ? null : s.trait || s.col;
    this.peint([this.face(P)], { ...s, trait: 'none', fond: s.fond || c || s.col, of: s.of ?? 0.22 }); if (!c) return;
    if (cache.length) this.peint(cache.map(L => this.ligne(L)), { ...s, trait: c, fond: null, tir: [2.4, 2] }); if (vu.length) this.peint(vu.map(L => this.ligne(L)), { ...s, trait: c, fond: null, cap: 'round', join: 'round' });
    const N = this.O['nom coupe']; if (typeof N === 'string') P.forEach((p, i) => this.nomme(N + (i + 1), p));
  }
  /** Une projection par sommet partagé et un seul chemin SVG par facette.
      L'export garde les coordonnées en cm et le même ordre de profondeur. */
  peintNappe(M, traits) {
    const it = this.it, s = this.f.s, ep = traits ? s.ep : 0.3, w = it.epais({ ep });
    const P = M.V.map(p => this.P(p)), ecran = P.map(p => it.P(p)), D = ecran.map(a2);
    const rapide = M.F.length >= 225 && traits && this.trait?.startsWith('rgb(') && this.fond?.startsWith('rgb(') && (s.of ?? s.op) === 1 && (s.od ?? s.op) === 1;
    const debut = it.sortie.g.length;
    const faces = M.F.map(f => ({ f, z: pdt(milieu(f.i.map(j => M.V[j])), this.v) }));
    faces.sort((a, b) => a.z - b.z);
    for (const face of faces) {
      const f = face.f, n = normale(M, f), fond = this.nuance(pdt(n, this.v) < 0 ? n.map(x => -x) : n);
      const trait = traits ? this.trait : fond;
      if (rapide) face.couleur = fond;
      if (!fond && !trait) continue;
      const [a, b, c, d] = f.i;
      const S = [{ p0: P[a], g: [{ p: P[b] }, { p: P[c] }, { p: P[d] }, { p: P[a] }], ferme: 1 }];
      this.sorties.push([S, { s: { ...s, fl: null, fond, trait, ep, join: 'round' } }]);
      it.etendChemin(S, trait ? w : 0);
      it.ajoute('path', {
        d: 'M' + D[a] + 'L' + D[b] + 'L' + D[c] + 'L' + D[d] + 'Z',
        fill: fond || 'none', 'fill-opacity': s.of ?? s.op, 'fill-rule': s.er ? 'evenodd' : null,
        stroke: trait || 'none', 'stroke-opacity': s.od ?? s.op, 'stroke-width': f2(w), 'stroke-linejoin': 'round',
      });
    }
    if (rapide) noteNappe(it.sortie.g[debut], faces.length, ecran, faces, this.trait, w);
  }
  /** Maillage quelconque : facettes peintes du fond vers l'avant. */
  peintre(M, traits) {
    const style = this.f.s;
    if (M.nappe && !style.an && !style.tir && !style.dbl && !style.g2 && !style.motif && !style.rc) return this.peintNappe(M, traits);
    const v = this.v, s = this.f.s, F = M.F.map(f => { const L = f.i.map(j => M.V[j]); let n = normale(M, f); if (pdt(n, v) < 0) n = n.map(x => -x); return { L, n, l: f.l, bords: f.bords, z: pdt(milieu(L), v) }; }).sort((a, b) => a.z - b.z);
    for (const f of F) { const c = this.nuance(f.n), t = traits && !f.l ? this.trait : c; if (c || t) this.peint([this.face(f.L)], { fond: c, trait: t || 'none', ep: traits && !f.l ? s.ep : 0.3, join: 'round' }); if (traits && f.bords) this.aretes(f.L.map((p, j) => (f.bords[j] ? this.ligne([p, f.L[(j + 1) % f.L.length]]) : null)).filter(Boolean), false); }
  }
  sphere() {
    const r = this.num('rayon', 1.5), v = this.v, o = this.o = this.O.centre ? this.point(this.O.centre) : this.O.base ? add(this.point(this.O.base), [0, 0, r]) : [0, 0, 0], s = this.f.s, t = this.O.tourne || this.O.axe, a = unite(Math.abs(v[2]) < 0.99 ? vec([0, 0, 1], v) : [1, 0, 0]), b = vec(v, a);
    const cercle = (c, u, w, q) => Array.from({ length: LISSE + 1 }, (_, i) => { const z = (2 * Math.PI * i) / LISSE; return add(add(c, u, q * Math.cos(z)), w, q * Math.sin(z)); });
    let R = p => p; if (t) { const O = this.O; this.O = { ...O, centre: undefined, base: undefined }; this.place({ V: [] }); R = this.T; this.O = O; this.o = o; }
    const contour = this.face(cercle(o, a, b, r).slice(0, -1)), g = this.fond && !s.g2 && this.O.ombrage !== 'non' && this.O.ombrage !== 'false' ? { g1: teinte(this.fond, 'rgb(255,255,255)', 0.6), gm: this.fond, g2: teinte(this.fond, 'rgb(0,0,0)', 0.13), gd: 'b!' } : {};
    if (this.fond || s.g2) this.peint([contour], { trait: 'none', fond: this.fond, ...g });
    const vu = [], cache = [], trace = (L, A, B) => { for (let i = 1; i < L.length; i++) (pdt(sub(mel3(L[i - 1], L[i], 0.5), o), v) >= 0 ? A : B).push([L[i - 1], L[i]]); };
    const np = Math.round(this.num('paralleles', 1)), nm = Math.round(this.num('meridiens', 0)); if (!(np >= 0 && np <= 40 && nm >= 0 && nm <= 40)) throw new ErreurTikz('paralleles et meridiens : 40 au plus.');
    for (let i = 1; i <= np; i++) { const h = -Math.PI / 2 + (Math.PI * i) / (np + 1); trace(cercle([0, 0, r * Math.sin(h)], [1, 0, 0], [0, 1, 0], r * Math.cos(h)).map(p => add(R(p), o)), vu, cache); }
    for (let i = 0; i < nm; i++) { const h = (Math.PI * i) / nm; trace(cercle([0, 0, 0], [Math.cos(h), Math.sin(h), 0], [0, 0, 1], r).map(p => add(R(p), o)), vu, cache); }
    this.aretes(enchaine(cache).map(L => this.ligne(L)), true);
    const pl = this.plan(); if (this.O.garde) throw new ErreurTikz('garde ne s’applique pas à la sphère.');
    if (pl) { const n = unite(pl[0]), h = pl[1] / Math.hypot(...pl[0]) - pdt(n, o); if (Math.abs(h) < r) { const u = unite(Math.abs(n[2]) < 0.9 ? vec(n, [0, 0, 1]) : vec(n, [1, 0, 0])), c = add(o, n, h), L = cercle(c, u, vec(n, u), Math.sqrt(r * r - h * h)), A = [], B = []; trace(L, A, B); this.dessineSection(L.slice(0, -1), enchaine(A), enchaine(B)); if (typeof this.O['nom coupe'] === 'string') this.nomme(this.O['nom coupe'], c); } }
    this.aretes(enchaine(vu).map(L => this.ligne(L)), false); if (this.trait) this.peint([contour], { trait: this.trait, fond: null, g2: null, motif: null });
    if (typeof this.O.sommets === 'string') this.nomme(this.O.sommets.trim(), o);
  }
  nomme(n, p) { this.it.ecrisPoint(n, { p: this.P(p), b: null }); this.it.ecrisPoint('§3' + n, p); }
  noms(M) {
    const x = this.O.sommets; if (typeof x !== 'string') return; const N = coupe(x, ',').map(z => z.trim()), rond = M.F.some(f => f.l); if (rond) { const Z = M.V.slice(0, LISSE); [milieu(Z), M.V.length === LISSE + 1 ? M.V[LISSE] : milieu(M.V.slice(LISSE))].forEach((p, i) => N[i] && this.nomme(N[i], p)); return; }
    const c = this.P(milieu(M.V)), o = this.O.etiquettes, it = this.it;
    N.forEach((n, i) => { if (!n || !M.V[i]) return; this.nomme(n, M.V[i]); if (o === undefined) return; const p = this.P(M.V[i]), d = Math.hypot(p[0] - c[0], p[1] - c[1]) || 1, k = (9 * it.px) / it.k / d; it.noeud({ tx: `$${n}$`, p: [p[0] + (p[0] - c[0]) * k, p[1] + (p[1] - c[1]) * k], f: it.etatNoeud({ ...this.f, n: {} }, 'inner sep=0pt' + (o === true ? '' : ',' + o), this.env) }, this.env); });
  }
  dessin() {
    if (this.type === 'sphere') { this.sphere(); return; }
    let M = this.place(this.maille()); if (typeof this.O.sommets === 'string' && !M.F.some(f => f.l)) coupe(this.O.sommets, ',').forEach((n, i) => { if (n.trim() && M.V[i]) this.nomme(n.trim(), M.V[i]); }); /* connus avant la section */
    const u = 'patron' in this.O ? this.num('patron', 1) : 0;
    if (!M.libre && this.O.garde) { const pl = this.plan(); if (!pl) throw new ErreurTikz('garde demande coupe={…}'); const s = this.O.garde === 'dessus' ? -1 : 1; M = tranche(M, pl[0].map(x => x * s), pl[1] * s); if (!M.F.length) return; this.convexe(M); return; }
    if (u > 0) { if (M.nappe) throw new ErreurTikz('patron : seulement pour un solide à faces, un cylindre ou un cône.'); this.peintre(deplie(M, u), true); this.noms(M); return; }
    if (M.nappe) this.peintre(M, this.type === 'surface' || this.dessine); else if (M.libre) { this.peintre(M, true); } else this.convexe(M);
    this.noms(M);
  }
}
/** Mélange de deux couleurs rgb. */
function teinte(a, b, t) { const n = s => (s || '').match(/[\d.]+/g), p = n(a), q = n(b); if (!p || !q) return a; return `rgb(${p.slice(0, 3).map((x, i) => Math.round(+x + (q[i] - x) * Math.max(0, Math.min(1, t)))).join()})`; }
/** Met bout à bout des segments qui se touchent. */
function enchaine(S) {
  const K = new Map(), R = [], pris = new Set(), note = (c, i) => { if (!K.has(c)) K.set(c, []); K.get(c).push(i); }; S.forEach(([p, q], i) => { note(cle(p), i); note(cle(q), i); });
  const suite = p => { for (const i of K.get(cle(p)) || []) if (!pris.has(i)) { pris.add(i); return cle(S[i][0]) === cle(p) ? S[i][1] : S[i][0]; } return null; };
  S.forEach((s, i) => { if (pris.has(i)) return; pris.add(i); const L = [...s]; for (let p; (p = suite(L.at(-1)));) L.push(p); for (let p; (p = suite(L[0]));) L.unshift(p); R.push(L); });
  return R;
}

export function solide(it, c, e, env) {
  const S = new Solide(it, c, e, env), an = S.f.s.an, c0 = c.equivalent = { t: 'solide', l: S.sorties, m: e.m };
  if (an && ['pousse', 'monte', 'pulse', 'vient', 'suit', 'secoue'].some(k => an[k] !== undefined)) { /* le solide bouge d'un bloc */
    const { pousse, monte, pulse, vient, suit, secoue, ...reste } = an; S.f.s.an = Object.keys(reste).length ? reste : null;
    if (suit) it.etendSuit(suit, () => S.dessin()); S.sorties.length = 0; it.deplace(it.geste({ pousse, monte, pulse, vient, suit, secoue }, S.P(S.O.centre || S.O.base ? S.point(S.O.centre || S.O.base) : [0, 0, 0])), null, () => S.dessin());
  } else S.dessin();
  return c0;
}
