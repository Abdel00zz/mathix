/* node --test essais/*.test.mjs  (aucune dépendance, aucun navigateur) */
import test from 'node:test';
import assert from 'node:assert/strict';
import { compile } from '../src/expression.js';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { directives } from '../src/directives.js';
import { Simulation } from '../src/simulation.js';
import { versLatex } from '../src/latex.js';
import { EXEMPLES } from '../exemples.js';

const envDe = V => ({ lire: n => V[n], fonction: () => undefined, alea: () => 0.5, radians: false });
const val = (s, V = {}) => compile(s)(envDe(V));
const moteur = () => new Interprete({ palette: palette('clair'), mesure: t => ({ w: t.length * 7, h: 14 }) });
const rend = (code, o = {}) => moteur().rend(code, { k: 40, variables: {}, points: {}, ...o });
const pt = (code, n = 'P', o) => rend(code, o).points.get(n).p;
const proche = (a, b, e = 1e-6) => [].concat(a).forEach((x, i) => assert.ok(Math.abs(x - [].concat(b)[i]) < e, `${a} ≠ ${b}`));

test('expressions', () => {
  proche(val('2+3*4^2'), 50); proche(val('sin(30)+cos(60)'), 1); proche(val('sqrt(16)/2'), 2); proche(val('-2^2'), -4);
  proche(val('\\x^2', { x: -3 }), 9); proche(val('mod(7,3)'), 1); proche(val('1>0 ? 5 : 6'), 5); proche(val('max(1,4,2)'), 4); proche(val('deg(pi)'), 180);
});
test('coordonnées, contrôlées avec pdflatex', () => {
  proche(pt('\\coordinate (P) at (60:2);'), [1, Math.sqrt(3)]);
  proche(pt('\\coordinate (A) at (0,0); \\coordinate (B) at (4,2); \\coordinate (P) at ($(A)!.5!(B)$);'), [2, 1]);
  proche(pt('\\coordinate (A) at (0,0); \\coordinate (B) at (4,0); \\coordinate (C) at (1,3); \\coordinate (P) at ($(A)!(C)!(B)$);'), [1, 0]);
  proche(pt('\\coordinate (A) at (1,2); \\coordinate (B) at (4,0); \\coordinate (P) at (A -| B);'), [4, 2]);
  proche(pt('\\begin{scope}[shift={(5,5)}]\\coordinate (P) at ($(1,1)+(2,0)$);\\end{scope}'), [8, 6]);
  proche(pt('\\begin{scope}[rotate=90]\\coordinate (P) at (1,0);\\end{scope}'), [0, 1]);
  proche(pt('\\path[name path=a] (0,0) -- (2,2); \\path[name path=b] (0,2) -- (2,0); \\path[name intersections={of=a and b,by=P}];'), [1, 1], 1e-3);
});
test('un style posé dans un scope y reste', () => {
  const s = rend('\\begin{scope}[every node/.style={draw}]\\node at (0,0) {a};\\end{scope}\\node at (3,0) {b};');
  assert.equal(s.svg.length, 1);
});
test('foreach, remember, ifnum', () => {
  proche(pt('\\foreach \\i [remember=\\s as \\p (initially 0)] in {1,...,5} {\\pgfmathsetmacro{\\s}{\\p+\\i}\\coordinate (P) at (\\s,0);}'), [15, 0]);
  proche(pt('\\coordinate (P) at (0,0); \\ifnum 3>2 \\coordinate (P) at (7,0); \\fi'), [7, 0]);
});
test('une instruction inchangée n’est pas recalculée', () => {
  const m = moteur(), c = '\\draw (0,0) -- (1,1);\n\\draw (0,0) -- (\\a,1);', r = a => m.rend(c, { k: 40, variables: { a }, points: {} }).svg.slice();
  const x = r(1), y = r(2); assert.equal(x[0], y[0]); assert.notEqual(x[1], y[1]);
});
test('erreurs situées à la bonne ligne', () => {
  for (const [c, l, m] of [['\\draw (0,0) -- (1,1);\n\n\\draw (Z) -- (1,1);', 3, /Point inconnu/], ['\\draw (0,0) -- (1,1);\n\\draw (0,0) -- (', 2, /./], ['\\draw (0,0) -- (1,0);\n\\bidule;', 2, /./]]) assert.throws(() => rend(c), e => e.name === 'ErreurTikz' && e.ligne === l && m.test(e.message), c);
  assert.throws(() => directives('\\draw (0,0);\n%! curseur a'), e => e.ligne === 2);
  assert.throws(() => rend('\\foreach \\x in {1,...,1000000} \\draw (0,0) -- (\\x,1);'), /trop longue/);
});
test('le texte est échappé', () => { assert.ok(!JSON.stringify(rend('\\node at (0,0) {<img src=x onerror=alert(1)>};').svg).includes('<img')); });
test('simulation : précision et choc', () => {
  const D = directives('%! etat y=4, v=0\n%! derive y=\\v, v=-10\n%! evenement \\y<0 : v=-0.5*\\v, y=0'), V = {}, S = new Simulation(D, V, envDe(V));
  S.init(); let choc = null, av = 0; for (let i = 0; i < 480 && !choc; i++) { S.avance(1 / 240); if (V.v > av + 1) choc = [V.t, V.v]; av = V.v; }
  assert.ok(Math.abs(choc[0] - Math.sqrt(0.8)) < 1 / 240 + 1e-6); proche(choc[1], Math.sqrt(80) / 2, 0.05);
  const D2 = directives('%! etat x=1, v=0\n%! derive x=\\v, v=-\\x'), W = {}, T = new Simulation(D2, W, envDe(W)); T.init(); for (let i = 0; i < 2400; i++) T.avance(1 / 240); proche(W.x, Math.cos(W.t), 1e-8);
});
test('point limité à un ou deux intervalles', () => {
  assert.deepEqual(directives('%! point M = (1,1) sur courbe {\\x} dans -3:3').points[0].dans, ['-3', '3']);
  assert.deepEqual(directives('%! point M = (1,1) dans -3:3 -2:2 pas 0.5').points[0].dans, ['-3', '3', '-2', '2']);
});
test('export LaTeX', () => {
  const s = versLatex('%! curseur a=2 [0:3:1] {a}\n\\begin{tikzpicture}[scale=2]\n\\draw[blue] (0,0) -- (\\a,{\\a^2});\n\\end{tikzpicture}', { a: 3 }, { M: [1, 2] }, { document: true });
  for (const x of ['\\def\\a{3}', '(\\a)^2', 'scale=2', '\\coordinate (M) at (1,2)', '\\documentclass']) assert.ok(s.includes(x), x + '\n' + s); assert.ok(!s.includes('%!'));
});
test('toute la galerie se dessine sans option ignorée', () => {
  for (const x of EXEMPLES) {
    const D = directives(x.code), V = { t: 0 }, C = {}, env = { ...envDe(V), lire: n => V[n] ?? (C[n] && C[n](env)) }, P = {};
    D.calculs.forEach(([n, s]) => { C[n] = compile(s); }); [...D.bascules, ...D.choix, ...D.curseurs].forEach(c => { V[c.n] = compile(c.v)(env); });
    D.points.forEach(p => { P[p.n] = [compile(p.x)(env), compile(p.y)(env)]; [V[p.n + 'x'], V[p.n + 'y']] = P[p.n]; }); D.etat.forEach(([n, s]) => { V[n] = compile(s)(env); }); for (const n in C) V[n] = C[n](env);
    const s = rend(x.code, { variables: V, points: P }); assert.ok(s.svg.length + s.etiquettes.length > 0, x.id); assert.deepEqual([...s.ignores], [], x.id);
  }
});

test('une variable dans l’argument d’une commande TeX est remplacée', () => {
  const tx = (code, V = {}) => rend(code, { variables: V }).etiquettes.at(-1).tx;
  assert.equal(tx('\\node at (0,0) {$\\sqrt{\\s}$};', { s: 5 }), '$\\sqrt{5}$');
  assert.equal(tx('\\node at (0,0) {$\\frac{\\a}{\\b}=\\dfrac{\\sqrt{\\a}}{2}$};', { a: 1.5, b: -2 }), '$\\frac{1{,}5}{-2}=\\dfrac{\\sqrt{1{,}5}}{2}$');
  assert.equal(tx('\\newcommand{\\v}[1]{\\vec{#1}}\\node at (0,0) {$\\v{u}+\\overline{\\v{w}}$};'), '$\\vec{u}+\\overline{\\vec{w}}$');
  assert.equal(tx('\\node at (0,0) {$\\overrightarrow{AB}\\cdot\\text{a b}$};', { a: 3 }), '$\\overrightarrow{AB}\\cdot\\text{a b}$');
});

test('export LaTeX : \\num devient une commande de pgf', () => {
  const t = versLatex('\\node at (0,0) {$\\num{2*\\a}$};', { a: 3 });
  assert.doesNotMatch(t, /\\num\b/);
  assert.match(t, /\\pgfmathparse\{2\*\\a\}\\pgfmathprintnumber/);
});
