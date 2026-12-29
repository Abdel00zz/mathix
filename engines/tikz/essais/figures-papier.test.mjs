import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Interprete, palette, brancherCoeur, directives } from '../src/index.js';
import { EXEMPLES } from '../exemples.js';
import { ALGEBRE } from '../exemples-algebre.js';
import { ANALYSE } from '../exemples-analyse.js';
import { DIFFERENTIELLE } from '../exemples-differentielle.js';
import { SECTIONS } from '../exemples-espace.js';

const r = String.raw;
const wasm = readFileSync(new URL('../../figure_engine.wasm', import.meta.url));
assert.ok(brancherCoeur((await WebAssembly.instantiate(wasm)).instance.exports));
const rend = (code, k = 40) => {
  const it = new Interprete({ palette: palette('clair'), police: 15, mesure: t => ({ w: t.length * 7, h: 16 }) });
  const s = it.rend(code, { k });
  assert.deepEqual(s.ignores, []);
  assert.deepEqual(s.fautes, []);
  assert.doesNotMatch(JSON.stringify(s.svg), /NaN|Infinity/);
  return s;
};
function proche(p, q) {
  assert.ok(Math.hypot(p[0]-q[0], p[1]-q[1]) < .0001, `${p} au lieu de ${q}`);
}

test('la galerie donne douze figures autonomes et fixes à deux échelles', () => {
  const exemples = [...SECTIONS, ...ALGEBRE, ...ANALYSE, ...DIFFERENTIELLE];
  assert.equal(exemples.length, 12);
  for (const { id, code } of exemples) {
    assert.equal(EXEMPLES.filter(f => f.id === id).length, 1, id);
    const d = directives(code);
    assert.ok(d.description && !d.rotation && !d.simulation && !d.reglages.length && !d.points.length, id);
    for (const echelle of [38, 63]) {
      const s = rend(code, echelle);
      assert.ok(s.svg.length && s.etiquettes.length, id);
    }
  }
});

test('on grid aligne les centres indépendamment des tailles, y compris en diagonale', () => {
  const s = rend(r`\begin{tikzpicture}[on grid,node distance=2cm and 3cm]
    \node[draw,minimum width=1.4cm] (A) at (1,1) {A};
    \node[right=of A,draw] (B) {Plus long};
    \node[above left=of B] (C) {C};
    \node[below right=2cm of A] (D) {D};
    \node[on grid=false,right=of B,draw] (E) {E};
    \end{tikzpicture}`);
  proche(s.points.get('B').p, [4,1]);
  proche(s.points.get('C').p, [1,3]);
  proche(s.points.get('D').p, [1+Math.SQRT2, 1-Math.SQRT2]);
  assert.ok(s.points.get('E').p[0] > 7);
});

test('les orientations polaires, étiquettes et branches partagent les directions cardinales', () => {
  const s = rend(r`\node[draw,label=east:E] (O) at (0,0) {O}
    [grow=north east,level distance=2cm,parent anchor=north east,child anchor=south west]
    child {node[draw] (A) {A}};
    \coordinate (B) at (north east:2);`);
  proche(s.points.get('A').p, s.points.get('B').p);
  assert.ok(s.etiquettes.find(e => e.tx === 'E').x > 0);
});

test('les coins de la page suivent le papier et son orientation', () => {
  for (const [options, w, h] of [['a4paper',21,29.7],['landscape,a5paper',21,14.8],['letterpaper',21.59,27.94]]) {
    const s = rend(r`\documentclass[${options}]{article}
      \begin{document}\begin{tikzpicture}
      \coordinate (A) at (current page.south west);
      \coordinate (B) at (current page.north east);
      \coordinate (C) at (current page.center);
      \end{tikzpicture}\end{document}`);
    proche(s.points.get('A').p, [0,0]);
    proche(s.points.get('B').p, [w,h]);
    proche(s.points.get('C').p, [w/2,h/2]);
  }
});

test('une paire entre accolades conserve les coordonnées du repère', () => {
  const s = rend(r`\begin{axis}[width=\textwidth,height=.5\textwidth,xmin=0,xmax=5,ymin=0,ymax=4]
    \coordinate (P) at (axis cs:{3,2});
    \coordinate (Q) at (axis cs:3,2);
    \end{axis}`);
  proche(s.points.get('P').p,s.points.get('Q').p);
});

test('les options des formes changent effectivement leurs contours', () => {
  const s = rend(r`\node[draw,diamond,aspect=2] (D) at (0,0) {D};
    \node[draw,isosceles triangle,isosceles triangle apex angle=30] (T) at (3,0) {T};
    \node[draw,trapezium,trapezium stretches,trapezium left angle=45,trapezium right angle=135] (P) at (6,0) {P};
    \node[draw,cloud,cloud puffs=13,cloud puff arc=90] at (0,3) {C};`);
  const {w,h} = s.points.get('D').b;
  assert.equal(w, 2*h);
  const t = s.points.get('T').b;
  assert.ok(Math.abs(2*Math.atan(t.h/(2*t.w))-Math.PI/6)<1e-8);
  const p = s.points.get('P').b.pg;
  assert.ok(Math.abs(p[0][0]-p[3][0]-p[1][0]+p[2][0])<1e-6);
  assert.ok(JSON.stringify(s.svg).split('C').length >= 14);
});
