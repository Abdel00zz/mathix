/**
 * Pure utilities for Print Studio exercise range selection (`1, 3, 5-7`)
 * and mathematical display formula auto-scaling across screen and A4 print.
 */

const MAX_RANGE_SPAN = 500;

/**
 * Parse a French/international exercise selection string such as `"1, 3, 5-7"`.
 *
 * @param {string} raw
 * @param {number[]} [availableNums]
 * @returns {{
 *   active: boolean,
 *   selected: number[],
 *   selectedSet: Set<number>,
 *   invalidTokens: string[],
 *   missingNums: number[],
 *   valid: boolean,
 * }}
 */
export function parseExerciseRange(raw, availableNums = []) {
  const available = Array.isArray(availableNums)
    ? availableNums.map((n) => Number(n)).filter((n) => Number.isInteger(n) && n > 0)
    : [];
  const availableSet = new Set(available);
  const input = String(raw ?? '').trim();

  if (!input) {
    return {
      active: false,
      selected: available.slice(),
      selectedSet: new Set(available),
      invalidTokens: [],
      missingNums: [],
      valid: true,
    };
  }

  // Normalize spaces around dashes (including en-dash / em-dash) so "5 - 7" stays one range token.
  const normalized = input.replace(/\s*[-–—]\s*/g, '-');
  const tokens = normalized
    .split(/[,;،\s]+/)
    .map((t) => t.trim())
    .filter(Boolean);

  const requested = new Set();
  const invalidTokens = [];

  for (const tok of tokens) {
    if (/^\d+$/.test(tok)) {
      const n = Number.parseInt(tok, 10);
      if (n >= 1) requested.add(n);
      else invalidTokens.push(tok);
      continue;
    }
    const rangeMatch = /^(\d+)-(\d+)$/.exec(tok);
    if (rangeMatch) {
      const a = Number.parseInt(rangeMatch[1], 10);
      const b = Number.parseInt(rangeMatch[2], 10);
      if (a < 1 || b < 1) {
        invalidTokens.push(tok);
        continue;
      }
      const lo = Math.min(a, b);
      const hi = Math.max(a, b);
      if (hi - lo > MAX_RANGE_SPAN) {
        invalidTokens.push(tok);
        continue;
      }
      for (let k = lo; k <= hi; k += 1) {
        requested.add(k);
      }
      continue;
    }
    invalidTokens.push(tok);
  }

  let selected;
  const missingNums = [];

  if (available.length > 0) {
    selected = available.filter((n) => requested.has(n));
    for (const n of requested) {
      if (!availableSet.has(n)) missingNums.push(n);
    }
    missingNums.sort((a, b) => a - b);
  } else {
    selected = Array.from(requested).sort((a, b) => a - b);
  }

  return {
    active: true,
    selected,
    selectedSet: new Set(selected),
    invalidTokens,
    missingNums,
    valid: invalidTokens.length === 0 && selected.length > 0,
  };
}

/**
 * Format exercise points in French notation matching the Rust print engine (`fmt_points`).
 *
 * @param {number} pts
 * @returns {string}
 */
export function formatPointsFr(pts) {
  const value = Number(pts);
  if (!Number.isFinite(value) || value <= 0) return '';
  const unit = value < 2.0 - 1e-6 ? 'pt' : 'pts';
  if (Math.abs(value - Math.round(value)) < 1e-6) {
    return `${Math.round(value)} ${unit}`;
  }
  const str = value.toFixed(2).replace(/0+$/, '').replace(/\.$/, '').replace('.', ',');
  return `${str} ${unit}`;
}

/**
 * Parse a displayed points label like `"3,5 pts"` or `"4 pts"` into a finite number.
 *
 * @param {string} text
 * @returns {number}
 */
export function parsePointsLabel(text) {
  const m = /(\d+(?:[.,]\d+)?)/.exec(String(text || ''));
  if (!m) return 0;
  const n = Number.parseFloat(m[1].replace(',', '.'));
  return Number.isFinite(n) && n > 0 ? n : 0;
}

/**
 * Compute clean display formula auto-scaling ratio and overflow state.
 *
 * @param {{ availWidth: number, naturalWidth: number, isPrint?: boolean, columns?: number }} opts
 * @returns {{ ratio: number, fitted: boolean, overflows: boolean }}
 */
export function computeFormulaFitRatio({ availWidth, naturalWidth, isPrint = false, columns = 1 } = {}) {
  const avail = Number(availWidth) || 0;
  const natural = Number(naturalWidth) || 0;
  const gutter = isPrint ? 4 : 6;
  const usable = avail - gutter;

  if (usable <= 40 || natural <= usable) {
    return { ratio: 1, fitted: false, overflows: false };
  }

  const minScale = isPrint ? (columns >= 2 ? 0.44 : 0.48) : 0.55;
  const raw = usable / natural;
  const clamped = Math.max(minScale, Math.min(1, raw));
  const ratio = Number(clamped.toFixed(3));
  const fitted = ratio < 0.995;
  const overflows = !isPrint && natural * ratio > usable + 2;

  return { ratio, fitted, overflows };
}
