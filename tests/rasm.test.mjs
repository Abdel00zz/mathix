// Rasm de bout en bout : chaque programme livré se compile, puis le vrai moteur le dessine dans tous ses états.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import * as MT from '../vendor/mathix-tikz/mathix-tikz.js';
import { verifie } from '../assets/js/express/tikz-verif.js';
import { MODELES_RASM } from '../assets/js/express/rasm-modeles.js';
import { compile, correction, emballe, grammaire, programmeDe, tikzDe, reference, vocabulaire } from '../scripts/lib/rasm.mjs';

const ok = (nom, programme) => {
  const r = compile(programme);
  assert.deepEqual(r.avis.filter((a) => a.grave), [], `${nom}\n${programme}`);
  const v = verifie(MT, r.tikz, { complet: true });
  assert.deepEqual([v.erreurs, v.ignores], [[], []], `${nom}\n${r.tikz}`);
  return r;
};

test('chaque modèle Rasm de l’atelier se compile et se dessine', () => {
  assert.ok(MODELES_RASM.length >= 17);
  for (const m of MODELES_RASM) {
    const r = ok(m.id, m.programme);
    assert.deepEqual(r.avis, [], `${m.id} : un modèle ne doit appeler aucun conseil`);
    assert.match(r.tikz, /^%! description \{/, `${m.id} : description pour les lecteurs d'écran`);
  }
});

test('chaque fonction et chaque schéma ont un exemple qui se dessine', () => {
  const V = vocabulaire(), l = [...V.fonctions, ...V.schemas];
  assert.ok(l.length >= 113);
  for (const f of l) ok(f.nom, f.exemple);
});

const guide = (f) => fs.readFileSync(path.resolve(import.meta.dirname, '../doc/guides', f), 'utf8');

test('les exemples Rasm des guides fonctionnent tels quels, sans un seul conseil', () => {
  const l = ['Atelier.md', 'RASM.md'].flatMap((f) => [...guide(f).matchAll(/^```rasm\n([\s\S]*?)^```/gm)].map((m) => [f, m[1]]));
  assert.ok(l.length >= 20, `${l.length} exemples`);
  for (const [f, c] of l) assert.deepEqual(ok(f, c).avis, [], c);
});

test('la référence du guide Rasm est celle du compilateur, et son sommaire mène partout', () => {
  const g = guide('RASM.md');
  assert.ok(g.includes(reference()), 'lancez : node scripts/rasm.mjs --reference --ecrire');
  const ancres = new Set([...g.matchAll(/^#+ (.+)$/gm)].map((m) => m[1].toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').replace(/\s/g, '-')));
  for (const [, a] of g.matchAll(/\]\(#([^)]+)\)/g)) assert.ok(ancres.has(a), a);
});

test('une figure enregistrée garde son programme, sans rien changer au dessin', () => {
  const p = MODELES_RASM[0].programme, r = compile(p), f = emballe(p, r.tikz);
  assert.equal(programmeDe(f), p);
  assert.equal(tikzDe(f), r.tikz);
  assert.equal(programmeDe(r.tikz), null);
  const a = verifie(MT, f, { complet: true });
  assert.deepEqual(a.erreurs, []);
  assert.equal(a.C.etape.length, verifie(MT, r.tikz).C.etape.length);
});

test('une faute donne sa place exacte et une correction prête à poser', () => {
  const p = 'O = (0, 0)\n  \ntrace cerlce(O, 1)', a = compile(p).avis[0], [d, f, t] = correction(p, a);
  assert.equal(p.slice(0, d) + t + p.slice(f), 'O = (0, 0)\n  \ntrace cercle(O, 1)');
  assert.equal(correction(p, { ...a, aide: '' }), null);
});

test('la grammaire pour les modèles d’IA nomme chaque fonction', () => {
  const g = grammaire();
  for (const f of vocabulaire().fonctions) assert.ok(g.includes(`"${f.nom}"`), f.nom);
});
