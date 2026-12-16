import test from 'node:test';
import assert from 'node:assert/strict';
import { mergeProgress, mergeSignals } from '../api/_crdt.js';

const KEY = '2eme-bac-sc-math::limites-continuite';
const SHEET = 'data/2eme-bac-sc-math/limites-continuite/revisions/fiche_limites_continuite_cours.json';
const sig = {
  activeSec: 10, blankQuality: { b1: 0.8 }, blanksTotal: 66, focusBlocks: [], manualDone: false,
  openedBlocks: [2, 0], scrollPct: 4, visitedSections: [1],
};

test('révision : le serveur conserve les signaux envoyés par le poste', () => {
  const sent = { [KEY]: { blanks: {}, lastActiveAt: 5, sheets: { [SHEET]: 4 }, signals: { [SHEET]: sig } } };
  const stored = mergeProgress('progress-revision', {}, sent);
  assert.ok(stored[KEY].signals?.[SHEET], 'les signaux ne doivent pas être perdus');
  assert.deepEqual(stored[KEY].signals[SHEET].openedBlocks, [0, 2]);
  // Renvoyer la même valeur ne change plus rien : plus de boucle d'envois.
  assert.deepEqual(mergeProgress('progress-revision', stored, sent), stored);
});

test('révision : signaux fusionnés de façon monotone', () => {
  const m = mergeSignals(sig, { activeSec: 4, scrollPct: 30, openedBlocks: [5], blankQuality: { b1: 0.5, b2: 2 }, manualDone: true });
  assert.equal(m.activeSec, 10);
  assert.equal(m.scrollPct, 30);
  assert.deepEqual(m.openedBlocks, [0, 2, 5]);
  assert.deepEqual(m.blankQuality, { b1: 0.8, b2: 1 });
  assert.equal(m.manualDone, true);
  assert.equal(m.blanksTotal, 66);
  assert.deepEqual(mergeSignals(m, m), m, 'idempotente');
});
