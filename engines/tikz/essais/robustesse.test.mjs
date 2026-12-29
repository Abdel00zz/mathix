/* Ce qu'un auteur de LaTeX écrit vraiment : commandes à arguments délimités, conditions partout, dessins nommés,
   repères de l'espace, circuits. Et une lecture tolérante qui dit tout ce qui ne va pas, sans perdre la figure. */
import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { compile } from '../src/expression.js';

const r = String.raw;
const moteur = () => new Interprete({ palette: palette('clair'), mesure: t => ({ w: t.length * 7, h: 14 }) });
const rend = (code, m = moteur()) => m.rend(code, { k: 40, variables: {}, points: {} });
const pt = (code, n = 'P') => rend(code).points.get(n).p;
const proche = (a, b, e = 1e-6) => a.forEach((x, i) => assert.ok(Math.abs(x - b[i]) < e, `${a} ≠ ${b}`));
const mots = code => rend(code).etiquettes.map(e => e.tx);
const traces = s => { const R = [], va = L => L.forEach(q => (q.t === 'g' ? va(q.e || []) : R.push(q))); va(s.svg); return R; };

test('commandes de l’auteur : arguments délimités, facultatifs, commande qui ouvre un tracé', () => {
  proche(pt(r`\def\pose(#1)#2;{\coordinate (#1) at (#2);} \pose(P)3,2;`), [3, 2]);
  proche(pt(r`\newcommand{\marque}[2][5]{\coordinate (P) at (#1,#2);} \marque{1}`), [5, 1]);
  proche(pt(r`\newcommand{\marque}[2][5]{\coordinate (P) at (#1,#2);} \marque[4]{1}`), [4, 1]);
  proche(pt(r`\NewDocumentCommand{\marque}{O{2} m r()}{\coordinate (P) at ({#1+#2},#3);} \marque{1}(7)`), [3, 7]);
  proche(pt(r`\def\repere#1{\draw (#1,0) -- (#1,2)} \repere{3} coordinate (P);`), [3, 2]);
  proche(pt(r`\def\route{(0,0) -- (2,0) -- (2,3)} \draw \route coordinate (P);`), [2, 3]);
});
test('conditions : dans un chemin, une coordonnée, une étiquette, une option', () => {
  proche(pt(r`\def\n{1} \draw (0,0) \ifnum\n=1 -- (4,1) \else -- (0,5) \fi coordinate (P);`), [4, 1]);
  proche(pt(r`\def\n{2} \coordinate (P) at ({1+\n \ifnum\n=2 +10 \fi},0);`), [13, 0]);
  assert.deepEqual(mots(r`\foreach \i in {-1,0,4}{\ifnum\i=-1\else\ifnum\i=0 \node at (0,0) {nul};\else\node at (0,\i) {\i};\fi\fi}`), ['nul', '4']);
  assert.deepEqual(mots(r`\def\x{100} \node at (0,0) {\pgfmathsetmacro\p{int(log10(\x))}\ifnum\p=0 un \else puissance \p\fi};`), ['puissance 2']);
  assert.deepEqual(mots(r`\ifnumless{3}{5}{\node at (0,0) {oui};}{\node at (0,0) {non};} \ifthenelse{4 < 2}{\node at (0,0) {vrai};}`), ['oui']);
  assert.match(JSON.stringify(rend(r`\newif\ifcadre \tikzset{cadre/.is if=cadre} \tikzset{cadre=true} \ifcadre \draw[red] (0,0) -- (1,0); \fi`).svg), /"path"/);
});
test('clés, noms calculés et listes', () => {
  proche(pt(r`\tikzset{ecart/.initial=2} \tikzset{ecart/.get=\e} \coordinate (P) at (\e,0);`), [2, 0]);
  proche(pt(r`\foreach \n/\v in {a/1,b/6}{\expandafter\xdef\csname\n large\endcsname{\v}} \coordinate (P) at (\csname blarge\endcsname,0);`), [6, 0]);
  proche(pt(r`\readlist\L{4,7,9} \coordinate (P) at (\L[2],\Llen);`), [7, 3]);
  assert.equal(mots(r`\readlist\L{4,7,9} \foreachitem\v\in\L{\node at (\vcnt,0) {\v};}`).length, 3);
  proche(pt(r`\begin{tikzpicture}[declare constant={cote=3;}] \coordinate (P) at (cote,0); \end{tikzpicture}`), [3, 0]);
});
test('evaluate accepte un petit programme, même mal parenthésé', () => {
  proche(pt(r`\foreach \i [evaluate={\a=2*\i; \b=(\a+1;}] in {3}{\coordinate (P) at (\a,\b);}`), [6, 7]);
});
test('un pic nommé donne son nom à ses points', () => {
  const s = rend(r`\tikzset{pics/tige/.style={code={\foreach \i in {0,1}{\coordinate (-p\i) at (0,\i);} \draw (-p0) -- (-p1);}}} \pic (A) at (1,0) {tige}; \pic (B) at (4,0) {tige};`);
  proche(s.points.get('A-p1').p, [1, 1]); proche(s.points.get('B-p0').p, [4, 0]);
});
test('un nom ne se lit qu’une fois : le point suivant commence un nouveau tracé', () => {
  proche(pt(r`\draw (0,0) -- (1,2) coordinate (P) (3,3) -- (4,4);`), [1, 2]);
});
test('matrice à cases vides, ancre inconnue, équerre vers cycle', () => {
  assert.ok(rend(r`\matrix (m) [matrix of nodes, nodes in empty cells] {a & \\ & b \\}; \draw (m-1-2) -- (m-2-1);`).points.get('m-1-2'));
  assert.ok(rend(r`\node[draw] (a) at (0,0) {x}; \draw (a.sortie haute) -- (2,0);`).ignores.some(x => x.includes('sortie haute')));
  assert.equal(traces(rend(r`\def\bord{(0,2) -- (3,1)} \fill (0,0) -- \bord |- cycle;`)).length, 1);
});
test('repère de l’espace : tikz-3dplot', () => {
  proche(pt(r`\tdplotsetmaincoords{90}{0} \begin{scope}[tdplot_main_coords]\coordinate (P) at (1,5,2);\end{scope}`), [1, 2], 1e-3);
  proche(pt(r`\tdplotsetmaincoords{0}{0} \tdplotsetcoord{P}{2}{90}{60}`), [2 * Math.cos(Math.PI / 3), 2 * Math.sin(Math.PI / 3)], 1e-3);
  assert.ok(traces(rend(r`\tdplotsetmaincoords{60}{110} \tdplotdrawarc[red]{(0,0,0)}{1}{0}{80}{}{}`)).length);
});
test('circuit : le fil s’arrête aux bornes, les étiquettes restent droites', () => {
  const s = rend(r`\begin{circuitikz} \draw (0,0) to[R, l=$R$, i=$i$, v=$u$, *-o] (4,0) to[C] (4,-3) node[ground] {}; \end{circuitikz}`);
  assert.deepEqual(s.ignores, []); assert.deepEqual(s.etiquettes.map(e => e.tx).sort(), ['$R$', '$i$', '$u$']); assert.ok(s.etiquettes.every(e => !e.rot));
  const fil = traces(s).find(q => /^M0 0L/.test(q.a.d || '')).a.d, bornes = fil.match(/-?[\d.]+(?= )/g).map(Number);
  assert.ok(bornes[1] > 40 && bornes[1] < 80, fil); // le premier morceau de fil finit avant le milieu (80 px)
});
test('circuit : bornes d’un amplificateur, style européen, tension notée + et −', () => {
  const s = rend(r`\begin{circuitikz}[european] \draw (0,0) node[op amp] (A) {} (A.out) -- (3,0); \coordinate (P) at (A.+); \draw (0,-3) to[R] (3,-3); \end{circuitikz}`);
  assert.ok(s.points.get('P').p[0] < -1); assert.deepEqual(s.ignores, []);
  assert.ok(traces(rend(r`\begin{circuitikz}[american voltages] \draw (0,0) to[R, v=$u$] (3,0); \end{circuitikz}`)).length > traces(rend(r`\begin{circuitikz} \draw (0,0) to[R] (3,0); \end{circuitikz}`)).length);
});
test('lecture tolérante : chaque faute est située, le reste se dessine', () => {
  const code = r`\draw (0,0) -- (1,1);
\draw (0,0) -- (absent);
\inconnue{3};
\begin{scope}
  \node at (perdu) {a};
  \node at (1,1) {b};
\end{scope}
\draw (2,2) -- (3,3);`;
  assert.throws(() => rend(code), /absent/);
  const m = moteur(); m.tolerant = true; const s = rend(code, m);
  assert.deepEqual(s.fautes.map(f => f.ligne), [2, 3, 5]); assert.equal(traces(s).length, 2); assert.deepEqual(s.etiquettes.map(e => e.tx), ['b']);
  m.tolerant = false; assert.throws(() => rend(code, m), /absent/); // la lecture stricte reste la règle
});
test('lecture tolérante : une instruction illisible n’emporte pas la suivante', () => {
  const m = moteur(); m.tolerant = true;
  const s = rend(r`\begin{tikzpicture}
\draw (0,0) -- ;
\draw[thick] (0,0) -- (1,0);
\begin{inconnu} \end{inconnu}
\fill (2,2) circle (1);
\end{tikzpicture}`, m);
  assert.equal(traces(s).length, 2); assert.equal(s.fautes[0].ligne, 2); assert.ok(s.fautes.length >= 2);
});
test('une figure trop lourde s’arrête, même en lecture tolérante', () => {
  const m = moteur(); m.tolerant = true;
  assert.throws(() => rend(r`\foreach \i in {1,...,900}{\foreach \j in {1,...,900}{\coordinate (P) at (\i,\j);}}`, m), /trop lourde/);
});
test('un texte de macro se cherche dans l’ordre des calculs', () => {
  const env = { lire: n => ({ a: '2*\\b', b: 3 })[n], fonction: () => undefined, alea: () => 0.5, radians: false };
  assert.equal(compile(r`\a+1`)(env), 7);
});
test('une commande mal écrite : la bonne est proposée', () => {
  assert.throws(() => rend(r`\drwa (0,0) -- (1,1);`), /Vouliez-vous écrire \\draw/); assert.throws(() => rend(r`\newcommand{\triangleRouge}{} \trianglerouge{1}`), /\\triangleRouge/); assert.throws(() => rend(r`\zzz{1}`), /charge : \\zzz$/);
});

test('le signe @ sépare \\xymatrix de ses écarts', () => {
  assert.deepEqual(mots(r`\xymatrix@C=1.6em@R=1.6em{ A \ar[r]^{f} & B }`).map(t => t.replace(/\$/g, '')).sort(), ['A', 'B', '\\small f']);
});

/* ---------- 3.12.0 ---------- */
const chemins = code => traces(rend(code)).filter(q => q.t === 'path');

test('repère fin : une ligne pâle à mi-chemin, les nombres choisis seulement', () => {
  const nu = chemins(r`\repere{-1:3}{-1:2}`).length, fin = chemins(r`\repere[fine]{-1:3}{-1:2}`);
  assert.equal(fin.length, nu + 1);
  assert.equal(chemins(r`\repere[fine=1]{-1:3}{-1:2}`).length, nu);
  const T = o => rend(r`\repere[${'$'}]{-1:3.8}{-1:2.8}`.replace('$', o)).etiquettes.map(e => e.repere).filter(x => /^[xy]:/.test(x));
  assert.deepEqual(T('fine,valeurs x={2},valeurs y={}'), ['x:2']);
  assert.deepEqual(T('fine'), ['x:-1', 'x:1', 'x:2', 'x:3', 'y:-1', 'y:1', 'y:2']);
  assert.deepEqual(T('fine,sans valeurs'), []);
  assert.throws(() => rend(r`\repere[fine=40]{-1:3}{-1:2}`), /de 1 à 10/);
});
test('let avec un nom, dans un calcul puis dans une coordonnée', () => {
  proche(pt(r`\draw let \p{fin}=(3,4), \n{long}={veclen(\x{fin},\y{fin})} in (0,0) -- (\x{fin},\n{long}) coordinate (P);`), [3, 5], 1e-3);
  proche(pt(r`\draw let \p1=(1,2), \p2=(5,2) in (\x1,\y2) -- ($(\p1)!.5!(\p2)$) coordinate (P);`), [3, 2], 1e-3);
});
test('nombres très petits, clés lues, parenthèses doublées', () => {
  proche(pt(r`\pgfmathsetmacro{\e}{1e-26*1e26} \coordinate (P) at (\e,0);`), [1, 0]);
  proche(pt(r`\pgfkeys{/mon/cle/.initial=4} \coordinate (P) at (\pgfkeysvalueof{/mon/cle},0);`), [4, 0]);
  proche(pt(r`\pgfkeys{/mon/.cd, large/.initial=5, autre/.code={rien}} \coordinate (P) at (\pgfkeysvalueof{/mon/large},0);`), [5, 0]);
  proche(pt(r`\pgfkeyssetvalue{/mon/haut}{6} \coordinate (P) at (0,\pgfkeysvalueof{/mon/haut});`), [0, 6]);
  proche(pt(r`\tikzset{@cote/.initial=+} \begin{scope}[@cote=-]\coordinate (P) at (\pgfkeysvalueof{/tikz/@cote}180,0);\end{scope}`), [-180, 0]);
  proche(pt(r`\coordinate (P) at ({((1+2))*2},{(3)});`), [6, 3]);
  proche(pt(r`\foreach \i in {0,...,3}{\ifodd\i\relax\else\coordinate (P) at (\i,0);\fi}`), [2, 0]);
});
test('clé à choix : la valeur choisit le style', () => {
  const s = rend(r`\tikzset{sens/.is choice, sens/gauche/.style={xshift=-2cm}, sens/droite/.style={xshift=2cm}} \coordinate[sens=droite] (P) at (0,0); \begin{scope}[sens=gauche]\coordinate (Q) at (0,0);\end{scope}`);
  proche(s.points.get('Q').p, [-2, 0], 1e-3); assert.equal(s.ignores.length, 0);
});
test('un tracé venu d’un fichier SVG, un sentier « to path », une dérivation', () => {
  assert.ok(chemins(r`\draw svg {M 0 0 L 30 0 L 30 20 z};`).length);
  assert.equal(chemins(r`\draw[to path={-- ++(0,1) -| (\tikztotarget)}] (0,0) to (3,0);`).length, 1);
  assert.ok(chemins(r`\draw l-system [l-system={rule set={F -> F-F++F-F}, axiom=F++F++F, order=2, step=4pt, angle=60}];`).length);
});
test('une découpe ignorée par le cadre n’agrandit pas la figure', () => {
  const large = c => { const b = rend(c).boite; return b && b[2] - b[0]; };
  const a = large(r`\draw (0,0) rectangle (2,1);`), b = large(r`\draw (0,0) rectangle (2,1); \begin{pgfinterruptboundingbox}\draw (0,0) -- (40,0);\end{pgfinterruptboundingbox}`);
  assert.equal(a, b);
});
