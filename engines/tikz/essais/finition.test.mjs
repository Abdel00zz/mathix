/* La finition d'une figure fixe : ordre de peinture, axes, quadrillage, tirets. */
import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { protege } from '../src/protection.js';

const k = 40, mesure = (t, f) => ({ w: t.replace(/\\[a-z]+|[${}]/g, '').trim().length * 0.5 * f.taille, h: 1.15 * f.taille });
const rend = (code, e = {}) => new Interprete({ palette: palette('clair'), mesure, police: 14 }).rend(code, { k, ...e });
const plat = (N, axe) => N.flatMap(n => (n.t === 'g' ? plat(n.e, axe || n.axe) : [axe ? { ...n, axe } : n]));
const nombres = d => (d.match(/-?\d+(?:\.\d+)?/g) || []).map(Number);

test('une surface pâle passe sous les axes, et reste sur le quadrillage', () => {
  const s = rend('\\repere{-2:3}{-2:3}\n\\fill[blue!18] (0,0) rectangle (2,1);\n\\fill[black] (1,0) circle (2pt);');
  const N = plat(s.svg), aire = N.findIndex(n => n.a.fill === palette('clair').couleur('blue!18')), axe = N.findIndex(n => n.axe), point = N.findIndex(n => n.a.class === 'mt-pastille');
  assert.ok(aire > 0 && aire < axe && axe < point, `${aire} ${axe} ${point}`);
});
test('un cache blanc et ce qui le couvre gardent leur place', () => {
  const N = plat(rend('\\repere{-2:3}{-2:3}\n\\fill[white] (-1,-1) rectangle (2,2);\n\\fill[blue!18] (0,0) rectangle (1,1);').svg), pal = palette('clair');
  const blanc = N.findIndex(n => n.a.fill === pal.couleur('white')), bleu = N.findIndex(n => n.a.fill === pal.couleur('blue!18'));
  assert.ok(N.findLastIndex(n => n.axe) < blanc && blanc < bleu);
});
test('un rond vide masque le trait qu’il arrête, pas l’objet posé dedans', () => {
  const rang = c => { const N = plat(rend(c).svg); return [N.findIndex(n => n.vide), N.length]; };
  assert.deepEqual(rang('\\filldraw[draw=black,fill=white] (1,1) circle (0.1);\n\\draw (0,0) -- (1,1);\n\\draw (1,1) -- (3,0);'), [2, 3]);
  assert.deepEqual(rang('\\filldraw[draw=black,fill=white] (1,1) circle (0.1);\n\\fill (1,1) circle (0.04);'), [0, 2]);
  assert.deepEqual(rang('\\filldraw[draw=black,fill=white] (1,1) circle (2);\n\\draw (0,0) -- (1,1);'), [-1, 2], 'un grand disque est un objet, pas une valeur exclue');
});
test('aucune graduation sur le bout d’un axe', () => {
  const N = plat(rend('\\repere[sans grille]{-2:3.4}{-1:2.4}').svg).filter(n => n.axe && n.a.stroke && !n.a.d.includes('C') && n.a.d.split('M').length === 2).map(n => nombres(n.a.d));
  assert.ok(N[0][0] < -2 * k - 5 && N[1][1] > k + 5, JSON.stringify(N));
});
test('le filet s’interrompt derrière les nombres, qui restent centrés', () => {
  const s = rend('\\repere{-3.5:3.4}{-2.5:2.4}'), E = protege(s, { cadre: [-200, -200, 200, 200], papier: 1 }).etiquettes.filter(e => e.repere?.includes(':'));
  assert.equal(E.length, 8);
  for (const e of E) { const [axe, v] = e.repere.split(':'), t = axe === 'x' ? e.x - v * k : e.y + v * k; assert.ok(Math.abs(t) < 0.6, `${e.repere} : ${t}`); }
});
test('des tirets pleins aux deux bouts, à chaque coin, et sans reprise sur un cercle', () => {
  const T = c => plat(rend(c).svg).map(n => String(n.a['stroke-dasharray']).split(' ').map(Number));
  const somme = L => L.reduce((a, b) => a + b, 0);
  const [L] = T('\\draw[dashed] (2,0) -- (2,1.5) -- (0,1.5);'); assert.equal(L.length % 2, 0);
  assert.ok(Math.abs(somme(L.slice(0, -1)) - 3.5 * k) < 0.05, 'le motif finit avec le trait');
  let x = 0, coin = false; L.forEach((v, i) => { if (i % 2 === 0 && x < 1.5 * k - 1 && x + v > 1.5 * k + 1) coin = true; x += v; }); assert.ok(coin, 'un tiret tourne avec le coin');
  const [C] = T('\\draw[dashed] (0,0) circle (1.3);'), n = (2 * Math.PI * 1.3 * k) / somme(C); assert.ok(Math.abs(n - Math.round(n)) < 0.02, `${n}`);
  for (const M of T('\\draw[dashed] (0,0) -- (3,0) (0,1) -- (1.7,1) (0,2) -- (0,3.1);').entries()) { const l = [3, 1.7, 1.1][M[0]] * k, [d, g] = M[1], q = (l + g) / (d + g); assert.ok(Math.abs(q - Math.round(q)) < 0.01, `${l} : ${q}`); }
});

test('une boule cachée disparaît en entier, reflet compris', () => {
  const vus = (op) => plat(rend(`\\begin{scope}[opacity=${op}]\\boule{(1,1)}\\boule[nom=$2$]{(3,1)}\\end{scope}`).svg)
    .filter((n) => n.t === 'path').map((n) => (n.a.opacity ?? 1) * Math.max(n.a.fill && n.a.fill !== 'none' ? n.a['fill-opacity'] ?? 1 : 0, n.a.stroke && n.a.stroke !== 'none' ? n.a['stroke-opacity'] ?? 1 : 0));
  assert.equal(vus(0).length, 3, 'une boule et son reflet, une boule numérotée sans reflet');
  assert.ok(vus(0).every((o) => o === 0));
  assert.ok(vus(0.5).every((o) => o === 0.5));
});

test('en thème sombre, une boule est plus claire du côté de la lumière', () => {
  const clarte = (c) => c.match(/\d+/g).slice(0, 3).reduce((t, v) => t + +v, 0);
  for (const c of ['red', 'red!76', 'gray!12']) {
    const r = new Interprete({ palette: palette('sombre'), mesure, police: 14 }).rend(`\\shade[ball color=${c}] (0,0) circle (1);`, { k });
    // Les teintes du dégradé, du point éclairé vers le bord.
    const tons = [...new Set(JSON.stringify(r.defs).match(/rgb\([\d,]+\)/g).map(clarte))];
    assert.ok(tons.length >= 2 && tons[0] > tons[1], `${c} : ${tons}`);
  }
});
