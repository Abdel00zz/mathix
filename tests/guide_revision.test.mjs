// doc/guides/GUIDE_REVISION_EXPRESS_V2.md promet des exemples prêts à copier : on les relit et on les dessine.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import * as MT from '../vendor/mathix-tikz/mathix-tikz.js';
import { verifie } from '../assets/js/express/tikz-verif.js';
import { alleger } from '../assets/js/express/tikz-clarte.js';
import { relire } from '../scripts/check-revision.mjs';
import { brancher } from './formules.mjs';

brancher(MT);
const fichier = path.resolve(import.meta.dirname, '../doc/guides/GUIDE_REVISION_EXPRESS_V2.md');
const guide = fs.readFileSync(fichier, 'utf8');
const figures = new Map([...guide.matchAll(/<!-- figure : ([a-z]+) -->\n```tikz\n([\s\S]*?)^```/gm)].map((m) => [m[1], m[2]]));
const fiche = JSON.parse(/<!-- fiche : [a-z-]+ -->\n```json\n([\s\S]*?)^```/m.exec(guide)[1]);

test('chaque figure du guide se dessine et respecte le conseil de clarté', () => {
  assert.equal(figures.size, [...guide.matchAll(/^```tikz$/gm)].length);
  assert.ok(figures.size >= 5);
  for (const [nom, code] of figures) {
    const r = verifie(MT, code, { complet: true });
    assert.deepEqual([r.erreurs, r.ignores, alleger(r, code, 'conseil')], [[], [], []], nom);
  }
});

test('la fiche d’exemple suit le guide, et ses figures y sont, à la bonne taille', () => {
  const { erreurs, avis } = relire(fiche);
  assert.deepEqual([erreurs, avis], [[], []]);
  const vues = [];
  JSON.stringify(fiche, (_, v) => { if (v?.t === 'figure') vues.push(v); return v; });
  assert.equal(vues.length, 3);
  for (const f of vues) {
    const [, a, b, c, d] = /%! vue (\S+?):(\S+) (\S+?):(\S+)/.exec(figures.get(f.ref)).map(Number);
    assert.ok(Math.abs(f.aspect - (b - a) / (d - c)) < 0.01, `${f.ref} : ${(b - a) / (d - c)}`);
  }
});

test('le contrôle voit ce que le guide interdit', () => {
  const D = (f) => { const d = structuredClone(fiche); f(d.sections[0].blocks, d); return relire(d, fiche); };
  const dit = (r, re) => assert.match([...r.erreurs, ...r.avis].join('\n'), re);
  assert.deepEqual(relire(fiche, fiche).erreurs, []);
  dit(D((B) => { B[1].body[0] = B[1].body[0].replace('[s1]', '[s9]'); }), /perdue : trou 2:s1/);
  dit(D((B) => { B[1].body[2] += ' On pose $S=\\frac{1'; }), /refermé|KaTeX/);
  dit(D((B) => { B[2].body[2] += ' Il y a \\blank[s8]{raison} et la raison.'; }), /« raison » se lit à côté/);
  dit(D((B) => { B[3].etapes = [{ q: 1, body: ['a', 'b', 'c', 'd'] }]; }), /un seul bloc/);
  dit(D((B, d) => { d.sections[0].bilan[0] = 'Je sais tout. \\voir{z}'; }), /\\voir\{z\} ne mène à aucun/);
});

test('les liens du guide mènent quelque part', () => {
  const ancre = (t) => t.toLowerCase().replace(/[^\p{L}\p{N}\s-]/gu, '').replace(/\s/g, '-');
  const titres = new Set([...guide.matchAll(/^#{2,3} (.+)$/gm)].map((m) => ancre(m[1])));
  for (const [, l] of guide.matchAll(/\]\(([^)]+)\)/g)) {
    if (l.startsWith('#')) assert.ok(titres.has(l.slice(1)), l);
    else if (!l.startsWith('http')) assert.ok(fs.existsSync(path.resolve(path.dirname(fichier), l)), l);
  }
});
