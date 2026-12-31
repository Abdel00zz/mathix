// Un point tiré dans l'espace : ce que lit le moteur, et l'aller-retour entre le doigt et le point. Les gestes se font au navigateur.
import test from 'node:test';
import assert from 'node:assert/strict';
import { directives } from '../src/directives.js';
import { compile } from '../src/expression.js';
import { lieu, vise, vu } from '../src/index.js';

const env = (o = {}) => ({ lire: (n) => { if (n in o) return o[n]; throw new Error('inconnu : ' + n); } });
const TETE = '%! rotation az=30 el=20\n';
const point = (l) => directives(TETE + l).points[0];
const proche = (a, b, m) => { assert.equal(a.length, b.length, m); a.forEach((x, i) => assert.ok(Math.abs(x - b[i]) < 1e-9, `${m ?? ''} ${a} ≠ ${b}`)); };
const VUES = [[30, 20], [118, 22], [-75, 48], [200, 12]];

test('un point sur un plan : le doigt donne x et y, le plan donne z', () => {
  const d = point('%! point M = (1,2) dans -4:4 -4:4 espace {3-\\x+.5*\\y}'), r = lieu(d, [1, 2], env());
  proche(r.M, [1, 2, 3]);
  for (const [az, el] of VUES) proche(vise(d, vu(r.M, az, el), [0, 0], env(), az, el), [1, 2], `${az} ${el}`);
});

test('un plan réglé par un curseur suit le curseur', () => {
  const d = point('%! point M = (1,1) espace {\\h}');
  proche(lieu(d, [1, 1], env({ h: 2.5 })).M, [1, 1, 2.5]);
  proche(vise(d, vu([1, 1, 2.5], 118, 22), [0, 0], env({ h: 2.5 }), 118, 22), [1, 1]);
});

test('un plan vu par la tranche ne suit plus le doigt', () => {
  const d = point('%! point M = (0,0) espace {0}');
  assert.equal(vise(d, [1, 0], [0, 0], env(), 30, 0), null);
});

test('un point sur une droite donne son paramètre, avec ses bornes et son pas', () => {
  const d = point('%! point M = (.5) dans -2:2 pas .5 espace {1+\\t}{2*\\t}{3}'), r = lieu(d, [1.1], env());
  proche(r.M, [2, 2, 3]); assert.equal(r.plus.t, 1);
  assert.equal(lieu(d, [9], env()).plus.t, 2);
  for (const [az, el] of VUES) proche(vise(d, vu([2, 2, 3], az, el), [0], env(), az, el), [1], `${az} ${el}`);
});

test('un point sur une sphère reste sur la sphère, même quand le doigt en sort', () => {
  const d = point('%! point M = (30,20) espace sphere (1,0,-1) 2'), loin = (M) => Math.hypot(M[0] - 1, M[1], M[2] + 1);
  const r = lieu(d, [30, 20], env());
  assert.ok(Math.abs(loin(r.M) - 2) < 1e-12); assert.deepEqual(r.plus, { lon: 30, lat: 20 });
  proche(lieu(d, [0, 90], env()).M, [1, 0, 1]);
  for (const [az, el] of VUES) {
    const devant = lieu(d, [az - 90 + 15, el + 10], env()).M; // un point tourné vers l'œil
    proche(lieu(d, vise(d, vu(devant, az, el), [0, 0], env(), az, el), env()).M, devant, `${az} ${el}`);
    assert.ok(Math.abs(loin(lieu(d, vise(d, [40, 40], [0, 0], env(), az, el), env()).M) - 2) < 1e-9);
  }
});

test('la rotation se règle : angles de départ et point gardé au milieu', () => {
  assert.deepEqual(directives('%! rotation az el').rotation, { az: 'az', el: 'el', az0: 30, el0: 20 });
  assert.deepEqual(directives('%! rotation \\a \\b').rotation, { az: 'a', el: 'b', az0: 30, el0: 20 });
  const D = directives('%! rotation az=118 el=-15 autour (1,2,\\h)');
  assert.deepEqual(D.rotation, { az: 'az', el: 'el', az0: 118, el0: -15 });
  const e = env({ az: 118, el: -15, h: 3 });
  proche([compile(D.camera.x)(e), compile(D.camera.y)(e)], vu([1, 2, 3], 118, -15));
});

test('une ligne mal écrite dit ce qu’elle attend', () => {
  for (const [code, faute] of [
    ['%! point M = (0,0) espace {0}', /rotation az el/], [TETE + '%! point M = (0,0) espace {0}{1}', /espace attend/],
    [TETE + '%! point M = (0,0) espace sphere (0,0) 2', /\(x,y,z\) rayon/], ['%! rotation az=30 autour (0,0,0)', /deux angles/], ['%! rotation 3', /rotation attend/],
  ]) assert.throws(() => directives(code), faute, code);
});
