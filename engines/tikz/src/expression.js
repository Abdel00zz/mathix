import { developpe } from './macros.js';
/* Expressions pgfmath compilées en fonctions.
   Une expression n'est analysée qu'une fois : ses macros (\a, \x…) deviennent
   des lectures de variables. Aucune évaluation de code : ni eval, ni Function. */

export class ErreurTikz extends Error {
  constructor(message) { super(message); this.name = 'ErreurTikz'; }
}
/** Une erreur imprévue du programme devient une phrase utile ; l'originale reste dans `cause`. */
export function enClair(e) {
  if (e instanceof ErreurTikz) return e;
  const x = new ErreurTikz(e instanceof RangeError ? 'Une définition s’appelle elle-même.' : 'Instruction incomplète : une valeur ou un point manque.');
  x.cause = e; return x;
}

export const DEG = Math.PI / 180;
/** Unités de longueur, en centimètres. Les dernières sont celles de TeX : pica, point et cicéro Didot, point réduit. */
export const UNITES = { cm: 1, mm: 0.1, pt: 0.0351460, bp: 0.0352778, em: 0.351460, ex: 0.151, in: 2.54, pc: 0.421752, dd: 0.0376065, cc: 0.451278, sp: 0.0351460 / 65536 };

/* ---------- arrondis de la machine ----------
   0,29 × 100 donne 28,999999999999996 et 0,1 + 0,2 dépasse 0,3. Deux nombres que seul cet écart sépare n'en font
   qu'un : les comparaisons, les parties entières et les restes répondent comme à la main. L'écart admis vaut 1e-9 pour
   un nombre ordinaire ; il diminue avec les petits nombres, pour que 3 nanomètres restent distincts de 5. */
const jeu = m => 1e-12 + (m < 1 ? 1e-9 * m : 1e-9) + 1e-14 * m;
const proches = (a, b) => a === b || Math.abs(a - b) < jeu(Math.max(Math.abs(a), Math.abs(b)));
const plancher = x => { const k = Math.round(x); return proches(x, k) ? k + 0 : Math.floor(x); };
const plafond = x => { const k = Math.round(x); return (proches(x, k) ? k : Math.ceil(x)) + 0; };
/** La partie entière au sens de TeX : vers zéro. */
export const entier = x => (x < 0 ? plafond(x) : plancher(x));
/** Au plus proche ; une moitié s'éloigne de zéro : 2,5 → 3 et −2,5 → −3. */
const arrondi = x => { const a = Math.abs(x); if (!(a < 4503599627370496)) return x; const k = plancher(a + 0.5); return x < 0 && k ? -k : k; };
/** v à p chiffres après la virgule, comme à la main : 2,675 → 2,68 alors que la machine le garde un peu trop petit. */
export const aPres = (v, p) => { const m = 10 ** p, a = Math.abs(v) * m; return a < 4503599627370496 ? arrondi(v * m) / m : v; };
/** q tours entiers : rien ne reste. */
const reste = (a, b, r) => { const q = a / b; return proches(q, Math.round(q)) ? 0 : r(q); };

/* ---------- angles ----------
   Un sinus se lit d'abord dans une table des degrés entiers, faite sur un quart de tour : sin 30° vaut 0,5, sin 180° et
   cos 36090° valent 0, tan 90° n'existe pas. */
const QUART = Float64Array.from({ length: 91 }, (_, n) => ({ 30: 0.5, 45: Math.SQRT1_2, 60: Math.sqrt(3) / 2, 90: 1 })[n] ?? Math.sin(n * DEG));
const sinEntier = n => { n %= 360; if (n < 0) n += 360; const m = n > 180 ? n - 180 : n, v = QUART[m > 90 ? 180 - m : m]; return n > 180 ? -v : v; };
/** L'angle est-il un nombre entier de degrés, à un arrondi près ? */
const plein = (a, k) => Math.abs(a - k) < 1e-12 + 1e-15 * Math.abs(k);
const netteté = v => (Math.abs(v) < 1e-15 ? 0 : v), tour = a => (a < 360 && a > -360 ? a : a % 360) * DEG;
/** Sinus, cosinus et tangente d'un angle en degrés. */
export const sinus = a => { const k = Math.round(a); return plein(a, k) ? sinEntier(k) : netteté(Math.sin(tour(a))); };
export const cosinus = a => { const k = Math.round(a); return plein(a, k) ? sinEntier(k + 90) : netteté(Math.cos(tour(a))); };
const tangente = a => { const k = Math.round(a); return plein(a, k) ? sinEntier(k) / sinEntier(k + 90) + 0 : Math.tan(tour(a)); };
/** Des radians aux degrés : π/6 donne 30, et non 30,000000000000004. */
const enDegres = a => { const d = a / DEG, k = Math.round(d); return plein(d, k) ? k + 0 : d; };
const radians = (degres, direct) => a => { const d = a / DEG, k = Math.round(d); return plein(d, k) ? degres(k) : direct(a); };
/** 1,0000000000000002 n'est pas une valeur interdite de l'arc sinus. */
const borne1 = a => (Math.abs(a) > 1 && proches(Math.abs(a), 1) ? Math.sign(a) : a);

const pgcd = (a, b) => { a = Math.abs(Math.round(a)); b = Math.abs(Math.round(b)); while (b) [a, b] = [b, a % b]; return a; };
/** `e` : là où le calcul se fait. Une figure qui bouge note la faute et garde le produit des entiers jusqu'à n ; ailleurs, le calcul s'arrête. */
const factorielle = (n, e) => {
  const k = Math.round(n); if (n !== n) return n;
  if (k >= 0 && proches(n, k)) n = k; else { const m = `La factorielle attend un entier positif ou nul, et non ${String(+n.toFixed(6)).replace('.', ',')}.`; if (e?.impossible) e.impossible(m); else throw new ErreurTikz(m); }
  let r = 1; for (let i = 2; i <= n && r < Infinity; i++) r *= i; return r;
};
const premier = n => { n = entier(n); if (n < 2) return 0; for (let d = 2; d * d <= n; d += d > 2 ? 2 : 1) if (n % d === 0) return 0; return 1; };
const adoucit = u => { const t = Math.min(1, Math.max(0, u)); return t * t * t * (10 + t * (6 * t - 15)); };
/** Deux nombres, ou deux textes, sont-ils égaux ? */
const pareil = (a, b) => (typeof a === 'string' || typeof b === 'string' ? String(a) === String(b) : proches(a, b));
/* Un seul des trois est vrai : a < b, a = b, a > b. */
const avant = (a, b) => +(a < b && !proches(a, b)), auPlus = (a, b) => +(a <= b || proches(a, b));

/** Fonctions reconnues. Les angles sont en degrés, comme dans pgfmath. */
export const FONCTIONS = {
  sind: sinus, cosd: cosinus, tand: tangente, sin: sinus, cos: cosinus, tan: tangente,
  sec: a => 1 / cosinus(a), cosec: a => 1 / sinus(a), cot: a => cosinus(a) / sinus(a),
  asin: a => enDegres(Math.asin(borne1(a))), acos: a => enDegres(Math.acos(borne1(a))), atan: a => enDegres(Math.atan(a)),
  atan2: (y, x) => enDegres(Math.atan2(y, x)),
  sinh: Math.sinh, cosh: Math.cosh, tanh: Math.tanh,
  sqrt: Math.sqrt, abs: Math.abs, exp: Math.exp, ln: Math.log, log10: Math.log10, log2: Math.log2, pow: Math.pow,
  min: Math.min, max: Math.max, veclen: Math.hypot, hypot: Math.hypot, sign: a => (proches(a, 0) ? 0 : Math.sign(a)),
  round: arrondi, floor: plancher, ceil: plafond, int: entier, frac: a => { const k = entier(a); return proches(a, k) ? 0 : a - k; },
  mod: (a, b) => reste(a, b, q => a - b * Math.trunc(q)), Mod: (a, b) => reste(a, b, () => ((a % b) + b) % b),
  div: (a, b) => entier(a / b), divide: (a, b) => a / b, gcd: pgcd, factorial: factorielle,
  sinr: radians(sinus, Math.sin), cosr: radians(cosinus, Math.cos), tanr: radians(tangente, Math.tan), cbrt: Math.cbrt, notequal: (a, b) => +!pareil(a, b), notgreater: auPlus, notless: (a, b) => auPlus(b, a), scalar: a => a,
  isodd: a => +(Math.abs(entier(a)) % 2 === 1), iseven: a => +(entier(a) % 2 === 0),
  deg: enDegres, rad: a => a * DEG,
  not: a => (a ? 0 : 1), and: (a, b) => +(!!a && !!b), or: (a, b) => +(!!a || !!b),
  equal: (a, b) => +pareil(a, b), greater: (a, b) => avant(b, a), less: avant,
  ifthenelse: (a, b, c) => (a ? b : c),
  /* mouvement : borner, passer de a à b, adoucir, faire partir n objets l'un après l'autre, tirer au sort sans jamais changer */
  borne: (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), va: (a, b, u) => a + (b - a) * u, adoucit: u => adoucit(u),
  etale: (u, i, n) => adoucit(u * (1 + (n - 1) * 0.3) - i * 0.3),
  hasard: (k, j = 0) => { let t = Math.imul(Math.round(k * 4096) ^ 0x9E3779B9, 0x85EBCA6B) ^ Math.imul(Math.round(j * 4096) + 0x3C6EF372, 0xC2B2AE35); t = Math.imul(t ^ (t >>> 15), 0x2C1B3C6D); t = Math.imul(t ^ (t >>> 12), 0x297A2D39); return ((t ^ (t >>> 15)) >>> 0) / 4294967296; },
};
/* Les autres fonctions de pgfmath. Une fonction ou une constante de l'auteur qui porte le même nom passe avant elles. */
const AUTRES = {
  add: (a, b) => a + b, subtract: (a, b) => a - b, multiply: (a, b) => a * b, neg: a => -a, real: a => a, isprime: premier,
  hex: a => entier(a).toString(16), Hex: a => entier(a).toString(16).toUpperCase(), oct: a => entier(a).toString(8), bin: a => entier(a).toString(2),
};
const RECIPROQUES = new Set(['asin', 'acos', 'atan', 'atan2']);
const TRIGO = new Set(['sin', 'cos', 'tan', 'sec', 'cosec', 'cot']);
const ALEA = new Set(['rnd', 'rand', 'random']);

const JETONS = /"[^"]*"|\d+\.?\d*(?:[eE][-+]?\d+)?|\.\d+(?:[eE][-+]?\d+)?|\\[A-Za-z@]+(?:_[A-Za-z]\w*)*|[A-Za-z_]\w*|<=|>=|==|!=|&&|\|\||[-+*/^(),?:<>!{}[\]]|\S/g;
const cache = new Map();

/**
 * Compile une expression. Le résultat est une fonction (env) => nombre, où env
 * fournit lire(nom), fonction(nom), alea() et radians.
 * f.unite vaut true si l'expression porte une unité (elle est alors en cm).
 */
export function compile(source) {
  let f = cache.get(source);
  if (f) return f;
  f = source.includes('\\csname') ? env => compile(sansCsname(source, env))(env) : analyse(source);
  if (cache.size > 8000) cache.clear();
  cache.set(source, f);
  return f;
}

/** Une parenthèse oubliée, ou en trop, se rétablit au bord du groupe où elle manque. TeX le pardonne souvent. */
function equilibre(j) {
  let p = 0, faux = false; for (const t of j) if (t === '(') p++; else if (t === ')' && --p < 0) { faux = true; break; }
  if (!p && !faux) return j;
  const R = [], P = [[0, 0]]; // [place du début du groupe, parenthèses ouvertes]
  for (const t of j) {
    const h = P.at(-1);
    if (t === '{') { R.push(t); P.push([R.length, 0]); continue; }
    if (t === '}') { while (h[1]-- > 0) R.push(')'); if (P.length > 1) P.pop(); R.push(t); continue; }
    if (t === '(') h[1]++; else if (t === ')' && --h[1] < 0) { R.splice(h[0], 0, '('); h[1] = 0; }
    R.push(t);
  }
  while (P.length) { const h = P.pop(); while (h[1]-- > 0) R.push(')'); }
  return R;
}

/* Pendant l'analyse d'un tracé, l'observateur reçoit les opérations dans
   l'ordre de calcul. Les expressions ordinaires ne gardent aucun arbre. */
export function analyse(source, note) {
  if (/\d\s+[\d.]/.test(source)) source = source.replace(/(\d)\s+(?=[\d.])/g, '$1'); /* pgfmath oublie les blancs : « 1 .5 » vaut 1.5 */
  const j = equilibre(source.match(JETONS) || []);
  let i = 0, unite = false;
  const echec = () => { throw new ErreurTikz(`Calcul illisible : « ${source.trim()} »`); };
  if (!j.length) echec();
  const binaire = (suivant, table) => () => {
    let a = suivant();
    while (Object.prototype.hasOwnProperty.call(table, j[i])) {
      const symbole = j[i++], g = a, d = suivant();
      a = table[symbole](g, d);
      note?.(symbole, 2);
    }
    return a;
  };
  const primaire = () => {
    const t = j[i++];
    let v;
    if (t === undefined) echec();
    if (t === '{') { const l = [ternaire()]; while (j[i] === ',') { i++; l.push(ternaire()); } if (j[i++] !== '}') echec(); if (l.length > 1 || j[i] === '[') { const k = indices(); if (k.length !== 1) echec(); v = e => { const f = l[rangDe(k[0](e), l.length)]; return f(e); }; } else v = l[0]; }
    else if (t === '(') { v = ternaire(); if (j[i++] !== (t === '(' ? ')' : '}') && i <= j.length) echec(); }
    else if (/^[\d.]/.test(t)) { const n = t === '.' ? 0 : parseFloat(t); if (isNaN(n)) echec(); note?.('nombre', n); v = () => n; }
    else if (t === '\\fpeval' && j[i] === '{') { i++; const x = ternaire(); if (j[i++] !== '}') echec(); v = e => x(Object.create(e, { radians: { value: true }, fp: { value: true } })); note?.('autre'); } // \fpeval compte les angles en radians
    else if (t[0] === '\\') { const n = t.slice(1), k = indices();
      if (!k.length && j[i] === '{') { /* \isotherme{2}{T} : une commande de l'auteur, dans un calcul */
        const A = []; while (j[i] === '{') { let p = 0; const d = ++i; for (; j[i] !== undefined && !(j[i] === '}' && !p); i++) if (j[i] === '{') p++; else if (j[i] === '}') p--; A.push(j.slice(d, i).join(' ')); i++; }
        note?.('autre'); v = e => { const m = e.lire('\\' + n); if (!m) throw new ErreurTikz(`Commande inconnue dans un calcul : \\${n}`); return compile(developpe(m.v, A).trim())(e); };
      } else if (!k.length && /^cle/.test(n) && /^[\d.]/.test(j[i] || '')) { /* une clé qui ne garde qu'un signe, « - », devant un nombre */
        const q = parseFloat(j[i++]); note?.('variable', n);
        v = e => { const x = String(e.lire(n) ?? '').trim(); if (!/^[+-]?$/.test(x)) echec(); return x === '-' ? -q : q; };
      } else { note?.('variable', n); v = k.length ? e => element(e, n, k.map(x => x(e))) : e => valeur(e, n); } }
    else if (t[0] === '"') { note?.('autre'); const x = t.slice(1, -1); v = () => x; }
    else if (t === 'pi') { note?.('nombre', Math.PI); v = () => Math.PI; }
    else if (t === 'e' && j[i] !== '(') { note?.('nombre', Math.E); v = () => Math.E; }
    else if (t === 'true') { note?.('nombre', 1); v = () => 1; }
    else if (t === 'false') { note?.('nombre', 0); v = () => 0; }
    else if (ALEA.has(t)) {
      note?.('autre');
      const a = arguments_();
      if (t === 'rnd') v = e => e.alea();
      else if (t === 'rand') v = e => 2 * e.alea() - 1;
      else v = e => (a.length === 0 ? e.alea() : a.length === 1 ? 1 + Math.floor(e.alea() * a[0](e)) : a[0](e) + Math.floor(e.alea() * (a[1](e) - a[0](e) + 1)));
    } else if ((t === 'array' || t === 'dim') && j[i] === '(' && /^(?:\\|\{$)/.test(j[i + 1] || '')) { /* array(\L,2) ou array({4,7,9},2) ; dim(\L) : combien d'éléments */
      i++; let L; if (j[i] === '{') { const d = i; let p = 0; do { if (j[i] === '{') p++; else if (j[i] === '}') p--; i++; } while (p && j[i] !== undefined); const q = j.slice(d, i).join(' '); L = () => q; } else { const n = j[i++].slice(1); L = e => lisListe(e, n); }
      const k = t === 'dim' ? null : j[i++] === ',' ? ternaire() : echec(); if (j[i++] !== ')') echec(); v = k ? e => dans(e, L(e), [k(e)]) : e => elements(L(e)).length;
      note?.('autre');
    } else if (/^[A-Za-z_]/.test(t)) {
      const g = FONCTIONS[t];
      if (g && Object.prototype.hasOwnProperty.call(FONCTIONS, t)) {
        const a = j[i] === '(' ? arguments_() : [puissance()];
        note?.(t, a.length);
        const trigo = TRIGO.has(t), compte = t === 'factorial'; a.fp = RECIPROQUES.has(t);
        if (a.length === 1) { const x = a[0]; v = trigo ? e => g(e.radians ? enDegres(x(e)) : x(e)) : compte ? e => g(x(e), e) : a.fp ? e => g(x(e)) * (e.fp ? DEG : 1) : e => g(x(e)); }
        else if (a.length === 2) { const [x, y] = a; v = e => g(x(e), y(e)); }
        else v = e => g(...a.map(x => x(e)));
      } else if (j[i] === '(') {
        note?.('autre');
        const a = arguments_(), g = Object.prototype.hasOwnProperty.call(AUTRES, t) && AUTRES[t];
        v = e => { const h = e.fonction(t); if (h) return h(e, a.map(x => x(e))); if (g) return g(...a.map(x => x(e))); if (t === 'width' && e.largeur) return e.largeur(String(a[0](e))); throw new ErreurTikz(`Fonction inconnue : ${t}`); };
      } else { note?.('variable', t); v = e => valeur(e, t); }
    } else echec();
    for (;;) {
      const s = j[i], w = v;
      if (s === '!' ) { i++; v = e => factorielle(w(e), e); }
      else if (s === 'r') { i++; note?.('deg', 1); v = e => enDegres(w(e)); }
      else if (Object.prototype.hasOwnProperty.call(UNITES, s)) { i++; unite = true; const u = UNITES[s]; v = e => w(e) * u; }
      else return v;
    }
  };
  const indices = () => { const l = []; while (j[i] === '[') { i++; l.push(ternaire()); if (j[i++] !== ']') echec(); } return l; };
  const arguments_ = () => {
    const a = [];
    if (j[i] !== '(') return a;
    i++;
    if (j[i] === ')') { i++; return a; }
    for (;;) { a.push(ternaire()); if (j[i] === ',') { i++; continue; } break; }
    if (j[i++] !== ')' && i <= j.length) echec(); // TeX pardonne une parenthèse oubliée à la fin
    return a;
  };
  const puissance = () => { const a = primaire(); if (j[i] === '^') { i++; const b = unaire(); note?.('^', 2); return e => Math.pow(a(e), b(e)); } return a; };
  const unaire = () => {
    if (j[i] === '-') { i++; const a = unaire(); note?.('-', 1); return e => -a(e); }
    if (j[i] === '+') { i++; return unaire(); }
    if (j[i] === '!') { i++; const a = unaire(); note?.('autre'); return e => +!a(e); }
    return puissance();
  };
  const produit = binaire(unaire, { '*': (a, b) => e => a(e) * b(e), '/': (a, b) => e => a(e) / b(e) });
  const somme = binaire(produit, { '+': (a, b) => e => a(e) + b(e), '-': (a, b) => e => a(e) - b(e) });
  const compare = binaire(somme, {
    '<': (a, b) => e => avant(a(e), b(e)), '>': (a, b) => e => { const x = a(e); return avant(b(e), x); },
    '<=': (a, b) => e => auPlus(a(e), b(e)), '>=': (a, b) => e => { const x = a(e); return auPlus(b(e), x); },
    '==': (a, b) => e => +pareil(a(e), b(e)), '!=': (a, b) => e => +!pareil(a(e), b(e)),
  });
  const et = binaire(compare, { '&&': (a, b) => e => +(!!a(e) && !!b(e)) });
  const ou = binaire(et, { '||': (a, b) => e => +(!!a(e) || !!b(e)) });
  function ternaire() {
    const c = ou();
    if (j[i] !== '?') return c;
    i++;
    const a = ternaire();
    if (j[i++] !== ':') echec();
    const b = ternaire();
    return e => (c(e) ? a(e) : b(e));
  }
  const f = ternaire();
  if (i < j.length) echec();
  f.unite = unite;
  return f;
}

function valeur(env, nom) {
  const v = env.lire(nom);
  if (typeof v === 'number') return v;
  if (v === undefined) throw new ErreurTikz(`Variable inconnue : \\${nom}`);
  return compile(String(v))(env);
}
const rangDe = (k, n) => { k = Math.round(k); if (!(k >= 0 && k < n)) throw new ErreurTikz(`Indice ${k} hors de la liste (de 0 à ${n - 1})`); return k; };
/* \def\a{{1,2,3}} puis \a[1] : listes de pgfmath, imbriquées au besoin ; un texte s'écrit "ainsi". */
function element(env, nom, K) {
  const s = lisListe(env, nom);
  if (env.lire(nom + '§1')) K = K.map(k => (k < 0 ? env.lire(nom + 'len') + k : k - 1)); // \readlist compte à partir de 1
  return dans(env, s, K, nom);
}
function lisListe(env, nom) { const s = env.lire(nom); if (s === undefined) throw new ErreurTikz(`Variable inconnue : \\${nom}`); return String(s); }
function elements(s, nom) {
  s = s.trim(); if (s[0] !== '{') throw new ErreurTikz(nom ? `\\${nom} n’est pas une liste : écrivez \\def\\${nom}{{1,2,3}}` : `« ${s} » n’est pas une liste : écrivez {1,2,3}`);
  const l = []; let p = 0, d = 1; for (let i = 0; i < s.length; i++) { const c = s[i]; if ('{(['.includes(c)) p++; else if ('})]'.includes(c)) p--; if ((c === ',' && p === 1) || (p === 0 && i)) { l.push(s.slice(d, i).trim()); d = i + 1; if (!p) break; } }
  return l;
}
function dans(env, s, K, nom) {
  for (const k of K) { const l = elements(s, nom); s = l[rangDe(k, l.length)]; }
  s = s.trim(); return s[0] === '"' ? s.slice(1, -1) : s[0] === '{' ? s : compile(s)(env);
}
/** \\csname b\\i\\endcsname : la valeur de la variable dont le nom se calcule. Les espaces après une commande n'y comptent pas. */
export const nomCalcule = (s, env) => s.replace(/\\([A-Za-z@]+)\s*/g, (_, n) => env.lire(n) ?? '').trim();
export const sansCsname = (s, env) => s.replace(/\\csname\s*([\s\S]*?)\\endcsname/g, (_, n) => env.lire(nomCalcule(n, env)) ?? '');
/** Vrai si l'expression, macros comprises, porte une unité. */
export function porteUnite(source, env) {
  if (source.includes('\\csname')) source = sansCsname(source, env);
  const f = compile(source);
  if (f.unite) return true;
  if (!source.includes('\\')) return false;
  return (source.match(/\\[A-Za-z]+/g) || []).some(m => { const v = env.lire(m.slice(1)); return typeof v === 'string' && !/^\s*[+-]?\s*$/.test(v) && (v.trim()[0] === '{' ? /\d\s*(?:pt|cm|mm|ex|em|in|bp|pc|dd|cc|sp)(?![A-Za-z])/.test(v) : porteUnite(v, env)); });
}
