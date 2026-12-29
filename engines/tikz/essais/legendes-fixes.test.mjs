import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { brancherCoeur, lisibilite, place } from '../src/coeur.js';
import { finition, lesEtats, pose } from '../src/figure/etiquettes.js';
import { protege } from '../src/protection.js';

const { instance } = await WebAssembly.instantiate(readFileSync(new URL('../../figure_engine.wasm', import.meta.url)));
assert.ok(brancherCoeur(instance.exports));
const cadre = [-100,-100,100,100], pal = palette('clair');
const rend = code => new Interprete({ palette: pal, police: 16, mesure: () => ({ w: 14, h: 18 }) }).rend(code, { k: 40 });
const figure = s => ({
  ox:-100, oy:-100, W:200, H:200, pal, o:{}, D:{}, r:{}, decalages:new Map(),
  poses: place([s], cadre, 16).poses,
});
const points = (noms, cote = 'above') => {
  const horizontal = cote === 'above' || cote === 'below';
  const segment = horizontal ? '(-2,0) -- (2,0)' : '(0,-2) -- (0,2)';
  return '\\draw ' + segment + ';\n' + [...noms].map(n => {
    const p = (n.charCodeAt(0) - 65) / 5;
    return '\\fill (' + (horizontal ? [p,0] : [0,p]) + ') circle (2pt) node[' + cote + '] {$' + n + '$};';
  }).join('\n');
};

test('trois noms serrés gardent leur côté, leur ordre et leur centre commun', () => {
  for (const noms of ['ABC','CBA','BAC']) for (const cote of ['above','below']) {
    const s = rend(points(noms, cote)), copie = structuredClone(s), f = figure(s);
    for (const poses of [f.poses, null]) {
      const r = finition({ ...f, poses }, s, 0);
      assert.equal(r.svg, s.svg);
      const clair = lisibilite([r], cadre, 16);
      assert.equal(clair.superposees + clair.barrees + clair.coupees, 0);
      assert.deepEqual(r.etiquettes.map(e => e.x), [...noms].map(n => ({ A:-8, B:8, C:24 })[n]));
      assert.deepEqual(r.etiquettes.map(e => e.y), s.etiquettes.map(e => e.y));
    }
    assert.deepEqual(s, copie);
  }
});

test('les noms placés à gauche de deux points voisins se partagent l’écart vertical', () => {
  const s = rend(points('AB','left')), r = finition(figure(s), s);
  assert.deepEqual(r.etiquettes.map(e => e.y), [6,-14]);
  assert.deepEqual(r.etiquettes.map(e => e.x), s.etiquettes.map(e => e.x));
});

test('un trait dans la place proposée interdit le déplacement de la paire', () => {
  const s = rend(points('AB') + '\n\\draw (-.2,.2) -- (-.2,.8);'), f = figure(s);
  const r = finition(f,s);
  assert.deepEqual(r.etiquettes, protege(pose(f,s), { cadre }).etiquettes);
  assert.equal(lisibilite([r], cadre, 16).barrees, 0);
});

test('un nom coupé au bord revient sur son point dès que le cadre le permet', () => {
  const s = rend('\\node[above] at (2.45,0) {$A$};');
  const f = { ...figure(s), poses:null };
  const [a] = finition(f, s, 0).etiquettes;
  assert.ok(a.x + a.w / 2 <= 100 && a.x >= 91);
  assert.equal(a.y, s.etiquettes[0].y);
  f.W = 240;
  assert.deepEqual(finition(f, s, 16).etiquettes, s.etiquettes);
});

test('un nom rabattu près du bord garde le sommet dégagé, même sans pastille', () => {
  const s = rend('\\node[right] at (2.45,0) {$M$};');
  const [a] = finition({ ...figure(s), poses:null },s).etiquettes;
  assert.ok(a.x + a.w / 2 <= 100);
  assert.ok(Math.abs(a.x-98) >= a.w/2 + 1 || Math.abs(a.y) >= 0.4*a.h + 1);
});

test('les décalages explicites de l’auteur restent intacts', () => {
  const s = rend('\\node[above=20pt] at (0,0) {$A$};\\node[above] at (.2,0) {$B$};');
  assert.deepEqual(finition(figure(s),s).etiquettes, s.etiquettes);
});

test('une planche fixe optimise la pose courante et ignore les autres étapes et bornes', () => {
  const s = rend(points('ABC')), f = figure(s);
  f.o = { fixe:true, etats:[{ d:2.65 }, { d:2 }, { d:1.2 }] };
  f.D = { type:'animation', reglages:[{}], curseurs:[{ n:'d', min:'0', max:'3' }] };
  assert.deepEqual(lesEtats(f), [{}]);
  assert.deepEqual(finition(f,s).etiquettes.map(e => e.x), [-8,8,24]);
  f.o.fixe = false;
  assert.deepEqual(lesEtats(f), [...f.o.etats, { d:0 }, { d:3 }]);
});

test('pas de redistribution pendant une animation, une interaction ou pour des étiquettes fixes', () => {
  const s = rend(points('ABC')), f = { ...figure(s), poses:null };
  const normale = protege(s,{ cadre }).etiquettes;
  for (const options of [
    { r:{ enMouvement:true } }, { r:{ mobile:true } }, { o:{ etats:[{}, { a:1 }] } },
    { D:{ type:'animation' } }, { D:{ points:[{n:'M'}] } }, { D:{ reglages:[{}] } },
  ]) {
    assert.deepEqual(finition({ ...f, ...options }, s).etiquettes, normale);
  }
  assert.equal(finition({ ...f, D:{ etiquettes:'fixes' } }, s), s);
});
