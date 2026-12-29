// Le chapitre Probabilités de 2e bac sciences expérimentales : une expérience racontée par idée, et des réponses justes.
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { lireManim } from '../engines/tikz/src/manim/moteur.js';

const moteur = (await WebAssembly.instantiate(readFileSync(new URL('../vendor/mathix-tikz/manim_engine.wasm', import.meta.url)))).instance.exports;
const chapitre = new URL('../public/data/2eme-bac-sc-ex/probabilites/', import.meta.url);
const lire = (f) => readFileSync(new URL(f, chapitre), 'utf8');
const fiche = JSON.parse(lire('revisions/fiche_probabilites_express.json'));
const tout = JSON.stringify(fiche.sections);
const figures = fiche.sections.flatMap((s) => s.blocks.flatMap((b) => (b.body ?? []).filter((e) => e.t === 'figure').map((f) => [s.id, f])));

test('chaque notion a son expérience, dans l’ordre du cours', () => {
  assert.deepEqual(figures.map(([s, f]) => `${s}:${f.ref}`), [
    'a:tenues_choix', 'b:remise_ou_non', 'b:ordres_poignee', 'c:ordres_couleurs', 'd:frequence_six', 'd:somme_des', 'd:trois_tirages',
    'e:information_etoile', 'e:arbre_tirage', 'f:independance', 'f:dispositions', 'g:trois_pieces', 'g:equilibre', 'h:planche_clous',
  ]);
  for (const [, f] of figures) assert.ok(f.kind === 'tikz' && f.recit && f.legend && f.alt, f.ref);
});

test('les figures du cours se racontent, sans calcul écrit dans l’image', () => {
  for (const [, f] of figures) {
    const code = lire(`figures/${f.ref}.tikz`), etapes = code.match(/^% etape \{/gm) ?? [];
    assert.ok(etapes.length >= 2 && etapes.length <= 4, `${f.ref} : ${etapes.length} étapes`);
    // La réflexion finale est en bleu, comme dans tout le chapitre.
    assert.match(code, /^% bilan \{\\bleu\{/m, f.ref);
    assert.doesNotMatch(code.replace(/^\s*%.*$/gm, ''), /\\d?frac|\\times|\\binom|\{\$[^$]*=/, `${f.ref} : un calcul dans l’image`);
  }
});

const scenes = ['depistage', 'galton', 'anniversaires', 'meteo', 'polya', 'urnes'].map((n) => `ex_${n}`);
test('les scènes des exercices se jouent, sans calcul écrit dans l’image', async () => {
  for (const nom of scenes) {
    const code = lire(`figures/${nom}.py`);
    const film = lireManim(moteur, code);
    try {
      assert.equal(film.type, 'animation', nom);
      assert.ok(film.etapes.length >= 2 && film.etapes.length <= 5, `${nom} : ${film.etapes.length} étapes`);
      assert.ok(film.duree <= 60, nom);
      // La réflexion finale est en bleu, comme dans toutes les scènes du chapitre.
      assert.match(film.etapes.at(-1).texte, /^\\bleu\{/, nom);
    } finally { film.ferme(); }
    assert.doesNotMatch(code, /(?:Math)?Tex\(r?"[^"]*(=|\\frac|\\times)/, `${nom} : un calcul dans l’image`);
  }
});

/** Tous les tirages de `p` boules : `mode` vaut simultane, sans ou avec (remise). */
function tirages(n, p, mode) {
  let l = [[]];
  for (let k = 0; k < p; k++) l = l.flatMap((t) => [...Array(n).keys()].filter((i) => mode === 'avec' || (mode === 'sans' ? !t.includes(i) : i > (t.at(-1) ?? -1))).map((i) => [...t, i]));
  return l;
}
test('les nombres de tirages de l’urne 4 rouges, 3 vertes, 2 bleues sont ceux de l’énumération', () => {
  const urne = 'RRRRVVVBB', couleurs = (t) => t.map((i) => urne[i]);
  const compte = (mode) => {
    const l = tirages(9, 3, mode).map(couleurs);
    return [l.length, l.filter((t) => new Set(t).size === 3).length, l.filter((t) => t.filter((c) => c === 'R').length === 2).length];
  };
  assert.deepEqual(compte('simultane'), [84, 24, 30]);
  assert.deepEqual(compte('sans'), [504, 144, 180]);
  assert.deepEqual(compte('avec'), [729, 144, 240]);
  for (const s of ['blank[p16]{24}', 'blank[p18]{144}', 'blank[p19]{144}', 'blank[p21]{30}', 'blank[p23]{180}', 'blank[p25]{240}', 'blank[p34]{\\\\dfrac27}', 'blank[p36]{\\\\dfrac27}', 'blank[p37]{\\\\dfrac{16}{81}}']) assert.ok(tout.includes(s), s);
});

test('les exercices illustrés montrent une scène qui existe', () => {
  for (const [ex, nom] of Object.entries({ p05: 'depistage', p10: 'galton', p11: 'anniversaires', p12: 'meteo', p14: 'polya', s01: 'urnes' })) {
    const m = JSON.parse(lire(`exercises/ex_${ex}.json`)).media;
    assert.ok(m.recit && m.src.endsWith(`probabilites/figures/ex_${nom}.py`), ex);
    assert.ok(existsSync(new URL(`figures/ex_${nom}.py`, chapitre)));
  }
});
