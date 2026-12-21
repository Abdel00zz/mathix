import test from 'node:test';
import assert from 'node:assert/strict';

import {
  parseExerciseRange,
  formatPointsFr,
  parsePointsLabel,
  computeFormulaFitRatio,
} from '../assets/js/print-range.js';

test('parseExerciseRange returns all available exercises when input is empty or whitespace', () => {
  const res = parseExerciseRange('   ', [1, 2, 3, 4, 5]);
  assert.equal(res.active, false);
  assert.equal(res.valid, true);
  assert.deepEqual(res.selected, [1, 2, 3, 4, 5]);
  assert.deepEqual(res.invalidTokens, []);
  assert.deepEqual(res.missingNums, []);
});

test('parseExerciseRange parses comma lists and hyphen ranges like 1, 3, 5-7', () => {
  const res = parseExerciseRange('1, 3, 5-7', [1, 2, 3, 4, 5, 6, 7, 8]);
  assert.equal(res.active, true);
  assert.equal(res.valid, true);
  assert.deepEqual(res.selected, [1, 3, 5, 6, 7]);
  assert.deepEqual(res.invalidTokens, []);
  assert.deepEqual(res.missingNums, []);
});

test('parseExerciseRange supports reversed ranges, spaces around hyphens, en-dashes, and semicolons', () => {
  const res = parseExerciseRange(' 7 - 5 ; 2–3 ; 1 ', [1, 2, 3, 4, 5, 6, 7]);
  assert.equal(res.valid, true);
  assert.deepEqual(res.selected, [1, 2, 3, 5, 6, 7]);
});

test('parseExerciseRange deduplicates overlapping ranges and preserves series order', () => {
  const res = parseExerciseRange('4-6, 2, 5, 1-3', [1, 2, 3, 4, 5, 6]);
  assert.equal(res.valid, true);
  assert.deepEqual(res.selected, [1, 2, 3, 4, 5, 6]);
});

test('parseExerciseRange reports out-of-range numbers and handles non-contiguous exercise numbers', () => {
  const res = parseExerciseRange('2, 6, 9', [2, 4, 6]);
  assert.equal(res.valid, true);
  assert.deepEqual(res.selected, [2, 6]);
  assert.deepEqual(res.missingNums, [9]);
});

test('parseExerciseRange reports invalid tokens and rejects empty matches', () => {
  const bad = parseExerciseRange('1, abc, 0, 3-4', [1, 2, 3, 4]);
  assert.equal(bad.valid, false);
  assert.deepEqual(bad.invalidTokens, ['abc', '0']);
  assert.deepEqual(bad.selected, [1, 3, 4]);

  const emptyMatch = parseExerciseRange('9-12', [1, 2, 3]);
  assert.equal(emptyMatch.valid, false);
  assert.deepEqual(emptyMatch.selected, []);
  assert.deepEqual(emptyMatch.missingNums, [9, 10, 11, 12]);
});

test('formatPointsFr and parsePointsLabel stay consistent with French barème display', () => {
  assert.equal(formatPointsFr(1), '1 pt');
  assert.equal(formatPointsFr(1.5), '1,5 pt');
  assert.equal(formatPointsFr(4), '4 pts');
  assert.equal(formatPointsFr(12.25), '12,25 pts');
  assert.equal(parsePointsLabel('3,5 pts'), 3.5);
  assert.equal(parsePointsLabel('4 pts'), 4);
  assert.equal(parsePointsLabel(''), 0);
});

test('computeFormulaFitRatio scales wide formulas cleanly on screen and in 1-col / 2-col print', () => {
  // Fits naturally
  const ok = computeFormulaFitRatio({ availWidth: 600, naturalWidth: 420, isPrint: false });
  assert.deepEqual(ok, { ratio: 1, fitted: false, overflows: false });

  // Wide on mobile screen -> scales cleanly without overflow
  const screenFit = computeFormulaFitRatio({ availWidth: 340, naturalWidth: 500, isPrint: false });
  assert.equal(screenFit.fitted, true);
  assert.equal(screenFit.overflows, false);
  assert.ok(screenFit.ratio > 0.65 && screenFit.ratio < 0.70);

  // Ultra-wide on tiny mobile screen -> clamps at 0.55 and flags horizontal pan fallback
  const screenOverflow = computeFormulaFitRatio({ availWidth: 320, naturalWidth: 900, isPrint: false });
  assert.equal(screenOverflow.ratio, 0.55);
  assert.equal(screenOverflow.fitted, true);
  assert.equal(screenOverflow.overflows, true);

  // 2-column A4 print allows scaling down to 0.44 and never flags scroll overflow
  const print2Col = computeFormulaFitRatio({ availWidth: 320, naturalWidth: 680, isPrint: true, columns: 2 });
  assert.equal(print2Col.fitted, true);
  assert.equal(print2Col.overflows, false);
  assert.ok(print2Col.ratio >= 0.44 && print2Col.ratio <= 0.48);
});
