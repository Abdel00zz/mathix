// Le moteur Manim tel que le navigateur le reçoit : module compilé, passerelle, scènes d'exemple.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { chargerManim, ouvrirManim } from '../engines/tikz/src/manim/moteur.js';

const racine = new URL('../', import.meta.url);
const octets = await readFile(new URL('engines/manim_engine.wasm', racine));
await chargerManim(octets);
const dossier = new URL('engines/rust/manim_engine/scenes/', racine);
const scenes = await Promise.all((await readdir(dossier)).filter((n) => n.endsWith('.py')).map(async (n) => [n, await readFile(new URL(n, dossier), 'utf8')]));
const scene = (corps) => `from manim import *\nclass Essai(Scene):\n    def construct(self):\n${corps.split('\n').map((l) => `        ${l}`).join('\n')}\n`;

test('le module servi est celui que l’on a construit', async () => {
  assert.deepEqual(await readFile(new URL('vendor/mathix-tikz/manim_engine.wasm', racine)), octets);
  assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(octets)), [], 'aucune dépendance au navigateur');
});

test('les scènes d’exemple se jouent, et le temps se remonte sans écart', async () => {
  assert.ok(scenes.length >= 5);
  for (const [nom, source] of scenes) {
    const film = await ouvrirManim(source);
    assert.deepEqual(film.avis, [], `${nom} : aucun avis`);
    assert.ok(film.duree > 5, nom);
    const instants = [0.1, 0.35, 0.6, 0.85, 1].map((x) => x * film.duree);
    const aller = instants.map((t) => film.image(t, 780).slice());
    for (const k of [4, 0, 3, 1, 2]) assert.deepEqual(film.image(instants[k], 780), aller[k], `${nom} à ${instants[k]} s`);
    for (const f of aller) {
      assert.ok(f.every(Number.isFinite), `${nom} : une coordonnée n’est pas un nombre`);
      // Chaque tracé annonce sa taille : la suite se lit jusqu’au bout, sans reste.
      let i = 0;
      while (i < f.length) i += 11 + f[i + 10];
      assert.equal(i, f.length, nom);
    }
    film.ferme();
    assert.throws(() => film.image(0, 780), /fermée/);
  }
});

test('une faute dit sa ligne, en français, et propose le bon nom', async () => {
  await assert.rejects(ouvrirManim(scene('c = Cirle()\nself.play(Create(c))')), (e) => e.ligne === 4 && /Circle/.test(e.message));
  await assert.rejects(ouvrirManim(scene('self.play(Create(Circle())')), (e) => e.ligne >= 4 && e.message.length > 10);
  await assert.rejects(ouvrirManim(scene('while True:\n    pass')), (e) => e.ligne >= 4);
  await assert.rejects(ouvrirManim(scene('import os\nos.remove("x")')), (e) => e.ligne >= 4);
});

test('deux scènes ouvertes ensemble ne se mélangent pas', async () => {
  const [a, b] = await Promise.all([ouvrirManim(scene('self.add(Square())\nself.wait(1)')), ouvrirManim(scene('self.add(Circle(), Dot())\nself.wait(1)'))]);
  const avant = a.image(0.5, 400).slice();
  b.image(0.5, 400);
  assert.deepEqual(a.image(0.5, 400), avant);
  assert.notDeepEqual(b.image(0.5, 400), avant);
  b.ferme();
  assert.deepEqual(a.image(0.5, 400), avant);
});

test('l’image suit la largeur demandée et s’exporte en SVG', async () => {
  const film = await ouvrirManim(scene('self.add(Square(side_length=2, color=BLUE, fill_opacity=0.5))\nself.wait(1)'));
  const [p, g] = [film.image(0, 400).slice(), film.image(0, 800).slice()];
  assert.equal(p.length, g.length);
  assert.ok(Math.abs(g[12] / p[12] - 2) < 1e-4);
  assert.match(film.svg(0), /^<svg[^>]+viewBox="0 0 1280 720"[\s\S]+<path[\s\S]+<\/svg>$/);
});

test('les opérations entre formes et les graphes répondent', async () => {
  const film = await ouvrirManim(scene('a, b = Circle(), Square().shift(RIGHT)\ng = Graph([1, 2, 3], [(1, 2), (2, 3)], labels=True)\nself.play(Create(Intersection(a, b, color=GREEN, fill_opacity=0.5)))\nself.play(g[1].animate.shift(UP))\nself.play(g.animate.change_layout("circular"))'));
  assert.ok(film.image(film.duree, 780).length > 100);
});
