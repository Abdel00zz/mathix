/* Lecture du code TikZ : le texte devient un arbre d'instructions et de chemins.
   Cette étape ne dépend d'aucune valeur : elle n'a lieu qu'une fois par figure. */
import { CLASSIQUE, estClassique } from './classique.js';
import { ErreurTikz } from './expression.js';
import { SCHEMAS } from './schemas.js';
import { graphe } from './diagrammes.js';
import { commutatif, xymatrix } from './commutatif.js';
import { nouvelleTable, motif, simple, document as documente, ouverte, arguments_, developpe } from './macros.js';
import { tdplot } from './repere3d.js';
import { PGF } from './pgf.js';

const FERME = { '(': ')', '[': ']', '{': '}' };
/** Fin des accolades ouvertes en i, ou −1. Comme en TeX, ce qu'elles contiennent ne compte pas dehors. */
function accolade(s, i) {
  for (let k = i, p = 0; k < s.length; k++) if (s[k] === '\\') k++; else if (s[k] === '{') p++; else if (s[k] === '}' && --p === 0) return k;
  return -1;
}
/** Indice du délimiteur qui ferme celui placé en i. */
export function groupe(s, i) {
  const o = s[i], f = FERME[o];
  let p = 0;
  for (let k = i; k < s.length; k++) {
    if (s[k] === '\\') { k++; continue; }
    if (s[k] === '{' && o !== '{') { const q = accolade(s, k); if (q > 0) { k = q; continue; } }
    if (s[k] === o) p++; else if (s[k] === f && --p === 0) return k;
  }
  throw new ErreurTikz(`Il manque « ${f} » après « ${s.slice(i, i + 24).trim()} »`);
}
/** Découpe s selon sep, sans entrer dans les groupes. */
export function coupe(s, sep) {
  const r = [];
  let p = 0, d = 0;
  for (let k = 0; k < s.length; k++) {
    const c = s[k];
    if (c === '\\') { k++; continue; }
    if (c === '{') { const q = accolade(s, k); if (q > 0) { k = q; continue; } }
    if (c === '(' || c === '[' || c === '{') p++; else if (c === ')' || c === ']' || c === '}') p--;
    else if (c === sep && p === 0) { r.push(s.slice(d, k)); d = k + 1; }
  }
  r.push(s.slice(d));
  return r;
}
export const nu = s => { s = s.trim(); while (s[0] === '{' && groupe(s, 0) === s.length - 1) s = s.slice(1, -1).trim(); return s; };

const memoOptions = new Map();
/** « draw=blue, thick » → [['draw','blue'],['thick',true]]. */
export function options(s) {
  if (!s) return [];
  let r = memoOptions.get(s);
  if (r) return r;
  r = [];
  for (let x of coupe(s, ',')) {
    x = x.trim();
    if (!x) continue;
    let p = 0, e = -1, guillemets = false;
    for (let k = 0; k < x.length; k++) {
      const c = x[k];
      if (c === '"') guillemets = !guillemets;
      if (guillemets) continue;
      if (c === '\\') { k++; continue; }
      if ('([{'.includes(c)) p++; else if (')]}'.includes(c)) p--; else if (c === '=' && !p) { e = k; break; }
    }
    if (e < 0) r.push([x[0] === '{' ? nu(x) : x, true]); else r.push([x.slice(0, e).trim(), nu(x.slice(e + 1))]);
  }
  if (memoOptions.size > 3000) memoOptions.clear();
  memoOptions.set(s, r);
  return r;
}

/* ---------- curseur de lecture ---------- */
class Lecteur {
  constructor(s) { this.s = s; this.i = 0; }
  blancs() { while (this.i < this.s.length && /\s/.test(this.s[this.i])) this.i++; return this; }
  get c() { return this.s[this.i]; }
  get fin() { return this.blancs().i >= this.s.length; }
  voit(t) { return this.s.startsWith(t, this.i); }
  prend(t) { this.blancs(); if (!this.voit(t)) return false; this.i += t.length; return true; }
  mot(t) { this.blancs(); if (!this.voit(t) || /[A-Za-z]/.test(this.s[this.i + t.length] || '')) return false; this.i += t.length; return true; }
  groupe() { const f = groupe(this.s, this.i), r = this.s.slice(this.i + 1, f); this.i = f + 1; return r; }
  option() { this.blancs(); return this.c === '[' ? this.groupe() : ''; }
  argument() { this.blancs(); if (this.c !== '{') throw new ErreurTikz(`Accolade attendue après « ${this.avant()} »`); return this.groupe(); }
  commande() { const m = /^\\(xymatrix(?=@)|[A-Za-z@]+)/.exec(this.s.slice(this.i, this.i + 60)); if (!m) return ''; this.i += m[0].length; return m[1]; }
  /** Une commande obligatoire : « \\( » ou « \\$ » n'en est pas une. */
  macro() { const m = this.commande(); if (!m) throw new ErreurTikz(`Commande illisible : « ${this.extrait()} »`); return m; }
  avant() { return this.s.slice(Math.max(0, this.i - 22), this.i).trim(); }
  extrait(n = 26) { return this.s.slice(this.i, this.i + n).trim(); }
  jusquePointVirgule(debut) {
    let p = 0, k = this.i;
    const s = this.s;
    for (; k < s.length; k++) {
      const c = s[k];
      if (c === '\\') { k++; continue; }
      if (c === '{') { const q = accolade(s, k); if (q > 0) { k = q; continue; } }
      if (c === '(' || c === '[' || c === '{') p++; else if (c === ')' || c === ']' || c === '}') p--; else if (c === ';' && p <= 0) break;
    }
    if (k >= s.length) throw new ErreurTikz(`Point-virgule manquant après « ${debut}${s.slice(this.i, this.i + 22).trimEnd()} »`);
    const r = s.slice(this.i, k);
    this.i = k + 1;
    return r;
  }
}

const TRACES = new Set(['draw', 'fill', 'filldraw', 'path', 'clip', 'shade', 'shadedraw', 'pattern', 'useasboundingbox']);
export const IGNOREES = new Set(['centering', 'message', 'typeout', 'clearpage', 'newpage', 'usetikzlibrary', 'usepgfplotslibrary', 'pgfplotsset', 'small', 'footnotesize', 'normalsize', 'large', 'noindent', 'protect', 'relax', 'leavevmode', 'pgfresetboundingbox', 'hfill', 'quad', 'qquad', 'usepackage', 'documentclass', 'caption', 'label', 'par', 'pgfdeclarelayer', 'pgfsetlayers', 'bigskip', 'medskip', 'smallskip', 'vspace', 'hspace', 'indent', 'usetkzobj', 'usetkztool', 'pagestyle', 'thispagestyle', 'maketitle', 'usepgflibrary', 'usepgfmodule', 'usegdlibrary', 'makeatletter', 'makeatother', 'contourlength', 'contournumber', 'normalfont', 'bfseries', 'mdseries', 'itshape', 'upshape', 'sffamily', 'rmfamily', 'ttfamily', 'tiny', 'scriptsize', 'Large', 'LARGE', 'huge', 'Huge', 'selectfont', 'sisetup', 'hypersetup', 'geometry', 'setmainfont', 'setsansfont', 'raggedright', 'boldmath', 'nopagecolor', 'pagecolor', 'pgfkeyssetvalue', 'breakforeach', 'pgftransformreset', 'ignorespaces', 'unskip', 'null', 'strut', 'newline', 'linebreak', 'break', 'begingroup', 'endgroup', 'bgroup', 'egroup', 'pgfinterruptpicture', 'endpgfinterruptpicture', 'color', 'setstretch', 'phantom', 'input', 'includegraphics', 'graphicspath', 'tdplotresetpolarplotrange', 'pgfmathsetseedglobal', 'pgfplots@draw@axis']);
/* une dimension suit la commande, sans accolades */
export const ESPACES = new Set(['hskip', 'vskip', 'kern', 'hsize', 'vsize', 'baselineskip', 'parindent', 'parskip', 'advance', 'multiply', 'divide', 'fboxsep', 'fboxrule', 'tabcolsep', 'arraystretch']);
/* ce que ces environnements contiennent ne se dessine pas */
const MUETS = new Set(['comment', 'lstlisting', 'verbatim', 'abstract', 'filecontents', 'filecontents*']);
/* enveloppes d'un document LaTeX : on lit ce qu'elles contiennent */
const ENVELOPPES = new Set(['tikzpicture', 'center', 'document', 'figure', 'figure*', 'minipage', 'wrapfigure']);
const REPERES = { axis: '', semilogxaxis: 'xmode=log', semilogyaxis: 'ymode=log', loglogaxis: 'xmode=log,ymode=log', polaraxis: '' };
const memoProgramme = new Map();
export const sansCommentaires = src => src.replace(/(^|[^\\])%[^\n]*/g, '$1');
/* \value{k}, \arabic{k} et \the\value{k} se lisent comme \thek. */
const compteurs = s => {
  if (s.includes('\\pgfkeysvalueof')) s = s.replace(/\\pgfkeysvalueof\s*\{([^{}]*)\}/g, (_, k) => `\\${nomCle(k)} `);
  if (/\\(?:value|arabic)\s*\{/.test(s)) s = s.replace(/(?:\\the)?\\(?:value|arabic)\s*\{\s*([A-Za-z]+)\s*\}/g, '\\the$1 ');
  /* \the\a, \number\a : la valeur d'un compteur de TeX */
  for (const [, n] of s.matchAll(/\\newcount\s*\\([A-Za-z@]+)/g)) s = s.replace(new RegExp(`\\\\(?:the|number)\\s*\\\\${n}(?![A-Za-z@])`, 'g'), `\\${n}`);
  /* left delimiter=( : une parenthèse seule n'ouvre pas de groupe */
  return /delimiter\s*=/.test(s) ? s.replace(/(delimiter\s*=\s*)\{?([()[\]])\}?/g, (_, a, b) => a + { '(': '\\lparen', ')': '\\rparen', '[': '\\lbrack', ']': '\\rbrack' }[b]) : s;
};

let preambule = false, planche = false;
/* Les commandes de l'auteur, connues pendant toute la vie de la figure (voir macros.js). */
let table = nouvelleTable();
const apprend = (n, m, v) => { table.L.set(n, { ...m, v, ouvert: ouverte(v, table) }); for (const [, k, q, w] of v.matchAll(/\\def\s*\\([A-Za-z@]+)((?:[^{}#]*##\d)*[^{}#]*)\{([^{}]*)/g)) if (!table.L.has(k)) table.L.set(k, { ...motif(q.replace(/##/g, '#')), v: w, ouvert: ouverte(w, table) }); };

const DEFINITIONS = /^(?:[egx]?def|global|let|(?:re|provide)?newcommand|renewcommand|providecommand|(?:New|Renew|Provide|Declare)DocumentCommand|DeclareRobustCommand|newif|(?:new|set|provide)boolean|(?:new|provide)(?:toggle|bool)|readlist|DeclareMathOperator|(?:pgfmath|tkz|tikz).+|definecolor|colorlet|pgfkeys|pgfkeyssetvalue|pgfplotsset|tdplotsetmaincoords|(?:new|set|addto|step|refstep)counter|(?:new|set|addto)length|newdimen|newcount|foreach|if.+)$/;
/** \tikzmath : affectations, fonctions, « if … then {…} else {…}; », « for \x in {…} {…}; ». */
/* Un calcul finit au point-virgule, même quand l'auteur a oublié de fermer une parenthèse. */
function jusquePoint(s) { let p = 0; for (let i = 0; i < s.length; i++) { const c = s[i]; if (c === '\\') i++; else if (c === '{') p++; else if (c === '}') p--; else if (c === ';' && p <= 0) return s.slice(0, i); } return s; }
function tikzmath(brut) {
  const L = new Lecteur(brut), R = [], Q = new Set(), corps = () => { L.blancs(); if (L.c === '{') return tikzmath(L.groupe()); const t = jusque(); return tikzmath(t); }, jusque = () => { const c = jusquePoint(L.s.slice(L.i)); L.i += c.length + 1; return c.trim(); };
  while (!L.fin) {
    if (L.c === ';' || L.c === ',') { L.i++; continue; }
    if (L.mot('function')) {
      const m = /^\s*([A-Za-z]\w*)\s*\(([^)]*)\)\s*/.exec(L.s.slice(L.i)); if (!m) throw new ErreurTikz('\\tikzmath : fonction illisible'); L.i += m[0].length;
      const c = L.argument(), P = coupe(c, ';').map(x => x.trim()).filter(Boolean), ret = P.pop() || '', q = /^return\s+([\s\S]+)$/.exec(ret); if (!q) throw new ErreurTikz('\\tikzmath : une fonction finit par « return … ; »');
      let f = q[1]; for (const x of P.reverse()) { const a = /^\\([A-Za-z@]+)\s*=\s*([\s\S]+)$/.exec(x); if (!a) throw new ErreurTikz(`\\tikzmath : « ${x.slice(0, 30)} » n’est pas lu dans une fonction`); f = f.replace(new RegExp(`\\\\${a[1]}(?![A-Za-z@])`, 'g'), () => `(${a[2]})`); }
      R.push({ c: 'styles', v: `declare function={${m[1]}(${m[2]})=${f};}` }); continue;
    }
    if (L.mot('if')) { const s0 = L.s.slice(L.i), k = s0.search(/\bthen\b/); if (k < 0) throw new ErreurTikz('\\tikzmath : « then » attendu après if'); const test = s0.slice(0, k); L.i += k + 4; const oui = corps(); L.blancs(); const non = L.mot('else') ? corps() : []; R.push({ c: 'si', test, oui, non }); continue; }
    if (L.mot('for')) { L.blancs(); const n = L.macro(); L.mot('in'); const l = L.argument(); R.push({ c: 'pour', v: [n], liste: liste(l), evalue: [], avant: [], retient: [], corps: corps(), ouverte: true }); continue; }
    if (L.mot('print')) { L.blancs(); if (L.c === '{') L.groupe(); else jusque(); continue; }
    const x = jusque(), decl = /^coordinate\b([^=]*)$/.exec(x); if (decl) for (const [, n] of decl[1].matchAll(/\\([A-Za-z@]+)/g)) Q.add(n); if (!x || /^(?:int|integer|real|coordinate)\b[^=]*$/.test(x) || /^\\[A-Za-z@]+$/.test(x)) continue;
    const a = /^(let\s+|int\s+|integer\s+|real\s+)?\\([A-Za-z@]+)\s*=\s*([\s\S]+)$/.exec(x);
    if (!a) throw new ErreurTikz(`\\tikzmath : « ${x.slice(0, 30)} » n’est pas une affectation`);
    if (Q.has(a[2])) { R.push({ c: 'pointmath', n: a[2], v: a[3].trim() }); continue; }
    R.push(a[1] && a[1][0] === 'l' ? { c: 'def', n: a[2], v: a[3] } : /^\s*\{?\s*\(/.test(a[3]) && coupe(a[3].trim().slice(1, -1), ',').length === 2 && /^\s*\([^]*\)\s*$/.test(a[3]) ? { c: 'def', n: a[2], v: a[3] } : { c: 'calcul', n: a[2], v: a[3], entier: a[1] && a[1][0] === 'i' });
  }
  return R;
}

/** Le nom de variable qui garde la valeur d'une clé : « muon/outwidth » → cleMuonQvoutwidth. */
export const nomCle = k => 'cle' + k.trim().replace(/^\/?tikz\//, '').replace(/^\//, '').replace(/[^A-Za-z]/g, c => 'Q' + String.fromCharCode(97 + c.charCodeAt(0) % 26));

/** Le programme d'un texte écrit par une commande de l'auteur : il connaît les autres commandes de la figure. */
export function suite(src) {
  const c = table.n + '§' + src; let p = memoSuite.get(c);
  if (!p) { p = bloc(new Lecteur(src), null); if (memoSuite.size > 3000) memoSuite.clear(); memoSuite.set(c, p); }
  return p;
}
const memoSuite = new Map();
/** Reprend les commandes connues d'une figure déjà lue : plusieurs figures se dessinent tour à tour. */
export const reprend = p => { if (p.table) table = p.table; };

export function programme(src, tolerant = false) {
  const cle = tolerant ? '§' + src : src; let p = memoProgramme.get(cle);
  if (!p) {
    // Avant \begin{document}, seules les définitions comptent : le reste règle la page ou les polices.
    const paquet = /\\usepackage\s*\[([^\]]*)\]\s*\{circuitikz\}/.exec(src), t = compteurs(sansCommentaires(src)).replace(/\\(begin|end)\s*\{circuitikz\*?\}/g, '\\$1{tikzpicture}'), d = t.indexOf('\\begin{document}'), A = new Lecteur(d < 0 ? '' : t.slice(0, d)), B = new Lecteur(d < 0 ? t : t.slice(0, d).replace(/[^\n]+/g, '') + t.slice(d));
    if (tolerant) fautes = [];
    let L = A; A.principal = B.principal = true; const T = (table = nouvelleTable());
    // Plusieurs images dans un document : elles se suivent, au lieu de se superposer.
    planche = d >= 0 && (/\\begin\s*\{tikzpicture\}[^]*\\begin\s*\{tikzpicture\}/.test(t) || /\\foreach[^;]*\\begin\s*\{tikzpicture\}/.test(t.slice(d)));
    try { preambule = true; p = bloc(A, null); preambule = false; L = B; p = p.concat(bloc(B, null)); if (paquet) p.unshift({ c: 'circuit', v: paquet[1] }); p.planche = planche; p.table = T; if (fautes) p.fautes = fautes; } catch (e) { if (e.name === 'ErreurTikz' && !e.ligne) e.ligne = ligne(L.s, L.debut || 0); throw e; } finally { preambule = planche = false; fautes = null; }
    if (memoProgramme.size > 300) memoProgramme.clear();
    memoProgramme.set(cle, p);
  }
  return p;
}
/** Programme d'un texte produit par le moteur : l'appelant le garde. */
export const analyse = src => bloc(new Lecteur(src), null);
const sousProgramme = s => bloc(new Lecteur(s), null);

const ligne = (s, i) => { let n = 1; for (let k = 0; k < i; k++) if (s.charCodeAt(k) === 10) n++; return n; };
/* Chaque instruction garde sa ligne, pour situer les erreurs dans le code. */
/* Lecture tolérante (atelier) : une instruction illisible est notée avec sa ligne, puis sautée. */
let fautes = null, repere = 0;
export const noteFaute = (l, message) => { if (l && l.length < 60 && !l.some(f => f.message === message && f.ligne === repere)) l.push({ ligne: repere, message }); };
function saute(L, d) { /* jusqu'au point-virgule qui finit l'instruction, sans quitter son environnement */
  let p = 0, k = Math.max(d, 0); const s = L.s, m = /^\\(begin|end)\s*\{([^{}]*)\}/.exec(s.slice(k, k + 80));
  if (m) { const f = m[1] === 'begin' ? s.indexOf(`\\end{${m[2]}}`, k) : -1; L.i = f < 0 ? k + m[0].length : f + m[2].length + 6; return; } /* un environnement inconnu part en entier */
  for (; k < s.length; k++) { const c = s[k]; if (c === '\\') { if (k > d && !p && /^\\(?:end|begin)\s*\{/.test(s.slice(k, k + 12))) break; k++; continue; } if (c === '{') p++; else if (c === '}') p--; else if (c === ';' && p <= 0) { k++; break; } }
  L.i = Math.max(k, d + 1);
}
function bloc(L, fermeture) {
  if (!fautes) return lisBloc(L, fermeture, []);
  for (const P = [];;) {
    const d = L.i;
    try { return lisBloc(L, fermeture, P); } catch (e) {
      if (e.name !== 'ErreurTikz') throw e;
      if (L.principal) repere = ligne(L.s, L.debut || 0);
      noteFaute(fautes, e.message);
      if (L.fin) return P;
      saute(L, Math.max(d, L.debut ?? d));
    }
  }
}
function lisBloc(L, fermeture, P) {
  while (!L.fin) {
    if (L.c === ';') { L.i++; continue; }
    if (L.c === '{') { P.push({ c: 'scope', o: '', corps: sousProgramme(L.groupe()) }); continue; }
    if (/^\\[[\]\\,;:! ]/.test(L.s.slice(L.i, L.i + 2))) { L.i += 2; continue; }
    if (L.c === '$') { L.i++; continue; }
    L.blancs(); const ou = (L.debut = L.i); if (fautes && L.principal) repere = ligne(L.s, ou);
    const debut = L.extrait(), c = L.commande();
    if (!c) { /* Du texte hors de toute commande : TeX ne le dessine pas non plus. On le signale. */
      const m = /^(?:\\.|[^\\{;$])[^\\{;$]*/.exec(L.s.slice(L.i)), t = m[0]; L.i += t.length; if (/[^\s\])}\-.,%~]/.test(t)) P.push({ c: 'ignore', n: `texte « ${t.trim().slice(0, 30)} »`, ...(L.principal ? { ou: ligne(L.s, ou) } : {}) }); continue;
    }
    if (c === 'begin') { const d = L.i, n = L.argument().trim(); if (MUETS.has(n)) { const f = L.s.indexOf(`\\end{${n}}`, L.i); if (f < 0) throw new ErreurTikz(`\\end{${n}} manquant`); L.i = f + n.length + 6; continue; } L.i = d; }
    if (c === 'begin' && /^\s*\{tikzfadingfrompicture\}/.test(L.s.slice(L.i))) { L.argument(); const a = preambule; preambule = false; try { P.push({ c: 'fondu', o: L.option(), corps: bloc(L, 'tikzfadingfrompicture') }); } finally { preambule = a; } continue; }
    if (preambule && !DEFINITIONS.test(c)) { for (L.blancs(); L.c === '*' || L.c === '[' || L.c === '{'; L.blancs()) if (L.c === '*') L.i++; else L.groupe(); continue; }
    if (c === 'tikzmath') { P.push(...tikzmath(L.argument())); continue; }
    if (c === 'end') {
      const n = L.argument().trim();
      if (n === fermeture) return P;
      if (ENVELOPPES.has(n)) continue;
      throw new ErreurTikz(`\\end{${n}} sans \\begin{${n}}`);
    }
    if (c === 'begin') {
      const n = L.argument().trim(), o = L.option();
      if (planche && n === 'tikzpicture') { const avant = new Map(table.L); P.push({ c: 'image', o, corps: bloc(L, n) }); for (const [k, m] of avant) { const q = table.L.get(k); if (q !== m && (q.l.length !== m.l.length || q.ouvert !== m.ouvert)) table.L.set(k, m); } continue; } /* une commande refaite dans une image y reste */
      if (ENVELOPPES.has(n)) { if (o && n === 'tikzpicture') P.push({ c: 'reglages', o }); while (n !== 'tikzpicture' && L.blancs().c === '{') L.groupe(); continue; }
      if (n === 'tikzcd') { const f = L.s.indexOf('\\end{tikzcd}', L.i); if (f < 0) throw new ErreurTikz('\\end{tikzcd} manquant'); P.push(...sousProgramme(commutatif(o, L.s.slice(L.i, f)))); L.i = f + 12; continue; }
      if (n === 'scope') { P.push({ c: 'scope', o, corps: bloc(L, 'scope') }); continue; }
      if (n === 'pgfinterruptboundingbox') { P.push({ c: 'scope', o: '', horsCadre: true, corps: bloc(L, n) }); continue; }
      if (n === 'pgfonlayer') { const calque = L.argument().trim(); P.push({ c: 'scope', o: '', calque, corps: bloc(L, 'pgfonlayer') }); continue; }
      if (Object.hasOwn(REPERES, n)) { P.push({ c: 'repere', o: [REPERES[n], o].filter(Boolean).join(','), polaire: n === 'polaraxis', corps: bloc(L, n) }); continue; }
      if (n === 'groupplot') { const G = []; for (const x of bloc(L, n)) if (x.c === 'suivant') G.push({ c: 'repere', o: x.o, corps: [] }); else if (G.length) G.at(-1).corps.push(x); else P.push(x); P.push({ c: 'reperes', o, l: G }); continue; }
      throw new ErreurTikz(`Environnement non pris en charge : ${n}`);
    }
    if (c === 'xymatrix') { const f = L.s.indexOf('{', L.i), r = L.s.slice(L.i, f); L.i = f; P.push(...sousProgramme(xymatrix(r, L.argument()))); continue; }
    if (c === 'tikzcdset') { L.argument(); continue; }
    if (c === 'tikz') { const o = L.option(); L.blancs(); P.push({ c: 'scope', o, corps: L.c === '{' ? sousProgramme(L.groupe()) : [instruction(L)] }); continue; }
    if (c === 'scoped') { P.push({ c: 'scope', o: L.option(), corps: [instruction(L)] }); continue; }
    const r = lisInstruction(L, c, debut);
    if (r) { P.push(r); if (L.principal) r.ou = ligne(L.s, ou); }
  }
  if (fermeture) throw new ErreurTikz(`\\end{${fermeture}} manquant`);
  return P;
}
const instruction = L => { L.blancs(); const d = L.extrait(); return lisInstruction(L, L.commande(), d); };

/** Registres de TeX : \newcount\a et \newdimen\l, puis \a=3, \l=2cm, \advance\a by 1, \multiply et \divide. */
function registre(L, c) {
  if (c === 'newcount') { L.blancs(); const n = L.commande(); table.registres.set(n, 'nombre'); return { c: 'calcul', n, v: '0', entier: true }; }
  const op = { advance: '+', multiply: '*', divide: '/' }[c], s = L.s.slice(L.i), m = op ? /^\s*\\([A-Za-z@]+)\s*(?:by(?![A-Za-z]))?/.exec(s) : /^\s*=/.exec(s), n = op ? m?.[1] : c;
  if (!m || !table.registres.has(n)) return null;
  const q = /^\s*([-+]?)\s*(?:([\d.]*)(\\[A-Za-z@]+)|([\d.]+)\s*(pt|cm|mm|ex|em|in|bp|sp|pc)?(?![A-Za-z]))\s?/.exec(s.slice(m[0].length));
  if (!q) throw new ErreurTikz(`\\${n} attend un nombre ou une longueur.`);
  L.i += m[0].length + q[0].length;
  const x = q[1] + (q[3] ? (q[2] ? `${q[2]}*` : '') + q[3] : q[4] + (q[5] || '')), v = op ? `(\\${n}${op}(${x}))` : `(${x})`;
  return table.registres.get(n) === 'nombre' ? { c: 'calcul', n, v, entier: true } : { c: 'def', n, v };
}
function lisInstruction(L, c, debut) {
  const reg = registre(L, c); if (reg) return reg;
  if (ESPACES.has(c)) { const m = /^\s*(?:\\[A-Za-z@]+\s*(?:by\b)?)?\s*=?\s*[-+]?\s*(?:[\d.]+|\\[A-Za-z@]+)?\s*(?:pt|cm|mm|ex|em|in|bp|sp)?/.exec(L.s.slice(L.i)); L.i += m[0].length; return null; }
  if (c === 'ctikzset') return { c: 'circuit', v: L.argument() };
  if (c === 'DeclareMathOperator') { if (L.blancs().c === '*') L.i++; const n = L.argument().trim().slice(1), v = `\\operatorname{${L.argument()}}`; apprend(n, simple(0), v); return { c: 'def', n, v }; }
  if (c === 'expandafter' || c === 'long' || c === 'outer' || c === 'protected' || c === 'noexpand') { L.blancs(); const d = L.extrait(); return L.c === '\\' ? lisInstruction(L, L.commande(), d) : null; }
  if (c === 'def' || c === 'edef' || c === 'gdef' || c === 'xdef') {
    L.blancs(); let n = L.commande(), calcule = null;
    if (n === 'csname') { const f = L.s.indexOf('\\endcsname', L.i); if (f < 0) throw new ErreurTikz('\\endcsname manquant'); calcule = L.s.slice(L.i, f).trim(); L.i = f + 10; n = ''; } /* \def\csname a\i\endcsname : le nom se calcule */
    const o = L.s.indexOf('{', L.i); if (!n && !calcule || o < 0) throw new ErreurTikz(`Définition illisible : « ${debut} »`);
    let q = L.s.slice(L.i, o); if (/^(?:_[A-Za-z]\w*)+\s*$/.test(q)) { n += q.trim(); q = ''; } /* \def\in_out_x{…} */
    const g = c[0] === 'g' || c[0] === 'x', e = c[0] === 'e' || c[0] === 'x'; L.i = o;
    if (q.includes('#')) { const m = motif(q), v = L.argument(); if (n) apprend(n, m, v); return { c: 'macro', n, g, m, k: m.l.length, v, calcule }; }
    const v = L.argument(); if (n) apprend(n, simple(0), v); return { c: 'def', n, g, e, v, calcule };
  }
  if (c === 'newif') { L.blancs(); const n = L.commande(); table.si.add(n); apprend(n.slice(2) + 'true', simple(0), ''); apprend(n.slice(2) + 'false', simple(0), ''); return { c: 'calcul', n, v: '0', bascule: n.slice(2) }; }
  if (/^(?:new|provide|set)(?:boolean|bool|toggle)$|^toggle(?:true|false)$|^bool(?:true|false)$/.test(c)) { const n = 'bool' + nomCle(L.argument()), v = c.startsWith('set') ? L.argument().trim() : /true$/.test(c) ? 'true' : 'false'; return { c: 'calcul', n, v }; }
  if (/^(?:New|Renew|Provide|Declare)DocumentCommand$/.test(c)) { L.blancs(); const n = L.c === '{' ? L.groupe().trim().slice(1) : L.commande(), m = documente(L.argument()), v = L.argument(); apprend(n, m, v); return m.l.length ? { c: 'macro', n, m, k: m.l.length, v } : { c: 'def', n, v }; }
  if (c === 'readlist') { if (L.blancs().c === '*') L.i++; L.blancs(); const n = L.commande(), v = L.blancs().c === '\\' ? '\\' + L.commande() : L.argument(); return { c: 'liste', n, v }; } /* listofitems : \L[1] est le premier élément, \Llen leur nombre */
  if (c === 'global') { L.blancs(); const d = L.extrait(), r = lisInstruction(L, L.commande(), d); if (r) r.g = true; return r; }
  if (c === 'newcommand' || c === 'renewcommand' || c === 'providecommand' || c === 'DeclareRobustCommand') {
    L.blancs(); if (L.c === '*') L.i++; L.blancs();
    const n = L.c === '{' ? L.groupe().trim().slice(1) : L.commande(), k = +(L.option() || 0), d = L.blancs().c === '[' ? L.option() : undefined;
    const v = L.argument(), m = simple(k, d); apprend(n, m, v); return k ? { c: 'macro', n, k, m, v } : { c: 'def', n, v };
  }
  if (c === 'let') { L.blancs(); const n = L.commande(); L.prend('='); L.blancs(); if (L.c !== '\\') { const v = L.c; L.i++; return { c: 'def', n, e: true, v }; } const b = L.commande(); if (table.L.has(b)) table.L.set(n, table.L.get(b)); return { c: 'egale', n, b }; }
  if (c === 'pgfmathsetlengthmacro') { L.blancs(); const n = L.c === '{' ? L.groupe().trim().slice(1) : L.commande(); return { c: 'def', n, e: true, v: `(${L.argument()})` }; }
  if (c === 'pgfmathsetmacro' || c === 'pgfmathtruncatemacro') {
    L.blancs(); const n = L.c === '{' ? L.groupe().trim().slice(1) : L.commande();
    return { c: 'calcul', n, v: L.argument(), entier: c[7] === 't' };
  }
  if (c === 'pgfmathsetlength' || c === 'setlength' || c === 'addtolength' || c === 'newlength' || c === 'newdimen') {
    L.blancs(); const n = L.c === '{' ? L.groupe().trim().slice(1) : L.commande(); if (c[0] === 'n') { table.registres.set(n, 'longueur'); return { c: 'def', n, v: '0pt' }; }
    const v = L.argument(); return { c: 'def', n, v: c[0] === 'a' ? `(\\${n}+(${v}))` : `(${v})` };
  }
  if (c === 'newcounter' || c === 'setcounter' || c === 'addtocounter' || c === 'stepcounter' || c === 'refstepcounter') {
    const n = 'the' + L.argument().trim(); if (c === 'newcounter') L.option();
    return { c: 'calcul', n, g: true, entier: true, v: c === 'newcounter' ? '0' : c === 'setcounter' ? L.argument() : `\\${n}+(${c === 'addtocounter' ? L.argument() : 1})` };
  }
  if (c === 'pgfmathdeclarefunction') { if (L.blancs().c === '*') L.i++; const n = nu(L.argument()), k = +L.argument(), v = L.argument(), m = /\\pgfmathparse\s*\{/.exec(v); if ((v.match(/\\(?:pgfmath(?:parse|setmacro|truncatemacro)|if[a-z]+|let|[ex]?def)(?![A-Za-z])/g) || []).length > 1) return { c: 'fonction', n, k, v: v.replace(/#(\d)/g, (_, j) => `\\mt${'abcdefghi'[j - 1]} `) }; const i = m ? m.index + m[0].length - 1 : -1, f = (i < 0 ? v : v.slice(i + 1, groupe(v, i))).replace(/#(\d)/g, (_, j) => `(mt${'abcdefghi'[j - 1]})`); return { c: 'styles', v: `declare function={${n}(${[...'abcdefghi'].slice(0, k).map(z => 'mt' + z).join(',')})=${f};}` }; }
  if (c === 'pgfplotsset') { const [a, b] = [[], []]; for (const [k, x] of options(L.argument())) if (/\/\./.test(k)) a.push(`${k}={${x === true ? '' : x}}`); else if (k !== 'compat') b.push(x === true ? k : `${k}={${x}}`); if (b.length) a.push(`every axis/.append style={${b.join(',')}}`); return a.length ? { c: 'styles', v: a.join(',') } : null; }
  if (c === 'tikzfading') return { c: 'fondu', o: L.option() };
  if (c === 'pgfdeclarefading') { const n = L.argument(), v = L.argument(); return { c: 'fondu', n, v, corps: /\\pgfuseshading/.test(v) ? null : sousProgramme(v.replace(/\\(?:end)?tikzpicture(?![A-Za-z])(?:\s*\[[^\]]*\])?/g, '')) }; }
  if (c === 'tdplotsetmaincoords') return { c: 'vue', a: L.argument(), b: L.argument() };
  if (c === 'nextgroupplot') return { c: 'suivant', o: L.option() };
  if (c === 'graph') { const s = L.jusquePointVirgule('\\graph'), G = new Lecteur(s), o = G.option(); return { c: 'scope', o: '', corps: sousProgramme(graphe(o, G.argument())) }; }
  if (c === 'spy') { const G = new Lecteur(L.jusquePointVirgule('\\spy')), o = G.option(); if (!G.mot('on')) throw new ErreurTikz('\\spy attend « on (point) in node at (point) »'); const sur = lisCoord(G).c; G.mot('in'); G.mot('node'); return { c: 'loupe', o, sur, n: lisNoeud(G) }; }
  if (c === 'iftoggle' || c === 'ifbool') return { c: 'si', test: `\\bool${nomCle(L.argument())}`, oui: sousProgramme(L.argument()), non: sousProgramme(L.argument()) };
  if (c === 'ifnumcomp' || c === 'ifdimcomp') { const a = L.argument(), o = L.argument().trim(), b = L.argument(); return { c: 'si', test: `(${a})${o === '=' ? '==' : o}(${b})`, oui: sousProgramme(L.argument()), non: sousProgramme(L.argument()) }; }
  if (/^ifnum(?:less|greater|equal|odd)$/.test(c)) { const s = { less: '<', greater: '>', equal: '==' }[c.slice(5)], a = L.argument(); return { c: 'si', test: s ? `(${a})${s}(${L.argument()})` : `isodd(${a})`, oui: sousProgramme(L.argument()), non: sousProgramme(L.argument()) }; }
  if (c === 'ifstrequal') return { c: 'si', egal: [L.argument(), L.argument()], oui: sousProgramme(L.argument()), non: sousProgramme(L.argument()) };
  if (c === 'ifthenelse') return { ...condition(L.argument()), oui: sousProgramme(L.argument()), non: L.blancs().c === '{' ? sousProgramme(L.argument()) : [] };
  if (c === 'whiledo') return { c: 'boucle', avant: [], ...condition(L.argument(), 'boucle'), apres: sousProgramme(L.argument()) };
  if (c === 'loop') {
    const f = L.s.indexOf('\\repeat', L.i), t = L.s.slice(L.i, f), i = Math.max(t.lastIndexOf('\\ifnum'), t.lastIndexOf('\\ifdim')); if (f < 0 || i < 0) throw new ErreurTikz('\\loop attend \\ifnum … \\repeat');
    L.i = f + 7; const q = compare(t.slice(i + 6)); return { c: 'boucle', avant: sousProgramme(t.slice(0, i)), test: q.test, apres: sousProgramme(t.slice(i + 6 + q.fin)) };
  }
  if (c === 'tikz@scan@one@point') { const m = /^\s*(?:\\[A-Za-z@]+)?\s*/.exec(L.s.slice(L.i)); if (L.s[L.i + m[0].length] === '(') L.i += m[0].length; else L.blancs(); if (L.c === '\\') { const f = L.s.indexOf('\\relax', L.i), t = L.s.slice(L.i, f < 0 ? L.s.length : f).replace(/^\\pgfutil@firstofone/, '').trim(); L.i = f < 0 ? L.s.length : f; return { c: 'scrute', v: t }; } return { c: 'scrute', v: `(${L.groupe()})` }; } /* le point en \pgf@x, \pgf@y */
  if (c === 'pgfmathparse') return { c: 'calcul', n: 'pgfmathresult', v: L.argument() };
  if (c === 'pgfmathsetseed') return { c: 'graine', v: L.argument() };
  if (c === 'definecolor') return { c: 'couleur', n: L.argument().trim(), m: L.argument().trim(), v: L.argument() };
  if (c === 'colorlet') { const n = L.argument().trim(); L.option(); return { c: 'alias', n, v: L.argument().trim() }; }
  if (/^pgfdeclare(?:vertical|horizontal|radial)shading$/.test(c)) { const n = L.argument().trim(); L.option(); return { c: 'nuancier', n, genre: c[10], t: L.argument(), v: L.argument() }; }
  if (c === 'pgfdeclarelindenmayersystem') return { c: 'systeme', n: L.argument().trim(), v: L.argument() };
  if (c === 'pgfkeyssetvalue') { const k = L.argument(); return { c: 'styles', v: `${k}/.initial={${L.argument()}}` }; }
  if (c === 'pgfkeys') {
    const v = L.argument(); if (/^\s*\/tikz\//.test(v)) return { c: 'styles', v };
    // Hors du dossier /tikz, rien ne concerne le dessin, sauf une valeur que l'auteur range pour la relire.
    let dossier = ''; const garde = [];
    for (const x of coupe(v, ',').map(x => x.trim())) { const cd = /^(\/.*?)\/\.cd$/.exec(x); if (cd) dossier = cd[1] + '/'; else if (/^[^={]*\/\.initial\s*=/.test(x)) garde.push(x[0] === '/' ? x : dossier + x); }
    return garde.length ? { c: 'styles', v: garde.join(',') } : null;
  }
  if (c === 'tikzset' || c === 'tikzstyle') {
    if (c === 'tikzset') return { c: 'styles', v: L.argument() };
    const n = L.argument().trim(); L.prend('='); return { c: 'styles', v: `${n}/.style={${L.option()}}` };
  }
  if (c === 'pgfplotsinvokeforeach') { const l = L.argument(), v = L.argument(); return { c: 'pour', v: ['mtelement'], liste: liste(l), evalue: [], avant: [], retient: [], corps: sousProgramme(v.replace(/#?#1/g, '\\mtelement ')) }; }
  if (c === 'foreachitem') { L.blancs(); const n = L.macro(); L.blancs(); if (L.commande() !== 'in') throw new ErreurTikz('« \\in » attendu dans \\foreachitem'); L.blancs(); const l = L.macro(); L.option(); return { c: 'pour', v: [n], elements: l, compte: n + 'cnt', evalue: [], avant: [], retient: [], corps: L.blancs().c === '{' ? sousProgramme(L.groupe()) : [instruction(L)] }; }
  if (c === 'foreach' || c === 'pgfplotsforeachungrouped') return pour(L, s => sousProgramme(s), () => [instruction(L)]);
  if (SI.test(c) || table.si.has(c)) { const q = siFi(L, c); return { ...q, oui: sousProgramme(q.oui), non: q.non === null ? [] : sousProgramme(q.non) }; }
  if (table.L.has(c) && !TRACES.has(c)) {
    let m = table.L.get(c); const a = arguments_(L, m, c); L.blancs();
    if (!m.l.length && !m.debut) { /* \def\angle{\tikz@angle} : les arguments qui suivent sont ceux de l'autre commande */
      const q = /\\([A-Za-z@]+)\s*$/.exec(m.v), w = q && table.L.get(q[1]); if (w && (w.l.length || w.debut)) { const d = L.i; arguments_(L, w, q[1]); const t = L.s.slice(d, L.i); L.blancs(); const f = w.ouvert && !L.fin ? L.jusquePointVirgule('\\' + c) + ';' : ''; if (!f && L.c === ';') L.i++; return { c: 'appel', n: c, a: [], fin: t + f, debut, connu: true }; }
    } /* « \repere{2} node {$x$}; » : la fin de la ligne complète le tracé ouvert par la commande */
    const fin = m.ouvert && !L.fin ? L.jusquePointVirgule('\\' + c) + ';' : ''; if (!fin && L.c === ';') L.i++;
    return { c: 'appel', n: c, a, fin, debut, connu: true };
  }
  if (TRACES.has(c) && /^\s*(?:\[[^\]]*\])?\s*graph\b/.test(L.s.slice(L.i, L.i + 200))) { const o = L.option(); L.mot('graph'); const q = L.option(), g = L.argument(); L.blancs(); const reste = L.jusquePointVirgule('\\' + c); return { c: 'scope', o, corps: sousProgramme(graphe(q, g)).concat(reste.trim() ? sousProgramme(`\\path ${reste};`) : []) }; }
  if (TRACES.has(c)) return { c: 'trace', cmd: c, p: chemin(L.jusquePointVirgule('\\' + c)) };
  if (c === 'node' || c === 'coordinate') { const s = L.jusquePointVirgule('\\' + c); return { c: 'trace', cmd: 'path', p: chemin(c + s) }; }
  if (c === 'pic') return { c: 'trace', cmd: 'path', p: chemin('pic' + L.jusquePointVirgule('\\pic')) };
  if (c === 'matrix') return matrice(L.jusquePointVirgule('\\matrix'));
  if (c === 'addplot') { const plus = L.blancs().c === '+'; if (plus) L.i++; return courbe(L, plus); }
  if (c === 'addlegendentry' || c === 'addlegendentryexpanded') { L.option(); return { c: 'legende', l: [L.argument()] }; }
  if (c === 'legend') return { c: 'legende', l: coupe(L.argument(), ',').map(nu) };
  if (c === 'tkzTabInit') { const o = L.option(), l = L.argument(), x = L.argument(); return { c: 'tab', q: 'init', o, l, x }; }
  if (c === 'tkzTabLine') { L.option(); return { c: 'tab', q: 'signe', l: L.argument() }; }
  if (c === 'tkzTabVar') { L.option(); return { c: 'tab', q: 'var', l: L.argument() }; }
  if (c === 'tkzTabVal' || c === 'tkzTabTan') { const o = L.option(); return { c: 'tab', q: c === 'tkzTabVal' ? 'valeur' : 'tangente', o, a: c === 'tkzTabVal' ? [L.argument(), L.argument(), L.argument(), L.argument(), L.argument()] : [L.argument(), L.argument(), L.argument(), L.argument()] }; }
  if (c === 'tkzTabSlope') { L.option(); return { c: 'tab', q: 'pente', l: L.argument() }; }
  if (c === 'tkzTabIma') { L.option(); return { c: 'tab', q: 'image', a: [L.argument(), L.argument(), L.argument(), L.argument()] }; }
  if (c === 'solide' || SCHEMAS.has(c)) { /* \\solide[options]{type}, \\arbre[options]{…} … */
    const o = L.option(), a = []; while (L.blancs().c === '{') a.push(L.groupe()); if (L.c === ';') L.i++;
    if (c === 'solide' && !a.length) throw new ErreurTikz('\\solide attend un type : \\solide{cube}');
    return c === 'solide' ? { c: 'solide', n: c, o, type: a[0], a } : { c: 'schema', n: c, o, a, debut };
  }
  if (/^tkz[A-Z]/.test(c)) { /* tkz-euclide : arguments [..] (..) {..} dans l'ordre où ils viennent */
    const a = []; while ('[({'.includes(L.blancs().c || ' ')) a.push([L.c, L.groupe()]);
    if (L.c === ';') L.i++; return { c: 'euclide', n: c, a };
  }
  if (Object.hasOwn(PGF, c)) { const a = []; for (let i = 0; i < PGF[c]; i++) { L.blancs(); if (L.c === '\\') a.push('\\' + L.commande()); else a.push(L.argument()); } return { c: 'pgf', n: c, a }; }
  if (c.startsWith('tdplot')) return tdplot(L, c, sousProgramme);
  if (c === 'usetikzlibrary') { L.option(); const n = L.blancs().c === '{' ? L.argument() : ''; return estClassique(n) ? { c: 'styles', v: CLASSIQUE } : null; }
  if (IGNOREES.has(c)) { L.option(); if (L.blancs().c === '{') L.groupe(); return null; }
  /* appel d'une macro à arguments, définie par \newcommand */
  const d0 = L.i, a = [], o = L.blancs().c === '[' ? L.option() : undefined;
  while (L.blancs().c === '{') a.push(L.groupe());
  if (/^(?:[([+]|--|\.\.|(?:node|to|edge|coordinate|circle|rectangle|arc|cycle|grid|plot)\b)/.test(L.s.slice(L.i, L.i + 12))) L.jusquePointVirgule('\\' + c); else if (L.c === ';') L.i++;
  return { c: 'appel', n: c, a, o, debut, brut: L.s.slice(d0, L.i) };
}
const SI = /^if(?:num|dim|odd|x|true|false|pdftex|luatex|xetex|defined)$/;
/* \ifnum… \else … \fi : la condition et les deux textes. */
function siFi(L, c) {
  let p = 0, k = L.i, sinon = -1; const s = L.s;
  const re = /\\(if[A-Za-z@]*|else|fi)(?![A-Za-z@])/g; re.lastIndex = k; let m;
  while ((m = re.exec(s))) { if (m[1] !== 'fi' && m[1] !== 'else' && !SI.test(m[1]) && !table.si.has(m[1])) continue; if (m[1] === 'fi') { if (!p) break; p--; } else if (m[1] === 'else') { if (!p) sinon = m.index; } else p++; }
  if (!m) throw new ErreurTikz('\\fi manquant');
  const t = s.slice(k, m.index), x = c === 'ifodd' ? /^\s*(\\?[A-Za-z]+|\d+)\s*/.exec(t) : c === 'ifx' ? /^\s*(\\[A-Za-z]+|.)\s*(\\[A-Za-z]+|.)/.exec(t) : null;
  const q = table.si.has(c) ? { test: '\\' + c, fin: 0 } : c === 'ifdefined' ? (y => ({ defini: y[1], fin: y[0].length }))(/^\s*\\([A-Za-z@]+)\s*/.exec(t) || ['', '']) : c === 'iftrue' || c === 'ifpdftex' ? { test: '1', fin: 0 } : c === 'iffalse' || c === 'ifluatex' || c === 'ifxetex' ? { test: '0', fin: 0 } : c === 'ifodd' && x ? { test: `isodd(${x[1]})`, fin: x[0].length } : c === 'ifx' && x ? { egal: [x[1], x[2]], fin: x[0].length } : compare(t);
  const deb = k + q.fin, finOui = sinon < 0 ? m.index : sinon;
  L.i = m.index + 3;
  return { c: 'si', test: q.test, egal: q.egal, defini: q.defini, oui: s.slice(deb, finOui), non: sinon < 0 ? null : s.slice(sinon + 5, m.index) };
}
function compare(t) {
  const q = /^([^<>=]+)([<>=])\s*([-+]?\s*(?:\\numexpr[^\\]*(?:\\(?!relax)[A-Za-z]+[^\\]*)*|[\d.]*\\(?!else(?![A-Za-z@])|fi(?![A-Za-z@])|relax)[A-Za-z@]+(?:\s*(?:pt|cm|mm|ex|em)(?![A-Za-z]))?|[\d.]+(?:\s*(?:pt|cm|mm|ex|em)(?![A-Za-z]))?))(?:\\relax)?\s*/.exec(t);
  if (!q) throw new ErreurTikz(`Condition illisible : « ${t.slice(0, 26).trim()} »`);
  const net = z => z.replace(/\\(?:the)?numexpr|\\relax/g, ' '); return { test: `(${net(q[1])})${q[2] === '=' ? '==' : q[2]}(${net(q[3])})`, fin: q[0].length };
}
/** Test du paquet ifthen : \isodd{…}, \equal{a}{b}, \and, \or, \not. */
function condition(s, c = 'si') {
  const m = /^\s*\\equal\s*\{([\s\S]*?)\}\s*\{([\s\S]*?)\}\s*$/.exec(s); if (m) return { c, egal: [m[1], m[2]] };
  const egaux = []; s = s.replace(/\\equal\s*\{([^{}]*)\}\s*\{([^{}]*)\}/g, (_, a, b) => { egaux.push([a, b]); return ` \\mtegal${'abcdefghij'[egaux.length - 1]} `; }).replace(/\\lengthtest\s*\{([^{}]*)\}/g, ' ($1) ').replace(/\\boolean\s*\{([^{}]*)\}/g, (_, b) => ` \\bool${nomCle(b)} `);
  return { c, egaux, test: s.replace(/\\isodd\s*\{([^{}]*)\}/g, ' isodd($1) ').replace(/\\not(?![A-Za-z])/g, ' ! ').replace(/\\and(?![A-Za-z])|\\AND/g, '§&&§').replace(/\\or(?![A-Za-z])|\\OR/g, '§||§').replace(/\\\(/g, '(').replace(/\\\)/g, ')').split('§').map(x => (x === '&&' || x === '||' ? x : `(${x.replace(/(^|[^<>=!])=(?!=)/g, '$1==')})`)).join('') };
}

/* evaluate : « \\x as \\y using … » ou un petit calcul « \\x=…; \\y=…; ». */
function evalue(s) {
  const m = /^\\([A-Za-z@]+)(?:\s+as\s+\\([A-Za-z@]+))?(?:\s+using\s+([\s\S]+))?;?$/.exec(s.trim()); if (m) return { evalue: [{ a: m[2] || m[1], f: m[3] || '\\' + m[1] }], avant: [] };
  return { evalue: [], avant: tikzmath(s) };
}
function boucle(o, E) {
  const lire = n => { const e = o.find(x => x[0] === n); return e && e[1]; }, k = lire('count') && /^\s*\\([A-Za-z@]+)(?:\s+from\s+([\s\S]+))?/.exec(lire('count'));
  return { compte: k && k[1], depuis: k && k[2], calcule: !!o.find(x => x[0] === 'parse' && x[1] !== 'false'), evalue: E.flatMap(x => x.evalue), avant: E.flatMap(x => x.avant), retient: o.filter(x => x[0] === 'remember').flatMap(x => coupe(nu(x[1]).replace(/;\s*$/, ''), ',')).map(x => /^\s*\\([A-Za-z@]+)\s+as\s+\\([A-Za-z@]+)(?:\s*\(initially\s+([\s\S]+)\))?\s*$/.exec(x)).filter(Boolean).map(m => ({ a: m[1], b: m[2], i: m[3] === undefined ? undefined : nu(m[3]) })) };
}
function pour(L, lisBloc, lisUne) {
  const v = [], avant = L.option(); /* les options se lisent avant ou après les variables */
  for (;;) { L.blancs(); if (L.c === '/' || L.c === ',') { L.i++; continue; } if (L.c !== '\\') break; v.push(L.macro()); }
  const o = options([avant, L.option()].filter(Boolean).join(',')), entier = o.find(x => x[0] === 'use int' || x[0] === 'use float'), E = o.filter(x => x[0] === 'evaluate' && x[1] !== true).map(x => evalue(nu(x[1]))), m0 = entier && /^([\s\S]+?)\s+to\s+([\s\S]+)$/.exec(entier[1]);
  if (m0) { L.mot('in'); L.blancs(); return { c: 'pour', v, liste: liste(`${m0[1]},...,${m0[2]}`), ...boucle(o, E), corps: L.c === '{' ? lisBloc(L.groupe()) : lisUne() }; }
  if (!L.mot('in')) throw new ErreurTikz('« in » attendu dans \\foreach');
  L.blancs();
  const l = L.c === '\\' ? '\\' + L.commande() : L.argument();
  L.blancs();
  const corps = L.c === '{' ? lisBloc(L.groupe()) : lisUne();
  return { c: 'pour', v, liste: liste(l), ...boucle(o, E), corps };
}
/** Liste d'un \foreach : éléments découpés à l'avance quand c'est possible. */
export const liste = l => ({ brut: l, l: /^\\[A-Za-z]+$/.test(l.trim()) ? null : coupe(l, ',').map(x => x.trim()) });

/** Cases d'un tableau : « & » et « \\\\ » hors des accolades et des environnements, avec leurs écarts « &[1em] », « \\\\[1em] ». */
export function cellules(s) {
  const L = [[]], g = { L, l: {}, c: {} }; let t = '', p = 0, e = 0; const finCase = () => { L.at(-1).push(t.trim()); t = ''; }, ecart = i => { let k = i; while (/\s/.test(s[k] || '')) k++; if (s[k] !== '[') return [i, '']; const f = groupe(s, k), x = s.slice(k + 1, f).trim(); return /^-?[\d.]+\s*[a-z]{2}|^(?:tiny|small|scriptsize|normal|large|huge)$/.test(x) ? [f + 1, x] : [i, '']; };
  for (let i = 0; i < s.length;) {
    const c = s[i];
    if (c === '\\') {
      if (s[i + 1] === '\\' && !p && !e) { finCase(); const [k, x] = ecart(i + 2); i = k; if (x) g.l[L.length] = x; L.push([]); continue; }
      const m = /^\\(begin|end)\s*\{/.exec(s.slice(i, i + 12)); if (m) e += m[1] === 'begin' ? 1 : -1;
      t += s.slice(i, i + 2); i += 2; continue;
    }
    if (c === '{') p++; else if (c === '}') p--;
    if (c === '&' && !p && !e) { finCase(); const [k, x] = ecart(i + 1); i = k; if (x) g.c[L.at(-1).length] = x; continue; }
    t += c; i++;
  }
  finCase(); if (L.length > 1 && !L.at(-1).join('')) L.pop();
  return g;
}
function matrice(s) {
  const L = new Lecteur(s);
  let o = '', nom = '', at = null;
  for (;;) { L.blancs(); if (L.c === '[') o += (o ? ',' : '') + L.groupe(); else if (L.c === '(') nom = L.groupe().trim(); else if (L.mot('at')) { L.blancs(); at = coordonnee(L.groupe()); } else break; }
  const corps = L.argument();
  const g = cellules(/ampersand replacement\s*=\s*\\&/.test(o) ? corps.replace(/\\&/g, '&') : corps);
  return { c: 'matrice', o, nom, at, lignes: g.L, gl: g.l, gc: g.c };
}
function courbe(L, plus) {
  L.blancs(); const trois = L.c === '3'; if (trois) { L.i++; if (L.blancs().c === '+') { L.i++; plus = true; } }
  const o = L.option();
  L.blancs();
  let g;
  if (L.mot('fill')) { L.mot('between'); const q = options(L.option()); g = { t: 'entre', o: q }; }
  else if (L.mot('coordinates')) { L.blancs(); g = { t: 'points', l: points(L.argument()) }; }
  else if (L.c === '(') { const q = coupe(L.groupe(), ','); g = { t: 'param', x: nu(q[0]), y: nu(q[1] || '0'), z: q[2] === undefined ? null : nu(q[2]) }; }
  else if (L.c === '{') g = { t: 'expr', y: L.groupe() };
  else if (L.mot('table')) { const q = L.option(); L.blancs(); if (L.c !== '{') throw new ErreurTikz('\\addplot table lit ses valeurs entre accolades.'); g = { t: 'points', l: tableDe(q, L.groupe()) }; }
  else throw new ErreurTikz(`Courbe illisible : « ${L.extrait()} »`);
  const r = L.jusquePointVirgule('\\addplot');
  return { c: 'courbe', plus, trois, o, g, suite: /\\closedcycle/.test(r) ? 'ferme' : '', p: /\bnode\b/.test(r) ? chemin(r.replace(/\\closedcycle/, '')) : null };
}
function points(s) {
  const r = [];
  let k = 0;
  while (k < s.length) { if (s[k] === '(') { const f = groupe(s, k), q = coupe(s.slice(k + 1, f), ',').map(nu), pm = /\+-\s*$/.test(s.slice(Math.max(0, k - 6), k)); k = f + 1; if (pm && r.length) r.at(-1).err = q; else r.push(q); } else k++; }
  return r;
}
/** \addplot table[x=t, y=v, row sep=\\, col sep=comma] { … } : lignes et colonnes écrites sur place. */
function tableDe(o, s) {
  const O = Object.fromEntries(options(o)), sep = { comma: ',', semicolon: ';', colon: ':', '&': '&' }[O['col sep']], L = s.split(/\\\\/.test(O['row sep'] || '') || O['row sep'] === '\\' ? /\\\\/ : /\n/).map(l => l.trim()).filter(l => l && l[0] !== '#').map(l => (sep ? l.split(sep) : l.split(/\s+/)).map(nu));
  const entete = O.header === 'false' ? null : L.length && L[0].some(x => !/^[-+.\d]/.test(x) && x !== 'nan') ? L.shift() : null;
  const col = (k, i) => { if (O[`${k} index`] !== undefined) return +O[`${k} index`]; const n = O[k]; if (n === undefined || n === true) return i; const j = entete ? entete.indexOf(n) : -1; if (j < 0) throw new ErreurTikz(`Colonne inconnue dans le tableau : ${n}`); return j; };
  const val = (k, i) => { const e = O[`${k} expr`]; if (e === undefined) { const j = col(k, i); return l => l[j]; } return (l, n) => e.replace(/\\thisrowno\s*\{(\d+)\}/g, (_, j) => `(${l[+j]})`).replace(/\\thisrow\s*\{([^{}]*)\}/g, (_, c) => `(${l[entete ? entete.indexOf(c.trim()) : 0]})`).replace(/\\coordindex(?![A-Za-z])/g, n); };
  const X = val('x', 0), Y = val('y', 1), Z = O.z !== undefined || O['z index'] !== undefined || O['z expr'] !== undefined || (L[0] && L[0].length === 3 && O.y === undefined) ? val('z', 2) : null, E = O['y error'] !== undefined || O['y error index'] !== undefined ? val('y error', 2) : null;
  return L.map((l, n) => { const r = Z ? [X(l, n), Y(l, n), Z(l, n)] : [X(l, n), Y(l, n)]; if (r.some(x => x === undefined)) throw new ErreurTikz(`Ligne incomplète dans le tableau : « ${l.join(' ')} »`); if (E) r.err = ['0', E(l, n)]; return r; });
}

/* ---------- coordonnées ---------- */
const memoCoord = new Map();
/** Analyse le contenu d'une coordonnée (sans ses parenthèses). */
export function coordonnee(brut) {
  let c = memoCoord.get(brut);
  if (!c) { c = lisCoordonnee(brut.trim()); if (memoCoord.size > 8000) memoCoord.clear(); memoCoord.set(brut, c); }
  return c;
}
function lisCoordonnee(s) {
  if (/\\if(?:num|odd|dim)(?![A-Za-z])/.test(s)) return { t: 'cond', s };
  if (s[0] === '$') { const f = coupe(s.slice(1), '$')[0]; return { t: 'calc', l: termes(f) }; } /* ce qui suit le second $ ne compte pas */
  if (s[0] === '(' && groupe(s, 0) === s.length - 1) return coordonnee(s.slice(1, -1)); /* at ((0,0)) */
  if (s[0] === '[') { const f = groupe(s, 0); return { t: 'opt', o: s.slice(1, f), c: coordonnee(s.slice(f + 1)) }; }
  let m = /^(axis cs|canvas cs|xyz cs|canvas polar cs|xy polar cs|barycentric cs|axis description cs|rel axis cs|perpendicular cs|xyz spherical cs|xyz cylindrical cs|tpp cs)\s*:\s*([\s\S]*)$/.exec(s);
  if (m) {
    if (m[1] === 'barycentric cs') return { t: 'bary', l: coupe(m[2], ',').map(x => x.split('=')).map(x => [x[0].trim(), x[1]]) };
    if (/spherical|cylindrical/.test(m[1])) { /* sphériques et cylindriques de la bibliothèque 3d */ const o = Object.fromEntries(coupe(m[2], ',').map(x => x.split('=').map(y => nu(y)))), R = `(${o.radius ?? 1})`, a = `(${o.angle ?? o.longitude ?? 0})`, h = `(${o.latitude ?? 0})`; return m[1].includes('sph') ? { t: 'xy', x: `${R}*cos(${h})*cos(${a})`, y: `${R}*cos(${h})*sin(${a})`, z: `${R}*sin(${h})` } : { t: 'xy', x: `${R}*cos(${a})`, y: `${R}*sin(${a})`, z: o.z ?? '0' }; }
    if (m[1].includes('polar')) { const o = Object.fromEntries(coupe(m[2], ',').map(x => x.split('=').map(y => y.trim()))); return { t: 'pol', a: o.angle || '0', r: o.radius || '1' }; }
    if (/=/.test(m[2])) { const o = Object.fromEntries(coupe(m[2], ',').map(x => x.split('=').map(y => nu(y)))); return { t: 'xy', x: o.x || '0', y: o.y || '0', z: o.z || null }; }
    if (m[1].includes('axis') && m[1] !== 'axis cs') { const q = coupe(m[2], ','); return { t: 'relaxe', x: nu(q[0]), y: nu(q[1]) }; }
    return coordonnee(nu(m[2]));
  }
  if (/\|-|-\|/.test(s) && (m = /^([\s\S]+?)\s*(\|-|-\|)\s*([\s\S]+)$/.exec(s))) return { t: 'perp', s: m[2], a: coordonnee(sansPar(m[1])), b: coordonnee(sansPar(m[3])) };
  const v = coupe(s, ',');
  if (v.length === 4) v.pop(); // TikZ ne lit que trois coordonnées
  if (v.length === 2 || v.length === 3) return { t: 'xy', x: nu(v[0]), y: nu(v[1]), z: v[2] === undefined ? null : nu(v[2]) };
  const p = coupe(s, ':'); if (p.length === 2 && Object.hasOwn(CAPS, p[0].trim())) p[0] = CAPS[p[0].trim()];
  if (p.length === 2) { const r = coupe(nu(p[1]), ' ').filter(Boolean), k = r.indexOf('and'); return { t: 'pol', a: nu(p[0]), r: k < 0 ? nu(p[1]) : r.slice(0, k).join(' '), r2: k < 0 ? null : r.slice(k + 1).join(' ') }; }
  if ((m = /^([\s\S]+?)\s*(\|-|-\|)\s*([\s\S]+)$/.exec(s))) return { t: 'perp', s: m[2], a: coordonnee(sansPar(m[1])), b: coordonnee(sansPar(m[3])) };
  if ((m = /^intersection of\s+([\s\S]+?)--([\s\S]+?)\s+and\s+([\s\S]+?)--([\s\S]+)$/.exec(s))) return { t: 'inter', l: m.slice(1).map(x => coordonnee(sansPar(x.trim()))) };
  return { t: 'nom', n: s };
}
export const CAPS = { up: '90', down: '-90', left: '180', right: '0', north: '90', south: '-90', west: '180', east: '0', 'north east': '45', 'north west': '135', 'south west': '-135', 'south east': '-45' };
const sansPar = s => { s = s.trim(); if (s[0] === '{') return nu(s); return s[0] === '(' && groupe(s, 0) === s.length - 1 ? s.slice(1, -1) : s; };

/* calc : 2*(A) + ($(B)!.5!(C)$) - (1,2) … */
export function termes(s) {
  const L = new Lecteur(s), R = [];
  let signe = 1;
  const coord = () => { L.blancs(); if (L.c !== '(') throw new ErreurTikz(`calc illisible : « ${s.trim()} »`); return coordonnee(L.groupe()); };
  while (!L.fin) {
    if (L.c === '+') { L.i++; continue; }
    if (L.c === '-') { L.i++; signe = -signe; continue; }
    let k = null;
    /* facteur éventuel : tout ce qui précède « *( » */
    const reste = L.s.slice(L.i);
    const parenthese = L.c === '(' || L.c === '{' ? groupe(L.s, L.i) + 1 : -1;
    const facteur = parenthese > 0 ? /^\s*\*/.test(L.s.slice(parenthese)) : true;
    if (facteur) {
      let p = 0, q = 0;
      for (; q < reste.length; q++) { const c = reste[q]; if ('({'.includes(c)) p++; else if (')}'.includes(c)) p--; if (c === '*' && !p && /^\s*\(/.test(reste.slice(q + 1)) && coordApres(reste, q + 1)) break; }
      if (q >= reste.length) throw new ErreurTikz(`calc illisible : « ${s.trim()} »`);
      k = nu(reste.slice(0, q)); L.i += q + 1;
    }
    const t = { signe, k, c: coord(), m: [] };
    L.blancs();
    while (L.c === '!') {
      L.i++; L.blancs();
      if (L.c === '(') { const c = coord(); if (!L.prend('!')) throw new ErreurTikz('calc : projection incomplète'); t.m.push({ t: 'proj', c, b: coord() }); }
      else {
        const f = L.s.indexOf('!', L.i);
        if (f < 0) throw new ErreurTikz(`calc illisible : « ${s.trim()} »`);
        const d = nu(L.s.slice(L.i, f)); L.i = f + 1; L.blancs();
        let a = null;
        if (L.c !== '(') { const g = L.s.indexOf(':', L.i); if (g < 0) throw new ErreurTikz(`calc illisible : « ${s.trim()} »`); a = nu(L.s.slice(L.i, g)); L.i = g + 1; }
        t.m.push({ t: 'entre', d, a, b: coord() });
      }
      L.blancs();
    }
    R.push(t); signe = 1;
  }
  return R;
}
const coordApres = (s, i) => { while (/\s/.test(s[i])) i++; const f = groupe(s, i); return !/^\s*[*/^]/.test(s.slice(f + 1)); };

/* ---------- chemins ---------- */
const memoChemin = new Map(); let passager = false; /* un chemin où le texte d'une commande a été copié ne se garde pas : elle peut changer */
/** `partiel` : un morceau de chemin (corps d'un \\foreach, d'une condition, d'une commande). Il peut finir par « -- » : son point vient ensuite. */
export function chemin(s, partiel = false) {
  const cle = table.n + (partiel ? '§§' : '§') + s; let r = memoChemin.get(cle);
  if (!r) { const p = passager; passager = false; r = operations(new Lecteur(s), partiel); const garde = !passager; passager = passager || p; if (!garde) return r; if (memoChemin.size > 4000) memoChemin.clear(); memoChemin.set(cle, r); }
  return r;
}
function lisCoord(L) {
  L.blancs();
  let rel = 0;
  for (let k = 0; k < 20 && L.c === '\\'; k++) { /* « -- \\A » : le texte de la commande prend sa place */
    const d = L.i, m = L.commande(), q = m && table.L.get(m); if (!q) { L.i = d; break; }
    L.s = L.s.slice(0, d) + developpe(q.v, arguments_(L, q, m)) + L.s.slice(L.i); L.i = d; passager = true; L.blancs();
  }
  if (L.voit('++')) { L.i += 2; rel = 2; } else if (L.c === '+') { L.i++; rel = 1; }
  let o = '';
  L.blancs();
  if (L.c === '[') { o = L.groupe(); L.blancs(); }
  if (L.c !== '(') throw new ErreurTikz(`Coordonnée attendue : « ${L.extrait() || 'fin de l’instruction'} »`);
  const c = coordonnee(L.groupe());
  return { c: o ? { t: 'opt', o, c } : c, rel };
}
const cibleDe = L => { const c = L.mot('cycle') ? 'cycle' : lisCoord(L); return c; };
function lisNoeud(L) {
  const n = { o: '', nom: null, at: null, tx: '' };
  for (;;) {
    L.blancs();
    if (L.c === '[') n.o += (n.o ? ',' : '') + L.groupe();
    else if (L.c === '(' && n.nom === null) n.nom = L.groupe().trim();
    else if (/^at[\s(]/.test(L.s.slice(L.i, L.i + 3))) { L.i += 2; L.blancs(); n.at = lisCoord(L).c; }
    else break;
  }
  if (L.c === '{') { n.tx = L.groupe(); n.boite = true; }
  return n;
}
const noeudsDe = L => { const l = []; while (L.mot('node')) l.push(lisNoeud(L)); while (L.mot('coordinate')) { const n = lisNoeud(L); n.coord = true; l.push(n); } return l; };

function operations(L, partiel = false) {
  const R = [];
  const arc = () => {
    L.blancs();
    if (L.c === '(') { const q = coupe(L.groupe(), ':'); if (q.length < 3) throw new ErreurTikz('arc attend (début:fin:rayon)'); const r = nu(q[2]).split(/\s+and\s+/); return { op: 'arc', a: nu(q[0]), b: nu(q[1]), rx: nu(r[0]), ry: r[1] ? nu(r[1]) : null }; }
    return { op: 'arc', o: L.option() };
  };
  while (!L.fin) {
    const c = L.c;
    if (c === '(' || c === '+') { R.push({ op: 'va', ...lisCoord(L) }); continue; }
    if (c === '[') { R.push({ op: 'opt', o: L.groupe() }); continue; }
    if (c === ';') { L.i++; continue; }
    if (c === '{') { R.push({ op: 'groupe', ops: chemin(L.groupe()) }); continue; }
    if (L.prend('--') || (/^-\s+-/.test(L.s.slice(L.i, L.i + 6)) && (L.i = L.s.indexOf('-', L.i + 1) + 1))) {
      if (L.mot('plot')) { R.push({ ...trace(L), relie: true }); continue; }
      const n = noeudsDe(L);
      if ((partiel && L.fin) || /^\s*\\?foreach(?![A-Za-z])/.test(L.s.slice(L.i, L.i + 40))) { R.push({ op: 'attend', n }); continue; }
      R.push({ op: 'ligne', a: cibleDe(L), n }); continue;
    }
    if (L.voit('|-') || L.voit('-|')) { const s = L.s.slice(L.i, L.i + 2); L.i += 2; const n = noeudsDe(L); R.push({ op: 'equerre', s, a: cibleDe(L), n }); continue; }
    if (L.prend('..')) {
      if (!L.mot('controls')) throw new ErreurTikz('« controls » attendu après ..');
      const c1 = lisCoord(L); let c2 = c1;
      if (L.mot('and')) c2 = lisCoord(L);
      if (!L.prend('..')) throw new ErreurTikz('« .. » attendu après les points de contrôle');
      const n = noeudsDe(L);
      R.push({ op: 'bezier', c1, c2, a: cibleDe(L), n }); continue;
    }
    if (c === '\\') {
      const m = L.macro();
      if (m === 'foreach') { R.push({ op: 'pour', ...pour(L, s => chemin(s, true), () => { throw new ErreurTikz('Accolades attendues après \\foreach dans un chemin'); }) }); continue; }
      if (m === 'pgfextra') { R.push({ op: 'code', corps: sousProgramme(L.argument()) }); continue; }
      if (SI.test(m) || table.si.has(m)) { const s = siFi(L, m); R.push({ ...s, op: 'si', oui: chemin(s.oui, true), non: s.non === null ? [] : chemin(s.non, true) }); continue; }
      const q = table.L.get(m); R.push({ op: 'macro', n: m, a: q && q.l.length ? arguments_(L, q, m) : null }); continue;
    }
    if (L.mot('foreach')) { R.push({ op: 'pour', ...pour(L, s => chemin(s, true), () => { throw new ErreurTikz('Accolades attendues après foreach dans un chemin'); }) }); continue; }
    if (L.mot('to')) { const o = L.option(), n = noeudsDe(L); R.push({ op: 'to', o, a: cibleDe(L), n }); continue; }
    if (L.mot('edge')) { if (L.mot('from')) { L.mot('parent'); const o = L.option(); R.push({ op: 'parent', o, n: noeudsDe(L) }); continue; } const o = L.option(), n = noeudsDe(L); R.push({ op: 'arete', o, a: cibleDe(L), n }); continue; }
    if (L.mot('rectangle')) { R.push({ op: 'rectangle', a: lisCoord(L) }); continue; }
    if (L.mot('circle') || L.mot('ellipse')) {
      L.blancs();
      if (L.c === '(') { const q = L.groupe().split(/\s+and\s+/); R.push({ op: 'ellipse', rx: nu(q[0]), ry: q[1] ? nu(q[1]) : null }); }
      else R.push({ op: 'ellipse', o: L.option() });
      continue;
    }
    if (L.mot('arc')) { R.push(arc()); continue; }
    if (L.mot('grid')) { const o = L.option(); R.push({ op: 'grille', o, a: lisCoord(L) }); continue; }
    if (L.mot('plot')) { R.push(trace(L)); continue; }
    if (L.mot('parabola')) { const o = L.option(); let b = null; if (L.mot('bend')) b = lisCoord(L); R.push({ op: 'parabole', o, b, a: lisCoord(L) }); continue; }
    if (L.mot('sin')) { R.push({ op: 'sinus', cos: false, a: lisCoord(L) }); continue; }
    if (L.mot('cos')) { R.push({ op: 'sinus', cos: true, a: lisCoord(L) }); continue; }
    if (L.mot('node')) { R.push({ op: 'noeud', ...lisNoeud(L) }); continue; }
    if (L.mot('coordinate')) { R.push({ op: 'noeud', ...lisNoeud(L), coord: true }); continue; }
    if (L.mot('pic')) { const n = lisNoeud(L); R.push({ op: 'pic', ...n }); continue; }
    if (L.mot('child')) { const o = L.option(); L.blancs(); R.push({ op: 'enfant', o, corps: L.c === '{' ? chemin(L.groupe()) : [] }); continue; }
    if (L.mot('let')) {
      const q = L.i + L.s.slice(L.i).search(/\sin\s/), d = L.s.slice(L.i, q);
      if (q < L.i) throw new ErreurTikz('« in » attendu après let');
      /* \p1 → \letpb : les chiffres ne font pas partie d'un nom de macro */
      const ren = s => s.replace(/\\([pxyn])(\d)/g, (_, a, b) => '\\let' + a + 'abcdefghij'[+b]).replace(/\\([pxyn])\s*\{([^{}]+)\}/g, (_, a, b) => `\\let${a}z${[...b].map(z => String.fromCharCode(97 + (z.charCodeAt(0) >> 4), 97 + (z.charCodeAt(0) & 15))).join('')} `); /* \p{nom} aussi */
      const def = coupe(d, ',').map(x => x.trim()).filter(Boolean).map(x => { const e = x.indexOf('='); return { n: ren(x.slice(0, e).trim()).trim().slice(1), v: /^\\p/.test(x) ? nu(ren(x.slice(e + 1))) : nu(ren(x.slice(e + 1)).replace(/\\letp([a-z]+)/g, '\\letx$1,\\lety$1')), pt: /^\\p/.test(x) }; });
      def.forEach(x => { if (x.pt) x.c = coordonnee(sansPar(x.v)); });
      const reste = new Lecteur(ren(L.s.slice(q + 4))); L.i = L.s.length;
      R.push({ op: 'soit', def }, ...operations(reste, partiel)); continue;
    }
    if (L.mot('cycle')) { R.push({ op: 'ferme' }); continue; }
    if (L.mot('svg')) { const o = L.option(); L.blancs(); let d; if (L.c === '"') { const f = L.s.indexOf('"', L.i + 1); if (f < 0) throw new ErreurTikz('svg : guillemet fermant attendu'); d = L.s.slice(L.i + 1, f); L.i = f + 1; } else d = L.argument(); R.push({ op: 'svg', o, d }); continue; }
    if (L.mot('lindenmayer') || L.mot('l-system')) { L.mot('system'); R.push({ op: 'lsysteme', o: L.option() }); continue; }
    if (L.mot('decorate')) { const o = L.option(); R.push({ op: 'decore', o, corps: chemin(L.argument()) }); continue; }
    throw new ErreurTikz(`Chemin illisible : « ${L.extrait()} »`);
  }
  return R;
}
function trace(L) {
  const o = L.option();
  if (L.mot('coordinates')) { L.blancs(); return { op: 'plot', o, l: listeCoord(L.argument()) }; }
  if (L.mot('function')) { const f = L.argument(); if (/\bsplot\b/.test(f)) return { op: 'plot', o, niveaux: f }; return { op: 'plot', o: o + ',variable=\\mtx', c: coordonnee(`\\mtx,{${gnuplot(f)}}`) }; }
  L.blancs();
  return { op: 'plot', o, c: coordonnee(L.groupe()) };
}
/** Formule écrite pour gnuplot (x**2, angles en radians), dite avec les mots de pgfmath. */
export const gnuplot = s => s.replace(/\\x(?![A-Za-z])/g, 'x').replace(/\*\*/g, '^').replace(/\blog\s*\(/g, 'ln(').replace(/\b(sin|cos|tan)\s*\(/g, '$1r(').replace(/\b(asin|acos|atan)\s*\(/g, '0.017453292519943295*$1(').replace(/\bx\b/g, '(\\mtx)');
function listeCoord(s) { const r = []; let k = 0; while (k < s.length) { if (s[k] === '(') { const f = groupe(s, k); r.push(coordonnee(s.slice(k + 1, f))); k = f + 1; } else k++; } return r; }
