import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete, palette } from '../src/index.js';
import { protege } from '../src/protection.js';

const rend = (code, k = 40) => new Interprete({ palette: palette(), police: 14, mesure: t => ({ w: 5 * t.replace(/[\\${}]/g, '').length, h: 12 }) }).rend(code, { k });
const noeuds = L => L.flatMap(n => (n.e ? noeuds(n.e) : [n]));
const chiffres = d => [...d.matchAll(/-?\d*\.?\d+(?:e-?\d+)?/g)].map(Number);

test('l’angle coloré s’arrête au bord des côtés déjà tracés', () => {
  const code = ep => `\\draw[line width=${ep}pt] (0,0) -- (3,0) (0,0) -- (0,3);\n\\path pic[fill=orange,angle radius=1cm] {angle=A--O--B};`;
  const debut = '\\coordinate (O) at (0,0); \\coordinate (A) at (3,0); \\coordinate (B) at (0,3);\n';
  const secteur = c => chiffres(noeuds(rend(debut + c).svg).filter(n => n.a.fill && n.a.fill !== 'none').at(-1).a.d);
  const [x, y] = secteur(code(4)), demi = (4 * 14 * 0.0964) / 2;
  assert.ok(Math.abs(x - demi) < 0.05 && Math.abs(-y - demi) < 0.05, `sommet en ${x}, ${y}`);
  // Sans côté tracé, rien n'est à protéger : le secteur part du sommet, comme en TikZ.
  assert.deepEqual(secteur('\\path pic[fill=orange,angle radius=1cm] {angle=A--O--B};').slice(0, 2).map(Math.abs), [0, 0]);
});

test('un point garde sa taille quand la figure est agrandie, un disque suit l’échelle', () => {
  const rayon = (code, k) => { const X = chiffres(noeuds(rend(code, k).svg).at(-1).a.d).filter((_, i) => i % 2 === 0); return (Math.max(...X) - Math.min(...X)) / 2; };
  const petit = rayon('\\fill (0,0) circle (2pt);', 38), grand = rayon('\\fill (0,0) circle (2pt);', 160);
  assert.ok(petit > 2 && grand < 1.4 * petit, `${petit} puis ${grand}`);
  assert.equal(rayon('\\fill (0,0) circle (1pt);', 160), rayon('\\fill (0,0) circle (1.5pt);', 160), 'des points d’une même figure se valent');
  assert.ok(Math.abs(rayon('\\fill (0,0) circle (.07);', 160) - 11.2) < 0.1, 'un rayon en centimètres reste un rayon');
  assert.ok(rayon('\\fill (0,0) circle (8pt);', 160) > 40);
});

test('les nombres d’un axe restent alignés, même quand une courbe les traverse', () => {
  const s = rend('\\repere{-4:4}{-3:3}\n\\draw[red,thick] plot[domain=-4:4,samples=200] (\\x,{sin(deg(4*\\x))});', 45);
  const E = protege(s, { cadre: [-400, -400, 400, 400], papier: 1, statique: true }).etiquettes.filter(e => e.repere?.startsWith('x:'));
  assert.ok(E.length > 5);
  assert.equal(new Set(E.map(e => e.y.toFixed(2))).size, 1, E.map(e => e.y).join());
});

test('un axe de pgfplots choisit assez de nombres, chacun en face de son trait', () => {
  const s = rend('\\begin{axis}[axis lines=middle,xmin=-3,xmax=3,ymin=-2,ymax=8,grid=major,width=7cm,height=6cm]\\addplot[domain=-2.8:2.8]{x^2-1};\\end{axis}', 50);
  const de = a => s.etiquettes.filter(e => e.repere?.startsWith(a)).map(e => +e.repere.slice(2)).sort((x, y) => x - y);
  assert.deepEqual(de('x:'), [-3, -2, -1, 1, 2]);
  assert.deepEqual(de('y:').filter(y => y > 0), [2, 4, 6]);
  const place = protege(s, { cadre: [-500, -500, 500, 500], papier: 1, statique: true }).etiquettes.filter(e => e.repere?.startsWith('x:'));
  assert.equal(new Set(place.map(e => e.y.toFixed(1))).size, 1);
});
