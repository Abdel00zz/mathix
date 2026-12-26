// Une classe qui a des chapitres doit être proposée à l'élève : elle figure dans data/manifest.json.
// (Le tronc commun en avait disparu lors d'une retouche de l'interface, sans qu'aucun test ne le voie.)
// Une fiche porte aussi le même titre partout : liste de la classe et manifeste du chapitre.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';

const lis = (f) => JSON.parse(fs.readFileSync(`public/${f}`, 'utf8'));
const declarees = lis('data/manifest.json').classes;
const listes = fs.readdirSync('public/data/classes').filter((f) => f.endsWith('.json')).map((f) => lis(`data/classes/${f}`));

test('chaque classe qui a des chapitres est déclarée dans le manifeste, et chaque classe déclarée existe', () => {
  const ids = declarees.map((c) => c.id);
  assert.deepEqual(listes.filter((c) => c.chapters?.length).map((c) => c.id).filter((id) => !ids.includes(id)), [], 'classes oubliées');
  assert.equal(new Set(ids).size, ids.length, 'classe déclarée deux fois');
  for (const c of declarees) {
    assert.ok(fs.existsSync(`public/${c.path}`), c.path);
    assert.equal(lis(c.path).id, c.id, c.path);
    assert.ok(c.title?.trim(), c.id);
  }
});

test('la liste de la classe et le manifeste du chapitre annoncent les mêmes fiches, sous le même titre', () => {
  const fautes = [];
  for (const classe of listes) {
    for (const ch of classe.chapters ?? []) {
      const m = lis(ch.manifestPath), vues = new Map((m.revisions ?? []).map((r) => [r.path, r.title]));
      for (const r of ch.revisions ?? []) {
        if (!vues.has(r.path)) fautes.push(`${classe.id}/${ch.id} : ${r.path} absente du manifeste du chapitre`);
        else if (r.title && r.title !== vues.get(r.path)) fautes.push(`${classe.id}/${ch.id} : « ${r.title} » ≠ « ${vues.get(r.path)} »`);
        vues.delete(r.path);
      }
      for (const p of vues.keys()) fautes.push(`${classe.id}/${ch.id} : ${p} absente de la liste de la classe`);
    }
  }
  assert.deepEqual(fautes, []);
});
