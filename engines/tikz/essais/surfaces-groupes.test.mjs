/* Surfaces, courbes gauches, groupes finis et treillis : chaque nombre attendu ici se calcule à la main. */
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { brancherCoeur, coeurPret } from '../src/coeur.js';
import { compile } from '../src/expression.js';
import { directives } from '../src/directives.js';
import { AVANCES } from '../exemples-avances.js';

const r = String.raw;
const { instance } = await WebAssembly.instantiate(fs.readFileSync(new URL('../../figure_engine.wasm', import.meta.url)), {});
const moteur = () => new Interprete({ palette: palette('clair'), police: 16, mesure: t => ({ w: 5 * t.replace(/[$\\]/g, '').length + 4, h: 16 }) });
const rend = (code, variables = {}) => moteur().rend(code, { k: 40, variables, points: {} });
const vue = c => r`\begin{scope}[3d view={30}{25}]` + c + r`\end{scope}`;
/* La courbure que la figure lit, écrite comme une étiquette dans le même repère. */
const courbure = (code, v = c => c) => Number(rend(v(code + r`\node at (0,0) {§\K};`)).etiquettes.find(e => e.tx.startsWith('§')).tx.slice(1).replace('{,}', '.'));
/* Les réglages d'une figure de la galerie, à leur valeur de départ. */
const depart = code => { const D = directives(code), V = { t: 0 }, C = {}, env = { lire: n => V[n] ?? (C[n] && C[n](env)), fonction: () => undefined, alea: () => 0.5, radians: false }; D.calculs.forEach(([n, x]) => { C[n] = compile(x); }); [...D.bascules, ...D.choix, ...D.curseurs].forEach(c => { V[c.n] = compile(c.v)(env); }); for (const n in C) V[n] = C[n](env); return V; };
const galerie = f => AVANCES.forEach(x => { let s; try { s = moteur().rend(x.code, { k: 40, variables: depart(x.code), points: {} }); } catch (e) { assert.fail(`${x.id} : ${e.message}`); } assert.doesNotMatch(JSON.stringify(s.svg), /NaN|Infinity/, x.id); f(s, x.id); });
const proche = (a, b, e = 6e-3) => assert.ok(Math.abs(a - b) < e, `${a} ≠ ${b}`);
const TORE = r`\solide[rayon=2,petit rayon=.8,nom=T]{tore}`;

test('sans cœur, la galerie se dessine quand même', () => {
  assert.equal(coeurPret(), false);
  galerie(() => {});
});
test('courbure de Gauss : sphère, tore, plan', () => {
  assert.ok(brancherCoeur(instance.exports));
  proche(courbure(r`\solide[rayon=2,nom=S]{sphere}\pointnappe[courbure=\K]{S}{30,20}{M}`, vue), 1 / 4);
  for (const v of [0, 60, 180]) { const c = Math.cos((v * Math.PI) / 180); proche(courbure(TORE + r`\pointnappe[courbure=\K]{T}{20,${v}}{M}`, vue), c / (0.8 * (2 + 0.8 * c))); }
  proche(courbure(r`\solide[z={.3*\x-.2*\y},nom=P]{surface}\pointnappe[courbure=\K]{P}{.2,.1}{M}`, vue), 0);
});
test('la courbure change de signe sur le tore, et la selle est négative', () => {
  const K = v => courbure(TORE + r`\pointnappe[courbure=\K]{T}{0,${v}}{M}`, vue); assert.ok(K(10) > 0 && K(170) < 0); proche(K(90), 0);
  proche(courbure(r`\solide[z={(\x*\x-\y*\y)/2},nom=S]{surface}\pointnappe[courbure=\K]{S}{0,0}{M}`, vue), -1);
});
test('courbure d’une courbe : ellipse et hélice', () => {
  proche(courbure(r`\frenet[courbure=\K]{2*cos(\t),sin(\t)}{0}`), 2); proche(courbure(r`\frenet[courbure=\K]{2*cos(\t),sin(\t)}{90}`), 1 / 4);
  const c = 180 / Math.PI / 2; proche(courbure(r`\frenet[courbure=\K]{cos(\t),sin(\t),\t/${2 * c}}{70}`, vue), 1 / 2);
});
test('nombre de sous-groupes', () => {
  const n = (G, o = '') => rend(`\\sousgroupes[${o}]{${G}}`).etiquettes.length;
  assert.equal(n('D4'), 10); assert.equal(n('Q8'), 6); assert.equal(n('A4'), 10); assert.equal(n('S3'), 6); assert.equal(n('S4', 'classes'), 11); assert.equal(n('C12'), 6);
});
test('table d’un groupe : une ligne et une colonne par élément', () => {
  const t = rend(r`\tablegroupe{S3}`).etiquettes.map(e => e.tx), nb = {}; t.forEach(x => { nb[x] = (nb[x] || 0) + 1; });
  assert.equal(t.length, 36 + 12); assert.deepEqual([...new Set(Object.values(nb))], [8], 'chaque élément paraît une fois par ligne, plus les deux entêtes');
});
test('graphe de Cayley : un point par élément, et le quotient les rassemble', () => {
  const place = a => { const s = rend(r`\cayley[classes=centre,contracte=\a]{D4}`, { a }); return new Set(s.etiquettes.filter(e => e.op > 0).map(e => `${Math.round(e.x)},${Math.round(e.y)}`)).size; };
  assert.equal(place(0), 8); assert.equal(place(1), 4, 'une place par classe du centre');
});
test('un treillis se range par niveaux et refuse une boucle', () => {
  const s = rend(r`\hasse{K/$K$,L/$L$,M/$M$,N/$N$}{K-L,K-M,L-N,M-N}`), y = t => s.etiquettes.find(e => e.tx === `$${t}$`).y;
  assert.ok(y('K') > y('L') && y('L') > y('N')); proche(y('L'), y('M')); assert.throws(() => rend(r`\hasse{A/a,B/b}{A-B,B-A}`), /tournent en rond/);
});
test('avec le cœur, la galerie se dessine sans option ignorée', () => {
  galerie((s, id) => assert.deepEqual(s.ignores, [], id));
});
