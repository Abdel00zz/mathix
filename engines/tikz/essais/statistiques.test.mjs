import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { brancherCoeur } from '../src/coeur.js';
import { simulerTirages, calculLocal } from '../src/statistiques.js';

const wasm = readFileSync(new URL('../../figure_engine.wasm', import.meta.url));
assert.ok(brancherCoeur(new WebAssembly.Instance(new WebAssembly.Module(wasm)).exports));
const urne = { n: 4, k: 2, seuil: 2, graine: 0, essais: 10001 };

test('Une même urne, trois espaces de résultats, une simulation reproductible', async () => {
  for (const [mode, cardinal, favorables] of [
    ['remise', 16, [4, 8, 4]],
    ['successif', 12, [2, 8, 2]],
    ['simultane', 6, [1, 4, 1]],
  ]) {
    const p = { ...urne, mode };
    const r = await simulerTirages(p, { lieu: 'local' });
    assert.equal(r.cardinal, cardinal);
    assert.deepEqual(r.favorables, favorables);
    assert.deepEqual(r.observes, calculLocal(p).etapes.at(-1));
    assert.equal(r.etapes.length, 32);
    assert.equal(
      r.observes.reduce((a, b) => a + b),
      p.essais
    );
  }
});

test('Tirage de deux boules parmi quatre vertes et deux rouges', async () => {
  const r = await simulerTirages({ n: 6, k: 2, seuil: 4, mode: 'simultane', essais: 1 });
  assert.deepEqual(r.favorables, [1, 8, 6]);
  assert.equal(r.cardinal, 15);
  assert.equal(r.etapes.length, 1);
  for (const v of [{ k: 9 }, { mode: 'sans' }, { graine: -1 }, { n: 2.5 }, { essais: Infinity }]) {
    await assert.rejects(simulerTirages({ ...urne, ...v }), /incorrecte/);
  }
});

test('Le lecteur refuse les réponses incomplètes, respecte une annulation et sait fonctionner hors ligne', async (t) => {
  const old = globalThis.location;
  t.after(() => {
    if (old) globalThis.location = old;
    else delete globalThis.location;
  });
  globalThis.location = { protocol: 'https:' };
  const req = t.mock.method(globalThis, 'fetch', async () => Response.json({ ...calculLocal(urne), etapes: [] }));
  await assert.rejects(simulerTirages(urne, { lieu: 'serveur' }), /incomplet/);
  assert.equal((await simulerTirages(urne)).lieu, 'local');
  const controller = new AbortController();
  controller.abort();
  await assert.rejects(simulerTirages(urne, { signal: controller.signal }), { name: 'AbortError' });
  assert.equal(req.mock.callCount(), 2);
});
