import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete, palette } from '../src/index.js';
import { cles } from '../src/coeur.js';

test('un zoom qui insère un nombre laisse les autres sur leur axe et leur repère', () => {
  const it = new Interprete({ palette: palette(), police: 16, mesure: () => ({ w: 10, h: 16 }) });
  const rend = k => {
    const E = it.rend('\\repere{-2:3.3}{-2:3.3}', { k }).etiquettes, C = cles(E);
    return new Map(E.map((e,i) => [e.repere, C[i]]));
  };
  const petit = rend(30), grand = rend(100);
  assert.ok(!petit.has('x:3') && grand.has('x:3'));
  assert.notEqual(petit.get('x:1'), petit.get('y:1'));
  for (const [nom, cle] of petit) assert.equal(grand.get(nom), cle, nom);
});

test('le suivi d’une valeur variable ordinaire ne dépend pas de ses chiffres', () => {
  const cle = n => cles([{ li: 2, tx: '$a=' + n + '$' }])[0];
  assert.equal(cle(10),cle(-5));
});
