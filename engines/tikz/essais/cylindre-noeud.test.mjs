import test from 'node:test';
import assert from 'node:assert/strict';
import { cylindreNoeud } from '../src/cylindre-noeud.js';
import { lignes } from '../src/coeur.js';
import { palette } from '../src/couleurs.js';
import { Interprete } from '../src/interprete.js';

const pal = palette();
const dessine = (n, a) => {
  const svg = [];
  cylindreNoeud({ pal, ajoute: (t, a) => svg.push({ t, a }) }, [10, -5], 100, 40, n, a);
  return svg;
};
const abscisses = L => L.filter(([, y]) => y === -5).map(([x]) => x);

test('le contour reste dans la boîte et le joint suit le rapport des rayons', () => {
  for (const aspect of [1, .5, .25]) {
    const [trait] = dessine({ aspect }, { stroke: 'black', fill: 'none' });
    const [bord, joint] = lignes(trait);
    assert.deepEqual(abscisses(bord), [-40, 60]);
    assert.deepEqual(abscisses(joint), [60 - 40 * aspect]);
    assert.deepEqual(joint[0], [60 - 20 * aspect, 15]);
    assert.deepEqual(joint.at(-1), [60 - 20 * aspect, -25]);
  }
});

test('le flanc s’arrête au bord intérieur de la face, sans double opacité', () => {
  const n = { aspect: .25, cylPerso: true, cylCorps: 'blue', cylBase: 'teal' };
  const a = { transform: 'rotate(-90 10 -5)', fill: 'none', stroke: 'black', 'fill-opacity': .6 };
  const [flanc, face, trait] = dessine(n, a);
  assert.deepEqual(abscisses(lignes(flanc)[0]), [-40, face.a.cx - face.a.rx]);
  assert.deepEqual([flanc.a.fill, face.a.fill, trait.a.fill], ['blue', 'teal', 'none']);
  assert.deepEqual([face.a.rx, face.a.ry], [5, 20]);
  for (const q of [flanc, face, trait]) assert.equal(q.a.transform, a.transform);
  for (const q of [flanc, face]) assert.equal(q.a['fill-opacity'], .6);
  const ombre = dessine(n, { fill: '#000', 'fill-opacity': .2 });
  assert.equal(ombre.length, 1);
  assert.deepEqual(abscisses(lignes(ombre[0])[0]), [-40, 60]);
});

test('le bord tourne sans tourner le texte et les deux teintes fonctionnent sans draw', () => {
  const it = new Interprete({ palette: pal, police: 15, mesure: () => ({ w: 21, h: 17 }) });
  const s = it.rend(String.raw`\node[shape=cylinder,aspect=.25,shape border rotate=90,
    cylinder uses custom fill,cylinder body fill=blue!20,cylinder end fill=teal!40] at (1,2) {$M$};`, { k: 40 });
  assert.deepEqual(s.ignores, []);
  const [flanc, face] = s.svg.flatMap(q => q.e || [q]);
  assert.equal(flanc.a.fill, pal.couleur('blue!20'));
  assert.equal(face.a.fill, pal.couleur('teal!40'));
  assert.ok(Math.abs(face.a.rx - .25 * face.a.ry) < .01);
  assert.match(face.a.transform, /^rotate\(-90 /);
  assert.equal(Math.abs(s.etiquettes[0].rot), 0);
});
