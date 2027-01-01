// Le moteur Manim tel que le navigateur le reçoit : module compilé, passerelle, scènes d'exemple.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { chargerManim, ouvrirManim } from '../engines/tikz/src/manim/moteur.js';
import { monterReglages } from '../engines/tikz/src/manim/lecteur.js';

const racine = new URL('../', import.meta.url);
const octets = await readFile(new URL('engines/manim_engine.wasm', racine));
await chargerManim(octets);
const dossier = new URL('engines/tikz/scenes/', racine);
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

test('le signe « ° » est un vrai degré, et une grille prend la teinte que la scène lui donne', async () => {
  // Le rond comparé au zéro qui le précède.
  const film = await ouvrirManim(scene('t = Text("0°", font_size=96)\nself.add(t)\nself.wait(1)'));
  const boites = [...film.svg(0, 1280).matchAll(/ d="([^"]+)"/g)].map(([, d]) => {
    const n = d.match(/-?\d+(?:\.\d+)?/g).map(Number), x = n.filter((_, i) => i % 2 === 0), y = n.filter((_, i) => i % 2);
    return { l: Math.max(...x) - Math.min(...x), haut: Math.min(...y) };
  });
  film.ferme();
  const [zero, degre] = boites.slice(-2);
  assert.ok(degre.l > 0.55 * zero.l && degre.l < 0.95 * zero.l, `rond de ${degre.l} pour un zéro de ${zero.l}`);
  assert.ok(Math.abs(degre.haut - zero.haut) < 0.25 * zero.l, 'le rond arrive en haut du chiffre');

  const teintes = async (style) => {
    const f = await ouvrirManim(scene(`self.add(NumberPlane(x_range=[-2, 2], y_range=[-2, 2]${style}))\nself.wait(1)`)), s = f.svg(0, 1280);
    f.ferme();
    return new Set([...s.matchAll(/stroke-opacity="([\d.]+)"/g)].map((m) => +m[1]));
  };
  assert.ok((await teintes('')).has(0.32), 'sans réglage, la grille claire des fiches');
  const donnee = await teintes(', background_line_style={"stroke_color": GREY_D, "stroke_width": 2}');
  assert.ok(!donnee.has(0.32) && !donnee.has(0.13) && donnee.has(0.5), `opacités ${[...donnee]}`);
});

test('une partie colorée par \\textcolor garde sa teinte quand la formule a la sienne', async () => {
  for (const [f, teintes] of [[String.raw`MathTex(r"2+\textcolor{#C9B6FF}{\sqrt{-1}}", color="#FFF6E2")`, ['#fff6e2', '#c9b6ff']], [String.raw`Title(r"$x+\textcolor{#C9B6FF}{y}$", color="#FFF6E2")`, ['#fff6e2', '#c9b6ff']]]) {
    const film = await ouvrirManim(scene(`self.add(${f})\nself.wait(0.1)`)), svg = film.svg(0.05);
    for (const c of teintes) assert.ok(svg.includes(c), `${f} : ${c}`);
    film.ferme();
  }
});

test('le lecteur reçoit les sons d’une scène et le pas d’un point', async () => {
  const film = await ouvrirManim('#! point M dans -2:2 -1:1 pas 0.5\n' + scene('M = Dot()\nself.play(FadeIn(M), run_time=1)\nself.add_sound("cloche 3")\nself.wait()'));
  assert.deepEqual(film.avis, []);
  assert.deepEqual(film.sons, [{ t: 1, nom: 'cloche 3', force: 1 }]);
  assert.equal(film.reglages[0].pas, 0.5);
  film.ferme();
});

test('une boucle sans fin s’arrête avec sa ligne, et le moteur ouvre la scène suivante', async () => {
  for (const op of ['-5 in l', 'l == m', '"b" * 40 in t', 'dict(zip(l, m))']) {
    await assert.rejects(ouvrirManim(scene(`l, m, t = list(range(9000)), list(range(9000)), "a" * 90000\nwhile True:\n    x = ${op}`)), (e) => /trop de calculs/.test(e.message) && e.ligne >= 5, op);
  }
  (await ouvrirManim(scene('self.add(Dot())\nself.wait()'))).ferme();
});

test('un point se déplace dès que le film est fini, même à un arrondi près, et jamais avant', () => {
  const film = { duree: 31.5, cadre: [8, 8.6], reglages: [{ nom: 'M', genre: 'point', x: 0.5, y: 0.5 }], valeurs: () => [[0.5, 0.5]] };
  const essaie = (temps, joue = false) => {
    const mains = {}, pris = [], toile = { style: {}, addEventListener(n, f) { mains[n] = f; }, setPointerCapture() {}, getBoundingClientRect: () => ({ left: 0, top: 0, width: 390, height: 419 }) };
    const C = monterReglages({ film, toile, temps, joue, change: (k, x, y) => pris.push([x, y]) }, {});
    mains.pointerdown({ clientX: 195, clientY: 209, pointerId: 1, preventDefault() {} }); mains.pointermove({ clientX: 195, clientY: 306 });
    return [pris.length, C.deplace('ArrowDown')];
  };
  assert.deepEqual(essaie(31.5), [1, true]);
  assert.deepEqual(essaie(31.5 - 3.6e-15), [1, true]);
  assert.deepEqual(essaie(31), [0, false]);
  assert.deepEqual(essaie(31.5, true), [0, false]);
});
