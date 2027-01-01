/* L'état du dessin : valeurs connues de TikZ, style de départ, variables, journal des lectures. */
import { ALLURES } from './animation.js';

export const possede = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
export const EPAISSEURS = { 'ultra thin': 0.1, 'very thin': 0.2, thin: 0.4, semithick: 0.6, thick: 0.8, 'very thick': 1.2, 'ultra thick': 1.6 };
export const TIRETS = { solid: null, dashed: [3, 3], 'densely dashed': [3, 2], 'loosely dashed': [3, 6], dotted: [0, 2], 'densely dotted': [0, 1.2], 'loosely dotted': [0, 4], dashdotted: [3, 2, 0, 2], 'dash dot': [3, 2, 0, 2], 'dash dot dot': [3, 2, 0, 2, 0, 2], 'densely dashdotted': [3, 1, 0, 1], 'loosely dashdotted': [3, 4, 0, 4], dashdotdotted: [3, 2, 0, 2, 0, 2], 'densely dashdotdotted': [3, 1, 0, 1, 0, 1], 'loosely dashdotdotted': [3, 4, 0, 4, 0, 4] };
export const POSITIONS = { above: [0, 1], below: [0, -1], left: [-1, 0], right: [1, 0], 'above left': [-1, 1], 'above right': [1, 1], 'below left': [-1, -1], 'below right': [1, -1] };
export const ANCRES = { center: [0, 0], north: [0, 1], south: [0, -1], east: [1, 0], west: [-1, 0], 'north east': [1, 1], 'north west': [-1, 1], 'south east': [1, -1], 'south west': [-1, -1], base: [0, -0.4], mid: [0, 0], 'base west': [-1, -0.4], 'base east': [1, -0.4], text: [0, 0], 'mid east': [1, 0], 'mid west': [-1, 0] };
export const SUR = { midway: 0.5, 'near start': 0.25, 'near end': 0.75, 'very near start': 0.125, 'very near end': 0.875, 'at start': 0, 'at end': 1 };
export const FORMES = new Set(['circle', 'rectangle', 'ellipse', 'diamond', 'regular polygon', 'star', 'rounded rectangle', 'cross out', 'coordinate', 'trapezium', 'isosceles triangle', 'cylinder', 'cloud', 'signal']);
export const POLICES = { tiny: 0.55, scriptsize: 0.72, footnotesize: 0.82, small: 0.91, normalsize: 1, large: 1.2, Large: 1.42, LARGE: 1.7, huge: 2, Huge: 2.4 };
/* clés lues ailleurs ou sans effet à l'écran */
export const MUETTES = new Set(['baseline', 'remember picture', 'overlay', 'x radius', 'line join', 'behind path', 'compat', 'use Hobby shortcut', 'intersect', 'sort by', 'every axis/.append style', 'text height', 'text depth', 'line join', 'miter limit', 'nodes in empty cells', 'very on top', 'shape border rotate', 'delimiter/.style', 'trim left', 'trim right', 'name prefix', 'fixed relative']);
/* options des courbes de pgfplots, gardées telles quelles pour repere.js */
export const TRACES = new Set(('surf|mesh|scatter|contour gnuplot|contour filled|contour lua|contour|patch|shader|samples y|domain y|y domain|variable y|z buffer|quiver|bar shift|bar width|nodes near coords|error bars/.cd|x dir|y dir|x explicit|y explicit|error bar style|error mark|error mark options|x fixed|y fixed|x fixed relative|y fixed relative|restrict y to domain|restrict x to domain|restrict z to domain|area legend|forget plot|faceted color|colormap name|xbar|ybar interval|ybar stacked|xbar stacked').split('|'));
/* styles que les bibliothèques de TikZ fournissent tout faits ; un \tikzset les remplace */
export const FOURNIS = { '/help lines': 'gray!45,very thin', '/state': 'draw,circle,minimum size=2.2em', '/state with output': 'circle split,draw,minimum size=2.5em', '/accepting': 'double,double distance=1.4pt', '/concept': 'draw=none,circle,fill=concept color,text=white,align=center,minimum size=\\mtconcept' };
export const STYLE = Object.freeze({ ep: 0.4, trait: null, fond: null, txt: null, col: null, op: 1, of: null, od: null, ot: null, tir: null, fl: null, rc: 0, motif: null, mcol: null, g1: null, g2: null, gm: null, gd: null, ga: 0, er: 0, cap: null, join: null, dbl: null, sg: 0, sd: 0, defFl: 'T', calque: null, fad: null });
export const lisse01 = ALLURES.lisse;
/** Les traits que l'affichage pose sur des pixels entiers, et leurs pointes : { fixe, fut }, le fût étant le trait que suit une pointe. */
export const NET = new WeakMap();
export const tailleTete = w => Math.max(0.72, 0.44 + w * 0.38);
/** Le module de la pointe « -> » de TikZ : 0,28 pt + 0,3 fois l'épaisseur. Ses ailes s'ouvrent de 4 modules et reculent de 3,75. */
export const moduleTete = w => 0.37 + 0.3 * w;
export const longueurTete = (f, w) => (f.t === 'T' ? (0.4 * w + 0.75 * moduleTete(w)) * (f.e || 1) + ((f.d || 1) - 1) * 3 * moduleTete(w) : 0) + tailleTete(w) * (f.e || 1) * (f.t === 'B' || f.t === 'T' ? 0 : f.t === 'H' ? 4.2 : f.t === 'O' ? 6 : 7 + ((f.d || 1) - 1) * 7.5) + (f.t === 'H' ? w / 2 : 0);
export const redresse = (a, incline) => { if (!incline) return a; a = ((a % 360) + 540) % 360 - 180; return a > 90 ? a - 180 : a <= -90 ? a + 180 : a; };
export const hache = s => { let h = 5381; for (let i = 0; i < s.length; i++) h = ((h * 33) ^ s.charCodeAt(i)) >>> 0; return h.toString(36); };
const mF = new Map();
export const memoF = (k, f) => { let v = mF.get(k); if (!v) mF.set(k, (v = f())); return v; };

/* ---------- environnement de lecture des variables ---------- */
export class Env {
  constructor(it, v, radians = false) { this.it = it; this.v = v; this.radians = radians; }
  enfant() { return new Env(this.it, Object.create(this.v), this.radians); }
  lire(n) { return this.it.lisVar(this.v, n); }
  fonction(n) { return this.it.lisVar(this.v, 'f(' + n); }
  alea() { return this.it.alea(); }
  /** width("…") de pgfmath : la largeur d'un texte, en points de TeX. */
  largeur(t) { const { it } = this; return it.mesure(it.texte(t, this), { taille: it.police }).w / it.px; }
  impossible(message) { this.it.impossible?.(message); }
}

/* Journal des lectures et des écritures d'une instruction. */
export class Suivi {
  constructor(base) { this.base = base; this.dv = new Map(); this.dp = new Map(); this.ev = []; this.ep = new Map(); }
  valide(v, pts) {
    for (const [n, x] of this.dv) if (v[n] !== x) return false;
    for (const [n, x] of this.dp) if (pts.get(n) !== x) return false;
    return true;
  }
}


/** Une sortie vide : traits, étiquettes, définitions, fond, boîte. */
export const vide = () => ({ g: [], et: [], defs: [], fond: [], b: null, cadre: null });

/** Ajoute à une classe les méthodes d'autres classes : le moteur s'écrit en modules, il reste un seul objet. */
export function greffe(C, ...morceaux) {
  for (const M of morceaux) for (const n of Object.getOwnPropertyNames(M.prototype)) {
    if (n === 'constructor') continue;
    if (Object.hasOwn(C.prototype, n)) throw new Error(`Méthode écrite deux fois : ${n}`);
    Object.defineProperty(C.prototype, n, Object.getOwnPropertyDescriptor(M.prototype, n));
  }
}
