import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Interprete, brancherCoeur, palette } from '../src/index.js';
import { echantillonne } from '../src/echantillons.js';

const { instance } = await WebAssembly.instantiate(readFileSync(new URL('../../figure_engine.wasm', import.meta.url)));
const X = Array.from({ length: 40 }, (_, i) => -2 + 4 * i / 39);
const f = g => x => {
  const y = g(x);
  return Number.isFinite(y) && Math.abs(y) < 1e5 ? [x, y] : null;
};

test('un trou entièrement entre deux abscisses conserve ses deux bords finis', () => {
  const a = Math.sqrt(.001);
  for (const sens of [1, -1]) {
    const points = echantillonne(sens > 0 ? X : X.toReversed(), f(x => Math.sqrt(x * x - .001)), [sens * 40, 40]);
    assert.equal(points.filter(p => !p).length, 1);
    const i = points.indexOf(null);
    for (const j of [-1, 1]) {
      const [x, y] = points[i + j];
      assert.ok(Math.abs(x - j * sens * a) < 1e-6);
      assert.ok(y >= 0 && 40 * y < .01);
    }
  }
});

test('les racines atteignent leur bord sans prolonger le logarithme vers moins l’infini', () => {
  const debut = g => echantillonne(X, f(g), [40, 40]).find(Boolean);
  assert.ok(40 * debut(Math.sqrt)[1] < .1);
  assert.ok(debut(Math.log)[1] > -4);
});

test('une marche de huit pixels se coupe même quand le seuil des grandes pentes est loin', () => {
  const points = echantillonne(X, f(x => .2 * Math.floor(x + .3)), [40, 40]);
  assert.equal(points.filter(p => !p).length, 4);
  for (let i = 1; i < points.length; i++) {
    const a = points[i - 1], b = points[i];
    if (a && b) assert.equal(a[1], b[1]);
  }
});

test('les pics continus restent entiers et une droite ne demande aucune sonde', () => {
  let appels = 0;
  const droite = echantillonne(X, x => { appels++; return [x, 2 * x]; }, [40, 40]);
  assert.equal(droite.length, X.length);
  assert.equal(appels, X.length);
  for (const g of [x => Math.abs(10 * x), x => 1 / (.01 + x * x), x => 40 * x ** 3]) {
    assert.ok(echantillonne(X, f(g), [40, 40]).every(Boolean));
  }
  assert.equal(echantillonne(X.slice(0, 9), f(Math.floor), [40, 40]).length, 9);
});

test('dans un repère, le pôle double est coupé même si toutes les sondes donnent des nombres finis', () => {
  const pal = palette('clair');
  const it = new Interprete({ palette: pal, mesure: () => ({ w: 12, h: 8 }) });
  const feuilles = n => n.e ? n.e.flatMap(feuilles) : [n];
  const branches = g => {
    const s = it.rend('\\begin{axis}[domain=-2:2]\\addplot[blue,samples=40]{' + g + '};\\end{axis}', { k: 40 });
    const courbe = s.svg.flatMap(feuilles).find(n => n.a.stroke === pal.couleur('blue'));
    return courbe.a.d.match(/M/g).length;
  };
  assert.equal(branches('.01/(x-.02)^2'), 2);
  assert.equal(branches('-.01/(x-.02)^2'), 2);
  assert.equal(branches('.01/(.001+(x-.02)^2)'), 1);
});

for (const avecCoeur of [false, true]) {
  test('SVG ' + (avecCoeur ? 'avec' : 'sans') + ' WASM — deux branches, aucune étiquette dans le vide', () => {
    brancherCoeur(avecCoeur ? instance.exports : null);
    try {
      const it = new Interprete({ palette: palette('clair') });
      const rend = fonction => it.rend('\\draw[domain=-2:2,samples=40] plot (\\x,{' + fonction + '}) coordinate[pos=.5] (A);', { k: 40 });
      for (const a of [0, .001, .02]) {
        const s = rend('.01/(\\x-' + a + ')^2');
        assert.equal(s.svg[0].a.d.match(/M/g).length, 2);
        const haut = Math.max(...X.map(x => .01 / (x - a) ** 2));
        assert.ok(Math.abs(s.boite[1]) < haut * 40 + 1, 'le raffinement du pôle ne dilate pas la figure');
      }
      const [x, y] = rend('1/\\x').points.get('A').p;
      assert.ok(Math.abs(x * y - 1) < 1e-8, 'le nœud à mi-longueur reste sur la courbe');
      assert.match(rend('sqrt(\\x)').svg[0].a.d, /^M0 0[CL]/);
    } finally {
      brancherCoeur(null);
    }
  });
}
