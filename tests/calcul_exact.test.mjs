// Le calcul exact sert à l'auteur : l'élève reçoit les réponses, jamais le module.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { relireTikz } from '../scripts/lib/figure.mjs';

const RACINE = path.resolve(import.meta.dirname, '..'), lis = (f) => fs.readFileSync(path.join(RACINE, f));
const FIGURE = '%! vue -3:3 -3:3\n%! exact f(x) = x^3 - 2x\n%! exact R = resous(derive(f(x), x) = 0, x)\n\\draw plot[domain=-1.9:1.9] (\\x,{f(\\x)});\n\\foreach \\r in \\R \\fill (\\r,{f(\\r)}) circle (2pt);';

test('le module livré est celui que Rust a construit, et il reste hors de la coque', () => {
  assert.deepEqual(lis('vendor/mathix-tikz/calcul.wasm'), lis('engines/calcul.wasm'));
  assert.doesNotMatch(lis('sw.js').toString(), /calcul\.wasm/);
  assert.doesNotMatch(lis('public/data/offline-packs.json').toString(), /calcul\.wasm/);
});

test('un contenu doit garder ses réponses, et l’outil les écrit sans toucher au reste', () => {
  assert.match(relireTikz(FIGURE).erreurs[0], /scripts\/exact\.mjs/);
  const dossier = fs.mkdtempSync(path.join(os.tmpdir(), 'mathix-exact-')), f = path.join(dossier, 'fiche.json');
  try {
    const brut = `{\n  "titre": "Essai",\n  "figure": { "code": ${JSON.stringify(FIGURE)} },   "n": 1.50\n}\n`;
    fs.writeFileSync(f, brut);
    const lance = () => execFileSync(process.execPath, [path.join(RACINE, 'scripts/exact.mjs'), f], { encoding: 'utf8' });
    assert.match(lance(), /1 figure calculée/);
    const apres = fs.readFileSync(f, 'utf8'), code = JSON.parse(apres).figure.code;
    assert.ok(code.startsWith(`${FIGURE}\n%= `));
    assert.equal(apres.replace(JSON.stringify(code), JSON.stringify(FIGURE)), brut);
    assert.deepEqual(relireTikz(code).erreurs, []);
    assert.match(relireTikz(code.replace('2x', '5x')).erreurs[0], /scripts\/exact\.mjs/);
    assert.match(lance(), /rien à calculer/);
  } finally { fs.rmSync(dossier, { recursive: true }); }
});
