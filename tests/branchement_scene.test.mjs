// Brancher le moteur de scènes dans un autre projet : une image sans navigateur, des fautes situées, plusieurs scènes à la fois,
// et aucun code, même abîmé, qui bloque la page ou abîme la scène suivante.
import test from 'node:test';
import assert from 'node:assert/strict';
import { MathixScene, aligne, renderSVG } from '../engines/tikz/src/manim/balise.js';

MathixScene.wasm = new URL('../engines/manim_engine.wasm', import.meta.url);
const scene = (corps, suite = '') => `from manim import *\nclass S(Scene):\n    def construct(self):\n${corps.split('\n').map(l => '        ' + l).join('\n')}\n${suite}`;
const CERCLE = scene('c = Circle(color=BLUE)\nself.play(Create(c), run_time=2)\nself.play(c.animate.shift(RIGHT), run_time=1)\nself.wait()');
const CARRE = scene('s = Square(color=RED, fill_opacity=1)\nself.add(s)\nself.play(Rotate(s, PI/4))');
const faute = async code => { try { await renderSVG(code); } catch (e) { return e; } return null; };

test('une scène devient une image sans navigateur, la même à chaque fois', async () => {
  const a = await renderSVG(CERCLE, { time: 1.5 }), b = await renderSVG(CARRE), c = await renderSVG(CERCLE, { time: 1.5 });
  for (const s of [a, b]) { assert.match(s, /^<svg[\s>]/); assert.match(s, /<\/svg>\s*$/); assert.doesNotMatch(s, /NaN|Infinity|undefined/); }
  assert.equal(a, c); assert.notEqual(a, b);
  assert.notEqual(await renderSVG(CARRE, { theme: 'dark' }), b);
});
test('les options gardent leur sens hors de leur domaine : avant le début, après la fin, toutes les tailles', async () => {
  assert.equal(await renderSVG(CERCLE, { time: 1e9 }), await renderSVG(CERCLE));
  assert.equal(await renderSVG(CERCLE, { time: -5 }), await renderSVG(CERCLE, { time: 0 }));
  for (const width of [64, 320, 1280, 7680]) assert.match(await renderSVG(CERCLE, { width }), /^<svg[\s>]/, `${width}`);
});
test('vingt demandes lancées ensemble rendent chacune sa scène', async () => {
  const seul = await Promise.all([renderSVG(CERCLE, { time: 1 }), renderSVG(CARRE)]);
  const tout = await Promise.all(Array.from({ length: 20 }, (_, i) => i % 2 ? renderSVG(CARRE) : renderSVG(CERCLE, { time: 1 })));
  tout.forEach((s, i) => assert.equal(s, seul[i % 2], `demande ${i}`));
});
test('une faute dit sa ligne et n’abîme pas la scène suivante', async () => {
  const avant = await renderSVG(CARRE);
  for (const [corps, ligne] of [['c = Circle(', 4], ['x = 1\nself.play(Create(inconnu))', 5], ['x = 1/0', 4], ['self.add(Circle())\nself.play(3)', 5]]) {
    const e = await faute(scene(corps)); assert.ok(e, corps); assert.ok(Math.abs(e.ligne - ligne) <= 1, `${corps} : ligne ${e.ligne} au lieu de ${ligne}`); assert.ok(e.message.length > 5 && !/unreachable|RuntimeError/.test(e.message), e.message);
    assert.equal(await renderSVG(CARRE), avant);
  }
});
test('un code abîmé, vide ou sans fin s’arrête avec un message, et le moteur repart', async () => {
  const avant = await renderSVG(CARRE);
  const abimes = ['', '   \n\n', 'bonjour', 'class', '\u0000\u0001', '('.repeat(5000), `${'['.repeat(300)}${']'.repeat(300)}`, scene('while True: pass'), scene('L = [0]\nfor x in L: L.append(x)'), scene('def f(n): return f(n + 1)\nf(0)'), scene("s = 'a' * 10**12"), scene('self.play(Create(Circle(radius=float("nan"))))'), scene('self.wait(1e12)'), '🙂'.repeat(1000)];
  for (const code of abimes) { const t = performance.now(), e = await faute(code); assert.ok(!e || !/unreachable|memory access|RuntimeError/.test(`${e.name} ${e.message}`), `${JSON.stringify(code.slice(0, 60))} : ${e?.message}`); assert.ok(performance.now() - t < 8000, `${JSON.stringify(code.slice(0, 60))} : ${Math.round(performance.now() - t)} ms`); assert.equal(await renderSVG(CARRE), avant); }
});
test('une boucle sans fin et un appel sans fin disent ce qui ne va pas, et où', async () => {
  for (const corps of ['while True: pass', 'def f(n): return f(n + 1)\nf(0)', 'L = [0]\nfor x in L: L.append(x)']) { const e = await faute(scene(corps)); assert.ok(e, corps); assert.ok(e.ligne >= 4, `${corps} : ligne ${e.ligne}`); assert.ok(e.message.length > 10, e.message); }
});
test('chaque scène coupée n’importe où est lue ou refusée, jamais bloquante', async () => {
  let g = 7; const tire = n => (g = (g * 48271) % 2147483647) % n;
  for (let i = 0; i < 60; i++) { const c = [CERCLE, CARRE][i % 2], a = tire(c.length), b = a + tire(40), e = await faute(c.slice(0, a) + c.slice(b)); assert.ok(!e || !/unreachable|memory access|RuntimeError/.test(`${e.name} ${e.message}`), `${a}-${b} : ${e?.message}`); }
});
test('le code suit la marge de la page qui l’entoure', () => {
  assert.deepEqual(aligne('\n\n    a\n      b\n\n    c\n  '), ['a\n  b\n\nc', 2]);
  assert.deepEqual(aligne('\r\n\ta\r\n\t\tb'), ['a\n\tb', 1]);
  for (const vide of ['', ' \n \n', '\t']) assert.equal(aligne(vide)[0], '');
});
