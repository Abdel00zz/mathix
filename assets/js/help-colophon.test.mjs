import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CREATOR_ARABIC,
  CREATOR_LATIN,
  enhanceHelpModalBody,
  isHelpModalArabic,
  isHelpModalEffect,
  renderHelpColophon,
} from './help-colophon.js';

test('isHelpModalEffect matches only Help modal payloads', () => {
  assert.equal(isHelpModalEffect({ body: '<details class="cr" name="help-faq"></details>' }), true);
  assert.equal(isHelpModalEffect({ body: '<div id="orient-list"></div>' }), false);
  assert.equal(isHelpModalEffect({}), false);
});

test('isHelpModalArabic detects Arabic title or document language', () => {
  assert.equal(isHelpModalArabic({ title: 'المساعدة والاختصارات' }, 'fr'), true);
  assert.equal(isHelpModalArabic({ title: 'Aide et raccourcis' }, 'fr'), false);
  assert.equal(isHelpModalArabic({ title: '' }, 'ar'), true);
});

test('renderHelpColophon includes French and Arabic creator credits with proper hierarchy', () => {
  const frHtml = renderHelpColophon(false);
  assert.match(frHtml, /Idée et création/);
  assert.ok(frHtml.includes(`class="help-colophon__primary" lang="fr" dir="ltr">${CREATOR_LATIN}`));
  assert.ok(frHtml.includes(`class="help-colophon__secondary ar-auto" lang="ar" dir="rtl">${CREATOR_ARABIC}`));

  const arHtml = renderHelpColophon(true);
  assert.match(arHtml, /فكرة وإبداع/);
  assert.ok(arHtml.includes(`class="help-colophon__primary ar-auto" lang="ar" dir="rtl">${CREATOR_ARABIC}`));
  assert.ok(arHtml.includes(`class="help-colophon__secondary" lang="fr" dir="ltr">${CREATOR_LATIN}`));
});

test('enhanceHelpModalBody appends colophon once and leaves other modals untouched', () => {
  const helpEffect = {
    title: 'Aide et raccourcis',
    body: '<details class="cr" name="help-faq" open><summary>Rappel actif</summary></details>',
  };
  const enhanced = enhanceHelpModalBody(helpEffect, 'fr');
  assert.ok(enhanced.includes('help-colophon'));
  assert.ok(enhanced.includes(CREATOR_LATIN));
  assert.ok(enhanced.includes(CREATOR_ARABIC));

  // Idempotent if already present (e.g. from compiled WASM)
  const twice = enhanceHelpModalBody({ ...helpEffect, body: enhanced }, 'fr');
  assert.equal(twice, enhanced);

  // Non-help modal untouched
  const orientBody = '<div class="orient-tabs"></div>';
  assert.equal(enhanceHelpModalBody({ title: 'Orientation', body: orientBody }, 'fr'), orientBody);
});
