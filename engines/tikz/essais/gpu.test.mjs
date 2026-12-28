import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete, palette } from '../src/index.js';
import { equivalents } from '../src/latex.js';
import { accelere, nappeFond, nappeSeule } from '../src/gpu.js';

const surface = (n = 16) => '\\solide[maille=' + n + ',fill=blue!25,draw=blue!50,z={(\\x*\\x-\\y*\\y)/3}]{surface}';
const axe = '\\draw[red,->] (0,0) -- (1,2);';
const rend = code => new Interprete({ palette: palette(), police: 16 }).rend(code, { k: 40 });

test('isoler la première nappe préserve les tracés superposés et les groupes de découpe', () => {
  const mesh = rend(surface()).svg[0];
  const [a,b] = rend(axe+axe).svg;
  const groupe = (e, attr={}) => ({ t:'g', a:attr, e });
  const scene = [groupe([mesh,a]), b];
  const plan = nappeFond(scene);
  assert.equal(plan.nappe.n, 256);
  assert.deepEqual(plan.dessus, [a,b]);
  assert.equal(nappeSeule(scene), null);
  assert.equal(nappeFond([a,mesh]), null);
  assert.equal(nappeFond([groupe([mesh],{transform:'scale(2)'})]), null);
  assert.equal(nappeFond([groupe([mesh],{'clip-path':'url(#a)'})]), null);
  assert.equal(nappeFond(rend(surface(14)).svg), null);
  assert.equal(nappeFond(rend(surface() + axe).svg).dessus.length, 1);
});

test('les deux lignes de projection du shader retrouvent les sommets SVG, même en vue tournée', () => {
  const code = '\\begin{scope}[3d view={27}{-41},rotate=12,scale=1.45,shift={(1,-2)}]' + surface() + '\\end{scope}';
  const {svg} = rend(code);
  const q = nappeSeule(svg);
  const projette = (m,p) => m[0]*p[0]+m[1]*p[1]+m[2]*p[2]+m[3];
  q.V.forEach((p,i) => {
    assert.ok(Math.abs(projette(q.projX,p)-q.sommets[i][0]) < 1e-8);
    assert.ok(Math.abs(projette(q.projY,p)-q.sommets[i][1]) < 1e-8);
  });
  const latex = [...equivalents(code).values()].flat().join('');
  assert.equal(latex.match(/\\path\[/g).length, q.n);
  assert.equal(svg[0].e.length, q.n);
  assert.equal(q.faces[0].couleur, svg[0].e[0].a.fill);
});

test('un maillage immobile est transféré une fois, les variations de taille réutilisent le tampon', t => {
  const reservations = [], copies = [], appels = [], clips = [];
  let perdu = false;
  const gl = new Proxy({
    drawingBufferWidth: 200, drawingBufferHeight: 160,
    createProgram: () => ({}), createShader: () => ({}), createBuffer: () => ({}),
    getProgramParameter: () => true, isContextLost: () => perdu,
    bufferData: (_, octets) => reservations.push(octets),
    bufferSubData: (_, off, arr, debut, longueur) => copies.push(longueur),
    drawArraysInstanced: (_, premier, points, n) => appels.push([points,n]),
    scissor: (...v) => clips.push(v),
  }, { get: (cible,cle) => cible[cle] ?? (() => {}) });
  const documentAvant = globalThis.document;
  t.after(() => { if (documentAvant) globalThis.document = documentAvant; else delete globalThis.document; });
  const toile = { setAttribute(){}, addEventListener(){}, removeEventListener(){}, remove(){}, getContext: () => gl };
  globalThis.document = { createElement: () => toile };
  const gpu = accelere({ insertBefore(){}, querySelector(){} }, false, () => {});
  const r = { x0: -20, y0: -25, w: 200, h: 160, decoupe: [-11,-4,110,117] };
  const q = nappeSeule(rend(surface(16)).svg), petit = nappeSeule(rend(surface(15)).svg);
  assert.ok(gpu.dessine(q,r));
  assert.ok(gpu.dessine(q,{ ...r, x0: -10 }));
  assert.ok(gpu.dessine(petit,r));
  assert.deepEqual(reservations, [256*12*4]);
  assert.deepEqual(copies, [256*12,225*12]);
  assert.deepEqual(appels, [[4,256],[4,256],[4,225]]);
  assert.deepEqual(clips[0], [8,21,112,119]);
  perdu = true;
  assert.equal(gpu.dessine(q,r), false);
  assert.equal(appels.length, 3);
  gpu.detruit();
});
