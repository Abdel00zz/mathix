/* Le cœur Rust (engines/figure_engine.wasm) branché au moteur, sans navigateur. */
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { brancherCoeur, cles, coeurPret, lisibilite, lisse, place, traits } from '../src/coeur.js';

const { instance } = await WebAssembly.instantiate(fs.readFileSync(new URL('../../figure_engine.wasm', import.meta.url)), {});
const it = () => new Interprete({ palette: palette('clair'), mesure: t => ({ w: 5 * t.replace(/[$\\]/g, '').length + 4, h: 16 }), police: 16 });
const rend = (code, variables = {}, m = it()) => m.rend(code, { k: 40, variables, points: {} });
const CADRE = [0, -200, 300, 0];

test('sans cœur, tout se dessine comme avant', () => {
  assert.equal(coeurPret(), false); assert.equal(lisse([[0, 0], [1, 1], [2, 0], [3, 1]]), null); assert.equal(place([rend('\\node at (1,1) {A};')], CADRE, 16), null);
  assert.match(rend('\\draw[domain=0:6] plot (\\x,{sin(60*\\x)});').svg[0].a.d, /L/);
});
test('un cœur d’une autre version est refusé', () => {
  const m = new WebAssembly.Memory({ initial: 1 }); new Float64Array(m.buffer, 64, 1)[0] = 99;
  assert.equal(brancherCoeur({ memory: m, alloc: () => 8, dealloc() {}, process() {}, out_len: () => 8, out_ptr: () => 64 }), false);
});
test('courbe : arcs de Bézier, coin gardé, coupure gardée', () => {
  assert.ok(brancherCoeur(instance.exports)); const d = c => rend(c).svg[0].a.d;
  const s = d('\\draw[domain=0:6] plot (\\x,{sin(60*\\x)});'); assert.match(s, /C/); assert.doesNotMatch(s, /L/); assert.ok(s.match(/C/g).length <= 12, s);
  assert.match(d('\\draw[domain=-2:2,samples=41] plot (\\x,{abs(\\x)});'), /(?:^| |C)0 0C/); assert.equal(d('\\draw[domain=-2:2,samples=60] plot (\\x,{1/\\x});').match(/M/g).length, 2);
  assert.doesNotMatch(d('\\draw[domain=0:360,samples=7] plot ({cos(\\x)},{sin(\\x)});'), /C/, 'un hexagone reste un hexagone');
});
test('une courbe implicite se ferme sans cassure', () => { const d = rend('\\implicite{\\x*\\x+\\y*\\y-4}{-3:3}{-3:3}').svg[0].a.d; assert.match(d, /Z$/); assert.ok(d.match(/C/g).length <= 12, d); });
test('clé d’une étiquette : stable quand sa valeur change', () => {
  const m = it(), f = a => cles(rend('\\node at (\\a,1) {$x=\\pgfmathprintnumber{\\a}$};\n\\node at (0,0) {B};', { a }, m).etiquettes); assert.deepEqual(f(1), f(2.5)); assert.equal(new Set(f(1)).size, 2);
});
test('le nom d’un point quitte la droite qui le barre, le même décalage à chaque étape', () => {
  const m = it(), S = [1, 2, 3].map(a => rend('\\draw[thick] (0,0) -- (5,5);\n\\fill (\\a,\\a) circle (2pt) node[above right=-1pt] {$M$};', { a }, m)), r = place(S, CADRE, 16); assert.equal(r.poses.size, 1); assert.ok(r.apres < 0.2 * r.avant, `${r.avant} → ${r.apres}`);
  const [k] = r.poses.keys(); S.forEach(s => assert.ok(cles(s.etiquettes).includes(k)));
});
test('graduations, cases et nœuds encadrés restent en place', () => {
  const s = rend('\\draw (0,0) -- (5,4);\n\\foreach \\x in {1,2,3} \\node[below=-3pt] at (\\x,\\x) {$\\x$};\n\\node[draw] at (2,1.6) {boîte};\n\\fill[gray!14,rounded corners=3pt] (3,-3) rectangle (4,-2.4);\n\\node at (3.5,-2.7) {FFF};\n\\draw (5,-3) circle (.5);\n\\node at (5,-3) {mot};\n\\matrix[matrix of math nodes]{a & b\\\\ c & d\\\\};'), r = place([s], [-300, -300, 300, 300], 16);
  for (const p of r.poses.values()) assert.deepEqual([p.x, p.y], [0, 0]);
});
test('les textes d’un tableau restent alignés, même au bord du cadre', () => {
  for (const c of ['\\tableausignes{$0$}{$x$/-0+}', '\\tkzTabInit{$x$/1,$f$/1}{$0$,$1$}\\tkzTabLine{,+,}', '\\tableloi{0,1}{\\x*\\y}']) {
    const s = rend(c); assert.ok(s.etiquettes.length > 3); assert.ok(s.etiquettes.every(e => !e.mv), c);
  }
  assert.ok(rend('\\tableausignes{$0$}{$x$/-0+}\n\\node at (0,3) {libre};').etiquettes.at(-1).mv, 'ce qui suit le tableau reste libre');
});
test('une étiquette trop longue demande de la marge', () => { const r = place([rend('\\node[right] at (7,1) {partie rendue chaque année};')], [240, -200, 300, 0], 16); assert.ok(Math.max(...r.marges) > 20, `${r.marges}`); });
test('lisibilité : coupée, superposées, barrée', () => {
  const l = lisibilite([rend('\\node at (7.4,1) {coupée};\n\\node at (2,1) {$AB$};\n\\node at (2.2,1.1) {$CD$};\n\\draw[thick] (3,3) -- (6,3);\n\\node at (4,3) {barrée};')], CADRE, 16); assert.deepEqual([l.coupees, l.superposees, l.barrees], [1, 1, 1]);
});
test('un trait transparent ne gêne pas, une transformation est suivie', () => {
  assert.equal(traits(rend('\\draw[opacity=0] (0,0) -- (1,0);').svg).length, 0);
  const [t] = traits([{ t: 'g', a: { transform: 'translate(10 5) scale(2)' }, e: [{ t: 'path', a: { d: 'M0 0L3 4', stroke: '#000', 'stroke-width': 1 } }] }].map(g => ({ ...g, e: g.e.map(e => ({ ...e, a: { ...e.a, stroke: 'rgba(0,0,0,1)' } })) }))); assert.deepEqual(t.L, [[10, 5], [16, 13]]);
});
test('traits : jamais trop pâles, tirets entiers aux deux bouts d’un segment fixe', () => {
  assert.equal(rend('\\draw (0,0) -- (1,1);').svg[0].a['stroke-width'], 0.9); assert.ok(rend('\\draw[very thin] (0,0) -- (1,1);').svg[0].a['stroke-width'] < 0.6);
  const T = rend('\\draw[dashed] (0,0) -- (3,0);').svg[0].a['stroke-dasharray'].split(' ').map(Number), n = (120 + T[1]) / (T[0] + T[1]); assert.ok(Math.abs(n - Math.round(n)) < 1e-2, `${n}`);
  const m = it(), a = x => rend('\\draw[dashed] (0,0) -- (\\x,0);', { x }, m).svg[0].a['stroke-dasharray']; a(1); assert.equal(a(2), a(2.3), 'un segment qui s’allonge garde son motif');
});
test('le cadre protège la hauteur mesurée de la ligne, accents et indices inclus', () => {
  const s = rend('\\node[draw] at (1,0) {Énergie};');
  const r = place([s], CADRE, 16);
  assert.ok(r.marges[3] >= s.etiquettes[0].h / 2 + 1);
});
