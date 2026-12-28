import assert from 'node:assert/strict';
import test from 'node:test';
import { ajoutePoint, dessineTraces } from '../src/figure/traces.js';
import { versLatex, Interprete, palette } from '../src/index.js';

test('Une traîne bornée conserve l’ordre, même avec un tour complet et une coupure', () => {
  const chemin = [];
  const toile = {
    setTransform() {},
    clearRect() {},
    beginPath() {},
    stroke() {},
    setLineDash() {},
    moveTo(x) {
      chemin.push(['M', x]);
    },
    lineTo(x) {
      chemin.push(['L', x]);
    },
  };
  const trace = { p: [], max: 5, o: 'blue', dessine: 0 };
  const figure = {
    k: 1,
    traces: [trace],
    W: 20,
    H: 20,
    ox: 0,
    oy: 0,
    it: { applique: () => ({ s: { col: 'blue', op: 1 } }), epais: () => 1 },
    r: { canevas: () => false, toile: { width: 20, height: 20, getContext: () => toile } },
  };
  for (let i = 1; i <= 12; i++) ajoutePoint(figure, trace, i, 0);
  trace.coupe = true;
  ajoutePoint(figure, trace, 13, 0);
  ajoutePoint(figure, trace, 14, 0);
  ajoutePoint(figure, trace, 14, 0);
  assert.equal(trace.p.length, 10);
  dessineTraces(figure);
  assert.deepEqual(chemin, [
    ['M', 11],
    ['L', 12],
    ['M', 13],
    ['L', 14],
  ]);
  const code = versLatex('', {}, {}, { traces: [trace] });
  assert.doesNotMatch(code, /NaN/);
  assert.match(code, /coordinates \{\(11,0\) \(12,0\)\};[\s\S]*coordinates \{\(13,0\) \(14,0\)\};/);
});

test('Un seul tracé SVG pour le fond et le contour, avec deux opacités', () => {
  const it = new Interprete({ palette: palette('clair') });
  const code = String.raw`\filldraw[fill=blue,draw=red,fill opacity=.2,draw opacity=.6] (1,1) circle (1);`;
  const s = it.rend(code, { k: 42, variables: {} });
  assert.equal(s.svg.length, 1);
  const a = s.svg[0].a;
  assert.equal(a['fill-opacity'], 0.2);
  assert.equal(a['stroke-opacity'], 0.6);
  assert.notEqual(a.stroke, a.fill);
});
