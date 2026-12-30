import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete, palette, directives, versLatex } from '../src/index.js';
import { pasAxe, nombreAxe, divise, rond } from '../src/graduations.js';
import { verifie } from '../../../assets/js/express/tikz-verif.js';
import * as MT from '../src/index.js';

const lit = (code, k = 40) => new Interprete({ palette: palette(), police: 16, mesure: t => ({ w: 5 * t.length, h: 14 }) }).rend(code, { k });
const nombres = (E, axe) => E.etiquettes.filter(e => e.repere?.startsWith(axe + ':')).map(e => +e.repere.slice(2)).sort((a, b) => a - b);

test('un pas reste rond, et un nombre d’axe s’écrit à la française', () => {
  const place = l => () => l;
  assert.equal(pasAxe(-3, 3, false, place(0.5)), 1);
  assert.equal(pasAxe(0, 40, false, place(4)), 5);
  assert.equal(pasAxe(0, 0.8, false, place(0.05)), 0.2);
  assert.deepEqual([divise(1), divise(2), divise(5), divise(20)], [5, 4, 5, 4]);
  assert.equal(rond(0.1 + 0.2), '0.3');
  assert.deepEqual([0.5, -2, 12000, 1e6, 2.5e-5].map(nombreAxe), ['0{,}5', '-2', '12\\,000', '10^{6}', '2{,}5\\cdot 10^{-5}']);
});
test('des axes serrés écrivent moins de nombres, des axes larges les gardent tous', () => {
  assert.deepEqual(nombres(lit('\\repere{-3:3}{-2:2}'), 'x').filter(x => Math.abs(x) < 3 && x), [-2, -1, 1, 2]);
  const L = nombres(lit('%! vue -1:40 -1:10\n\\repere{0:40}{0:10}', 9), 'x').filter(x => x);
  assert.ok(L.length >= 3 && L.length <= 10, L.join());
  assert.equal(new Set(L.slice(1).map((x, i) => x - L[i])).size, 1, 'écarts égaux');
});
test('« cadre » donne à chaque axe sa propre échelle, et le LaTeX exporté la garde', () => {
  const code = '%! vue 0:10 0:100 cadre 2:1\n\\repere{0:10}{0:100}\n\\draw[blue] plot[domain=0:10] (\\x,{(\\x)^2});', D = directives(code);
  assert.ok(Math.abs((D.vue[1] - D.vue[0]) / (D.vue[3] - D.vue[2]) - 2) < 1e-9);
  assert.ok(Math.abs(D.ey - 0.05) < 1e-9);
  assert.match(versLatex(code, {}, {}, D), /y=0\.05cm/);
  assert.deepEqual(verifie(MT, code, { complet: true }).erreurs, []);
  assert.throws(() => directives('%! vue 0:1 0:1 cadre 0:1'), /largeur:hauteur/);
});
test('« explore » demande une vue, et donne les bords visibles', () => {
  assert.throws(() => directives('%! explore\n\\draw (0,0);'), /attend une vue/);
  const D = directives('%! vue -3:3 -2:2\n%! explore\n\\draw[blue] plot[domain=\\xmin:\\xmax] (\\x,{sin(deg(\\x))});');
  assert.equal(D.explore, true);
});
