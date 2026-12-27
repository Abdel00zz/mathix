import test from 'node:test';
import assert from 'node:assert/strict';
import { directives, Interprete, palette, CLAIR } from '../src/index.js';
import { trajetCamera, objectif } from '../src/camera.js';
import { densite, nappeSeule } from '../src/gpu.js';

const rend = code => new Interprete({ palette: palette(), police: 16 }).rend(code, { k: 40 });

test('caméra pilotée par une expression et les coordonnées du point', () => {
  const d = directives('%! caméra (max(1,\\Mx),\\My) {1+\\u}');
  const plan = objectif(d.camera)({ lire: n => ({ Mx: 0, My: -2, u: 0.5 })[n] });
  assert.deepEqual(plan, { x: 1, y: -2, zoom: 1.5 });
  assert.throws(() => directives('%! camera (1) 2'), /coordonnées/);
  assert.throws(() => objectif(directives('%! camera (0,0) 0').camera)({}), /Zoom/);
});

test('zoom proportionnel, trajet court de 350 à 10 degrés et arrivée exacte', () => {
  const debut = { x: 0, y: -1, zoom: 1, azimut: 350, elevation: 20 };
  const fin = { x: 2, y: 3, zoom: 4, azimut: 10, elevation: -30 };
  const vol = trajetCamera(debut, fin);
  assert.deepEqual(vol(0), debut);
  assert.deepEqual(vol(.5), { x: 1, y: 1, zoom: 2, azimut: 360, elevation: -5 });
  assert.deepEqual(vol(1), fin);
  assert.throws(() => trajetCamera(debut, { elevation: 95 }), /Élévation/);
  assert.throws(() => trajetCamera(debut, { x: NaN }), /Centre/);
  assert.throws(() => trajetCamera({ x: 0, y: 0, zoom: 1 }, { azimut: 20 }), /Azimut/);
});

test('le canevas limite son allocation même sur un grand écran', () => {
  assert.equal(densite(320, 240), 1);
  assert.ok(densite(16000, 2000) * 16000 <= 8192);
  assert.ok(densite(6000, 5000) ** 2 * 6000 * 5000 <= 12000001);
});

test('une facette par chemin, même géométrie sous WebGL et SVG, transparences en SVG', () => {
  const surface = opt => rend('\\solide[maille={16},fill=blue!25,draw=blue' + opt + ']{surface}').svg[0].e;
  const L = surface(''), m = nappeSeule(L);
  assert.equal(L.length, 256);
  assert.equal(m.faces.length, 256);
  assert.equal(m.sommets.length, 289);
  assert.equal(m.faces[0].couleur, L[0].a.fill);
  assert.equal(m.trait, L[0].a.stroke);
  assert.equal(nappeSeule([...L, L[0]]), null);
  assert.ok(!nappeSeule(surface(',fill opacity=.4')));
  assert.ok(!nappeSeule(surface(',dashed')));
  assert.ok(!nappeSeule(surface(',draw=none')));
  assert.equal(surface(',draw opacity=.25')[0].a['stroke-opacity'], .25);
});

test('le liseré détache uniquement les points typographiques et la palette reste personnalisable', () => {
  const attributs = r => rend('\\fill[blue] (0,0) circle (' + r + ');').svg[0].a;
  assert.equal(attributs('2pt').class, 'mt-pastille');
  assert.equal(attributs('2cm').class, undefined);
  assert.equal(rend('\\draw[line cap=butt] (0,0) -- (1,1);').svg[0].a['stroke-linecap'], 'butt');
  assert.equal(palette('clair', { blue: '#123456' }).couleur('blue'), 'rgb(18,52,86)');
  assert.notEqual(palette('sombre').couleur('blue'), palette().couleur('blue'));
  assert.ok(Object.isFrozen(CLAIR));
});
