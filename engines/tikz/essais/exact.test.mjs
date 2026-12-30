import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as MT from '../src/index.js';
import { verifie } from '../../../assets/js/express/tikz-verif.js';

const octets = readFileSync(new URL('../../calcul.wasm', import.meta.url));
const sans = `%! exact f(x) = x^2`;
test('sans le module, une figure qui a ses réponses se dessine, les autres disent ce qui manque', () => {
  assert.equal(MT.calculPret(), false);
  assert.equal(MT.veutCalcul(sans), true);
  assert.equal(MT.veutCalcul('\\draw (0,0)--(1,1);'), false);
  assert.throws(() => MT.deploie(sans), /pas chargé/);
  assert.equal(MT.deploie('\\draw (0,0);'), '\\draw (0,0);');
});
test('dérivée, intégrale et solutions deviennent du TikZ ordinaire, ligne pour ligne', () => {
  MT.brancherCalcul(new WebAssembly.Instance(new WebAssembly.Module(octets), {}).exports);
  const code = String.raw`%! vue -3:3 -3:3
%! curseur \a = 1 [0:2:0.1]
%! exact f(x) = x^3 - 3x
%! exact df(x) = derive(f(x), x)
%! exact R = resous(df(x) = 0, x)
%! exact A = integre(f(x), x, 0, a)
%! exact I = integre(e^(-x^2), x, 0, 1)
\draw[blue] plot[domain=-2:2] (\x,{f(\x)});
\foreach \r in \R \fill (\r,{f(\r)}) circle (2pt);
\node at (0,2) {$f'(x)=\exact{df}$, $A\egal{A}$, $I\egal{I}$, $\exact{\frac{1}{3}+\frac{1}{6}}$};`;
  const L = MT.deploie(code).split('\n');
  assert.equal(L.length, code.split('\n').length);
  assert.match(L[3], /^\\tikzset\{declare function=\{df\(\\x\)=/);
  assert.equal(L[4], '\\def\\R{(-1),1}');
  assert.match(L[5], /^%! calcule A = /);
  assert.match(L[9], /f'\(x\)=3x\^\{2\}-3/);
  assert.match(L[9], /A=\\frac\{a\^\{4\}\}\{4\}/);
  assert.match(L[9], /I\\approx 0\{,\}746824/);
  assert.match(L[9], /\$\\frac\{1\}\{2\}\$/);
  const r = verifie(MT, code, { complet: true });
  assert.deepEqual(r.erreurs, []);
  assert.equal(r.type, 'dynamique');
});
test('les réponses gardées suffisent, et ne valent plus dès que le calcul change', () => {
  const code = '%! exact f(x) = sin(x)/x\n%! exact L = limite(f(x), x, 0)\n\\node {$\\exact{L}$};', s = MT.scelle(code);
  assert.match(s, /\n%= [0-9a-f]{8} \[/);
  assert.equal(MT.sansSceau(s), code);
  assert.equal(MT.scelle(s), s);
  MT.brancherCalcul(null);
  assert.equal(MT.veutCalcul(s), false);
  assert.match(MT.deploie(s), /\\node \{\$1\$\};/);
  assert.equal(MT.veutCalcul(s.replace('sin(x)/x', 'sin(2x)/x')), true);
  MT.brancherCalcul(new WebAssembly.Instance(new WebAssembly.Module(octets), {}).exports);
});
test('les solutions périodiques remplissent la vue, une faute donne sa ligne', () => {
  assert.equal(MT.deploie('%! vue -7:7 -2:2\n%! exact R = resous(cos(x) = 0, x)').split('\n')[1].match(/-?[\d.]+/g).length, 4);
  assert.equal(MT.deploie('%! exact R = resous(x^2 = -1, x)'), '\\def\\R{}');
  assert.match(MT.deploie('%! exact R = resous(x^2 = -1, x)\n$\\exact{R}$'), /\\varnothing/);
  assert.deepEqual(verifie(MT, '%! exact R = resous(x^2 = -1, x)\n\\draw (0,0) -- (1,0);\\foreach \\r in \\R \\fill (\\r,0) circle (1pt);').erreurs, []);
  for (const [c, re, l] of [['\n%! exact L = limite(sin(x), x, inf)', /limite/, 2], ['%! exact 3x', /nom/, 1], ['%! exact A = integre(1/x, x, 0, 1)', /converge/, 1], ['%! exact f(x1) = x1', /lettres/, 1]]) assert.throws(() => MT.deploie(c), e => re.test(e.message) && e.ligne === l, c);
});
test('le LaTeX exporté ne contient ni question ni réponse gardée', () => {
  const s = MT.scelle('%! exact f(x) = x^2\n\\draw plot[domain=0:1] (\\x,{f(\\x)});'), t = MT.versLatex(MT.deploie(s));
  assert.doesNotMatch(t, /exact|%=/);
  assert.match(t, /declare function=\{f\(\\x\)=\(\\x\^2\);\}/);
});
