import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Interprete, palette, brancherCoeur } from '../src/index.js';

const { instance: { exports: wasm } } = await WebAssembly.instantiate(
  readFileSync(new URL('../../figure_engine.wasm', import.meta.url)), {}
);
const tikz = String.raw;
const interprete = () => new Interprete({ palette: palette('clair'), police: 16 });

// Avec ou sans l'opération 5, les mêmes points doivent donner le même SVG.
function rend(code, rapide, a = 5) {
  const appels = [];
  let repli = false;
  const coeur = {
    ...wasm,
    process(p, n) {
      const op = new DataView(wasm.memory.buffer).getFloat64(p, true);
      appels.push(op);
      repli = !rapide && op === 5;
      if (!repli) wasm.process(p,n);
    },
    out_len() { return repli ? 0 : wasm.out_len(); },
  };
  assert.ok(brancherCoeur(coeur));
  try {
    const { svg, points } = interprete().rend(code, { k: 40, variables: { a } });
    return { d: svg.map(g => g.a.d), p: points.get('M')?.p, appels: appels.slice(1) };
  } finally { brancherCoeur(null); }
}

test('les graphes réguliers sont projetés et lissés en un appel, y compris sur un axe inversé', () => {
  for (const code of [
    tikz`\draw[blue,domain=-4:4,samples=320] plot (\x,{sin(80*\x+\a)+.1*\x^2});`,
    tikz`\draw[domain=-1:1,samples=150] plot (\x,{-\x^2+2*\x-3}) coordinate[pos=.3] (M);`,
    tikz`\draw[domain=2:1,samples=120,shift={(2,1)},rotate=20,variable=\t] plot (\t,{ln(\t)+sqrt(\t)-exp(-\t)});`,
  ]) {
    const normal = rend(code, false), rapide = rend(code, true);
    assert.deepEqual(rapide.appels, [5]);
    assert.deepEqual(normal.appels, [5,2]);
    assert.deepEqual(rapide.d, normal.d);
    assert.deepEqual(rapide.p, normal.p);
  }
});

test('l’expression suit ses paramètres animés sans perdre la mise en cache des traits fixes', () => {
  const code = tikz`\draw[domain=-2:2,samples=200] plot (\x,{(\x+\a)*\x});`;
  brancherCoeur(wasm);
  try {
    const it = interprete(), image = a => it.rend(code, { k: 40, variables: { a } });
    const debut = image(0), suite = image(1);
    assert.notDeepEqual(suite.svg, debut.svg);
    assert.ok(image(1).stats.reprises > 0);
    assert.deepEqual(image(0).svg, debut.svg);
  } finally { brancherCoeur(null); }
});

test('les coupures, coins, listes et tracés particuliers conservent leur traitement adaptatif', () => {
  const pole = rend(tikz`\draw[domain=-2:2,samples=121] plot (\x,{1/\x});`, true);
  assert.deepEqual(pole.appels, [5,2,2]);
  assert.equal((pole.d[0].match(/M/g) || []).length, 2);
  const coin = rend(tikz`\draw[domain=-2:2,samples=41] plot (\x,{abs(\x)});`, true);
  assert.deepEqual(coin.appels, [5,2]);
  for (const code of [
    tikz`\draw[domain=-1:1] plot (\x,{\x<0?-\x:\x});`,
    tikz`\draw[domain=0:1] plot (\x,{\x*2cm});`,
    tikz`\draw[domain=0:1] plot (\x,{rnd});`,
    tikz`\draw[domain=0:1,samples=8] plot (\x,{\x^2});`,
    tikz`\draw[mark=*,domain=0:1] plot (\x,{\x^2});`,
    tikz`\draw plot coordinates {(0,1) (1,2) (2,2)};`,
  ]) assert.ok(!rend(code,true).appels.includes(5), code);
});
