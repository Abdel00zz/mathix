/* Des documents LaTeX entiers, collés tels quels : préambule, calculs, clés, planches de plusieurs images. */
import test from 'node:test';
import assert from 'node:assert/strict';
import { compile } from '../src/expression.js';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { directives } from '../src/directives.js';
import { LOGO } from '../exemples-logo.js';

const r = String.raw;
const moteur = (o = {}) => new Interprete({ palette: palette('clair'), mesure: t => ({ w: t.length * 7, h: 14 }), ...o });
const rend = (code, o = {}, m = moteur()) => m.rend(code, { k: 40, variables: {}, points: {}, ...o });
const pt = (code, n = 'P') => rend(code).points.get(n).p;
const proche = (a, b, e = 1e-6) => a.forEach((x, i) => assert.ok(Math.abs(x - b[i]) < e, `${a} ≠ ${b}`));
const traces = s => { const R = [], va = L => L.forEach(q => (q.t === 'g' ? va(q.e) : R.push(q))); va(s.svg); return R; };

test('un document entier : le préambule règle la page, seules ses définitions comptent', () => {
  const s = rend(r`\documentclass[tikz,border=2mm]{standalone}
\usepackage{pgfplots} \usepackage[active,tightpage]{preview} \PreviewEnvironment{tikzpicture} \setlength\PreviewBorder{2mm}
\pgfplotsset{compat=1.18} \definecolor{brique}{RGB}{200,40,30} \newcommand{\cote}{3}
\begin{document} \begin{tikzpicture} \coordinate (P) at (\cote,1); \draw[brique] (0,0) -- (P); \end{tikzpicture} \end{document}`);
  proche(s.points.get('P').p, [3, 1]); assert.match(JSON.stringify(s.svg), /200, ?40, ?30|#c8281e/i); assert.deepEqual(s.ignores, []);
});
test('\\tikzmath : fonctions et variables', () => {
  proche(pt(r`\tikzmath{function f(\x){return \x*\x+1;}; \a=3; \b=f(\a);} \coordinate (P) at (\a,\b);`), [3, 10]);
});
test('une parenthèse finale oubliée ne bloque pas la formule', () => {
  assert.equal(compile('2*(3+1')({ lire: () => undefined, fonction: () => undefined, alea: () => 0.5, radians: false }), 8);
});
test('les clés de pgf : valeur de départ, dossier, relecture', () => {
  proche(pt(r`\tikzset{boite/.cd,largeur/.initial=2,hauteur/.initial=5} \pgfkeys{/tikz/boite/largeur=4}
\coordinate (P) at (\pgfkeysvalueof{/tikz/boite/largeur},\pgfkeysvalueof{/tikz/boite/hauteur});`), [4, 5]);
});
test('un groupe dans un chemin a son propre repère', () => {
  const d = traces(rend(r`\draw (0,0) -- (1,0) {[xscale=-1] (0,0) -- (1,0)};`)).map(q => q.a.d).join(' ');
  assert.match(d, /-40/, 'le second segment est en miroir'); assert.match(d, /(?:^|[^-\d])40/, 'le premier ne bouge pas');
});
test('out et in suivent un miroir et une rotation', () => {
  const nombres = c => traces(rend(c))[0].a.d.match(/-?[\d.]+/g).map(Number);
  const a = nombres(r`\draw (0,0) to[out=90,in=180] (1,1);`), b = nombres(r`\begin{scope}[xscale=-1]\draw (0,0) to[out=90,in=180] (1,1);\end{scope}`);
  assert.equal(a.length, b.length); a.forEach((x, i) => assert.ok(Math.abs((i % 2 ? x : -x) - b[i]) < 0.02, `${a} | ${b}`));
});
test('rotate around x, y et z tournent dans l’espace', () => {
  const p = o => pt(`\\begin{scope}[x={(1cm,0cm)},y={(0cm,1cm)},z={(0cm,0cm)},${o}]\\coordinate (P) at (1,0,0);\\end{scope}`);
  proche(p('rotate around z=90'), [0, 1]); proche(p('rotate around x=90'), [1, 0]); proche(p('rotate around y=90'), [0, 0]);
});
test('dash dot et dash dot dot ne se confondent pas', () => {
  const t = s => traces(rend(`\\draw[${s}] (0,0) -- (3,0);`))[0].a['stroke-dasharray'];
  assert.ok(t('dash dot')); assert.ok(t('dash dot dot')); assert.notEqual(t('dash dot'), t('dash dot dot'));
});
test('la flèche -> a la pointe ouverte de TikZ ; Stealth reste pleine', () => {
  const tete = o => traces(rend(`\\draw[${o}] (0,0) -- (2,0);`)).at(-1).a;
  assert.ok(!tete('->').fill || tete('->').fill === 'none', 'des ailes, pas de surface'); assert.ok(tete('-Stealth').fill && tete('-Stealth').fill !== 'none');
});
test('plusieurs images : elles se rangent en lignes sans se recouvrir', () => {
  const im = n => `\\begin{tikzpicture}\\draw (0,0) rectangle (2,1); \\coordinate (P${n}) at (0,0);\\end{tikzpicture}`, code = `\\documentclass{standalone}\\begin{document}${[1, 2, 3].map(im).join('\n')}\\end{document}`;
  const large = moteur(); large.largeur = 600; const etroit = moteur(); etroit.largeur = 120;
  const a = rend(code, {}, large), b = rend(code, {}, etroit), taille = s => [s.boite[2] - s.boite[0], s.boite[3] - s.boite[1]];
  assert.ok(a.planche && b.planche); assert.ok(taille(a)[0] > 230 && taille(a)[1] < 80, `en ligne : ${taille(a)}`); assert.ok(taille(b)[0] < 125 && taille(b)[1] > 110, `en colonne : ${taille(b)}`);
  const c = rend(code, {}, large); assert.equal(JSON.stringify(c.svg), JSON.stringify(a.svg), 'le second dessin est identique au premier');
});
test('couleurs natives : un document complet ou une directive, pas une figure ordinaire', () => {
  const D = c => directives(c).couleurs; assert.equal(D('%! couleurs natives\n\\draw (0,0);'), 'natives'); assert.notEqual(D('\\draw (0,0);'), 'natives');
});
test('une case de tableau garde sa place, et sa ligne garde la hauteur du texte', () => {
  const s = rend(r`\tkzTabInit[lgt=2,espcl=2]{$x$/.8,$f'(x)$/.8,$f(x)$/2}{$0$,$1$}`, { k: 12 }), y = t => s.etiquettes.find(e => e.tx === t).y;
  assert.ok(s.etiquettes.every(e => e.fixe && !e.mv)); assert.ok(y("$f'(x)$") - y('$x$') >= 14, 'deux lignes voisines ne se touchent pas');
});
test('une légende couvre les graduations qu’elle rencontre', () => {
  const s = rend(r`\begin{axis}[xmin=-1.6,xmax=3.6,ymin=-1.4,ymax=5.6,width=11cm,height=8cm,axis lines=middle,xtick distance=1,legend pos=south east]\addplot[domain=0:3]{x};\legend{$f$}\end{axis}`, { k: 24 });
  assert.equal(s.etiquettes.find(e => e.tx === '$f$').fixe, true); assert.ok(s.etiquettes.some(e => e.op === 0), 'une graduation passe derrière');
});
test('le logo Mathix : des courbes seulement, dans son carré', () => {
  const s = rend(LOGO[0].code), t = traces(s); assert.equal(s.etiquettes.length, 0); assert.deepEqual(s.ignores, []); assert.ok(t.length > 10);
  assert.doesNotMatch(LOGO[0].code, /includegraphics|\\node/); assert.doesNotMatch(JSON.stringify(s.svg), /NaN|Infinity/);
});
