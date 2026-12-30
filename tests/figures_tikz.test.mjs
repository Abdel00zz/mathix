// Figures TikZ des fiches express : chaque figure se dessine dans tous ses réglages, et chaque
// référence d'une fiche mène à un fichier.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import * as MT from '../vendor/mathix-tikz/mathix-tikz.js';
import { EXEMPLES } from '../vendor/mathix-tikz/exemples.js';
import { commentaires, developpe } from '../assets/js/express/tikz-kit.js';
import { verifie } from '../assets/js/express/tikz-verif.js';
import { BUDGET, alleger, charge } from '../assets/js/express/tikz-clarte.js';
import { relireTikz } from '../scripts/lib/figure.mjs';
import { brancher } from './formules.mjs';
const calcul = () => new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.resolve(import.meta.dirname, '../vendor/mathix-tikz/calcul.wasm'))), {}).exports;
import { MODELES, BLOCS, aEnregistrer, enMedia } from '../assets/js/express/atelier-modeles.js';

brancher(MT);
const DATA = path.resolve(import.meta.dirname, '../public/data');
const chapitres = fs.readdirSync(DATA, { withFileTypes: true }).filter((d) => d.isDirectory())
  .flatMap((c) => fs.readdirSync(path.join(DATA, c.name)).map((h) => path.join(DATA, c.name, h)))
  .filter((d) => fs.existsSync(path.join(d, 'manifest.json')));

/** Dessine la figure dans chaque état utile et lève une erreur au premier défaut. */
function controle(code) {
  const r = verifie(MT, code, { complet: true });
  assert.deepEqual(r.erreurs, []);
  assert.deepEqual(r.ignores, []);
  return r;
}

for (const dir of chapitres) {
  const d = path.join(dir, 'figures');
  if (!fs.existsSync(d)) continue;
  test(`figures TikZ : ${path.relative(DATA, dir)}`, () => {
    for (const f of fs.readdirSync(d).filter((x) => x.endsWith('.tikz'))) {
      const code = fs.readFileSync(path.join(d, f), 'utf8');
      try { assert.deepEqual(alleger(controle(code), code, 'limite'), [], 'figure trop chargée'); } catch (e) { e.message = `${f} : ${e.message}`; throw e; }
    }
  });
}

test('chaque figure d’une fiche express est déclarée et présente, chaque trou cité existe', () => {
  const refs = (v, out) => {
    if (Array.isArray(v)) v.forEach((x) => refs(x, out));
    else if (v && typeof v === 'object') { if (v.kind && v.kind !== 'media' && v.ref && !v.code) out.push(v.ref); Object.values(v).forEach((x) => refs(x, out)); }
    return out;
  };
  for (const dir of chapitres) {
    const rev = path.join(dir, 'revisions');
    if (!fs.existsSync(rev)) continue;
    const man = JSON.parse(fs.readFileSync(path.join(dir, 'manifest.json'), 'utf8'));
    const chemins = new Map((man.figures || []).map((f) => [f.id, f.path.replace(/\.js$/, '.tikz')])); // ancien chemin : lu en .tikz, comme dans l'app
    for (const p of chemins.values()) assert.ok(fs.existsSync(path.join(DATA, '..', p)), p);
    for (const f of fs.readdirSync(rev).filter((x) => x.endsWith('.json'))) {
      const brut = fs.readFileSync(path.join(rev, f), 'utf8');
      const doc = JSON.parse(brut);
      if (doc.format !== 'express') continue;
      for (const r of refs(doc, [])) {
        assert.ok(chemins.has(r), `${f} : ${r} absente du manifeste`);
        const code = fs.readFileSync(path.join(DATA, '..', chemins.get(r)), 'utf8');
        for (const t of commentaires(code).trou) assert.ok(brut.includes(JSON.stringify(t.rep).slice(1, -1)), `${f} : le trou « ${t.rep} » de ${r} n'existe pas`);
      }
    }
  }
});

test('textes : valeur exacte ou arrondie, complexes, radians', () => {
  assert.equal(developpe('x\\val{1{,}5}'), 'x=1{,}5');
  assert.equal(developpe('x\\val{0{,}666667}'), 'x\\approx 0{,}67');
  assert.equal(developpe('\\cx{2}{-1}'), '2-i');
  assert.equal(developpe('\\cx{0}{1{,}5}'), '1{,}5i');
  assert.equal(developpe('\\cxp{2}{3}-\\cxp{4}{0}'), '(2+3i)-4');
  assert.equal(developpe('\\radian{-60}'), '-\\frac{\\pi}{3}');
  assert.equal(developpe('\\radian{180}'), '\\pi');
});

test('atelier : modèles, galerie et éléments à ajouter se dessinent', () => {
  MT.brancherCalcul(calcul()); // l'atelier le charge ; ailleurs, une figure doit porter ses réponses
  for (const m of [...MODELES, ...EXEMPLES]) {
    const r = verifie(MT, m.code, { complet: true, max: 300 });
    assert.deepEqual(r.erreurs, [], m.titre);
  }
  const base = '\\draw (0,0) -- (1,1);';
  for (const [nom, bloc] of BLOCS) assert.deepEqual(verifie(MT, `%! point M = (1,1)\n${bloc}\n${base}`.replace(/^%! point M.*\n(?=[\s\S]*point M)/, '')).erreurs, [], nom);
  MT.brancherCalcul(null);
});

test('budget de clarté : mesure et conseils', () => {
  const lourd = '% etape {Un, deux, trois, quatre, cinq, six, sept, huit, neuf, dix, onze, douze, treize, quatorze, quinze, seize, dix-sept.} : a=1\n\\foreach \\i in {1,...,90} \\draw (\\i,0) -- (\\i,1);\n\\node[opacity=0] at (0,0) {$A$}; \\node at (1,0) {$B$};';
  const R = verifie(MT, lourd), c = charge(R, lourd);
  assert.deepEqual([c.traits, c.etiquettes, c.etapes, c.mots], [90, 1, 1, 17]);
  assert.deepEqual(alleger(R, lourd, 'limite'), [BUDGET.traits.dit(90), BUDGET.mots.dit(17)]);
  const leger = '\\draw (0,0) -- (1,1);';
  assert.deepEqual(alleger(verifie(MT, leger), leger), []);
});

test('contrôle : les défauts sont situés', () => {
  assert.equal(verifie(MT, '\\draw (0,0) -- (1,1);\n\\draw (0,0) -- (\\zz,1);').erreurs[0].ligne, 2);
  assert.equal(verifie(MT, '%! curseur a = 1').erreurs[0].ligne, 1);
  const r = verifie(MT, '%! curseur a = 1 [0:2:1] {$a$}\n\\ifnum\\a=2 \\draw (0,0) -- (\\b,1);\\fi\n\\draw (0,0) -- (1,1);', { complet: true });
  assert.equal(r.erreurs[0].etat, 'a = 2');
  assert.deepEqual(verifie(MT, '\\draw[couleurinconnue=3] (0,0) -- (1,1);').ignores.length, 1);
});

test('atelier : ce qui est écrit dans la fiche', () => {
  const s = { type: 'chapitre', id: 'affixe', code: 'A' };
  assert.deepEqual(aEnregistrer(s, 'A', 'Un point'), { kind: 'tikz', ref: 'affixe', code: null, alt: 'Un point' });
  assert.deepEqual(aEnregistrer(s, 'B', ''), { kind: 'tikz', ref: 'affixe', code: 'B', alt: '' });
  assert.deepEqual(aEnregistrer({ type: 'modele', id: 'repere', code: 'A' }, 'A', ''), { kind: 'tikz', ref: null, code: 'A', alt: '' });
});

test('atelier : la même figure posée comme média', () => {
  const lu = (code) => { const r = verifie(MT, code); return [r.D, r.C]; };
  const A = '%! vue 0:4 0:3\n\\draw (0,0) -- (1,1);', B = `${A}\n\\fill (0,0) circle (2pt);`;
  const s = { code: A, src: 'data/x/y/figures/a.tikz' };
  assert.deepEqual(enMedia(s, { alt: 'Un trait' }, A, ...lu(A)), { src: s.src, code: null, alt: 'Un trait', aspect: 1.333, recit: null }, 'inchangée : son fichier');
  assert.deepEqual(enMedia(s, { alt: 'Un trait' }, B, ...lu(B)), { src: null, code: B, alt: 'Un trait', aspect: 1.333, recit: null }, 'modifiée : son code');
  const C = '% etape {Un.} : a=1\n% etape {Deux.} : a=2\n\\draw (0,0) -- (1,\\a);';
  const m = enMedia(null, { alt: '' }, C, ...lu(C));
  assert.deepEqual([m.aspect, m.recit, m.code], [null, true, C], 'des étapes : racontée');
});

test('lecture tolérante : la figure se dessine sans la ligne illisible, qui est nommée', () => {
  const faux = '\\draw (0,0) -- (1,1);\n\\dessine (0,0);\n\\fill (1,1) circle (2pt);';
  assert.equal(verifie(MT, faux).erreurs[0].ligne, 2);
  for (const r of [verifie(MT, faux, { tolerant: true }), verifie(MT, `%! tolerant\n${faux}`)]) {
    assert.deepEqual([r.erreurs.length, r.fautes.length, r.charge.traits], [0, 1, 2]);
    assert.match(r.fautes[0].message, /dessine/);
  }
  assert.deepEqual(relireTikz('%! vue 0:4 0:2\n\\draw (0,0) -- (1,1);', 2), { erreurs: [], avis: [] });
  assert.match(relireTikz(`%! vue 0:4 0:2\n${faux}`, 1).avis[0], /attendu 2\.000/);
  assert.match(relireTikz(faux).erreurs[0], /^ligne 2 : /);
});

test('chaque figure écrite dans un exercice ou un quiz se dessine', () => {
  const codes = (v, out) => {
    if (Array.isArray(v)) v.forEach((x) => codes(x, out));
    else if (v && typeof v === 'object') { for (const m of [v.media].flat()) if (m?.code && m.kind !== 'manim') out.push(m.code); Object.values(v).forEach((x) => codes(x, out)); }
    return out;
  };
  for (const dir of chapitres) for (const sous of ['exercises', 'quiz']) {
    const d = path.join(dir, sous);
    if (!fs.existsSync(d)) continue;
    for (const f of fs.readdirSync(d).filter((x) => x.endsWith('.json'))) for (const c of codes(JSON.parse(fs.readFileSync(path.join(d, f), 'utf8')), [])) controle(c);
  }
});

test('étapes d’une figure : valeurs cumulées, points à part', async () => {
  const { commentaires, valeursEtape } = await import('../assets/js/express/tikz-kit.js');
  const { etape } = commentaires('% etape {Voici $M$.} : u=0, M=(2,-1)\n% etape {On tourne.} : a=90, u=1');
  assert.deepEqual(etape.map((e) => e.t), ['Voici $M$.', 'On tourne.']);
  assert.deepEqual(etape[1].v, { u: 1, M: [2, -1], a: 90 });
  assert.deepEqual(valeursEtape(etape[1]), { u: 1, a: 90 });
  // Le premier temps de la première étape est l'état de départ ; une variable jamais posée part de 0.
  const C = commentaires('% etape {Voici.} : k=2 | e=1 ~rebond 0.8s\n% bilan {Donc.} : p=1, k=3 | 0.5s');
  assert.deepEqual(C.depart, { e: 0, p: 0, k: 2 });
  assert.deepEqual(C.etape.map((e) => [e.jeu, e.v, !!e.bilan]), [['e=1 ~rebond 0.8s', { e: 1, p: 0, k: 2 }, false], ['p=1, k=3 | 0.5s', { e: 1, p: 1, k: 3 }, true]]);
  assert.deepEqual(MT.scenario(C.etape[0].jeu), [{ v: { e: 1 }, duree: 800, allure: 'rebond', cascade: false }]);
  assert.deepEqual(commentaires('%! curseur c = 3 [0:5]\n% etape {A.}\n% etape {B.} : c=4').depart, {}); // le curseur garde sa valeur
  assert.match(verifie(MT, '% etape {A.} : a=1 ~vite\n\\draw (0,0) -- (1,\\a);').erreurs[0].message, /Allure inconnue/);
});

test('une étiquette et une phrase lisent le LaTeX du texte, pas seulement celui des formules', () => {
  const nu = (t) => MT.ecritTexte(t).replace(/<annotation[\s\S]*?<\/annotation>|<math[\s\S]*?<\/math>|<[^>]*>/g, '');
  for (const [t, attendu] of [
    ['\\textbf{Aire :} \\textit{un \\textbf{deux}}', 'Aire\u202f: un deux'], ['\\\'etape, c\\oe ur, gar\\c{c}on, \\`a', 'étape, cœur, garçon, à'],
    ['50\\,\\%, 3~\\euro, 90\\degre', '50\u2009%, 3\u00a0€, 90°'], ['\\num{12500} m', '12\u202f500 m'], ['1\\ier{} et 2\\ieme', '1er et 2e'], ['\\og mot \\fg{} fin', '«\u00a0mot \u00a0» fin'],
    ['{\\bfseries gras} net', 'gras net'], ['\\bleu{deux \\textbf{mots}}', 'deux mots'], ['a < b & c', 'a &lt; b &amp; c'],
  ]) assert.equal(nu(t), attendu, t);
  for (const t of ['\\bleu{$\\dfrac{3m}{2}$}', '\\bleu{l’aire $\\displaystyle\\int_{0}^{1} x\\,dx$}', '$\\bleu{x}+\\vv{AB}$', '$\\bleu x+\\orange2$', '$\\arc{AB}=30\\degre$', '\\frac{1}{2} et \\alpha', '$\\SI{3}{\\metre}$', '\\SI{3}{\\metre}', '$\\norme{u}=\\abs{x}$', '\\begin{tabular}{|c|c|}\\hline a & $x^2$ \\\\ \\hline\\end{tabular}', '\\shortstack{a\\\\b}', '\\textcolor{blue}{mot $x$}', '\\(x\\)', '$\\wideparen{AB}$', '\\color{red} fin'])
    assert.deepEqual(MT.inconnues(t), [], t);
  // Sans le moteur math : `\num` s'écrit quand même.
  assert.match(nu('$\\num{12500.5}$'), /12500,5/);
  assert.deepEqual(MT.inconnues('$\\commandeinconnue$'), ['\\commandeinconnue']);
  assert.doesNotMatch(MT.ecritTexte('<img src=x onerror=alert(1)> \\textcolor{red;}{x} \\textcolor{"><img>}{x}'), /<img|red;/);
  assert.match(verifie(MT, '\\node at (0,0) {$\\commandeinconnue$};').erreurs[0].message, /Commande LaTeX inconnue/);
});

test('le papier annoncé au dessin est le fond de sa carte', async () => {
  const { readFile } = await import('node:fs/promises');
  const css = (await readFile(new URL('../assets/css/express.css', import.meta.url), 'utf8')).replace(/\/\*[\s\S]*?\*\//g, '');
  // Chaque règle qui peint une carte de figure dit la même couleur au moteur : sinon ses caches font des taches.
  const regles = [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].filter(([, s, r]) => /\.fig-box\.recit(?![\w-])[^,]*$/m.test(s.trim()) && /background:var\(/.test(r));
  assert.ok(regles.length >= 1);
  // Aucune règle ne repeint une carte sans le dire au moteur, même en couleur directe ou par un autre chemin (dans un bloc, une application).
  const muettes = [...css.replace(/@media print\s*\{(?:[^{}]|\{[^{}]*\})*\}/g, '').matchAll(/([^{}]+)\{([^{}]*)\}/g)].filter(([, s, r]) => /\.fig-box(?:\.recit)?(?:\[[^\]]*\])?$/m.test(s.trim()) && /background(?:-color)?:(?!none|transparent)/.test(r) && !/--mt-papier:/.test(r));
  assert.deepEqual(muettes.map(([, s]) => s.trim()), []);
  // Une application est blanche comme la carte : le dessin nu qu'elle porte prend sa couleur.
  const peint = (sel, prop) => new RegExp(`(?:^|\\})\\s*${sel.replace(/[.#]/g, '\\$&')}\\{[^}]*${prop}:var\\((--[\\w-]+)\\)`).exec(css)?.[1];
  assert.equal(peint('#xp .app .fig-box', '--mt-papier'), peint('#xp .app', 'background'));
  for (const [, s, r] of regles) assert.equal(/--mt-papier:var\((--[\w-]+)\)/.exec(r)?.[1], /background:var\((--[\w-]+)\)/.exec(r)[1], s.trim());
});
