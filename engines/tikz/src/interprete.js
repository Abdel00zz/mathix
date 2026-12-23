/* Exécution d'un programme TikZ. Produit une scène indépendante du navigateur :
   { svg, etiquettes, defs, boite, points, ignores }.
   Chaque instruction retient ce qu'elle a lu (variables, points) et ce qu'elle a
   produit : tant que ses entrées ne changent pas, elle n'est pas recalculée. */
import { ALLURES, allerRetour, borne01, metamorphose, portion } from './animation.js';
import { compile, porteUnite, ErreurTikz, DEG } from './expression.js';
import { programme, analyse, chemin, options, coupe, nu, groupe, coordonnee, gnuplot, liste as decoupeListe } from './lecture.js';
import { repere, reperes, courbe, legende, relaxe } from './repere.js';
import { contourSvg, lindenmayer, delimiteur, tkzFonctions } from './complements.js';
import { tableau } from './tableau.js';
import { euclide } from './euclide.js';
import { solide } from './espace.js';
import { schema } from './schemas.js';

const PT = 0.0351460; /* 1 pt en cm */
const ID = [1, 0, 0, 1, 0, 0];
const ap = (m, p) => [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]];
const lin = (m, p) => [m[0] * p[0] + m[2] * p[1], m[1] * p[0] + m[3] * p[1]];
const comp = (a, b) => [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]];
const inv = m => { const d = m[0] * m[3] - m[1] * m[2] || 1e-12; return [m[3] / d, -m[1] / d, -m[2] / d, m[0] / d, (m[2] * m[5] - m[3] * m[4]) / d, (m[1] * m[4] - m[0] * m[5]) / d]; };
const rot = t => { const c = Math.cos(t * DEG), s = Math.sin(t * DEG); return [c, s, -s, c, 0, 0]; };
const tr = (x, y) => [1, 0, 0, 1, x, y];
const mel = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
const dist = (a, b) => Math.hypot(b[0] - a[0], b[1] - a[1]);
const angle = (a, b) => Math.atan2(b[1] - a[1], b[0] - a[0]) / DEG;
const bez = (p, q, r, s, t) => { const u = 1 - t, a = u * u * u, b = 3 * u * u * t, c = 3 * u * t * t, d = t * t * t; return [a * p[0] + b * q[0] + c * r[0] + d * s[0], a * p[1] + b * q[1] + c * r[1] + d * s[1]]; };
export const f2 = x => Math.round(x * 100) / 100;
const a2 = p => f2(p[0]) + ' ' + f2(p[1]);
const possede = (o, k) => Object.prototype.hasOwnProperty.call(o, k);

const EPAISSEURS = { 'ultra thin': 0.1, 'very thin': 0.2, thin: 0.4, semithick: 0.6, thick: 0.8, 'very thick': 1.2, 'ultra thick': 1.6 };
const TIRETS = { solid: null, dashed: [3, 3], 'densely dashed': [3, 2], 'loosely dashed': [3, 6], dotted: [0, 2], 'densely dotted': [0, 1.2], 'loosely dotted': [0, 4], dashdotted: [3, 2, 0, 2], 'dash dot': [3, 2, 0, 2] };
const POSITIONS = { above: [0, 1], below: [0, -1], left: [-1, 0], right: [1, 0], 'above left': [-1, 1], 'above right': [1, 1], 'below left': [-1, -1], 'below right': [1, -1] };
const ANCRES = { center: [0, 0], north: [0, 1], south: [0, -1], east: [1, 0], west: [-1, 0], 'north east': [1, 1], 'north west': [-1, 1], 'south east': [1, -1], 'south west': [-1, -1], base: [0, -0.4], mid: [0, 0], 'base west': [-1, -0.4], 'base east': [1, -0.4], text: [0, 0] };
const SUR = { midway: 0.5, 'near start': 0.25, 'near end': 0.75, 'very near start': 0.125, 'very near end': 0.875, 'at start': 0, 'at end': 1 };
const FORMES = new Set(['circle', 'rectangle', 'ellipse', 'diamond', 'regular polygon', 'star', 'rounded rectangle', 'cross out', 'coordinate', 'trapezium', 'isosceles triangle', 'cylinder', 'cloud', 'signal']);
const POLICES = { tiny: 0.55, scriptsize: 0.72, footnotesize: 0.82, small: 0.91, normalsize: 1, large: 1.2, Large: 1.42, LARGE: 1.7, huge: 2, Huge: 2.4 };
/* clés lues ailleurs ou sans effet à l'écran */
const MUETTES = new Set(['baseline', 'remember picture', 'overlay', 'on background layer', 'x radius', 'line join', 'behind path', 'transform canvas', 'execute at begin node', 'compat', 'use Hobby shortcut', 'cap', 'intersect', 'sort by', 'every axis/.append style', 'text height', 'text depth']);

/* options des courbes de pgfplots, gardées telles quelles pour repere.js */
const TRACES = new Set(('surf|mesh|scatter|contour gnuplot|contour filled|contour lua|contour|patch|shader|samples y|domain y|y domain|variable y|z buffer|quiver|bar shift|bar width|nodes near coords|error bars/.cd|x dir|y dir|x explicit|y explicit|x fixed|y fixed|x fixed relative|y fixed relative|restrict y to domain|restrict x to domain|restrict z to domain|area legend|forget plot|faceted color|colormap name|xbar|ybar interval|ybar stacked|xbar stacked').split('|'));
/* styles que les bibliothèques de TikZ fournissent tout faits ; un \tikzset les remplace */
const FOURNIS = { '/help lines': 'gray!45,very thin', '/state': 'draw,circle,minimum size=2.2em', '/accepting': 'double,double distance=1.4pt', '/concept': 'draw=none,circle,fill=concept color,text=white,align=center,minimum size=\\mtconcept' };

export const STYLE = Object.freeze({ ep: 0.4, trait: null, fond: null, txt: null, col: null, op: 1, of: null, od: null, ot: null, tir: null, fl: null, rc: 0, motif: null, mcol: null, g1: null, g2: null, gm: null, gd: null, ga: 0, er: 0, cap: null, join: null, dbl: null, sg: 0, sd: 0, defFl: 'S', calque: null });

/* ---------- environnement de lecture des variables ---------- */
export class Env {
  constructor(it, v, radians = false) { this.it = it; this.v = v; this.radians = radians; }
  enfant() { return new Env(this.it, Object.create(this.v), this.radians); }
  lire(n) { return this.it.lisVar(this.v, n); }
  fonction(n) { return this.it.lisVar(this.v, 'f(' + n); }
  alea() { return this.it.alea(); }
}

/* Journal des lectures et des écritures d'une instruction. */
class Suivi {
  constructor(base) { this.base = base; this.dv = new Map(); this.dp = new Map(); this.ev = []; this.ep = new Map(); }
  valide(v, pts) {
    for (const [n, x] of this.dv) if (v[n] !== x) return false;
    for (const [n, x] of this.dp) if (pts.get(n) !== x) return false;
    return true;
  }
}

const vide = () => ({ g: [], et: [], defs: [], fond: [], b: null, cadre: null });
export const unionBoite = (a, b) => (!a ? b : !b ? a : [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.max(a[2], b[2]), Math.max(a[3], b[3])]);

export class Interprete {
  /** options : { palette, mesure(texte, format) → {w,h}, police (px), prefixe } */
  constructor(o) {
    this.pal = o.palette; this.mesure = o.mesure; this.police = o.police || 14; this.prefixe = o.prefixe || 'mt';
    this.memo = new Map(); this.ids = new Map(); this.memoPoints = new Map(); this.derniereBoite = [-1, -1, 1, 1];
    this.stats = { faites: 0, reprises: 0 };
  }
  get px() { return this.police * 0.0964; } /* 1 pt de TeX en pixels */
  oublie() { this.memo.clear(); }

  /** Exécute le programme. e : { k (px par cm), variables, points, graine, verrou } */
  rend(source, { k, variables = {}, points = {}, graine = 1 }) {
    if (this.source !== source || !this.ignores) this.ignores = new Set(); /* gardées d’une image à l’autre : une instruction reprise de mémoire ne les signale plus */
    if (k !== this.k || this.source !== source) { this.memo.clear(); this.k = k; this.source = source; }
    this.racine = Object.assign(Object.create(null), FOURNIS, variables);
    this.verrou = variables;
    this.pts = new Map(); this.suivi = null; this.boucle = 0; this.budget = 0; this.compteurs = new Map(); this.profondeur = 0;
    this.stats.faites = this.stats.reprises = 0;
    for (const n in points) {
      const c = points[n], d = this.memoPoints.get(n);
      const q = d && d.p[0] === c[0] && d.p[1] === c[1] ? d : { p: [c[0], c[1]], b: null };
      this.memoPoints.set(n, q); this.pts.set(n, q);
    }
    this.pts.set('§alea', graine >>> 0 || 1);
    const env = new Env(this, this.racine);
    if (!this.e0 || this.e0pal !== this.pal) { this.e0pal = this.pal; const noir = this.pal.couleur('black'); this.e0 = { m: ID, x: [1, 0], y: [0, 1], z: [-0.385, -0.385], s: { ...STYLE, col: noir }, n: {}, niv: 0, ax: null }; }
    this.sortie = vide();
    this.ligne = 0;
    try { this.bloc(programme(source), this.e0, env); } catch (e) { if (e.name === 'ErreurTikz' && !e.ligne) e.ligne = this.ligne; throw e; }
    const s = this.sortie, b = s.cadre || s.b;
    if (b) this.derniereBoite = b;
    return { svg: s.fond.concat(s.g), etiquettes: s.et, defs: s.defs, boite: b, points: this.pts, ignores: [...this.ignores], stats: { ...this.stats } };
  }

  /* ---------- lecture suivie ---------- */
  lisVar(v, n) {
    const x = v[n], s = this.suivi;
    if (s && !s.dv.has(n) && !(s.gl && s.gl.has(n))) this.note(s, v, n, x);
    return x;
  }
  note(s, v, n, x) {
    for (let e = v; e && e !== s.base; e = Object.getPrototypeOf(e)) if (possede(e, n)) return;
    s.dv.set(n, x);
  }
  ecrisVar(env, n, x) {
    if (env.v === this.racine && possede(this.verrou, n)) return;
    env.v[n] = x;
    if (this.suivi && env.v === this.suivi.base) this.suivi.ev.push([n, x]);
  }
  /** Écriture globale (compteurs, \\xdef) : elle traverse les portées en cours de calcul. */
  ecrisGlobal(env, n, x) {
    if (possede(this.verrou, n)) return;
    for (let e = env.v; e && e !== this.racine; e = Object.getPrototypeOf(e)) if (possede(e, n)) e[n] = x;
    this.racine[n] = x;
    for (let s = this.suivi; s; s = s.parent) { s.base[n] = x; s.ev.push([n, x]); (s.gl = s.gl || new Set()).add(n); }
  }
  lisPoint(n) {
    const x = this.pts.get(n), s = this.suivi;
    if (s && !s.ep.has(n) && !s.dp.has(n)) s.dp.set(n, x);
    return x;
  }
  ecrisPoint(n, x) { this.pts.set(n, x); if (this.suivi) this.suivi.ep.set(n, x); }
  alea() { /* mulberry32 : même graine, même figure */
    let a = this.lisPoint('§alea');
    a = (a + 0x6D2B79F5) | 0; this.ecrisPoint('§alea', a);
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  }
  compte(n = 1) { if ((this.budget += n) > 400000) throw new ErreurTikz('Figure trop lourde : réduisez les boucles ou le nombre de points.'); }

  /* ---------- mémoire ---------- */
  memorise(cle, e, env, calcul) {
    if (this.boucle) return calcul();
    const c = this.memo.get(cle), parent = this.suivi;
    let r, s;
    if (c && c.e === e && c.s.valide(env.v, this.pts)) {
      r = c.r; s = c.s; this.stats.reprises++;
      for (const [n, x] of s.ev) { if (s.gl && s.gl.has(n)) this.ecrisGlobal(env, n, x); else env.v[n] = x; }
      for (const [n, x] of s.ep) this.pts.set(n, x);
    } else {
      s = this.suivi = new Suivi(env.v); s.parent = parent; this.stats.faites++;
      try { r = calcul(); } finally { this.suivi = parent; }
      this.memo.set(cle, { e, s, r });
    }
    if (parent) {
      for (const [n, x] of s.dv) if (!parent.dv.has(n)) this.note(parent, env.v, n, x);
      for (const [n, x] of s.dp) if (!parent.ep.has(n) && !parent.dp.has(n)) parent.dp.set(n, x);
      if (env.v === parent.base) parent.ev.push(...s.ev);
      for (const [n, x] of s.ep) parent.ep.set(n, x);
    }
    return r;
  }
  /** Exécute f dans une sortie neuve et la renvoie. */
  isole(f) { const p = this.sortie; this.sortie = vide(); try { f(); return this.sortie; } finally { this.sortie = p; } }
  verse(r, sansBoite) {
    const s = this.sortie;
    if (r.g.length) s.g.push(r.noeud || (r.noeud = r.g.length === 1 ? r.g[0] : { t: 'g', a: {}, e: r.g }));
    if (r.et.length) s.et.push(...r.et);
    if (r.defs.length) s.defs.push(...r.defs);
    if (r.fond.length) s.fond.push(...r.fond);
    if (!sansBoite) s.b = unionBoite(s.b, r.b);
    if (r.cadre) s.cadre = r.cadre;
  }
  id(cle) { let i = this.ids.get(cle); if (!i) { i = this.ids.size + 1; this.ids.set(cle, i); } const n = (this.compteurs.get(i) || 0) + 1; this.compteurs.set(i, n); return `${this.prefixe}-${i}-${n}`; }

  /* ---------- instructions ---------- */
  bloc(L, e, env) {
    if (++this.profondeur > 60) throw new ErreurTikz('Appels imbriqués trop profonds.');
    const racine = this.sortie;
    let ouverts = 0;
    for (const c of L) {
      if (c.ou) this.ligne = c.ou;
      this.compte();
      switch (c.c) {
        case 'reglages': e = this.memorise(c, e, env, () => this.applique(c.o, e, env)); break;
        case 'def': this[c.g ? 'ecrisGlobal' : 'ecrisVar'](env, c.n, this.reduit(c.v, env)); break;
        case 'calcul': { const v = compile(c.v)(env); this[c.g ? 'ecrisGlobal' : 'ecrisVar'](env, c.n, c.entier ? Math.trunc(v) : v); break; }
        case 'graine': this.ecrisPoint('§alea', Math.trunc(compile(c.v)(env)) >>> 0 || 1); break;
        case 'macro': this.ecrisVar(env, '\\' + c.n, c); break;
        case 'couleur': this.pal.definis(c.n, c.m, c.v); break;
        case 'alias': { const q = this.pal.couleur(c.v); if (q) this.pal.definis(c.n, 'RGB', q.slice(4, -1)); break; }
        case 'styles': e = this.memorise(c, e, env, () => this.applique(c.v, e, env)); break;
        case 'si': this.bloc(this.vrai(c, env) ? c.oui : c.non, e, env); break;
        case 'boucle': this.boucle++; try { for (let i = 0; ; i++) { if (i > 5000) throw new ErreurTikz('Boucle sans fin : sa condition reste vraie.'); this.bloc(c.avant, e, env); if (!this.vrai(c, env)) break; this.bloc(c.apres, e, env); } } finally { this.boucle--; } break;
        case 'vue': { const a = this.num(c.a, env) * DEG, b = this.num(c.b, env) * DEG, q = z => +z.toFixed(6), [A, B, C, D] = [Math.cos(a), Math.sin(a), Math.cos(b), Math.sin(b)]; this.ecrisVar(env, '/tdplot_main_coords', `x={(${q(C)}cm,${q(-A * D)}cm)},y={(${q(D)}cm,${q(A * C)}cm)},z={(0cm,${q(B)}cm)}`); break; }
        case 'loupe': this.loupe(c, e, env); break;
        case 'reperes': this.verse(this.memorise(c, e, env, () => this.isole(() => reperes(this, c, e, env.enfant())))); break;
        case 'legende': legende(this, c, e, env); break;
        case 'trace':
          if (c.cmd === 'clip') {
            const id = this.id(c), r = this.memorise(c, e, env, () => this.isole(() => {
              const q = this.isole(() => this.chemin(c.p, { ...e, s: { ...e.s, fond: '#000', trait: null } }, env, 'fill'));
              this.sortie.b = q.b; this.sortie.g = q.g;
            }));
            const n = { t: 'g', a: { 'clip-path': `url(#${id})` }, e: [] };
            this.sortie.g.push(n);
            this.sortie.defs.push({ t: 'clipPath', id, a: { id }, e: r.g });
            const p = this.sortie; ouverts++;
            this.sortie = { ...vide(), g: n.e, et: p.et, defs: p.defs, fond: p.fond, parent: p, decoupe: r.b };
          } else this.verse(this.memorise(c, e, env, () => this.isole(() => this.chemin(c.p, e, env, c.cmd))));
          break;
        case 'pour': this.verse(this.memorise(c, e, env, () => this.isole(() => { this.boucle++; try { this.pour(c, env, w => this.bloc(c.corps, e, w)); } finally { this.boucle--; } }))); break;
        case 'appel': {
          const m = this.lisVar(env.v, '\\' + c.n);
          if (m) { const a = m.d === undefined ? c.a : [c.o ?? m.d, ...c.a], p = programme(m.v.replace(/#(\d)/g, (_, i) => a[i - 1] ?? '')); this.verse(this.memorise(c, e, env, () => this.isole(() => this.bloc(p, e, env.enfant())))); break; }
          const v = this.lisVar(env.v, c.n);
          if (typeof v === 'string') { this.bloc(programme(v), e, env); break; }
          throw new ErreurTikz(`Commande non prise en charge : \\${c.n}`);
        }
        case 'scope': this.verse(this.memorise(c, e, env, () => this.isole(() => {
          const cle = c.oc || (c.oc = {}), w = env.enfant(), f = c.o ? this.memorise(cle, e, w, () => this.applique(c.o, e, w)) : e;
          if (c.calque || f.s.calque) { const r = this.isole(() => this.bloc(c.corps, f, w)); if ((c.calque || f.s.calque) === 'background') { this.sortie.fond.push(...r.fond, ...r.g); this.sortie.et.push(...r.et); this.sortie.defs.push(...r.defs); this.sortie.b = r.b; } else this.verse(r); } else this.bloc(c.corps, f, w);
        }))); break;
        case 'repere': this.verse(this.memorise(c, e, env, () => this.isole(() => repere(this, c, e, env.enfant())))); break;
        case 'courbe': courbe(this, c, e, env); break;
        case 'matrice': this.verse(this.memorise(c, e, env, () => this.isole(() => this.matrice(c, e, env)))); break;
        case 'tab': tableau(this, c, e, env); break;
        case 'solide': case 'schema': {
          const m = this.lisVar(env.v, '\\' + c.n); if (m) { const p = programme(m.v.replace(/#(\d)/g, (_, i) => c.a[i - 1] ?? '')); this.verse(this.memorise(c, e, env, () => this.isole(() => this.bloc(p, e, env.enfant())))); break; } /* l'auteur a défini sa propre commande */
          this.verse(this.memorise(c, e, env, () => this.isole(() => (c.c === 'solide' ? solide : schema)(this, c, e, env)))); break;
        }
        case 'euclide': { const g = tkzFonctions(this, c, env); if (g !== null) { if (g) { if (c.genere !== g) { c.genere = g; c.prog = analyse(g); } this.bloc(c.prog, e, env); } break; } const f = () => euclide(this, c, e, env); if (/^tkz(?:Draw|Fill|Mark|Label|Auto)/.test(c.n)) this.verse(this.memorise(c, e, env, () => this.isole(f))); else if (c.n === 'tkzDefPoint') this.verse(this.isole(f)); else f(); break; }
        default: throw new ErreurTikz(`Instruction inconnue : ${c.c}`);
      }
    }
    while (ouverts--) { const s = this.sortie, p = s.parent; p.b = unionBoite(p.b, s.b && s.decoupe ? [Math.max(s.b[0], s.decoupe[0]), Math.max(s.b[1], s.decoupe[1]), Math.min(s.b[2], s.decoupe[2]), Math.min(s.b[3], s.decoupe[3])] : s.b); if (s.cadre) p.cadre = s.cadre; this.sortie = p; }
    this.sortie = racine; this.profondeur--;
  }
  vrai(c, env) { return c.egal ? this.subst(c.egal[0], env).trim() === this.subst(c.egal[1], env).trim() : compile(c.test)(env); }
  /** \\spy … on (point) in node at (point) : une loupe sur ce qui est déjà dessiné. */
  loupe(c, e, env) {
    const O = {}; for (const q of [e.loupe || '', c.o, c.n.o]) for (const [k, x] of options(this.subst(q, env))) O[k] = x;
    const A = this.coord(c.sur, e, env).p, B = c.n.at ? this.coord(c.n.at, e, env).p : A, M = O.magnification ? this.num(O.magnification, env) : 2, D = O.size && O.size !== true ? this.lpx(O.size, env) : this.k, w = O.width ? this.lpx(O.width, env) : D, h = O.height ? this.lpx(O.height, env) : D, rond = 'circle' in O || !('rectangle' in O);
    const reste = Object.entries(O).filter(([k]) => !/^(?:magnification|size|width|height|circle|rectangle|connect spies|lens)$/.test(k)).map(([k, x]) => (x === true ? k : `${k}={${x}}`)).join(','), f = this.applique('draw,' + reste, { ...e, n: {} }, env), id = this.id(c), a = this.P(A), b = this.P(B), s = f.s, tr_ = { fill: 'none', stroke: s.trait || s.col, 'stroke-width': f2(s.ep * this.px) };
    const forme = (p, z, q) => (rond ? { t: 'circle', a: { cx: f2(p[0]), cy: f2(p[1]), r: f2(w / 2 / z), ...q } } : { t: 'rect', a: { x: f2(p[0] - w / 2 / z), y: f2(p[1] - h / 2 / z), width: f2(w / z), height: f2(h / z), ...q } }), dessin = this.sortie.g.slice();
    this.sortie.defs.push({ t: 'clipPath', id, a: { id }, e: [forme(b, 1, {})] });
    if ('connect spies' in O) { const d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, u = [(b[0] - a[0]) / d, (b[1] - a[1]) / d]; this.ajoute('path', { d: `M${a2([a[0] + u[0] * w / 2 / M, a[1] + u[1] * w / 2 / M])}L${a2([b[0] - u[0] * w / 2, b[1] - u[1] * w / 2])}`, ...tr_ }); }
    this.sortie.g.push(forme(b, 1, { fill: this.pal.couleur('white') }), { t: 'g', a: { 'clip-path': `url(#${id})` }, e: [{ t: 'g', a: { transform: `translate(${a2(b)}) scale(${M}) translate(${a2([-a[0], -a[1]])})` }, e: dessin }] }, forme(b, 1, tr_), forme(a, M, tr_));
    this.etend(b[0] - w / 2, b[1] - h / 2, b[0] + w / 2, b[1] + h / 2); if (c.n.nom) this.ecrisPoint(c.n.nom, { p: B, b: { w, h, f: rond ? 'circle' : 'rectangle' } });
  }
  /** Valeur d'un \def : nombre si possible, sinon texte aux macros déjà remplacées. */
  reduit(s, env) {
    const t = s.trim();
    if (/^-?(\d+\.?\d*|\.\d+)$/.test(t)) return +t;
    return this.subst(t, env);
  }
  pour(c, env, corps) {
    let l = c.liste.l;
    if (!l) { const v = env.lire(c.liste.brut.trim().slice(1)); if (v === undefined) throw new ErreurTikz(`Variable inconnue : ${c.liste.brut}`); l = decoupeListe(String(v)).l; }
    const it = this.deplie(l, env);
    let k = c.depuis === undefined || c.depuis === null ? 0 : compile(c.depuis)(env) - 1;
    const garde = c.retient.map(x => (x.i === undefined ? undefined : /^[-\d.\s\\(]/.test(x.i) ? compile(x.i)(env) : x.i));
    for (const z of it) {
      this.compte();
      const w = env.enfant();
      c.retient.forEach((x, i) => { w.v[x.b] = garde[i]; });
      if (typeof z === 'number') { for (const n of c.v) w.v[n] = z; }
      else {
        const q = c.v.length > 1 ? coupe(z, '/') : [z];
        c.v.forEach((n, j) => { const t = nu(this.subst(q[j] ?? q[q.length - 1], env)); w.v[n] = /^-?(\d+\.?\d*|\.\d+)$/.test(t) ? +t : t; });
      }
      k++;
      if (c.compte) w.v[c.compte] = k;
      for (const x of c.evalue) w.v[x.a] = compile(x.f)(w);
      corps(w);
      c.retient.forEach((x, i) => { garde[i] = w.v[x.a]; });
    }
  }
  /** Développe « 0,30,...,180 ». */
  deplie(l, env) {
    const i = l.indexOf('...');
    if (i < 0) return l;
    const val = s => compile(nu(s))(env), a = val(l[i - 1]), b = val(l[i + 1]), avant = i > 1 ? val(l[i - 2]) : null;
    const pas = avant === null ? (b >= a ? 1 : -1) : a - avant, r = l.slice(0, i - 1).map(x => x);
    if (!pas || !isFinite(pas) || !isFinite(b)) return l.filter(x => x !== '...');
    const n = Math.floor((b - a) / pas + 1e-6);
    if (n > 20000) throw new ErreurTikz('Boucle \\foreach trop longue.');
    for (let j = 0; j <= n; j++) r.push(+(a + j * pas).toFixed(8));
    return r.concat(this.deplie(l.slice(i + 2), env));
  }

  /* ---------- textes et macros ---------- */
  subst(s, env) {
    if (!s.includes('\\')) return s;
    return s.replace(/\\([A-Za-z]+)/g, (m, n) => { const v = env.lire(n); return v === undefined ? m : typeof v === 'number' ? String(+v.toFixed(8)) : v; });
  }
  nombre(v, prec = 2) { if (!isFinite(v)) return v > 0 ? '+\\infty' : v < 0 ? '-\\infty' : '?'; const s = String(+(+v).toFixed(prec)); return (s === '-0' ? '0' : s).replace('.', '{,}'); }
  texte(s, env) {
    if (!s.includes('\\')) return s;
    if (/\\(?:pgfmath(?:parse|setmacro|truncatemacro)|ifnum|ifodd|numexpr)(?![A-Za-z])/.test(s)) [s, env] = this.calculs(s, env);
    s = s.replace(/\\(?:pgfmathprintnumber|num)\s*(?:\[([^\]]*)\])?\s*\{([^{}]*)\}/g, (_, o, x) => {
      const q = Object.fromEntries(options(o || '')), v = compile(x)(env), p = q.precision ? +q.precision : 2;
      return q['fixed zerofill'] || q['zerofill'] ? v.toFixed(p).replace('.', '{,}') : this.nombre(v, p);
    });
    /* Une commande que TeX connaît (\sqrt, \frac, \vec…) garde son nom ; ses arguments sont développés comme le reste. */
    for (let t = 0; t < 8 && /\\[A-Za-z]/.test(s); t++) {
      let change = false, r = '', i = 0, m;
      const nom = /\\([A-Za-z]+)/g, groupe = /\s*\{([^{}]*)\}/y;
      while ((m = nom.exec(s))) {
        const n = m[1], f = env.lire('\\' + n), v = f ? undefined : env.lire(n);
        if (!f && v === undefined) continue;
        change = true; r += s.slice(i, m.index); i = nom.lastIndex;
        if (f) {
          const l = [];
          for (groupe.lastIndex = i; l.length < f.k;) { const g = groupe.exec(s); if (!g) break; l.push(g[1]); i = groupe.lastIndex; }
          r += f.v.replace(/#(\d)/g, (_, j) => l[j - 1] ?? '');
        } else r += typeof v === 'number' ? this.nombre(v) : v;
        nom.lastIndex = i;
      }
      if (!change) break;
      s = r + s.slice(i);
    }
    return s;
  }

  /** Calculs écrits dans une étiquette : \\pgfmathparse{…}\\pgfmathresult, \\ifnum … \\else … \\fi, \\the\\numexpr. */
  calculs(s, env) {
    const w = env.enfant(); let m;
    s = s.replace(/(?:\\the)?\\numexpr\s*([^\\{}]*(?:\\[A-Za-z]+[^\\{}]*)*?)\\relax/g, (_, x) => String(Math.round(compile(x)(w))));
    for (let i = 0; i < 40 && (m = /\\(?:ifnum|ifodd)(?![A-Za-z])((?:(?!\\if(?:num|odd)|\\fi(?![A-Za-z]))[\s\S])*)\\fi(?![A-Za-z])/.exec(s)); i++) {
      const q = /^\\ifodd/.test(m[0]) ? /^\s*(\\?\w+)\s*()()/.exec(m[1]) : /^([^<>=]+)([<>=])\s*(-?[\d.]+|\\[A-Za-z]+)\s*/.exec(m[1]); if (!q) break;
      const [oui, non = ''] = m[1].slice(q[0].length).split(/\\else(?![A-Za-z])/), v = q[2] ? compile(`(${q[1]})${q[2] === '=' ? '==' : q[2]}(${q[3]})`)(w) : Math.abs(compile(q[1])(w)) % 2; s = s.slice(0, m.index) + (v ? oui : non) + s.slice(m.index + m[0].length);
    }
    for (let i = 0; i < 60 && (m = /\\pgfmath(parse|setmacro|truncatemacro)\s*/.exec(s)); i++) {
      let k = m.index + m[0].length, n = 'pgfmathresult'; if (m[1] !== 'parse') { const q = /^\{?\\([A-Za-z]+)\}?\s*/.exec(s.slice(k)); if (!q) break; n = q[1]; k += q[0].length; }
      if (s[k] !== '{') break; const f = groupe(s, k), x = compile(s.slice(k + 1, f))(w), v = m[1] === 'truncatemacro' ? Math.trunc(x) : x; w.v[n] = v;
      /* une même étiquette peut refaire un calcul : chaque résultat vaut jusqu'au suivant */
      const suite = s.slice(f + 1), j = suite.search(new RegExp(`\\\\pgfmath${n === 'pgfmathresult' ? 'parse' : m[1] + '\\s*\\{?\\\\' + n}(?![A-Za-z])`)), a = j < 0 ? suite : suite.slice(0, j); s = s.slice(0, m.index) + a.replace(new RegExp(`\\\\${n}(?![A-Za-z])`, 'g'), (_, i) => (typeof v !== 'number' ? v : /(?:printnumber(?:\s*\[[^\]]*\])?\s*\{)$/.test(a.slice(0, i)) ? String(v) : this.nombre(v, 5))) + (j < 0 ? '' : suite.slice(j));
    }
    return [s, w];
  }

  /* ---------- longueurs ---------- */
  lireCoord(s) { return coordonnee(s); }
  num(x, env) { return compile(x === true ? '1' : x)(env); }
  /** Longueur en cm ; sans unité, elle est multipliée par def (en cm). */
  lon(x, env, def = 1) { const v = compile(x)(env); return porteUnite(x, env) ? v : v * def; }
  /** Longueur en pixels. Les pt suivent la taille du texte, les cm suivent la figure. */
  lpx(x, env) {
    if (x === true) return 0;
    const v = compile(x)(env);
    if (/cm|mm|\bin\b/.test(x) && porteUnite(x, env)) return v * this.k;
    return (porteUnite(x, env) ? v / PT : v) * this.px;
  }

  /* ---------- styles ---------- */
  definis(brut, env) {
    for (const [k0, x] of options(brut)) {
      const k = this.subst(k0, env);
      const m = /^(.*?)\/\.(style|append style|default|initial|style args|pic|style 2 args|code)$/.exec(k);
      if (!m) { this.ecrisVar(env, '/§defaut', ((env.lire('/§defaut') || '') + ',' + k + (x === true ? '' : `={${x}}`)).replace(/^,/, '')); continue; }
      if (/^\/?(?:tikz\/)?pics\//.test(m[1]) && x !== true) { const p = options(x).find(z => z[0] === 'code'); if (p) this.ecrisVar(env, '/' + m[1].trim().replace(/^.*pics\//, '') + '§pic', p[1]); continue; }
      const nom = '/' + m[1].trim().replace(/^\/?(tikz|pgfplots|pgf)\//, '');
      if (m[2] === 'append style') this.ecrisVar(env, nom, ((env.lire(nom) || '') + ',' + x).replace(/^,/, ''));
      else if (m[2] === 'default') this.ecrisVar(env, nom + '§d', x);
      else if (m[2] === 'pic') this.ecrisVar(env, nom + '§pic', x);
      else if (m[2] === 'style' || m[2] === 'style args') this.ecrisVar(env, nom, x === true ? '' : x);
      else this.ignores.add(k);
    }
  }
  couleur(x, env) {
    const s = x.includes('\\') ? this.subst(x, env) : x, c = this.pal.couleur(s);
    return c;
  }
  /** Applique une liste d'options à l'état e et renvoie un nouvel état. */
  applique(brut, e, env, noeud = false) {
    const r = { ...e, s: { ...e.s }, n: noeud ? {} : { ...e.n } };
    this.pose_(brut, r, env, noeud, 0);
    return r;
  }
  pose_(brut, r, env, noeud, prof) {
    if (!brut) return;
    if (prof > 12) throw new ErreurTikz('Styles imbriqués sans fin.');
    for (const [k, x] of options(brut)) {
      if (k.includes('\\')) { const t = this.subst(k, env); if (t !== k) { this.pose_(x === true ? t : `${t}={${x}}`, r, env, noeud, prof + 1); continue; } }
      this.option(k, x, r, env, noeud, prof);
    }
  }
  option(k, x, r, env, noeud, prof) {
    const s = r.s, n = r.n, V = () => this.num(x, env);
    if (k.startsWith('/tikz/')) k = k.slice(6);
    const st = env.lire('/' + k);
    if (st !== undefined) { const v = x === true ? env.lire('/' + k + '§d') || '' : x; this.pose_(st.includes('#') ? st.replace(/#1/g, v) : st, r, env, noeud, prof + 1); return; }
    if (x === true) {
      if (possede(EPAISSEURS, k)) { s.ep = EPAISSEURS[k]; return; }
      if (possede(TIRETS, k)) { s.tir = TIRETS[k]; return; }
      if (possede(SUR, k)) { n.t = SUR[k]; return; }
      if (k[0] === '"') { const f = k.lastIndexOf('"'); n.lib = k.slice(1, f); n.libs = [...(n.libs || []), [n.lib, k.slice(f + 1).trim()]]; const q = k.slice(f + 1).trim(); if (q) n.libo = q[0] === '{' ? nu(q) : q.replace(/^'/, 'swap,'); return; }
      if (k !== '-' ? /^[^"]*-[^"]*$/.test(k) && /[<>|]|Stealth|Latex|To\b|Bar|stealth|latex|Triangle|Circle|Hooks|Implies|\bto\b|^-?o$|-o$/.test(k) : true) { const f = this.fleches(k, s); if (f) { s.fl = f[0] || f[1] ? f : null; return; } }
      if (k === 'concept color' || TRACES.has(k)) { if (TRACES.has(k)) n[k] = true; return; }
      const c = this.couleur(k, env);
      if (c) { if (s.trait && s.trait !== 'none') s.trait = c; if (s.fond) s.fond = c; s.col = c; s.txt = c; return; }
    }
    if (possede(POSITIONS, k)) { n.pos = k; n.anc = null; n.de = null; if (x === true) n.dist = 0; else { const m = /^([\s\S]*?)\s*of\s+([\s\S]+)$/.exec(x); if (m) { n.de = this.subst(m[2].replace(/^\(|\)$/g, ''), env).trim(); const q = m[1].trim().split(/\s+and\s+/); n.dist = q[0] ? this.lpx(q[0], env) : (r.nd ?? this.k); n.dist2 = q[1] ? this.lpx(q[1], env) : null; } else n.dist = this.lpx(x, env); } return; }
    if (FORMES.has(k) && x === true) { n.forme = k; return; }
    switch (k) {
      case 'color': { const c = this.couleur(x, env); if (c) this.option(this.subst(x, env), true, r, env, noeud, prof); else this.ignores.add(`color=${x}`); return; }
      case 'draw': s.trait = x === true ? s.col : x === 'none' ? 'none' : this.couleur(x, env) || (this.ignores.add(`draw=${x}`), s.col); return;
      case 'fill': if (x === 'concept color') { s.fond = r.cc || s.col; return; } s.fond = x === true || x === '.' ? s.col : x === 'none' ? null : this.couleur(x, env) || (this.ignores.add(`fill=${x}`), s.col); if (x === 'none') { s.motif = null; s.g2 = null; } return;
      case 'text': s.txt = this.couleur(x, env); return;
      case 'opacity': s.op = V(); return;
      /* gestes d'animation : la valeur va de 0 (absent) à 1 (en place) */
      case 'trace': { const q = coupe(x === true ? '1' : x, ':').map(z => this.num(nu(z.trim()), env)); s.an = { ...s.an, tr: q.length > 1 ? [q[0], q[1]] : [0, q[0]] }; return; }
      case 'ecris': case 'pousse': case 'monte': case 'pulse': case 'cerne': case 'flash': case 'souligne': case 'secoue': s.an = { ...s.an, [k]: V() || 0 }; return;
      case 'vient': { const q = coupe(x === true ? '' : x, ':'), t = q[0].trim(); if (q.length < 2 || t[0] !== '(') throw new ErreurTikz('vient attend « {(x,y):avancement} »'); s.an = { ...s.an, vient: { p: this.coord(coordonnee(t.slice(1, -1)), { ...r, n: {} }, env).p, u: this.num(nu(q.slice(1).join(':').trim()), env) || 0 } }; return; }
      case 'passe': { const u = V() || 0; s.an = { ...s.an, tr: [1.3 * u - 0.3, 1.3 * u] }; return; } /* un éclair parcourt le trait */
      case 'devient': case 'suit': case 'deforme': case 'zoom': { /* « {objet:avancement} » */
        const q = coupe(x === true ? '' : x, ':'), objet = nu(q.slice(0, -1).join(':')), u = q.length > 1 ? this.num(nu(q.at(-1)), env) || 0 : 0; if (!objet) throw new ErreurTikz(`${k} attend « {…:avancement} »`);
        if (k === 'zoom') { const p = this.coord(coordonnee(objet.replace(/^\(|\)$/g, '')), r, env).p, l = ap(inv(r.m), p); r.m = comp(comp(comp(r.m, tr(l[0], l[1])), [u, 0, 0, u, 0, 0]), tr(-l[0], -l[1])); return; }
        if (k === 'deforme') { const f = coupe(objet, ',').map(nu); if (f.length !== 2) throw new ErreurTikz('deforme attend « {x\' , y\' : avancement} »'); const B = comp(r.m, [r.x[0], r.x[1], r.y[0], r.y[1], 0, 0]); s.an = { ...s.an, def: { X: compile(f[0]), Y: compile(f[1]), u, B, I: inv(B), env: env.enfant() } }; return; }
        if (k === 'devient' && noeud) { s.an = { ...s.an, dev: { tx: this.texte(objet, env), u: borne01(u) } }; return; }
        const C = new Chemin(this, { ...r, n: {}, s: { ...STYLE, col: s.col } }, env, 'path'); C.execute(chemin(objet), env); const S = C.S.filter(z => z.g.length); if (!S.length) throw new ErreurTikz(`${k} : chemin vide`);
        if (k === 'devient') s.an = { ...s.an, dev: { S, u: borne01(u) } }; else { const L = this.aplatit(S)[0], M = metre(L), p = M.en(borne01(u) * M.total).p, xs = L.map(z => z[0] - L[0][0]), ys = L.map(z => z[1] - L[0][1]); s.an = { ...s.an, suit: { d: [p[0] - L[0][0], p[1] - L[0][1]], b: [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)] } }; }
        return;
      }
      case 'fill opacity': s.of = V(); return;
      case 'draw opacity': s.od = V(); return;
      case 'text opacity': s.ot = V(); return;
      case 'transparent': s.op = 0; return;
      case 'semitransparent': s.op = 0.5; return;
      case 'nearly transparent': s.op = 0.25; return;
      case 'nearly opaque': s.op = 0.75; return;
      case 'opaque': s.op = 1; return;
      /* bibliothèques : automates, chaînes, bulles, ombres, cartes mentales */
      case 'auto': n.auto = x === 'right' ? -1 : 1; return;
      case 'swap': n.swap = true; return;
      case 'initial': case 'initial above': case 'initial below': case 'initial left': case 'initial right': n.initial = k.slice(8) || (x === true ? 'left' : x); return;
      case 'initial text': n.initTexte = x === true ? '' : x; return;
      case 'initial where': case 'initial distance': if (k === 'initial where') n.initial = x; return;
      case 'drop shadow': case 'circular drop shadow': case 'blur shadow': case 'copy shadow': case 'general shadow': n.ombre = x; return;
      case 'rectangle callout': case 'ellipse callout': case 'cloud callout': n.forme = k[0] === 'r' ? 'rectangle' : 'ellipse'; n.bulle = n.bulle || { r: [1, 0.6] }; return;
      case 'callout absolute pointer': n.bulle = { a: this.coord(coordonnee(nu(x).replace(/^\(|\)$/g, '')), { ...r, n: {} }, env).p }; return;
      case 'callout relative pointer': n.bulle = { r: this.coord(coordonnee(nu(x).replace(/^\(|\)$/g, '')), { ...r, m: ID, n: {} }, env).p }; return;
      case 'callout pointer width': case 'callout pointer arc': case 'callout pointer segments': return;
      case 'rectangle split': case 'circle split': n.parts = { rond: k[0] === 'c', h: n.parts && n.parts.h }; n.forme = k[0] === 'c' ? 'circle' : 'rectangle'; return;
      case 'rectangle split parts': case 'rectangle split draw splits': case 'rectangle split part align': case 'rectangle split part fill': n.parts = n.parts || {}; if (k.endsWith('fill')) n.parts.f = x; return;
      case 'rectangle split horizontal': n.parts = { ...n.parts, h: true }; return;
      case 'left delimiter': n.dg = x; return;
      case 'right delimiter': n.dd = x; return;
      case 'start chain': { const m = /^(\w+)?\s*(?:going\s+(.+))?$/.exec(x === true ? '' : x.trim()) || []; this.ecrisVar(env, '§chaine', { nom: m[1] && m[1] !== 'going' ? m[1] : 'chain', dir: (m[2] || (/^going\s/.test(x) ? x.slice(6) : 'right')).trim(), n: 0, av: null }); return; }
      case 'on chain': n.chaine = x === true ? true : x.replace(/^.*going\s+/, ''); return;
      case 'join': n.joint = x === true ? '' : x; return;
      case 'mindmap': r.ld = 3.1; r.sd = 60; r.carte = true; r.cc = r.cc || this.pal.couleur('blue'); return;
      case 'concept color': { const c = this.couleur(x, env); if (c) r.cc = c; return; }
      case 'grow cyclic': r.cy = { a: 90, s: null, p: 1 }; return;
      case 'clockwise from': r.cy = { a: V(), s: (r.cy && r.cy.s) || r.sa || null, p: -1 }; return;
      case 'counterclockwise from': r.cy = { a: V(), s: (r.cy && r.cy.s) || r.sa || null, p: 1 }; return;
      case 'sibling angle': r.sa = V(); if (r.cy) r.cy = { ...r.cy, s: r.sa }; return;
      case 'spy using outlines': case 'spy using overlays': case 'spy scope': r.loupe = x === true ? '' : x; return;
      case 'l-system': case 'lindenmayer system': r.lsys = (r.lsys ? r.lsys + ',' : '') + x; return;
      case 'line width': { const v = V(); s.ep = porteUnite(x, env) ? v / PT : v; return; }
      case 'dash pattern': { const l = []; const re = /(on|off)\s+([^\s]+(?:\s*(?:pt|cm|mm))?)/g; let m; while ((m = re.exec(x))) { const v = compile(m[2])(env); l.push(porteUnite(m[2], env) ? v / PT : v); } s.tir = l.length ? l : null; return; }
      case 'line cap': s.cap = x === 'rect' ? 'square' : x; return;
      case 'line join': s.join = x; return;
      case 'rounded corners': s.rc = x === true ? 4 * this.px : this.lpx(x, env); return;
      case 'sharp corners': s.rc = 0; return;
      case 'pattern': s.motif = x === true ? s.motif : this.subst(x, env); return;
      case 'pattern color': s.mcol = this.couleur(x, env); return;
      case 'left color': case 'top color': case 'inner color': s.g1 = this.couleur(x, env); s.gd = k[0]; s.g2 = s.g2 || this.pal.couleur('white'); return;
      case 'right color': case 'bottom color': case 'outer color': s.g2 = this.couleur(x, env); s.g1 = s.g1 || this.pal.couleur('white'); s.gd = k[0] === 'r' ? 'l' : k[0] === 'b' ? 't' : 'i'; return;
      case 'middle color': s.gm = this.couleur(x, env); return;
      case 'ball color': { const c = this.subst(x, env); s.g1 = this.pal.couleur(this.pal.theme === 'sombre' ? c + '!60!black' : c + '!25'); s.gm = this.pal.couleur(c); s.g2 = this.pal.couleur(this.pal.theme === 'sombre' ? c + '!55!white' : c + '!60!black') || s.gm; s.gd = 'b!'; return; }
      case 'shading': if (x === 'ball') this.option('ball color', 'blue', r, env, noeud, prof); return;
      case 'shading angle': s.ga = V(); return;
      case 'double': s.dbl = { c: x === true ? this.pal.couleur('white') : this.couleur(x, env), d: s.dbl ? s.dbl.d : 0.6 }; return;
      case 'double distance': s.dbl = { c: s.dbl ? s.dbl.c : this.pal.couleur('white'), d: this.lon(x, env, PT) / PT }; return;
      case 'even odd rule': s.er = 1; return;
      case 'nonzero rule': s.er = 0; return;
      case 'shorten >': s.sd = this.lpx(x, env); return;
      case 'shorten <': s.sg = this.lpx(x, env); return;
      case '>': { const f = this.fleches('-' + (x.includes('[') ? `{${x}}` : x), s); s.defFl = (f && f[1]) || s.defFl; return; }
      case 'arrows': { const f = this.fleches(x, s); if (f) s.fl = f; return; }
      /* transformations */
      case 'scale': { const v = V(); if (noeud) n.ech = (n.ech || 1) * v; else r.m = comp(r.m, [v, 0, 0, v, 0, 0]); return; }
      case 'xscale': r.m = comp(r.m, [V(), 0, 0, 1, 0, 0]); return;
      case 'yscale': r.m = comp(r.m, [1, 0, 0, V(), 0, 0]); return;
      case 'xslant': r.m = comp(r.m, [1, 0, V(), 1, 0, 0]); return;
      case 'yslant': r.m = comp(r.m, [1, V(), 0, 1, 0, 0]); return;
      case 'rotate': if (noeud) n.rot = V(); else r.m = comp(r.m, rot(V())); return;
      case 'shift': { const c = this.coord(coordonnee(x.trim()[0] === '(' ? x.trim().slice(1, -1) : x), { ...r, m: ID }, env).p; if (noeud) n.dec = c; else r.m = comp(r.m, tr(c[0], c[1])); return; }
      case 'xshift': { const v = this.lon(x, env, PT); if (noeud) n.dec = [(n.dec ? n.dec[0] : 0) + v, n.dec ? n.dec[1] : 0]; else r.m = comp(r.m, tr(v, 0)); return; }
      case 'yshift': { const v = this.lon(x, env, PT); if (noeud) n.dec = [n.dec ? n.dec[0] : 0, (n.dec ? n.dec[1] : 0) + v]; else r.m = comp(r.m, tr(0, v)); return; }
      case 'rotate around': { const i = coupe(x, ':'), p = this.coord(coordonnee(i.slice(1).join(':').trim().slice(1, -1)), { ...r, m: ID }, env).p; r.m = comp(comp(comp(r.m, tr(p[0], p[1])), rot(this.num(i[0], env))), tr(-p[0], -p[1])); return; }
      case 'cm': { const q = coupe(x, ','), v = q.slice(0, 4).map(z => this.num(nu(z), env)), p = this.coord(coordonnee(q.slice(4).join(',').trim().slice(1, -1)), { ...r, m: ID }, env).p; r.m = comp(r.m, [v[0], v[1], v[2], v[3], p[0], p[1]]); return; }
      case 'reset cm': r.m = ID; return;
      case 'transform shape': r.forme = true; return;
      case 'x': case 'y': case 'z': {
        const t = x.trim();
        if (t[0] === '(') { const q = coupe(t.slice(1, -1), ','); r[k] = [this.lon(nu(q[0]), env), this.lon(nu(q[1]), env)]; } else { const v = this.lon(t, env); r[k] = k === 'x' ? [v, 0] : k === 'y' ? [0, v] : [v, v]; }
        return;
      }
      case '3d view': { const q = x === true ? [-30, 15] : (x[0] === '{' ? [nu(x.slice(0, groupe(x, 0) + 1)), nu(x.slice(groupe(x, 0) + 1))] : x.split(/\}\s*\{/).map(z => z.replace(/[{}]/g, ''))).map(z => this.num(z, env)); vue3d(r, q[0], q[1]); return; }
      case 'isometric view': vue3d(r, -45, 35.26); return;
      /* nœuds */
      case 'anchor': n.anc = this.subst(x, env); n.pos = null; return;
      case 'centered': n.pos = null; n.anc = null; return;
      case 'pos': n.t = V(); return;
      case 'sloped': n.inc = true; return;
      case 'shape': n.forme = x; return;
      case 'regular polygon sides': case 'star points': n.cotes = V(); return;
      case 'inner sep': n.sx = n.sy = this.lpx(x, env); return;
      case 'inner xsep': n.sx = this.lpx(x, env); return;
      case 'inner ysep': n.sy = this.lpx(x, env); return;
      case 'outer sep': n.out = this.lpx(x, env); return;
      case 'minimum size': if (x === '\\mtconcept') { const m = [0, 62, 46, 34][Math.min(3, (r.niv || 0) + 1)] * this.px; n.minw = n.minh = m; return; } n.minw = n.minh = this.lpx(x, env); return;
      case 'minimum width': n.minw = this.lpx(x, env); return;
      case 'minimum height': n.minh = this.lpx(x, env); return;
      case 'text width': n.tw = this.lpx(x, env); return;
      case 'align': n.al = x.replace('flush ', ''); return;
      case 'font': case 'node font': r.police = x; return;
      case 'label': case 'pin': (n.labs = n.labs || []).push(x); return;
      case 'fit': n.fit = x; return;
      case 'at': n.at = x; return;
      case 'name': n.nom = this.subst(x, env); return;
      case 'alias': n.alias = this.subst(x, env); return;
      case 'node distance': r.nd = this.lpx(x.split(/\s+and\s+/)[0], env); return;
      case 'node contents': n.contenu = x; return;
      case 'circle through': n.par = x; n.forme = 'circle'; return;
      case 'nodes': r.nds = x; return;
      /* grilles, courbes */
      case 'step': n.pas = x; return;
      case 'xstep': n.pasx = x; return;
      case 'ystep': n.pasy = x; return;
      case 'domain': n.dom = x; return;
      case 'samples': n.ech_ = V(); return;
      case 'samples at': n.en = x; return;
      case 'variable': n.vari = x.trim().replace('\\', ''); return;
      case 'smooth': case 'smooth cycle': case 'const plot': case 'ycomb': case 'xcomb': case 'ybar': case 'sharp plot': case 'sharp cycle': case 'only marks': n[k] = true; return;
      case 'tension': n.tension = V(); return;
      case 'mark': n.marque = x === true ? '*' : x; return;
      case 'mark size': n.mtaille = this.lpx(x, env); return;
      case 'mark options': n.mopt = x; return;
      /* courbes de liaison */
      case 'bend left': n.pli = x === true ? 30 : V(); return;
      case 'bend right': n.pli = -(x === true ? 30 : V()); return;
      case 'out': n.sort = V(); return;
      case 'in': n.entre = V(); return;
      case 'relative': n.relatif = true; return;
      case 'looseness': n.mou = V(); return;
      case 'loop': n.boucle = x === true ? 'above' : x; return;
      case 'loop above': case 'loop below': case 'loop left': case 'loop right': n.boucle = k.slice(5); return;
      case 'radius': n.r = x; return;
      case 'x radius': n.rx = x; return;
      case 'y radius': n.ry = x; return;
      case 'start angle': n.a0 = V(); return;
      case 'end angle': n.a1 = V(); return;
      case 'delta angle': n.da = V(); return;
      /* décorations */
      case 'decorate': n.deco = n.deco || {}; n.decorer = true; return;
      case 'decoration': { n.deco = { ...(n.deco || {}) }; for (const [a, b] of options(x)) { if (a === 'mark') (n.deco.marques = (n.deco.marques || []).slice()).push(b); else if (b === true && a === 'text along path') n.deco.type = 'texte'; else if (b === true && !['mirror', 'raise'].includes(a)) n.deco.type = a; else n.deco[a] = b; } return; }
      case 'postaction': (n.post = (n.post || []).slice()).push(x); return;
      case 'preaction': (n.pre = (n.pre || []).slice()).push(x); return;
      /* angles */
      case 'angle radius': n.ar = this.lpx(x, env); return;
      case 'angle eccentricity': n.ex = V(); return;
      /* arbres */
      case 'level distance': r.ld = this.lon(x, env, PT); return;
      case 'sibling distance': r.sd = this.lon(x, env, PT); return;
      case 'grow': case "grow'": r.dir = { down: -90, up: 90, left: 180, right: 0, south: -90, north: 90, east: 0, west: 180 }[x] ?? this.num(x, env); r.dirInv = k !== 'grow'; return;
      /* intersections */
      case 'name path': case 'name path global': n.np = this.subst(x, env); return;
      case 'name intersections': this.intersections(x, env); return;
      case 'use as bounding box': n.cadre = true; return;
      case 'declare function': for (const l of coupe(x, ';')) { const m = /^\s*([A-Za-z_]\w*)\s*\(([^)]*)\)\s*=\s*([\s\S]+)$/.exec(l); if (m) this.fonctionUtilisateur(m[1], m[2].split(',').map(z => z.trim().replace('\\', '')).filter(Boolean), nu(m[3]), env); } return;
      case 'trig format': case 'trig format plots': env.radians = x === 'rad'; return;
      case 'xyz view': case 'text format': return;
      default: {
        if (TRACES.has(k)) { n[k] = x; return; }
        let m = /^canvas is ([xyz])([xyz]) plane at ([xyz])$/.exec(k);
        if (m) { const v = V(), a = r[m[1]], b = r[m[2]], c = r[m[3]]; r.m = comp(r.m, [a[0], a[1], b[0], b[1], c[0] * v, c[1] * v]); r.x = [1, 0]; r.y = [0, 1]; return; }
        if (/\/\.(style|append style|default|pic|style args)$/.test(k)) { this.definis(`${k}={${x === true ? '' : x}}`, env); return; }
        if (!MUETTES.has(k) && !/^every /.test(k)) this.ignores.add(k);
      }
    }
  }
  fonctionUtilisateur(nom, args, corps, env) {
    const f = compile(corps);
    this.ecrisVar(env, 'f(' + nom, memoF(nom + '|' + args + '|' + corps, () => (e, a) => {
      const w = new Env(e.it, Object.create(e.v), e.radians);
      args.forEach((n, i) => { w.v[n] = a[i]; });
      return f(w);
    }));
  }
  /** « <-> », « -{Stealth[scale=2]} » → [début, fin] */
  fleches(t, s) {
    let p = 0, i = -1;
    for (let k = 0; k < t.length; k++) { const c = t[k]; if ('{[('.includes(c)) p++; else if ('}])'.includes(c)) p--; else if (c === '-' && !p) { i = k; break; } }
    if (i < 0) return null;
    const lis = (b, debut) => {
      b = nu(b).trim(); if (!b) return null;
      const m = /^\[?\s*(>>|<<|>\||\|<|[<>|]|[A-Za-z][A-Za-z']*)\s*(\[[^\]]*\])?(\s*[A-Za-z>|<].*)?$/.exec(b);
      if (!m) return null;
      const q = {}; for (const [a, v] of options((m[2] || '').slice(1, -1))) q[a] = v;
      let g = m[1], d = 1, ty;
      if (g === '>>' || g === '<<') { d = 2; g = '>'; }
      if (g === '>' || g === '<') ty = typeof s.defFl === 'string' ? s.defFl : null; else if (/^(Latex|latex)/.test(g)) ty = 'L'; else if (/^(Stealth|stealth)/.test(g)) ty = 'S'; else if (/^(To|to|Computer)/.test(g)) ty = 'T'; else if (/^Triangle/.test(g)) ty = 'G'; else if (/^Hooks?$/.test(g)) ty = 'H'; else if (g === 'Implies' || g === 'implies') ty = 'T'; else if (/^(Circle|o)$/.test(g)) ty = 'O'; else if (g[0] === '|' || g === '>|' || g === '|<' || g === 'Bar') ty = g.length > 1 && g !== 'Bar' ? 'SB' : 'B'; else return null;
      const r = ty === null ? { ...s.defFl } : { t: ty };
      if (d > 1) r.d = d;
      if (g === (debut ? '>' : '<')) r.inv = 1; /* « >- » et « -< » : la pointe regarde le trait */
      if (ty === 'H') r.cote = q.left ? -1 : 1;
      if (/^[Ii]mplies$/.test(g)) r.e = 1.7;
      if (q.open || g === 'o') r.o = 1;
      const e = q.scale ? parseFloat(q.scale) : q.length ? (parseFloat(q.length) * (/mm/.test(q.length) ? 2.845 : /cm/.test(q.length) ? 28.45 : 1)) / 5 : 1;
      if (e !== 1) r.e = e;
      if (q.reversed) r.inv = 1;
      return r;
    };
    const a = t.slice(0, i), b = t.slice(i + 1), A = lis(a, true), B = lis(b, false);
    if ((a.trim() && !A) || (b.trim() && !B)) return null;
    return [A, B];
  }

  /* ---------- coordonnées ---------- */
  /** Renvoie { p: point absolu en cm, q: nœud éventuel }. */
  coord(c, e, env) {
    switch (c.t) {
      case 'xy': {
        const x = compile(c.x), y = compile(c.y), ux = porteUnite(c.x, env), uy = porteUnite(c.y, env), a = x(env), b = y(env);
        if (e.ax && e.ax.nl && !ux && !uy && (c.z === null || c.z === undefined)) { const q = e.ax.nl([a, b]) || [0, 0]; return { p: ap(e.m, [q[0] * e.x[0] + q[1] * e.y[0], q[0] * e.x[1] + q[1] * e.y[1]]) }; }
        let X = (ux ? a : a * e.x[0]) + (uy ? 0 : b * e.y[0]), Y = (ux ? 0 : a * e.x[1]) + (uy ? b : b * e.y[1]);
        if (c.z !== null && c.z !== undefined) { const z = compile(c.z)(env); X += z * e.z[0]; Y += z * e.z[1]; }
        return { p: ap(e.m, [X, Y]) };
      }
      case 'pol': {
        const a = compile(c.a)(env) * DEG, r = compile(c.r)(env), u = porteUnite(c.r, env), r2 = c.r2 ? compile(c.r2)(env) : r, C = r * Math.cos(a), S = r2 * Math.sin(a);
        return { p: ap(e.m, u ? [C, S] : [C * e.x[0] + S * e.y[0], C * e.x[1] + S * e.y[1]]) };
      }
      case 'nom': return this.pointNomme(c.n, e, env);
      case 'calc': return { p: this.calc(c.l, e, env) };
      case 'perp': { const a = this.coord(c.a, e, env).p, b = this.coord(c.b, e, env).p; return { p: c.s === '|-' ? [a[0], b[1]] : [b[0], a[1]] }; }
      case 'opt': { const f = this.applique(c.o, e, env), q = this.coord(c.c, f, env); if (f.m === e.m || !/^(?:nom|calc|perp|inter)/.test(c.c.t)) return q; /* un point nommé suit aussi le décalage : ([xshift=1ex]A.east) */ const P = this.coord(c.c, e, env); if (Math.hypot(P.p[0] - q.p[0], P.p[1] - q.p[1]) > 1e-9) return q; return { p: ap(comp(f.m, inv(e.m)), P.p) }; }
      case 'inter': { const [a, b, q, d] = c.l.map(x => this.coord(x, e, env).p), p = croise(a, b, q, d); if (!p) throw new ErreurTikz('Droites parallèles : pas d’intersection.'); return { p }; }
      case 'bary': { let s = 0, x = 0, y = 0; for (const [n, v] of c.l) { const w = compile(v)(env), p = this.pointNomme(n, e, env).p; s += w; x += w * p[0]; y += w * p[1]; } return { p: [x / s, y / s] }; }
      case 'relaxe': return { p: relaxe(this, c, e, env) };
      default: throw new ErreurTikz('Coordonnée illisible.');
    }
  }
  pointNomme(brut, e, env) {
    let s = brut;
    if (s.includes('\\')) { s = this.subst(s, env); if (/[,:$]/.test(s)) return this.coord(coordonnee(s), e, env); }
    s = s.trim();
    let q = this.lisPoint(s);
    if (q) return { p: q.p, q: q.b ? q : null };
    const i = s.lastIndexOf('.');
    if (i > 0) {
      const n = s.slice(0, i).trim(), a = s.slice(i + 1).trim();
      if (n === 'current bounding box') { const b = this.derniereBoite, u = ANCRES[a] || [0, 0]; return { p: [((b[0] + b[2]) / 2 + (u[0] * (b[2] - b[0])) / 2) / this.k, -((b[1] + b[3]) / 2 - (u[1] * (b[3] - b[1])) / 2) / this.k] }; }
      q = this.lisPoint(n);
      if (q) return { p: this.ancre(q, a, env) };
    }
    throw new ErreurTikz(`Point inconnu : (${s})`);
  }
  calc(l, e, env) {
    /* calc raisonne dans le repère local ; les points nommés y sont ramenés */
    const M = inv(e.m), loc = c => ap(M, this.coord(c, e, env).p);
    let R = [0, 0];
    for (const t of l) {
      let a = loc(t.c);
      for (const m of t.m) {
        const b = loc(m.b);
        if (m.t === 'proj') { const c = loc(m.c), u = [b[0] - a[0], b[1] - a[1]], n = u[0] ** 2 + u[1] ** 2 || 1e-12, k = ((c[0] - a[0]) * u[0] + (c[1] - a[1]) * u[1]) / n; a = [a[0] + k * u[0], a[1] + k * u[1]]; } else {
          let u = [b[0] - a[0], b[1] - a[1]];
          if (m.a !== null) u = lin(rot(compile(m.a)(env)), u);
          let k = compile(m.d)(env);
          if (porteUnite(m.d, env)) k /= Math.hypot(u[0], u[1]) || 1;
          a = [a[0] + k * u[0], a[1] + k * u[1]];
        }
      }
      const k = t.signe * (t.k === null ? 1 : compile(t.k)(env));
      R = [R[0] + k * a[0], R[1] + k * a[1]];
    }
    return ap(e.m, R);
  }
  /* ancres et bords d'un nœud : q.b = { w, h (px), f: forme, pg: polygone (px), rot } */
  ancre(q, a, env) {
    const b = q.b;
    if (!b) return q.p;
    if (/^corner \d+$/.test(a) && b.pg) { const v = b.pg[(+a.slice(7) - 1) % b.pg.length]; return [q.p[0] + v[0] / this.k, q.p[1] + v[1] / this.k]; }
    const u = ANCRES[a];
    if (!u) { const t = (compile(a)(env) + (b.rot || 0)) * DEG; return this.bord(q, [q.p[0] + 99 * Math.cos(t), q.p[1] + 99 * Math.sin(t)]); }
    if (!u[0] && !u[1]) return q.p;
    let v = [(u[0] * b.w) / 2, (u[1] * b.h) / 2];
    if (b.f === 'circle' || b.f === 'ellipse') { const n = Math.hypot(u[0], u[1]); v = [v[0] / n, v[1] / n]; } else if (b.pg) { return this.bord(q, [q.p[0] + u[0] * 99, q.p[1] + u[1] * 99]); }
    if (b.rot) v = lin(rot(b.rot), v);
    return [q.p[0] + v[0] / this.k, q.p[1] + v[1] / this.k];
  }
  bord(q, vers) {
    const b = q.b, k = this.k;
    if (!b) return q.p;
    let d = [(vers[0] - q.p[0]) * k, (vers[1] - q.p[1]) * k];
    if (b.rot) d = lin(rot(-b.rot), d);
    const L = Math.hypot(d[0], d[1]);
    if (!L) return q.p;
    let t;
    const w = b.w / 2 + (b.o || 0), h = b.h / 2 + (b.o || 0);
    if (b.f === 'circle' || b.f === 'ellipse') t = 1 / Math.hypot(d[0] / w, d[1] / h);
    else if (b.pg) { t = Infinity; b.pg.forEach((p, i) => { const r = b.pg[(i + 1) % b.pg.length], x = croiseSeg([0, 0], d, p, r); if (x !== null && x < t) t = x; }); } else t = Math.min(d[0] ? w / Math.abs(d[0]) : Infinity, d[1] ? h / Math.abs(d[1]) : Infinity);
    if (!(t < Infinity)) return q.p;
    let v = [d[0] * t, d[1] * t];
    if (b.rot) v = lin(rot(b.rot), v);
    return [q.p[0] + v[0] / k, q.p[1] + v[1] / k];
  }
  intersections(brut, env) {
    const o = Object.fromEntries(options(brut)), m = /^([\s\S]+?)\s+and\s+([\s\S]+)$/.exec(o.of || '');
    if (!m) throw new ErreurTikz('name intersections attend of=A and B');
    const A = this.lisPoint('§c' + this.subst(m[1], env).trim()), B = this.lisPoint('§c' + this.subst(m[2], env).trim());
    if (!A || !B) throw new ErreurTikz(`Chemin inconnu : ${!A ? m[1] : m[2]}`);
    const R = [];
    A.l.forEach(a => { for (let i = 1; i < a.length; i++) { const p = a[i - 1], q = a[i], x0 = Math.min(p[0], q[0]) - 1e-9, x1 = Math.max(p[0], q[0]) + 1e-9, y0 = Math.min(p[1], q[1]) - 1e-9, y1 = Math.max(p[1], q[1]) + 1e-9; B.l.forEach(b => { for (let j = 1; j < b.length; j++) { const r = b[j - 1], s = b[j]; if ((r[0] < x0 && s[0] < x0) || (r[0] > x1 && s[0] > x1) || (r[1] < y0 && s[1] < y0) || (r[1] > y1 && s[1] > y1)) continue; const z = segments(p, q, r, s); if (z && !R.some(w => dist(w, z) < 1e-3)) R.push(z); } }); } });
    this.compte(A.l.length * B.l.length);
    const noms = o.by ? coupe(nu(o.by), ',').map(x => x.trim().replace(/^\[[^\]]*\]/, '')).filter(x => x && x !== '...') : [], base = o.name || 'intersection';
    R.forEach((p, i) => { this.ecrisPoint(`${base}-${i + 1}`, { p, b: null }); if (noms[i]) this.ecrisPoint(noms[i], { p, b: null }); });
    noms.slice(R.length).forEach(n => this.ecrisPoint(n, undefined));
    if (o.total) this.ecrisVar(env, o.total.replace('\\', '').trim(), R.length);
  }

  /* ---------- chemins ---------- */
  chemin(ops, e, env, cmd, depart = null) {
    const C = new Chemin(this, e, env, cmd, depart);
    const every = env.lire('/every path');
    if (every && cmd !== 'path') C.e = this.applique(every, C.e, env);
    C.execute(ops, env);
    C.enfants();
    C.termine();
    return C;
  }

  /* ---------- tracé ---------- */
  P(p) { return [p[0] * this.k, -p[1] * this.k]; }
  ajoute(t, a, e) { const n = { t, a, e }; this.sortie.g.push(n); return n; }
  etend(x0, y0, x1, y1) { if (isFinite(x0 + y0 + x1 + y1)) this.sortie.b = unionBoite(this.sortie.b, [x0, y0, x1, y1]); }
  etendChemin(S, ep) {
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    const v = p => { if (p[0] < x0) x0 = p[0]; if (p[0] > x1) x1 = p[0]; if (p[1] < y0) y0 = p[1]; if (p[1] > y1) y1 = p[1]; };
    for (const q of S) { v(q.p0); let a = q.p0; for (const z of q.g) { if (z.c1) for (const t of [0.25, 0.5, 0.75]) v(bez(a, z.c1, z.c2, z.p, t)); v(z.p); a = z.p; } }
    const k = this.k, m = ep / 2;
    this.etend(x0 * k - m, -y1 * k - m, x1 * k + m, -y0 * k + m);
  }
  def(cle, fait) { const id = `${this.prefixe}-d${hache(cle)}`; this.sortie.defs.push({ ...fait(id), id }); return `url(#${id})`; }
  motif(nom, c) {
    return this.def(nom + c, id => {
      const L = d => ({ t: 'path', a: { d, stroke: c, 'stroke-width': 0.8, fill: 'none' } }), e = [];
      if (/dots|stars/.test(nom)) e.push({ t: 'circle', a: { cx: 3.5, cy: 3.5, r: 0.9, fill: c } });
      else {
        if (/north east|crosshatch/.test(nom)) e.push(L('M-1 8L8 -1M-1 1L1 -1M6 8L8 6'));
        if (/north west|crosshatch/.test(nom)) e.push(L('M-1 -1L8 8M6 -1L8 1M-1 6L1 8'));
        if (/horizontal|^grid|bricks/.test(nom)) e.push(L('M0 3.5H7'));
        if (/vertical|^grid|bricks/.test(nom)) e.push(L('M3.5 0V7'));
      }
      return { t: 'pattern', a: { id, width: 7, height: 7, patternUnits: 'userSpaceOnUse' }, e };
    });
  }
  degrade(s) {
    const blanc = this.pal.couleur('white');
    return this.def(['g', s.g1, s.gm, s.g2, s.gd, s.ga].join('|'), id => {
      const st = [[0, s.g1 || blanc], ...(s.gm ? [[s.gd === 'b!' ? 0.35 : 0.5, s.gm]] : []), [1, s.g2 || blanc]].map(([o, c]) => ({ t: 'stop', a: { offset: o, 'stop-color': c } }));
      if (s.gd === 'i' || s.gd === 'b!') return { t: 'radialGradient', a: s.gd === 'i' ? { id, cx: 0.5, cy: 0.5, r: 0.7 } : { id, cx: 0.36, cy: 0.32, r: 0.72 }, e: st };
      const h = s.gd === 'l';
      return { t: 'linearGradient', a: { id, x1: 0, y1: 0, x2: h ? 1 : 0, y2: h ? 0 : 1, ...(s.ga ? { gradientTransform: `rotate(${-s.ga} .5 .5)` } : {}) }, e: st };
    });
  }
  remplissage(s) { return s.g2 ? this.degrade(s) : s.motif ? this.motif(s.motif, s.mcol || (s.trait && s.trait !== 'none' ? s.trait : s.col)) : s.fond; }
  tirets(s) { return s.tir ? s.tir.map(v => f2(Math.max(v, 0.05) * this.px)).join(' ') : null; }

  /* ---------- gestes d'animation ---------- */
  /** État d'un geste : opacité, échelle, décalage (px) ; `de` est la place finale de l'objet, en cm. */
  geste(an, de) {
    let op = 1, z = 1, x = 0, y = 0, r = 0;
    if (an.pousse !== undefined) { const u = Math.max(0, an.pousse); z *= u; op *= borne01(4 * u); }
    if (an.monte !== undefined) { const u = borne01(an.monte); y += (1 - u) * this.police * 0.7; op *= u; }
    if (an.pulse !== undefined) z *= 1 + 0.12 * allerRetour(an.pulse);
    if (an.vient) { const u = an.vient.u, A = this.P(an.vient.p), B = this.P(de); x += (A[0] - B[0]) * (1 - u); y += (A[1] - B[1]) * (1 - u); op *= borne01(5 * u); }
    if (an.suit) { x += an.suit.d[0] * this.k; y -= an.suit.d[1] * this.k; }
    if (an.secoue !== undefined) { const u = borne01(an.secoue); r = 7 * Math.sin(6 * Math.PI * u) * Math.sin(Math.PI * u); }
    return { op, z, x, y, r };
  }
  /** Exécute `dessin` et place ce qu'il ajoute dans un groupe agrandi autour de c et décalé. */
  deplace(q, c, dessin) {
    const r = this.isole(dessin), s = this.sortie, b = r.b || [0, 0, 0, 0], o = c || [(b[0] + b[2]) / 2, (b[1] + b[3]) / 2];
    if (r.g.length) s.g.push({ t: 'g', a: { transform: q.z === 1 && !q.x && !q.y && !q.r ? null : `translate(${f2(o[0] + q.x)} ${f2(o[1] + q.y)})${q.r ? ` rotate(${f2(q.r)})` : ''} scale(${+q.z.toFixed(4)}) translate(${f2(-o[0])} ${f2(-o[1])})` }, e: r.g });
    s.defs.push(...r.defs); s.et.push(...r.et); s.b = unionBoite(s.b, r.b); if (r.cadre) s.cadre = r.cadre;
  }
  trace(S, e, cmd) {
    const an = e.s.an; if (!an) { this.traceNet(S, e, cmd); return; }
    S = S.filter(q => q.g.length); if (!S.length) return;
    this.etendChemin(S, 0); /* le cadre est celui de la figure achevée */
    if (an.def) { const f = an.def.u === 1 ? null : this.deforme(S, { ...an.def, u: 1 }); S = this.deforme(S, an.def); this.etendChemin(f || S, 0); }
    if (an.dev && an.dev.S) S = this.metamorphose(S, an.dev);
    if (an.suit) this.etendSuit(an.suit, () => this.etendChemin(S, 0));
    const q = this.geste(an, S[0].p0), s = { ...e.s, an: null };
    if (q.op < 1) { s.op *= q.op; if (s.of != null) s.of *= q.op; if (s.od != null) s.od *= q.op; }
    if (q.op <= 0 || q.z <= 0) return;
    const f = { ...e, s }, tr = an.tr || (an.ecris !== undefined ? [0, an.ecris] : null), dessin = () => (tr && !(tr[0] <= 0 && tr[1] >= 1) ? this.traceEnCours(S, f, cmd, tr[0], tr[1]) : this.traceNet(S, f, cmd));
    if (q.z !== 1 || q.x || q.y || q.r) this.deplace(q, null, dessin); else dessin();
    if (an.flash > 0 && an.flash < 1) { const b = this.isole(() => this.etendChemin(S, 0)).b; this.eclat([(b[0] + b[2]) / 2 + q.x, (b[1] + b[3]) / 2 + q.y], (b[2] - b[0]) / 2, (b[3] - b[1]) / 2, an.flash, s); }
  }
  /** Image des sous-chemins par (x, y) ↦ (X, Y), au degré u : 0 rien, 1 toute la transformation. */
  deforme(S, d) {
    const { u, B, I, env: w } = d; if (!u) return S;
    const T = p => { const q = ap(I, p); w.v.x = q[0]; w.v.y = q[1]; const a = d.X(w), b = d.Y(w), z = isFinite(a + b) ? ap(B, [q[0] + (a - q[0]) * u, q[1] + (b - q[1]) * u]) : null; return z && Math.abs(z[0]) < 1e4 && Math.abs(z[1]) < 1e4 ? z : null; }, R = [];
    for (const L of this.aplatit(S, 12)) { /* un segment droit peut se courber : on le découpe */
      const P = [L[0]]; for (let i = 1; i < L.length; i++) { const n = Math.max(1, Math.min(48, Math.ceil(dist(L[i - 1], L[i]) / 0.2))); for (let j = 1; j <= n; j++) P.push(mel(L[i - 1], L[i], j / n)); }
      this.compte(P.length); let q = null; const f = dist(P[0], P.at(-1)) < 1e-9; let entier = true;
      for (const p of P) { const z = T(p); if (!z) { q = null; entier = false; continue; } if (!q) R.push((q = { p0: z, g: [] })); else q.g.push({ p: z }); }
      if (f && entier && q) q.ferme = 1;
    }
    return R.filter(q => q.g.length);
  }
  metamorphose(S, d) {
    this.etendChemin(d.S, 0); if (d.u <= 0) return S; if (d.u >= 1) return d.S;
    const A = this.aplatit(S), B = this.aplatit(d.S), fin = L => { const m = L.reduce((s, p) => [s[0] + p[0] / L.length, s[1] + p[1] / L.length], [0, 0]); return [m, m]; };
    return Array.from({ length: Math.max(A.length, B.length) }, (_, i) => metamorphose(A[i] || fin(B[i]), B[i] || fin(A[i]), d.u)).filter(q => q.g.length);
  }
  /* Le cadre contient l'objet à tous les points de sa route. */
  etendSuit(s, f) { const b = this.isole(f).b, k = this.k; if (b) this.etend(b[0] + s.b[0] * k, b[1] - s.b[3] * k, b[2] + s.b[2] * k, b[3] - s.b[1] * k); }
  /** Des rayons partent autour d'un objet, puis s'éteignent. */
  eclat(c, w, h, u, s) {
    const m = 5 * this.px, a = lisse01(borne01(u * 1.4)), b = lisse01(borne01(u * 1.4 - 0.4)), l = 11 * this.px; let d = '';
    for (let i = 0; i < 12; i++) { const t = (i * Math.PI) / 6, x = Math.cos(t), y = Math.sin(t), r = q => [c[0] + x * (w + m + l * q), c[1] + y * (h + m + l * q)]; d += `M${a2(r(b))}L${a2(r(a))}`; }
    this.ajoute('path', { d, fill: 'none', stroke: s.col, 'stroke-width': f2(1.2 * this.px), 'stroke-linecap': 'round' });
  }
  /** Le trait avance, sa pointe au bout ; la surface se colore quand le contour est bien engagé. */
  traceEnCours(S, e, cmd, a, b) {
    const s = e.s, n = e.n || {}, plein = /^(?:fill|filldraw|shade|shadedraw)$/.test(cmd) || (s.fond && s.fond !== 'none') || s.motif || s.g2, trait = /^(?:draw|filldraw|shadedraw)$/.test(cmd) || (s.trait && s.trait !== 'none');
    if (plein) { const m = trait ? borne01((b - 0.4) / 0.6) : borne01(b); if (m > 0) this.traceNet(S, { ...e, n: {}, s: { ...s, trait: 'none', fl: null, op: s.op * m, of: s.of != null ? s.of * m : s.of } }, /^shade/.test(cmd) ? 'shade' : cmd === 'filldraw' ? 'fill' : cmd); }
    if (!trait) return;
    let m = n;
    if (n.deco && n.decorer && n.deco.type) { S = this.decore(S, n.deco, e, s.trait); m = { ...n, deco: { ...n.deco, type: null } }; }
    const r = portion(S, a, b); if (!r.S.length) return;
    const g = { ...s, trait: s.trait && s.trait !== 'none' ? s.trait : s.col, fond: null, motif: null, g2: null };
    if (s.fl && r.L > 0) { /* une pointe plus longue que le trait déjà tracé grandit avec lui */
      const w = s.ep * this.px * 1.05, l = r.L * this.k; g.fl = s.fl.map(t => { const q = t ? Math.min(1, l / (1.5 * longueurTete(t, w) || 1)) : 1; return q < 1 ? { ...t, e: (t.e || 1) * q } : t; });
    }
    this.traceNet(r.S, { ...e, n: m, s: g }, 'draw');
  }

  /** Trace des sous-chemins (en cm) avec le style de l'état e. */
  traceNet(S, e, cmd) {
    S = S.filter(q => q.g.length);
    if (!S.length) return;
    const s = e.s, n = e.n || {};
    let trait = s.trait, fond = s.fond;
    if (cmd === 'draw' || cmd === 'filldraw' || cmd === 'shadedraw') trait = trait || s.col;
    if (cmd === 'fill' || cmd === 'filldraw') fond = fond || s.col;
    if (trait === 'none') trait = null;
    const plein = cmd === 'shade' || cmd === 'shadedraw' || s.g2 ? this.degrade(s.g2 ? s : { ...s, g1: this.pal.couleur('gray'), g2: this.pal.couleur('white'), gd: 't' }) : s.motif ? this.motif(s.motif, s.mcol || trait || s.col) : fond;
    const w = s.ep * this.px * 1.05;
    if (n.pre) for (const p of n.pre) this.trace(S, this.applique(p, { ...e, n: {}, s: { ...s, trait: null, fond: null, fl: null } }, this.envC), 'path');
    if (n.cadre) { const b = this.sortie.b; this.sortie.b = null; this.etendChemin(S, 0); this.sortie.cadre = this.sortie.b; this.sortie.b = unionBoite(b, this.sortie.cadre); }
    if (n.deco && n.decorer && n.deco.type) S = this.decore(S, n.deco, e, trait);
    if (!S.length) return;
    this.etendChemin(S, trait ? w : 0);
    if (plein && plein !== 'none') {
      if (s.motif && s.fond) this.ajoute('path', { d: this.d(S, s), fill: s.fond, 'fill-opacity': s.of ?? s.op });
      this.ajoute('path', { d: this.d(S, s), fill: plein, 'fill-opacity': s.of ?? s.op, 'fill-rule': s.er ? 'evenodd' : null });
    }
    if (trait) {
      const op = s.od ?? s.op, der = S[S.length - 1], pr = S[0];
      let rac = null;
      const tetes = [];
      if (!der.ferme && (s.fl || s.sg || s.sd)) {
        const G = der.g[der.g.length - 1], F = pr.g[0];
        const u = (a, b) => { const A = this.P(a), B = this.P(b), L = Math.hypot(B[0] - A[0], B[1] - A[1]) || 1; return [(B[0] - A[0]) / L, (B[1] - A[1]) / L]; };
        const avant = G.c2 && dist(G.c2, G.p) > 1e-6 ? G.c2 : G.c1 && dist(G.c1, G.p) > 1e-6 ? G.c1 : der.g.length > 1 ? der.g[der.g.length - 2].p : der.p0;
        const apres = F.c1 && dist(F.c1, pr.p0) > 1e-6 ? F.c1 : F.c2 && dist(F.c2, pr.p0) > 1e-6 ? F.c2 : F.p;
        const fin = u(avant, G.p), deb = u(apres, pr.p0), [fa, fb] = s.fl || [];
        rac = [s.sg, s.sd];
        const lt = f => (f ? longueurTete(f, w) : 0);
        if (fb) { const q = this.P(G.p); tetes.push([[q[0] - fin[0] * s.sd, q[1] - fin[1] * s.sd], fin, fb]); rac[1] += lt(fb); }
        if (fa) { const q = this.P(pr.p0); tetes.push([[q[0] - deb[0] * s.sg, q[1] - deb[1] * s.sg], deb, fa]); rac[0] += lt(fa); }
        rac.push(deb, fin);
      }
      const rond = s.tir && s.tir[0] === 0, a = { d: this.d(S, s, rac), fill: 'none', stroke: trait, 'stroke-width': f2(rond ? w * 1.5 : w), 'stroke-dasharray': this.tirets(s), 'stroke-linecap': rond ? 'round' : s.cap, 'stroke-linejoin': s.join || (s.rc ? 'round' : 'miter'), opacity: op < 1 ? op : null };
      if (s.dbl) { const d = s.dbl.d * this.px; this.ajoute('path', { ...a, 'stroke-width': f2(2 * w + d) }); this.ajoute('path', { ...a, stroke: s.dbl.c, 'stroke-width': f2(d) }); } else this.ajoute('path', a);
      for (const [p, d, f] of tetes) this.tete(p, d, f, w, trait, op);
    }
    if (n.post) for (const p of n.post) {
      const f = this.applique(p, { ...e, n: {}, s: { ...s, trait: null, fond: null, motif: null, g2: null, fl: null } }, this.envC);
      if (f.n.deco && (f.n.deco.type === 'markings' || f.n.deco.marques)) this.marques(S, f.n.deco, { ...e, n: {} }); else this.trace(S, f, 'path');
    }
    if (n.deco && n.decorer && n.deco.marques) this.marques(S, n.deco, { ...e, n: {} });
  }
  /** Données SVG d'un ensemble de sous-chemins. rac = [recul début, recul fin, dir. début, dir. fin] */
  d(S, s, rac) {
    let d = '';
    const der = S.length - 1;
    for (let i = 0; i <= der; i++) {
      const q = S[i], G = q.g;
      let p0 = this.P(q.p0), pf = null;
      if (rac) {
        if (i === 0 && rac[0]) p0 = [p0[0] - rac[2][0] * rac[0], p0[1] - rac[2][1] * rac[0]];
        if (i === der && rac[1]) { const z = this.P(G[G.length - 1].p); pf = [z[0] - rac[3][0] * rac[1], z[1] - rac[3][1] * rac[1]]; }
      }
      if (s.rc && G.length > 1 && G.every(z => !z.c1)) { d += this.arrondi(q, s.rc, p0, pf); continue; }
      d += 'M' + a2(p0);
      for (let j = 0; j < G.length; j++) {
        const z = G[j], p = pf && j === G.length - 1 ? pf : this.P(z.p);
        d += z.c1 ? `C${a2(this.P(z.c1))} ${a2(this.P(z.c2))} ${a2(p)}` : 'L' + a2(p);
      }
      if (q.ferme) d += 'Z';
    }
    return d;
  }
  arrondi(q, rc, p0, pf) {
    const V = [p0, ...q.g.map(z => this.P(z.p))];
    if (pf) V[V.length - 1] = pf;
    if (q.ferme && Math.hypot(V[0][0] - V[V.length - 1][0], V[0][1] - V[V.length - 1][1]) < 0.02) V.pop();
    const n = V.length;
    let d = '';
    for (let k = 0; k < n; k++) {
      const a = V[(k - 1 + n) % n], b = V[k], c = V[(k + 1) % n];
      if (!q.ferme && (k === 0 || k === n - 1)) { d += (k ? 'L' : 'M') + a2(b); continue; }
      const la = Math.hypot(a[0] - b[0], a[1] - b[1]) || 1, lc = Math.hypot(c[0] - b[0], c[1] - b[1]) || 1, r = Math.min(rc, la / 2, lc / 2);
      d += (d ? 'L' : 'M') + a2([b[0] + ((a[0] - b[0]) / la) * r, b[1] + ((a[1] - b[1]) / la) * r]) + 'Q' + a2(b) + ' ' + a2([b[0] + ((c[0] - b[0]) / lc) * r, b[1] + ((c[1] - b[1]) / lc) * r]);
    }
    return d + (q.ferme ? 'Z' : '');
  }
  tete(p, u, f, w, c, op) {
    const e = tailleTete(w) * (f.e || 1), [x, y] = p, o = f.inv ? -1 : 1, z = f.inv ? 10 : 0;
    const a = (l, h) => a2([x - u[0] * (l * o + z) * e - u[1] * h * e, y - u[1] * (l * o + z) * e + u[0] * h * e]), q = op < 1 ? op : null, D = f.d || 1;
    for (let i = 0; i < D; i++) {
      const g = i * 7.5;
      if (f.t === 'B' || f.t === 'SB') this.ajoute('path', { d: `M${a(0, 5)}L${a(0, -5)}`, stroke: c, 'stroke-width': f2(w), fill: 'none', opacity: q });
      if (f.t === 'B') continue;
      if (f.t === 'O') { const r = 3 * e; this.ajoute('circle', { cx: f2(x - u[0] * r), cy: f2(y - u[1] * r), r: f2(r), fill: f.o ? 'none' : c, stroke: c, 'stroke-width': f2(w), opacity: q }); continue; }
      if (f.t === 'H') { const h = 5.6 * (f.cote || 1); this.ajoute('path', { d: `M${a(0, 0)}C${a(-5.6, 0)} ${a(-5.6, h)} ${a(0, h)}`, fill: 'none', stroke: c, 'stroke-width': f2(w), 'stroke-linecap': 'round', opacity: q }); continue; }
      if (f.t === 'T') { this.ajoute('path', { d: `M${a(g + 5, 5)}C${a(g + 3.4, 1.8)} ${a(g + 1.6, 0.5)} ${a(g, 0)}C${a(g + 1.6, -0.5)} ${a(g + 3.4, -1.8)} ${a(g + 5, -5)}`, fill: 'none', stroke: c, 'stroke-width': f2(Math.max(w, 1)), 'stroke-linecap': 'round', opacity: q }); continue; }
      const d = f.t === 'L' ? `M${a(g, 0)}C${a(g + 4, 1)} ${a(g + 8, 2.4)} ${a(g + 11, 4)}L${a(g + 11, -4)}C${a(g + 8, -2.4)} ${a(g + 4, -1)} ${a(g, 0)}Z` : f.t === 'G' ? `M${a(g, 0)}L${a(g + 9, 4.5)}L${a(g + 9, -4.5)}Z` : `M${a(g, 0)}L${a(g + 10.5, 4)}L${a(g + 7.6, 0)}L${a(g + 10.5, -4)}Z`;
      this.ajoute('path', { d, fill: f.o ? this.pal.couleur('white') : c, stroke: f.o ? c : null, 'stroke-width': f.o ? f2(w) : null, opacity: q });
    }
  }

  /* ---------- le long d'un chemin ---------- */
  /** Polyligne en cm, avec les longueurs cumulées. */
  aplatit(S, pas = 24) {
    return S.filter(q => q.g.length).map(q => {
      const L = [q.p0]; let a = q.p0;
      for (const z of q.g) { if (z.c1) for (let i = 1; i <= pas; i++) L.push(bez(a, z.c1, z.c2, z.p, i / pas)); else L.push(z.p); a = z.p; }
      if (q.ferme && dist(a, q.p0) > 1e-9) L.push(q.p0);
      return L;
    });
  }
  decore(S, o, e, trait) {
    const env = this.envC, k = this.k, pt = x => this.lpx(x, env) / k, am = o.amplitude ? pt(o.amplitude) : (2.5 * this.px) / k, seg = o['segment length'] ? pt(o['segment length']) : (10 * this.px) / k, lev = o.raise ? pt(o.raise) : 0, av = o['pre length'] ? pt(o['pre length']) : 0, apr = o['post length'] ? pt(o['post length']) : 0, sens = o.mirror ? -1 : 1, R = [];
    if (/brace/.test(o.type)) {
      for (const q of S) { const b = q.g[q.g.length - 1].p; this.accolade(q.p0, b, (o.amplitude ? am : (5 * this.px) / k) * sens, lev * sens, R); }
      return R;
    }
    if (o.type === 'markings') return S;
    if (o.type === 'texte') { this.leLong(S, o, e, lev); return []; }
    for (const L of this.aplatit(S)) {
      const M = metre(L), T = M.total, N = Math.max(1, Math.round((T - av - apr) / seg)), P = (t, h) => { const { p, u } = M.en(t); return [p[0] - u[1] * h * sens, p[1] + u[0] * h * sens]; };
      const pts = [], fin = T - apr, l = (fin - av) / N;
      this.compte(N * 12);
      if (o.type === 'zigzag') { pts.push(P(0, 0), P(av, 0)); for (let i = 0; i < N; i++) pts.push(P(av + (i + 0.25) * l, am), P(av + (i + 0.75) * l, -am)); pts.push(P(fin, 0), P(T, 0)); } else if (o.type === 'saw') { pts.push(P(0, 0), P(av, 0)); for (let i = 0; i < N; i++) pts.push(P(av + (i + 1) * l, am), P(av + (i + 1) * l, 0)); pts.push(P(T, 0)); } else if (o.type === 'snake') { pts.push(P(0, 0)); for (let i = 0; i <= N * 12; i++) pts.push(P(av + (i / 12) * l, am * Math.sin((i / 12) * 2 * Math.PI))); pts.push(P(T, 0)); } else if (o.type === 'coil') { const asp = o.aspect ? this.num(o.aspect, env) : 0.5; pts.push(P(0, 0)); const D = am * asp; for (let i = 0; i <= N * 20; i++) { const t = i / 20, c = av + D + ((fin - av - 2 * D) * i) / (N * 20); pts.push(P(c - D * Math.cos(t * 2 * Math.PI), am * Math.sin(t * 2 * Math.PI))); } pts.push(P(T, 0)); } else if (o.type === 'bumps') { for (let i = 0; i <= N * 12; i++) pts.push(P(av + (i / 12) * l, am * Math.abs(Math.sin((i / 12) * Math.PI)))); } else if (o.type === 'random steps') { pts.push(P(0, 0)); for (let i = 1; i < N; i++) { const q = P(av + i * l, 0); pts.push([q[0] + (2 * this.alea() - 1) * am, q[1] + (2 * this.alea() - 1) * am]); } pts.push(P(T, 0)); } else if (o.type === 'ticks') { for (let i = 0; i <= N; i++) R.push({ p0: P(i * l, -am), g: [{ p: P(i * l, am) }] }); continue; } else if (o.type === 'border') { const a = (o.angle ? this.num(o.angle, env) : 45) * DEG; for (let i = 0; i <= N; i++) R.push({ p0: P(i * l, 0), g: [{ p: P(i * l + am * Math.cos(a), am * Math.sin(a)) }] }); continue; } else if (o.type === 'lineto' || o.type === 'curveto') { L.forEach((_, i) => pts.push(P(M.c[i], lev))); } else { this.ignores.add('decoration=' + o.type); R.push(...S); return R; }
      if (lev && o.type !== 'lineto') for (let i = 0; i < pts.length; i++) { const { u } = M.en(Math.min(T, (i / (pts.length - 1)) * T)); pts[i] = [pts[i][0] - u[1] * lev, pts[i][1] + u[0] * lev]; }
      R.push({ p0: pts[0], g: pts.slice(1).map(p => ({ p })) });
    }
    return R;
  }
  /** Texte posé lettre à lettre le long du chemin. */
  leLong(S, o, e, lev) {
    const env = this.envC, L = this.aplatit(S)[0]; if (!L) return; const M = metre(L), T = this.texte(nu(o.text || ''), env).replace(/\|[^|]*\|/g, '').replace(/~/g, ' '), al = /center|right/.exec(String(o['text align'] || '')), fmt = { taille: this.police };
    const J = T.match(/\$[^$]*\$|\\[A-Za-z]+|[\s\S]/g) || [], W = J.map(c => (c === ' ' ? this.police * 0.28 : this.mesure(c, fmt).w) / this.k), tot = W.reduce((a, b) => a + b, 0); let t = !al ? 0 : al[0] === 'center' ? (M.total - tot) / 2 : M.total - tot;
    J.forEach((c, i) => { const m = t + W[i] / 2; t += W[i]; if (c === ' ' || m < 0 || m > M.total) return; const { p, u } = M.en(m), h = lev + (this.police * 0.42) / this.k; this.noeud({ tx: c, p: [p[0] - u[1] * h, p[1] + u[0] * h], f: this.etatNoeud({ ...e, n: {} }, `inner sep=0pt,rotate=${f2(Math.atan2(u[1], u[0]) / DEG)}`, env) }, env); });
  }
  accolade(a, b, am, lev, R) {
    const L = dist(a, b) || 1, u = [(b[0] - a[0]) / L, (b[1] - a[1]) / L], n = [-u[1], u[0]], r = Math.min(Math.abs(am), L / 4), h = am / 2, P = (t, y) => [a[0] + u[0] * t + n[0] * (y + lev), a[1] + u[1] * t + n[1] * (y + lev)], c = (x, y, z) => ({ c1: x, c2: y, p: z });
    R.push({ p0: P(0, 0), g: [c(P(0, h), P(r * 0.4, h), P(r, h)), { p: P(L / 2 - r, h) }, c(P(L / 2 - r * 0.4, h), P(L / 2, h), P(L / 2, am)), c(P(L / 2, h), P(L / 2 + r * 0.4, h), P(L / 2 + r, h)), { p: P(L - r, h) }, c(P(L - r * 0.4, h), P(L, h), P(L, 0))] });
  }
  marques(S, o, e) {
    const env = this.envC;
    for (const L of this.aplatit(S)) {
      const M = metre(L);
      for (const brut of o.marques || []) {
        const m = /^(?:at position\s+([\s\S]+?)|between positions\s+([\s\S]+?)\s+and\s+([\s\S]+?)\s+step\s+([\s\S]+?))\s+with\s*\{([\s\S]*)\}$/.exec(brut.trim());
        if (!m) { this.ignores.add('mark'); continue; }
        const v = x => { const y = compile(nu(x))(env); return porteUnite(x, env) ? (y < 0 ? M.total + y : y) : y * M.total; }, T = [];
        if (m[1]) T.push(v(m[1])); else { const a = v(m[2]), b = v(m[3]), p = v(m[4]); for (let t = a; p > 0 && t <= b + 1e-9 && T.length < 2000; t += p) T.push(t); }
        for (const t of T) {
          this.compte();
          const { p, u } = M.en(t), an = Math.atan2(u[1], u[0]) / DEG, code = m[5].trim(), fl = /^\\arrow(?:reversed)?\s*(?:\[([^\]]*)\])?\s*\{([\s\S]*)\}\s*;?$/.exec(code), inverse = /^\\arrowreversed/.test(code);
          if (fl) {
            const f = this.applique(fl[1] || '', e, env), q = this.fleches('-' + (fl[2].includes('[') ? `{${fl[2]}}` : fl[2]), f.s), w = f.s.ep * this.px, d = inverse ? [-u[0], u[1]] : [u[0], -u[1]], z = this.P(p), a = 5 * tailleTete(w);
            const c = f.s.trait && f.s.trait !== 'none' ? f.s.trait : f.s.col;
            if (q && q[1]) this.tete([z[0] + d[0] * a, z[1] + d[1] * a], d, q[1], w, c, f.s.op);
          } else this.bloc(programme(code), { ...e, n: {}, m: comp(tr(p[0], p[1]), rot(an)), x: [1, 0], y: [0, 1], s: { ...e.s, fl: null } }, env.enfant());
        }
      }
    }
  }

  /* ---------- nœuds ---------- */
  /** Pose un nœud déjà mis en style. N : { nom, tx, p, f (état), inc } */
  noeud(N, env) {
    const f = N.f, s = f.s, n = f.n, k = this.k, u1 = this.px;
    let ch = null;
    if (n.chaine) { /* start chain, on chain, join */
      const z = env.lire('§chaine') || { nom: 'chain', dir: 'right', n: 0, av: null }; ch = { ...z, n: z.n + 1 };
      if (z.av && !n.de) { const d = n.chaine === true ? z.dir : n.chaine; n.de = z.av; n.pos = possede(POSITIONS, d) ? d : 'right'; n.dist = f.nd ?? k; n.dist2 = null; n.anc = null; }
      const nom = N.nom || n.nom || `${z.nom}-${ch.n}`; N = { ...N, nom }; ch.av = nom;
    }
    let parts = null; if (n.parts && N.tx) parts = N.tx.split(/\\nodepart\s*(?:\[[^\]]*\])?\s*\{[^{}]*\}/).map(z => z.trim());
    let p = N.p, tx = N.tx, forme = n.forme || (s.trait && s.trait !== 'none' ? 'rectangle' : s.fond || s.motif || s.g2 ? 'rectangle' : null);
    if (forme === 'coordinate' || N.coord) { this.nomme(N, n, { p, b: null }); return; }
    if (n.dec) p = [p[0] + n.dec[0], p[1] + n.dec[1]];
    const sx = n.sx ?? 3.333 * u1, sy = n.sy ?? (tx ? 2.6 : 3.333) * u1;
    let w = 0, h = 0, fmt = null, rotation = (N.inc ?? 0) + (n.rot || 0), ech = n.ech || 1;
    if (f.forme) { ech *= Math.sqrt(Math.abs(f.m[0] * f.m[3] - f.m[1] * f.m[2])); rotation += Math.atan2(f.m[1], f.m[0]) / DEG; }
    if (tx) {
      const t = f.police || '', g = /\\(tiny|scriptsize|footnotesize|small|normalsize|large|Large|LARGE|huge|Huge)\b/.exec(t);
      fmt = { taille: f2(this.police * (g ? POLICES[g[1]] : 1) * ech), gras: /bfseries/.test(t), ital: /itshape/.test(t), sans: /sffamily/.test(t), largeur: n.tw ? n.tw * ech : null, align: n.al || (n.tw ? 'left' : null) };
      if (parts) { /* rectangle split, circle split : une boîte par partie */
        parts = parts.map(t => ({ tx: t, ...(t ? this.mesure(t, fmt) : { w: 0, h: this.police }) })); const H = n.parts.h, W = Math.max(...parts.map(q => q.w)), T = Math.max(...parts.map(q => q.h));
        parts.forEach(q => { q.cw = H ? q.w + 2 * sx : W + 2 * sx; q.ch = H ? T + 2 * sy : q.h + 2 * sy; });
        w = (H ? parts.reduce((a, q) => a + q.cw, 0) : W + 2 * sx) - 2 * sx; h = (H ? T + 2 * sy : parts.reduce((a, q) => a + q.ch, 0)) - 2 * sy;
      } else { const q = this.mesure(tx, fmt); w = q.w; h = q.h; }
    }
    let bw = Math.max(w + 2 * sx * ech, (n.minw || 0) * ech), bh = Math.max(h + 2 * sy * ech, (n.minh || 0) * ech), pg = null;
    if (n.fit) { let b = null; const re = /\(([^()]*(?:\([^()]*\)[^()]*)*)\)/g; let m; while ((m = re.exec(n.fit))) { const q = this.coord(coordonnee(m[1]), f, env), z = this.P(q.p), d = q.q ? [q.q.b.w / 2, q.q.b.h / 2] : [0, 0]; b = unionBoite(b, [z[0] - d[0], z[1] - d[1], z[0] + d[0], z[1] + d[1]]); } if (b) { p = [(b[0] + b[2]) / 2 / k, -(b[1] + b[3]) / 2 / k]; bw = b[2] - b[0] + 2 * sx; bh = b[3] - b[1] + 2 * sy; n.pos = n.anc = null; } }
    if (forme === 'circle') {
      if (n.par) { const q = this.coord(coordonnee(n.par.trim().replace(/^\(|\)$/g, '')), f, env).p; bw = bh = 2 * dist(p, q) * k; } else if (n.fit) bw = bh = Math.hypot(bw, bh); else bw = bh = Math.max(Math.hypot(w + 2 * sx * ech, (tx ? h * 0.72 : 0) + 2 * sy * ech), Math.max(n.minw || 0, n.minh || 0) * ech);
    } else if (forme === 'ellipse') { bw = Math.max(w * 1.41 + 2 * sx, n.minw || 0); bh = Math.max(h * 1.3 + 2 * sy, n.minh || 0); } else if (forme === 'diamond') { bw = Math.max((w + h) * 1.05 + 2 * sx, n.minw || 0); bh = Math.max(w * 0.55 + h + 2 * sy, n.minh || 0); if (n.minw && n.minw === n.minh) bw = bh = Math.max(bw, bh); pg = [[0, bh / 2], [-bw / 2, 0], [0, -bh / 2], [bw / 2, 0]]; } else if (forme === 'regular polygon' || forme === 'star' || forme === 'isosceles triangle') {
      const c = forme === 'isosceles triangle' ? 3 : Math.max(3, Math.round(n.cotes || 5)), R = Math.max(Math.hypot(w, h) / 2 + sx * 1.3, (n.minw || 0) / 2 / (forme === 'star' ? 1 : 1)), a0 = c % 2 ? 90 : 90 + 180 / c; pg = [];
      for (let i = 0; i < c; i++) { const a = (a0 + (i * 360) / c) * DEG; pg.push([R * Math.cos(a), R * Math.sin(a)]); if (forme === 'star') { const b = a + (180 / c) * DEG; pg.push([R * 0.45 * Math.cos(b), R * 0.45 * Math.sin(b)]); } }
      bw = bh = 2 * R;
    } else if (forme === 'trapezium') { bw += bh * 0.7; pg = [[bw / 2 - bh * 0.35, bh / 2], [-bw / 2 + bh * 0.35, bh / 2], [-bw / 2, -bh / 2], [bw / 2, -bh / 2]]; }
    /* placement : le point d'ancrage du nœud vient en p */
    let c = this.P(p), dx = 0, dy = 0;
    if (n.de) {
      const q = this.pointNomme(n.de, f, env), u = POSITIONS[n.pos], d1 = n.dist, d2 = n.dist2 ?? d1, b = q.q ? q.q.b : { w: 0, h: 0 };
      const o = this.P(q.p); c = [o[0] + u[0] * ((b.w + bw) / 2 + (u[1] && u[0] ? d2 : d1)), o[1] - u[1] * ((b.h + bh) / 2 + d1)];
    } else {
      if (n.pos) { const u = POSITIONS[n.pos], d = (n.dist || 0) * (u[0] && u[1] ? 0.7071 : 1); dx = u[0] * (bw / 2 + d); dy = u[1] * (bh / 2 + d); if (u[0] && u[1] && (forme === 'circle' || forme === 'ellipse')) { dx *= 0.7071; dy *= 0.7071; } } else if (n.anc) { const q = { p: [0, 0], b: { w: bw, h: bh, f: forme, pg } }, a = this.ancre(q, n.anc, env); dx = -a[0] * k; dy = -a[1] * k; } else if (n.vers) { const u = n.vers, t = Math.abs(u[0]) * bw / 2 + Math.abs(u[1]) * bh / 2; dx = u[0] * t; dy = u[1] * t; }
      const d = rotation ? lin(rot(rotation), [dx, dy]) : [dx, dy];
      c = [c[0] + d[0], c[1] - d[1]];
    }
    /* un nœud animé garde sa place pour le reste de la figure : seul son dessin bouge */
    const an = s.an; if (an && an.def) { const z = this.deforme([{ p0: [c[0] / k, -c[1] / k], g: [{ p: [c[0] / k + 1e-3, -c[1] / k] }] }], an.def)[0]; if (z) c = this.P(z.p0); }
    const q = an ? this.geste(an, [c[0] / k, -c[1] / k]) : null, mo = q ? q.op * (an.tr ? borne01((an.tr[1] - 0.6) / 0.4) : 1) * (an.ecris !== undefined ? borne01(an.ecris * 3) : 1) : 1;
    const o = (s.of ?? s.op) * mo, od = (s.od ?? s.op) * mo;
    if (mo > 0 && forme && ((s.trait && s.trait !== 'none') || s.fond || s.motif || s.g2)) {
      const tour = rotation ? `rotate(${f2(-rotation)} ${a2(c)})` : null, ew = s.ep * u1 * 1.05;
      const a = { fill: this.remplissage(s) || 'none', 'fill-opacity': o < 1 ? o : null, stroke: s.trait && s.trait !== 'none' ? s.trait : null, 'stroke-width': f2(ew), 'stroke-dasharray': this.tirets(s), 'stroke-opacity': od < 1 ? od : null, transform: tour };
      const forme1 = q => (forme === 'circle' ? this.ajoute('circle', { cx: f2(c[0]), cy: f2(c[1]), r: f2(bw / 2), ...q }) : forme === 'ellipse' ? this.ajoute('ellipse', { cx: f2(c[0]), cy: f2(c[1]), rx: f2(bw / 2), ry: f2(bh / 2), ...q }) : forme === 'cross out' ? this.ajoute('path', { d: `M${a2([c[0] - bw / 2, c[1] - bh / 2])}L${a2([c[0] + bw / 2, c[1] + bh / 2])}M${a2([c[0] - bw / 2, c[1] + bh / 2])}L${a2([c[0] + bw / 2, c[1] - bh / 2])}`, ...q, fill: 'none' }) : pg ? this.ajoute('path', { d: 'M' + pg.map(v => a2([c[0] + v[0], c[1] - v[1]])).join('L') + 'Z', ...q }) : this.ajoute('rect', { x: f2(c[0] - bw / 2), y: f2(c[1] - bh / 2), width: f2(bw), height: f2(bh), rx: forme === 'rounded rectangle' ? f2(bh / 2) : s.rc ? f2(s.rc) : null, ...q }));
      const contour = () => { if (s.dbl && a.stroke) { const d = s.dbl.d * u1; forme1({ ...a, 'stroke-width': f2(2 * ew + d) }); forme1({ ...a, fill: 'none', stroke: s.dbl.c, 'stroke-width': f2(d) }); } else forme1(a); };
      if (n.ombre) { const O = Object.fromEntries(options(n.ombre === true ? '' : n.ombre)), d = (j, v) => (O[j] ? this.lon(O[j], env, PT) * k : v), r = this.isole(() => forme1({ fill: '#000', 'fill-opacity': f2((O.opacity ? this.num(O.opacity, env) : 0.16) * o), stroke: null, transform: tour })); this.ajoute('g', { transform: `translate(${f2(d('shadow xshift', 1.8 * u1))} ${f2(-d('shadow yshift', -1.8 * u1))})` }, r.g); }
      const bulle = n.bulle && (() => { const b = n.bulle, v = b.a ? this.P(b.a) : [c[0] + Math.sign(b.r[0]) * bw / 2 + b.r[0] * k, c[1] - Math.sign(b.r[1]) * bh / 2 - b.r[1] * k], z = Math.hypot(v[0] - c[0], v[1] - c[1]) || 1, u = [-(v[1] - c[1]) / z, (v[0] - c[0]) / z], e = Math.min(bw, bh) * 0.24, X = m => `M${a2([c[0] + u[0] * e * m, c[1] + u[1] * e * m])}L${a2(v)}L${a2([c[0] - u[0] * e * m, c[1] - u[1] * e * m])}Z`; this.etend(v[0], v[1], v[0], v[1]); return [X(1), X(0.9)]; })();
      if (bulle) this.ajoute('path', { ...a, d: bulle[0], 'stroke-linejoin': 'round' });
      if (q) this.deplace(q, c, contour); else contour();
      if (bulle && a.stroke) { const r = this.isole(() => forme1({ fill: '#000' })), id = this.def('b' + c + bw, id => ({ t: 'clipPath', a: { id }, e: r.g })); this.ajoute('g', { 'clip-path': id }, [{ t: 'path', a: { d: bulle[1], fill: a.fill, stroke: a.fill, 'stroke-width': f2(ew) } }]); this.ajoute('path', { d: bulle[1], fill: a.fill, 'fill-opacity': a['fill-opacity'] }); }
      if (n.post) for (const z of n.post) this.ignores.add('postaction sur un nœud');
    }
    if (parts) {
      const col = s.txt || s.col, ew = f2(s.ep * u1 * 1.05), tr_ = s.trait && s.trait !== 'none' ? s.trait : null; let x = c[0] - bw / 2, y = c[1] - bh / 2; const plus = n.parts.h ? (bw - (w + 2 * sx)) / parts.length : (bh - (h + 2 * sy)) / parts.length;
      parts.forEach((q, i) => {
        const cw = n.parts.h ? q.cw + plus : bw, chh = n.parts.h ? bh : n.parts.rond ? bh / parts.length : q.ch + plus;
        if (i && tr_) this.ajoute('path', { d: n.parts.h ? `M${f2(x)} ${f2(y)}v${f2(bh)}` : `M${f2(x)} ${f2(y)}h${f2(bw)}`, stroke: tr_, 'stroke-width': ew, fill: 'none' });
        if (q.tx) this.sortie.et.push({ x: f2(x + cw / 2), y: f2(y + chh / 2), rot: 0, tx: q.tx, fmt, coul: col, op: o, w: q.w, h: q.h });
        if (n.parts.h) x += cw; else y += chh;
      });
    } else if (tx) {
      const col = s.txt || s.col;
      const l = { x: f2(c[0]), y: f2(c[1]), rot: f2(-redresse(rotation, N.inc != null)), tx, fmt, coul: col, op: s.ot != null ? s.ot * mo : o, w, h };
      if (q) { l.x = f2(c[0] + q.x); l.y = f2(c[1] + q.y); if (q.z !== 1) l.z = +q.z.toFixed(4); if (an.ecris < 1) l.part = +borne01(an.ecris).toFixed(4); if (q.r) l.rot = f2(l.rot + q.r); }
      if (an && an.dev && an.dev.tx !== undefined) { /* une formule en devient une autre : fondu, à la même place */
        const u = an.dev.u, v = this.mesure(an.dev.tx, fmt), op = l.op; this.etend(c[0] - v.w / 2, c[1] - v.h / 2, c[0] + v.w / 2, c[1] + v.h / 2);
        if (u < 1) this.sortie.et.push({ ...l, op: op * borne01(1 - 1.6 * u), z: +((l.z ?? 1) * (1 + 0.06 * u)).toFixed(4) }); if (u > 0) this.sortie.et.push({ ...l, tx: an.dev.tx, w: v.w, h: v.h, op: op * borne01(1.6 * u - 0.6), z: u < 1 ? +((l.z ?? 1) * (0.94 + 0.06 * u)).toFixed(4) : l.z });
      } else this.sortie.et.push(l);
    }
    if (an && an.flash > 0 && an.flash < 1) this.eclat([c[0] + q.x, c[1] + q.y], (forme ? bw : w) / 2, (forme ? bh : h) / 2, an.flash, s);
    if (an && an.souligne > 0) { const u = borne01(an.souligne), y = f2(c[1] + (forme ? bh : h) / 2 + 1.5 * u1), x = c[0] - w / 2; this.ajoute('path', { d: `M${f2(x)} ${y}L${f2(x + w * u)} ${y}`, fill: 'none', stroke: s.col, 'stroke-width': f2(1.3 * u1), 'stroke-linecap': 'round' }); }
    if (an && an.suit) this.etendSuit(an.suit, () => this.etend(c[0] - bw / 2, c[1] - bh / 2, c[0] + bw / 2, c[1] + bh / 2));
    if (an && an.cerne > 0 && an.cerne < 1) { /* le cadre se trace, puis s'efface par le même bout */
      const u = lisse01(borne01(an.cerne * 2)), v = lisse01(borne01(an.cerne * 2 - 1)), x = (forme ? bw : w) / 2 + 4 * u1, y = (forme ? bh : h) / 2 + 2.5 * u1;
      this.ajoute('rect', { x: f2(c[0] - x), y: f2(c[1] - y), width: f2(2 * x), height: f2(2 * y), rx: f2(4 * u1), fill: 'none', stroke: s.col, 'stroke-width': f2(1.1 * u1), pathLength: 1, 'stroke-dasharray': `${+(u - v).toFixed(4)} 2`, 'stroke-dashoffset': +(-v).toFixed(4), 'stroke-linecap': 'round' });
    }
    if (tx || forme) { const R = rotation ? Math.abs(Math.cos(rotation * DEG)) : 1, Q = rotation ? Math.abs(Math.sin(rotation * DEG)) : 0, W = forme ? bw : w, H = forme ? bh : h, x = (W * R + H * Q) / 2, y = (W * Q + H * R) / 2; this.etend(c[0] - x, c[1] - y, c[0] + x, c[1] + y); }
    const pose = { p: [c[0] / k, -c[1] / k], b: { w: bw, h: bh, f: forme, pg, rot: rotation, o: n.out ?? (s.trait && s.trait !== 'none' ? (s.ep * u1) / 2 : 0) } };
    this.nomme(N, n, pose);
    if (n.dg || n.dd) { const D = [[n.dg, c[0] - bw / 2, -1], [n.dd, c[0] + bw / 2, 1]]; for (const [z, x, q] of D) if (z) delimiteur(this, z, x, c[1] - bh / 2, c[1] + bh / 2, q, s.txt || s.col); }
    if (n.initial) { const z = N.nom || n.nom || '§initial', d = { left: ['west', '-.65cm,0', 'left'], right: ['east', '.65cm,0', 'right'], above: ['north', '0,.65cm', 'above'], below: ['south', '0,-.65cm', 'below'] }[n.initial.trim()] || ['west', '-.65cm,0', 'left']; if (z[0] === '§') this.ecrisPoint(z, pose); this.bloc(analyse(`\\draw[->] ($(${z}.${d[0]})+(${d[1]})$) node[${d[2]},inner sep=2pt] {\\small ${n.initTexte ?? 'début'}} -- (${z}.${d[0]});`), { ...this.e0, s: { ...this.e0.s, defFl: s.defFl, col: s.col } }, env.enfant()); }
    if (ch) { const av = (env.lire('§chaine') || {}).av, q = n.joint; this.ecrisGlobal(env, '§chaine', ch); if (q !== undefined && av) { const m = /^(?:with\s+(\S+)\s*)?(?:by\s+([\s\S]+))?$/.exec(q.trim()) || [], j = env.lire('/every join'); this.bloc(analyse(`\\draw[${[j || (m[2] ? '' : '-'), m[2] && nu(m[2])].filter(Boolean).join(',')}] (${m[1] || av}) -- (${ch.av});`), { ...this.e0, s: { ...this.e0.s, defFl: s.defFl } }, env.enfant()); } }
    if (n.labs) for (const l of n.labs) this.label(l, pose, f, env);
    if (n.lib) this.label((n.libo ? `[${n.libo}]` : '') + 'above:' + n.lib, pose, f, env);
    return pose;
  }
  nomme(N, n, q) { const nom = N.nom || n.nom; if (nom) this.ecrisPoint(nom, q); if (n.alias) this.ecrisPoint(n.alias, q); return q; }
  label(brut, q, f, env) {
    let t = brut.trim(), o = '';
    if (t[0] === '[') { const g = groupe(t, 0); o = t.slice(1, g); t = t.slice(g + 1); }
    const i = coupe(t, ':');
    let pos = i.length > 1 ? this.subst(i[0].trim(), env) : 'above', tx = nu(i.length > 1 ? i.slice(1).join(':') : t);
    const base = { ...f, n: {}, m: ID, s: { ...f.s, trait: null, fond: null, motif: null, g2: null, rc: 0 } };
    let p, etat;
    if (pos === 'center') { p = q.p; etat = this.applique(o, base, env, true); } else if (POSITIONS[pos]) { const u = POSITIONS[pos]; p = this.ancre(q, { '0,1': 'north', '0,-1': 'south', '-1,0': 'west', '1,0': 'east', '-1,1': 'north west', '1,1': 'north east', '-1,-1': 'south west', '1,-1': 'south east' }[u.join()], env); etat = this.applique(pos + (o ? ',' + o : ''), base, env, true); } else { const a = this.num(pos, env); p = this.ancre(q, String(a), env); const z = ((a % 360) + 360) % 360, w = z < 20 || z > 340 ? 'right' : z < 70 ? 'above right' : z < 110 ? 'above' : z < 160 ? 'above left' : z < 200 ? 'left' : z < 250 ? 'below left' : z < 290 ? 'below' : 'below right'; etat = this.applique(w + (o ? ',' + o : ''), base, env, true); }
    this.noeud({ tx: this.texte(tx, env), p, f: etat }, env);
  }
  /** État de départ d'un nœud : il hérite la couleur, pas le trait ni le fond. */
  etatNoeud(e, o, env) {
    const base = { ...e, n: {}, s: { ...e.s, trait: null, fond: null, motif: null, g1: null, g2: null, gm: null, fl: null, rc: 0, dbl: null, tir: null, ot: null } };
    const every = env.lire('/every node');
    return this.applique((every ? every + ',' : '') + (e.nds ? e.nds + ',' : '') + o, base, env, true);
  }
  matrice(c, e, env) {
    const f = this.applique(c.o, e, env), O = Object.fromEntries(options(c.o)), math = 'matrix of math nodes' in O, k = this.k, ori = k => /between origins/.test(O[k] || ''), sp = k => (O[k] ? this.lpx(O[k].replace(/,?\s*between origins/, ''), env) : 0), rs = sp('row sep'), cs = sp('column sep'), EC = { tiny: '.45em', small: '.9em', scriptsize: '1.35em', normal: '1.8em', large: '2.7em', huge: '3.6em' };
    /* écart avant chaque ligne et chaque colonne ; « between origins » compte de centre à centre */
    const ecart = (k, G, T, s, o) => T.map((x, i) => (i ? s + (G && G[i] ? this.lpx(EC[G[i]] || G[i], env) : 0) - (o ? (T[i - 1] + x) / 2 : 0) : 0));
    ['matrix of math nodes', 'matrix of nodes', 'row sep', 'column sep', 'ampersand replacement', 'between origins'].forEach(x => this.ignores.delete(x));
    const T = c.lignes.map(l => l.map(x => { let o = ''; const m = /^\|\[([\s\S]*?)\]\|\s*/.exec(x); if (m) { o = m[1]; x = x.slice(m[0].length); } x = this.texte(x, env); const g = this.etatNoeud({ ...f, n: {} }, o, env), q = x ? this.mesure(math ? `$${x}$` : x, { taille: this.police }) : { w: 0, h: 0 }; return { tx: x && math ? `$${x}$` : x, g, w: Math.max(q.w + 6.6 * this.px, g.n.minw || 0), h: Math.max(q.h + 5.2 * this.px, g.n.minh || 0) }; }));
    const nc = Math.max(...T.map(l => l.length)), W = [...Array(nc)].map((_, j) => Math.max(...T.map(l => (l[j] ? l[j].w : 0)))), H = T.map(l => Math.max(...l.map(x => x.h))), GL = ecart('l', c.gl, H, rs, ori('row sep')), GC = ecart('c', c.gc, W, cs, ori('column sep')), tw = W.reduce((a, b) => a + b, 0) + GC.reduce((a, b) => a + b, 0), th = H.reduce((a, b) => a + b, 0) + GL.reduce((a, b) => a + b, 0);
    const o = this.P(c.at ? this.coord(c.at, e, env).p : ap(e.m, [0, 0]));
    let y = o[1] - th / 2;
    T.forEach((l, i) => { let x = o[0] - tw / 2; y += GL[i]; l.forEach((z, j) => { x += GC[j]; if (z.tx) this.noeud({ nom: c.nom ? `${c.nom}-${i + 1}-${j + 1}` : null, tx: z.tx, p: [(x + W[j] / 2) / k, -(y + H[i] / 2) / k], f: z.g }, env); x += W[j]; }); y += H[i]; });
    for (const [z, x, q] of [[f.n.dg, o[0] - tw / 2, -1], [f.n.dd, o[0] + tw / 2, 1]]) if (z) delimiteur(this, z, x, o[1] - th / 2, o[1] + th / 2, q, f.s.txt || f.s.col);
    if (c.nom) this.ecrisPoint(c.nom, { p: [o[0] / k, -o[1] / k], b: { w: tw, h: th, f: 'rectangle' } });
  }
  /** Marque d'angle : angle=A--B--C ou right angle=A--B--C. */
  angle(m, f, env) {
    const [A, B, K] = m[2].split('--').map(z => this.coord(coordonnee(z.trim()), f, env).p), S = f.s, r = (f.n.ar ?? 14.2 * this.px) / this.k, a0 = angle(B, A);
    let a1 = angle(B, K);
    if (m[1]) {
      const z = r, p = t => [B[0] + z * Math.cos(t * DEG), B[1] + z * Math.sin(t * DEG)], P = p(a0), R = p(a1), M = [P[0] + R[0] - B[0], P[1] + R[1] - B[1]];
      if (S.fond || S.motif) this.trace([{ p0: B, g: [{ p: P }, { p: M }, { p: R }], ferme: 1 }], { ...f, n: {}, s: { ...S, trait: null, fl: null } }, 'path');
      this.trace([{ p0: P, g: [{ p: M }, { p: R }] }], { ...f, n: {}, s: { ...S, fond: null, motif: null, trait: S.trait || S.col, fl: null } }, 'draw');
      a1 = a0 + ((((a1 - a0) % 360) + 540) % 360) - 180;
    } else {
      while (a1 <= a0 + 1e-9) a1 += 360;
      while (a1 > a0 + 360 + 1e-9) a1 -= 360;
      const g = arcs([1, 0], [0, 1], a0, a1).map(z => ({ c1: [B[0] + r * z.c1[0], B[1] + r * z.c1[1]], c2: [B[0] + r * z.c2[0], B[1] + r * z.c2[1]], p: [B[0] + r * z.p[0], B[1] + r * z.p[1]] })), p0 = [B[0] + r * Math.cos(a0 * DEG), B[1] + r * Math.sin(a0 * DEG)];
      if (S.fond || S.motif || S.g2) this.trace([{ p0: B, g: [{ p: p0 }, ...g], ferme: 1 }], { ...f, n: {}, s: { ...S, trait: null, fl: null } }, 'path');
      if (S.trait) this.trace([{ p0, g }], { ...f, n: {}, s: { ...S, fond: null, motif: null, g2: null } }, 'draw');
    }
    if (f.n.lib) { const h = ((a0 + a1) / 2) * DEG, x = (f.n.ex ?? 0.6) * r; this.noeud({ tx: this.texte(f.n.lib, env), p: [B[0] + x * Math.cos(h), B[1] + x * Math.sin(h)], f: { ...f, n: { sx: 0, sy: 0 }, s: { ...S, trait: null, fond: null, motif: null, g2: null } } }, env); }
  }
}

/* =====================================================================
   Un chemin en cours de construction.
   Sous-chemin : { p0, g: [{ c1?, c2?, p }], ferme }, tout en cm absolus.
   ===================================================================== */
class Chemin {
  constructor(it, e, env, cmd, depart) {
    this.it = it; this.e = { ...e, n: { ...e.n } }; this.env = env; this.cmd = cmd; this.S = []; this.sp = null; this.cu = depart || ap(e.m, [0, 0]); this.cuN = null; this.f = null; this.N = []; this.fils = []; this.dernier = null; this.aretes = []; this.finV = null;
    it.envC = env;
  }
  nouv(p, q) { this.sp = { p0: p, g: [], n0: q || null }; this.S.push(this.sp); this.cu = p; this.cuN = q || null; }
  seg(x) { if (!this.sp) this.nouv(this.cu); this.sp.g.push(x); this.cu = x.p; }
  cible(a, env) {
    if (a === 'cycle') return { p: this.sp ? this.sp.p0 : this.cu, cycle: true };
    if (!a.rel) return this.it.coord(a.c, this.e, env);
    const b = this.cu, q = this.it.coord(a.c, { ...this.e, m: [...this.e.m.slice(0, 4), 0, 0] }, env).p;
    return { p: [b[0] + q[0], b[1] + q[1]], garde: a.rel === 1 };
  }
  /** Relie le point courant à q, en s'arrêtant au bord des nœuds. */
  droite(q) {
    const it = this.it, A = this.cuN, a = A ? it.bord(A, q.q ? q.q.p : q.p) : this.cu, b = q.q ? it.bord(q.q, A ? A.p : this.cu) : q.p;
    if (A) { if (this.sp && !this.sp.g.length) this.sp.p0 = a; else this.nouv(a); }
    this.seg({ p: b });
    if (q.q) this.cu = q.q.p;
    this.cuN = q.q || null;
    this.f = t => mel(a, b, t); this.finV = q.q ? null : b;
  }
  courbe(c1, c2, b, q) { const a = this.cu; this.seg({ c1, c2, p: b }); if (q) { this.cu = q.p; } this.cuN = q || null; this.f = t => bez(a, c1, c2, b, t); }
  places(n, env, defaut = 0.5) { for (const x of n) this.etiquette(x, env, defaut); }
  /** Nœud posé sur le dernier tronçon (défaut) ou au point courant. */
  etiquette(x, env, defaut) {
    const it = this.it, f = it.etatNoeud(this.e, x.o, env), nom = x.nom ? it.subst(x.nom, env).trim() : null;
    let p, inc = null;
    const at = x.at || (f.n.at ? coordonnee(f.n.at.trim().replace(/^\(|\)$/g, '')) : null);
    if (at) p = it.coord(at, this.e, env).p;
    else if (this.f && (f.n.t !== undefined || defaut !== null)) { const t = f.n.t ?? defaut; p = this.f(t); if (f.n.inc) { const a = this.f(Math.max(0, t - 0.01)), b = this.f(Math.min(1, t + 0.01)); inc = angle(a, b); } } else p = this.cu;
    if ((f.n.auto || f.n.swap) && this.f && !at && !f.n.pos && !f.n.anc && !x.coord) { /* auto : l'étiquette se range à gauche du trait, swap à droite */
      const t = f.n.t ?? defaut ?? 1, a = this.f(Math.max(0, t - 0.01)), b = this.f(Math.min(1, t + 0.01)), L = dist(a, b) || 1, q = (f.n.auto || 1) * (f.n.swap ? -1 : 1); f.n.vers = [(-(b[1] - a[1]) / L) * q, ((b[0] - a[0]) / L) * q];
    }
    const N = { nom, tx: it.texte(f.n.contenu || x.tx || '', env), p, f, inc, coord: x.coord, boite: x.boite };
    if (x.coord && nom && x.at && x.at.t === 'xy' && x.at.z) it.ecrisPoint('§3' + nom, [x.at.x, x.at.y, x.at.z].map(z => compile(z)(env))); /* point de l'espace : utilisable dans une section */
    if (x.coord) { const q = { p: f.n.dec ? [p[0] + f.n.dec[0], p[1] + f.n.dec[1]] : p, b: null }; it.nomme(N, f.n, q); if (f.n.labs || f.n.lib) this.N.push({ ...N, tx: '', coord: false, seulLabel: true, q }); return N; }
    this.N.push(N);
    return N;
  }
  poseTout() {
    const it = this.it;
    for (const N of this.N) { if (N.fait) continue; N.fait = true; if (N.seulLabel) { const q = { p: N.q.p, b: { w: 0, h: 0, f: 'rectangle' } }; (N.f.n.labs || []).forEach(l => it.label(l, q, N.f, this.env)); if (N.f.n.lib) it.label((N.f.n.libo ? N.f.n.libo.split(',')[0] : 'above') + ':' + N.f.n.lib, q, N.f, this.env); } else N.q = it.noeud(N, this.env) || it.pts.get(N.nom); }
  }
  /* Un nœud nommé peut servir plus loin dans le même chemin : on le mesure tout de suite. */
  noeudImmediat(x, env, defaut) {
    const N = this.etiquette(x, env, defaut);
    if (N.coord) return N;
    const it = this.it, r = it.isole(() => { N.q = it.noeud(N, env); });
    N.fait = true; N.r = r;
    return N;
  }
  execute(ops, env) {
    const it = this.it;
    for (const o of ops) {
      it.compte();
      if (this.fils.length && o.op !== 'enfant' && o.op !== 'opt') this.enfants();
      switch (o.op) {
        case 'opt': { const e = this.e, r = it.applique(o.o, e, env); this.e = r; if (r.n.np && !e.n.np) this.nomChemin = r.n.np; break; }
        case 'va': { const q = this.cible(o, env); this.nouv(q.p, q.q); if (q.garde) this.sp.relatif = true; this.f = null; break; }
        case 'ligne': { const g = this.cu, gn = this.cuN, q = this.cible(o.a, env); this.droite(q); if (q.cycle) { this.sp.ferme = 1; } this.places(o.n, env); if (q.garde) { this.cu = g; this.cuN = gn; } break; }
        case 'equerre': {
          const q = this.cible(o.a, env), a = this.cu, c = o.s === '|-' ? [a[0], q.p[1]] : [q.p[0], a[1]], A = this.cuN;
          this.droite({ p: c }); const deb = this.sp.g.length > 1 ? null : this.sp.p0, d1 = deb || (A ? it.bord(A, c) : a);
          this.droite(q); const fin = this.sp.g[this.sp.g.length - 1].p; this.f = t => (t < 0.5 ? mel(d1, c, t * 2) : mel(c, fin, t * 2 - 1)); if (q.cycle) this.sp.ferme = 1; this.places(o.n, env); break;
        }
        case 'bezier': {
          const c1 = this.cible(o.c1, env).p; let q = o.a === 'cycle' ? this.cible('cycle', env) : null;
          if (!q) { q = this.cible(o.a, env); }
          const c2 = o.c2.rel ? [q.p[0] + this.vecteur(o.c2, env)[0], q.p[1] + this.vecteur(o.c2, env)[1]] : this.cible(o.c2, env).p;
          if (this.cuN) { const a = it.bord(this.cuN, c1); if (this.sp && !this.sp.g.length) this.sp.p0 = a; else this.nouv(a); this.cu = a; }
          this.courbe(c1, c2, q.q ? it.bord(q.q, c2) : q.p, q.q); if (q.cycle) this.sp.ferme = 1; this.places(o.n, env); break;
        }
        case 'to': this.vers(o, env); break;
        case 'arete': { /* edge : chemin séparé, avec ses propres options */
          const C = new Chemin(it, it.applique(o.o, { ...this.e, n: {}, s: { ...this.e.s } }, env), env, 'draw');
          C.nouv(this.dernier ? this.dernier.p : this.cu, this.dernier || this.cuN); C.vers({ o: o.o, a: o.a, n: o.n }, env); this.aretes.push(C); break;
        }
        case 'rectangle': {
          const a = this.cu, q = this.cible(o.a, env).p, M = inv([this.e.m[0], this.e.m[1], this.e.m[2], this.e.m[3], 0, 0]), d = lin(M, [q[0] - a[0], q[1] - a[1]]), P = (x, y) => { const v = lin(this.e.m, [x, y]); return [a[0] + v[0], a[1] + v[1]]; };
          if (!this.sp || this.sp.g.length) this.nouv(a);
          [P(d[0], 0), q, P(0, d[1]), a].forEach(p => this.seg({ p })); this.sp.ferme = 1; this.nouv(q); this.f = t => mel(a, q, t); break;
        }
        case 'ellipse': {
          let rx = o.rx, ry = o.ry;
          if (o.o !== undefined) { const n = it.applique(o.o, this.e, env).n; rx = n.rx ?? n.r; ry = n.ry ?? n.r; if (rx === undefined) throw new ErreurTikz('Rayon attendu après circle'); }
          else if (rx === undefined) throw new ErreurTikz('Rayon attendu après circle');
          const [U, V] = this.rayons(rx, ry ?? rx, env), c = this.cu, T = p => [c[0] + p[0], c[1] + p[1]];
          this.nouv(T(U)); arcs(U, V, 0, 360).forEach(z => this.seg({ c1: T(z.c1), c2: T(z.c2), p: T(z.p) })); this.sp.ferme = 1; this.nouv(c); this.f = t => { const a = t * 2 * Math.PI; return T([U[0] * Math.cos(a) + V[0] * Math.sin(a), U[1] * Math.cos(a) + V[1] * Math.sin(a)]); }; break;
        }
        case 'arc': {
          let a, b, rx = o.rx, ry = o.ry;
          if (o.o !== undefined) { const n = it.applique(o.o, this.e, env).n; a = n.a0 ?? 0; b = n.a1 ?? a + (n.da || 0); if (n.a0 === undefined && n.da !== undefined) a = n.a1 - n.da; rx = n.rx ?? n.r; ry = n.ry ?? n.r; if (rx === undefined) throw new ErreurTikz('Rayon attendu dans arc'); } else { a = compile(o.a)(env); b = compile(o.b)(env); }
          const [U, V] = this.rayons(rx, ry ?? rx, env), P = t => [U[0] * Math.cos(t * DEG) + V[0] * Math.sin(t * DEG), U[1] * Math.cos(t * DEG) + V[1] * Math.sin(t * DEG)], c0 = this.cu, d = P(a), T = p => [c0[0] + p[0] - d[0], c0[1] + p[1] - d[1]];
          if (!this.sp) this.nouv(c0);
          arcs(U, V, a, b).forEach(z => this.seg({ c1: T(z.c1), c2: T(z.c2), p: T(z.p) })); this.cuN = null; this.f = t => T(P(a + (b - a) * t)); break;
        }
        case 'grille': {
          const n = { ...this.e.n, ...it.applique(o.o, this.e, env).n }, B = comp(this.e.m, [this.e.x[0], this.e.x[1], this.e.y[0], this.e.y[1], 0, 0]), I = inv(B), a = ap(I, this.cu), q = ap(I, this.cible(o.a, env).p), pas = (x, u) => { const s = x ?? n.pas ?? '1', v = compile(s)(env); return porteUnite(s, env) ? v / (Math.hypot(u[0], u[1]) || 1) : v; }, px = pas(n.pasx, this.e.x), py = pas(n.pasy, this.e.y), x0 = Math.min(a[0], q[0]), x1 = Math.max(a[0], q[0]), y0 = Math.min(a[1], q[1]), y1 = Math.max(a[1], q[1]);
          if (!(px > 0) || !(py > 0) || (x1 - x0) / px + (y1 - y0) / py > 4000) throw new ErreurTikz('Pas de grille trop petit.');
          for (let i = Math.ceil(x0 / px - 1e-6); i * px <= x1 + 1e-6; i++) { this.nouv(ap(B, [i * px, y0])); this.seg({ p: ap(B, [i * px, y1]) }); }
          for (let i = Math.ceil(y0 / py - 1e-6); i * py <= y1 + 1e-6; i++) { this.nouv(ap(B, [x0, i * py])); this.seg({ p: ap(B, [x1, i * py]) }); }
          this.sp = null; this.cu = ap(B, q); break;
        }
        case 'plot': this.plot(o, env); break;
        case 'svg': { const M = this.e.m, c0 = this.cu; for (const q of contourSvg(o.d)) { const T = p => { const v = lin(M, [p[0] * PT, p[1] * PT]); return [c0[0] + v[0], c0[1] + v[1]]; }; this.nouv(T(q.p0)); for (const z of q.g) this.seg(z.c1 ? { c1: T(z.c1), c2: T(z.c2), p: T(z.p) } : { p: T(z.p) }); if (q.ferme) this.sp.ferme = 1; } break; }
        case 'lsysteme': { const c0 = this.cu, M = this.e.m; for (const L of lindenmayer(it, (this.e.lsys || '') + (o.o ? ',' + o.o : ''), env)) { const T = p => { const v = lin(M, p); return [c0[0] + v[0], c0[1] + v[1]]; }; this.nouv(T(L[0])); for (const p of L.slice(1)) this.seg({ p: T(p) }); } break; }
        case 'parabole': {
          const a = this.cu, q = this.cible(o.a, env).p, O = options(o.o), nom = O.map(x => x[0]);
          let b = o.b ? this.cible(o.b, env).p : nom.includes('bend at end') ? q : a; const h = O.find(x => x[0] === 'parabola height'), bp = O.find(x => x[0] === 'bend pos'); if (h) b = [a[0] + (q[0] - a[0]) * (bp ? +bp[1] : 0.5), a[1] + it.lon(h[1], env)];
          const branche = (s, e) => { const y = x => s[1] + (e[1] - s[1]) * ((x - s[0]) / (e[0] - s[0] || 1e-9)) ** 2, X = s[0] + (e[0] - s[0]) / 2; return { c: [X, s[1]], y }; };
          const quad = (p, c, r) => ({ c1: mel(p, c, 2 / 3), c2: mel(r, c, 2 / 3), p: r });
          if (!this.sp) this.nouv(a);
          if (dist(a, b) > 1e-9) this.seg(quad(a, branche(b, a).c, b)); if (dist(b, q) > 1e-9) this.seg(quad(b, branche(b, q).c, q));
          this.f = t => { const x = a[0] + (q[0] - a[0]) * t, s = b, e = (x - b[0]) * (q[0] - b[0]) > 0 ? q : a; return [x, branche(s, e).y(x)]; }; break;
        }
        case 'sinus': { const a = this.cu, q = this.cible(o.a, env).p, dx = q[0] - a[0], dy = q[1] - a[1]; if (o.cos) this.courbe([a[0] + 0.3642124 * dx, a[1]], [a[0] + 0.6735 * dx, a[1] + 0.4877 * dy], q); else this.courbe([a[0] + 0.3265 * dx, a[1] + 0.5123 * dy], [a[0] + 0.6357876 * dx, a[1] + dy], q); break; }
        case 'noeud': {
          const seul = !this.S.length || (this.S.length && !this.sp), N = this.noeudImmediat(o, env, this.f && o.coord ? 1 : null);
          if (N.coord) { break; }
          if (N.q) this.dernier = N.q;
          if (seul || (!this.f && this.sp && !this.sp.g.length)) this.parent = N.q;
          break;
        }
        case 'pic': this.pic(o, env); break;
        case 'pour': it.boucle++; try { it.pour(o, env, w => this.execute(o.corps, w)); } finally { it.boucle--; } break;
        case 'macro': { const v = env.lire(o.n); if (v === undefined) throw new ErreurTikz(`Commande inconnue dans un chemin : \\${o.n}`); this.execute(chemin(String(v)), env); break; }
        case 'soit': {
          env = env.enfant(); this.env = env; it.envC = env;
          for (const d of o.def) {
            if (d.pt) { const M = inv(this.e.m), p = ap(M, it.coord(d.c, this.e, env).p), i = d.n.slice(4); env.v['letx' + i] = `(${p[0]}cm)`; env.v['lety' + i] = `(${p[1]}cm)`; env.v['letp' + i] = `${p[0]}cm,${p[1]}cm`; } else { const v = compile(d.v)(env); env.v[d.n] = porteUnite(d.v, env) ? `(${v}cm)` : v; }
          }
          break;
        }
        case 'ferme': if (this.sp) { this.sp.ferme = 1; this.cu = this.sp.p0; } break;
        case 'enfant': this.fils.push(o); break;
        case 'parent': this.lien = o; break;
        case 'decore': { const f = it.applique(o.o, { ...this.e, n: {} }, env), C = new Chemin(it, this.e, env, 'path', this.cu); C.execute(o.corps, env); const S = it.decore(C.S.filter(q => q.g.length), f.n.deco || {}, this.e); S.forEach(q => this.S.push(q)); this.cu = C.cu; break; }
        default: throw new ErreurTikz(`Opération inconnue : ${o.op}`);
      }
    }
  }
  vecteur(a, env) { return this.it.coord(a.c, { ...this.e, m: [...this.e.m.slice(0, 4), 0, 0] }, env).p; }
  /** Vecteurs demi-axes, transformés. */
  rayons(rx, ry, env) {
    const a = compile(rx)(env), b = compile(ry)(env), U = porteUnite(rx, env) ? [a, 0] : [a * this.e.x[0], a * this.e.x[1]], V = porteUnite(ry, env) ? [0, b] : [b * this.e.y[0], b * this.e.y[1]];
    return [lin(this.e.m, U), lin(this.e.m, V)];
  }
  vers(o, env) {
    const T = this.it.applique(o.o, { ...this.e, n: {} }, env).n.libs; if (T) o = { ...o, n: [...o.n, ...T.map(([tx, q]) => ({ o: `auto,inner sep=2.6pt,${nu(q || ' ').replace(/^'\s*/, 'swap,')}`, nom: null, at: null, tx }))] };
    const it = this.it, f = it.applique(o.o, { ...this.e, n: {} }, env).n, A = this.cuN, a = this.cu;
    if (f.boucle) {
      const d = { above: 90, below: -90, left: 180, right: 0 }[f.boucle] ?? 90, N = A || { p: a, b: { w: 1, h: 1, f: 'circle' } }, p = it.bord(N, [a[0] + Math.cos((d - 15) * DEG), a[1] + Math.sin((d - 15) * DEG)]), q = it.bord(N, [a[0] + Math.cos((d + 15) * DEG), a[1] + Math.sin((d + 15) * DEG)]), L = 0.95 * (f.mou || 1), v = (t, z) => [z[0] + L * Math.cos(t * DEG), z[1] + L * Math.sin(t * DEG)];
      this.nouv(p); this.courbe(v(d - 15, p), v(d + 15, q), q); this.places(o.n.map(x => ({ ...x, o: `${possede(POSITIONS, f.boucle) ? f.boucle : 'above'},${x.o}` })), env); return;
    }
    const q = this.cible(o.a, env), b = q.p;
    if (f.pli === undefined && f.sort === undefined && f.entre === undefined) { this.droite(q); if (q.cycle) this.sp.ferme = 1; this.places(o.n, env); return; }
    const L = dist(a, b), dir = angle(a, b), rel = f.relatif ? dir : 0, ou = f.sort !== undefined ? f.sort + rel : dir + (f.pli || 0), en = f.entre !== undefined ? f.entre + rel : dir + 180 - (f.pli || 0);
    const pa = A ? it.bord(A, [a[0] + 99 * Math.cos(ou * DEG), a[1] + 99 * Math.sin(ou * DEG)]) : a, pb = q.q ? it.bord(q.q, [b[0] + 99 * Math.cos(en * DEG), b[1] + 99 * Math.sin(en * DEG)]) : b, k = 0.3915 * (A || q.q ? dist(pa, pb) : L) * (f.mou || 1);
    if (A) { if (this.sp && !this.sp.g.length) this.sp.p0 = pa; else this.nouv(pa); this.cu = pa; }
    this.courbe([pa[0] + k * Math.cos(ou * DEG), pa[1] + k * Math.sin(ou * DEG)], [pb[0] + k * Math.cos(en * DEG), pb[1] + k * Math.sin(en * DEG)], pb, q.q);
    if (q.cycle) this.sp.ferme = 1;
    this.places(o.n, env);
  }
  plot(o, env) {
    const it = this.it, f = it.applique(o.o, this.e, env), n = f.n;
    let L = [];
    if (o.l) L = o.l.map(c => it.coord(c, this.e, env).p);
    else {
      const v = n.vari || 'x', w = env.enfant();
      let X;
      if (n.en) X = it.deplie(decoupeListe(it.subst(n.en, env)).l, env).map(z => (typeof z === 'number' ? z : compile(z)(env)));
      else { const [a, b] = coupe(n.dom || '-5:5', ':').map(z => compile(nu(z))(env)), N = Math.max(2, Math.min(4000, Math.round(n.ech_ || 25))); X = []; for (let i = 0; i < N; i++) X.push(a + ((b - a) * i) / (N - 1)); }
      it.compte(X.length);
      for (const x of X) { w.v[v] = Math.abs(x) < 1e-12 ? 0 : x; const p = it.coord(o.c, this.e, w).p; L.push(isFinite(p[0]) && isFinite(p[1]) && Math.abs(p[1]) < 1e5 ? p : null); }
    }
    this.courbePoints(L, n, o.relie);
    const V = L.filter(Boolean);
    if (n.marque && n.marque !== 'none') this.marquage = [V, n, f];
    if (V.length) { const M = metre(V); this.f = t => M.en(t * M.total).p; }
    this.e = { ...this.e, n: { ...this.e.n } };
  }
  courbePoints(L, n, relie) {
    if (n['only marks']) return;
    const V = L.filter(Boolean);
    if (n.ycomb || n.ybar) { V.forEach(p => { const q = ap(inv(this.e.m), p), b = ap(this.e.m, [q[0], 0]); this.nouv(b); this.seg({ p }); }); return; }
    let deb = !relie;
    if ((n.smooth || n['smooth cycle']) && V.length > 2 && V.length === L.length) {
      const cy = !!n['smooth cycle'], N = V.length, g = j => (cy ? V[(j + N) % N] : V[Math.max(0, Math.min(N - 1, j))]), u = (n.tension ?? 0.55) * 0.2775;
      if (relie && this.sp) this.seg({ p: V[0] }); else this.nouv(V[0]);
      for (let j = 0; j < (cy ? N : N - 1); j++) { const p = g(j - 1), q = g(j), r = g(j + 1), s = g(j + 2); this.seg({ c1: [q[0] + (r[0] - p[0]) * u, q[1] + (r[1] - p[1]) * u], c2: [r[0] - (s[0] - q[0]) * u, r[1] - (s[1] - q[1]) * u], p: r }); }
      if (cy) this.sp.ferme = 1;
      return;
    }
    let av = null;
    for (const p of L) { if (!p) { deb = true; av = null; continue; } if (deb) { this.nouv(p); deb = false; } else { if (n['const plot'] && av) this.seg({ p: [p[0], av[1]] }); this.seg({ p }); } av = p; }
    if (n['sharp cycle'] && this.sp) this.sp.ferme = 1;
  }
  pic(o, env) {
    const it = this.it, f = it.applique(o.o, { ...this.e, n: {}, s: { ...this.e.s, trait: null, fond: null, motif: null, fl: this.e.s.fl } }, env), c = it.subst(o.tx, env).trim(), m = /^(right )?angle\s*=\s*([\s\S]+)$/.exec(c);
    if (m) { this.sousPics = this.sousPics || []; this.sousPics.push(() => it.angle(m, f, env)); return; }
    const e = /^([^=]+?)(?:\s*=\s*([\s\S]+))?$/.exec(c), code = e && env.lire('/' + e[1].trim() + '§pic');
    if (!code) throw new ErreurTikz(`Dessin inconnu : ${c}`);
    const p = o.at ? it.coord(o.at, this.e, env).p : this.cu, g = { ...f, n: {}, s: { ...f.s, trait: null, fond: null }, m: comp(tr(p[0], p[1]), [f.m[0], f.m[1], f.m[2], f.m[3], 0, 0]) };
    this.sousPics = this.sousPics || []; this.sousPics.push(() => it.bloc(programme(code.replace(/#1/g, e[2] || env.lire('/' + e[1].trim() + '§pic§d') || '')), g, env.enfant()));
  }
  /* arbres : \node {A} child {…} child {…} */
  enfants() {
    const F = this.fils; if (!F.length) return; this.fils = [];
    const it = this.it, env = this.env, niv = (this.e.niv || 0) + 1, P = this.parent || this.dernier || { p: this.cu, b: null }, every = env.lire('/level ' + niv);
    let e = { ...this.e, niv, n: {} };
    if (every) e = it.applique(every, e, env);
    if (e.carte) { e = { ...e, carte: niv + 1, ld: niv === 1 ? 3.1 : 2.2, cy: null }; if (!this.e.cy) e.cy0 = 1; }
    const cy = this.e.cy;
    const ld = e.ld ?? 1.5, sd = e.sd ?? 1.5, dir = e.dir ?? -90, u = [Math.cos(dir * DEG), Math.sin(dir * DEG)], v = e.dirInv ? [u[1], -u[0]] : [-u[1], u[0]], N = F.length;
    F.forEach((c, i) => {
      const f = c.o ? it.applique(c.o, e, env) : e; if (/\bmissing\b/.test(c.o)) return;
      const ga = /\bgrow\s*=/.test(c.o || '') && e.carte ? f.dir : cy ? cy.a + cy.p * i * (cy.s ?? 360 / N) : e.carte ? (niv === 1 ? 90 - (360 * i) / N : dir + (i - (N - 1) / 2) * 55) : null; if (ga !== null) { const L = lin(this.e.m, [ld * Math.cos(ga * DEG), ld * Math.sin(ga * DEG)]); this.branche(c, { ...f, dir: ga, cy: null }, P, [P.p[0] + L[0], P.p[1] + L[1]], env); return; }
      const d = (i - (N - 1) / 2) * sd, l = lin(this.e.m, [u[0] * ld + v[0] * d, u[1] * ld + v[1] * d]), p = [P.p[0] + l[0], P.p[1] + l[1]];
      this.branche(c, f, P, p, env);
    });
  }
  /** Pose un enfant en p et son arête. */
  branche(c, f, P, p, env) {
    const it = this.it;
    {
      const C = new Chemin(it, f, env, 'path', p); C.execute(c.corps, env);
      const q = C.parent || C.dernier || { p, b: null }, o = C.lien, g = it.applique(o ? o.o : '', { ...f, n: {}, s: { ...f.s, trait: f.s.trait || f.s.col } }, env), ep = env.lire('/edge from parent'), h = ep ? it.applique(ep + (o && o.o ? ',' + o.o : ''), { ...f, n: {}, s: { ...f.s, trait: f.s.col } }, env) : g;
      const L = new Chemin(it, h, env, 'draw'); L.nouv(P.p, P.b ? P : null); L.droite({ p: q.p, q: q.b ? q : null }); if (o) L.places(o.n, env);
      if (f.carte) { L.e = { ...L.e, s: { ...L.e.s, trait: f.cc, ep: f.carte === 2 ? 5 : 3, op: 0.55, fl: null } }; }
      C.enfants(); this.aretes.push(L); this.aretes.push(C);
    }
  }
  termine() {
    const it = this.it, e = this.e;
    it.envC = this.env;
    const S = this.S.filter(q => q.g.length);
    if (e.n.np) it.ecrisPoint('§c' + e.n.np, { l: it.aplatit(S, 40) });
    if (this.cmd === 'useasboundingbox') { it.trace(S, { ...e, n: { ...e.n, cadre: true } }, 'path'); } else if (this.cmd === 'pattern') it.trace(S, e.s.motif ? e : { ...e, s: { ...e.s, motif: 'north east lines' } }, 'path');
    else it.trace(S, e, this.cmd);
    if (this.marquage) this.poseMarques(...this.marquage);
    for (const C of this.aretes) C.termine();
    if (this.sousPics) this.sousPics.forEach(f => f());
    for (const N of this.N) if (N.r) it.verse(N.r);
    this.poseTout();
  }
  poseMarques(V, n, f) {
    const it = this.it, r = n.mtaille ?? 2 * it.px, s = n.mopt ? it.applique(n.mopt, { ...f, n: {} }, this.env).s : f.s, c = s.trait && s.trait !== 'none' ? s.trait : s.col, w = f2(s.ep * it.px), fond = s.fond || c, op = s.op < 1 ? s.op : null;
    it.compte(V.length);
    for (const p of V) {
      const [x, y] = it.P(p); it.etend(x - r, y - r, x + r, y + r);
      if (n.marque === '*' ) it.ajoute('circle', { cx: f2(x), cy: f2(y), r: f2(r), fill: n.mopt ? fond : c, stroke: c, 'stroke-width': w, opacity: op });
      else if (n.marque === 'o') it.ajoute('circle', { cx: f2(x), cy: f2(y), r: f2(r), fill: 'none', stroke: c, 'stroke-width': w, opacity: op });
      else if (n.marque === 'square*' || n.marque === 'square') it.ajoute('rect', { x: f2(x - r * 0.88), y: f2(y - r * 0.88), width: f2(r * 1.76), height: f2(r * 1.76), fill: n.marque === 'square' ? 'none' : fond, stroke: c, 'stroke-width': w, opacity: op });
      else if (n.marque === '+' || n.marque === '|' || n.marque === '-') it.ajoute('path', { d: (n.marque !== '|' ? `M${f2(x - r)} ${f2(y)}h${f2(2 * r)}` : '') + (n.marque !== '-' ? `M${f2(x)} ${f2(y - r)}v${f2(2 * r)}` : ''), stroke: c, 'stroke-width': w, fill: 'none' });
      else if (n.marque.startsWith('triangle')) it.ajoute('path', { d: `M${f2(x)} ${f2(y - r)}L${f2(x + r * 0.87)} ${f2(y + r / 2)}L${f2(x - r * 0.87)} ${f2(y + r / 2)}Z`, fill: n.marque.endsWith('*') ? fond : 'none', stroke: c, 'stroke-width': w });
      else it.ajoute('path', { d: `M${f2(x - r * 0.75)} ${f2(y - r * 0.75)}l${f2(1.5 * r)} ${f2(1.5 * r)}M${f2(x - r * 0.75)} ${f2(y + r * 0.75)}l${f2(1.5 * r)} ${f2(-1.5 * r)}`, stroke: c, 'stroke-width': w, fill: 'none' });
    }
  }
}

/* ---------- géométrie ---------- */
/** Arcs de Bézier de l'ellipse U cos t + V sin t, centrée en 0. */
export function arcs(U, V, a0, a1) {
  const n = Math.max(1, Math.ceil(Math.abs(a1 - a0) / 45 - 1e-9)), d = ((a1 - a0) / n) * DEG, k = (4 / 3) * Math.tan(d / 4), R = [];
  const P = t => [U[0] * Math.cos(t) + V[0] * Math.sin(t), U[1] * Math.cos(t) + V[1] * Math.sin(t)], T = t => [-U[0] * Math.sin(t) + V[0] * Math.cos(t), -U[1] * Math.sin(t) + V[1] * Math.cos(t)];
  for (let j = 0; j < n; j++) { const s = a0 * DEG + j * d, e = s + d, p = P(s), q = P(e), u = T(s), v = T(e); R.push({ c1: [p[0] + k * u[0], p[1] + k * u[1]], c2: [q[0] - k * v[0], q[1] - k * v[1]], p: q }); }
  return R;
}
function metre(L) {
  const c = [0]; for (let i = 1; i < L.length; i++) c.push(c[i - 1] + dist(L[i - 1], L[i]));
  const total = c[c.length - 1];
  return { c, total, en(t) { t = Math.max(0, Math.min(total, t)); let a = 0, b = c.length - 1; while (b - a > 1) { const m = (a + b) >> 1; if (c[m] <= t) a = m; else b = m; } const p = L[a], q = L[b] || p, l = c[b] - c[a] || 1, k = (t - c[a]) / l; return { p: mel(p, q, k), u: [(q[0] - p[0]) / l, (q[1] - p[1]) / l] }; } };
}
function croise(a, b, c, d) { const r = [b[0] - a[0], b[1] - a[1]], s = [d[0] - c[0], d[1] - c[1]], z = r[0] * s[1] - r[1] * s[0]; if (Math.abs(z) < 1e-12) return null; const t = ((c[0] - a[0]) * s[1] - (c[1] - a[1]) * s[0]) / z; return [a[0] + t * r[0], a[1] + t * r[1]]; }
function croiseSeg(a, d, p, q) { const s = [q[0] - p[0], q[1] - p[1]], z = d[0] * s[1] - d[1] * s[0]; if (Math.abs(z) < 1e-12) return null; const w = [p[0] - a[0], p[1] - a[1]], t = (w[0] * s[1] - w[1] * s[0]) / z, u = (w[0] * d[1] - w[1] * d[0]) / z; return t > 0 && u >= -1e-9 && u <= 1 + 1e-9 ? t : null; }
function segments(a, b, c, d) { const r = [b[0] - a[0], b[1] - a[1]], s = [d[0] - c[0], d[1] - c[1]], z = r[0] * s[1] - r[1] * s[0]; if (Math.abs(z) < 1e-14) return null; const w = [c[0] - a[0], c[1] - a[1]], t = (w[0] * s[1] - w[1] * s[0]) / z, u = (w[0] * r[1] - w[1] * r[0]) / z, E = 1e-7; return t >= -E && t <= 1 + E && u >= -E && u <= 1 + E ? [a[0] + t * r[0], a[1] + t * r[1]] : null; }
/** Base de la vue axonométrique (bibliothèque perspective de TikZ). */
export function vue3d(r, az, el) { const A = az * DEG, E = el * DEG; r.x = [Math.cos(A), -Math.sin(A) * Math.sin(E)]; r.y = [Math.sin(A), Math.cos(A) * Math.sin(E)]; r.z = [0, Math.cos(E)]; }
const lisse01 = ALLURES.lisse;
const tailleTete = w => Math.max(0.72, 0.42 + w * 0.42);
const longueurTete = (f, w) => tailleTete(w) * (f.e || 1) * (f.t === 'B' || f.t === 'T' || f.t === 'H' ? 0 : f.t === 'O' ? 6 : 7 + ((f.d || 1) - 1) * 7.5);
const redresse = (a, incline) => { if (!incline) return a; a = ((a % 360) + 540) % 360 - 180; return a > 90 ? a - 180 : a <= -90 ? a + 180 : a; };
const hache = s => { let h = 5381; for (let i = 0; i < s.length; i++) h = ((h * 33) ^ s.charCodeAt(i)) >>> 0; return h.toString(36); };
const mF = new Map(), memoF = (k, f) => { let v = mF.get(k); if (!v) mF.set(k, (v = f())); return v; };
export { ap, comp, lin, inv, dist, mel, metre, Chemin, ANCRES };
