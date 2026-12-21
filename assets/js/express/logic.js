/* ==========================================================================
   Logique pure du lecteur « Révision express » (sans dépendance DOM).
   Testée unitairement par tests/express_ui_motion.test.mjs.
   ========================================================================== */

const SUPERSCRIPTS = {
  '0': '⁰', '1': '¹', '2': '²', '3': '³', '4': '⁴',
  '5': '⁵', '6': '⁶', '7': '⁷', '8': '⁸', '9': '⁹',
  '+': '⁺', '-': '⁻', 'n': 'ⁿ', 'i': 'ⁱ', 'r': 'ʳ',
};

const SUBSCRIPTS = {
  '0': '₀', '1': '₁', '2': '₂', '3': '₃', '4': '₄',
  '5': '₅', '6': '₆', '7': '₇', '8': '₈', '9': '₉',
  '+': '₊', '-': '₋', 'n': 'ₙ', 'k': 'ₖ', 'i': 'ᵢ',
};

const BLACKBOARD = {
  C: 'ℂ', R: 'ℝ', Z: 'ℤ', N: 'ℕ', Q: 'ℚ', K: '𝕂',
};

function toScript(str, table, fallbackPrefix) {
  const chars = [...str];
  if (chars.length > 0 && chars.every((c) => table[c])) {
    return chars.map((c) => table[c]).join('');
  }
  return fallbackPrefix + str;
}

function convertMathSegment(tex, fullContext, segIndex) {
  let s = String(tex || '').trim();
  if (!s) return '';

  // Ensembles usuels notés en lettre seule dans les titres courts (« dans $Z$ », « L'ensemble $C$ »)
  if (/^[CRZNQ]$/.test(s)) {
    const before = fullContext.slice(Math.max(0, segIndex - 20), segIndex);
    if (/(?:dans|ensemble|sur|de)\s*$/i.test(before)) {
      return BLACKBOARD[s] || s;
    }
  }

  // \mathbb{X}
  s = s.replace(/\\mathbb\s*\{([A-Z])\}/g, (_, ch) => BLACKBOARD[ch] || ch);
  s = s.replace(/\\mathbb\s+([A-Z])/g, (_, ch) => BLACKBOARD[ch] || ch);

  // \overline{x} ou \overline…
  s = s.replace(/\\overline\s*\{([^{}]+)\}/g, (_, inner) => (inner.length === 1 ? inner + '\u0304' : inner + '̄'));
  s = s.replace(/\\overline\s*([a-zA-Z])/g, (_, ch) => ch + '\u0304');
  s = s.replace(/\\overline/g, 'z̄');

  // \vec{u}
  s = s.replace(/\\vec\s*\{([^{}]+)\}/g, (_, inner) => inner + '\u20D7');
  s = s.replace(/\\vec\s+([a-zA-Z])/g, (_, ch) => ch + '\u20D7');

  // \frac{a}{b}
  s = s.replace(/\\frac\s*\{([^{}]+)\}\s*\{([^{}]+)\}/g, '$1/$2');

  // \sqrt{x}
  s = s.replace(/\\sqrt\s*\{([^{}]+)\}/g, '√($1)');
  s = s.replace(/\\sqrt\s+([a-zA-Z0-9])/g, '√$1');

  // \text{...}, \mathrm{...}, \operatorname{...}
  s = s.replace(/\\(?:text|mathrm|operatorname|mathbf|mathit)\s*\{([^{}]*)\}/g, '$1');

  // Commandes mathématiques courantes
  const cmds = [
    [/\\mapsto\b/g, '↦'],
    [/\\iff\b/g, '⟺'],
    [/\\implies\b/g, '⟹'],
    [/\\rightarrow\b|\\to\b/g, '→'],
    [/\\leftarrow\b/g, '←'],
    [/\\times\b/g, '×'],
    [/\\cdot\b/g, '·'],
    [/\\pm\b/g, '±'],
    [/\\leq?\b|\\leqslant\b/g, '≤'],
    [/\\geq?\b|\\geqslant\b/g, '≥'],
    [/\\neq?\b/g, '≠'],
    [/\\equiv\b/g, '≡'],
    [/\\approx\b/g, '≈'],
    [/\\infty\b/g, '∞'],
    [/\\pi\b/g, 'π'],
    [/\\theta\b/g, 'θ'],
    [/\\alpha\b/g, 'α'],
    [/\\beta\b/g, 'β'],
    [/\\Delta\b/g, 'Δ'],
    [/\\Sigma\b/g, 'Σ'],
    [/\\in\b/g, '∈'],
    [/\\subset\b/g, '⊂'],
    [/\\cup\b/g, '∪'],
    [/\\cap\b/g, '∩'],
    [/\\ldots\b|\\dots\b|\\cdots\b/g, '…'],
    [/\\(ln|log|exp|cos|sin|tan|arctan|Arctan|arcsin|arccos|lim|det|arg|Re|Im)\b/g, '$1'],
    [/\\left|\\right/g, ''],
    [/\\[,;:! ]/g, ' '],
  ];
  for (const [re, rep] of cmds) s = s.replace(re, rep);

  // Exposants et indices : ^{...}, ^x, _{...}, _x
  s = s.replace(/\^\{([^{}]+)\}/g, (_, g) => toScript(g.trim(), SUPERSCRIPTS, '^'));
  s = s.replace(/\^([0-9nir+-])/g, (_, ch) => SUPERSCRIPTS[ch] || '^' + ch);
  s = s.replace(/_\{([^{}]+)\}/g, (_, g) => toScript(g.trim(), SUBSCRIPTS, '_'));
  s = s.replace(/_([0-9nki+-])/g, (_, ch) => SUBSCRIPTS[ch] || '_' + ch);

  // Nettoie les accolades et éventuelles commandes résiduelles
  s = s.replace(/\\[a-zA-Z]+/g, '');
  s = s.replace(/[{}]/g, '');
  s = s.replace(/\s+/g, ' ').trim();
  return s;
}

/**
 * Transforme un titre court pouvant contenir des délimiteurs `$…$` en texte simple
 * propre pour la barre de lecture, le titre de fenêtre et le partage.
 */
export function plainMathTitle(raw) {
  const input = String(raw ?? '').trim();
  if (!input) return '';
  let out = '';
  let i = 0;
  while (i < input.length) {
    if (input[i] === '$') {
      const end = input.indexOf('$', i + 1);
      if (end > i) {
        out += convertMathSegment(input.slice(i + 1, end), input, i);
        i = end + 1;
        continue;
      }
      // Dollar isolé (titre tronqué) : on convertit le reste sans afficher le `$`
      out += convertMathSegment(input.slice(i + 1), input, i);
      break;
    }
    out += input[i++];
  }
  return out
    .replace(/\\textbf\s*\{([^{}]*)\}/g, '$1')
    .replace(/\\emph\s*\{([^{}]*)\}/g, '$1')
    .replace(/\$/g, '')
    .replace(/\s+/g, ' ')
    .replace(/\s+([.,;:!?])/g, '$1')
    .trim();
}

/**
 * Classe le composant « Point de départ / Objectif » selon les textes réellement présents.
 * @returns {'both' | 'dep-only' | 'obj-only' | 'none'}
 */
export function classifyTrajet(depText, objText) {
  const clean = (t) => String(t ?? '').replace(/[\u00a0\u200b\u200c\ufeff]/g, ' ').trim();
  const hasDep = clean(depText).length > 0;
  const hasObj = clean(objText).length > 0;
  if (hasDep && hasObj) return 'both';
  if (hasDep) return 'dep-only';
  if (hasObj) return 'obj-only';
  return 'none';
}

/**
 * Construit une clé localStorage isolée par profil élève et par fiche.
 */
export function profileStorageKey(sheet, profileId) {
  const safeSheet = String(sheet ?? '').trim();
  const rawPid = String(profileId ?? '').trim();
  const safePid = rawPid ? rawPid.replace(/[^a-zA-Z0-9._@-]/g, '_').slice(0, 64) : 'anon';
  return `xp:${safePid}:${safeSheet}`;
}

/**
 * Détermine l'état enregistré pour un trou révélé :
 * - 1 = trouvé par l'élève (uniquement sur un trou `choix` réussi sans révélation)
 * - 2 = réponse consultée (trou `clic`, ou bouton explicite « Voir la réponse »)
 */
export function resolveBlankOutcome(mode, explicitViewed = false) {
  if (mode === 'clic' || explicitViewed) return 2;
  return 1;
}

/**
 * Calcule l'état des commandes d'une correction pas à pas.
 * - Supprime le compteur « 1 / 1 » et la flèche Précédent pour les corrections à une étape.
 * - Ne déclenche jamais une révélation involontaire au second clic sur l'action principale.
 */
export function nextCorrectionAction({ stepIndex, totalSteps, hasPendingBlank, pendingMode }) {
  const total = Math.max(1, Number(totalSteps) || 1);
  const current = Math.max(1, Math.min(total, Number(stepIndex) || 1));
  const isSingleStep = total === 1;
  const showPrev = !isSingleStep;
  const prevDisabled = current <= 1;
  const showCounter = !isSingleStep;
  const counterText = isSingleStep ? '' : `Étape ${current} sur ${total}`;

  if (hasPendingBlank) {
    if (pendingMode === 'clic') {
      return {
        isSingleStep,
        showPrev,
        prevDisabled,
        showCounter,
        counterText,
        action: 'reveal-clic',
        label: 'Voir la réponse',
        showExplicitReveal: false,
        isFinish: false,
      };
    }
    return {
      isSingleStep,
      showPrev,
      prevDisabled,
      showCounter,
      counterText,
      action: 'choose',
      label: 'Choisir une réponse',
      showExplicitReveal: true,
      isFinish: false,
    };
  }

  if (current >= total) {
    return {
      isSingleStep,
      showPrev,
      prevDisabled,
      showCounter,
      counterText,
      action: 'finish',
      label: 'Terminer la correction',
      showExplicitReveal: false,
      isFinish: true,
    };
  }

  return {
    isSingleStep,
    showPrev,
    prevDisabled,
    showCounter,
    counterText,
    action: 'next',
    label: 'Étape suivante',
    showExplicitReveal: false,
    isFinish: false,
  };
}

/**
 * Calcule la position d'une bulle (choix ou définition) dans la zone réellement visible.
 * Si elle ne tient ni au-dessus ni au-dessous du trou/terme, bascule en panneau bas (`sheet`).
 */
export function computePopoverPlacement(anchorRect, popSize, viewport, opts = {}) {
  const margin = opts.margin ?? 12;
  const gap = opts.gap ?? 10;
  const safeTop = opts.safeTop ?? 60;
  const safeBottom = opts.safeBottom ?? 12;

  const vw = Math.max(240, Number(viewport?.width) || 375);
  const vh = Math.max(240, Number(viewport?.height) || 667);
  const pw = Math.min(Number(popSize?.width) || 280, vw - margin * 2);
  const ph = Math.max(44, Number(popSize?.height) || 80);

  const availBelow = vh - safeBottom - (anchorRect.bottom + gap);
  const availAbove = anchorRect.top - gap - (safeTop + margin);

  const left = Math.round(
    Math.max(margin, Math.min(anchorRect.left + anchorRect.width / 2 - pw / 2, vw - pw - margin)),
  );

  // Sur très petit écran si la bulle prend plus de 42% de la hauteur ou ne tient ni dessus ni dessous -> panneau bas
  if (availBelow >= ph) {
    return { mode: 'popover', placement: 'bottom', left, top: Math.round(anchorRect.bottom + gap) };
  }
  if (availAbove >= ph) {
    return { mode: 'popover', placement: 'top', left, top: Math.round(anchorRect.top - gap - ph) };
  }
  return { mode: 'sheet', placement: 'sheet', left: margin, top: null };
}

/**
 * Garde de séquence pour les transitions de section : empêche une transition interrompue
 * de nettoyer les classes ou l'état d'une transition plus récente.
 */
export function createTransitionGuard() {
  let seq = 0;
  return {
    next() {
      seq += 1;
      return seq;
    },
    isCurrent(token) {
      return token === seq;
    },
    current() {
      return seq;
    },
  };
}
