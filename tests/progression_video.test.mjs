// L'avancée de l'élève dans une leçon : elle survit à un rangement abîmé, à deux onglets ouverts et à une leçon refaite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { jalons, ouvreProgression, retrouvePosition } from '../scripts/videos/progression.mjs';

const R = new Map(), ecoutes = new Set(); let plein = false;
globalThis.localStorage = { getItem: k => R.get(k) ?? null, setItem(k, v) { if (plein) throw Error('QuotaExceededError'); R.set(k, String(v)); } };
globalThis.addEventListener = (type, f, { signal } = {}) => { ecoutes.add(f); signal?.addEventListener('abort', () => ecoutes.delete(f)); };
const C = [{ id: 'un', duree: 30, questions: [{}, {}] }, { id: 'deux', duree: 40, questions: [{}] }, { id: 'trois', duree: 20, questions: [{}] }];
const neuf = (v = {}) => { R.clear(); ecoutes.clear(); plein = false; for (const k in v) R.set(k, v[k]); };
const attend = P => n => C[n].questions.findIndex((_, i) => !P.faits[`${C[n].id}-${i}`]);

test('une réponse se retrouve à la visite suivante', () => {
  neuf(); const P = ouvreProgression('v', C); assert.deepEqual(P.faits, {}); assert.equal(P.point, null);
  P.note('un-0', 1); P.note('un-1', 3); P.place({ chapitre: 'un', temps: 12, mode: 'film', duree: 30 });
  const Q = ouvreProgression('v', C); assert.deepEqual(Q.faits, { 'un-0': 1, 'un-1': 3 }); assert.equal(Q.point.temps, 12);
  Q.efface(); assert.deepEqual(ouvreProgression('v', C).faits, {});
});
test('un rangement abîmé ou ancien ne bloque pas la page et ne fausse pas le compte', () => {
  for (const s of ['{', 'null', '3', '"x"', '[1,2]', '{"un-0":9,"absente-0":1,"un-1":"1"}']) { neuf({ v: s, 'v-position': s }); const P = ouvreProgression('v', C); assert.deepEqual(P.faits, {}, s); assert.doesNotThrow(() => retrouvePosition(C, P.point, attend(P)), s); }
  neuf({ v: '{"un-0":2,"retiree-4":1}' }); assert.deepEqual(ouvreProgression('v', C).faits, { 'un-0': 2 });
});
test('sans rangement possible, la page s’en souvient le temps de la visite', () => {
  neuf(); plein = true; const P = ouvreProgression('v', C); P.note('un-0', 1); P.place({ chapitre: 'un' });
  assert.deepEqual(P.faits, { 'un-0': 1 }); assert.equal(P.point.chapitre, 'un'); assert.equal(R.size, 0);
});
test('deux onglets ouverts ne s’effacent pas', () => {
  neuf(); let vu = 0; const fin = new AbortController(), A = ouvreProgression('v', C, { surReponses: () => vu++, signal: fin.signal }), B = ouvreProgression('v', C);
  A.note('un-0', 1); B.note('deux-0', 2); assert.deepEqual(JSON.parse(R.get('v')), { 'un-0': 1, 'deux-0': 2 });
  for (const f of ecoutes) f({ key: 'v', newValue: R.get('v') }); assert.equal(vu, 1); assert.deepEqual(A.faits, { 'un-0': 1, 'deux-0': 2 });
  for (const f of ecoutes) { f({ key: 'autre', newValue: '{}' }); } assert.equal(vu, 1);
  fin.abort(); assert.equal(ecoutes.size, 1);
});
test('sans question de fin, ce sont les pauses du film qui font avancer l’élève', () => {
  assert.deepEqual(jalons(C), [['un-0', 'un-1'], ['deux-0'], ['trois-0']]);
  assert.deepEqual(jalons([{ id: 'a', questions: [{}], reflexions: [{}] }, { id: 'b', questions: [], reflexions: [{}] }]), [['a-0'], []]); // les leçons déjà en ligne gardent leur compte
  const S = [{ id: 'recit', duree: 30, questions: [], reflexions: [] }, { id: 'a', duree: 30, questions: [], reflexions: [{}, {}] }, { id: 'b', duree: 30, questions: [] }];
  assert.deepEqual(jalons(S), [[], ['a-p0', 'a-p1'], []]);
  neuf(); ouvreProgression('v', S).note('a-p1', 1); assert.deepEqual(ouvreProgression('v', S).faits, { 'a-p1': 1 });
  assert.equal(retrouvePosition(S, null, () => -1), null); // une première visite commence au début, pas à l'écran de fin
});
test('on reprend où l’on s’était arrêté, sans sauter une question restée sans réponse', () => {
  const ou = (faits, point) => retrouvePosition(C, point, n => C[n].questions.findIndex((_, i) => !faits[`${C[n].id}-${i}`])), tous = { 'un-0': 1, 'un-1': 1, 'deux-0': 1, 'trois-0': 1 }, un = { 'un-0': 1, 'un-1': 1 };
  assert.equal(ou({}, null), null);
  assert.deepEqual(ou({}, { chapitre: 'un', mode: 'film', temps: 12, duree: 30 }), { n: 0, temps: 12, mode: 'film' });
  assert.deepEqual(ou({}, { chapitre: 'un', mode: 'film', temps: 12, duree: 31 }), { n: 0, temps: 0, mode: 'film' }); // leçon refaite depuis
  assert.deepEqual(ou({}, { chapitre: 'un', mode: 'film', temps: 99 }), { n: 0, temps: 0, mode: 'film' });
  assert.deepEqual(ou({ 'un-0': 1 }, { chapitre: 'un', mode: 'question' }), { n: 0, mode: 'question', temps: 30, question: 1 });
  assert.deepEqual(ou(un, { chapitre: 'un', mode: 'question' }), { n: 1, temps: 0, mode: 'film' });
  assert.deepEqual(ou(un, { chapitre: 'trois', mode: 'film', temps: 3 }), { n: 1, temps: 0, mode: 'film' }); // le chapitre deux attend encore
  assert.deepEqual(ou(un, { chapitre: 'retire', mode: 'film', temps: 3 }), { n: 1, temps: 0, mode: 'film' });
  assert.deepEqual(ou(tous, { chapitre: 'deux', mode: 'film', temps: 3, duree: 40 }), { n: 1, temps: 3, mode: 'film' });
  assert.equal(ou(tous, { chapitre: 'un', mode: 'bilan' }).mode, 'bilan'); assert.equal(ou(tous, null).mode, 'bilan');
});
