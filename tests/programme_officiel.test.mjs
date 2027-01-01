// Chaque attendu du programme officiel a son paragraphe, et chaque fiche dit à l'élève ce qu'il doit
// savoir faire, avec le paragraphe à relire. Cartes : doc/programme/*.json (2e bac, 1re bac Sc. Math)
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';

const lis = (f) => JSON.parse(fs.readFileSync(f, 'utf8'));
const classes = Object.assign({}, ...fs.readdirSync('doc/programme').filter((f) => f.endsWith('.json')).map((f) => lis(`doc/programme/${f}`).classes));
const express = (classe) => fs.readdirSync(`public/data/${classe}`, { recursive: true }).map(String).filter((f) => /\/revisions\/[^/]+_express\.json$/.test(f));
/** Tout le texte d'un paragraphe : titres, cours, exercices, corrections. */
const texte = (v) => (typeof v === 'string' ? v : v && typeof v === 'object' ? Object.values(v).map(texte).join('\n') : '');

for (const [classe, parties] of Object.entries(classes)) {
  const chapitres = lis(`public/data/classes/${classe}.json`).chapters;

  test(`${classe} : chaque attendu officiel est traité là où la carte le dit`, () => {
    const fautes = [];
    for (const p of parties) {
      const d = lis(`public/data/${classe}/${p.fiche}`);
      for (const a of p.attendus) {
        const S = a.paragraphes.map((id) => d.sections.find((s) => s.id === id));
        if (S.some((s) => !s)) fautes.push(`${p.titre} : « ${a.attendu} », paragraphe absent (${a.paragraphes})`);
        else if (!S.map(texte).join('\n').toLowerCase().includes(a.preuve.toLowerCase())) fautes.push(`${p.titre} : « ${a.attendu} », « ${a.preuve} » introuvable`);
      }
    }
    assert.deepEqual(fautes, []);
  });

  test(`${classe} : chaque fiche de la carte est proposée aux élèves, dans l'ordre du programme`, () => {
    const vues = chapitres.flatMap((c) => c.revisions.map((r) => r.path));
    for (const p of parties) {
      if (vues.includes(`data/${classe}/${p.fiche}`)) continue;
      // Une leçon animée peut remplacer la fiche, à condition de porter les mêmes attendus.
      const c = chapitres.find((x) => x.id === p.fiche.split('/')[0]);
      assert.ok(!c.revisions.length && c.animations?.length, p.fiche);
      const lecon = texte(lis(`public/${c.animations[0].path}`)).toLowerCase();
      assert.deepEqual(p.attendus.filter((a) => !lecon.includes(a.preuve.toLowerCase())).map((a) => a.attendu), [], `${c.animations[0].id} : attendus absents de la leçon`);
    }
    assert.equal(chapitres[0].id, 'mise-a-niveau');
    const ch = chapitres.slice(1).map((c) => c.id);
    assert.deepEqual([...ch].sort(), [...new Set(parties.map((p) => p.fiche.split('/')[0]))].sort());
    assert.ok(!ch.every((x, i) => !i || ch[i - 1] <= x), 'les chapitres suivent le programme, pas l’alphabet');
  });

  test(`${classe} : l'auto-évaluation mène de chaque savoir-faire à son paragraphe`, () => {
    const fautes = [];
    for (const f of express(classe).filter((x) => !x.startsWith('mise-a-niveau/'))) {
      const { sections } = lis(`public/data/${classe}/${f}`), ids = new Set(sections.map((s) => s.id));
      const L = sections.at(-1).bilan ?? [];
      if (L.length < 4) fautes.push(`${f} : ${L.length} savoir-faire`);
      for (const l of L) {
        const m = /^Je sais .+\. \\voir\{([^}]+)\}$/.exec(l);
        if (!m || !ids.has(m[1])) fautes.push(`${f} : ${l}`);
      }
    }
    assert.deepEqual(fautes, []);
  });
}
