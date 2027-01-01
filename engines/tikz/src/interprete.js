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
import { ID, PT, ap, inv, f2, a2, unionBoite } from './geometrie.js';
import { Fondus } from './fondus.js';
import { possede, FOURNIS, STYLE, vide, Env, Suivi, greffe, memoF } from './etat.js';
import { Chemin } from './chemin.js';
import { compile, entier, nomCalcule, ErreurTikz, enClair, DEG } from './expression.js';
import { regleCircuit } from './circuits.js';
import { programme, suite, reprend, analyse, options, coupe, nu, termes, coordonnee, liste as decoupeListe } from './lecture.js';
import { arguments_, developpe } from './macros.js';
import { ecran, axes, tourne, transforme } from './repere3d.js';
import { anglePgf } from './pgf.js';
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

const COURANTES = 'draw fill filldraw path node coordinate clip shade shadedraw pic matrix foreach begin end def newcommand tikzset pgfmathsetmacro definecolor colorlet addplot legend graph tikzmath repere courbe tkzTabInit tkzTabLine tkzTabVar solide arbre'.split(' ');
/* Nombre de lettres à changer, ajouter, ôter ou échanger pour passer d'un mot à l'autre. */
function ecartMots(a, b) {
  if (Math.abs(a.length - b.length) > 2) return 9;
  const D = Array.from({ length: a.length + 1 }, (_, i) => [i, ...Array(b.length).fill(0)]); for (let j = 1; j <= b.length; j++) D[0][j] = j;
  for (let i = 1; i <= a.length; i++) for (let j = 1; j <= b.length; j++) { D[i][j] = Math.min(D[i - 1][j] + 1, D[i][j - 1] + 1, D[i - 1][j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1)); if (i > 1 && j > 1 && a[i - 1] === b[j - 2] && a[i - 2] === b[j - 1]) D[i][j] = Math.min(D[i][j], D[i - 2][j - 2] + 1); }
  return D[a.length][b.length];
}
// Sans page hôte, les ancres suivent le format de la classe du document.
// Les dimensions explicites fournies par le lecteur restent prioritaires.
const FORMATS = {
  a3paper: [29.7, 42], a4paper: [21, 29.7], a5paper: [14.8, 21],
  letterpaper: [21.59, 27.94], legalpaper: [21.59, 35.56], b5paper: [17.6, 25],
};
function papier(source) {
  if (!/current page|\\(?:paperwidth|paperheight|textwidth|linewidth|columnwidth)\b/.test(source)) return null;
  const options = [...source.matchAll(/\\(?:documentclass|usepackage)\s*\[([^\]]*)\]\s*\{([^}]+)\}/g)]
    .filter(m => m[0].startsWith('\\documentclass') || m[2] === 'geometry')
    .map(m => m[1]).join(',');
  const format = options.match(/\b(?:a[345]|b5|letter|legal)paper\b/g)?.at(-1) || 'letterpaper';
  let [w, h] = FORMATS[format];
  if (/\blandscape\b/.test(options)) [w, h] = [h, w];
  const largeur = /\b12pt\b/.test(options) ? '390pt' : /\b11pt\b/.test(options) ? '360pt' : '345pt';
  return { paperwidth: w + 'cm', paperheight: h + 'cm', textwidth: largeur, linewidth: largeur, columnwidth: largeur };
}

export class Interprete {
  /** options : { palette, mesure(texte, format) → {w,h}, police (px), prefixe } */
  constructor(o) {
    this.pal = o.palette; this.mesure = o.mesure; this.police = o.police || 14; this.prefixe = o.prefixe || 'mt';
    this.memo = new Map(); this.ids = new Map(); this.memoPoints = new Map(); this.derniereBoite = [-1, -1, 1, 1];
    this.stats = { faites: 0, reprises: 0 }; this.poses = new WeakMap();
  }
  /** Ce trait a-t-il toujours eu la même place ? 0 : ses bouts bougent ; 1 : ses bouts restent, sa forme change ; 2 : rien ne bouge.
      Un trait qui bouge ne reçoit ni tirets ajustés (il faut 2) ni bords calés (il faut 1) : il frémirait. */
  immobile(S) {
    if (!this.objet) return 2;
    let M = this.poses.get(this.objet), h = 0; if (!M) this.poses.set(this.objet, (M = [])); const i = this.rang++, q = S[0], z = S.at(-1), c = `${S.length} ${f2(100 * q.p0[0])} ${f2(100 * q.p0[1])} ${f2(100 * z.g.at(-1).p[0])} ${f2(100 * z.g.at(-1).p[1])}`;
    for (const { g } of S) for (const { c1, p } of g) h = 0.97 * h + p[0] + 1.7 * p[1] + (c1 ? 2.3 * c1[0] + 2.9 * c1[1] : 0);
    h = f2(100 * h); const m = (M[i] ??= { c, h, n: 2 }); return (m.n = m.c !== c ? 0 : m.h !== h ? Math.min(m.n, 1) : m.n);
  }
  /** Épaisseur en pixels. Sous 0,9 px, un trait noir pâlit : seuls les filets, sous 0,35 pt, descendent plus bas, en proportion. */
  epais(s) { return Math.max(s.ep * this.px, 0.9 * Math.min(1, s.ep / 0.35)); }
  get px() { return this.police * 0.0964; } /* 1 pt de TeX en pixels */
  oublie() { this.memo.clear(); }

  /** Exécute le programme. e : { k (px par cm), variables, points, graine, verrou } */
  rend(source, { k, variables = {}, points = {}, graine = 1 }) {
    if (this.source !== source || !this.ignores) this.ignores = new Set(); /* gardées d’une image à l’autre : une instruction reprise de mémoire ne les signale plus */
    if (k !== this.k || this.source !== source) { this.memo.clear(); this.k = k; this.source = source; }
    this.racine = Object.assign(Object.create(null), FOURNIS, papier(source), variables);
    this.verrou = variables;
    this.pts = new Map(); this.suivi = null; this.boucle = 0; this.budget = 0; this.appels = 0; this.compteurs = new Map(); this.profondeur = 0;
    this.stats.faites = this.stats.reprises = 0;
    for (const n in points) {
      const ey = this.ey || 1, c = ey === 1 ? points[n] : [points[n][0], points[n][1] * ey], d = this.memoPoints.get(n);
      const q = d && d.p[0] === c[0] && d.p[1] === c[1] ? d : { p: [c[0], c[1]], b: null };
      this.memoPoints.set(n, q); this.pts.set(n, q);
    }
    this.pts.set('§alea', graine >>> 0 || 1);
    const env = new Env(this, this.racine);
    if (!this.e0 || this.e0pal !== this.pal || this.e0.y[1] !== (this.ey || 1)) { this.e0pal = this.pal; const noir = this.pal.couleur('black'); this.e0 = { m: ID, x: [1, 0], y: [0, this.ey || 1], z: [-0.385, -0.385], s: { ...STYLE, col: noir }, n: {}, niv: 0, ax: null }; }
    this.sortie = vide();
    this.ligne = 0; this.page = null; this.nomPic = '';
    this.fautes = [];
    try { const p = programme(source, this.tolerant); reprend(p); if (p.fautes) this.fautes.push(...p.fautes); if (p.planche) this.boucle = 1; this.bloc(p, this.e0, env); } catch (e) { const x = enClair(e); if (!x.ligne) x.ligne = this.ligne; throw x; }
    const s = this.sortie, b = s.cadre || s.b;
    if (b) this.derniereBoite = b;
    return { svg: ordonne(s.fond.concat(s.g), this.pal.couleur('white')), etiquettes: s.et, defs: s.defs, boite: b, planche: !!this.page, points: this.pts, prises: s.prises || [], images: s.images || [], ignores: [...this.ignores], fautes: this.fautes, stats: { ...this.stats } };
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
  /* Dans \pic (A) {…}, le nœud (-bas) s'appelle A-bas. */
  lisPoint(n) {
    if (this.nomPic && n[0] !== '§') { const x = this.lisNomme(this.nomPic + n); if (x) return x; }
    return this.lisNomme(n);
  }
  lisNomme(n) {
    const x = this.pts.get(n), s = this.suivi;
    if (s && !s.ep.has(n) && !s.dp.has(n)) s.dp.set(n, x);
    return x;
  }
  ecrisPoint(n, x) { if (this.nomPic && n[0] !== '§') n = this.nomPic + n; this.pts.set(n, x); if (this.suivi) this.suivi.ep.set(n, x); }
  alea() { /* mulberry32 : même graine, même figure */
    let a = this.lisPoint('§alea');
    a = (a + 0x6D2B79F5) | 0; this.ecrisPoint('§alea', a);
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  }
  compte(n = 1) { if (!((this.budget += n) <= 400000)) throw Object.assign(new ErreurTikz('Figure trop lourde : réduisez les boucles ou le nombre de points.'), { arret: true }); }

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
  isole(f) { const p = this.sortie, s = this.sortie = vide(); s.dessous = p; try { f(); return this.sortie; } finally { s.dessous = null; this.sortie = p; } }
  verse(r, sansBoite) {
    const s = this.sortie;
    if (r.g.length) s.g.push(r.noeud || (r.noeud = r.g.length === 1 ? r.g[0] : { t: 'g', a: {}, e: r.g }));
    if (r.et.length) s.et.push(...r.et);
    if (r.defs.length) s.defs.push(...r.defs);
    if (r.fond.length) s.fond.push(...r.fond);
    if (!sansBoite) s.b = unionBoite(s.b, r.b);
    if (r.cadre) s.cadre = r.cadre;
    if (r.cotes) (s.cotes = s.cotes || []).push(...r.cotes);
    if (r.prises) (s.prises = s.prises || []).push(...r.prises);
    if (r.images) (s.images = s.images || []).push(...r.images);
  }
  /** L'option « touche » ou « tuile » vient d'être posée ici : tout ce que contient la sortie est la zone que l'élève prend. */
  saisit(f, e) {
    const q = f.s.prise, s = this.sortie; if (!q || q === e.s.prise || !s.b || f.s.op === 0) return;
    (s.prises = s.prises || []).unshift({ ...q, g: s.g.slice(), et: s.et.slice(), b: s.b });
  }
  id(cle) { let i = this.ids.get(cle); if (!i) { i = this.ids.size + 1; this.ids.set(cle, i); } const n = (this.compteurs.get(i) || 0) + 1; this.compteurs.set(i, n); return `${this.prefixe}-${i}-${n}`; }

  /* ---------- instructions ---------- */
  /** Les instructions d'un bloc. En lecture tolérante, une instruction fautive est notée, sautée, et la suite se dessine. */
  bloc(L, e, env) {
    if (!this.tolerant) return this.executeBloc(L, e, env);
    const r = { L, i: 0, e, pile: [], ouverts: 0 }, racine = this.sortie;
    for (;;) {
      const p = this.profondeur, b = this.boucle; r.sortie = this.sortie;
      try { return this.executeBloc(L, e, env, r, racine); } catch (x) {
        if (x.arret) throw x;
        const c = enClair(x), l = c.ligne || this.ligne;
        if (this.fautes.length < 60 && !this.fautes.some(f => f.ligne === l && f.message === c.message)) this.fautes.push({ ligne: l, message: c.message });
        this.profondeur = p; this.boucle = b; this.sortie = r.sortie; r.i++;
      }
    }
  }
  executeBloc(L, e, env, reprise = null, depart = null) {
    if (++this.profondeur > 60) throw new ErreurTikz('Appels imbriqués trop profonds.');
    const racine = depart || this.sortie, pile = reprise ? reprise.pile : [];
    let ouverts = reprise ? reprise.ouverts : 0;
    if (reprise) ({ L, e } = reprise);
    for (let i = reprise ? reprise.i : 0; i < L.length || pile.length; i++) {
      if (reprise) Object.assign(reprise, { L, i, e, ouverts, sortie: this.sortie });
      if (i >= L.length) { ({ L, i } = pile.pop()); continue; }
      const c = L[i];
      if (c.ou) this.ligne = c.ou;
      this.compte();
      switch (c.c) {
        case 'reglages': e = this.memorise(c, e, env, () => this.applique(c.o, e, env)); break;
        case 'def': { const n = c.calcule ? nomCalcule(c.calcule, env) : c.n; this[c.g ? 'ecrisGlobal' : 'ecrisVar'](env, n, this.definition(c, n, env)); if (!c.g && this.lisVar(env.v, '\\' + n)) this.ecrisVar(env, '\\' + n, undefined); break; }
        case 'calcul': { const v = compile(c.v)(env); this[c.g ? 'ecrisGlobal' : 'ecrisVar'](env, c.n, c.entier && typeof v === 'number' ? entier(v) : v); if (c.bascule) { this.ecrisVar(env, c.bascule + 'true', `\\pgfmathsetmacro\\${c.n}{1}`); this.ecrisVar(env, c.bascule + 'false', `\\pgfmathsetmacro\\${c.n}{0}`); } break; }
        case 'circuit': for (const [k, x] of options(c.v)) regleCircuit(this, env, k, x); break;
        case 'graine': this.ecrisPoint('§alea', Math.trunc(compile(c.v)(env)) >>> 0 || 1); break;
        case 'macro': this[c.g ? 'ecrisGlobal' : 'ecrisVar'](env, '\\' + (c.calcule ? nomCalcule(c.calcule, env) : c.n), c); break;
        case 'egale': { const m = this.lisVar(env.v, '\\' + c.b), ecris = c.g ? 'ecrisGlobal' : 'ecrisVar'; if (m) this[ecris](env, '\\' + c.n, m); else { const v = this.lisVar(env.v, c.b); this[ecris](env, c.n, v === undefined ? '\\' + c.b : v); } break; }
        case 'liste': { const l = coupe(this.subst(c.v, env), ',').map(x => x.trim()); this.ecrisVar(env, c.n, `{${l.map(x => (/^[-+.\d]/.test(x) ? x : `"${x}"`)).join(',')}}`); this.ecrisVar(env, c.n + '§1', 1); this.ecrisVar(env, c.n + 'len', l.length); break; }
        case 'suite': e = this.bloc(c.corps, e, env, true); break;
        case 'ignore': this.ignores.add(c.n); break;
        case 'tourne': tourne(this, c, env); break;
        case 'transforme': transforme(this, c, env); break;
        case 'pgf': anglePgf(this, c, e, env); break;
        case 'couleur': this.pal.definis(this.subst(c.n, env), c.m, c.v.includes('\\') ? coupe(this.subst(c.v, env), ',').map(x => (c.m === 'HTML' ? x : compile(x)(env))).join(',') : c.v); break;
        case 'fondu': this.definisFondu(c, env); break;
        case 'nuancier': this.ecrisVar(env, '§nuance ' + c.n, { genre: c.genre, l: [...c.v.matchAll(/(color|rgb|gray)\s*\(([^)]*)\)\s*=\s*\(([^)]*)\)/g)].map(m => [compile(m[2])(env), m[1] === 'color' ? m[3].trim() : `{rgb,1:red,${m[3].split(',')[0]};green,${m[3].split(',')[1] ?? m[3]};blue,${m[3].split(',')[2] ?? m[3]}}`]) }); break;
        case 'systeme': this.ecrisVar(env, '§systeme ' + c.n, c.v); break;
        case 'scrute': { const q = ap(inv(e.m), this.coord(coordonnee(nu(this.subst(c.v, env)).trim().replace(/^\(|\)$/g, '')), e, env).p); this.ecrisVar(env, 'pgf@x', `${q[0] / PT}pt`); this.ecrisVar(env, 'pgf@y', `${q[1] / PT}pt`); break; }
        case 'pointmath': { const p = this.calc(termes(c.v), e, env), q = ap(inv(e.m), p); this.ecrisVar(env, c.n, `{${q[0]}cm},{${q[1]}cm}`); this.ecrisVar(env, c.n + 'x', q[0] / PT); this.ecrisVar(env, c.n + 'y', q[1] / PT); break; }
        case 'alias': { const q = this.pal.couleur(this.subst(c.v, env)); if (q) this.pal.definis(this.subst(c.n, env), 'RGB', q.slice(4, -1)); break; }
        case 'fonction': this.ecrisVar(env, 'f(' + c.n, memoF(`${c.n}§${c.v}`, () => (w0, a) => { /* plusieurs calculs et des tests, puis \pgfmathresult */
          const w = w0.enfant(); a.forEach((x, i) => { w.v['mt' + 'abcdefghi'[i]] = x; });
          w0.it.bloc(suite(c.v), w0.it.e0, w); const r = w.lire('pgfmathresult'); return typeof r === 'number' ? r : compile(String(r))(w);
        })); break;
        case 'styles': { const q = this.enTete, r = this.memorise(c, e, env, () => { this.enTete = []; const r = this.applique(c.v, e, env); return [r, this.enTete]; }); this.enTete = q; e = r[0]; for (const z of r[1]) this.verse(z); break; }
        case 'si': this.bloc(this.vrai(c, env) ? c.oui : c.non, e, env); break;
        case 'boucle': this.boucle++; try { for (let i = 0; ; i++) { if (i > 5000) throw new ErreurTikz('Boucle sans fin : sa condition reste vraie.'); this.bloc(c.avant, e, env); if (!this.vrai(c, env)) break; this.bloc(c.apres, e, env); } } finally { this.boucle--; } break;
        case 'vue': { const a = this.num(c.a, env), b = this.num(c.b, env); this.ecrisVar(env, 'tdplotmaintheta', a); this.ecrisVar(env, 'tdplotmainphi', b); this.ecrisVar(env, '/tdplot_main_coords', axes(ecran(a, b))); tourne(this, { a: '0', b: '0', g: '0' }, env); break; }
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
            this.sortie = { ...vide(), g: n.e, et: p.et, defs: p.defs, fond: p.fond, parent: p, dessous: p, decoupe: r.b, decoupeD: r.g, coupe: n.a['clip-path'] };
          } else this.verse(this.memorise(c, e, env, () => this.isole(() => this.saisit(this.chemin(c.p, e, env, c.cmd).e, e))));
          break;
        case 'pour': this.verse(this.memorise(c, e, env, () => this.isole(() => { this.boucle++; try { this.pour(c, env, w => this.bloc(c.corps, e, w)); } finally { this.boucle--; } }))); break;
        case 'appel': {
          const m = this.lisVar(env.v, '\\' + c.n); let t;
          if (m) { const a = c.connu && m.m.l.length === c.a.length ? c.a : (L => { const q = arguments_(L, m.m, c.n); c.reste = L.s.slice(L.i); return q; })({ s: c.brut ?? c.a.map(x => `{${x}}`).join('') + (c.fin || ''), i: 0 }); t = developpe(m.v, a) + (c.fin ?? c.reste ?? ''); } else {
            const v = this.lisVar(env.v, c.n);
            if (v === undefined) throw new ErreurTikz(`Commande non prise en charge : \\${c.n}${this.propose(c.n, env)}`);
            t = v + (c.fin ?? c.brut ?? ''); if (/^[-+.\d\s]*$/.test(t)) break;
          }
          const p = suite(t);
          /* Comme en TeX, ce qu'une commande définit ou règle vaut encore après elle. */
          if (p.some(x => x.c === 'reglages' || x.c === 'styles' || x.c === 'suite' || (x.c === 'trace' && x.cmd === 'clip'))) { if (++this.appels > 4000) throw new ErreurTikz('Appels imbriqués trop profonds.'); pile.push({ L, i }); L = p; i = -1; break; }
          this.verse(this.memorise(c, e, env, () => this.isole(() => this.bloc(p, e, env)))); break;
        }
        case 'scope': this.verse(this.memorise(c, e, env, () => this.isole(() => {
          const cle = c.oc || (c.oc = {}), w = env.enfant(); let f = c.o ? this.memorise(cle, e, w, () => this.applique(c.o, e, w)) : e;
          if (f.fads) { const q = f.fads; f = { ...f, fads: null }; this.avecFondu(q, w, () => this.bloc(c.corps, f, w)); return; }
          if (c.calque || f.s.calque) { const r = this.isole(() => this.bloc(c.corps, f, w)); if ((c.calque || f.s.calque) === 'background') { this.sortie.fond.push(...r.fond, ...r.g); this.sortie.et.push(...r.et); this.sortie.defs.push(...r.defs); this.sortie.b = r.b; if (r.images) (this.sortie.images = this.sortie.images || []).push(...r.images); if (r.prises) (this.sortie.prises = this.sortie.prises || []).push(...r.prises); } else this.verse(r); } else this.bloc(c.corps, f, w);
          this.saisit(f, e);
          if (c.horsCadre) this.sortie.b = null; // pgfinterruptboundingbox : ce dessin n'agrandit pas l'image
        }))); break;
        case 'repere': this.verse(this.memorise(c, e, env, () => this.isole(() => repere(this, c, e, env.enfant())))); break;
        case 'courbe': courbe(this, c, e, env); break;
        case 'matrice': this.verse(this.memorise(c, e, env, () => this.isole(() => this.matrice(c, e, env)))); break;
        case 'tab': tableau(this, c, e, env); break;
        case 'solide': case 'schema': {
          const m = this.lisVar(env.v, '\\' + c.n); if (m) { const p = suite(developpe(m.v, c.a)); this.verse(this.memorise(c, e, env, () => this.isole(() => this.bloc(p, e, env.enfant())))); break; } /* l'auteur a défini sa propre commande */
          this.verse(this.memorise(c, e, env, () => this.isole(() => (c.c === 'solide' ? solide : schema)(this, c, e, env)))); break;
        }
        case 'euclide': { const g = tkzFonctions(this, c, env); if (g !== null) { if (g) { if (c.genere !== g) { c.genere = g; c.prog = analyse(g); } this.bloc(c.prog, e, env); } break; } const f = () => euclide(this, c, e, env); if (/^tkz(?:Draw|Fill|Mark|Label|Auto)/.test(c.n)) this.verse(this.memorise(c, e, env, () => this.isole(f))); else if (c.n === 'tkzDefPoint') this.verse(this.isole(f)); else f(); break; }
        default: throw new ErreurTikz(`Instruction inconnue : ${c.c}`);
      }
    }
    while (ouverts--) { const s = this.sortie, p = s.parent; if (s.images) (p.images = p.images || []).push(...s.images.map(q => ({ ...q, coupes: [...(q.coupes || []), s.decoupeD] }))); if (s.prises) (p.prises = p.prises || []).push(...s.prises.map(q => ({ ...q, g: [{ t: 'g', a: { 'clip-path': s.coupe }, e: q.g }] }))); p.b = unionBoite(p.b, s.b && s.decoupe ? [Math.max(s.b[0], s.decoupe[0]), Math.max(s.b[1], s.decoupe[1]), Math.min(s.b[2], s.decoupe[2]), Math.min(s.b[3], s.decoupe[3])] : s.b); if (s.cadre) p.cadre = s.cadre; this.sortie = p; }
    this.sortie = racine; this.profondeur--; return e;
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
  /** « \\drwa » → « Vouliez-vous écrire \\draw ? » */
  propose(n, env) {
    const L = [...COURANTES]; for (const k in env.v) if (/^\\?[A-Za-z]{3,}$/.test(k)) L.push(k.replace('\\', ''));
    const p = L.map(k => [ecartMots(n, k), k]).filter(([d, k]) => d > 0 && d <= (k.length > 5 ? 2 : 1)).sort((a, b) => a[0] - b[0])[0];
    return p ? `. Vouliez-vous écrire \\${p[1]} ?` : '';
  }
  vrai(c, env) {
    if (c.defini !== undefined) return this.lisVar(env.v, c.defini) !== undefined || !!this.lisVar(env.v, '\\' + c.defini);
    if (c.egaux?.length) { env = env.enfant(); c.egaux.forEach(([a, b], i) => { env.v['mtegal' + 'abcdefghij'[i]] = +(this.subst(a, env).trim() === this.subst(b, env).trim()); }); }
    return c.egal ? this.subst(c.egal[0], env).trim() === this.subst(c.egal[1], env).trim() : compile(c.test)(env);
  }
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
    const t = s.trim().replace(/\\the(?=\\pgf@[xy](?![A-Za-z@]))/g, '');
    if (/^-?(\d+\.?\d*|\.\d+)$/.test(t)) return +t;
    if (/\\if(?:num|odd|dim)(?![A-Za-z])/.test(t)) { const r = this.subst(this.calculs(t, env)[0], env).trim(); if (!/\\if/.test(r)) return r; } /* \edef\c{\ifodd\i rouge\else bleu\fi} */
    return this.subst(t, env);
  }
  suitePgf(t) { return suite(t); }
  /** \\def garde son texte tel quel : il se développera à l'usage. \\edef, ou un texte qui se cite lui-même, se développe tout de suite. */
  definition(c, n, env) {
    const t = c.v.trim();
    if (!c.e && t.includes('\\') && !new RegExp(`\\\\${n}(?![A-Za-z@])`).test(t)) return t;
    return this.reduit(t, env);
  }
  pour(c, env, corps) {
    if (c.elements) { const v = String(env.lire(c.elements) ?? ''); c = { ...c, liste: decoupeListe(nu(v).replace(/"/g, '')) }; }
    let l = c.liste.l;
    if (!l) { const v = env.lire(c.liste.brut.trim().slice(1)); if (v === undefined) throw new ErreurTikz(`Variable inconnue : ${c.liste.brut}`); if (!String(v).trim()) return; /* une équation sans solution : rien à dessiner */ l = decoupeListe(String(v)).l; }
    const it = this.deplie(l, env);
    let k = c.depuis === undefined || c.depuis === null ? 0 : compile(c.depuis)(env) - 1;
    const garde = c.retient.map(x => (x.i === undefined ? undefined : /^[-\d.\s\\(]/.test(x.i) ? (/\\/.test(x.i) && c.v.some(n => new RegExp(`\\\\${n}(?![A-Za-z@])`).test(x.i)) ? { tard: x.i } : compile(x.i)(env)) : x.i)); /* « initially \x/2 » attend le premier élément */
    for (let z of it) {
      this.compte(); if (c.calcule && typeof z !== 'number') z = compile(z)(env);
      const w = c.ouverte ? env : env.enfant();
      c.retient.forEach((x, i) => { w.v[x.b] = garde[i]; });
      if (typeof z === 'number') { for (const n of c.v) w.v[n] = z; }
      else {
        const q = c.v.length > 1 ? coupe(z, '/') : [z];
        c.v.forEach((n, j) => { const t = nu(this.subst(q[j] ?? q[q.length - 1], env)); w.v[n] = /^-?(\d+\.?\d*|\.\d+)$/.test(t) ? +t : t; });
      }
      c.retient.forEach((x, i) => { if (garde[i]?.tard) w.v[x.b] = compile(garde[i].tard)(w); });
      k++;
      if (c.compte) w.v[c.compte] = k;
      for (const x of c.evalue) w.v[x.a] = compile(x.f)(w);
      if (c.avant?.length) this.bloc(c.avant, this.e0, w);
      corps(w);
      c.retient.forEach((x, i) => { garde[i] = w.v[x.a]; });
    }
  }
  /** Développe « 0,30,...,180 », « a,b,...,e » et « 2^1,2^...,2^5 » : ce qui entoure les points de suspension entoure aussi chaque terme. */
  deplie(l, env) {
    const entre = (s, [av, ap]) => (s !== undefined && s.length > av.length + ap.length && s.startsWith(av) && s.endsWith(ap) ? s.slice(av.length, s.length - ap.length) : undefined);
    let bords = ['', '']; const i = l.findIndex((x, j) => { if (x === '...') return true; const k = x.indexOf('...'), q = [x.slice(0, k), x.slice(k + 3)]; if (k < 0 || !j || entre(l[j - 1], q) === undefined || entre(l[j + 1], q) === undefined) return false; bords = q; return true; });
    if (i < 0) return l;
    const terme = j => entre(l[j], bords) ?? l[j], [A, B, C] = [terme(i - 1), terme(i + 1), i > 1 ? terme(i - 2) : undefined], V = [A, B, ...(C === undefined ? [] : [C])], pose = x => (bords[0] || bords[1] ? bords[0] + x + bords[1] : x);
    /* des lettres, sauf si l'auteur leur a donné une valeur à toutes */
    if ((V.every(x => /^[a-z]$/.test(x)) || V.every(x => /^[A-Z]$/.test(x))) && V.some(x => env.lire(x) === undefined)) {
      const [a, b, c] = V.map(x => x.charCodeAt(0)), pas = c === undefined ? Math.sign(b - a) || 1 : a - c, r = l.slice(0, i - 1);
      if (pas) for (let j = a; (b - j) * pas >= 0; j += pas) r.push(pose(String.fromCharCode(j)));
      return r.concat(this.deplie(l.slice(i + 2), env));
    }
    const val = s => compile(nu(s))(env), a = val(A), b = val(B), avant = C === undefined ? null : val(C);
    const pas = avant === null ? (b >= a ? 1 : -1) : a - avant, r = l.slice(0, i - 1).map(x => x);
    if (!pas || !isFinite(pas) || !isFinite(b)) return l.filter(x => x !== '...');
    const n = Math.floor((b - a) / pas + 1e-6);
    if (n > 20000) throw new ErreurTikz('Boucle \\foreach trop longue.');
    for (let j = 0; j <= n; j++) r.push(pose(+(a + j * pas).toFixed(8)));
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

greffe(Interprete, Textes, Styles, Points, Trace, Finition, Noeuds, Fondus);
