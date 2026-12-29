import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';

const R = String.raw;
const moteur = () => new Interprete({ palette: palette('clair'), police: 14 });
const rend = (code, variables = {}, it = moteur()) => it.rend(code, { k: 40, variables });
const feuilles = n => n.t === 'g' ? n.e.flatMap(feuilles) : [n.a];
const chemins = (...args) => rend(...args).svg.flatMap(feuilles);
const motif = a => a['stroke-dasharray'].split(' ').map(Number);
const proche = (v, but, marge = 1e-3) => assert.ok(Math.abs(v - but) < marge, `${v} ≠ ${but}`);

test('les points restent distincts même en trait épais, et la projection finit par un point', () => {
  for (const graisse of ['thin', 'thick', 'ultra thick']) {
    let pas = 0;
    for (const style of ['densely dotted', 'dotted', 'loosely dotted']) {
      const [a] = chemins(R`\draw[${style},${graisse}] (0,0) -- (2,0);`);
      const [d, g] = motif(a);
      assert.equal(a['stroke-linecap'], 'round');
      assert.ok(g - a['stroke-width'] > .7);
      assert.ok(d + g > pas);
      pas = d + g;
      proche((80 - d) / pas, Math.round((80 - d) / pas));
    }
  }
});

test('le tiret-point a un point rond bien visible et deux tirets entiers aux extrémités', () => {
  const [a] = chemins(R`\draw[dashdotted,thick] (0,0) -- (3,0);`);
  const [d, g, p, h] = motif(a);
  assert.equal(a['stroke-linecap'], 'round');
  assert.ok(p < 0.1 && g === h && g > a['stroke-width']);
  const n = (120 - d) / (d + g + p + h);
  proche(n, Math.round(n));
  const [perso] = chemins(R`\draw[line cap=rect,dash pattern=on 4pt off 2pt on 1pt off 3pt] (0,0) -- (2,0);`);
  assert.equal(perso['stroke-linecap'], 'square');
  assert.equal(motif(perso).length, 4);
});

test('l’allongement du trait conserve un pas de pointillé stable', () => {
  const it = moteur();
  const pas = x => motif(chemins(R`\draw[dotted,thick] (0,0) -- (\x,0);`, { x }, it)[0]);
  pas(1);
  assert.deepEqual(pas(2), pas(2.2));
});

test('une extrémité répétée garde la direction de la flèche, dans les deux sens', () => {
  const normal = chemins(R`\draw[<->] (0,0) -- (2,0);`);
  const repete = chemins(R`\draw[<->] (0,0) -- (0,0) -- (2,0) -- (2,0);`);
  assert.equal(normal.length, 3);
  assert.deepEqual(repete.map(a => a.d), normal.map(a => a.d));
});

test('une flèche brisée reste attachée au coude même si son dernier côté mesure deux pixels', () => {
  const [fut, tete] = chemins(R`\draw[->] (0,0) -- (2,0) -- (2,.05);`);
  assert.match(fut.d, /L80 0L80 -/);
  const [, x, bout] = tete.d.match(/ ([-\d.]+) ([-\d.]+)C/).map(Number);
  assert.ok(x === 80 && Math.abs(bout - tete['stroke-width'] / 2 + 2) < .02);
  const y = tete.d.match(/-?[\d.]+/g).map(Number).filter((_, i) => i % 2);
  assert.ok(y.every(v => v <= 0 && v >= -2));
});

test('shorten franchit un coude et oriente la pointe selon le segment restant', () => {
  const [,fin] = chemins(R`\draw[->,shorten >=.25cm] (0,0) -- (2,0) -- (2,.1);`);
  const [,debut] = chemins(R`\draw[<-,shorten <=.25cm] (2,.1) -- (2,0) -- (0,0);`);
  assert.match(fin.d, / 73\.64 0C/);
  assert.equal(fin.d, debut.d);
});

test('le lissage garde la diagonale d’un fond fermé implicitement', () => {
  const [triangle] = chemins(R`\fill[red] (0,0) -- (2,0) -- (2,2);`);
  const [rectangle] = chemins(R`\fill[red] (0,0) rectangle (2,2);`);
  assert.notEqual(triangle['shape-rendering'], 'crispEdges');
  assert.equal(rectangle['shape-rendering'], 'crispEdges');
});

test('le cadre conserve les sommets exacts des courbes, y compris entre deux quarts', () => {
  const s = rend(R`\draw (0,0) .. controls (0,3) and (0,0) .. (1,0);`);
  // y(t) = 9t(1−t)² atteint 4/3 à t = 1/3. Le trait mesure 0,9 px.
  proche(s.boite[1], -40 * 4 / 3 - .45);
  const m = rend(R`\draw (0,0) .. controls (3,0) and (3,0) .. (0,1);`);
  proche(m.boite[2], 90 + .45);
});
