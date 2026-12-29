import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Interprete, palette } from '../src/index.js';
import { brancherCoeur, sectionRust } from '../src/coeur.js';
import { equivalents, versLatex } from '../src/latex.js';
import { SECTIONS } from '../exemples-espace.js';

const { instance: { exports: wasm } } = await WebAssembly.instantiate(
  readFileSync(new URL('../../figure_engine.wasm', import.meta.url)), {}
);
const k = 40;
const orange = palette('clair').couleur('orange');
const deg = Math.PI / 180;
const point = (s, n) => s.points.get('§3' + n);
const chemins = svg => svg.flatMap(g => g.t === 'g' ? chemins(g.e) : g.t === 'path' ? [g.a] : []);
const coupe = s => chemins(s.svg).filter(a => a.stroke === orange || a.fill === orange);
const sphere = (options, az = 0, el = 30) => String.raw`\begin{scope}[3d view={${az}}{${el}}]
  \solide[rayon=2,paralleles=0,fill=none,sommets=O,nom pied=H,point coupe=M,
    style coupe={draw=orange,fill=none},${options}]{sphere}
\end{scope}`;
function rend(code) {
  const s = new Interprete({ palette: palette('clair'), police: 16, mesure: (_, f) => ({ w: f.taille * .6, h: f.taille }) }).rend(code, { k, variables: {} });
  assert.deepEqual(s.ignores, []);
  assert.doesNotMatch(chemins(s.svg).map(a => a.d).join(''), /NaN|Infinity/);
  return s;
}
function proche(p, q, epsilon = 1e-10) {
  assert.equal(p?.length, q.length);
  p.forEach((x, i) => assert.ok(Math.abs(x - q[i]) < epsilon, `${x} ≠ ${q[i]}`));
}
function verifieExport(code, s, noms) {
  const tex = versLatex(code, {}, {}, { document: true, equivalents: equivalents(code) });
  assert.doesNotMatch(tex, /\\solide|point coupe|nom pied|NaN|Infinity/);
  assert.match(tex, /\.\. controls /);
  const coord = new Map([...tex.matchAll(/\\coordinate\s*\((\w+)\)\s*at\s*\(([-.\d]+)cm,\s*([-.\d]+)cm\)/g)]
    .map(([, n, x, y]) => [n, [+x, +y]]));
  for (const n of noms) proche(coord.get(n), s.points.get(n).p, .00051);
  if (!s.points.has('M')) assert.ok(!coord.has('M'));
}

test('les quatre fiches conservent le pied, les distances spatiales et les coordonnées exportées', () => {
  const cas = { 'sphere-exterieur': [2.65, null], 'sphere-tangence': [2, 0], 'sphere-secant': [1.2, 1.6], 'sphere-grand-cercle': [0, 2] };
  assert.deepEqual(new Set(SECTIONS.map(f => f.id)), new Set(Object.keys(cas)));
  for (const { id, code } of SECTIONS) {
    const [d, r] = cas[id], s = rend(code);
    proche(point(s, 'O'), [0, 0, 0]);
    proche(point(s, 'H'), [0, 0, d]);
    if (r === null) assert.ok(!s.points.has('M') && !point(s, 'M'));
    else {
      const [x, y, z] = point(s, 'M');
      proche([Math.hypot(x, y), z, Math.hypot(x, y, z)], [r, d, 2]);
    }
    verifieExport(code, s, r === null ? ['O', 'H'] : ['O', 'H', 'M']);
  }
});

test('opération 7 du WASM — hauteur signée, rayon, perspective orthographique et profondeur', () => {
  assert.equal(sectionRust(2, 1.2, 0, 0), null);
  assert.ok(brancherCoeur(wasm));
  try {
    for (const [h, cas, r] of [[-3, 0, 0], [-2, 1, 0], [-1.2, 2, 1.6], [0, 3, 2], [1.2, 2, 1.6], [2, 1, 0], [3, 0, 0]]) {
      const c = Math.sqrt(3) / 2;
      const seuil = r ? -h / (2 * r * c) : -Math.sign(h);
      proche(sectionRust(2, h, Math.PI / 6, Math.PI / 3),
        [cas, r, Math.abs(h), 0, h * c, r / 2, h * c - r * c / 2, r / 2, seuil, h / 2 + .75 * r]);
    }
    assert.equal(sectionRust(0, 1, 0, 0), null);
    assert.equal(sectionRust(2, NaN, 0, 0), null);
  } finally { brancherCoeur(null); }
});

test('un plan oblique défini par son équation ou trois points garde le même M lorsque la vue change, avec ou sans WASM', () => {
  // 3x + 4y = 17, centre (1, 2, 3), donc OH = 6/5 et HM = 8/5.
  const appels = [];
  const coeur = { ...wasm, process(p, n) {
    const requete = new Float64Array(wasm.memory.buffer, p, n / 8);
    if (requete[0] === 7) appels.push([...requete]);
    wasm.process(p, n);
  } };
  for (const plan of ['(3,4,0):17', '(3,2,3),(-1,5,3),(3,2,4)']) {
    for (const [az, el] of [[0, 30], [90, -30]]) {
      const code = sphere(`centre={(1,2,3)},coupe={${plan}},angle coupe=90`, az, el);
      const local = rend(code);
      assert.ok(brancherCoeur(coeur));
      try {
        const natif = rend(code);
        proche(appels.pop(), [7, 2, 1.2, Math.asin((az ? .6 : -.8) * Math.cos(el * deg)), Math.PI / 2]);
        assert.deepEqual(coupe(natif), coupe(local));
        for (const s of [local, natif]) {
          proche(point(s, 'H'), [1.72, 2.96, 3]);
          proche(point(s, 'M'), [1.72, 2.96, 1.4]);
          proche(s.points.get('M').p, [az ? 2.96 : 1.72, (az ? .86 : 1.48) + 1.4 * Math.cos(el * deg)]);
        }
        verifieExport(code, natif, ['O', 'H', 'M']);
      } finally { brancherCoeur(null); }
    }
  }
});

test('la tangence oblique sur une sphère décentrée produit un seul point, y compris avec une normale inversée', () => {
  for (const plan of ['(1,2,2):17', '(-1,-2,-2):-17']) {
    const s = rend(sphere(`centre={(1,2,3)},coupe={${plan}}`));
    proche(point(s, 'H'), [5 / 3, 10 / 3, 13 / 3]);
    proche(point(s, 'M'), point(s, 'H'));
    const traces = coupe(s);
    assert.equal(traces.length, 1);
    assert.equal(traces[0].fill, orange);
    assert.match(traces[0].d, /C.*Z$/);
  }
});

test('les arcs avant et caché se raccordent sur le contour de la sphère sans facettes', () => {
  const options = 'coupe={(0,0,1):1.2}';
  const s = rend(sphere(options + ',paralleles=3,meridiens=4'));
  for (const { d } of chemins(s.svg)) {
    assert.match(d, /C/);
    assert.doesNotMatch(d, /[LHV]/);
  }
  const arcs = coupe(s);
  assert.equal(arcs.length, 2);
  const visible = arcs.find(a => !a['stroke-dasharray']);
  const cache = arcs.find(a => a['stroke-dasharray']);
  const xy = a => a.d.match(/-?\d+(?:\.\d+)?/g).map(Number);
  const avant = xy(visible), arriere = xy(cache);
  for (const [a, b] of [[avant, arriere], [arriere, avant]]) {
    proche(a.slice(0, 2), b.slice(-2), .011);
    proche([Math.hypot(a[0], a[1])], [2 * k], .011);
  }
  assert.deepEqual(coupe(rend(sphere(options + ',cachees=none'))), [visible]);
  assert.equal(coupe(rend(sphere(options, 0, 0))).length, 1);
  assert.equal(coupe(rend(sphere(options, 0, 90))).length, 1);
});

test('compatibilité de base, nom coupe et des 72 points de construction historiques', () => {
  const code = String.raw`\solide[base={(1,2,-2)},rayon=2,sommets=O,coupe={(0,0,1):1.2},nom coupe=K]{sphere}
\draw (K1) -- (K) -- (K72);`;
  const s = rend(code);
  proche(point(s, 'O'), [1, 2, 0]);
  proche(point(s, 'K'), [1, 2, 1.2]);
  for (let i = 0; i < 72; i++) {
    const a = 5 * i * deg;
    proche(point(s, 'K' + (i + 1)), [1 - 1.6 * Math.sin(a), 2 + 1.6 * Math.cos(a), 1.2]);
  }
  verifieExport(code, s, ['O', 'K', 'K1', 'K72']);
});
