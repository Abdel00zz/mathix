// Collecte pour les points d'étude (P1) : la fusion serveur ne perd ni n'écrase rien.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mergeProgress } from '../api/_crdt.js';

const K = 'c::ch';

test('quiz : détail de l’essai conservé, réussites unies par fichier', () => {
  const a = { [K]: {
    answeredPct: 100,
    okIds: { quiz: ['q1', 'q2'] },
    koIds: { quiz: ['q3'] },
    history: [{ at: 10, score: 2, total: 3, pct: 66, durationSec: 40, quiz: 'quiz', byDiff: { f: [1, 1], m: [1, 1], d: [0, 1] }, hints: 1 }],
  } };
  const b = { [K]: {
    answeredPct: 100,
    okIds: { quiz: ['q3'], diag: ['q1'] },
    history: [{ at: 20, score: 1, total: 1, pct: 100, durationSec: 9, quiz: 'quiz', retry: true, byDiff: { d: [1, 1] } }],
  } };
  const ab = mergeProgress('progress-quiz', a, b)[K];
  const ba = mergeProgress('progress-quiz', b, a)[K];
  assert.deepEqual(ab.okIds, { quiz: ['q1', 'q2', 'q3'], diag: ['q1'] });
  assert.deepEqual(ab.okIds.quiz, ba.okIds.quiz);
  assert.deepEqual(ab.koIds, { quiz: ['q3'] });
  assert.equal(ab.history.length, 2);
  assert.deepEqual(ab.history[0].byDiff, { f: [1, 1], m: [1, 1], d: [0, 1] });
  assert.equal(ab.history[0].hints, 1);
  assert.equal(ab.history[1].retry, true);
});

test('quiz : les certitudes de l’essai sont gardées, bornées, et facultatives', () => {
  const essai = (at, cal) => ({ at, score: 1, total: 2, pct: 50, cal });
  const a = { [K]: { history: [essai(1, [[0, 1], [1, 1], [9, 4]]), essai(2, [[0, 0], [0, 0], [0, 0]]), essai(3, 'bad')] } };
  const h = Object.fromEntries(mergeProgress('progress-quiz', a, {})[K].history.map(e => [e.at, e.cal]));
  assert.deepEqual(h, { 1: [[0, 1], [1, 1], [4, 4]], 2: undefined, 3: undefined });
});

test('quiz : byDiff mal formé ou incohérent est borné', () => {
  const a = { [K]: { history: [{ at: 1, score: 1, total: 1, pct: 100, byDiff: { f: [9, 2], x: [1, 1], m: 'bad' } }] } };
  const h = mergeProgress('progress-quiz', {}, a)[K].history[0];
  assert.deepEqual(h.byDiff, { f: [2, 2] });
});

test('exercices : historique d’auto-évaluation uni, quel que soit l’appareil le plus récent', () => {
  const a = { [K]: { exercises: { e1: { evaluated: 'hard', lastActiveAt: 100, history: [{ at: 100, ev: 'hard', sec: 300 }] } } } };
  const b = { [K]: { exercises: { e1: { evaluated: 'easy', lastActiveAt: 900, history: [{ at: 900, ev: 'easy', sec: 600 }] } } } };
  const ab = mergeProgress('progress-exercises', a, b)[K].exercises.e1;
  const ba = mergeProgress('progress-exercises', b, a)[K].exercises.e1;
  assert.equal(ab.evaluated, 'easy');
  assert.deepEqual(ab.history.map((h) => h.ev), ['hard', 'easy']);
  assert.deepEqual(ba.history, ab.history);
});

test('épreuves : séances unies par début, exercices évalués cumulés', () => {
  const a = { 'c::exam-x': { exercises: {}, sessions: [{ start: 5, end: 50, sec: 40, evals: ['x1'], hints: 0 }] } };
  const b = { 'c::exam-x': { exercises: {}, sessions: [{ start: 5, end: 90, sec: 80, evals: ['x2'], hints: 2 }, { start: 200, end: 260, sec: 50, evals: ['x1'], hints: 0, theme: true }] } };
  const s = mergeProgress('progress-exercises', a, b)['c::exam-x'].sessions;
  assert.equal(s.length, 2);
  assert.deepEqual(s[0].evals, ['x1', 'x2']);
  assert.equal(s[0].end, 90);
  assert.equal(s[0].hints, 2);
  assert.equal(s[1].theme, true);
  const m = mergeProgress('progress-exercises', a, b);
  assert.deepEqual(mergeProgress('progress-exercises', m, m), m, 'idempotente');
  assert.deepEqual(mergeProgress('progress-exercises', b, a)['c::exam-x'].sessions, s, 'commutative');
});

test('données anciennes (sans détail) : fusion inchangée', () => {
  const a = { [K]: { answeredPct: 50, history: [{ at: 1, score: 1, total: 2, pct: 50 }] } };
  const m = mergeProgress('progress-quiz', a, {})[K];
  assert.equal(m.okIds, undefined);
  assert.equal(m.history[0].byDiff, undefined);
});
