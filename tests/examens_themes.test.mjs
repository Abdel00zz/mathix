import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';

// Le filtre « Thèmes » de l'onglet Examen liste les exercices par leur `theme` / `subThemes` :
// chaque étiquette doit correspondre à ce que l'énoncé travaille réellement.
const SIGNALS = {
  'suites-numeriques': /\((u|v|w|x|y|a|b|S|I|J|F|z|t|\\alpha)_\{?n|_\{?n\s*\+\s*1\}?|suite|n\s*\\+to\s*\+\s*\\+infty/i,
  'calcul-integral': /\\int|intégrale|primitive|aire/i,
  'nombres-complexes': /complexe|\\mathbb\{C\}|affixe/i,
  probabilites: /probabilit|urne|tirage|aléatoire|boule|jeton|dé\b|pièce/i,
};

for (const cls of ['2eme-bac-sc-math', '2eme-bac-sc-ex']) {
  test(`${cls} : les thèmes des exercices d'examen correspondent à leur énoncé`, () => {
    const index = JSON.parse(fs.readFileSync(path.resolve('public/data', cls, 'examen/index.json'), 'utf8'));
    const known = new Set(index.themes.map((t) => t.id));
    for (const entry of index.examens) {
      const doc = JSON.parse(fs.readFileSync(path.resolve('public', entry.path), 'utf8'));
      for (const ex of doc.exercises) {
        const tags = [ex.theme, ...(ex.subThemes || [])];
        assert.equal(new Set(tags).size, tags.length, `${ex.id} : thème répété`);
        const text = JSON.stringify([ex.context, ex.questions]);
        for (const t of tags) {
          assert.ok(known.has(t), `${ex.id} : thème inconnu ${t}`);
          if (SIGNALS[t]) assert.ok(SIGNALS[t].test(text), `${ex.id} : étiqueté ${t} sans trace dans l'énoncé`);
        }
      }
    }
  });
}
