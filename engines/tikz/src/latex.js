/* Export LaTeX : le même code, avec les valeurs actuelles et les bibliothèques utiles. */
import { palette } from './couleurs.js';
const BIBLIO = [['calc', /\(\s*\$|\blet\b/], ['arrows.meta', /./], ['angles', /\bpic\b|\\pic/], ['quotes', /"/], ['patterns', /\bpattern/], ['positioning', /\b(?:above|below|left|right)[^,\]]*=[^,\]]*\bof\b/], ['intersections', /name path|name intersections/], ['decorations.pathreplacing', /\bbrace\b/], ['decorations.pathmorphing', /\b(?:snake|coil|zigzag|bumps|random steps|saw)\b/], ['decorations.markings', /\bmarkings?\b/], ['shapes.geometric', /diamond|regular polygon|\bstar\b|trapezium|isosceles triangle|(?:draw|node)[^;]*\bellipse\b/], ['shapes.misc', /rounded rectangle|cross out/], ['perspective', /3d view|isometric view/], ['3d', /canvas is/], ['backgrounds', /background/], ['fit', /\bfit\s*=/], ['through', /circle through/], ['matrix', /matrix of/], ['trees', /\bchild\b/]];

export function versLatex(code, valeurs = {}, points = {}, o = {}) {
  /* \x^2 vaut -(3^2) dans LaTeX quand \x = -3 : on ajoute les parenthèses, hors des formules $…$ */
  let c = code.replace(/^[ \t]*%![^\n]*\n?/gm, '').trim();
  c = c.split(/(\$(?!\()(?:\\.|[^$\\])*\$)/).map((s, i) => (i % 2 ? s : s.replace(/(^|[^(])\\([A-Za-z]+)\s*\^/g, (_, a, n) => (/^(?:pi|theta|circ)$/.test(n) ? `${a}\\${n}^` : `${a}(\\${n})^`)))).join('');
  c = c.replace(/\\num(?=\s*[[{])/g, '\\pgfmathprintnumber'); /* \num : raccourci du moteur */
  c = c.replace(/\\pgfmathprintnumber\s*(\[[^\]]*\])?\s*\{([^{}]*)\}/g, (m, o, x) => (/^\s*(?:\\[A-Za-z]+|-?[\d.]+)\s*$/.test(x) ? m : `\\pgfmathparse{${x}}\\pgfmathprintnumber${o || ''}{\\pgfmathresult}`));
  const env = /\\begin\{tikzpicture\}/.test(c), tab = /\\tkzTab/.test(c), axe = /\\begin\{axis\}/.test(c);
  /* les options de \begin{tikzpicture}[…] sont gardées, crochets imbriqués compris */
  let opts = ''; const bt = /\\begin\{tikzpicture\}\s*/.exec(c);
  if (bt) { let i = bt.index + bt[0].length; if (c[i] === '[') { let p = 0, j = i; for (; j < c.length; j++) { if (c[j] === '[' || c[j] === '{') p++; else if (c[j] === ']' || c[j] === '}') { if (--p === 0) break; } } opts = ',' + c.slice(i + 1, j).trim(); i = j + 1; } c = c.slice(0, bt.index) + c.slice(i); }
  c = c.replace(/\\(begin|end)\{tikzpicture\}/g, '').trim();
  const v = o.vue, large = v && v[1] - v[0], rayon = r => +(large && large < 5 ? r * large / 8 : r).toFixed(3); if (large && large < 5) opts = `,scale=${+(8 / large).toFixed(2)}` + opts;
  const L = BIBLIO.filter(([, re]) => re.test(c)).map(([n]) => n), clair = palette('clair'), tout = c + (o.traces || []).map(t => t.o).join() + (Object.keys(points).length ? ' blue' : ''), hex = n => clair.couleur(n).match(/\d+/g).map(v => (+v).toString(16).padStart(2, '0')).join('').toUpperCase();
  const cols = ['blue', 'red', 'green', 'orange', 'violet', 'teal', 'gray', 'brown', 'purple', 'cyan', 'magenta', 'yellow'].filter(n => new RegExp(`\\b${n}\\b`).test(tout)).map(n => `\\definecolor{${n}}{HTML}{${hex(n)}}`);
  const dejaDefini = n => new RegExp(`\\\\(?:def|pgfmathsetmacro)\\s*\\{?\\\\${n}\\b`).test(c);
  const D = Object.entries(valeurs).filter(([n, v]) => typeof v === 'number' && isFinite(v) && new RegExp(`\\\\${n}(?![A-Za-z])`).test(c)).map(([n, v]) => { const s = String(+v.toFixed(5)); if (dejaDefini(n)) c = c.replace(new RegExp(`\\\\(?:def|pgfmathsetmacro)\\s*\\{?\\\\${n}\\}?\\s*\\{[^{}]*\\}\\s*`), ''); return `\\def\\${n}{${s}}`; });
  const P = Object.entries(points).map(([n, p]) => `\\coordinate (${n}) at (${+p[0].toFixed(4)}@u,${+p[1].toFixed(4)}@u);`);
  const T = (o.traces || []).filter(t => t.p.length > 3).map(t => { const n = t.p.length / 2, k = Math.max(1, Math.ceil(n / 250)), q = []; for (let i = 0; i < n; i += k) q.push(`(${+t.p[2 * i].toFixed(3)},${+t.p[2 * i + 1].toFixed(3)})`); return t.points ? `\\foreach \\p in {${q.map(z => '{' + z.slice(1, -1) + '}').join(',')}} \\fill[${t.o}] (\\p) circle[radius=${rayon(.7)}pt];` : `\\draw[${t.o}] plot coordinates {${q.join(' ')}};`; }); 
  const u = /(?:^|,)\s*[xy]\s*=/.test(opts) ? 'cm' : '', mains = Object.keys(points).map(n => `\\fill[blue] (${n}) circle[radius=${rayon(2)}pt];`), cadre = v ? [`\\clip (${v[0]}${u},${v[2]}${u}) rectangle (${v[1]}${u},${v[3]}${u});`] : [], tete = ['\\mathcode`\\.="013B % virgule décimale', ...cadre, ...D, ...P.map(q => q.replace(/@u/g, u)), ...T];
  const corps = `${cols.length ? cols.join('\n') + '\n' : ''}\\begin{tikzpicture}[>=Stealth,help lines/.style={gray!45,very thin},/pgf/number format/use comma${opts}]\n${tete.map(x => '  ' + x).join('\n')}\n${c.split('\n').map(x => '  ' + x).join('\n')}\n${mains.map(x => '  ' + x + '\n').join('')}\\end{tikzpicture}`;
  const gestes = ['trace', 'ecris', 'pousse', 'monte', 'pulse', 'cerne', 'vient'].filter(n => new RegExp(`[[,]\\s*${n}\\s*=`).test(c)).map(n => `${n}/.style={${/pulse|cerne|vient/.test(n) || (n === 'trace' && /trace\s*=\s*\{?[^,\]{}]*:/.test(c)) ? '' : 'opacity={min(1,#1)}'}}`);
  const pre = `\\usepackage{amsmath,amssymb}\n\\usepackage{tikz}\n\\usetikzlibrary{${L.join(',')}}${axe ? `\n\\usepackage{pgfplots}\n\\pgfplotsset{compat=1.18${/fill between/.test(c) ? '}\n\\usepgfplotslibrary{fillbetween' : ''}}` : ''}${tab ? '\n\\usepackage{tkz-tab}' : ''}${gestes.length ? `\n\\tikzset{${gestes.join(',')}}` : ''}`;
  if (o.document) return `\\documentclass[border=4pt]{standalone}\n\\usepackage[utf8]{inputenc}\n\\usepackage[T1]{fontenc}\n${pre}\n\\begin{document}\n${corps}\n\\end{document}\n`;
  return `% Dans le préambule :\n${pre.split('\n').map(x => '% ' + x).join('\n')}\n${corps}`;
}
