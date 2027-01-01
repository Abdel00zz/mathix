// Une seule sorte de fiche de révision : l'express. Chaque fichier est au bon format, et proposé aux élèves.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';

const lis = (f) => JSON.parse(fs.readFileSync(f, 'utf8'));
const fiches = fs.readdirSync('public/data', { recursive: true }).map((f) => String(f).replaceAll('\\', '/')).filter((f) => /\/revisions\/.*\.json$/.test(f)).map((f) => `data/${f}`);
/** Chapitres dont une leçon animée tient lieu de cours : leur fiche est gardée, sans être proposée. */
const enLecon = fs.readdirSync('public/data/classes').flatMap((c) => lis(`public/data/classes/${c}`).chapters.filter((ch) => ch.animations?.length && !ch.revisions?.length).map((ch) => ch.manifestPath.replace('manifest.json', 'revisions/')));
const proposees = fs.readdirSync('public/data/classes').flatMap((c) => lis(`public/data/classes/${c}`).chapters.flatMap((ch) => (ch.revisions || []).map((r) => r.path)));

test('aucune fiche de l’ancien format ne subsiste', () => {
  assert.ok(fiches.length > 100);
  assert.deepEqual(fiches.filter((f) => !f.endsWith('_express.json') || lis(`public/${f}`).format !== 'express'), []);
});

test('chaque fiche est proposée dans une classe, et chaque fiche proposée existe', () => {
  assert.deepEqual(fiches.filter((f) => !proposees.includes(f) && !enLecon.some((d) => f.startsWith(d))), [], 'fiches que personne ne peut ouvrir');
  assert.deepEqual(proposees.filter((f) => !fiches.includes(f)), [], 'fiches annoncées mais absentes');
});

test('aucun fichier de données ne cite une fiche disparue', () => {
  for (const f of fs.readdirSync('public/data', { recursive: true }).map(String).filter((x) => /(manifest|_express)\.json$/.test(x))) {
    for (const [p] of fs.readFileSync(`public/data/${f}`, 'utf8').matchAll(/data\/[\w/-]+\/revisions\/[\w-]+\.json/g)) assert.ok(fs.existsSync(`public/${p}`), `${f} cite ${p}`);
  }
});
