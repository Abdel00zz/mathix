// Les leçons interactives de public/lecons : elles se lisent, leurs figures se dessinent dans tous leurs réglages,
// et leur texte suit les règles de rédaction de Mathix. Une seule leçon : LECON=cercle node --test tests/lecons.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { lisLecon } from '../scripts/lecons-page.mjs';
import { verifie } from '../assets/js/express/tikz-verif.js';
import * as MT from '../engines/tikz/src/index.js';
import { chargerManim, ouvrirManim } from '../engines/tikz/src/manim/moteur.js';

const DIR = path.resolve(import.meta.dirname, '../public/lecons');
const lecons = fs.readdirSync(DIR).filter((d) => fs.existsSync(path.join(DIR, d, 'lecon.json')) && (!process.env.LECON || d === process.env.LECON)).map(lisLecon);
const INTERDIT = /(?<![\p{L}])(étapes?|cqfd)(?![\p{L}])|—|–/iu;
const VERT = /(?<![a-z])(green|teal|lime|olive|mint|emerald)(?![a-z])/i;

/** Tout ce que lit l'élève : [où, atomes de phrase]. */
const phrases = (L) => L.chapitres.flatMap((c) => c.morceaux.flatMap((m) => m.L.flatMap((b) => {
  const ou = `${L.id} ${c.id}#${m.id}`;
  if (b.t === 'titre') return [[ou, [{ t: 'texte', x: b.x }], 'titre']];
  if (b.t === 'texte') return [[ou, b.P]];
  if (b.t === 'liste') return b.L.map((P) => [ou, P]);
  if (b.t === 'cadre') return [[ou, [{ t: 'texte', x: b.titre }], 'titre'], ...b.L.map((P) => [ou, P])];
  if (b.t === 'table') return b.L.flat().map((P) => [ou, P]);
  return [];
})));
const dit = (P) => P.map((z) => (z.t === 'choix' ? z.juste : z.t === 'nombre' ? '0' : z.t === 'molette' ? '0' : z.t === 'vif' ? '0' : z.x || '')).join('');
const enMots = (s) => s.replace(/\$(?:\\.|[^$\\])*\$/g, 'x').split(/\s+/).filter((w) => /[\p{L}\d]/u.test(w)).length;
const figures = (L) => L.chapitres.flatMap((c) => [...(c.couverture ? [[`${L.id} ${c.id} couverture`, c.couverture]] : []), ...c.morceaux.flatMap((m) => m.L.filter((b) => b.t === 'figure').map((b) => [`${L.id} ${c.id}#${b.nom}`, b]))]);

test('chaque leçon a ses chapitres, une couverture par chapitre et des identifiants uniques', () => {
  for (const L of lecons) {
    assert.ok(L.titre && L.chapitres.length, L.id);
    for (const c of L.chapitres) {
      assert.ok(c.couverture, `${L.id} ${c.id} : pas de couverture`);
      const ids = c.morceaux.map((m) => m.id), noms = c.morceaux.flatMap((m) => m.L).filter((b) => b.t === 'figure').map((b) => b.nom);
      assert.equal(new Set(ids).size, ids.length, `${L.id} ${c.id} : ${ids}`);
      assert.equal(new Set(noms).size, noms.length, `${L.id} ${c.id} : ${noms}`);
    }
  }
});
test('phrases de vingt mots au plus, sans mot interdit ni tiret long', () => {
  const mal = [];
  for (const [ou, P] of lecons.flatMap(phrases)) {
    const s = dit(P);
    for (const x of [s, ...P.flatMap((z) => (z.faux || []).flatMap((f) => [f.x, f.avis || '']))]) if (INTERDIT.test(x.replace(/\$[^$]*\$/g, ''))) mal.push(`${ou} : ${x.slice(0, 80)}`);
    for (const q of s.split(/(?<=[.!?…:])\s+/)) if (enMots(q) > 20) mal.push(`${ou} : ${enMots(q)} mots, ${q.slice(0, 90)}`);
  }
  assert.deepEqual(mal, []);
});
test('titres courts, sans question', () => {
  for (const L of lecons) for (const [ou, P, t] of phrases(L)) if (t) assert.ok(!/\?/.test(dit(P)) && enMots(dit(P)) <= 9, `${ou} : ${dit(P)}`);
});
test('chaque figure se dessine dans tous ses réglages, sans vert', () => {
  const mal = [];
  for (const L of lecons) for (const [ou, b] of [[`${L.id} art`, { code: L.art }], ...figures(L)]) {
    if (VERT.test(b.code)) mal.push(`${ou} : du vert`);
    if (/\\node[^;]*\{[^}]*étape/i.test(b.code)) mal.push(`${ou} : « étape »`);
    const { erreurs, ignores } = verifie(MT, b.code, { complet: true, max: 60 });
    for (const e of erreurs) mal.push(`${ou} : ${e.message} (ligne ${e.ligne}, ${e.etat})`);
    if (ignores.length) mal.push(`${ou} : options ignorées ${ignores}`);
  }
  assert.deepEqual(mal, []);
});

test('le film d’une leçon se joue en entier, sans avis, et parle en phrases courtes', async () => {
  const films = lecons.flatMap(({ id }) => fs.readdirSync(path.join(DIR, id))
    .filter(nom => nom.endsWith('.py')).map(nom => path.join(id, nom)));
  if (films.length) await chargerManim(fs.readFileSync(path.resolve(import.meta.dirname, '../engines/manim_engine.wasm')));
  for (const fichier of films) {
    const film = await ouvrirManim(fs.readFileSync(path.join(DIR, fichier), 'utf8'));
    assert.deepEqual(film.avis, [], fichier);
    for (let t = 0; t <= film.duree; t += 0.5) assert.ok(film.image(t, 780).every(Number.isFinite), `${fichier} à ${t} s`);
    for (const e of film.etapes) {
      assert.doesNotMatch(e.texte, INTERDIT, fichier);
      for (const p of e.texte.split(/(?<=[.?!]) /)) assert.ok(enMots(p) <= 20, `${fichier} : ${p}`);
    }
    film.ferme();
  }
});
