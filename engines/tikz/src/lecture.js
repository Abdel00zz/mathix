/* Lecture du code TikZ : le texte devient un arbre d'instructions et de chemins.
   Cette étape ne dépend d'aucune valeur : elle n'a lieu qu'une fois par figure. */
import { ErreurTikz } from './expression.js';

const FERME = { '(': ')', '[': ']', '{': '}' };
/** Indice du délimiteur qui ferme celui placé en i. */
export function groupe(s, i) {
  const o = s[i], f = FERME[o];
  let p = 0;
  for (let k = i; k < s.length; k++) {
    if (s[k] === '\\') { k++; continue; }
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
  avant() { return this.s.slice(Math.max(0, this.i - 22), this.i).trim(); }
  extrait(n = 26) { return this.s.slice(this.i, this.i + n).trim(); }
  jusquePointVirgule(debut) {
    let p = 0, k = this.i;
    const s = this.s;
    for (; k < s.length; k++) {
      const c = s[k];
      if (c === '\\') { k++; continue; }
      if (c === '(' || c === '[' || c === '{') p++; else if (c === ')' || c === ']' || c === '}') p--; else if (c === ';' && p <= 0) break;
    }
    if (k >= s.length) throw new ErreurTikz(`Point-virgule manquant après « ${debut}${s.slice(this.i, this.i + 22).trimEnd()} »`);
    const r = s.slice(this.i, k);
    this.i = k + 1;
    return r;
  }
}

const TRACES = new Set(['draw', 'fill', 'filldraw', 'path', 'clip', 'shade', 'shadedraw', 'pattern', 'useasboundingbox']);
const IGNOREES = new Set(['centering', 'usetikzlibrary', 'usepgfplotslibrary', 'pgfplotsset', 'small', 'footnotesize', 'normalsize', 'large', 'noindent', 'protect', 'relax', 'leavevmode', 'pgfresetboundingbox', 'hfill', 'quad', 'qquad']);
const memoProgramme = new Map();
export const sansCommentaires = src => src.replace(/(^|[^\\])%[^\n]*/g, '$1');

export function programme(src) {
  let p = memoProgramme.get(src);
  if (!p) {
    const L = new Lecteur(sansCommentaires(src)); L.principal = true;
    try { p = bloc(L, null); } catch (e) { if (e.name === 'ErreurTikz' && !e.ligne) e.ligne = ligne(L.s, L.debut || 0); throw e; }
    if (memoProgramme.size > 300) memoProgramme.clear();
    memoProgramme.set(src, p);
  }
  return p;
}
const sousProgramme = s => bloc(new Lecteur(s), null);

const ligne = (s, i) => { let n = 1; for (let k = 0; k < i; k++) if (s.charCodeAt(k) === 10) n++; return n; };
/* Chaque instruction garde sa ligne, pour situer les erreurs dans le code. */
function bloc(L, fermeture) {
  const P = [];
  while (!L.fin) {
    if (L.c === ';') { L.i++; continue; }
    if (L.c === '{') { P.push({ c: 'scope', o: '', corps: sousProgramme(L.groupe()) }); continue; }
    L.blancs(); const ou = (L.debut = L.i);
    const debut = L.extrait(), c = L.commande();
    if (!c) throw new ErreurTikz(`Instruction inconnue : « ${debut} »`);
    if (c === 'end') {
      const n = L.argument().trim();
      if (n === fermeture) return P;
      if (n === 'tikzpicture' || n === 'center') continue;
      throw new ErreurTikz(`\\end{${n}} sans \\begin{${n}}`);
    }
    if (c === 'begin') {
      const n = L.argument().trim(), o = L.option();
      if (n === 'tikzpicture' || n === 'center') { if (o) P.push({ c: 'reglages', o }); continue; }
      if (n === 'scope') { P.push({ c: 'scope', o, corps: bloc(L, 'scope') }); continue; }
      if (n === 'pgfonlayer') { const calque = L.argument().trim(); P.push({ c: 'scope', o: '', calque, corps: bloc(L, 'pgfonlayer') }); continue; }
      if (n === 'axis') { P.push({ c: 'repere', o, corps: bloc(L, 'axis') }); continue; }
      throw new ErreurTikz(`Environnement non pris en charge : ${n}`);
    }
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
    return k ? { c: 'macro', n, k, v: L.argument() } : { c: 'def', n, v: L.argument() };
  }
  if (c === 'newcommand' || c === 'renewcommand' || c === 'providecommand') {
    L.blancs(); if (L.c === '*') L.i++; L.blancs();
    const n = L.c === '{' ? L.groupe().trim().slice(1) : L.commande(), k = +(L.option() || 0);
    return k ? { c: 'macro', n, k, v: L.argument() } : { c: 'def', n, v: L.argument() };
  }
  if (c === 'let') { L.blancs(); const n = L.commande(); L.prend('='); L.blancs(); return { c: 'def', n, v: '\\' + L.commande() }; }
  if (c === 'pgfmathsetmacro' || c === 'pgfmathtruncatemacro') {
    L.blancs(); const n = L.c === '{' ? L.groupe().trim().slice(1) : L.commande();
    return { c: 'calcul', n, v: L.argument(), entier: c[7] === 't' };
  }
  if (c === 'pgfmathparse') return { c: 'calcul', n: 'pgfmathresult', v: L.argument() };
  if (c === 'pgfmathsetseed') return { c: 'graine', v: L.argument() };
  if (c === 'definecolor') return { c: 'couleur', n: L.argument().trim(), m: L.argument().trim(), v: L.argument() };
  if (c === 'colorlet') return { c: 'alias', n: L.argument().trim(), v: L.argument().trim() };
  if (c === 'tikzset' || c === 'tikzstyle') {
    if (c === 'tikzset') return { c: 'styles', v: L.argument() };
    const n = L.argument().trim(); L.prend('='); return { c: 'styles', v: `${n}/.style={${L.option()}}` };
  }
  if (c === 'foreach') return pour(L, s => sousProgramme(s), () => [instruction(L)]);
  if (c === 'ifnum' || c === 'ifdim') {
    let p = 0, k = L.i, sinon = -1; const s = L.s;
    const re = /\\(ifnum|ifdim|else|fi)(?![A-Za-z])/g; re.lastIndex = k; let m;
    while ((m = re.exec(s))) { if (m[1] === 'fi') { if (!p) break; p--; } else if (m[1] === 'else') { if (!p) sinon = m.index; } else p++; }
    if (!m) throw new ErreurTikz('\\fi manquant');
    const q = /^([^<>=]+)([<>=])\s*(-?[\d.]+(?:\s*(?:pt|cm))?|\\[A-Za-z]+)(?:\\relax)?\s*/.exec(s.slice(k, m.index));
    if (!q) throw new ErreurTikz(`Condition illisible : « ${L.extrait()} »`);
    const deb = k + q[0].length, finOui = sinon < 0 ? m.index : sinon;
    L.i = m.index + 3;
    return { c: 'si', test: `(${q[1]})${q[2] === '=' ? '==' : q[2]}(${q[3]})`, oui: sousProgramme(s.slice(deb, finOui)), non: sinon < 0 ? [] : sousProgramme(s.slice(sinon + 5, m.index)) };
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
  if (c === 'tkzTabIma') { L.option(); return { c: 'tab', q: 'image', a: [L.argument(), L.argument(), L.argument(), L.argument()] }; }
  if (IGNOREES.has(c)) { L.option(); if (L.blancs().c === '{') L.groupe(); return null; }
  /* appel d'une macro à arguments, définie par \newcommand */
  const a = [];
  while (L.blancs().c === '{') a.push(L.groupe());
  if (L.c === ';') L.i++;
  return { c: 'appel', n: c, a, debut };
}

function pour(L, lisBloc, lisUne) {
  L.blancs();
  const v = [];
  for (;;) { L.blancs(); if (L.c === '/' || L.c === ',') { L.i++; continue; } if (L.c !== '\\') break; v.push(L.commande()); }
  const o = options(L.option());
  if (!L.mot('in')) throw new ErreurTikz('« in » attendu dans \\foreach');
  L.blancs();
  const l = L.c === '\\' ? '\\' + L.commande() : L.argument();
  L.blancs();
  const corps = L.c === '{' ? lisBloc(L.groupe()) : lisUne();
  const lire = n => { const e = o.find(x => x[0] === n); return e && e[1]; };
  return { c: 'pour', v, liste: liste(l), compte: lire('count') && lire('count').replace('\\', '').trim(), evalue: o.filter(x => x[0] === 'evaluate').map(x => /^\\(\w+)(?:\s+as\s+\\(\w+))?(?:\s+using\s+([\s\S]+))?$/.exec(x[1])).filter(Boolean).map(m => ({ a: m[2] || m[1], f: m[3] || '\\' + m[1] })), corps, retient: o.filter(x => x[0] === 'remember').flatMap(x => coupe(x[1], ',')).map(x => /^\s*\\(\w+)\s+as\s+\\(\w+)(?:\s*\(initially\s+([\s\S]+)\))?\s*$/.exec(x)).filter(Boolean).map(m => ({ a: m[1], b: m[2], i: m[3] === undefined ? undefined : nu(m[3]) })) };
}
/** Liste d'un \foreach : éléments découpés à l'avance quand c'est possible. */
export const liste = l => ({ brut: l, l: /^\\[A-Za-z]+$/.test(l.trim()) ? null : coupe(l, ',').map(x => x.trim()) });

function matrice(s) {
  const L = new Lecteur(s);
  let o = '', nom = '', at = null;
  for (;;) { L.blancs(); if (L.c === '[') o += (o ? ',' : '') + L.groupe(); else if (L.c === '(') nom = L.groupe().trim(); else if (L.mot('at')) { L.blancs(); at = coordonnee(L.groupe()); } else break; }
  const corps = L.argument();
  const lignes = corps.split(/\\\\(?:\[[^\]]*\])?/).filter(x => x.trim()).map(x => coupe(x, '&').map(y => y.trim()));
  return { c: 'matrice', o, nom, at, lignes };
}
function courbe(L, plus) {
  const o = L.option();
  L.blancs();
  let g;
  if (L.mot('fill')) { L.mot('between'); const q = options(L.option()); g = { t: 'entre', o: q }; }
  else if (L.mot('coordinates')) { L.blancs(); g = { t: 'points', l: points(L.argument()) }; }
  else if (L.c === '(') { const q = coupe(L.groupe(), ','); g = { t: 'param', x: nu(q[0]), y: nu(q[1] || '0') }; }
  else if (L.c === '{') g = { t: 'expr', y: L.groupe() };
  else if (/^3\b/.test(L.extrait())) throw new ErreurTikz('\\addplot3 n’est pas pris en charge ; dessinez la surface avec « 3d view » et \\foreach.');
  else if (/^table\b/.test(L.extrait())) throw new ErreurTikz('\\addplot table n’est pas pris en charge ; utilisez \\addplot coordinates.');
  else throw new ErreurTikz(`Courbe illisible : « ${L.extrait()} »`);
  const r = L.jusquePointVirgule('\\addplot');
  return { c: 'courbe', plus, o, g, suite: /\\closedcycle/.test(r) ? 'ferme' : '', p: /\bnode\b/.test(r) ? chemin(r.replace(/\\closedcycle/, '')) : null };
}
function points(s) {
  const r = [];
  let k = 0;
  while (k < s.length) { if (s[k] === '(') { const f = groupe(s, k), q = coupe(s.slice(k + 1, f), ','); r.push(q.map(nu)); k = f + 1; } else k++; }
  return r;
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
  if (v.length === 2 || v.length === 3) return { t: 'xy', x: nu(v[0]), y: nu(v[1]), z: v[2] === undefined ? null : nu(v[2]) };
  const p = coupe(s, ':');
  if (p.length === 2) { const r = coupe(nu(p[1]), ' ').filter(Boolean), k = r.indexOf('and'); return { t: 'pol', a: nu(p[0]), r: k < 0 ? nu(p[1]) : r.slice(0, k).join(' '), r2: k < 0 ? null : r.slice(k + 1).join(' ') }; }
  if ((m = /^([\s\S]+?)\s*(\|-|-\|)\s*([\s\S]+)$/.exec(s))) return { t: 'perp', s: m[2], a: coordonnee(sansPar(m[1])), b: coordonnee(sansPar(m[3])) };
  if ((m = /^intersection of\s+([\s\S]+?)--([\s\S]+?)\s+and\s+([\s\S]+?)--([\s\S]+)$/.exec(s))) return { t: 'inter', l: m.slice(1).map(x => coordonnee(sansPar(x.trim()))) };
  return { t: 'nom', n: s };
}
const sansPar = s => { s = s.trim(); return s[0] === '(' && groupe(s, 0) === s.length - 1 ? s.slice(1, -1) : s; };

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
      const m = L.commande();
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
    if (L.mot('decorate')) { const o = L.option(); R.push({ op: 'decore', o, corps: chemin(L.argument()) }); continue; }
    throw new ErreurTikz(`Chemin illisible : « ${L.extrait()} »`);
  }
  return R;
}
function trace(L) {
  const o = L.option();
  if (L.mot('coordinates')) { L.blancs(); return { op: 'plot', o, l: listeCoord(L.argument()) }; }
  L.blancs();
  return { op: 'plot', o, c: coordonnee(L.groupe()) };
}
function listeCoord(s) { const r = []; let k = 0; while (k < s.length) { if (s[k] === '(') { const f = groupe(s, k); r.push(coordonnee(s.slice(k + 1, f))); k = f + 1; } else k++; } return r; }
