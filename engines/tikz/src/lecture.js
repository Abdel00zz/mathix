/* Lecture du code TikZ : le texte devient un arbre d'instructions et de chemins.
   Cette étape ne dépend d'aucune valeur : elle n'a lieu qu'une fois par figure. */
import { ErreurTikz } from './expression.js';
import { SCHEMAS } from './schemas.js';
import { graphe } from './diagrammes.js';
import { commutatif, xymatrix } from './commutatif.js';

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
  commande() { const m = /^\\([A-Za-z]+)/.exec(this.s.slice(this.i, this.i + 60)); if (!m) return ''; this.i += m[0].length; return m[1]; }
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
const IGNOREES = new Set(['centering', 'message', 'typeout', 'clearpage', 'newpage', 'usetikzlibrary', 'usepgfplotslibrary', 'pgfplotsset', 'small', 'footnotesize', 'normalsize', 'large', 'noindent', 'protect', 'relax', 'leavevmode', 'pgfresetboundingbox', 'hfill', 'quad', 'qquad', 'usepackage', 'documentclass', 'caption', 'label', 'par', 'pgfdeclarelayer', 'pgfsetlayers', 'bigskip', 'medskip', 'smallskip', 'vspace', 'hspace', 'indent', 'usetkzobj', 'usetkztool', 'pagestyle', 'thispagestyle', 'maketitle']);
/* enveloppes d'un document LaTeX : on lit ce qu'elles contiennent */
const ENVELOPPES = new Set(['tikzpicture', 'center', 'document', 'figure', 'figure*', 'minipage', 'wrapfigure']);
const REPERES = { axis: '', semilogxaxis: 'xmode=log', semilogyaxis: 'ymode=log', loglogaxis: 'xmode=log,ymode=log', polaraxis: '' };
const memoProgramme = new Map();
export const sansCommentaires = src => src.replace(/(^|[^\\])%[^\n]*/g, '$1');
/* \value{k}, \arabic{k} et \the\value{k} se lisent comme \thek. */
const compteurs = s => {
  if (s.includes('\\pgfkeysvalueof')) s = s.replace(/\\pgfkeysvalueof\s*\{([^{}]*)\}/g, (_, k) => `\\${nomCle(k)} `);
  if (/\\(?:value|arabic)\s*\{/.test(s)) s = s.replace(/(?:\\the)?\\(?:value|arabic)\s*\{\s*([A-Za-z]+)\s*\}/g, '\\the$1 ');
  /* left delimiter=( : une parenthèse seule n'ouvre pas de groupe */
  return /delimiter\s*=/.test(s) ? s.replace(/(delimiter\s*=\s*)\{?([()[\]])\}?/g, (_, a, b) => a + { '(': '\\lparen', ')': '\\rparen', '[': '\\lbrack', ']': '\\rbrack' }[b]) : s;
};

let preambule = false, planche = false;
const DEFINITIONS = /^(?:[egx]?def|global|let|(?:re|provide)?newcommand|renewcommand|providecommand|(?:pgfmath|tkz|tikz).+|definecolor|colorlet|pgfkeys|pgfplotsset|tdplotsetmaincoords|(?:new|set|addto|step|refstep)counter|(?:new|set|addto)length|newdimen|foreach|if.+)$/;
/** \tikzmath : une fonction « function f(\x) { return …; }; » ou une valeur « \a = …; ». */
function tikzmath(s) {
  return coupe(s, ';').map(x => x.trim()).filter(Boolean).flatMap(x => {
    if (/^(?:int|integer|real|coordinate)\b[^=]*$/.test(x)) return [];
    const f = /^function\s+([A-Za-z]\w*)\s*\(([^)]*)\)\s*\{\s*return\s+([\s\S]*?);?\s*\}$/.exec(x); if (f) return [{ c: 'styles', v: `declare function={${f[1]}(${f[2]})=${f[3]};}` }];
    const a = /^(?:let\s+)?\\([A-Za-z]+)\s*=\s*([\s\S]+)$/.exec(x); if (a) return [x.startsWith('let') ? { c: 'def', n: a[1], v: a[2] } : { c: 'calcul', n: a[1], v: a[2] }];
    throw new ErreurTikz(`\\tikzmath : seules les affectations et les fonctions d’une ligne sont lues, pas « ${x.slice(0, 30)} »`);
  });
}

/** Le nom de variable qui garde la valeur d'une clé : « muon/outwidth » → cleMuonQvoutwidth. */
export const nomCle = k => 'cle' + k.trim().replace(/^\/?tikz\//, '').replace(/^\//, '').replace(/[^A-Za-z]/g, c => 'Q' + String.fromCharCode(97 + c.charCodeAt(0) % 26));

export function programme(src) {
  let p = memoProgramme.get(src);
  if (!p) {
    // Avant \begin{document}, seules les définitions comptent : le reste règle la page ou les polices.
    const t = compteurs(sansCommentaires(src)), d = t.indexOf('\\begin{document}'), A = new Lecteur(d < 0 ? '' : t.slice(0, d)), B = new Lecteur(d < 0 ? t : t.slice(0, d).replace(/[^\n]+/g, '') + t.slice(d));
    let L = A; A.principal = B.principal = true;
    // Plusieurs images dans un document : elles se suivent, au lieu de se superposer.
    planche = d >= 0 && (/\\begin\s*\{tikzpicture\}[^]*\\begin\s*\{tikzpicture\}/.test(t) || /\\foreach[^;]*\\begin\s*\{tikzpicture\}/.test(t.slice(d)));
    try { preambule = true; p = bloc(A, null); preambule = false; L = B; p = p.concat(bloc(B, null)); p.planche = planche; } catch (e) { if (e.name === 'ErreurTikz' && !e.ligne) e.ligne = ligne(L.s, L.debut || 0); throw e; } finally { preambule = planche = false; }
    if (memoProgramme.size > 300) memoProgramme.clear();
    memoProgramme.set(src, p);
  }
  return p;
}
/** Programme d'un texte produit par le moteur : l'appelant le garde. */
export const analyse = src => bloc(new Lecteur(src), null);
const sousProgramme = s => bloc(new Lecteur(s), null);

const ligne = (s, i) => { let n = 1; for (let k = 0; k < i; k++) if (s.charCodeAt(k) === 10) n++; return n; };
/* Chaque instruction garde sa ligne, pour situer les erreurs dans le code. */
function bloc(L, fermeture) {
  const P = [];
  while (!L.fin) {
    if (L.c === ';') { L.i++; continue; }
    if (L.c === '{') { P.push({ c: 'scope', o: '', corps: sousProgramme(L.groupe()) }); continue; }
    if (/^\\[[\]]/.test(L.s.slice(L.i, L.i + 2))) { L.i += 2; continue; }
    if (L.c === '$') { L.i++; continue; }
    L.blancs(); const ou = (L.debut = L.i);
    const debut = L.extrait(), c = L.commande();
    if (!c) throw new ErreurTikz(`Instruction inconnue : « ${debut} »`);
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
      if (planche && n === 'tikzpicture') { P.push({ c: 'image', o, corps: bloc(L, n) }); continue; }
      if (ENVELOPPES.has(n)) { if (o && n === 'tikzpicture') P.push({ c: 'reglages', o }); while (n !== 'tikzpicture' && L.blancs().c === '{') L.groupe(); continue; }
      if (n === 'tikzcd') { const f = L.s.indexOf('\\end{tikzcd}', L.i); if (f < 0) throw new ErreurTikz('\\end{tikzcd} manquant'); P.push(...sousProgramme(commutatif(o, L.s.slice(L.i, f)))); L.i = f + 12; continue; }
      if (n === 'scope') { P.push({ c: 'scope', o, corps: bloc(L, 'scope') }); continue; }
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

function lisInstruction(L, c, debut) {
  if (c === 'def' || c === 'edef' || c === 'gdef' || c === 'xdef') {
    L.blancs(); const n = L.commande(); let k = 0;
    while (L.blancs().c === '#') { L.i += 2; k++; }
    const g = c !== 'def' && c !== 'edef';
    return k ? { c: 'macro', n, k, v: L.argument() } : { c: 'def', n, g, v: L.argument() };
  }
  if (c === 'global') { L.blancs(); const d = L.extrait(), r = lisInstruction(L, L.commande(), d); if (r) r.g = true; return r; }
  if (c === 'newcommand' || c === 'renewcommand' || c === 'providecommand') {
    L.blancs(); if (L.c === '*') L.i++; L.blancs();
    const n = L.c === '{' ? L.groupe().trim().slice(1) : L.commande(), k = +(L.option() || 0), d = L.blancs().c === '[' ? L.option() : undefined;
    return k ? { c: 'macro', n, k, d, v: L.argument() } : { c: 'def', n, v: L.argument() };
  }
  if (c === 'let') { L.blancs(); const n = L.commande(); L.prend('='); L.blancs(); return { c: 'def', n, v: '\\' + L.commande() }; }
  if (c === 'pgfmathsetmacro' || c === 'pgfmathtruncatemacro') {
    L.blancs(); const n = L.c === '{' ? L.groupe().trim().slice(1) : L.commande();
    return { c: 'calcul', n, v: L.argument(), entier: c[7] === 't' };
  }
  if (c === 'pgfmathsetlength' || c === 'setlength' || c === 'addtolength' || c === 'newlength' || c === 'newdimen') {
    L.blancs(); const n = L.c === '{' ? L.groupe().trim().slice(1) : L.commande(); if (c[0] === 'n') return { c: 'def', n, v: '0pt' };
    const v = L.argument(); return { c: 'def', n, v: c[0] === 'a' ? `(\\${n}+(${v}))` : `(${v})` };
  }
  if (c === 'newcounter' || c === 'setcounter' || c === 'addtocounter' || c === 'stepcounter' || c === 'refstepcounter') {
    const n = 'the' + L.argument().trim(); if (c === 'newcounter') L.option();
    return { c: 'calcul', n, g: true, entier: true, v: c === 'newcounter' ? '0' : c === 'setcounter' ? L.argument() : `\\${n}+(${c === 'addtocounter' ? L.argument() : 1})` };
  }
  if (c === 'pgfmathdeclarefunction') { if (L.blancs().c === '*') L.i++; const n = nu(L.argument()), k = +L.argument(), v = L.argument(), m = /\\pgfmathparse\s*\{/.exec(v), i = m ? m.index + m[0].length - 1 : -1, f = (i < 0 ? v : v.slice(i + 1, groupe(v, i))).replace(/#(\d)/g, (_, j) => `(mt${'abcdefghi'[j - 1]})`); return { c: 'styles', v: `declare function={${n}(${[...'abcdefghi'].slice(0, k).map(z => 'mt' + z).join(',')})=${f};}` }; }
  if (c === 'pgfplotsset') { const [a, b] = [[], []]; for (const [k, x] of options(L.argument())) if (/\/\./.test(k)) a.push(`${k}={${x === true ? '' : x}}`); else if (k !== 'compat') b.push(x === true ? k : `${k}={${x}}`); if (b.length) a.push(`every axis/.append style={${b.join(',')}}`); return a.length ? { c: 'styles', v: a.join(',') } : null; }
  if (c === 'tdplotsetmaincoords') return { c: 'vue', a: L.argument(), b: L.argument() };
  if (c === 'nextgroupplot') return { c: 'suivant', o: L.option() };
  if (c === 'graph') { const s = L.jusquePointVirgule('\\graph'), G = new Lecteur(s), o = G.option(); return { c: 'scope', o: '', corps: sousProgramme(graphe(o, G.argument())) }; }
  if (c === 'spy') { const G = new Lecteur(L.jusquePointVirgule('\\spy')), o = G.option(); if (!G.mot('on')) throw new ErreurTikz('\\spy attend « on (point) in node at (point) »'); const sur = lisCoord(G).c; G.mot('in'); G.mot('node'); return { c: 'loupe', o, sur, n: lisNoeud(G) }; }
  if (c === 'ifthenelse') return { ...condition(L.argument()), oui: sousProgramme(L.argument()), non: sousProgramme(L.argument()) };
  if (c === 'whiledo') return { c: 'boucle', avant: [], ...condition(L.argument(), 'boucle'), apres: sousProgramme(L.argument()) };
  if (c === 'loop') {
    const f = L.s.indexOf('\\repeat', L.i), t = L.s.slice(L.i, f), i = Math.max(t.lastIndexOf('\\ifnum'), t.lastIndexOf('\\ifdim')); if (f < 0 || i < 0) throw new ErreurTikz('\\loop attend \\ifnum … \\repeat');
    L.i = f + 7; const q = compare(t.slice(i + 6)); return { c: 'boucle', avant: sousProgramme(t.slice(0, i)), test: q.test, apres: sousProgramme(t.slice(i + 6 + q.fin)) };
  }
  if (c === 'pgfmathparse') return { c: 'calcul', n: 'pgfmathresult', v: L.argument() };
  if (c === 'pgfmathsetseed') return { c: 'graine', v: L.argument() };
  if (c === 'definecolor') return { c: 'couleur', n: L.argument().trim(), m: L.argument().trim(), v: L.argument() };
  if (c === 'colorlet') return { c: 'alias', n: L.argument().trim(), v: L.argument().trim() };
  if (c === 'pgfkeys') { const v = L.argument(); return /^\s*\/tikz\//.test(v) ? { c: 'styles', v } : null; } // hors du dossier /tikz, rien ne concerne le dessin
  if (c === 'tikzset' || c === 'tikzstyle') {
    if (c === 'tikzset') return { c: 'styles', v: L.argument() };
    const n = L.argument().trim(); L.prend('='); return { c: 'styles', v: `${n}/.style={${L.option()}}` };
  }
  if (c === 'foreach') return pour(L, s => sousProgramme(s), () => [instruction(L)]);
  if (SI.test(c)) {
    let p = 0, k = L.i, sinon = -1; const s = L.s;
    const re = /\\(ifnum|ifdim|ifodd|ifx|iftrue|iffalse|ifpdftex|ifluatex|ifxetex|else|fi)(?![A-Za-z])/g; re.lastIndex = k; let m;
    while ((m = re.exec(s))) { if (m[1] === 'fi') { if (!p) break; p--; } else if (m[1] === 'else') { if (!p) sinon = m.index; } else p++; }
    if (!m) throw new ErreurTikz('\\fi manquant');
    const t = s.slice(k, m.index), x = c === 'ifodd' ? /^\s*(\\?[A-Za-z]+|\d+)\s*/.exec(t) : c === 'ifx' ? /^\s*(\\[A-Za-z]+|.)\s*(\\[A-Za-z]+|.)/.exec(t) : null;
    const q = c === 'iftrue' || c === 'ifpdftex' ? { test: '1', fin: 0 } : c === 'iffalse' || c === 'ifluatex' || c === 'ifxetex' ? { test: '0', fin: 0 } : c === 'ifodd' && x ? { test: `isodd(${x[1]})`, fin: x[0].length } : c === 'ifx' && x ? { egal: [x[1], x[2]], fin: x[0].length } : compare(t);
    const deb = k + q.fin, finOui = sinon < 0 ? m.index : sinon;
    L.i = m.index + 3;
    return { c: 'si', test: q.test, egal: q.egal, oui: sousProgramme(s.slice(deb, finOui)), non: sinon < 0 ? [] : sousProgramme(s.slice(sinon + 5, m.index)) };
  }
  if (TRACES.has(c)) return { c: 'trace', cmd: c, p: chemin(L.jusquePointVirgule('\\' + c)) };
  if (c === 'node' || c === 'coordinate') { const s = L.jusquePointVirgule('\\' + c); return { c: 'trace', cmd: 'path', p: chemin(c + s) }; }
  if (c === 'pic') return { c: 'trace', cmd: 'path', p: chemin('pic' + L.jusquePointVirgule('\\pic')) };
  if (c === 'matrix') return matrice(L.jusquePointVirgule('\\matrix'));
  if (c === 'addplot') { const plus = L.blancs().c === '+'; if (plus) L.i++; return courbe(L, plus); }
  if (c === 'addlegendentry') { L.option(); return { c: 'legende', l: [L.argument()] }; }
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
  if (IGNOREES.has(c)) { L.option(); if (L.blancs().c === '{') L.groupe(); return null; }
  /* appel d'une macro à arguments, définie par \newcommand */
  const a = [], o = L.blancs().c === '[' ? L.option() : undefined;
  while (L.blancs().c === '{') a.push(L.groupe());
  if (L.c === ';') L.i++;
  return { c: 'appel', n: c, a, o, debut };
}
const SI = /^if(?:num|dim|odd|x|true|false|pdftex|luatex|xetex)$/;
function compare(t) {
  const q = /^([^<>=]+)([<>=])\s*(-?[\d.]+(?:\s*(?:pt|cm))?|\\[A-Za-z]+)(?:\\relax)?\s*/.exec(t);
  if (!q) throw new ErreurTikz(`Condition illisible : « ${t.slice(0, 26).trim()} »`);
  return { test: `(${q[1]})${q[2] === '=' ? '==' : q[2]}(${q[3]})`, fin: q[0].length };
}
/** Test du paquet ifthen : \isodd{…}, \equal{a}{b}, \and, \or, \not. */
function condition(s, c = 'si') {
  const m = /^\s*\\equal\s*\{([\s\S]*?)\}\s*\{([\s\S]*?)\}\s*$/.exec(s); if (m) return { c, egal: [m[1], m[2]] };
  return { c, test: s.replace(/\\isodd\s*\{([^{}]*)\}/g, ' isodd($1) ').replace(/\\not(?![A-Za-z])/g, ' ! ').replace(/\\and(?![A-Za-z])|\\AND/g, '§&&§').replace(/\\or(?![A-Za-z])|\\OR/g, '§||§').replace(/\\\(/g, '(').replace(/\\\)/g, ')').split('§').map(x => (x === '&&' || x === '||' ? x : `(${x.replace(/(^|[^<>=!])=(?!=)/g, '$1==')})`)).join('') };
}

function pour(L, lisBloc, lisUne) {
  L.blancs();
  const v = [];
  for (;;) { L.blancs(); if (L.c === '/' || L.c === ',') { L.i++; continue; } if (L.c !== '\\') break; v.push(L.macro()); }
  const o = options(L.option());
  if (!L.mot('in')) throw new ErreurTikz('« in » attendu dans \\foreach');
  L.blancs();
  const l = L.c === '\\' ? '\\' + L.commande() : L.argument();
  L.blancs();
  const corps = L.c === '{' ? lisBloc(L.groupe()) : lisUne();
  const lire = n => { const e = o.find(x => x[0] === n); return e && e[1]; };
  return { c: 'pour', v, liste: liste(l), ...(m => ({ compte: m && m[1], depuis: m && m[2] }))(lire('count') && /^\s*\\([A-Za-z]+)(?:\s+from\s+([\s\S]+))?/.exec(lire('count'))), evalue: o.filter(x => x[0] === 'evaluate').map(x => /^\\(\w+)(?:\s+as\s+\\(\w+))?(?:\s+using\s+([\s\S]+))?$/.exec(x[1])).filter(Boolean).map(m => ({ a: m[2] || m[1], f: m[3] || '\\' + m[1] })), corps, retient: o.filter(x => x[0] === 'remember').flatMap(x => coupe(x[1], ',')).map(x => /^\s*\\(\w+)\s+as\s+\\(\w+)(?:\s*\(initially\s+([\s\S]+)\))?\s*$/.exec(x)).filter(Boolean).map(m => ({ a: m[1], b: m[2], i: m[3] === undefined ? undefined : nu(m[3]) })) };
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
  if (s[0] === '$') return { t: 'calc', l: termes(s.replace(/^\$|\$$/g, '')) };
  if (s[0] === '[') { const f = groupe(s, 0); return { t: 'opt', o: s.slice(1, f), c: coordonnee(s.slice(f + 1)) }; }
  let m = /^(axis cs|canvas cs|xyz cs|canvas polar cs|xy polar cs|barycentric cs|axis description cs|rel axis cs|perpendicular cs)\s*:\s*([\s\S]*)$/.exec(s);
  if (m) {
    if (m[1] === 'barycentric cs') return { t: 'bary', l: coupe(m[2], ',').map(x => x.split('=')).map(x => [x[0].trim(), x[1]]) };
    if (m[1].includes('polar')) { const o = Object.fromEntries(coupe(m[2], ',').map(x => x.split('=').map(y => y.trim()))); return { t: 'pol', a: o.angle || '0', r: o.radius || '1' }; }
    if (/=/.test(m[2])) { const o = Object.fromEntries(coupe(m[2], ',').map(x => x.split('=').map(y => nu(y)))); return { t: 'xy', x: o.x || '0', y: o.y || '0', z: o.z || null }; }
    if (m[1].includes('axis') && m[1] !== 'axis cs') { const q = coupe(m[2], ','); return { t: 'relaxe', x: nu(q[0]), y: nu(q[1]) }; }
    return coordonnee(m[2]);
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
const CAPS = { up: '90', down: '-90', left: '180', right: '0', north: '90', south: '-90', west: '180', east: '0', 'north east': '45', 'north west': '135', 'south west': '-135', 'south east': '-45' };
const sansPar = s => { s = s.trim(); if (s[0] === '{') return nu(s); return s[0] === '(' && groupe(s, 0) === s.length - 1 ? s.slice(1, -1) : s; };

/* calc : 2*(A) + ($(B)!.5!(C)$) - (1,2) … */
function termes(s) {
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
const memoChemin = new Map();
export function chemin(s) {
  let r = memoChemin.get(s);
  if (!r) { r = operations(new Lecteur(s)); if (memoChemin.size > 4000) memoChemin.clear(); memoChemin.set(s, r); }
  return r;
}
function lisCoord(L) {
  L.blancs();
  let rel = 0;
  if (L.voit('++')) { L.i += 2; rel = 2; } else if (L.c === '+') { L.i++; rel = 1; }
  let o = '';
  L.blancs();
  if (L.c === '[') { o = L.groupe(); L.blancs(); }
  if (L.c !== '(') throw new ErreurTikz(`Coordonnée attendue : « ${L.extrait() || 'fin de l’instruction'} »`);
  const c = coordonnee(L.groupe());
  return { c: o ? { t: 'opt', o, c } : c, rel };
}
const cibleDe = L => (L.mot('cycle') ? 'cycle' : lisCoord(L));
function lisNoeud(L) {
  const n = { o: '', nom: null, at: null, tx: '' };
  for (;;) {
    L.blancs();
    if (L.c === '[') n.o += (n.o ? ',' : '') + L.groupe();
    else if (L.c === '(') n.nom = L.groupe().trim();
    else if (/^at[\s(]/.test(L.s.slice(L.i, L.i + 3))) { L.i += 2; L.blancs(); n.at = lisCoord(L).c; }
    else break;
  }
  if (L.c === '{') { n.tx = L.groupe(); n.boite = true; }
  return n;
}
const noeudsDe = L => { const l = []; while (L.mot('node')) l.push(lisNoeud(L)); while (L.mot('coordinate')) { const n = lisNoeud(L); n.coord = true; l.push(n); } return l; };

function operations(L) {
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
    if (L.prend('--')) {
      if (L.mot('plot')) { R.push({ ...trace(L), relie: true }); continue; }
      const n = noeudsDe(L);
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
      if (m === 'foreach') { R.push({ op: 'pour', ...pour(L, s => chemin(s), () => { throw new ErreurTikz('Accolades attendues après \\foreach dans un chemin'); }) }); continue; }
      R.push({ op: 'macro', n: m }); continue;
    }
    if (L.mot('foreach')) { R.push({ op: 'pour', ...pour(L, s => chemin(s), () => { throw new ErreurTikz('Accolades attendues après foreach dans un chemin'); }) }); continue; }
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
      const q = L.s.indexOf(' in ', L.i), d = L.s.slice(L.i, q);
      if (q < 0) throw new ErreurTikz('« in » attendu après let');
      /* \p1 → \letpb : les chiffres ne font pas partie d'un nom de macro */
      const ren = s => s.replace(/\\([pxyn])(\d)/g, (_, a, b) => '\\let' + a + 'abcdefghij'[+b]);
      const def = coupe(d, ',').map(x => x.trim()).filter(Boolean).map(x => { const e = x.indexOf('='); return { n: ren(x.slice(0, e).trim()).slice(1), v: nu(ren(x.slice(e + 1))), pt: /^\\p/.test(x) }; });
      def.forEach(x => { if (x.pt) x.c = coordonnee(sansPar(x.v)); });
      const reste = new Lecteur(ren(L.s.slice(q + 4))); L.i = L.s.length;
      R.push({ op: 'soit', def }, ...operations(reste)); continue;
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
  if (L.mot('function')) return { op: 'plot', o: o + ',variable=\\mtx', c: coordonnee(`\\mtx,{${gnuplot(L.argument())}}`) };
  L.blancs();
  return { op: 'plot', o, c: coordonnee(L.groupe()) };
}
/** Formule écrite pour gnuplot (x**2, angles en radians), dite avec les mots de pgfmath. */
export const gnuplot = s => s.replace(/\\x(?![A-Za-z])/g, 'x').replace(/\*\*/g, '^').replace(/\blog\s*\(/g, 'ln(').replace(/\b(sin|cos|tan)\s*\(/g, '$1r(').replace(/\b(asin|acos|atan)\s*\(/g, '0.017453292519943295*$1(').replace(/\bx\b/g, '(\\mtx)');
function listeCoord(s) { const r = []; let k = 0; while (k < s.length) { if (s[k] === '(') { const f = groupe(s, k); r.push(coordonnee(s.slice(k + 1, f))); k = f + 1; } else k++; } return r; }
