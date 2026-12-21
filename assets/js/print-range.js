/**
 * Réduction des formules trop larges pour leur colonne, à l'écran et sur la feuille.
 */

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
