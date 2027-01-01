// doc/guides/TIKZ.md promet que chaque écriture se lit et agit : on les essaie toutes, et on vérifie que rien ne manque.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import * as MT from '../engines/tikz/src/index.js';
import { CATALOGUE, SANS_EFFET } from '../engines/tikz/catalogue.js';
import { COMMANDES_TKZ } from '../engines/tikz/src/euclide.js';
import { DIPOLES, SYMBOLES } from '../engines/tikz/src/circuits.js';
import { FONCTIONS } from '../engines/tikz/src/expression.js';
import { FORMES, MUETTES } from '../engines/tikz/src/etat.js';
import { PGF } from '../engines/tikz/src/pgf.js';
import { SCHEMAS } from '../engines/tikz/src/schemas.js';
import { verifie } from '../assets/js/express/tikz-verif.js';
import { guideAJour } from '../scripts/reference-tikz.mjs';

const lis = (f) => fs.readFileSync(path.resolve(import.meta.dirname, '..', f)), coeur = (f) => new WebAssembly.Instance(new WebAssembly.Module(lis(`vendor/mathix-tikz/${f}.wasm`)), {}).exports;
MT.brancherCalcul(coeur('calcul'));
MT.brancherCoeur(coeur('figure_engine'));
const guide = lis('doc/guides/TIKZ.md').toString();
const ecrit = guide.slice(guide.indexOf('## Référence')).replace(/\\\|/g, '|');
const image = (code) => {
  const it = new MT.Interprete({ palette: MT.palette('clair'), mesure: (t) => ({ w: t.length * 7, h: 14 }) }), s = it.rend(code, { k: 50, variables: { t: 0 }, points: {} });
  return JSON.stringify([s.svg, s.etiquettes]);
};

for (const { titre, L, dans, nu } of CATALOGUE) test(`guide TikZ, « ${titre} » : chaque écriture se lit et agit`, () => {
  const ecarts = [];
  for (const [ecritures, , complet, gabarit] of L) for (const e of complet ? ecritures.slice(0, 1) : ecritures) {
    const code = complet || (gabarit ? gabarit.replaceAll('%o', e) : dans(e)), r = verifie(MT, code);
    ecarts.push(...[...r.erreurs, ...r.fautes].map((x) => `${e} : ${x.message}`), ...r.ignores.map((x) => `${e} : ignoré, ${x}`));
    const sans = complet ? '' : gabarit ? gabarit.replaceAll('%o', gabarit.includes('plot') ? 'domain=-5:5' : '') : nu;
    if (!sans || r.erreurs.length) continue;
    let avant = ''; try { avant = image(sans); } catch { /* l'écriture est indispensable à son exemple */ }
    if (avant && avant === image(code)) ecarts.push(`${e} : sans effet`);
  }
  assert.deepEqual(ecarts, []);
});

test('un exemple complet montre toutes les écritures de sa ligne', () => {
  const oublis = [];
  for (const { L } of CATALOGUE) for (const [ecritures, , complet] of L) if (complet) for (const e of ecritures) {
    const mots = e.match(/\\[A-Za-z]+|%! [a-z]+/g) || [e.split(/[=({[]/)[0].trim()]; // les commandes de l'écriture, ou le nom de l'option
    for (const m of mots) if (!complet.includes(m) && !(m === e && complet.includes(e))) oublis.push(`${e} : ${m}`);
  }
  assert.deepEqual(oublis, []);
});

test('le guide TikZ nomme tout ce que le moteur connaît', () => {
  const commande = (n) => new RegExp(`\\\\${n}(?![A-Za-z])`).test(ecrit), mot = (n) => new RegExp(`(?<![A-Za-z])${n.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?![A-Za-z])`).test(ecrit);
  const AUTRES_NOMS = new Set(['op amp§haut', 'tlground', 'nfet', 'pfet', 'nigfete', 'pigfete', 'nmosd', 'pmosd', 'buffer']); // seconds noms de composants déjà décrits
  const directives = [...lis('engines/tikz/src/directives.js').toString().matchAll(/^ {6}((?:case '[a-zéè]+':\s*)+)/gm)].map((m) => /'(.+?)'/.exec(m[1])[1]);
  const options = [...lis('engines/tikz/src/styles.js').toString().matchAll(/case '([^']+)'/g)].map((m) => m[1]).filter((n) => !/^(?:trig format|trig format plots|xyz view|text format)$/.test(n)); // réglages d'un export de matlab2tikz
  assert.ok(directives.length > 25, `${directives.length} lignes interactives`);
  assert.deepEqual({
    commandes: [...SCHEMAS, ...COMMANDES_TKZ, ...Object.keys(PGF)].filter((n) => !commande(n)),
    fonctions: Object.keys(FONCTIONS).filter((n) => !mot(n)), formes: [...FORMES].filter((n) => !mot(n)),
    circuits: [...Object.keys(DIPOLES), ...Object.keys(SYMBOLES)].filter((n) => !mot(n) && !AUTRES_NOMS.has(n)),
    lignes: directives.filter((n) => !ecrit.includes(`%! ${n}`)), options: options.filter((n) => !mot(n)),
  }, { commandes: [], fonctions: [], formes: [], circuits: [], lignes: [], options: [] });
});

test('une option dite « sans effet » ne change rien, et aucune autre option muette n’est oubliée', () => {
  const corps = String.raw`\draw (0,0) -- (1,1) node[draw] (A) {a} edge (2,0); \matrix[draw,matrix of nodes] at (4,0) {a & \\ & b \\};`, dans = (o) => String.raw`\begin{tikzpicture}[${o}] ${corps} \end{tikzpicture}`;
  const muets = Object.values(SANS_EFFET).flat();
  for (const o of muets) for (const v of [o, `${o}=1`, `${o}=1cm`]) { const r = verifie(MT, dans(v)); assert.deepEqual([r.erreurs, r.ignores, image(dans(v))], [[], [], image(dans(''))], v); }
  assert.deepEqual([...MUETTES].filter((o) => !muets.includes(o) && !ecrit.includes(o)), []);
});

test('le guide TikZ est à jour, et ses liens mènent quelque part', () => {
  assert.equal(guide, guideAJour(guide), 'lancez npm run reference:tikz');
  const ancres = new Set([...guide.matchAll(/^##+ (.+)$/gm)].map((m) => m[1].toLowerCase().replace(/[^\p{L}\p{N}\s-]/gu, '').replace(/\s/g, '-')));
  const prose = guide.replace(/``[^\n]*?``|`[^`\n]*`/g, '');
  for (const [, a] of prose.matchAll(/\]\(#([^)]+)\)/g)) assert.ok(ancres.has(a), a);
  for (const [, f] of prose.matchAll(/\]\(([^#)]+)\)/g)) assert.ok(fs.existsSync(path.resolve(import.meta.dirname, '../doc/guides', f)), f);
  for (const [, code] of guide.matchAll(/^```tikz\n([\s\S]*?)^```/gm)) { const r = verifie(MT, code, { complet: true }); assert.deepEqual([r.erreurs, r.ignores], [[], []], code); }
});
