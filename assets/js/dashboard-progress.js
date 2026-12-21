// ============================================================================
// dashboard-progress.js — Détection d'avancement réel des étapes de chapitre
// Module pur (sans effets de bord DOM dans la logique de décision) utilisé par
// wasm-host.js pour ne déclencher l'effet de progression que lorsqu'un progrès
// réel (état ou score/compteur) a augmenté.
// ============================================================================

export const STEP_RANK = Object.freeze({ '': 0, p: 1, d: 2 });

/**
 * Extrait la métrique numérique significative d'un sous-titre d'étape :
 *   - pourcentage (« En cours · 45 % », « Score 80 % », « النتيجة 75% »)
 *   - fraction (« 3/8 validés », « En cours · 2/10 », « 4/4 منجز »)
 *   - compteur simple (« 2 validés », « 2 منجز »)
 * Renvoie null si aucun indicateur numérique d'avancement n'est présent
 * (ex. « Rappel actif », « Chronométré · Offert », « En cours »).
 */
export function parseStepMetric(subtitle) {
  const text = String(subtitle || '').replace(/\u00a0/g, ' ').trim();
  if (!text) return null;

  // 1. Pourcentage (ex. "45 %", "80%", "100٪")
  const pctMatch = text.match(/(\d+(?:[.,]\d+)?)\s*[%٪]/);
  if (pctMatch) {
    const value = Number.parseFloat(pctMatch[1].replace(',', '.'));
    if (Number.isFinite(value)) return { kind: 'pct', value };
  }

  // 2. Fraction (ex. "3/8 validés", "2/10", "5 / 5")
  const ratioMatch = text.match(/(\d+)\s*\/\s*(\d+)/);
  if (ratioMatch) {
    const done = Number.parseInt(ratioMatch[1], 10);
    const total = Number.parseInt(ratioMatch[2], 10);
    if (Number.isFinite(done) && Number.isFinite(total) && total > 0) {
      return { kind: 'ratio', done, total, ratio: done / total };
    }
  }

  // 3. Compteur simple (ex. "2 validés", "3 منجز") — uniquement si suivi d'un mot d'accomplissement
  const countMatch = text.match(/(?:^|[\s·])(\d+)\s+(?:valid[ée]s?|termin[ée]s?|r[ée]ussis?|منجز)/i);
  if (countMatch) {
    const value = Number.parseInt(countMatch[1], 10);
    if (Number.isFinite(value)) return { kind: 'count', value };
  }

  return null;
}

/**
 * Normalise une entrée vue précédemment (nouveau format objet OU ancien format
 * chaîne "state|btn|small" stocké dans localStorage sous `mx:step-seen`).
 */
export function normalizeStepSnapshot(raw) {
  if (!raw) return null;
  if (typeof raw === 'string') {
    const parts = raw.split('|');
    const state = parts[0] || '';
    const sub = parts.slice(2).join('|');
    return {
      state,
      rank: STEP_RANK[state] ?? 0,
      metric: parseStepMetric(sub),
    };
  }
  if (typeof raw === 'object') {
    const state = typeof raw.state === 'string' ? raw.state : '';
    const rank = typeof raw.rank === 'number' ? raw.rank : (STEP_RANK[state] ?? 0);
    const metric = raw.metric !== undefined ? raw.metric : parseStepMetric(raw.subtitle || '');
    return { state, rank, metric };
  }
  return null;
}

/**
 * Construit un instantané normalisé à partir des attributs DOM d'une étape.
 */
export function buildStepSnapshot(state, subtitle) {
  const s = typeof state === 'string' ? state : '';
  return {
    state: s,
    rank: STEP_RANK[s] ?? 0,
    metric: parseStepMetric(subtitle),
  };
}

/**
 * Retourne true UNIQUEMENT si l'étape a réellement progressé par rapport à
 * l'instantané précédent :
 *   - premier affichage (prev == null) -> false (jamais d'effet au chargement)
 *   - changement de langue / libellé sans hausse de rang ni de métrique -> false
 *   - régression ou rappel de révision (« d » -> « p », ou score en baisse) -> false
 *   - passage à un rang supérieur (« » -> « p », « p » -> « d », « » -> « d ») -> true
 *   - même rang > 0 avec hausse numérique stricte (%, fraction ou compteur) -> true
 */
export function hasRealStepAdvancement(prevRaw, nextRaw) {
  const prev = normalizeStepSnapshot(prevRaw);
  const next = normalizeStepSnapshot(nextRaw);
  if (!prev || !next) return false;

  if (next.rank > prev.rank) return true;
  if (next.rank < prev.rank) return false;
  if (next.rank === 0) return false;

  const pm = prev.metric;
  const nm = next.metric;
  if (!nm) return false;

  if (!pm) {
    // Ex. "En cours" (sans chiffre) -> "1/6 validé" ou "25 %"
    if (nm.kind === 'pct') return nm.value > 0;
    if (nm.kind === 'ratio') return nm.done > 0;
    if (nm.kind === 'count') return nm.value > 0;
    return false;
  }

  if (pm.kind === 'pct' && nm.kind === 'pct') {
    return nm.value > pm.value;
  }
  if (pm.kind === 'ratio' && nm.kind === 'ratio') {
    return nm.done > pm.done || nm.ratio > pm.ratio;
  }
  if (pm.kind === 'count' && nm.kind === 'count') {
    return nm.value > pm.value;
  }
  if (pm.kind === 'count' && nm.kind === 'ratio') {
    return nm.done > pm.value;
  }
  if (pm.kind === 'ratio' && nm.kind === 'pct') {
    // Passage d'une tentative en cours ("En cours · 4/10") à un score soumis ("Score 50 %")
    return nm.value > pm.ratio * 100;
  }

  return false;
}

/**
 * Évalue un lot d'étapes du tableau de bord face au dictionnaire `seenMap`,
 * retourne les clés ayant réellement progressé et le nouveau dictionnaire borné.
 */
export function evaluateStepBatch(seenMap, entries, maxEntries = 400) {
  const nextSeen = { ...(seenMap && typeof seenMap === 'object' ? seenMap : {}) };
  const advancedKeys = [];

  for (const entry of entries) {
    if (!entry || !entry.key) continue;
    const prev = nextSeen[entry.key];
    const snap = buildStepSnapshot(entry.state, entry.subtitle);
    nextSeen[entry.key] = snap;
    if (prev !== undefined && hasRealStepAdvancement(prev, snap)) {
      advancedKeys.push(entry.key);
    }
  }

  const keys = Object.keys(nextSeen);
  if (keys.length > maxEntries) {
    for (const k of keys.slice(0, keys.length - maxEntries)) {
      delete nextSeen[k];
    }
  }

  return { advancedKeys, nextSeen };
}
