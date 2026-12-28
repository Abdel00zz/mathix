// Vercel ne reçoit pas ce que .vercelignore écarte (engines/rust, server…) : rien de ce qu'il construit ne doit en dépendre.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';

const RACINE = path.resolve(import.meta.dirname, '..');
const ecartes = fs.readFileSync(path.join(RACINE, '.vercelignore'), 'utf8').split('\n').map((l) => l.trim()).filter((l) => /^[\w./-]+$/.test(l) && fs.existsSync(path.join(RACINE, l)) && l !== 'node_modules');

test('le code du navigateur n’importe rien de ce que Vercel ne reçoit pas', () => {
  assert.ok(ecartes.includes('engines/rust'));
  const fautes = [];
  for (const d of ['assets/js', 'engines/tikz/src', 'api']) for (const f of fs.readdirSync(path.join(RACINE, d), { recursive: true })) {
    if (!/\.m?js$/.test(f)) continue;
    const ici = path.join(RACINE, d, f);
    for (const [, cible] of fs.readFileSync(ici, 'utf8').matchAll(/(?:\bfrom|\bimport)\s*\(?\s*['"](\.[^'"]+)['"]/g)) {
      const vers = path.relative(RACINE, path.resolve(path.dirname(ici), cible));
      if (ecartes.some((e) => vers === e || vers.startsWith(`${e}/`))) fautes.push(`${d}/${f} → ${vers}`);
    }
  }
  assert.deepEqual(fautes, []);
});
