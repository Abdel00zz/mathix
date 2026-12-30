import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { chargerManim, ouvrirManim } from '../engines/tikz/src/manim/moteur.js';

const moteurs = new URL('../engines/', import.meta.url);
await chargerManim(await readFile(new URL('manim_engine.wasm', moteurs)));

// À 100 px par unité, examiner les tracés envoyés au canevas avant la découpe de la loupe.
function image(film, t) {
  const [largeur, hauteur] = film.cadre.map(x => x * 100);
  const f = film.image(t, largeur);
  const formes = [], regles = [], mesure = [];
  let carre;
  for (let i = 0; i < f.length && f[i] >= 0; i += 11 + f[i + 10]) {
    const p = f.subarray(i + 11, i + 11 + f[i + 10]);
    if (f[i] > 0 && f[i + 8] > 0 && p[3] === 3) formes.push(p);
    if (p.length === 6 && p[2] === p[5] && Math.abs(p[4] - p[1]) > 400) regles.push(p[2]);
    if (p.length === 16 && p[3] === 2 && Math.hypot(p[4] - p[1], p[5] - p[2]) > 399) carre = p;
    if (p[1] > largeur / 2 && p[2] > hauteur / 2 + 210) mesure.push(p);
  }
  return { formes, regles, carre, mesure };
}

// Projection d’une suite de cubiques. Inclure les racines intérieures de B′(t)/3 = at² + 2bt + c.
function projection(p, axe) {
  let x = p[1 + axe], min = x, max = x;
  for (let i = 3; i < p.length - 1; i += 7) {
    assert.equal(p[i], 3);
    const u = p[i + 1 + axe], v = p[i + 3 + axe], y = p[i + 5 + axe];
    const c = u - x, b = v - u - c, a = y - v - (v - u) - b;
    const d = b * b - a * c;
    const racines = d <= 0 ? [] : a === 0 ? [-c / (2 * b)] : [(-b - Math.sqrt(d)) / a, (-b + Math.sqrt(d)) / a];
    for (const t of racines) {
      if (t > 0 && t < 1) {
        const z = x + t * (3 * c + t * (3 * b + t * a));
        min = Math.min(min, z);
        max = Math.max(max, z);
      }
    }
    min = Math.min(min, y);
    max = Math.max(max, y);
    x = y;
  }
  return [min, max];
}

async function verifier(nom, controle) {
  const source = await readFile(new URL(`tikz/scenes/${nom}.py`, moteurs), 'utf8');
  const film = await ouvrirManim(source);
  try {
    assert.deepEqual(film.avis, []);
    if (nom === 'largeur') {
      const [angle] = film.reglages;
      assert.equal(angle.lecture, true);
      assert.deepEqual([angle.min, angle.max, angle.pas], [0, 360, 0.1]);
    }
    const abscisses = [];
    for (let i = 0; i < 720; i++) {
      const t = film.duree * i / 720;
      const vue = image(film, t);
      const proche = (x, y, marge = 0.001) =>
        assert.ok(Math.abs(x - y) < marge, `${nom} à ${t} s — ${x} px, attendu ${y} px`);
      controle(vue, proche, i * Math.PI / 360);
      abscisses.push(vue.formes.at(-1)[1]);
    }
    assert.ok(Math.max(...abscisses) - Math.min(...abscisses) > 100, 'le triangle doit tourner');
  } finally {
    film.ferme();
  }
}

test('Largeur — un tour par demi-degrés, deux paires d’appuis et une mesure constante', async () => {
  let reference;
  await verifier('largeur', ({ formes, regles, mesure }, proche, angle) => {
    assert.equal(formes.length, 2);
    assert.equal(regles.length, 4);
    const [haut, bas] = projection(formes[0], 1);
    const [a, b] = projection(formes[1], 1);
    [haut, bas, a, b].forEach((y, i) => proche(y, regles[i]));
    // L’approximation de l’ellipse par huit cubiques introduit jusqu’à 0,0017 px sur le diamètre.
    proche(bas - haut, 2 * Math.hypot(200 * Math.sin(angle), 125 * Math.cos(angle)), 0.002);
    proche(b - a, 400);
    assert.ok(mesure.length > 0);
    reference ??= mesure.map(p => p.slice()); // Le WASM réutilise son tampon d’image.
    assert.deepEqual(mesure, reference, 'les chiffres de get_height() restent fixes');
  });
});

test('Reuleaux dans le carré — les quatre côtés restent tangents pendant les trois séquences', async () => {
  await verifier('reuleaux-carre', ({ formes, carre }, proche) => {
    assert.equal(formes.length, 1);
    assert.ok(carre);
    for (const axe of [0, 1]) {
      const coins = [1, 4, 7, 10].map(i => carre[i + axe]);
      const [a, b] = projection(formes[0], axe);
      proche(a, Math.min(...coins));
      proche(b, Math.max(...coins));
      proche(b - a, 400);
    }
  });
});

test('le moteur compose en LaTeX chaque phrase dite sous les figures', async () => {
  const { scene } = await import('../engines/tikz/exposes/largeur/parole.js');
  let dites = 0;
  for (const nom of ['largeur', 'reuleaux-construction', 'reuleaux-carre', 'barbier']) {
    const film = await ouvrirManim(await readFile(new URL(`../engines/tikz/scenes/${nom}.py`, import.meta.url), 'utf8'));
    const phrases = film.etapes.map((e) => e.texte);
    film.ferme();
    for (const phrase of phrases) {
      assert.doesNotMatch(phrase.replace(/\$[^$]+\$/g, ''), /[\d°π=]/, `nombre ou formule hors de $…$ : ${phrase}`);
      const bande = await ouvrirManim(scene('Une étape', phrase));
      assert.deepEqual(bande.avis ?? [], []);
      assert.doesNotMatch(bande.svg(0, 1920), /NaN/);
      bande.ferme();
      dites++;
    }
  }
  assert.equal(dites, 14);
});
