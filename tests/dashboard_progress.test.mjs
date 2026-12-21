import test from 'node:test';
import assert from 'node:assert/strict';
import {
  parseStepMetric,
  normalizeStepSnapshot,
  buildStepSnapshot,
  hasRealStepAdvancement,
  evaluateStepBatch,
} from '../assets/js/dashboard-progress.js';

test('parseStepMetric extracts percentages, ratios, counts, and ignores static labels', () => {
  assert.deepEqual(parseStepMetric('En cours · 45 %'), { kind: 'pct', value: 45 });
  assert.deepEqual(parseStepMetric('النتيجة 80%'), { kind: 'pct', value: 80 });
  assert.deepEqual(parseStepMetric('3/8 validés'), { kind: 'ratio', done: 3, total: 8, ratio: 3 / 8 });
  assert.deepEqual(parseStepMetric('قيد الإنجاز · 2/10'), { kind: 'ratio', done: 2, total: 10, ratio: 0.2 });
  assert.deepEqual(parseStepMetric('2 validés'), { kind: 'count', value: 2 });
  assert.equal(parseStepMetric('Rappel actif · Offert'), null);
  assert.equal(parseStepMetric('Chronométré'), null);
  assert.equal(parseStepMetric('قيد الإنجاز'), null);
});

test('hasRealStepAdvancement never triggers on initial load, unchanged state, language switch, or guest/auth label change', () => {
  const initial = buildStepSnapshot('', 'Rappel actif · Offert');
  assert.equal(hasRealStepAdvancement(null, initial), false);
  assert.equal(hasRealStepAdvancement(undefined, initial), false);

  // Guest -> authenticated label change at 0%
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('', 'Rappel actif · Offert'),
      buildStepSnapshot('', 'Rappel actif')
    ),
    false
  );

  // FR -> AR language switch with identical progress
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('p', 'En cours · 45 %'),
      buildStepSnapshot('p', 'قيد القراءة · 45%')
    ),
    false
  );
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('d', 'Score 80 %'),
      buildStepSnapshot('d', 'النتيجة 80%')
    ),
    false
  );
});

test('hasRealStepAdvancement triggers strictly on real forward progress and ignores regressions', () => {
  // Rank increase: '' -> 'p' -> 'd'
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('', 'Rappel actif'),
      buildStepSnapshot('p', 'En cours · 25 %')
    ),
    true
  );
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('p', 'En cours · 60 %'),
      buildStepSnapshot('d', 'Lu · 85 %')
    ),
    true
  );

  // Same rank ('p') with real numeric increase
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('p', 'En cours · 25 %'),
      buildStepSnapshot('p', 'En cours · 55 %')
    ),
    true
  );
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('p', '1/6 validé'),
      buildStepSnapshot('p', '2/6 validés')
    ),
    true
  );
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('p', 'En cours'),
      buildStepSnapshot('p', '1/6 validé')
    ),
    true
  );

  // Regression or spaced-repetition reactivation must NOT trigger
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('d', 'Score 80 %'),
      buildStepSnapshot('p', 'Score 80 % · à réactiver')
    ),
    false
  );
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('p', 'Score 50 %'),
      buildStepSnapshot('p', 'Score 40 %')
    ),
    false
  );
  assert.equal(
    hasRealStepAdvancement(
      buildStepSnapshot('p', '3/6 validés'),
      buildStepSnapshot('p', '3/6 validés')
    ),
    false
  );
});

test('normalizeStepSnapshot migrates legacy localStorage string format without false positives', () => {
  const legacy = 'p|Continuer|En cours · 40 %';
  assert.deepEqual(normalizeStepSnapshot(legacy), {
    state: 'p',
    rank: 1,
    metric: { kind: 'pct', value: 40 },
  });
  // Same progress after migration -> false
  assert.equal(
    hasRealStepAdvancement(legacy, buildStepSnapshot('p', 'En cours · 40 %')),
    false
  );
  // Real gain after migration -> true
  assert.equal(
    hasRealStepAdvancement(legacy, buildStepSnapshot('p', 'En cours · 65 %')),
    true
  );
});

test('evaluateStepBatch tracks multiple steps cleanly and reports only genuinely advanced keys', () => {
  const first = evaluateStepBatch({}, [
    { key: '#/eleve/c/revision/ch1/f', state: 'p', subtitle: 'En cours · 30 %' },
    { key: '#/eleve/c/quiz/ch1/q', state: '', subtitle: 'Chronométré' },
  ]);
  assert.deepEqual(first.advancedKeys, []);

  // Re-render with identical progress or language switch -> none advanced
  const second = evaluateStepBatch(first.nextSeen, [
    { key: '#/eleve/c/revision/ch1/f', state: 'p', subtitle: 'قيد القراءة · 30%' },
    { key: '#/eleve/c/quiz/ch1/q', state: '', subtitle: 'اختبار مؤقت' },
  ]);
  assert.deepEqual(second.advancedKeys, []);

  // Revision advances to 85% (done), quiz still not started -> only revision advances
  const third = evaluateStepBatch(second.nextSeen, [
    { key: '#/eleve/c/revision/ch1/f', state: 'd', subtitle: 'Lu · 85 %' },
    { key: '#/eleve/c/quiz/ch1/q', state: '', subtitle: 'Chronométré' },
  ]);
  assert.deepEqual(third.advancedKeys, ['#/eleve/c/revision/ch1/f']);
});
