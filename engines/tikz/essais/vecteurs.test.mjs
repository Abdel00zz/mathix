import { test } from 'node:test';
import assert from 'node:assert/strict';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { equivalents, versLatex } from '../src/latex.js';

const R = String.raw;
const moteur = () => new Interprete({ palette: palette('clair'), police: 16,
  mesure: (_, fmt) => ({ w: fmt.taille * 0.6, h: fmt.taille }) });
const rend = (code, variables = {}, k = 40, m = moteur()) => m.rend(code, { k, variables, points: {} });
const plat = n => n.t === 'g' ? n.e.flatMap(plat) : [n];
// La pointe « -> » est un trait arrondi en deux courbes, les autres sont pleines.
const ouverte = a => a.fill === 'none' && a['stroke-linejoin'] === 'round' && /^M[^C]+C[^C]+C[^CZ]+$/.test(a.d);
const pointes = s => s.svg.flatMap(plat).filter(n => ouverte(n.a) || (n.a.fill && n.a.fill !== 'none' && n.a['fill-opacity'] == null));
/** Le sommet d'une pointe ouverte, au bout de sa première courbe, et la demi-épaisseur de son trait. */
const sommet = a => [...a.d.split('C')[1].trim().split(/[ ,]+/).slice(-2).map(Number), a['stroke-width'] / 2];
const proche = (a, b) => assert.ok(Math.abs(a - b) < 1e-6, a + ' ≠ ' + b);

test('u et v sont agrandis de 10 % dès la mesure, y compris sur un trait et en petit corps', () => {
  const s = rend(R`\node[above] at (0,0) {$\vec u$};
    \draw[->] (0,0) -- (2,0) node[midway,below] {$\vec{v}$};
    \node[font=\small] at (1,1) {$u$};
    \node at (0,2) {\(\overrightarrow{v}\)};
    \node at (1,3) {$v$};
    \node at (1,4) {$\vec u+\vec v$};
    \node at (1,5) {$\vec v_0$};
    \node at (1,6) {$\vec w$};`);
  assert.deepEqual(s.etiquettes.map(e => e.fmt.taille), [17.6, 17.6, 16.02, 17.6, 17.6, 16, 16, 16]);
  for (const e of s.etiquettes) { proche(e.h, e.fmt.taille); proche(e.w, e.fmt.taille * 0.6); }
  const [u, v] = s.etiquettes;
  assert.ok(u.y < -u.h / 2 && v.y > v.h / 2);
});

test('les ailes restent symétriques et les pointes suivent le tracé sans dépasser', () => {
  const [p] = pointes(rend(R`\draw[->,trace=.2] (0,0) -- (3,0);`));
  { const [x, y, e] = sommet(p.a); assert.ok(Math.abs(x + e - 24) < .02); proche(y, 0); }
  const ys = p.a.d.match(/-?[\d.]+/g).map(Number).filter((_, i) => i % 2);
  proche(Math.min(...ys), -Math.max(...ys));
  const [stealth] = pointes(rend(R`\draw[-Stealth] (0,0) -- (3,0);`));
  assert.match(stealth.a.d, /^M120 0L[^C]+Z$/);
  for (const L of [0.01, 0.1, 1]) {
    const [fin, debut] = pointes(rend(R`\draw[<->,ultra thick] (0,0) -- (\L,0);`, { L }));
    const xs = p => p.a.d.match(/-?[\d.]+/g).map(Number).filter((_, i) => !(i % 2));
    const [x1, , e1] = sommet(fin.a), [x0, , e0] = sommet(debut.a);
    assert.ok(Math.abs(x1 + e1 - L * 40) < .02 && Math.abs(x0 - e0) < .02);
    assert.ok(Math.max(...xs(debut)) <= Math.min(...xs(fin)));
  }
});

test('la projection parallèle garde son côté et sa longueur signée avant et après le passage à zéro', () => {
  const code = R`\projete[mesure,decalage=-.35,couleur=teal,avance=\u,sans nom,sans marque]{(0,0)}{(4,0)}{(\x,2)}`;
  const m = moteur();
  for (const k of [30, 60, 120]) for (const x of [2, 0.02, 0, -0.02, -2]) {
    const s = rend(code, { u: 2, x }, k, m);
    assert.deepEqual(s.ignores, []); assert.deepEqual(s.etiquettes, []);
    const [a, h, p] = ['mt-proj-a', 'mt-proj-h', 'H'].map(n => s.points.get(n).p);
    proche(a[0], 0); proche(a[1], -.35); proche(h[0], x); proche(h[1], a[1]); proche(p[0], x); proche(p[1], 0);
    const fleches = pointes(s);
    if (x === 0) assert.equal(fleches.length, 0);
    else {
      const [X, Y, e] = sommet(fleches[0].a);
      assert.ok(Math.abs(X + Math.sign(x) * e - x * k) < .02); proche(Y, .35 * k);
    }
  }
  assert.equal(pointes(rend(code, { u: 1, x: 2 })).length, 0);
  { const [X, Y, e] = sommet(pointes(rend(code, { u: 1.5, x: 2 }))[0].a); assert.ok(Math.abs(X + e - 40) < .02); proche(Y, 14); }
});

test('sur une droite oblique, les deux rappels de la mesure sont orthogonaux et l’export reste du TikZ', () => {
  const code = R`\projete[mesure,decalage=.5,nom=K]{(1,1)}{(5,4)}{(-1,3)}`, s = rend(code);
  const [a, b, h] = ['mt-proj-a', 'mt-proj-h', 'K'].map(n => s.points.get(n).p);
  proche(a[0], .7); proche(a[1], 1.4);
  proche(b[0] - h[0], -.3); proche(b[1] - h[1], .4);
  proche(4 * (-1 - h[0]) + 3 * (3 - h[1]), 0);
  assert.doesNotMatch(versLatex(code, {}, {}, { document: true, equivalents: equivalents(code) }), /\\projete|decalage=/);
  assert.throws(() => rend(R`\projete[mesure,decalage=.5]{(1,1)}{(1,1)}{(-1,3)}`), /deux points distincts/);
});
