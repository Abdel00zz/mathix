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
/** Unités de longueur, en centimètres. */
export const UNITES = { cm: 1, mm: 0.1, pt: 0.0351460, bp: 0.0352778, em: 0.351460, ex: 0.151, in: 2.54 };

const pgcd = (a, b) => { a = Math.abs(Math.round(a)); b = Math.abs(Math.round(b)); while (b) [a, b] = [b, a % b]; return a; };
const factorielle = n => { let r = 1; for (let i = 2; i <= n && i < 171; i++) r *= i; return r; };
const adoucit = u => { const t = Math.min(1, Math.max(0, u)); return t * t * t * (10 + t * (6 * t - 15)); };
const netteté = v => (Math.abs(v) < 1e-15 ? 0 : v);

/** Deux nombres, ou deux textes, sont-ils égaux ? */
const pareil = (a, b) => (typeof a === 'string' || typeof b === 'string' ? String(a) === String(b) : Math.abs(a - b) < 1e-9);

/** Fonctions reconnues. Les angles sont en degrés, comme dans pgfmath. */
export const FONCTIONS = {
  sind: a => netteté(Math.sin(a * DEG)), cosd: a => netteté(Math.cos(a * DEG)), tand: a => Math.tan(a * DEG), sin: a => netteté(Math.sin(a * DEG)), cos: a => netteté(Math.cos(a * DEG)), tan: a => Math.tan(a * DEG),
  sec: a => 1 / Math.cos(a * DEG), cosec: a => 1 / Math.sin(a * DEG), cot: a => 1 / Math.tan(a * DEG),
  asin: a => Math.asin(a) / DEG, acos: a => Math.acos(a) / DEG, atan: a => Math.atan(a) / DEG,
  atan2: (y, x) => Math.atan2(y, x) / DEG,
  sinh: Math.sinh, cosh: Math.cosh, tanh: Math.tanh,
  sqrt: Math.sqrt, abs: Math.abs, exp: Math.exp, ln: Math.log, log10: Math.log10, log2: Math.log2, pow: Math.pow,
  min: Math.min, max: Math.max, veclen: Math.hypot, hypot: Math.hypot, sign: Math.sign,
  round: Math.round, floor: Math.floor, ceil: Math.ceil, int: Math.trunc, frac: a => a - Math.trunc(a),
  mod: (a, b) => a - b * Math.trunc(a / b), Mod: (a, b) => ((a % b) + b) % b,
  div: (a, b) => Math.trunc(a / b), divide: (a, b) => a / b, gcd: pgcd, factorial: factorielle,
  sinr: Math.sin, cosr: Math.cos, tanr: Math.tan, cbrt: Math.cbrt, notequal: (a, b) => +(Math.abs(a - b) >= 1e-9), notgreater: (a, b) => +(a <= b), notless: (a, b) => +(a >= b), scalar: a => a,
  isodd: a => +(Math.abs(Math.trunc(a)) % 2 === 1), iseven: a => +(Math.trunc(a) % 2 === 0),
  deg: a => a / DEG, rad: a => a * DEG,
  not: a => (a ? 0 : 1), and: (a, b) => +(!!a && !!b), or: (a, b) => +(!!a || !!b),
  equal: (a, b) => +(Math.abs(a - b) < 1e-9), greater: (a, b) => +(a > b), less: (a, b) => +(a < b),
  ifthenelse: (a, b, c) => (a ? b : c),
  /* mouvement : borner, passer de a à b, adoucir, faire partir n objets l'un après l'autre, tirer au sort sans jamais changer */
  borne: (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), va: (a, b, u) => a + (b - a) * u, adoucit: u => adoucit(u),
  etale: (u, i, n) => adoucit(u * (1 + (n - 1) * 0.3) - i * 0.3),
  hasard: (k, j = 0) => { let t = Math.imul(Math.round(k * 4096) ^ 0x9E3779B9, 0x85EBCA6B) ^ Math.imul(Math.round(j * 4096) + 0x3C6EF372, 0xC2B2AE35); t = Math.imul(t ^ (t >>> 15), 0x2C1B3C6D); t = Math.imul(t ^ (t >>> 12), 0x297A2D39); return ((t ^ (t >>> 15)) >>> 0) / 4294967296; },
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
    } else if (t === 'array' && j[i] === '(') { i++; const n = j[i++]; if (!n || n[0] !== '\\' || j[i++] !== ',') echec(); const k = ternaire(); if (j[i++] !== ')') echec(); v = e => element(e, n.slice(1), [k(e)]);
      note?.('autre');
    } else if (/^[A-Za-z_]/.test(t)) {
      const g = FONCTIONS[t];
      if (g && Object.prototype.hasOwnProperty.call(FONCTIONS, t)) {
        const a = j[i] === '(' ? arguments_() : [puissance()];
        note?.(t, a.length);
        const trigo = TRIGO.has(t); a.fp = RECIPROQUES.has(t);
        if (a.length === 1) { const x = a[0]; v = trigo ? e => g(e.radians ? x(e) / DEG : x(e)) : a.fp ? e => g(x(e)) * (e.fp ? DEG : 1) : e => g(x(e)); }
        else if (a.length === 2) { const [x, y] = a; v = e => g(x(e), y(e)); }
        else v = e => g(...a.map(x => x(e)));
      } else if (j[i] === '(') {
        note?.('autre');
        const a = arguments_();
        v = e => { const h = e.fonction(t); if (!h) throw new ErreurTikz(`Fonction inconnue : ${t}`); return h(e, a.map(x => x(e))); };
      } else { note?.('variable', t); v = e => valeur(e, t); }
    } else echec();
    for (;;) {
      const s = j[i], w = v;
      if (s === '!' ) { i++; v = e => factorielle(w(e)); }
      else if (s === 'r') { i++; note?.('deg', 1); v = e => w(e) / DEG; }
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
    return puissance();
  };
  const produit = binaire(unaire, { '*': (a, b) => e => a(e) * b(e), '/': (a, b) => e => a(e) / b(e) });
  const somme = binaire(produit, { '+': (a, b) => e => a(e) + b(e), '-': (a, b) => e => a(e) - b(e) });
  const compare = binaire(somme, {
    '<': (a, b) => e => +(a(e) < b(e)), '>': (a, b) => e => +(a(e) > b(e)),
    '<=': (a, b) => e => +(a(e) <= b(e)), '>=': (a, b) => e => +(a(e) >= b(e)),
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
  let s = env.lire(nom); if (s === undefined) throw new ErreurTikz(`Variable inconnue : \\${nom}`);
  if (env.lire(nom + '§1')) K = K.map(k => (k < 0 ? env.lire(nom + 'len') + k : k - 1)); // \readlist compte à partir de 1
  s = String(s).trim();
  for (const k of K) {
    if (s[0] !== '{') throw new ErreurTikz(`\\${nom} n’est pas une liste : écrivez \\def\\${nom}{{1,2,3}}`);
    const l = []; let p = 0, d = 1; for (let i = 0; i < s.length; i++) { const c = s[i]; if ('{(['.includes(c)) p++; else if ('})]'.includes(c)) p--; if ((c === ',' && p === 1) || (p === 0 && i)) { l.push(s.slice(d, i).trim()); d = i + 1; if (!p) break; } }
    s = l[rangDe(k, l.length)];
  }
  return s[0] === '"' ? s.slice(1, -1) : s[0] === '{' ? s : compile(s)(env);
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
  return (source.match(/\\[A-Za-z]+/g) || []).some(m => { const v = env.lire(m.slice(1)); return typeof v === 'string' && !/^\s*[+-]?\s*$/.test(v) && (v.trim()[0] === '{' ? /\d\s*(?:pt|cm|mm|ex|em|in)(?![A-Za-z])/.test(v) : porteUnite(v, env)); });
}
