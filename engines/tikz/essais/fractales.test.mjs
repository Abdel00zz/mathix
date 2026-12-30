/* Les fractales du cœur Rust, et ce qu'une leçon demande au moteur : lecture, main, habillage, écriture des nombres. */
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import * as MT from '../src/index.js';
import { brancherCoeur, fractaleRust, imageRust } from '../src/coeur.js';
import { directives } from '../src/directives.js';
import { regle } from '../src/fractales.js';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { range } from '../src/tuiles.js';

const { instance } = await WebAssembly.instantiate(fs.readFileSync(new URL('../../figure_engine.wasm', import.meta.url)), {});
assert.ok(brancherCoeur(instance.exports), 'le cœur construit a la bonne version');
const it = () => new Interprete({ palette: palette('clair'), mesure: (t) => ({ w: t.length * 7, h: 14 }) });
const rend = (code, variables = {}) => it().rend(code, { k: 50, variables, points: {} });
const ecrit = (t, env = {}) => { const i = it(); i.rend('\\draw (0,0) -- (1,1);', { k: 50, variables: env, points: {} }); return i.texte(t, { ...i.env, ...env, lire: (n) => env[n] }); };
const compte = (o, v) => o.reduce((n, x) => n + (x === v), 0);

test('Pascal modulo 2 : 3 puissance k nombres impairs sur 2 puissance k lignes', () => {
  for (const [lignes, attendu] of [[8, 27], [16, 81], [32, 243]]) {
    // Deux colonnes de pixels par case : une ligne sur deux est décalée d'une demi-case.
    const o = imageRust([3, 2 * lignes, lignes, lignes, 2]);
    assert.equal(compte(o, 2) / 2, attendu, `${lignes} lignes`);
  }
});

test('l’automate 90 redonne Sierpinski, la règle 30 suit Wolfram', () => {
  const lignes = 16, w = 2 * lignes + 1, rang = (o, j) => [...o.slice(j * w, (j + 1) * w)].map((v) => (v === 1 ? 1 : 0));
  const o = imageRust([4, w, lignes, lignes, 90]);
  assert.equal(compte(o, 1), 81);
  const t = imageRust([4, w, lignes, lignes, 30]);
  assert.deepEqual([0, 1, 2, 3, 4, 5].map((j) => rang(t, j).reduce((a, b) => a + b)), [1, 3, 3, 6, 4, 9]);
});

test('Mandelbrot et Julia : 0 et −1 restent, 1 s’échappe ; Julia de 0 est le disque', () => {
  const point = (x, y) => imageRust([1, 1, 1, x, y, 1e-9, 400])[0];
  for (const [x, y] of [[0, 0], [-1, 0], [-0.12, 0.74], [-1.9999, 0]]) assert.equal(point(x, y), 255, `${x} ; ${y}`);
  for (const [x, y] of [[1, 0], [0.3, 0], [0.5, 0.6], [-2.1, 0]]) assert.notEqual(point(x, y), 255, `${x} ; ${y}`);
  const n = 200, o = imageRust([2, n, n, 0, 0, 3, 200, 0, 0]), aire = (compte(o, 255) * 9) / (n * n);
  assert.ok(Math.abs(aire - Math.PI) < 0.03, `aire ${aire}`);
});

test('Koch, Sierpinski, tapis, arbre : le compte de chaque passage', () => {
  const paires = (r) => r.length / 2;
  for (const n of [0, 1, 2, 3, 4]) {
    assert.equal(paires(fractaleRust([1, n, 0])) - 1, 4 ** n);
    assert.equal(fractaleRust([2, n])[0], 3 ** n);
    assert.equal(fractaleRust([6, n])[0], 8 ** n);
  }
  const r = fractaleRust([3, 5, -0.4, 1.6, 0.4, 1.6, 0, 1]), derniers = r.filter((_, i) => i % 5 === 4).reduce((n, k) => n + (k === 5), 0);
  assert.equal(derniers, 32);
});

test('l’aire du flocon tend vers 8/5 et son bord grandit de 4/3', () => {
  const flocon = (n) => { const r = fractaleRust([1, n, 1]); let a = 0, l = 0; for (let i = 0; i + 3 < r.length; i += 2) { a += r[i] * r[i + 3] - r[i + 2] * r[i + 1]; l += Math.hypot(r[i + 2] - r[i], r[i + 3] - r[i + 1]); } return { a: Math.abs(a) / 2, l }; };
  const z = flocon(0), s = flocon(6);
  assert.ok(Math.abs(s.a / z.a - (1 + 0.6 * (1 - (4 / 9) ** 6))) < 1e-9);
  assert.ok(Math.abs(s.l / z.l - (4 / 3) ** 6) < 1e-9);
});

test('la côte de la leçon : les mesures écrites dans le texte sont celles du moteur', () => {
  const r = fractaleRust([4, 9, 0.3, 5]), L = []; for (let i = 0; i < r.length; i += 2) L.push([r[i], r[i + 1]]);
  assert.deepEqual([0.8, 0.4, 0.2, 0.1, 0.05].map((d) => regle(L, d).length - 1), [4, 9, 20, 42, 93]);
  assert.deepEqual([4, 8, 16, 32, 64].map((n) => fractaleRust([5, 9, 0.3, 5, n]).length / 2), [11, 22, 47, 96, 211]);
});

test('un relief part de (0,0), finit en (1,0), et garde sa forme quand un passage s’ajoute', () => {
  const a = fractaleRust([7, 4, 0.3, 3]), b = fractaleRust([7, 5, 0.3, 3]);
  assert.deepEqual([a.length, b.length], [34, 66]);
  assert.deepEqual([a[0], a[1], a.at(-2), a.at(-1)], [0, 0, 1, 0]);
  for (let i = 0; i < 17; i++) assert.ok(Math.abs(a[2 * i + 1] - b[4 * i + 1]) < 1e-12);
});

test('\\fractale refuse un nom inconnu et un ordre trop grand', () => {
  assert.throws(() => rend('\\fractale{dragon}'), /inconnue/);
  assert.throws(() => rend('\\fractale[ordre=30]{koch}'), /ordre de 0 à 7/);
  assert.equal(rend('\\fractale[dans={-1:1,-1:1}]{mandelbrot}').images.length, 1);
});

test('\\ifdim compare deux variables suivies d’une unité', () => {
  const large = (a, b) => rend('\\def\\a{' + a + '}\\def\\b{' + b + '}\\ifdim\\a pt>\\b pt \\draw (0,0) -- (1,0);\\else \\draw (0,0) -- (3,0);\\fi').boite;
  const [oui, non] = [large(5, 3), large(3, 5)];
  assert.ok(non[2] - oui[2] > 99, JSON.stringify([oui, non]));
});

test('les nombres s’écrivent comme au tableau', () => {
  assert.equal(ecrit('\\num[precision=0,1000 sep={\\,}]{25118}'), '25\\,118');
  assert.equal(ecrit('\\num[1000 sep={\\,}]{1234.5}'), '1234{,}5');
  assert.equal(ecrit('\\num{25118}'), '25118');
  assert.equal(ecrit('\\cplx{3}{-1}'), '3-i');
  assert.equal(ecrit('\\cplx{0}{2}'), '2i');
  assert.equal(ecrit('\\cplx{0}{0}'), '0');
  assert.equal(ecrit('\\vaut{0.5}'), '=0{,}5');
  assert.equal(ecrit('\\vaut{1/3}'), '\\approx 0{,}33');
  assert.equal(ecrit('\\enpi{135}'), '\\dfrac{3\\pi}{4}');
  assert.equal(ecrit('\\enpi[petit,vaut]{-60}'), '=-\\frac{\\pi}{3}');
});

test('« lecture », « montre » et la couleur d’un point se lisent dans le code', () => {
  const D = directives('%! curseur n = 1 [0:4] {Passages} lecture 6\n%! point A = (0,0) dans -1:1 -1:1 couleur orange\n%! montre (0,0) -- (1,1)');
  assert.equal(D.curseurs[0].lecture, 6);
  assert.equal(D.points[0].couleur, 'orange');
  assert.ok(D.montre);
});

test('deux prises peuvent rejoindre la même cible quand il y a plus de prises que de cibles', () => {
  assert.deepEqual(range({ A: 1 }, 'B', 1, { relie: true, partage: true }), { A: 1, B: 1 });
  assert.deepEqual(range({ A: 1 }, 'B', 1, { relie: true, partage: false }), { A: 0, B: 1 });
  assert.deepEqual(range({ A: 1, B: 2 }, 'B', 1), { A: 2, B: 1 });
});
