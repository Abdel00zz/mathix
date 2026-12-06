/**
 * Editorial bilingual creator colophon appended at the bottom of the Help modal.
 * Pure helper module so rendering & language detection are unit-testable.
 */

export const CREATOR_LATIN = 'Boudouh Abdelmalek';
export const CREATOR_ARABIC = 'بدوح عبدالمالك';

/**
 * Detect whether a modal effect payload represents the Help modal.
 * @param {{ body?: string, title?: string }} effect
 * @returns {boolean}
 */
export function isHelpModalEffect(effect) {
  if (!effect || typeof effect.body !== 'string') return false;
  return effect.body.includes('name="help-faq"');
}

/**
 * Determine whether Arabic mode is active for the Help modal.
 * Checks the modal title/body first, falling back to document language/dir.
 * @param {{ title?: string, body?: string }} effect
 * @param {string} [docLang]
 * @returns {boolean}
 */
export function isHelpModalArabic(effect, docLang = 'fr') {
  if (effect && typeof effect.title === 'string' && /[\u0600-\u06FF]/.test(effect.title)) {
    return true;
  }
  return String(docLang || '').toLowerCase().startsWith('ar');
}

/**
 * Render the editorial "Ex-Libris" creator colophon HTML for the Help modal.
 * Displays both French and Arabic forms with hierarchy adapted to active language.
 * @param {boolean} isAr
 * @returns {string}
 */
export function renderHelpColophon(isAr) {
  const ariaLabel = isAr ? 'فكرة وإبداع' : 'Idée et création';
  const kicker = isAr ? 'فكرة وإبداع' : 'Idée et création';

  const primaryHtml = isAr
    ? `<span class="help-colophon__primary ar-auto" lang="ar" dir="rtl">${CREATOR_ARABIC}</span>`
    : `<span class="help-colophon__primary" lang="fr" dir="ltr">${CREATOR_LATIN}</span>`;

  const secondaryHtml = isAr
    ? `<span class="help-colophon__secondary" lang="fr" dir="ltr">${CREATOR_LATIN}</span>`
    : `<span class="help-colophon__secondary ar-auto" lang="ar" dir="rtl">${CREATOR_ARABIC}</span>`;

  return (
    `<section class="help-colophon${isAr ? ' is-ar' : ''}" aria-label="${ariaLabel}">` +
      '<div class="help-colophon__ornament" aria-hidden="true">' +
        '<span class="help-colophon__rule"></span>' +
        '<span class="help-colophon__diamond"></span>' +
        '<span class="help-colophon__mark">α</span>' +
        '<span class="help-colophon__diamond"></span>' +
        '<span class="help-colophon__rule help-colophon__rule--end"></span>' +
      '</div>' +
      `<p class="help-colophon__kicker ar-auto">${kicker}</p>` +
      '<div class="help-colophon__names">' +
        primaryHtml +
        '<span class="help-colophon__sep" aria-hidden="true"></span>' +
        secondaryHtml +
      '</div>' +
    '</section>'
  );
}

/**
 * Append the colophon to the Help modal body if applicable and not already present.
 * @param {{ title?: string, body?: string }} effect
 * @param {string} [docLang]
 * @returns {string}
 */
export function enhanceHelpModalBody(effect, docLang = 'fr') {
  const body = (effect && typeof effect.body === 'string') ? effect.body : '';
  if (!isHelpModalEffect(effect) || body.includes('help-colophon')) {
    return body;
  }
  const isAr = isHelpModalArabic(effect, docLang);
  return body + renderHelpColophon(isAr);
}
