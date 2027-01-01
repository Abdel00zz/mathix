// La voix enregistrée d'une leçon : les prises se coupent, se mettent au même niveau et se calent phrase par phrase.
import test from 'node:test';
import assert from 'node:assert/strict';
import { PROFIL, monte, mots, passages, prononce, regle, textesADire } from '../scripts/voix.mjs';

const HZ = 48000;
/** Des « mots » de 0,3 s séparés par 0,1 s, avec `avant` et `apres` secondes de silence. */
const prise = (n, force, avant = 0.5, apres = 0.7) => Float32Array.from({ length: Math.round((avant + 0.4 * n - 0.1 + apres) * HZ) }, (_, i) => { const t = i / HZ - avant; return t >= 0 && t < 0.4 * n - 0.1 && t % 0.4 < 0.3 ? force * Math.sin(2 * Math.PI * 220 * t) : 0; });
const niveau = x => { let s = 0, n = 0; for (let i = 0; i + 480 <= x.length; i += 480) { let e = 0; for (let j = i; j < i + 480; j++) e += x[j] ** 2 / 480; if (e > 1e-4) { s += e; n++; } } return 10 * Math.log10(s / n); };

test('une prise perd ses silences de bord et rejoint le niveau commun', () => {
  for (const force of [0.03, 0.2, 0.9]) {
    const y = regle(prise(4, force));
    assert.ok(Math.abs(y.length / HZ - 1.65) < 0.03, `${y.length / HZ} s`);
    assert.ok(Math.abs(niveau(y) - PROFIL.niveau) < 0.6, `${niveau(y)} dB`);
    assert.ok(y.every(v => Math.abs(v) <= 10 ** (PROFIL.crete / 20) + 1e-6));
  }
  assert.throws(() => regle(new Float32Array(HZ)), /muette/);
});
test('un chapitre enregistré d’un trait se coupe aux longs silences, pas entre deux mots', () => {
  const morceaux = [3, 5, 2].map(n => prise(n, 0.3)), x = new Float32Array(morceaux.reduce((s, y) => s + y.length, 0));
  morceaux.reduce((t, y) => (x.set(y, t), t + y.length), 0);
  assert.equal(passages(x).length, 3);
});
test('les intervalles se suivent sans se toucher et tiennent dans la piste', () => {
  const { x, reperes } = monte([3, 5, 2].map(n => regle(prise(n, 0.3))));
  for (const [i, [a, d]] of reperes.entries()) { assert.ok(d > 0 && (a + d) * HZ <= x.length); if (i) assert.ok(a >= reperes[i - 1][0] + reperes[i - 1][1] + PROFIL.entre - 0.003); }
});
test('chaque phrase et chaque question ont leur ligne à dire, sans signe ni commande', async () => {
  for (const id of ['polyedres', 'pliage', 'noeuds']) {
    const { V, chapitres } = await textesADire(id);
    for (const [k, L] of chapitres.entries()) {
      assert.equal(L.length, V.chapitres[k].etapes.length + V.chapitres[k].questions.length);
      for (const { prise: n, dit } of L) { assert.doesNotMatch(dit, /[$\\{}^_=<>+×≈]/, `${id} ${n} : ${dit}`); assert.ok(mots(dit) > 1, `${id} ${n}`); }
    }
  }
});
test('un mot difficile s’écrit comme il se dit, sans toucher aux mots voisins', () => {
  assert.equal(prononce('La formule d’Euler et les icosaèdres'), 'La formule d’Eulère et les icoza-èdres');
  assert.equal(prononce('les eulériens'), 'les eulériens');
});
