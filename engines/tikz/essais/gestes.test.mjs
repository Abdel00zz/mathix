// Toucher, poser, vérifier : ce que lit le moteur, et la règle « une tuile par case ». Les gestes eux-mêmes se font au navigateur.
import test from 'node:test';
import assert from 'node:assert/strict';
import { directives } from '../src/directives.js';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { versLatex } from '../src/latex.js';
import { caseSous, complete, declaration, lisTableau, ordonneRangs, range, tableau } from '../src/tuiles.js';

const it = () => new Interprete({ palette: palette('clair'), mesure: (t) => ({ w: t.length * 7, h: 14 }) });
const rend = (code, variables = {}, points = {}) => it().rend(code, { k: 50, variables, points });
const TUILES = '%! case K = (0,0) 1.4x1\n%! case L = (2,0)\n%! case M = (4,0)\n%! tuile A = (0,2) {$x$}\n%! tuile B = (1,2) {$2$} vaut 7\n%! tuile C = (2,2) {c}';

test('une ligne « touche » décrit un objet, plusieurs objets ou un choix', () => {
  const lit = (l) => directives(l).touches[0];
  assert.deepEqual(lit('%! touche a = 1 {Voyant}'), { n: 'a', v: ['1'], sur: 2, fois: 0, noms: ['Voyant'] });
  assert.deepEqual(lit('%! touche p = 0 fois 8 sur 3 {Part}'), { n: 'p', v: ['0'], sur: 3, fois: 8, noms: ['Part'] });
  assert.equal(lit('%! touche p = 1,0,0 {u, v, w}').fois, 3);
  assert.deepEqual(lit('%! touche m = 0 {carte A, carte B}').noms, ['carte A', 'carte B']);
});

test('une ligne mal écrite dit ce qu’elle attend', () => {
  for (const [code, faute] of [
    ['%! touche a = 0 sur 1', /au moins 2/], ['%! touche p = 1,0 fois 3', /2 valeurs écrites pour 3/],
    ['%! tuile A = (0,0) {x}', /case/], ['%! case K = (0,0)\n%! tuile A = (0,1)', /accolades/], ['%! case K = 3', /K = \(0,0\)/],
    ['%! verifie {Vérifier}', /mission/], ['%! conseil {Relisez.}', /verifie/], ['%! curseur a = 1 [0:2] {a}\n%! touche a = 0 {b}', /a/],
  ]) assert.throws(() => directives(code), faute, code);
  const D = directives('%! touche a = 0\n%! touche p = 0 fois 3');
  assert.throws(() => declaration(D, { genre: 'touche', n: 'z', i: null, ligne: 4 }), (e) => e.ligne === 4 && /touche z/.test(e.message));
  assert.throws(() => declaration(D, { genre: 'touche', n: 'p', i: 3 }), /de 0 à 2/);
  assert.throws(() => declaration(D, { genre: 'tuile', n: 'A', i: null }), /tuile A/);
});

test('l’objet touché est relevé avec sa forme, dans une boucle, un nœud ou un scope découpé', () => {
  const s = rend('\\foreach \\i in {0,1} { \\fill[touche={p:\\i}] (\\i,0) circle (.3); }\n\\node[touche=a] at (3,0) {A};\n\\begin{scope}[touche=b] \\clip (5,0) circle (1); \\fill (6,0) circle (1); \\end{scope}');
  assert.deepEqual(s.prises.map((q) => [q.n, q.i]).sort(), [['a', null], ['b', null], ['p', 0], ['p', 1]]);
  assert.ok(s.prises.find((q) => q.n === 'b').g.length > 0);
  assert.deepEqual(s.ignores, []);
  assert.equal(rend('\\fill[touche=a,opacity=0] (0,0) circle (1);').prises.length, 0, 'un objet invisible ne se touche pas');
  assert.deepEqual(rend('\\fill (0,0) circle (1);').prises, []);
});

test('un tableau d’états se lit dans le dessin et s’exporte en LaTeX', () => {
  const code = '%! touche p = 0,1 {Part}\n\\foreach \\i in {0,1} { \\ifnum\\p[\\i]=1 \\fill (\\i,0) circle (.3); \\else \\draw (\\i,0) circle (.3); \\fi }';
  const s = rend(code, { p: tableau([0, 1]) });
  assert.deepEqual(s.fautes || [], []);
  assert.deepEqual(lisTableau(tableau([0, 2, 1])), [0, 2, 1]);
  assert.match(versLatex(code, { p: '{0,1}' }, {}), /\\def\\p\{\{0,1\}\}/);
  assert.match(versLatex('\\fill[touche=a] (0,0) circle (1);', { a: 1 }, {}), /\\tikzset\{touche\/\.style=\{\}\}/, 'LaTeX ignore le geste');
});

test('cases et tuiles se dessinent seules, sauf celles que l’auteur dessine', () => {
  const plein = complete(TUILES, directives(TUILES));
  assert.equal((plein.match(/\\node\[draw/g) || []).length, 3);
  assert.equal((plein.match(/\\node\[tuile=/g) || []).length, 3);
  const sien = `${TUILES}\n\\begin{tikzpicture}\n\\node[tuile=A,draw] at (A) {moi};\n% tuile=B\n\\end{tikzpicture}`, c = complete(sien, directives(sien));
  assert.equal((c.match(/\\node\[tuile=A/g) || []).length, 1);
  assert.match(c, /\\node\[tuile=B/);
  assert.ok(c.indexOf('\\node[tuile=C') < c.indexOf('\\end{tikzpicture}'));
  const nue = TUILES.replace('(2,0)', '(2,0) nue');
  assert.equal((complete(nue, directives(nue)).match(/\\node\[draw/g) || []).length, 2);
  const sans = '\\draw (0,0) -- (1,1);';
  assert.equal(complete(sans, directives(sans)), sans, 'une figure sans case reste telle quelle');
});

test('une case ne garde qu’une tuile', () => {
  assert.deepEqual(range({ A: 1, B: 2 }, 'A', 2), { A: 2, B: 1 }, 'échange');
  assert.deepEqual(range({ A: 0, B: 2 }, 'A', 2), { A: 2, B: 0 }, 'l’occupante revient en réserve');
  assert.deepEqual(range({ A: 1, B: 0 }, 'A', 0), { A: 0, B: 0 });
  const D = directives(TUILES);
  assert.deepEqual(ordonneRangs(D, { A: 1, B: 1, C: 9 }, { A: 1, B: 0, C: 0 }), { A: 0, B: 1, C: 0 }, 'la dernière arrivée garde la place');
});

test('une tuile lâchée va dans la case la plus proche, ou nulle part', () => {
  const cases = [{ p: [0, 0], w: 1.4, h: 1 }, { p: [2, 0], w: 1.4, h: 1 }], t = { w: 1.2, h: 0.8 };
  assert.deepEqual([[0.1, 0.2], [1.2, 0], [0.9, 0], [1, 1.5], [5, 0]].map((p) => caseSous(cases, t, p)), [1, 2, 1, 0, 0]);
});
