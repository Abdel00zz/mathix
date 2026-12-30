// Activités de 2e année du collège : chaque figure se dessine sans défaut, et la liste ne nomme que des fichiers présents.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import * as MT from '../engines/tikz/src/index.js';
import { verifie } from '../assets/js/express/tikz-verif.js';

const D = new URL('../public/activites/2eme-annee-college/', import.meta.url), lis = (f) => fs.readFileSync(new URL(f, D), 'utf8'), L = JSON.parse(lis('liste.json')), A = L.chapitres.flatMap((c) => c.activites);
MT.brancherCalcul(new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(new URL('../engines/calcul.wasm', import.meta.url))), {}).exports);

test('dix-huit chapitres, chacun avec de quoi comprendre et de quoi s’exercer', () => {
  assert.equal(L.chapitres.length, 18); assert.equal(new Set(A.map((a) => a.id)).size, A.length, 'un nom d’activité est pris deux fois');
  for (const c of L.chapitres) { assert.deepEqual([...new Set(c.activites.map((a) => a.type))].sort(), ['comprendre', 'exercer'], c.id); assert.ok(lis(c.image).trim(), c.id); }
  const sur = fs.readdirSync(D, { recursive: true }).map(String).filter((f) => f.endsWith('.tikz')).sort(); assert.deepEqual(sur, [...A.map((a) => a.src), ...L.chapitres.map((c) => c.image)].sort(), 'un fichier manque ou ne sert plus');
});

test('chaque activité se dessine, se corrige et se dit en mots', () => {
  for (const a of A) {
    const code = lis(a.src), v = verifie(MT, code, { complet: true });
    assert.deepEqual([a.id, v.type, v.erreurs, v.ignores], [a.id, 'dynamique', [], []]);
    for (const d of ['description', 'verifie', 'mission', 'conseil']) assert.match(code, new RegExp(`^%! ${d}\\b`, 'm'), `${a.id} : ${d}`);
    for (const t of [a.titre, a.consigne, a.retenir]) { assert.ok(t && !/—|étape/i.test(t), `${a.id} : ${t}`); assert.doesNotThrow(() => MT.ecritTexte(t)); }
    assert.doesNotMatch(a.titre, /\?/, a.id);
  }
});
