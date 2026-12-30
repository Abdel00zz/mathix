import test from 'node:test';
import assert from 'node:assert/strict';
import * as MT from '../src/index.js';
import { verifie } from '../../../assets/js/express/tikz-verif.js';

const { directives, Simulation } = MT;
function lance(code, duree) {
  const D = directives(code), V = {}, S = new Simulation(D, V, { lire: n => V[n], fonction: () => undefined, alea: () => 0.5, radians: false });
  S.init(); for (let t = 0; t < duree - 1e-9; t += 0.05) S.avance(Math.min(0.05, duree - t)); return { V, S };
}
test('une comète très allongée revient à son point de départ', () => {
  // Excentricité 0,95 : la vitesse est multipliée par 39 au plus près de l'étoile. Période 2π.
  const e = 0.95, { V, S } = lance(`%! etat x=${1 + e}, y=0, u=0, v=${Math.sqrt((1 - e) / (1 + e))}\n%! derive x=\\u, y=\\v, u=-\\x/(\\x*\\x+\\y*\\y)^1.5, v=-\\y/(\\x*\\x+\\y*\\y)^1.5\n%! pas ${2 * Math.PI / 1500}`, 2 * Math.PI);
  assert.ok(Math.hypot(V.x - 1 - e, V.y) < 1e-4, `écart ${Math.hypot(V.x - 1 - e, V.y)}`);
  assert.ok(S.bilan.coupes > 0 && S.bilan.erreur <= 1e-9, JSON.stringify(S.bilan));
});
test('un ressort mille fois trop raide pour le pas reste juste', () => {
  const { V } = lance('%! etat x=1, v=0\n%! derive x=\\v, v=-1000000*\\x', 1);
  assert.ok(Math.abs(V.x - Math.cos(1000)) < 1e-3, `${V.x} au lieu de ${Math.cos(1000)}`);
});
test('un frottement sec ne bloque pas le calcul', () => {
  const debut = performance.now(), { V } = lance('%! etat x=0, v=1\n%! derive x=\\v, v=-2*sign(\\v)', 3);
  assert.ok(Math.abs(V.x - 0.25) < 1e-3 && Math.abs(V.v) < 0.02, `${V.x} ${V.v}`);
  assert.ok(performance.now() - debut < 1500);
});
test('ce qui est dit conservé est contrôlé', () => {
  const p = (d) => `%! etat a=1.2, w=0\n%! derive a=\\w, w=-9.81*sin(deg(\\a))${d}\n%! conserve E = \\w*\\w/2-9.81*cos(deg(\\a))\n\\draw (0,0) -- ({sin(deg(\\a))},{-cos(deg(\\a))});`;
  const r = verifie(MT, p(''), { complet: true });
  assert.deepEqual(r.erreurs, []);
  assert.ok(r.simulation.ecarts.E < 1e-7, r.simulation.ecarts.E);
  assert.match(verifie(MT, p('-0.1*\\w'), { complet: true }).erreurs[0].message, /\\E devrait rester constante/);
});
