// Référence géométrique 3.7. La version qui lit le fragment Manim du
// contrat dans le cœur Rust est testée par scene_mixte_wasm.test.mjs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { chronologie, directives, Interprete, palette, scenario } from '../engines/tikz/src/index.js';
import { contraint } from '../engines/tikz/src/figure/contraintes.js';

const fichier = new URL('../doc/contrats/scene-mixte-v1.json', import.meta.url);
const { sources, verification } = JSON.parse(readFileSync(fichier, 'utf8'));
const tikz = sources.find(source => source.langage === 'tikz-dyna').lignes.join('\n');
const [point] = directives(tikz).points;
const depart = [Number(point.x), Number(point.y)];
const film = chronologie(scenario('M=(3,1) 2s ~lineaire | 1.4s'), { M: depart });

function reference() {
  const figure = { P: { M: { p: [...depart], d: point } }, V: {}, env: { lire: () => undefined } };
  const moteur = new Interprete({ palette: palette('clair'), mesure: () => ({ w: 10, h: 14 }) });
  const k = 40;
  return (position, attendu) => {
    contraint(figure, 'M', position, true);
    const [x, y] = figure.P.M.p;
    assert.deepEqual([x, y, 0], attendu);
    const image = moteur.rend(tikz, { k, points: { M: figure.P.M.p }, variables: { ...figure.V } });
    assert.deepEqual(image.ignores, []);
    assert.equal(image.svg[0].a.d, `M0 0L${k * x} ${-k * y}`);
    assert.equal(image.etiquettes.length, 1);
    const [lettre] = image.etiquettes;
    assert.equal(lettre.tx, '$' + verification.etiquette + '$');
    assert.ok(Math.abs(lettre.x - k * x) < verification.toleranceAncrePxCss);
    assert.ok(lettre.y < -k * y, 'La lettre doit rester au-dessus de M');
  };
}

test('référence TikZ 3.7 — mouvement linéaire, repos et retour arrière', () => {
  const verifier = reference();
  assert.equal(film.duree, 3400);
  assert.equal(film.repos(2000), 1400);
  for (const { ms, sommet } of verification.posesSansGeste) verifier(film.a(ms).M, sommet);
});

test('référence TikZ 3.7 — un glissement hors du segment atteint son extrémité', () => {
  const verifier = reference();
  const { ms, glisserVers, positionContrainte } = verification.geste;
  verifier(film.a(ms).M, verification.posesSansGeste.find(pose => pose.ms === ms).sommet);
  verifier(glisserVers.slice(0, 2), positionContrainte);
});
