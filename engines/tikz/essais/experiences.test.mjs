import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { brancherCoeur, denombre, Interprete, palette } from '../src/index.js';
import { equivalents } from '../src/latex.js';
import { tiragesRust } from '../src/coeur.js';

test('Le fondu ne change que la paire en cours et conserve l’opacité du groupe', () => {
  const it = new Interprete({ palette: palette('clair'), mesure: () => ({ w: 10, h: 14 }) });
  const code = String.raw`\begin{scope}[opacity=.6]\issues[mode=simultane,avance=\a,debut=1]{boule}{4}{2}\end{scope}`;
  const image = a => it.rend(code, { k: 40, variables: { a } }).etiquettes.map(e => e.op);
  assert.deepEqual(image(0), []);
  assert.deepEqual(image(.25), [.6, .6, .3, .3]);
  const latex = [...equivalents(code).values()].flat().join('');
  assert.match(latex, /opacity=0\.3/);
  assert.doesNotMatch(latex, /mtOpaciteIssue/);
  assert.deepEqual(image(1), Array(12).fill(.6));
  assert.deepEqual(image(.25), [.6, .6, .3, .3]);
});

test('Même urne, trois règles et un premier numéro connu', () => {
  const avec = denombre(4, 2, { premier: 1 });
  const sans = denombre(4, 2, { mode: 'successif', premier: 1 });
  const ensemble = denombre(4, 2, { mode: 'simultane' });
  assert.deepEqual(avec, { cardinal: 16, issues: [[1,1],[1,2],[1,3],[1,4]] });
  assert.deepEqual(sans, { cardinal: 12, issues: [[1,2],[1,3],[1,4]] });
  assert.deepEqual(ensemble, { cardinal: 6, issues: [[1,2],[1,3],[1,4],[2,3],[2,4],[3,4]] });
  assert.equal(avec, denombre(4, 2, { premier: 1 }));
  assert.throws(() => { avec.issues[0][0] = 5; }, TypeError);
  assert.throws(() => denombre(4, 2, { premier: 1, mode: 'simultane' }));
  assert.throws(() => denombre(6, 3), /64 issues/);
});

test('Le cœur Rust et le calcul local donnent les mêmes issues, dans le même ordre', async () => {
  const cas = [
    [6, 2, { somme: 7 }, 36, 6],
    [6, 2, { mode: 'simultane', seuil: 4, compte: 2 }, 15, 6],
    [6, 2, { mode: 'simultane', seuil: 4, compte: 0 }, 15, 1],
    [4, 2, { mode: 'successif', seuil: 2, compte: 1 }, 12, 8],
    [4, 2, { mode: 'successif', premier: 1 }, 12, 3],
    [4, 2, { mode: 'simultane', somme: 2 }, 6, 0],
    [2, 4, { compte: 2 }, 16, 6],
    [32, 2, { premier: 32, mode: 'successif' }, 992, 31],
  ];
  brancherCoeur(null);
  const local = cas.map(([n,k,options]) => denombre(n,k,options));
  const { instance } = await WebAssembly.instantiate(readFileSync(new URL('../../figure_engine.wasm', import.meta.url)), {});
  assert.ok(brancherCoeur(instance.exports));
  try {
    cas.forEach(([n,k,opt,cardinal,nombre], i) => {
      const { mode = 'remise', somme = 0, seuil = 1, compte = -1, premier = 0 } = opt;
      const rust = tiragesRust([n,k,['remise','successif','simultane'].indexOf(mode),somme,seuil,compte,premier]);
      assert.deepEqual(Array.from(rust), [cardinal, ...local[i].issues.flat()]);
      const resultat = denombre(n,k,opt);
      assert.deepEqual(resultat, local[i]);
      assert.equal(resultat.issues.length, nombre);
    });
  } finally {
    brancherCoeur(null);
  }
});
