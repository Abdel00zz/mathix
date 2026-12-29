/* Exécution d'un programme TikZ. Produit une scène indépendante du navigateur :
   { svg, etiquettes, defs, boite, points, ignores }.
   Chaque instruction retient ce qu'elle a lu (variables, points) et ce qu'elle a
   produit : tant que ses entrées ne changent pas, elle n'est pas recalculée. */
/* Le moteur s'écrit en modules, un sujet par fichier :
     etat.js      valeurs de départ, variables, journal des lectures
     textes.js    texte des étiquettes        styles.js   options et styles
     points.js    coordonnées et ancres       chemin.js   un chemin en construction
     trace.js     du chemin à l'image         finition.js pointes, accolades
     ordre.js     ordre de peinture
     noeuds.js    nœuds, matrices, angles */
import { ID, f2, a2, unionBoite } from './geometrie.js';
import { possede, FOURNIS, STYLE, vide, Env, Suivi, greffe } from './etat.js';
import { Chemin } from './chemin.js';
import { compile, ErreurTikz, enClair, DEG } from './expression.js';
import { programme, analyse, options, coupe, nu, liste as decoupeListe } from './lecture.js';
import { repere, reperes, courbe, legende } from './repere.js';
import { ordonne } from './ordre.js';
import { tkzFonctions } from './complements.js';
import { tableau } from './tableau.js';
import { euclide } from './euclide.js';
import { solide } from './espace.js';
import { schema } from './schemas.js';
import { Textes } from './textes.js';
import { Styles } from './styles.js';
import { Points } from './points.js';
import { Trace } from './trace.js';
import { Finition } from './finition.js';
import { Noeuds } from './noeuds.js';

export class Interprete {
  /** options : { palette, mesure(texte, format) → {w,h}, police (px), prefixe } */
  constructor(o) {
    this.pal = o.palette; this.mesure = o.mesure; this.police = o.police || 14; this.prefixe = o.prefixe || 'mt';
    this.memo = new Map(); this.ids = new Map(); this.memoPoints = new Map(); this.derniereBoite = [-1, -1, 1, 1];
    this.stats = { faites: 0, reprises: 0 }; this.poses = new WeakMap();
  }
  /** Ce trait a-t-il toujours eu la même forme ? Un trait qui bouge ne reçoit ni tirets ajustés ni bords calés : il frémirait. */
  immobile(S) {
    if (!this.objet) return true;
    let M = this.poses.get(this.objet); if (!M) this.poses.set(this.objet, (M = [])); const i = this.rang++, q = S[0], z = S.at(-1), c = `${S.length} ${f2(100 * q.p0[0])} ${f2(100 * q.p0[1])} ${f2(100 * z.g.at(-1).p[0])} ${f2(100 * z.g.at(-1).p[1])}`;
    if (M[i] === undefined) M[i] = c; else if (M[i] !== c) M[i] = 0; return M[i] === c;
  }
  /** Épaisseur en pixels. Sous 0,9 px, un trait noir pâlit : seuls les traits voulus très fins descendent plus bas. */
  epais(s) { const w = s.ep * this.px; return s.ep >= 0.35 ? Math.max(w, 0.9) : w; }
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
    this.ligne = 0; this.page = null;
    try { const p = programme(source); if (p.planche) this.boucle = 1; this.bloc(p, this.e0, env); } catch (e) { const x = enClair(e); if (!x.ligne) x.ligne = this.ligne; throw x; }
    const s = this.sortie, b = s.cadre || s.b;
    if (b) this.derniereBoite = b;
    return { svg: ordonne(s.fond.concat(s.g), this.pal.couleur('white')), etiquettes: s.et, defs: s.defs, boite: b, planche: !!this.page, points: this.pts, ignores: [...this.ignores], stats: { ...this.stats } };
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
  compte(n = 1) { if (!((this.budget += n) <= 400000)) throw new ErreurTikz('Figure trop lourde : réduisez les boucles ou le nombre de points.'); }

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
      const o = this.objet, g = this.rang; this.objet = cle; this.rang = 0;
      try { r = calcul(); } finally { this.suivi = parent; this.objet = o; this.rang = g; }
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
        case 'image': this.image(c, e, env); break;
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
  /** Une image parmi d'autres : mesurée d'abord, puis dessinée à sa place ; les images vont à la ligne au bord de la page. */
  image(c, e, env) {
    const pose = m => this.isole(() => { const w = env.enfant(); this.bloc(c.corps, this.applique(c.o, { ...e, m }, w), w); }), k = this.k, avant = new Map(this.pts), r = pose(ID), b = r.cadre || r.b, f = (this.page = this.page || { x: 0, y: 0, h: 0 });
    if (!b) return;
    const l = b[2] - b[0], h = b[3] - b[1], marge = 0.5 * k, L = this.largeur ? this.largeur - 14 : 17 * k;
    if (f.x && f.x + l > L) { f.x = 0; f.y += f.h + marge; f.h = 0; }
    const d = [(f.x - b[0]) / k, -(f.y - b[1]) / k], apres = this.pts;
    // Un point nommé se retient dans le repère de son image : la suivante le retrouve à la même place chez elle.
    for (const [n, x] of avant) if (x && x.p) avant.set(n, { ...x, p: [x.p[0] + d[0], x.p[1] + d[1]] });
    let q = r;
    if (Math.hypot(...d) > 1e-6) { this.pts = avant; q = pose([1, 0, 0, 1, ...d]); this.pts = apres; }
    q.cadre = null; q.b = [f.x, f.y, f.x + l, f.y + h];
    f.x += l + marge; f.h = Math.max(f.h, h);
    this.verse(q);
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
}

greffe(Interprete, Textes, Styles, Points, Trace, Finition, Noeuds);
