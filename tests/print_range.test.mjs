import test from 'node:test';
import assert from 'node:assert/strict';

import { computeFormulaFitRatio } from '../assets/js/print-range.js';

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
