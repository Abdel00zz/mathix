/* Export LaTeX : le même code, avec les valeurs actuelles et les bibliothèques utiles. */
import { CLASSIQUE, estClassique } from './classique.js';
import { palette, NOMS_DVIPS } from './couleurs.js';
import { groupe, programme } from './lecture.js';
import { SCHEMAS } from './schemas.js';
import { inv, ap } from './geometrie.js';

/* ---------- commandes du moteur, écrites en TikZ ordinaire ---------- */
const cleDe = (n, o, a) => [n, o, ...a].join('§').replace(/\s+/g, ' ');
const rvb = c => { const m = /(\d+),(\d+),(\d+)/.exec(c || ''); return m && `{rgb,255:red,${m[1]};green,${m[2]};blue,${m[3]}}`; };
/** Tracés d'un solide, dans le repère en cours. */
function solideTikz({ l, m, reperes }) {
  const I = inv(m), P = p => { const q = ap(I, p); return `(${+q[0].toFixed(3)}cm,${+q[1].toFixed(3)}cm)`; };
  const noms = Array.from(reperes || [], ([nom, p]) => `\\coordinate (${nom}) at ${P(p)};`);
  const chemin = q => {
    let d = P(q.p0);
    for (const z of q.g) {
      if (z.c1) d += ' .. controls ' + P(z.c1) + ' and ' + P(z.c2) + ' .. ' + P(z.p);
      else if (!q.ferme || z !== q.g.at(-1)) d += ' -- ' + P(z.p);
    }
    return d + (q.ferme ? ' -- cycle' : '');
  };
  const chemins = l.map(([S, { s }]) => {
    const o = [`line width=${+s.ep.toFixed(2)}pt`], t = s.trait && s.trait !== 'none' && rvb(s.trait), f = !s.g2 && rvb(s.fond);
    if (t) o.push(`draw=${t}`);
    if (f) o.push(`fill=${f}`);
    if (s.g2) o.push(s.gd === 'b!' ? `inner color=${rvb(s.g1)},outer color=${rvb(s.g2)}` : `left color=${rvb(s.g1)},right color=${rvb(s.g2)}${s.gm ? `,middle color=${rvb(s.gm)}` : ''},shading angle=${+(90 + (s.ga || 0)).toFixed(1)}`);
    if (s.of !== null) o.push(`fill opacity=${+s.of}`);
    if (s.op !== 1) o.push(`opacity=${+s.op}`);
    if (s.tir) o.push('dash pattern=' + s.tir.map((x, i) => `${i % 2 ? 'off' : 'on'} ${x}pt`).join(' '));
    if (s.join) o.push(`line join=${s.join}`);
    return `\\path[${o.join(',')}] ${S.map(chemin).join(' ')};`;
  });
  return [...noms, ...chemins].join('\n');
}
/** Équivalents TikZ des solides et des schémas d'un programme déjà dessiné. */
export function equivalents(code) {
  try { return releve(programme(code)); } catch { return new Map(); /* code illisible : il est exporté tel quel */ }
}
const enCode = e => (typeof e.code === 'function' ? e.code() : e.prog && /\\solide(?![A-Za-z])/.test(e.code) ? remplace(e.code, releve(e.prog)) : e.code); // une fractale n'écrit ses points que si on les demande
function releve(prog) {
  const M = new Map();
  const va = (L, boucle) => {
    for (const c of L) {
      if (c.c === 'solide' || c.c === 'schema') {
        const k = cleDe(c.n, c.o, c.a), e = c.equivalent;
        if (!M.has(k)) M.set(k, []);
        M.get(k).push(boucle ? null : !e ? '' : e.t === 'code' ? enCode(e) : solideTikz(e));
      }
      for (const x of [c.corps, c.oui, c.non]) if (Array.isArray(x)) va(x, boucle || c.c === 'pour');
    }
  };
  va(prog, false);
  return M;
}
function remplace(c, M) {
  const re = /\\([A-Za-z]+)/g;
  let r = '', i = 0, m;
  while ((m = re.exec(c))) {
    if (m[1] !== 'solide' && !SCHEMAS.has(m[1])) continue;
    let j = re.lastIndex, o = '';
    const a = [], saute = () => { while (/\s/.test(c[j] || '')) j++; };
    saute(); if (c[j] === '[') { const f = groupe(c, j); o = c.slice(j + 1, f); j = f + 1; }
    for (saute(); c[j] === '{'; saute()) { const f = groupe(c, j); a.push(c.slice(j + 1, f)); j = f + 1; }
    if (c[j] === ';') j++;
    const L = M.get(cleDe(m[1], o, a)); if (!L || !L.length) continue;
    const e = L.shift();
    r += c.slice(i, m.index) + (e === null ? `% \\${m[1]} dans une boucle : écrivez-le hors de la boucle pour l'exporter\n` : e + '\n'); i = re.lastIndex = j;
  }
  return r + c.slice(i);
}
const BIBLIO = [['calc', /\(\s*\$|\blet\b/], ['arrows.meta', /./], ['angles', /\bpic\b|\\pic/], ['quotes', /"/], ['patterns', /\bpattern/], ['positioning', /\b(?:above|below|left|right)[^,\]]*=[^,\]]*\bof\b/], ['intersections', /name path|name intersections/], ['decorations.pathreplacing', /\bbrace\b/], ['decorations.pathmorphing', /\b(?:snake|coil|zigzag|bumps|random steps|saw)\b/], ['decorations.markings', /\bmarkings?\b/], ['shapes.geometric', /diamond|regular polygon|\bstar\b|trapezium|cylinder|isosceles triangle|(?:draw|node)[^;]*\bellipse\b/], ['shapes.symbols', /\bcloud\b/], ['shapes.misc', /rounded rectangle|cross out/], ['perspective', /3d view|isometric view/], ['3d', /canvas is/], ['backgrounds', /background/], ['fit', /\bfit\s*=/], ['through', /circle through/], ['matrix', /matrix of/], ['trees', /\bchild\b/], ['graphs', /\\graph\b/], ['graphs.standard', /subgraph\s/], ['automata', /\b(?:state|initial|accepting)\b/], ['chains', /start chain|on chain/], ['shadows', /\bshadow\b/], ['shapes.multipart', /rectangle split|circle split/], ['shapes.callouts', /callout/], ['shapes.symbols', /\b(?:cloud|starburst|signal|tape)\b/], ['spy', /\bspy\b/], ['lindenmayersystems', /lindenmayer|l-system/], ['svg.path', /\bsvg\s*[{"]/], ['mindmap', /mindmap/], ['decorations.text', /text along path/], ['cd', /\\begin\{tikzcd\}/]];
/* Environnements de repère : tous viennent de pgfplots. */
const REPERES = /\\begin\{(?:axis|semilogxaxis|semilogyaxis|loglogaxis|polaraxis|groupplot)\}/;
const TKZ_FCT = /\\tkz(?:Fct|AxeXY|AxeX|AxeY|Grid|DefPointByFct|DrawTangentLine|DrawArea|FctPar|FctPolar)(?![A-Za-z])/;
const ENCRE_DVIPS = new RegExp('\\b(?:' + NOMS_DVIPS.join('|') + ')\\b');

/* les commandes que le moteur math réécrit dans les étiquettes */
const PAQUETS = [['siunitx', /\\(?:qty|SI|unit|si|ang|num)\s*[[{]/], ['mhchem', /\\ce\s*\{/], ['systeme', /\\systeme\b/], ['polynom', /\\polylongdiv\b/], ['xlop', /\\opdiv\b/], ['physics', /\\(?:dv|pdv)\s*[[{]/], ['mathtools', /\\(?:prescript|smashoperator)\b/]];
export function versLatex(code, valeurs = {}, points = {}, o = {}) {
  /* \x^2 vaut -(3^2) dans LaTeX quand \x = -3 : on ajoute les parenthèses, hors des formules $…$ */
  let c = code.replace(/^[ \t]*%[!~=][^\n]*\n?/gm, '').trim();
  if (o.equivalents && o.equivalents.size) c = remplace(c.replace(/(^|[^\\])%[^\n]*/g, '$1'), o.equivalents);
  c = c.split(/(\$(?!\()(?:\\.|[^$\\])*\$)/).map((s, i) => (i % 2 ? s : s.replace(/(^|[^(])\\([A-Za-z]+)\s*\^/g, (_, a, n) => (/^(?:pi|theta|circ)$/.test(n) ? `${a}\\${n}^` : `${a}(\\${n})^`)))).join('');
  c = c.replace(/\\num(?=\s*[[{])/g, '\\pgfmathprintnumber'); /* \num : raccourci du moteur */
  c = c.replace(/\\pgfmathprintnumber\s*(\[[^\]]*\])?\s*\{([^{}]*)\}/g, (m, o, x) => (/^\s*(?:\\[A-Za-z]+|-?[\d.]+)\s*$/.test(x) ? m : `\\pgfmathparse{${x}}\\pgfmathprintnumber${o || ''}{\\pgfmathresult}`));
  c = c.replace(/\\usetikzlibrary\s*\{([^{}]*)\}/g, (m, n) => (estClassique(n) ? `\\tikzset{${CLASSIQUE}}` : m)); // LaTeX ne connaît pas notre bibliothèque : ses styles s'écrivent en entier
  const env = /\\begin\{tikzpicture\}/.test(c), tab = /\\tkzTab/.test(c), fct = TKZ_FCT.test(c), euc = /\\tkz(?!Tab)/.test(c), axe = REPERES.test(c), nuCd = c.trim().replace(/^\\\[\s*|\s*\\\]$|^\$|\$$/g, ''), xy = /\\xymatrix/.test(c), seul = /^\\begin\{tikzcd\}[\s\S]*\\end\{tikzcd\}$/.test(nuCd) || /^\\xymatrix[\s\S]*\}$/.test(nuCd);
  /* les options de \begin{tikzpicture}[…] sont gardées, crochets imbriqués compris */
  let opts = ''; const bt = /\\begin\{tikzpicture\}\s*/.exec(c);
  if (bt) { let i = bt.index + bt[0].length; if (c[i] === '[') { let p = 0, j = i; for (; j < c.length; j++) { if (c[j] === '[' || c[j] === '{') p++; else if (c[j] === ']' || c[j] === '}') { if (--p === 0) break; } } opts = ',' + c.slice(i + 1, j).trim(); i = j + 1; } c = c.slice(0, bt.index) + c.slice(i); }
  c = c.replace(/\\(begin|end)\{tikzpicture\}/g, '').trim();
  const ey = o.ey && o.ey !== 1 ? o.ey : null; if (ey) opts = `,y=${+ey.toPrecision(8)}cm` + opts; // « cadre » : l'axe des y a sa propre échelle
  const v = o.vue, large = v && v[1] - v[0], rayon = r => +(large && large < 5 ? r * large / 8 : r).toFixed(3); if (large && large < 5) opts = `,scale=${+(8 / large).toFixed(2)}` + opts;
  const L = BIBLIO.filter(([, re]) => re.test(c)).map(([n]) => n), clair = palette('clair'), tout = c + (o.traces || []).map(t => t.o).join() + (Object.keys(points).length ? ' blue' : ''), hex = n => clair.couleur(n).match(/\d+/g).map(v => (+v).toString(16).padStart(2, '0')).join('').toUpperCase();
  const cols = ['blue', 'red', 'green', 'orange', 'violet', 'teal', 'gray', 'brown', 'purple', 'cyan', 'magenta', 'yellow'].filter(n => new RegExp(`\\b${n}\\b`).test(tout)).map(n => `\\definecolor{${n}}{HTML}{${hex(n)}}`);
  const dejaDefini = n => new RegExp(`\\\\(?:def|pgfmathsetmacro)\\s*\\{?\\\\${n}\\b`).test(c);
  const D = Object.entries(valeurs).filter(([n, v]) => typeof v === 'number' && isFinite(v) && new RegExp(`\\\\${n}(?![A-Za-z])`).test(c)).map(([n, v]) => { const s = String(+v.toFixed(5)); if (dejaDefini(n)) c = c.replace(new RegExp(`\\\\(?:def|pgfmathsetmacro)\\s*\\{?\\\\${n}\\}?\\s*\\{[^{}]*\\}\\s*`), ''); return `\\def\\${n}{${s}}`; });
  // Les états d'un « touche … fois » : un tableau de pgfmath, lu par \p[0], \p[1]…
  for (const [n, v] of Object.entries(valeurs)) if (/^\{[-\d.,]*\}$/.test(v) && new RegExp(`\\\\${n}(?![A-Za-z])`).test(c)) D.push(`\\def\\${n}{${v.includes(',') ? `{${v.slice(1, -1)}}` : v}}`);
  for (const [n, v] of Object.entries(valeurs)) if (/latex$/.test(n) && typeof v === 'string' && new RegExp(`\\\\${n}(?![A-Za-z])`).test(c)) D.push(`\\def\\${n}{${v}}`); // la réponse écrite par l'élève
  // Tuiles et cases : des points nommés, sans la pastille d'un point mobile.
  const nommes = Object.fromEntries(Object.entries(o.lieux || {}).filter(([n]) => !(n in points) && new RegExp(`\\(\\s*${n}\\s*[).]`).test(c)));
  const P = Object.entries({ ...points, ...nommes }).map(([n, p]) => `\\coordinate (${n}) at (${+p[0].toFixed(4)}@u,${+(p[1] * (ey || 1)).toFixed(4)}@u);`);
  const T = (o.traces || []).flatMap(t => {
    const lignes = [], pas = 2 * Math.max(1, Math.ceil(t.p.length / 500));
    const segment = [];
    const termine = () => {
      if (t.points && segment.length) {
        const points = segment.map(z => '{' + z.slice(1, -1) + '}').join(',');
        lignes.push(`\\foreach \\p in {${points}} \\fill[${t.o}] (\\p) circle[radius=${rayon(.7)}pt];`);
      } else if (segment.length > 1) lignes.push(`\\draw[${t.o}] plot coordinates {${segment.join(' ')}};`);
      segment.length = 0;
    };
    // Lire le tampon dans l’ordre et garder chaque extrémité, même après sous-échantillonnage.
    const p = t.debut ? t.p.slice(t.debut).concat(t.p.slice(0, t.debut)) : t.p;
    for (let i = 0; i < p.length; i += 2) {
      if (!Number.isFinite(p[i] + p[i + 1])) { termine(); continue; }
      if (i % pas && segment.length && Number.isFinite(p[i + 2])) continue;
      segment.push(ey ? `(${+p[i].toFixed(3)}cm,${+p[i + 1].toFixed(3)}cm)` : `(${+p[i].toFixed(3)},${+p[i + 1].toFixed(3)})`);
    }
    termine();
    return lignes;
  });
  const u = /(?:^|,)\s*[xy]\s*=/.test(opts) ? 'cm' : '', mains = Object.keys(points).map(n => `\\fill[blue] (${n}) circle[radius=${rayon(2)}pt];`), cadre = v ? [`\\clip (${v[0]}${u},${v[2]}${u}) rectangle (${v[1]}${u},${v[3]}${u});`] : [], tete = ['\\mathcode`\\.="013B % virgule décimale', ...cadre, ...D, ...P.map(q => q.replace(/@u/g, u)), ...T];
  const corps = seul ? (o.document && xy ? `$${nuCd}$` : nuCd) : `${cols.length ? cols.join('\n') + '\n' : ''}\\begin{tikzpicture}[>=Stealth,help lines/.style={gray!45,very thin},/pgf/number format/use comma${opts}]\n${tete.map(x => '  ' + x).join('\n')}\n${c.split('\n').map(x => '  ' + x).join('\n')}\n${mains.map(x => '  ' + x + '\n').join('')}\\end{tikzpicture}`;
  const gestes = ['trace', 'ecris', 'pousse', 'monte', 'pulse', 'cerne', 'vient', 'passe', 'flash', 'souligne', 'secoue', 'devient', 'suit', 'deforme', 'zoom', 'touche', 'tuile', 'cible', 'saisie'].filter(n => new RegExp(`[[,]\\s*${n}\\s*=`).test(c)).map(n => `${n}/.style={${!/^(?:trace|ecris|pousse|monte)$/.test(n) || (n === 'trace' && /trace\s*=\s*\{?[^,\]{}]*:/.test(c)) ? '' : 'opacity={min(1,#1)}'}}`);
  // TikZ charge xcolor dès son initialisation. Transmettre l'option avant le premier paquet.
  const encres = ENCRE_DVIPS.test((opts + '\n' + tout).replace(/(^|[^\\])%[^\n]*/g, '$1')) ? '\\PassOptionsToPackage{dvipsnames}{xcolor}\n' : '';
  const pre = encres + `\\usepackage{amsmath,amssymb}\n\\usepackage{tikz}\n\\usetikzlibrary{${L.join(',')}}${axe ? `\n\\usepackage{pgfplots}\n\\pgfplotsset{compat=1.18${/fill between/.test(c) ? '}\n\\usepgfplotslibrary{fillbetween' : ''}${/polaraxis/.test(c) ? '}\n\\usepgfplotslibrary{polar' : ''}${/groupplot/.test(c) ? '}\n\\usepgfplotslibrary{groupplots' : ''}}` : ''}${fct ? '\n\\usepackage{tkz-fct}' : ''}${/tdplot/.test(c) ? '\n\\usepackage{tikz-3dplot}' : ''}${/\\(?:ifthenelse|whiledo)/.test(c) ? '\n\\usepackage{ifthen}' : ''}${tab ? '\n\\usepackage{tkz-tab}' : ''}${euc ? '\n\\usepackage{tkz-euclide}' : ''}${xy ? '\n\\usepackage[all]{xy}' : ''}${PAQUETS.filter(([, re]) => re.test(c)).map(([n]) => `\n\\usepackage{${n}}`).join('')}${gestes.length ? `\n\\tikzset{${gestes.join(',')}}` : ''}`;
  if (o.document) return `\\documentclass[border=4pt]{standalone}\n\\usepackage[utf8]{inputenc}\n\\usepackage[T1]{fontenc}\n${pre}\n\\begin{document}\n${corps}\n\\end{document}\n`;
  return `% Dans le préambule :\n${pre.split('\n').map(x => '% ' + x).join('\n')}\n${corps}`;
}
