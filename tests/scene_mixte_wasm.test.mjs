// Exécuter le binaire distribué avec les deux sources originales, sans navigateur.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { ouvrirSceneMixte } from '../engines/tikz/src/index.js';

const wasm = readFileSync(new URL('../vendor/mathix-tikz/scene_mixte.wasm', import.meta.url));
const contrat = JSON.parse(readFileSync(new URL('../doc/contrats/scene-mixte-v1.json', import.meta.url), 'utf8'));
const { verification } = contrat;

async function ouvrir(t, document = contrat) {
  const scene = await ouvrirSceneMixte(document, wasm);
  t.after(() => scene.ferme());
  return scene;
}

test('scène mixte WASM — les deux sources donnent les six poses hors ligne', async t => {
  const reseau = t.mock.method(globalThis, 'fetch', () => assert.fail('Accès réseau imprévu'));
  const scene = await ouvrir(t);
  assert.equal(scene.id, 'sommet');
  assert.equal(scene.duree, 3400);
  assert.deepEqual(scene.construction, {
    nom: 'M', depart: [1, 1], segment: [[0, 1], [4, 1]], origine: [0, 0],
    couleur: 'blue', etiquette: verification.etiquette, ancre: 'above',
  });
  for (const pose of verification.posesSansGeste) {
    const etat = scene.pose(pose.ms);
    assert.deepEqual([...etat.point, 0], pose[scene.id]);
    assert.equal(etat.suspendu, false);
  }
  assert.equal(scene.pose(2000).repos, 1400);
  assert.equal(scene.pose(2500).repos, 900);
  assert.equal(reseau.mock.callCount(), 0);
});

test('scène mixte WASM — le geste suspend la piste, la reprise conserve son échéance', async t => {
  const scene = await ouvrir(t);
  const { ms, glisserVers, positionContrainte } = verification.geste;
  const prise = scene.glisse(ms, glisserVers.slice(0, 2));
  assert.deepEqual([...prise.point, 0], positionContrainte);
  assert.equal(prise.suspendu, true);
  const reprise = scene.reprend(ms);
  assert.deepEqual(reprise.point, prise.point);
  assert.equal(reprise.suspendu, false);
  assert.deepEqual(scene.pose(1500).point, [3.5, 1]);
  assert.deepEqual(scene.pose(2000).point, [3, 1]);
  assert.deepEqual(scene.pose(500).point, [1.5, 1]);
  assert.deepEqual(scene.pose(ms).point, prise.point);
  assert.deepEqual(scene.reinitialise().point, [1, 1]);
  assert.deepEqual(scene.pose(ms).point, [2, 1]);
});

test('scène mixte WASM — variante oblique, deux déplacements et une attente intermédiaire', async t => {
  const variante = structuredClone(contrat);
  delete variante.verification;
  variante.liaisons = [{ id: 'centre', pointTikz: 'construction.A', centreManim: 'mouvement.bille' }];
  variante.sources.find(s => s.langage === 'tikz-dyna').lignes = [
    '%! point A = (1,1) sur segment (0,0) (4,4)',
    '\\draw[teal] (-2,1) -- (A);',
    '\\node[left] at (A) {$A$};',
  ];
  variante.sources.find(s => s.langage === 'manim').lignes = [
    'bille = Dot([1, 1, 0])',
    'self.add(bille)',
    'self.play(bille.animate.move_to([3, 3, 0]), run_time=1.5, rate_func=linear)',
    'self.wait(0.25)',
    'self.play(bille.animate.move_to([1, 1, 0]), run_time=0.5, rate_func=linear)',
  ];
  const scene = await ouvrir(t, variante);
  assert.equal(scene.id, 'centre');
  assert.deepEqual(scene.construction, {
    nom: 'A', depart: [1, 1], segment: [[0, 0], [4, 4]], origine: [-2, 1],
    couleur: 'teal', etiquette: 'A', ancre: 'left',
  });
  assert.equal(scene.duree, 2250);
  assert.deepEqual(scene.pose(750).point, [2, 2]);
  assert.equal(scene.pose(1500).repos, 250);
  assert.deepEqual(scene.pose(2000).point, [2, 2]);
  assert.deepEqual(scene.pose(2250).point, [1, 1]);
  assert.deepEqual(scene.glisse(750, [3, 0]).point, [1.5, 1.5]);
});

test('scène mixte WASM — erreur localisée sur une référence inconnue ou une commande ajoutée', async () => {
  for (const [langage, ligne, texte, source] of [
    ['tikz-dyna', 2, '\\draw[blue] (0,0) -- (N);', 'tikz'],
    ['manim', 4, 'self.wait(1.4); print(1)', 'manim'],
    ['manim', 5, 'import os', 'manim'],
  ]) {
    const invalide = structuredClone(contrat);
    invalide.sources.find(s => s.langage === langage).lignes[ligne - 1] = texte;
    await assert.rejects(ouvrirSceneMixte(invalide, wasm), { source, ligne });
  }
});

test('scène mixte WASM — une liaison invalide ou deux départs distincts empêchent l’ouverture', async () => {
  const liaison = structuredClone(contrat);
  liaison.liaisons[0].centreManim = 'mouvement.q';
  await assert.rejects(ouvrirSceneMixte(liaison, wasm), Error);
  const depart = structuredClone(contrat);
  depart.sources.find(s => s.langage === 'manim').lignes[0] = 'p = Dot([2, 1, 0])';
  await assert.rejects(ouvrirSceneMixte(depart, wasm), Error);
});

test('scène mixte WASM — deux scènes isolées, une poignée fermée reste inutilisable', async t => {
  const autre = await ouvrir(t);
  const premiere = await ouvrirSceneMixte(contrat, wasm);
  try {
    premiere.glisse(1000, [5, 2]);
    assert.deepEqual(autre.pose(1000).point, [2, 1]);
    assert.equal(autre.pose(1000).suspendu, false);
  } finally {
    premiere.ferme();
  }
  const nouvelle = await ouvrir(t);
  assert.throws(() => premiere.pose(1000));
  assert.deepEqual(nouvelle.pose(1000).point, [2, 1]);
  assert.deepEqual(autre.pose(1500).point, [2.5, 1]);
});
