import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {
  plainMathTitle,
  profileStorageKey,
  resolveBlankOutcome,
  computePopoverPlacement,
} from '../assets/js/express/logic.js';

test('plainMathTitle nettoie tous les délimiteurs $ et les 43 titres du catalogue', () => {
  assert.equal(plainMathTitle("L'ensemble $C$ et la forme algébrique"), "L'ensemble ℂ et la forme algébrique");
  assert.equal(plainMathTitle('Divisibilité et division euclidienne dans $Z$'), 'Divisibilité et division euclidienne dans ℤ');
  assert.equal(plainMathTitle('Fonction réciproque $f^{-1}$'), 'Fonction réciproque f⁻¹');
  assert.equal(plainMathTitle('Étude des fonctions $x \\mapsto ax^3$ et $x…$'), 'Étude des fonctions x ↦ ax³ et x…');
  assert.equal(plainMathTitle('Étudier une suite définie par $u_{n+1}=f(u_n)$'), 'Étudier une suite définie par uₙ₊₁=f(uₙ)');
  assert.equal(plainMathTitle("Primitive de $u' \\times \\cos(u)$"), "Primitive de u' × cos(u)");

  // Vérifie tous les titres courts réels du catalogue public/data
  const walk = (d, out = []) => {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) walk(p, out);
      else if (e.name.endsWith('.json')) out.push(p);
    }
    return out;
  };
  let checked = 0;
  for (const f of walk('public/data')) {
    const j = JSON.parse(fs.readFileSync(f, 'utf8'));
    if (j.format !== 'express') continue;
    for (const s of j.sections || []) {
      if (!s.court) continue;
      const clean = plainMathTitle(s.court);
      assert.equal(clean.includes('$'), false, `Dollar résiduel dans "${s.court}" -> "${clean}"`);
      assert.equal(/\\[a-zA-Z]+/.test(clean), false, `Commande LaTeX résiduelle dans "${s.court}" -> "${clean}"`);
      assert.ok(clean.length > 0, `Titre vide après nettoyage pour "${s.court}"`);
      checked++;
    }
  }
  assert.ok(checked >= 300, `Attendu au moins 300 sections vérifiées, obtenu ${checked}`);
});

test('profileStorageKey isole strictement la mémoire locale par profil et fiche', () => {
  const kA = profileStorageKey('complexes-2sm', 'uid-eleve-A');
  const kB = profileStorageKey('complexes-2sm', 'uid-eleve-B');
  const kAnon = profileStorageKey('complexes-2sm', '');
  assert.notEqual(kA, kB);
  assert.notEqual(kA, kAnon);
  assert.equal(kAnon, 'xp:anon:complexes-2sm');
});

test('resolveBlankOutcome distingue trouvé (1) et réponse consultée (2)', () => {
  assert.equal(resolveBlankOutcome('clic', false), 2);
  assert.equal(resolveBlankOutcome('clic', true), 2);
  assert.equal(resolveBlankOutcome('choix', false), 1);
  assert.equal(resolveBlankOutcome('choix', true), 2);
});

test('computePopoverPlacement bascule en panneau bas si la bulle ne tient ni dessus ni dessous', () => {
  const below = computePopoverPlacement(
    { left: 120, top: 180, width: 60, bottom: 210 },
    { width: 260, height: 120 },
    { width: 375, height: 812 },
  );
  assert.equal(below.mode, 'popover');
  assert.equal(below.placement, 'bottom');

  const above = computePopoverPlacement(
    { left: 120, top: 700, width: 60, bottom: 730 },
    { width: 260, height: 120 },
    { width: 375, height: 812 },
  );
  assert.equal(above.mode, 'popover');
  assert.equal(above.placement, 'top');

  // Encombrement extrême (ex. zoom élevé ou clavier virtuel réduit) -> panneau bas garanti accessible
  const sheet = computePopoverPlacement(
    { left: 120, top: 150, width: 60, bottom: 180 },
    { width: 320, height: 260 },
    { width: 375, height: 340 },
  );
  assert.equal(sheet.mode, 'sheet');
});
