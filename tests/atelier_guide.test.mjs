// Le guide doc/guides/Atelier.md promet que ses exemples fonctionnent tels quels : on les dessine.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import * as MT from '../vendor/mathix-tikz/mathix-tikz.js';
import { verifie } from '../assets/js/express/tikz-verif.js';

// Comme dans l'atelier, le calcul exact est chargé.
MT.brancherCalcul(new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.resolve(import.meta.dirname, '../vendor/mathix-tikz/calcul.wasm'))), {}).exports);
const guide = fs.readFileSync(path.resolve(import.meta.dirname, '../doc/guides/Atelier.md'), 'utf8');

test('chaque exemple TikZ du guide Atelier se dessine sans erreur ni option ignorée', () => {
  const codes = [...guide.matchAll(/^```tikz\n([\s\S]*?)^```/gm)].map((m) => m[1]);
  assert.ok(codes.length >= 15, `${codes.length} exemples`);
  for (const code of codes) {
    const r = verifie(MT, code, { complet: true });
    assert.deepEqual([r.erreurs, r.ignores], [[], []], code);
  }
});

test('les liens du sommaire du guide Atelier mènent à une partie', () => {
  const ancres = new Set([...guide.matchAll(/^## (.+)$/gm)].map((m) => m[1].toLowerCase().replace(/[^\p{L}\p{N}\s-]/gu, '').replace(/\s/g, '-')));
  for (const [, a] of guide.matchAll(/\]\(#([^)]+)\)/g)) assert.ok(ancres.has(a), a);
});
