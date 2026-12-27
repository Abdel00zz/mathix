import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { brancherCoeur, lisibilite } from '../src/coeur.js';
import { protege } from '../src/protection.js';

const { instance } = await WebAssembly.instantiate(fs.readFileSync(new URL('../../figure_engine.wasm', import.meta.url)), {});
assert.ok(brancherCoeur(instance.exports));
const cadre = [0,0,320,240];
const texte = (x,y,tx = '$A$') => ({ x,y,tx,w:14,h:18,op:1,li:1,mv:2,v:[0,14] });
const ligne = d => ({ t:'path', a:{ d, stroke:'#000', 'stroke-width':2 } });
const scene = (etiquettes, ...svg) => ({ etiquettes, svg, defs:[] });
const verifie = (s, o = {}) => {
  const avant = structuredClone(s);
  const r = protege(s, { cadre, ...o });
  assert.deepEqual(s, avant);
  assert.equal(r.svg, s.svg);
  assert.equal(r.defs, s.defs);
  assert.equal(lisibilite([r], cadre, 16).barrees, 0);
  return r.etiquettes;
};

test('graduation traversée sur un fond coloré, trait et aplat intacts', () => {
  const s = scene([texte(120,100,'$2$')], { t:'rect', a:{ width:320,height:240,fill:'rgb(70,110,150)' } }, ligne('M0 100H300'));
  assert.equal(lisibilite([s],cadre,16).barrees, 1);
  const [a] = verifie(s);
  assert.equal(a.x,120);
  assert.ok(Math.abs(a.y-100)>9);
  assert.equal(a.op,1);
});

test('croisement en zoom et translation, y compris les images intermédiaires', () => {
  const memoire = new Map();
  for (let j = 0; j <= 120; j++) {
    const u = j/120, k = 1 + 1.5*Math.sin(u*Math.PI), x = 150 + 35*u, y = 110 + 8*u;
    const s = scene([texte(x,y),texte(x + (0.5-u)*80*k,y,'$B$')],
      { t:'g', a:{ transform:'translate('+x+' '+y+') scale('+k+')' }, e:[ligne('M-80 -20L80 20')] });
    const E = verifie(s,{ memoire, mobile:true }), [a,b] = E;
    assert.ok(Math.abs(a.x-b.x)>=15 || Math.abs(a.y-b.y)>=19);
    for (const label of [a,b]) assert.equal(E.filter(q => q.tx === label.tx).reduce((op,q) => op+q.op, 0),1);
  }
});

test('texte oblique parallèle à la droite, point et nombre barré préservés', () => {
  const e = { ...texte(90,90), w:70,rot:45 };
  assert.equal(verifie(scene([e],ligne('M10 30L180 200')))[0],e);
  const n = texte(120,105,'$4$');
  assert.equal(verifie(scene([n],ligne('M110 115L130 95')))[0],n);
  const [a] = verifie(scene([texte(50,50)], {t:'circle',a:{cx:50,cy:50,r:4,fill:'#000'}}));
  assert.ok(Math.hypot(a.x-50,a.y-50)>10);
});

test('garder les textes fixes et la caméra hors champ, sans les ramener dans le cadre', () => {
  const e = texte(160,120), f = texte(-5,100);
  const s = scene([e,f],ligne('M0 120H320'));
  assert.equal(protege(s,{ cadre,fixes:true }),s);
  assert.equal(protege(s,{ cadre,mobile:true }).etiquettes[1],f);
});

test('maille étroite, la valeur reste près de son repère et la grille est entière', () => {
  const grille = [];
  for (let x = 0; x < 320; x += 17) grille.push(ligne('M'+x+' 0V240'));
  for (let y = 0; y < 240; y += 17) grille.push(ligne('M0 '+y+'H320'));
  const e = { ...texte(120,110,'$-3$'), w:19, v:[-15,12] };
  const [a] = verifie(scene([e],...grille));
  assert.ok(a.z >= 0.74 && a.z < 1);
  assert.ok(Math.hypot(a.x-e.x,a.y-e.y) < 17);
  assert.equal(a.op,1);
});

test('la caméra entraîne le point sans retard, seule la correction revient en douceur', () => {
  for (const hz of [30,60,120]) {
    const memoire = new Map(), dt = 1000/hz;
    const [depart] = verifie(scene([texte(120,100)],ligne('M0 100H300')), { memoire, dt });
    const dx = depart.x-120, dy = depart.y-100;
    let ecart = Math.hypot(dx,dy);
    assert.ok(ecart > 8);
    for (let j = 1; j <= hz; j++) {
      const x = 120+60*Math.sin(j/hz*Math.PI), y = 100+40*j/hz;
      const [e] = verifie(scene([texte(x,y)]), { memoire, mobile:true, dt });
      assert.ok(Math.abs((e.x-x)*dy - (e.y-y)*dx) < 0.001);
      const nouveau = Math.hypot(e.x-x,e.y-y);
      assert.ok(nouveau <= ecart+0.001 && ecart-nouveau <= 0.1*dt);
      ecart = nouveau;
    }
    assert.ok(ecart < 0.05);
  }
});

test('le passage de l’autre côté d’une droite conserve le texte et les tracés', () => {
  const memoire = new Map();
  let passages = 0;
  for (let y = 80; y <= 125; y++) {
    const E = verifie(scene([texte(150,100)], ligne('M0 '+y+'H320')), { memoire, dt:1000/60 });
    assert.ok(E.every(e => Math.hypot(e.x-150,e.y-86) < 34));
    assert.equal(E.reduce((s,e) => s+e.op,0),1);
    if (E.length === 2) {
      assert.ok(E[1].sortie && Math.abs(E[1].y-E[0].y) > 14);
      passages++;
    }
  }
  assert.ok(passages > 1);
});
