/* Étiquettes et phrases : texte LaTeX → HTML sûr. Tout texte est échappé ; les formules passent par KaTeX. */
import { groupe } from './lecture.js';

const echappe = s => s.replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const memo = new Map(), formules = new Map();
function garde(cache, cle, valeur, limite) {
  if (cache.size >= limite) cache.delete(cache.keys().next().value);
  cache.set(cle, valeur);
  return valeur;
}
let katexGlobal = null, teintes = {};
/** `couleurs` : les teintes de la page (`{ blue: '#1414c8' }`), pour que `\textcolor{blue}` ait le bleu des traits. */
export const choisisKatex = (k, couleurs = teintes) => { katexGlobal = k; teintes = couleurs; memo.clear(); formules.clear(); };
const leKatex = () => katexGlobal || (typeof globalThis !== 'undefined' && globalThis.katex) || null;

/* Les mots de couleur des fiches : `\bleu{…}`, dans une phrase comme dans une formule. */
const MOTS = { bleu: 'blue', orange: 'orange', viol: 'violet', vrai: 'green' };
const teinte = c => { const x = teintes[c] || c; return /^(?:[a-z]+|#[0-9a-f]{3,8})$/i.test(x) ? x : /^[0-9a-f]{6}$/i.test(x) ? `#${x}` : null; };
const enCouleur = s => s
  .replace(/\\(bleu|orange|viol|vrai)(?![A-Za-z])\s*(\{|\\[A-Za-z]+|[^\\])/g, (_, m, x) => `\\textcolor{${teinte(MOTS[m])}}{${x === '{' ? '' : `${x}}`}`)
  .replace(/\\(textcolor|color)\s*\{([A-Za-z]+)\}/g, (_, m, c) => `\\${m}{${teinte(c) || c}}`)
  .replace(/\\num\s*\{\s*([\d.,]+)\s*\}/g, (_, x) => milliers(x).replace(',', '{,}').replaceAll('\u202f', '\\,'));

/* Raccourcis courants des paquets physics et siunitx, que KaTeX ne connaît pas. */
const RACCOURCIS = Object.freeze({
  '\\vb': '\\mathbf{#1}', '\\vu': '\\hat{\\mathbf{#1}}', '\\vv': '\\overrightarrow{#1}', '\\dd': '\\mathrm{d}', '\\dv': '\\frac{\\mathrm{d}#1}{\\mathrm{d}#2}', '\\pdv': '\\frac{\\partial #1}{\\partial #2}', '\\abs': '\\left|#1\\right|', '\\norm': '\\left\\|#1\\right\\|', '\\expval': '\\left\\langle #1\\right\\rangle',
  '\\degree': '^\\circ', '\\celsius': '^\\circ\\mathrm{C}', '\\micro': '\\mu',
});
const PREFIXE = { kilo: '\\mathrm{k}', milli: '\\mathrm{m}', centi: '\\mathrm{c}', micro: '\\mu ', nano: '\\mathrm{n}', pico: '\\mathrm{p}', mega: '\\mathrm{M}', giga: '\\mathrm{G}', tera: '\\mathrm{T}', per: '/', squared: '^2', cubed: '^3', square: '', degree: '{}^\\circ', degreeCelsius: '{}^\\circ\\mathrm{C}', celsius: '{}^\\circ\\mathrm{C}', ohm: '\\Omega ', percent: '\\%', metre: '\\mathrm{m}', meter: '\\mathrm{m}', gram: '\\mathrm{g}', second: '\\mathrm{s}', newton: '\\mathrm{N}', joule: '\\mathrm{J}', watt: '\\mathrm{W}', volt: '\\mathrm{V}', ampere: '\\mathrm{A}', kelvin: '\\mathrm{K}', pascal: '\\mathrm{Pa}', hertz: '\\mathrm{Hz}', mole: '\\mathrm{mol}', litre: '\\mathrm{L}', liter: '\\mathrm{L}', electronvolt: '\\mathrm{eV}', radian: '\\mathrm{rad}', tesla: '\\mathrm{T}', coulomb: '\\mathrm{C}', henry: '\\mathrm{H}', farad: '\\mathrm{F}', hour: '\\mathrm{h}', minute: '\\mathrm{min}', TeV: '\\mathrm{TeV}', GeV: '\\mathrm{GeV}', MeV: '\\mathrm{MeV}', keV: '\\mathrm{keV}', eV: '\\mathrm{eV}' };
/* « \\kilo\\metre\\per\\hour », « m/s^2 », « kg.m » → une unité droite */
const unites = u => u.replace(/\\([A-Za-z]+)\s*/g, (_, n) => PREFIXE[n] ?? `\\mathrm{${n}}`).replace(/(^|[^A-Za-z\\{])([A-Za-z]+)(?![A-Za-z]*\})/g, '$1\\mathrm{$2}').replace(/\./g, '\\cdot ');
const nombreSI = x => x.trim().replace(/([\d.,]*)\s*[eE]\s*([-+]?\d+)/, (_, a, b) => `${a ? `${a}\\times ` : ''}10^{${+b}}`).replace(/(\d)\.(\d)/g, '$1{,}$2').replace(/\+-/g, '\\pm ');
const mesures = s0 => { const s = s0.includes('\\') ? s0.replace(/\\(?:bidi)?contour\s*(?:\[[^\]]*\])?\s*\{[^{}]*\}/g, '').replace(/\\(vb|vu|dv|pdv|abs|norm)\*/g, '\\$1') : s0; return (/\\(?:SI|si|qty|unit)(?![A-Za-z])/.test(s) ? s.replace(/\\(?:SI|qty)\s*(?:\[[^\]]*\])?\s*\{([^{}]*)\}\s*\{([^{}]*)\}/g, (_, x, u) => `${nombreSI(x)}\\,${unites(u)}`).replace(/\\(?:si|unit)\s*(?:\[[^\]]*\])?\s*\{([^{}]*)\}/g, (_, u) => unites(u)) : s); };

function formule(s, bloc) {
  const K = leKatex();
  if (!K) return `<i>${echappe(s)}</i>`;
  // Une valeur qui change dans une phrase ne doit pas obliger KaTeX à
  // recomposer toutes les autres formules à chaque image.
  const cle = (bloc ? '\\displaystyle ' : '') + s, connue = formules.get(cle);
  if (connue !== undefined) return connue;
  try {
    const h = K.renderToString(mesures(enCouleur(cle)), { macros: { ...RACCOURCIS }, throwOnError: false, strict: 'ignore', trust: false, output: 'html' });
    return garde(formules, cle, h, 512);
  } catch (_) { return `<i>${echappe(s)}</i>`; }
}

/* ---------- le texte, hors des formules ---------- */
const ENVELOPPES = {
  textbf: ['<b>', '</b>'], textit: ['<em>', '</em>'], emph: ['<em>', '</em>'], textsl: ['<em>', '</em>'], underline: ['<u>', '</u>'], uline: ['<u>', '</u>'], sout: ['<s>', '</s>'],
  texttt: ['<code>', '</code>'], textsc: ['<span style="font-variant:small-caps">', '</span>'], textsuperscript: ['<sup>', '</sup>'], up: ['<sup>', '</sup>'], textsubscript: ['<sub>', '</sub>'],
  fbox: ['<span style="border:1px solid;padding:.1em .3em">', '</span>'], framebox: ['<span style="border:1px solid;padding:.1em .3em">', '</span>'], shortstack: ['<span style="display:inline-block;text-align:center">', '</span>'],
  textrm: ['', ''], textsf: ['', ''], textup: ['', ''], textmd: ['', ''], textnormal: ['', ''], text: ['', ''], makebox: ['', ''],
  mbox: ['<span style="white-space:nowrap">', '</span>'], hbox: ['<span style="white-space:nowrap">', '</span>'],
};
/* Une déclaration vaut jusqu'à la fin de son groupe. */
/** Couleur d'une longueur d'onde en nanomètres, comme le modèle « wave » de xcolor. */
const onde = l => {
  const v = l < 440 ? [(440 - l) / 60, 0, 1] : l < 490 ? [0, (l - 440) / 50, 1] : l < 510 ? [0, 1, (510 - l) / 20] : l < 580 ? [(l - 510) / 70, 1, 0] : l < 645 ? [1, (645 - l) / 65, 0] : [1, 0, 0], f = l < 420 ? 0.3 + (0.7 * (l - 380)) / 40 : l > 700 ? 0.3 + (0.7 * (780 - l)) / 80 : 1;
  return `rgb(${v.map(c => Math.round(255 * Math.max(0, c * f) ** 0.8)).join()})`;
};
const DECLARE = { bfseries: ['<b>', '</b>'], bf: ['<b>', '</b>'], itshape: ['<em>', '</em>'], it: ['<em>', '</em>'], em: ['<em>', '</em>'], scshape: ENVELOPPES.textsc, ttfamily: ENVELOPPES.texttt };
const SIGNES = {
  degre: '°', degres: '°', textdegree: '°', euro: '€', texteuro: '€', EUR: '€', No: 'N°\u00a0', no: 'n°\u00a0', og: '«\u00a0', fg: '\u00a0»', guillemotleft: '«', guillemotright: '»', S: '§',
  ldots: '…', dots: '…', textellipsis: '…', textbullet: '•', textendash: '–', textemdash: '—', textbackslash: '\\', textasciitilde: '~', textquoteright: '’', slash: '/', LaTeX: 'LaTeX', TeX: 'TeX',
  oe: 'œ', OE: 'Œ', ae: 'æ', AE: 'Æ', ss: 'ß', quad: '\u2003', qquad: '\u2003\u2003', enspace: '\u2002', thinspace: '\u2009', nobreakspace: '\u00a0', space: ' ',
  ier: '<sup>er</sup>', iers: '<sup>ers</sup>', iere: '<sup>re</sup>', ieres: '<sup>res</sup>', ieme: '<sup>e</sup>', iemes: '<sup>es</sup>', newline: '<br>', par: '<br>', linebreak: '<br>',
};
const MUETTES = /^(?:tiny|scriptsize|footnotesize|small|normalsize|large|Large|LARGE|huge|Huge|centering|strut|noindent|rmfamily|sffamily|mdseries|upshape|normalfont|relax|displaystyle|textstyle|raggedright|raggedleft)$/;
const PONCTUATION = { ',': '\u2009', ';': '\u2009', ':': '\u2009', ' ': '\u2009', '!': '', '-': '', '/': '', '@': '' };
const ACCENTS = { "'": '\u0301', '`': '\u0300', '^': '\u0302', '"': '\u0308', '~': '\u0303', '=': '\u0304', '.': '\u0307', c: '\u0327', v: '\u030c' };
const DEUX = /^(?:[dt]?frac|[dt]?binom|overset|underset|stackrel|SI|qty)$/, LONGUEUR = /^\s*-?\d*\.?\d+\s*(?:em|ex|mm|cm|pt|px)\s*$/;

function saut(longueur) {
  if (!longueur || !LONGUEUR.test(longueur)) return '<br>';
  const d = longueur.replace(/\s/g, '');
  return `<br><span style="display:block;margin-top:${d}"></span>`;
}

function texte(s) {
  let r = '', i = 0;
  const blancs = () => { while (s[i] === ' ' || s[i] === '\n') i++; };
  /* L'argument suivant : `{…}`, une commande ou un seul signe, comme TeX. */
  const argument = () => {
    blancs();
    if (s[i] === '{') { const g = groupe(s, i); if (g > i) { const x = s.slice(i + 1, g); i = g + 1; return x; } }
    const m = /^\\(?:[A-Za-z]+|[\s\S])|^[^\\]/.exec(s.slice(i)); if (!m) return ''; i += m[0].length; return m[0];
  };
  const option = () => { blancs(); if (s[i] !== '[') return null; const f = s.indexOf(']', i); if (f < 0) return null; const x = s.slice(i + 1, f); i = f + 1; return x; };
  const jusque = fin => { const f = s.indexOf(fin, i), x = f < 0 ? s.slice(i) : s.slice(i, f); i = f < 0 ? s.length : f + fin.length; return x; };
  while (i < s.length) {
    const c = s[i];
    if (c === '$') {
      if (s[i + 1] === '$') { i += 2; r += formule(jusque('$$'), true); continue; }
      const m = /^\$((?:\\[\s\S]|[^$\\])*)\$/.exec(s.slice(i));
      if (!m) { r += '$'; i++; } else { r += m[1] ? formule(m[1]) : ''; i += m[0].length; }
      continue;
    }
    if (c === '{') { const g = groupe(s, i); if (g > i) { r += texte(s.slice(i + 1, g)); i = g + 1; } else i++; continue; }
    if (c === '}') { i++; continue; }
    if (c === '~') { r += '\u00a0'; i++; continue; }
    if (c !== '\\') { const m = /^[^\\${}~]+/.exec(s.slice(i))[0]; r += echappe(m).replace(/---/g, '—').replace(/--/g, '–').replace(/ (?=[:;?!])/g, '\u202f').replace(/« /g, '«\u00a0').replace(/ »/g, '\u00a0»'); i += m.length; continue; }
    const debut = i, m = /^\\([A-Za-z]+)\*?|^\\([\s\S])/.exec(s.slice(i));
    if (!m) { r += '\\'; i++; continue; }
    i += m[0].length;
    if (m[2] !== undefined) {
      const q = m[2];
      if (q === '\\') r += saut(option());
      else if (q === '(') r += formule(jusque('\\)'));
      else if (q === '[') r += formule(jusque('\\]'), true);
      else if (q in ACCENTS) { const a = argument().replace(/^\\([ij])$/, '$1'); r += echappe((a[0] || '') + ACCENTS[q] + a.slice(1)).normalize('NFC'); }
      else r += PONCTUATION[q] ?? echappe(q);
      continue;
    }
    const n = m[1];
    if (n === 'begin') { r += cadre(argument()); continue; }
    if ((n === 'c' || n === 'v') && /^\s*\{?[A-Za-z]/.test(s.slice(i))) { const a = argument(); r += echappe(a[0] + ACCENTS[n] + a.slice(1)).normalize('NFC'); continue; }
    if (Object.hasOwn(ENVELOPPES, n)) { option(); const [a, b] = ENVELOPPES[n]; r += a + texte(argument()) + b; continue; }
    if (Object.hasOwn(MOTS, n)) { const t = teinte(MOTS[n]); r += `<b class="t-${n}" style="color:${t}">${texte(argument())}</b>`; continue; }
    if (n === 'textcolor' || n === 'colorbox') { const o = option(), z = argument(), t = o === 'wave' ? onde(+z) : teinte(z), x = texte(argument()); r += t ? `<span style="${n === 'colorbox' ? 'background' : 'color'}:${t}">${x}</span>` : x; continue; }
    if (n === 'contour' || n === 'bidicontour') { const t = teinte(argument()), x = texte(argument()); r += t ? `<span style="-webkit-text-stroke:.06em ${t};paint-order:stroke fill">${x}</span>` : x; continue; }
    if (n === 'color') { const t = teinte(argument()), x = texte(s.slice(i)); return r + (t ? `<span style="color:${t}">${x}</span>` : x); }
    if (Object.hasOwn(DECLARE, n)) { blancs(); const [a, b] = DECLARE[n]; return r + a + texte(s.slice(i)) + b; }
    if (Object.hasOwn(SIGNES, n)) { if (s.startsWith('{}', i)) i += 2; else blancs(); r += SIGNES[n]; continue; }
    if (MUETTES.test(n)) { blancs(); continue; }
    if (n === 'hspace' || n === 'vspace') { const l = argument(); if (n === 'hspace' && LONGUEUR.test(l)) r += `<span style="display:inline-block;width:${l.replace(/\s/g, '')}"></span>`; continue; }
    if (n === 'ensuremath') { r += formule(argument()); continue; }
    if (n === 'bm' || n === 'boldmath') { const a = n === 'bm' ? argument() : ''; r += a.includes('$') ? `<b>${texte(a.replace(/\$([^$]+)\$/g, (_, x) => `$\\boldsymbol{${x}}$`))}</b>` : a ? formule(`\\boldsymbol{${a}}`) : ''; continue; }
    if (n === 'num' && !/^\s*\[?[^\]]*\]?\s*\{[^{}]*\\/.test(s.slice(i))) { option(); r += milliers(argument().trim()); continue; }
    /* Une commande de formule écrite sans `$` (\frac12, \vec{u}, \alpha…) : ses arguments la suivent. */
    if (DEUX.test(n)) { argument(); argument(); } else { option(); while (s[i] === '{') argument(); }
    r += formule(s.slice(debut, i));
  }
  return r;

  /* \begin{…} … \end{…} : un tableau de texte, une liste, sinon une formule. */
  function cadre(e) {
    const debut = i, fin = `\\end{${e}}`; let n = 1;
    const re = new RegExp(`\\\\(begin|end)\\{${e.replace(/[.*+?^$(){}|[\]\\]/g, '\\$&')}\\}`, 'g'); re.lastIndex = i;
    let q, f = s.length; while (n && (q = re.exec(s))) { n += q[1] === 'begin' ? 1 : -1; f = q.index; }
    if (n) f = s.length;
    i = Math.min(s.length, f + fin.length);
    const d = s.slice(debut, f);
    if (/^(?:center|flushleft|flushright|minipage)$/.test(e)) return texte(e === 'minipage' ? d.replace(/^\s*(?:\[[^\]]*\])?\s*\{[^{}]*\}/, '') : d);
    if (e === 'itemize' || e === 'enumerate') return d.split(/\\item(?![A-Za-z])\s*/).slice(1).map((x, k) => `${e === 'itemize' ? '•' : `${k + 1}.`}\u00a0${texte(x.trim())}`).join('<br>');
    const aligne = /^(align|gather|equation|multline|displaymath|math)\*?$/.exec(e); if (aligne) return formule(aligne[1] === 'align' ? `\\begin{aligned}${d}\\end{aligned}` : `\\begin{gathered}${d}\\end{gathered}`, true);
    if (e !== 'tabular') return formule(`\\begin{${e}}${d}${fin}`);
    const g = groupe(d, d.indexOf('{')), col = d.slice(d.indexOf('{') + 1, g).replace(/[@!]\{[^{}]*\}/g, '').replace(/[pmb]\{[^{}]*\}/g, 'l').replace(/[^lcr]/g, '');
    const filets = d.includes('\\hline'), bord = filets || /\|/.test(d.slice(0, g)) ? 'border:1px solid;' : '';
    return `<table style="border-collapse:collapse;display:inline-table;vertical-align:middle">${coupe(d.slice(g + 1).replace(/\\(?:hline|toprule|midrule|bottomrule)(?![A-Za-z])/g, ''), '\\\\').filter(l => l.trim()).map(l => `<tr>${coupe(l, '&').map((x, k) => `<td style="${bord}padding:.1em .45em;text-align:${{ c: 'center', r: 'right' }[col[k]] || 'left'}">${texte(x.trim())}</td>`).join('')}</tr>`).join('')}</table>`;
  }
}
/** 12500.5 → « 12 500,5 ». */
const milliers = x => { const [e, d] = echappe(x).replace(',', '.').split('.'); return e.replace(/\B(?=(?:\d{3})+$)/g, e.length > 4 ? '\u202f' : '') + (d ? `,${d}` : ''); };
/* Coupe `s` à chaque `par`, sauf dans un groupe ou une formule. */
function coupe(s, par) {
  const l = []; let d = 0, n = 0, f = false;
  for (let i = 0; i < s.length; i++) {
    if (!n && !f && s.startsWith(par, i)) { l.push(s.slice(d, i)); i += par.length - 1; d = i + 1; continue; }
    if (s[i] === '\\') i++; else if (s[i] === '$') f = !f; else if (s[i] === '{') n++; else if (s[i] === '}') n--;
  }
  return [...l, s.slice(d)];
}

/** Ce que rien ne sait écrire dans une étiquette ou une phrase : `['\\foo']`. Vide sans KaTeX. */
export function inconnues(tx) {
  if (!leKatex() || !tx.includes('\\')) return [];
  const h = html(tx), l = [...h.matchAll(/color:\s*#cc0000[^>]*>(?:<[^>]*>)*(\\[A-Za-z]+)/g)].map(m => m[1]);
  for (const m of h.matchAll(/katex-error" title="([^"]*)"/g)) l.push(m[1].replace(/^ParseError: KaTeX parse error: /, ''));
  return [...new Set(l)];
}

/** Formule dont chaque terme se retrouve par son rang (`data-p`) ; l'espacement de TeX ne change pas. */
export function htmlTermes(T) {
  const K = leKatex(), s = T.map((x, i) => x.muet ?? `\\htmlData{p=${i}}{${enCouleur(x.t)}}`).join(' ');
  return K ? K.renderToString(s, { throwOnError: false, strict: 'ignore', trust: c => c.command === '\\htmlData', output: 'html' }) : `<i>${echappe(T.map(x => x.t ?? '').join(''))}</i>`;
}
export function html(tx) {
  return memo.get(tx) ?? garde(memo, tx, texte(tx), 3000);
}
