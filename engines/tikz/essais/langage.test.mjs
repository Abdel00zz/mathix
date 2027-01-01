// Ce que l'examen du langage (catalogue.js) a fait corriger : des écritures acceptées, mais sans effet ou mal dessinées.
import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete, palette } from '../src/index.js';

const r = String.raw;
const rend = (code) => { const it = new Interprete({ palette: palette('clair'), mesure: (t) => ({ w: t.length * 7, h: 14 }) }); return { ...it.rend(code, { k: 50, variables: {}, points: {} }), ignores: [...it.ignores] }; };
const plats = (L) => L.flatMap((n) => (n.t === 'g' ? plats(n.e) : [n]));
const traces = (code) => plats(rend(code).svg);
const textes = (code) => rend(code).etiquettes.map((e) => e.tx);

test('une ombre sans valeur se dessine, et chaque genre a la sienne', () => {
  const nu = traces(r`\node[draw,fill=white] {a};`).length;
  for (const [o, plus] of [['drop shadow', 1], ['copy shadow', 1], ['double copy shadow', 2], ['circular glow={fill=orange}', 1]]) assert.ok(traces(r`\node[draw,fill=white,${o}] {a};`).length >= nu + plus, o);
});

test('ybar, xbar et xcomb donnent des barres et des bâtons', () => {
  assert.match(JSON.stringify(traces(r`\draw plot[ybar] coordinates {(0,1) (1,2)};`)), /Z|z/, 'une barre est un contour fermé');
  const batons = traces(r`\draw plot[xcomb] coordinates {(1,0) (2,1)};`).map((n) => n.a.d).join('');
  assert.match(batons, /M0 0L50 0/); assert.match(batons, /M0 -50L100 -50/);
});

test('les registres de TeX se calculent', () => {
  assert.deepEqual(textes(r`\newcount\a \a=3 \advance\a by 2 \multiply\a by 2 \divide\a by 3 \node {$\the\a$};`), ['$3$']);
  assert.equal(traces(r`\newdimen\l \l=2cm \advance\l by 5mm \draw (0,0) -- (\l,0);`)[0].a.d, 'M0 0L125 0');
  assert.equal(traces(r`\newcount\a \loop \draw (\a,0) -- (\a,1); \advance\a by 1 \ifnum\a<3 \repeat`).length, 3);
  assert.deepEqual(rend(r`\advance\parindent by 2pt \draw (0,0) -- (1,0);`).ignores, [], 'une longueur de mise en page reste sans effet');
});

test('un dégradé radial déclaré prend trois arguments, comme dans PGF', () => {
  assert.equal(traces(r`\pgfdeclareradialshading{lune}{\pgfpoint{0cm}{0cm}}{color(0cm)=(white);color(1cm)=(orange)} \shade[shading=lune] (0,0) circle (1);`).length > 0, true);
});

test('un repère lit sa vue, ses petites graduations et ses barres d’erreur', () => {
  const axe = (o, c = r`\addplot[domain=0:2] {x};`) => JSON.stringify(rend(r`\begin{axis}[OPT] CORPS \end{axis}`.replace('OPT', o).replace('CORPS', c)).svg), barres = r`coordinates {(0,1) +- (0,.3) (1,2) +- (0,.2)};`;
  assert.notEqual(axe('minor tick num=1'), axe(''));
  assert.notEqual(axe('view={60}{30}', r`\addplot3[surf,domain=0:1,samples=4] {x*y};`), axe('', r`\addplot3[surf,domain=0:1,samples=4] {x*y};`));
  assert.equal(axe('view={60}{30}', r`\addplot3[surf,domain=0:1,samples=4] {x*y};`), axe('view={{60}{30}}', r`\addplot3[surf,domain=0:1,samples=4] {x*y};`));
  assert.equal(axe('', r`\addplot[error bars/.cd,y dir=both,y explicit] ` + barres), axe('', r`\addplot[error bars/y dir=both,error bars/y explicit] ` + barres));
  assert.notEqual(axe('', r`\addplot[error bars/.cd,y dir=both,y explicit] ` + barres), axe('', r`\addplot ` + barres));
});

test('un nœud de PGF, un inverseur et le texte d’un dessin réutilisable se posent', () => {
  assert.deepEqual(textes(r`\pgfnode{rectangle}{center}{oui}{N}{\pgfusepath{stroke}} \draw (N.east) -- ++(1,0);`), ['oui']);
  assert.deepEqual(rend(r`\draw (0,0) node[spdt] (S) {} (S.out 1) -- ++(1,0) (S.out 2) -- ++(1,0);`).ignores, []);
  assert.deepEqual(textes(r`\tikzset{boite/.pic={\node {\tikzpictext};}} \pic[pic text={$n$}] {boite};`), ['$n$']);
});

test('« every edge » habille tous les liens, et « cap » vaut « line cap »', () => {
  const lien = (o) => traces(r`\begin{scope}[${o}] \draw (0,0) edge (2,0); \end{scope}`)[0].a;
  assert.notEqual(lien('every edge/.style={red}').stroke, lien('').stroke);
  assert.match(lien('every edge/.append style={bend left}').d, /C/);
  assert.equal(traces(r`\draw[line width=5pt,cap=round] (0,0) -- (1,0);`)[0].a['stroke-linecap'], 'round');
});

test('tkz-euclide : les réglages des points et des traits agissent', () => {
  const base = r`\tkzDefPoints{0/0/A,2/0/B} REGLAGE \tkzDrawSegment(A,B) \tkzDrawPoints(A,B)`, d = (x) => JSON.stringify(rend(base.replace('REGLAGE', x)).svg);
  assert.notEqual(d(r`\tkzSetUpPoint[size=6,color=red]`), d(''));
  assert.notEqual(d(r`\tkzSetUpLine[line width=1.2pt,color=blue]`), d(''));
});
