import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete, palette } from '../src/index.js';

function pie(options, parts = '25/{A,B},25/C,25/D,25/E') {
  const moteur = new Interprete({ palette: palette(), mesure: t => ({ w: t.length * 7, h: 16 }) });
  const s = moteur.rend(`\\pie[${options}]{${parts}}`, { k: 40 });
  assert.deepEqual(s.ignores, []);
  return { chemins: s.svg[0].e.map(x => x.a), noms: s.etiquettes };
}

test('pie décale chaque secteur avec sa valeur et son nom dans le repère du diagramme', () => {
  const options = 'pos={2,1},rotate=-45,sum=auto';
  const origine = pie(options);
  const { chemins, noms } = pie(options + ',explode={1/2, 0, max(0.25,0), 0}');
  assert.deepEqual(chemins.map(c => c.d.split('L')[0]), ['M100 -40', 'M80 -40', 'M70 -40', 'M80 -40']);
  assert.deepEqual(noms.map(n => n.tx), ['$25$', 'A,B', '$25$', 'C', '$25$', 'D', '$25$', 'E']);
  noms.forEach(({ x, y }, i) => {
    assert.equal(Math.round(x - origine.noms[i].x), [20, 20, 0, 0, -10, -10, 0, 0][i]);
    assert.equal(y, origine.noms[i].y);
  });
});

test('pie répète les listes courtes et aligne la légende hors des secteurs', () => {
  const { chemins, noms } = pie('rotate=-45,explode={.25,0},color={orange,teal},text=legend,hide number');
  assert.deepEqual(chemins.slice(0, 4).map(c => c.d.split('L')[0]), ['M10 0', 'M0 0', 'M-10 0', 'M0 0']);
  assert.notEqual(chemins[0].fill, chemins[1].fill);
  assert.deepEqual(chemins.slice(4).map(c => c.fill), chemins.slice(0, 4).map(c => c.fill));
  assert.deepEqual(noms.map(n => n.tx), ['A,B', 'C', 'D', 'E']);
  assert.ok(noms.every((n, i) => n.x - n.w / 2 > 90 && (!i || n.y > noms[i - 1].y)));
});

test('pie conserve le décalage scalaire, les pourcentages et le choix du suffixe', () => {
  const deux = '50/P,50/Q';
  const { chemins, noms } = pie('explode=.25,text=inside', deux);
  assert.deepEqual(chemins.map(c => c.d.split('L')[0]), ['M0 -10', 'M0 10']);
  assert.deepEqual(noms.map(n => n.tx), ['P\\\\$50\\,\\%$', 'Q\\\\$50\\,\\%$']);
  assert.equal(pie('sum=auto,after number={+}', '3/P,3/Q').noms[0].tx, '$3+$');
  assert.equal(pie('after number={}', deux).noms[0].tx, '$50$');
});
