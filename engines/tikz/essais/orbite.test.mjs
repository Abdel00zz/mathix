import test from 'node:test';
import assert from 'node:assert/strict';
import { parcoursCamera } from '../src/camera.js';

const vue = { x: 0, y: 0, zoom: 1 };
const espace = { ...vue, azimut: 350, elevation: 20 };
const proche = (a,b,eps = 1e-8) => assert.ok(Math.abs(a-b) < eps, `${a} ≈ ${b}`);

test('un seul mouvement pour toute l’orbite, azimut déroulé au passage de 360°', () => {
  const vol = parcoursCamera(espace, [{ azimut: 5 }, { azimut: 25 }, { azimut: 130 }], 3000);
  const direct = parcoursCamera(espace, [{ azimut: 130 }], 3000);
  assert.deepEqual(vol(0), espace);
  assert.deepEqual(vol(1), { ...espace, azimut: 490 });
  let precedent = vol(0).azimut;
  for (let j = 1; j <= 300; j++) {
    const a = vol(j/300).azimut;
    proche(a, direct(j/300).azimut);
    assert.ok(a > precedent && a - precedent < 0.6);
    precedent = a;
  }
  const retour = parcoursCamera({ ...espace, azimut: 10 }, [{ azimut: 350 }, { azimut: 180 }]);
  assert.equal(retour(1).azimut, -180);
  const tour = parcoursCamera({ ...espace, azimut: 0 }, [{ azimut: 180 }, { azimut: 360 }]);
  assert.equal(tour(1).azimut, 360);
});

test('tangentes communes à la caméra au passage d’une pose et freinage aux extrémités', () => {
  const vol = parcoursCamera(espace, [
    { x: 1, y: 2, azimut: 10, elevation: 40 },
    { x: 3, y: 3, azimut: 30, elevation: 20 }
  ], 4000);
  const h = 1e-6, milieu = vol(0.5);
  proche(milieu.x,1); proche(milieu.y,2);
  proche(milieu.azimut,370); proche(milieu.elevation,40);
  for (const cle of ['x','y','azimut','elevation']) {
    const gauche = (milieu[cle]-vol(0.5-h)[cle])/h;
    const droite = (vol(0.5+h)[cle]-milieu[cle])/h;
    proche(gauche,droite,0.001);
    if (cle !== 'elevation') assert.ok(gauche > 0);
    proche((vol(h)[cle]-vol(0)[cle])/h,0,1e-5);
    proche((vol(1)[cle]-vol(1-h)[cle])/h,0,1e-5);
  }
});

test('zoom logarithmique, poses partielles héritées et répétitions sans arrêt', () => {
  const plans = [{ zoom: 4 }, { zoom: 4 }, {}, { zoom: 16 }];
  const vol = parcoursCamera(vue, plans);
  proche(vol(0.5).zoom,4);
  const direct = parcoursCamera(vue,[{ zoom: 16 }]);
  for (let i = 0; i <= 60; i++) proche(vol(i/60).zoom,direct(i/60).zoom);
  const suite = parcoursCamera(espace,[{ x: 2, azimut: 10 }, { zoom: 2 }, { y: 3 }]);
  assert.deepEqual(suite(1), { x: 2, y: 3, zoom: 2, azimut: 370, elevation: 20 });
  assert.deepEqual(parcoursCamera(espace,[{}, { azimut: -10 }],0)(0.5), espace);
});

test('respect des limites sur des déplacements très inégaux, même en lecture inverse', () => {
  const debut = { ...espace, zoom: 0.05, elevation: -90 };
  const fin = { x: 2, y: -3, zoom: 64, elevation: 90, azimut: 350.1 };
  const vol = parcoursCamera(debut,[{ x: 1.96 }, { x: 1.97, y: -0.01, zoom: 63 }, fin]);
  let prev = vol(1);
  for (let j = 999; j >= 0; j--) {
    const p = vol(j/1000);
    for (const cle of ['x','zoom','elevation','azimut']) assert.ok(p[cle] <= prev[cle]);
    assert.ok(p.y >= prev.y);
    prev = p;
  }
  assert.deepEqual(vol(-1), debut);
  assert.deepEqual(vol(2), fin);
});

test('validations avant le démarrage et indépendance des poses fournies', () => {
  assert.throws(() => parcoursCamera(vue, []), /pose/);
  assert.throws(() => parcoursCamera(vue, [null]), /Pose/);
  assert.throws(() => parcoursCamera(vue, [{ azimut: 1 }]), /Azimut/);
  assert.throws(() => parcoursCamera(espace, [{ elevation: -91 }]), /Élévation/);
  assert.throws(() => parcoursCamera(espace, [{ zoom: 0 }]), /Zoom/);
  assert.throws(() => parcoursCamera(vue, [{ y: NaN }]), /Centre/);
  assert.throws(() => parcoursCamera(vue, [{}], -1), /Durée/);
  const a = { ...vue }, b = { x: 4 };
  const vol = parcoursCamera(a,[b]);
  a.x = b.x = 9;
  vol(0).x = 10;
  assert.equal(vol(0).x, 0);
  assert.equal(vol(1).x, 4);
  assert.throws(() => vol(NaN), /Temps/);
});
