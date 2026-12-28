import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as MT from '../vendor/mathix-tikz/mathix-tikz.js';
import { commentaires } from '../assets/js/express/tikz-kit.js';

const tex = String.raw;
const calculs = {
  arbre_chiffres: [tex`3\times2=6`],
  lettres: ['5^3', tex`5\times4\times3`],
  chaises: ['5!=120'],
  ordres: [tex`12\div2`, tex`504\div6=84`],
  paires: ['6+1', '15-7'],
  ruban: ['0{,}7', tex`\dfrac36`],
  classe: [tex`\dfrac{11}{14}`, tex`\dfrac{11}{19}`],
  gardien: [tex`\dfrac{23}{49}`, tex`\dfrac{20}{23}`],
  pairs: [tex`\dfrac16\ne\dfrac13`, tex`\dfrac13=\dfrac13`],
  pieces: [tex`\dfrac{1}{8} \dfrac{3}{8} \dfrac{3}{8} \dfrac{1}{8}`],
  balance: [tex`E=1,\qquad V=\dfrac23`],
  places: [tex`10\times\dfrac{8}{243}=\dfrac{80}{243}`],
};

for (const [filiere, dossier, nom] of [
  ['SM', '2eme-bac-sc-math/calcul-probabilites', 'calcul_probabilites'],
  ['Sc. exp.', '2eme-bac-sc-ex/probabilites', 'probabilites'],
]) {
  const chapitre = new URL('../public/data/' + dossier + '/', import.meta.url);
  const lire = (f) => readFileSync(new URL(f, chapitre), 'utf8');
  const fiche = JSON.parse(lire('revisions/fiche_' + nom + '_express.json'));
  const figures = fiche.sections.flatMap((s) => s.blocks.flatMap((b) => (b.body || []).filter((e) => e.ref)));
  test(filiere + ' — la fiche de probabilités suit les douze expériences du cours', () => {
    assert.deepEqual(
      figures.map((f) => f.ref),
      Object.keys(calculs)
    );
    for (const f of figures) assert.ok(f.recit && f.legend && f.alt);
  });

  for (const [ref, attendus] of Object.entries(calculs)) {
    test(filiere + ' / ' + ref + ' — une pause sur chaque question avant de montrer le calcul', () => {
      const code = lire('figures/' + ref + '.tikz');
      const { depart, etape } = commentaires(code);
      const it = new MT.Interprete({ palette: MT.palette('clair'), mesure: (t) => ({ w: t.length * 7, h: 14 }) });
      function affiche(variables) {
        const s = it.rend(code, { k: 50, variables });
        const visibles = s.etiquettes.filter((e) => e.op > 0.05).map((e) => e.tx);
        for (const t of visibles) assert.doesNotMatch(t.replace(/\\textcolor\{[^}]+\}|\\[a-z]+/gi, ''), /[\p{L}]{3}/u);
        return visibles
          .filter((t) => /\\(times|div|dfrac)|\?|[+!^=-]|0\{/.test(t))
          .map((t) => t.replaceAll('$', ''))
          .join(' ');
      }
      assert.equal(affiche(depart), '');
      assert.ok(etape.at(-1).bilan);
      const vus = [];
      for (const [i, e] of etape.entries()) {
        const a = i ? etape[i - 1].v : depart;
        const c = MT.chronologie(MT.scenario(e.jeu), a, 1500);
        const resultat = affiche(e.v);
        if (resultat === '?') {
          assert.ok(c.duree >= 1200);
          assert.equal(affiche({ ...a, ...c.a(c.duree - 1200) }), '?');
          assert.ok(c.repos(c.duree - 1200) >= 1199);
        }
        if (resultat) vus.push(resultat);
        for (const m of c.mouvements) {
          const texte = affiche({ ...a, ...c.a(m.t0 + m.d / 2) });
          if (texte.includes('?')) assert.equal(texte, '?');
        }
      }
      assert.deepEqual(
        vus,
        attendus.flatMap((t) => ['?', t])
      );
    });
  }
}
