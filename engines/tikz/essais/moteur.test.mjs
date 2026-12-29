/* node --test essais/*.test.mjs  (aucune dépendance, aucun navigateur) */
import test from 'node:test';
import assert from 'node:assert/strict';
import { compile } from '../src/expression.js';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { directives } from '../src/directives.js';
import { Simulation } from '../src/simulation.js';
import { portion, scenario, chronologie, ALLURES } from '../src/animation.js';
import { versLatex, equivalents } from '../src/latex.js';
import { EXEMPLES } from '../exemples.js';

const envDe = V => ({ lire: n => V[n], fonction: () => undefined, alea: () => 0.5, radians: false });
const val = (s, V = {}) => compile(s)(envDe(V));
const moteur = () => new Interprete({ palette: palette('clair'), mesure: t => ({ w: t.length * 7, h: 14 }) });
const rend = (code, o = {}) => moteur().rend(code, { k: 40, variables: {}, points: {}, ...o });
const pt = (code, n = 'P', o) => rend(code, o).points.get(n).p;
const proche = (a, b, e = 1e-6) => [].concat(a).forEach((x, i) => assert.ok(Math.abs(x - [].concat(b)[i]) < e, `${a} ≠ ${b}`));

test('expressions', () => {
  proche(val('2+3*4^2'), 50); proche(val('sin(30)+cos(60)'), 1); proche(val('sqrt(16)/2'), 2); proche(val('-2^2'), -4);
  proche(val('\\x^2', { x: -3 }), 9); proche(val('mod(7,3)'), 1); proche(val('1>0 ? 5 : 6'), 5); proche(val('max(1,4,2)'), 4); proche(val('deg(pi)'), 180);
});
test('coordonnées, contrôlées avec pdflatex', () => {
  proche(pt('\\coordinate (P) at (60:2);'), [1, Math.sqrt(3)]);
  proche(pt('\\coordinate (A) at (0,0); \\coordinate (B) at (4,2); \\coordinate (P) at ($(A)!.5!(B)$);'), [2, 1]);
  proche(pt('\\coordinate (A) at (0,0); \\coordinate (B) at (4,0); \\coordinate (C) at (1,3); \\coordinate (P) at ($(A)!(C)!(B)$);'), [1, 0]);
  proche(pt('\\coordinate (A) at (1,2); \\coordinate (B) at (4,0); \\coordinate (P) at (A -| B);'), [4, 2]);
  proche(pt('\\begin{scope}[shift={(5,5)}]\\coordinate (P) at ($(1,1)+(2,0)$);\\end{scope}'), [8, 6]);
  proche(pt('\\begin{scope}[rotate=90]\\coordinate (P) at (1,0);\\end{scope}'), [0, 1]);
  proche(pt('\\path[name path=a] (0,0) -- (2,2); \\path[name path=b] (0,2) -- (2,0); \\path[name intersections={of=a and b,by=P}];'), [1, 1], 1e-3);
});
test('un style posé dans un scope y reste', () => {
  const s = rend('\\begin{scope}[every node/.style={draw}]\\node at (0,0) {a};\\end{scope}\\node at (3,0) {b};');
  assert.equal(s.svg.length, 1);
});
test('foreach, remember, ifnum', () => {
  proche(pt('\\foreach \\i [remember=\\s as \\p (initially 0)] in {1,...,5} {\\pgfmathsetmacro{\\s}{\\p+\\i}\\coordinate (P) at (\\s,0);}'), [15, 0]);
  proche(pt('\\coordinate (P) at (0,0); \\ifnum 3>2 \\coordinate (P) at (7,0); \\fi'), [7, 0]);
});
test('une instruction inchangée n’est pas recalculée', () => {
  const m = moteur(), c = '\\draw (0,0) -- (1,1);\n\\draw (0,0) -- (\\a,1);', r = a => m.rend(c, { k: 40, variables: { a }, points: {} }).svg.slice();
  const x = r(1), y = r(2); assert.equal(x[0], y[0]); assert.notEqual(x[1], y[1]);
});
test('erreurs situées à la bonne ligne', () => {
  for (const [c, l, m] of [['\\draw (0,0) -- (1,1);\n\n\\draw (Z) -- (1,1);', 3, /Point inconnu/], ['\\draw (0,0) -- (1,1);\n\\draw (0,0) -- (', 2, /./], ['\\draw (0,0) -- (1,0);\n\\bidule;', 2, /./]]) assert.throws(() => rend(c), e => e.name === 'ErreurTikz' && e.ligne === l && m.test(e.message), c);
  assert.throws(() => directives('\\draw (0,0);\n%! curseur a'), e => e.ligne === 2);
  assert.throws(() => rend('\\foreach \\x in {1,...,1000000} \\draw (0,0) -- (\\x,1);'), /trop longue/);
});
test('le texte est échappé', () => { assert.ok(!JSON.stringify(rend('\\node at (0,0) {<img src=x onerror=alert(1)>};').svg).includes('<img')); });
test('simulation : précision et choc', () => {
  const D = directives('%! etat y=4, v=0\n%! derive y=\\v, v=-10\n%! evenement \\y<0 : v=-0.5*\\v, y=0'), V = {}, S = new Simulation(D, V, envDe(V));
  S.init(); let choc = null, av = 0; for (let i = 0; i < 480 && !choc; i++) { S.avance(1 / 240); if (V.v > av + 1) choc = [V.t, V.v]; av = V.v; }
  assert.ok(Math.abs(choc[0] - Math.sqrt(0.8)) < 1 / 240 + 1e-6); proche(choc[1], Math.sqrt(80) / 2, 0.05);
  const D2 = directives('%! etat x=1, v=0\n%! derive x=\\v, v=-\\x'), W = {}, T = new Simulation(D2, W, envDe(W)); T.init(); for (let i = 0; i < 2400; i++) T.avance(1 / 240); proche(W.x, Math.cos(W.t), 1e-8);
});
test('point limité à un ou deux intervalles', () => {
  assert.deepEqual(directives('%! point M = (1,1) sur courbe {\\x} dans -3:3').points[0].dans, ['-3', '3']);
  assert.deepEqual(directives('%! point M = (1,1) dans -3:3 -2:2 pas 0.5').points[0].dans, ['-3', '3', '-2', '2']);
});
test('export LaTeX', () => {
  const s = versLatex('%! curseur a=2 [0:3:1] {a}\n\\begin{tikzpicture}[scale=2]\n\\draw[blue] (0,0) -- (\\a,{\\a^2});\n\\end{tikzpicture}', { a: 3 }, { M: [1, 2] }, { document: true });
  for (const x of ['\\def\\a{3}', '(\\a)^2', 'scale=2', '\\coordinate (M) at (1,2)', '\\documentclass']) assert.ok(s.includes(x), x + '\n' + s); assert.ok(!s.includes('%!'));
});
test('toute la galerie se dessine sans option ignorée', () => {
  for (const x of EXEMPLES) {
    const D = directives(x.code), V = { t: 0 }, C = {}, env = { ...envDe(V), lire: n => V[n] ?? (C[n] && C[n](env)) }, P = {};
    D.calculs.forEach(([n, s]) => { C[n] = compile(s); }); [...D.bascules, ...D.choix, ...D.curseurs].forEach(c => { V[c.n] = compile(c.v)(env); });
    D.points.forEach(p => { P[p.n] = [compile(p.x)(env), compile(p.y)(env)]; [V[p.n + 'x'], V[p.n + 'y']] = P[p.n]; }); D.etat.forEach(([n, s]) => { V[n] = compile(s)(env); }); for (const n in C) V[n] = C[n](env);
    const s = rend(x.code, { variables: V, points: P }); assert.ok(s.svg.length + s.etiquettes.length > 0, x.id); assert.deepEqual([...s.ignores], [], x.id);
  }
});

test('une variable dans l’argument d’une commande TeX est remplacée', () => {
  const tx = (code, V = {}) => rend(code, { variables: V }).etiquettes.at(-1).tx;
  assert.equal(tx('\\node at (0,0) {$\\sqrt{\\s}$};', { s: 5 }), '$\\sqrt{5}$');
  assert.equal(tx('\\node at (0,0) {$\\frac{\\a}{\\b}=\\dfrac{\\sqrt{\\a}}{2}$};', { a: 1.5, b: -2 }), '$\\frac{1{,}5}{-2}=\\dfrac{\\sqrt{1{,}5}}{2}$');
  assert.equal(tx('\\newcommand{\\v}[1]{\\vec{#1}}\\node at (0,0) {$\\v{u}+\\overline{\\v{w}}$};'), '$\\vec{u}+\\overline{\\vec{w}}$');
  assert.equal(tx('\\node at (0,0) {$\\overrightarrow{AB}\\cdot\\text{a b}$};', { a: 3 }), '$\\overrightarrow{AB}\\cdot\\text{a b}$');
});

test('export LaTeX : \\num devient une commande de pgf', () => {
  const t = versLatex('\\node at (0,0) {$\\num{2*\\a}$};', { a: 3 });
  assert.doesNotMatch(t, /\\num\b/);
  assert.match(t, /\\pgfmathparse\{2\*\\a\}\\pgfmathprintnumber/);
});

/* ---------- animations ---------- */
const traits = s => JSON.stringify(s.svg);
const fermes = (a, b, e) => assert.ok(Math.abs(a - b) < e, `${a} ≠ ${b}`);
test('trace : le trait s’arrête à la bonne longueur, puis redevient le tracé normal', () => {
  const S = [{ p0: [0, 0], g: [{ p: [3, 0] }, { p: [3, 1] }] }];
  proche(portion(S, 0, 0.5).S[0].g.at(-1).p, [2, 0]); proche(portion(S, 0.25, 0.875).S[0].p0, [1, 0]); proche(portion(S, 0.25, 0.875).S[0].g.at(-1).p, [3, 0.5]);
  assert.equal(portion(S, 0, 1).S, S); assert.deepEqual(portion(S, 0.5, 0.5).S, []);
  const c = (o, u) => traits(rend(`\\draw[->,thick${o}] (0,0) .. controls (1,2) and (2,2) .. (3,0);`, { variables: { u } }));
  assert.equal(c(',trace=\\u', 1), c('', 1)); assert.equal(c(',trace=\\u', 0), '[]'); assert.notEqual(c(',trace=\\u', 0.5), c('', 1));
});
test('trace : le quart d’un cercle s’arrête à 90°', () => {
  const d = rend('\\draw[trace=0.25] (0,0) circle (1);').svg[0].a.d, [x, y] = d.split(' ').slice(-2).join(' ').match(/-?[\d.]+/g).slice(-2).map(Number);
  fermes(x, 0, 0.3); fermes(y, -40, 0.3);
});
test('gestes : le cadre automatique est celui de la figure achevée, à tout instant', () => {
  const c = '\\draw[trace=\\u,->] (0,0) -- (3,2);\n\\fill[pousse=\\u] (1,1) circle (2pt);\n\\filldraw[fill=blue!10,trace=\\u] (0,0) rectangle (2,1);\n\\node[ecris=\\u] at (4,4) {fin};\n\\node[vient={(0,0):\\u},cerne=\\u,pulse=\\u,monte=\\u] at (5,1) {$a$};';
  const b = u => rend(c, { variables: { u } }).boite, B = b(1);
  for (const u of [0, 1e-9, 0.02, 0.5, 0.98, 1.06, -0.2]) { const s = rend(c, { variables: { u } }); assert.ok(!/NaN|Infinity/.test(traits(s) + JSON.stringify(s.etiquettes)), `u=${u}`); proche(s.boite, B, 2); assert.deepEqual(s.ignores, []); }
});
test('gestes sur un texte : place, taille, part écrite', () => {
  const e = (o, u) => rend(`\\node[${o}] at (2,1) {$x$};`, { variables: { u } }).etiquettes[0];
  proche([e('vient={(0,1):\\u}', 0.5).x, e('vient={(0,1):\\u}', 1).x], [40, 80]); assert.equal(e('ecris=\\u', 0.5).part, 0.5); assert.equal(e('ecris=\\u', 1).part, undefined);
  assert.equal(e('ecris=\\u', 0).op, 0); proche(e('pulse=\\u', 0.5).z, 1.12); assert.equal(e('pulse=\\u', 1).z, undefined); assert.equal(e('pousse=\\u', 0.5).z, 0.5);
});
test('un nœud animé garde sa place pour les traits qui s’y attachent', () => {
  const p = u => rend('\\node[draw,pousse=\\u,vient={(9,9):\\u}] (A) at (1,1) {a};\\coordinate (P) at (A.east);', { variables: { u } }).points.get('P').p;
  proche(p(0.1), p(1));
});
test('chronologie : temps successifs, cascade, attente, allures', () => {
  const c = chronologie(scenario('u=1 1s | 0.5s | v=2, w=3 ~cascade 1s | u=0 ~rebond 1s'), { u: 0, v: 0, w: 0 });
  assert.equal(c.duree, 3800); proche([c.a(0).u, c.a(500).u, c.a(1200).u, c.a(3800).u], [0, 0.5, 1, 0]); proche([c.a(1600).w, c.fin.w], [0, 3]);
  assert.equal(c.repos(1000), 500); assert.equal(c.repos(500), 0); assert.ok(c.a(1700).v > 0);
  for (const [n, f] of Object.entries(ALLURES)) { proche([f(0), f(1)], [0, 1]); if (n !== 'rebond' && n !== 'elastique') for (let t = 0; t < 1; t += 0.05) assert.ok(f(t + 0.05) >= f(t), n); }
  assert.ok(ALLURES.rebond(0.7) > 1); assert.equal(chronologie(scenario('u=1, z=4'), { u: 1 }).duree, 0);
  assert.throws(() => scenario('u=1 ~vite'), /Allure inconnue/); assert.throws(() => scenario('u=\\a'), /Mouvement illisible/); assert.throws(() => scenario('u=1.2.3'), /Mouvement illisible/);
});
test('export LaTeX : les gestes sont définis dans le préambule', () => assert.match(versLatex('\\draw[trace=\\u] (0,0) -- (1,1);', { u: 1 }), /tikzset\{trace\/\.style=\{opacity/));

/* ---------- géométrie plane, espace, schémas, gestes de la version 2.3 ---------- */
const S = String.raw, TRI = S`\tkzDefPoints{0/0/A,5/0/B,1.4/3.6/C}`;
const d2 = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
const poses = (code, ...N) => { const P = rend(code).points; return N.map(n => P.get(n).p); };
const distDroite = (m, a, b) => Math.abs((b[0] - a[0]) * (m[1] - a[1]) - (b[1] - a[1]) * (m[0] - a[0])) / d2(a, b);
test('géométrie : centres d’un triangle, contrôlés par leur définition', () => {
  const c = n => poses(S`${TRI}\tkzDefTriangleCenter[${n}](A,B,C)\tkzGetPoint{P}`, 'P', 'A', 'B', 'C');
  { const [p, a, b, k] = c('circum'); proche([d2(p, a), d2(p, a)], [d2(p, b), d2(p, k)]); }
  { const [p, a, b, k] = c('in'); proche([distDroite(p, a, b), distDroite(p, a, b)], [distDroite(p, b, k), distDroite(p, a, k)]); }
  { const [p, a, b, k] = c('ortho'); proche([(p[0] - a[0]) * (k[0] - b[0]) + (p[1] - a[1]) * (k[1] - b[1]), (p[0] - k[0]) * (b[0] - a[0])], [0, 0]); }
  { const [f, a, b, k] = c('feuerbach'), [i] = c('in'); proche(d2(f, i), distDroite(i, a, b)); }
});
test('géométrie : transformations, intersections, tangentes', () => {
  const t = (o, m = 'C') => pt(S`${TRI}\tkzDefPointBy[${o}](${m})\tkzGetPoint{P}`);
  proche(t('rotation=center A angle 90', 'B'), [0, 5]); proche(t('reflection=over A--B'), [1.4, -3.6]); proche(t('translation=from A to B'), [6.4, 3.6]); proche(t('homothety=center A ratio -2', 'B'), [-10, 0]); proche(t('symmetry=center B', 'A'), [10, 0]); proche(t('projection=onto A--B'), [1.4, 0]);
  { const p = t('inversion=center A through B'); proche(Math.hypot(...p) * Math.hypot(1.4, 3.6), 25); }
  { const [p, q] = poses(S`${TRI}\tkzInterCC(A,B)(B,A)\tkzGetPoints{P}{Q}`, 'P', 'Q'); proche([d2(p, [0, 0]), d2(p, [5, 0]), d2(q, [5, 0])], [5, 5, 5]); }
  { const [s] = poses(S`\tkzDefPoints{0/0/O,1.5/0/R,4/1/P}\tkzDefTangent[from=P](O,R)\tkzGetPoints{S}{T}`, 'S'); proche([Math.hypot(...s), s[0] * (4 - s[0]) + s[1] * (1 - s[1])], [1.5, 0]); }
  proche(pt(S`\begin{scope}[scale=2]\tkzDefPoints{0/0/A,1/0/B}\tkzDefEquilateral(A,B)\tkzGetPoint{P}\end{scope}`), [1, Math.sqrt(3)]);
  assert.throws(() => rend(S`\tkzDefPoints{0/0/A,1/0/B,0/1/C,1/1/D}\tkzInterLL(A,B)(C,D)`), /parallèles/);
  assert.throws(() => rend(S`\tkzTrucMachin(A,B)`), /non prise en charge/);
});
test('métamorphose : départ et arrivée exacts, contour toujours fermé', () => {
  const c = u => traits(rend(S`\draw[devient={(0,0) circle (1):\u}] (-1,-1) rectangle (1,1);`, { variables: { u } }));
  assert.equal(c(0), traits(rend(S`\draw (-1,-1) rectangle (1,1);\path (0,0) circle (1);`))); assert.match(c(0.5), /Z"/); assert.ok(!/NaN/.test(c(0.3)));
  assert.equal(JSON.parse(c(1))[0].a.d, rend(S`\draw (0,0) circle (1);`).svg[0].a.d);
});
test('suit, zoom et deforme mènent au bon endroit', () => {
  const b = (c, u) => rend(c, { variables: { u } }).svg;
  assert.match(JSON.stringify(b(S`\fill[suit={(0,0) -- (3,0):\u}] (0,0) circle (3pt);`, 0.5)), /translate\(60 0\)/);
  proche(pt(S`\begin{scope}[zoom={(1,1):2}]\coordinate (P) at (2,1);\end{scope}`), [3, 1]);
  assert.match(b(S`\begin{scope}[deforme={\x+\y,\y:\u}]\draw (0,0) -- (0,1);\end{scope}`, 1)[0].a.d, /L40 -40$/);
});
const solide = (o, t, vue = '32}{22') => rend(S`\begin{scope}[3d view={${vue}}]\solide[${o}]{${t}}\end{scope}`);
const segments = s => JSON.stringify(s.svg).split('"stroke-dasharray":"').length - 1;
test('espace : les trois arêtes cachées d’un cube, et elles seules', () => {
  const chemins = []; const va = L => L.forEach(n => (n.e ? va(n.e) : chemins.push(n.a))); va(solide('arete=2,fill=none', 'cube').svg);
  const nb = a => a.d.split('M').length - 1; const total = f => chemins.filter(f).reduce((t, a) => t + nb(a), 0); assert.deepEqual([total(a => a['stroke-dasharray']), total(a => !a['stroke-dasharray'])], [3, 9]);
  assert.equal(segments(solide('arete=2,cachees=none', 'cube')), 0);
});
test('espace : section d’un cube par un plan', () => {
  const n = o => { const P = solide(`arete=2,nom coupe=M,${o}`, 'cube').points; let k = 0; while (P.get('M' + (k + 1))) k++; return k; };
  assert.equal(n('coupe={(1,-1,1):0}'), 6); assert.equal(n('coupe={(1,-1,1):2}'), 3); assert.equal(n('coupe={(0,0,1):0}'), 4); assert.equal(n('coupe={(0,0,1):5}'), 0);
  assert.equal(n('sommets={A,B,C,D,E,F,G,H},coupe={A,C,F}'), 3);
});
test('espace : tous les solides se dessinent, de tous les côtés, sans valeur perdue', () => {
  for (const t of ['cube', 'pave', 'prisme', 'pyramide', 'tronc', 'tetraedre', 'octaedre', 'dodecaedre', 'icosaedre', 'cylindre', 'cone', 'sphere', 'tore', 'plan', 'revolution', 'surface']) for (const v of ['0}{0', '32}{22', '-120}{-40', '10}{90']) { const s = solide('', t, v); assert.ok(s.svg.length, t); assert.ok(!/NaN|Infinity/.test(traits(s)), `${t} ${v}`); assert.deepEqual(s.ignores, [], t); }
  for (const t of ['cube', 'pyramide', 'dodecaedre', 'cylindre', 'cone']) for (const u of [0.01, 0.5, 1]) assert.ok(!/NaN/.test(traits(solide(`patron=${u}`, t))), t);
  assert.throws(() => solide('', 'patate'), /Solide inconnu/); assert.throws(() => solide('coupe={A,B,C}', 'cube'), /Point de l’espace inconnu/);
});
test('espace : le patron d’un cube à plat garde six carrés de même côté', () => {
  const P = []; const va = L => L.forEach(n => (n.e ? va(n.e) : n.a.fill !== 'none' && P.push(n.a.d))); va(solide('arete=2,patron=1', 'cube', '0}{90').svg); assert.equal(P.length, 6);
  for (const d of P) { const q = d.match(/-?[\d.]+/g).map(Number); fermes(Math.hypot(q[2] - q[0], q[3] - q[1]), 80, 0.1); }
});
test('schémas : dessinés sans option ignorée, erreurs claires, commande de l’auteur prioritaire', () => {
  for (const c of [S`\droitegraduee[nom=$x$]{-4:4}`, S`\intervalle{]-2;3]}`, S`\intervalle{[2;+\infty[}`, S`\accolade{(0,0)}{(4,0)}{$n$}`, S`\cote{(0,0)}{(4,0)}{$4$}`, S`\cercletrigo[valeurs]{135}`, S`\chaine[avance=1.5]{$x$/f/g,$y$/h,$z$}`, S`\arbre[avance=1]{$A$:$1$ {$B$,$C$},$D$}`, S`\pie[avance=.6]{45/a,55/b}`, S`\champ{-\y,\x}{-1:1}{-1:1}`, S`\champ[pente]{\x-\y}{-1:1}{-1:1}`, ...['', 'A', 'B', 'inter', 'union', 'diff', 'sym', 'hors'].map(r => S`\venn[region=${r || '{}'},univers]{A}{B}`), S`\moustache{1,2,3,4,5}`, S`\modeleaire{$a$,$b$}{$c$}`]) { const s = rend(c); assert.ok(s.svg.length, c); assert.deepEqual(s.ignores, [], c); }
  assert.throws(() => rend(S`\moustache{5,4,3,2,1}`), /dans l’ordre/); assert.throws(() => rend(S`\droitegraduee{0}`), /début:fin/); assert.throws(() => rend(S`\champ{\x,\y}{0:9:.01}{0:9:.01}`), /pas/);
  assert.equal(rend(S`\newcommand{\arbre}[1]{\node at (0,0) {#1};}\arbre{ok}`).etiquettes[0].tx, 'ok');
});
test('export LaTeX : solides et schémas deviennent du TikZ ordinaire', () => {
  const code = S`\begin{scope}[3d view={30}{20}]\solide[arete=2]{cube};\end{scope}
\droitegraduee{0:3}
\tkzDefPoints{0/0/A,1/0/B}\tkzDrawSegment(A,B)`;
  rend(code); const s = versLatex(code, {}, {}, { equivalents: equivalents(code) });
  assert.ok(!/\\solide|\\droitegraduee/.test(s), s); assert.match(s, /\\path\[line width=/); assert.match(s, /\\foreach \\mtx in \{0,1,2,3\}/); assert.match(s, /tkz-euclide/); assert.ok(!/NaN|undefined|null/.test(s), s);
});
test('une figure qui tourne ne garde pas en mémoire ses anciennes images', () => {
  const m = moteur(), c = S`\begin{scope}[3d view={\a}{20}]\solide[arete=2]{cube}\end{scope}\cercletrigo{\a}`;
  for (let a = 0; a < 200; a++) m.rend(c, { k: 40, variables: { a }, points: {} }); assert.ok(m.memo.size < 40, String(m.memo.size));
});

/* ---------- 2.4 : repères, diagrammes, programmation ---------- */
const net = (code, o) => { const r = rend(code, o), s = JSON.stringify(r.svg); assert.ok(!/NaN|Infinity|undefined/.test(s), code); assert.deepEqual([...(r.ignores || [])], [], code); return r; };
const textes = r => r.etiquettes.map(e => e.tx);
test('repères : logarithme, polaire, groupe, 3D, niveaux', () => {
  const L = net(S`\begin{semilogyaxis}[xmin=0,xmax=4,ymin=1,ymax=10000]\addplot[domain=0:4]{10^x};\coordinate (P) at (axis cs:2,100);\coordinate (A) at (axis cs:0,1);\coordinate (B) at (axis cs:4,10000);\end{semilogyaxis}`), p = n => L.points.get(n).p;
  proche(p('P'), [(p('A')[0] + p('B')[0]) / 2, (p('A')[1] + p('B')[1]) / 2], 1e-6); assert.ok(textes(L).some(t => /10\^\{?2/.test(t)));
  const O = net(S`\begin{polaraxis}[ymax=2]\addplot[domain=0:360]{2};\coordinate (O) at (axis cs:0,0);\coordinate (P) at (axis cs:0,2);\coordinate (Q) at (axis cs:90,2);\end{polaraxis}`), q = n => O.points.get(n).p;
  proche(q('P')[0] - q('O')[0], q('Q')[1] - q('O')[1], 1e-6); proche(q('Q')[0], q('O')[0], 1e-6);
  for (const c of [S`\begin{groupplot}[group style={group size=2 by 1}]\nextgroupplot\addplot{x};\nextgroupplot\addplot{x^2};\end{groupplot}`, S`\begin{axis}\addplot3[surf,samples=9]{x*y};\end{axis}`, S`\begin{axis}\addplot3[domain=0:360,samples=40,samples y=0]({cos(x)},{sin(x)},{x});\end{axis}`, S`\begin{axis}[view={0}{90}]\addplot3[contour gnuplot={number=5},samples=15]{x^2+y^2};\end{axis}`, S`\begin{axis}[ybar stacked]\addplot coordinates{(0,1)(1,2)};\addplot coordinates{(0,3)(1,1)};\end{axis}`]) net(c);
  assert.throws(() => rend(S`\begin{semilogyaxis}[ymin=-1]\addplot{x};\end{semilogyaxis}`), /positif/);
});
test('diagrammes : tikzcd et graph', () => {
  assert.deepEqual(textes(net(S`\begin{tikzcd}A \arrow[r,"f"] & B\end{tikzcd}`)).map(t => t.replace(/[${}\s]|\\small|\\scriptstyle|\\textstyle/g, '')).sort(), ['A', 'B', 'f']);
  assert.equal(net(S`\graph[nodes={draw}]{subgraph K_n[n=5]};`).etiquettes.length, 5);
});
test('programmation : compteurs, tableaux, conditions et calculs dans une étiquette', () => {
  assert.deepEqual(textes(rend(S`\def\a{{2,3,5}}\foreach \i in {0,1,2}\node at (\i,0){\pgfmathparse{\a[\i]}\pgfmathresult};`)), ['2', '3', '5']);
  assert.deepEqual(textes(rend(S`\foreach \i in {1,2}\node at (\i,0){\ifnum\i>1 g\else p\fi};`)).map(t => t.trim()), ['p', 'g']);
  proche(pt(S`\newcounter{k}\whiledo{\value{k}<4}{\stepcounter{k}}\coordinate (P) at (\value{k},0);`), [4, 0]);
  proche(pt(S`\xdef\s{0}\foreach\i in{1,...,4}{\pgfmathparse{\s+\i}\xdef\s{\pgfmathresult}}\coordinate (P) at (\s,0);`), [10, 0]);
});
test('export LaTeX : paquets des nouvelles constructions', () => {
  assert.match(versLatex(S`\begin{polaraxis}\addplot{1};\end{polaraxis}`), /usepgfplotslibrary\{polar\}/); assert.match(versLatex(S`\graph{a->b};`), /usetikzlibrary\{[^}]*graphs/);
  const cd = versLatex(S`\begin{tikzcd}A\end{tikzcd}`); assert.match(cd, /usetikzlibrary\{[^}]*cd/); assert.ok(!/begin\{tikzpicture\}/.test(cd));
});

/* ---------- 2.8 : scènes ---------- */
test('fonctions de mouvement : borner, étaler, tirer au sort sans changer', () => {
  proche(val('borne(3)'), 1); proche(val('borne(-3,-1,1)'), -1); proche(val('va(2,6,.25)'), 3); proche(val('adoucit(.5)'), 0.5);
  proche([val('etale(0,0,5)'), val('etale(1,0,5)'), val('etale(1,4,5)')], [0, 1, 1]); assert.ok(val('etale(.4,0,5)') > val('etale(.4,3,5)'));
  const T = Array.from({ length: 400 }, (_, i) => val(`hasard(${i})`)); assert.deepEqual(T, Array.from({ length: 400 }, (_, i) => val(`hasard(${i})`)));
  assert.ok(T.every(x => x >= 0 && x < 1) && new Set(T).size > 395); proche(T.reduce((a, b) => a + b) / 400, 0.5, 0.05); assert.notEqual(val('hasard(1,2)'), val('hasard(1,3)'));
});
test('scènes : courbe implicite et région, à leur place exacte', () => {
  const s = net(S`\implicite{\x*\x+\y*\y-4}{-3:3}{-3:3}`); proche(s.boite.map(x => x / 40), [-2, -2, 2, 2], 0.03);
  const d = net(S`\implicite{\x*\y-1}{-3:3}{-3:3}`); assert.equal(JSON.stringify(d.svg).match(/M/g).length, 2, 'deux branches');
  proche(net(S`\region{min(\x,\y)}{-1:2}{-1:3}`).boite.map(x => x / 40), [0, -3, 2, 0], 0.03); /* le premier quadrant, coupé au cadre */
  assert.equal(net(S`\region{-1}{0:1}{0:1}`).svg.length, 0); assert.throws(() => rend(S`\implicite[finesse=999]{\x}{0:1}{0:1}`), /finesse/);
});
test('scènes : lieu, sécante et tangente, contrôlés par le calcul', () => {
  const r = net(S`\coordinate (A) at (3,0);\lieu{\t}{0:360}{M}{\coordinate (P) at (\t:2);\coordinate (M) at ($(A)!.5!(P)$);}`);
  proche(r.boite.map(x => x / 40), [0.5, -1, 2.5, 1], 0.05); /* cercle de centre (1,5 ; 0) et de rayon 1 */
  net(S`\lieu[avance=.5]{\t}{0:2}{(\t,{\t*\t})}`);
  const b = net(S`\tangente[longueur=2,sans points]{\x*\x/2}{1}`).boite, pente = (b[3] - b[1]) / (b[2] - b[0]); proche(pente, 1, 1e-3);
  assert.match(JSON.stringify(net(S`\secante{\x*\x}{0}{2}`).svg), /M/); assert.throws(() => rend(S`\tangente{1/\x}{0}`), /n’existe pas/);
});
test('scènes : lignes de courant, barres et réseau, toujours les mêmes', () => {
  for (const c of [S`\courants{-\y,\x}{-3:3}{-2:2}`, S`\courants[avance=.7]{1,sin(deg(\x))}{-3:3}{-2:2}`, S`\barres[avance=.5,marque=2]{a/3,b/5,c/1}`, S`\reseau[marque=A-B]{A-B/3,B-C,C-A,C-D}`]) assert.equal(JSON.stringify(net(c).svg), JSON.stringify(net(c).svg));
  assert.deepEqual(textes(net(S`\barres{a/3,b/5}`)).sort(), ['$3$', '$5$', 'a', 'b']);
  const p = net(S`\reseau{A-B,B-C,C-D,D-A,A-C}`).points, P = ['A', 'B', 'C', 'D'].map(n => p.get(n).p); for (let i = 0; i < 4; i++) for (let j = 0; j < i; j++) assert.ok(Math.hypot(P[i][0] - P[j][0], P[i][1] - P[j][1]) > 1, 'sommets séparés');
});
test('les courbes : fines où elles tournent, coupées où elles sautent', async () => {
  const { echantillonne } = await import('../src/echantillons.js');
  const X = (a, b, n) => Array.from({ length: n }, (_, i) => a + ((b - a) * i) / (n - 1)), f = g => x => { const y = g(x); return isFinite(y) && Math.abs(y) < 1e5 ? [x, y] : null; }, e = [40, 40];
  assert.equal(echantillonne(X(0, 4, 40), f(x => 2 * x), e).length, 40, 'une droite ne coûte rien de plus');
  const inv = echantillonne(X(-2, 2.1, 60), f(x => 1 / x), e), trou = inv.indexOf(null);
  assert.ok(trou > 0 && inv[trou - 1][1] < 0 && inv[trou + 1][1] > 0, '1/x est coupée à son asymptote');
  assert.equal(inv.filter(p => p === null).length, 1);
  const Y = X(-2, 2.1, 60).map(x => 1 / x); assert.ok(inv.filter(Boolean).every(p => p[1] >= Math.min(...Y) && p[1] <= Math.max(...Y)), 'le cadre ne grandit pas');
  const ent = echantillonne(X(0, 3.05, 50), f(Math.floor), e); assert.equal(ent.filter(p => p === null).length, 3, 'la partie entière a trois sauts');
  assert.ok(!echantillonne(X(-2, 2, 40), f(x => 40 * x * x * x), e).includes(null), 'une courbe raide n’est pas coupée');
  const rac = echantillonne(X(-1, 3, 41).map(x => x + 0.03), f(Math.sqrt), e).filter(Boolean); assert.ok(rac[0][0] < 1e-3, 'la racine commence à zéro');
  const cos = echantillonne(X(0, 12.57, 25), f(x => 2 * Math.cos(x)), e); assert.ok(cos.length > 60); for (let i = 1; i < cos.length; i++) { const m = (cos[i][0] + cos[i - 1][0]) / 2; assert.ok(Math.abs(2 * Math.cos(m) - (cos[i][1] + cos[i - 1][1]) / 2) * 40 < 0.6, 'moins d’un pixel d’écart'); }
  assert.equal(echantillonne(X(0, 6, 7), f(Math.sin), e).length, 7, 'une ligne brisée voulue le reste');
});
test('une formule en devient une autre, terme à terme', async () => {
  const { termes, passage } = await import('../src/termes.js'), T = s => termes(s).map(x => x.t ?? x.muet);
  assert.deepEqual(T('2x+\\frac{1}{3}=\\sqrt[3]{y}'), ['2', 'x', '+', '\\frac{1}{3}', '=', '\\sqrt[3]{y}']);
  assert.deepEqual(T('u_{n+1}\\, =3{,}5\\left(x-1\\right)^2'), ['u_{n+1}', '\\,', '=', '3{,}5', '\\left(x-1\\right)^2']);
  assert.deepEqual(T('\\dfrac12f\'(a)'), ['\\dfrac12', "f'", '(', 'a', ')']);
  assert.deepEqual(T('{{x^2+1}}=0'), ['{{x^2+1}}', '=', '0']);
  assert.equal(termes('\\begin{array}{c}1\\end{array}'), null);
  const r = passage('$x+3=7$', '$x=7-3$'); assert.deepEqual(r.P, [[0, 0, 0], [3, 1, 0], [4, 2, 0], [2, 4, 1]], 'x, = et 7 glissent ; 3 change de côté');
  assert.equal(passage('Aire', '$x$'), null); assert.equal(passage('$a$', '$b$'), null);
  const S = rend('\\node[devient={$x=7-3$:0.5}] at (0,0) {$x+3=7$};').etiquettes; assert.deepEqual(S.map(x => x.mor && x.mor.c), [0, 1]);
  assert.equal(rend('\\node[devient={$x=4$:1}] at (0,0) {$x+3=7$};').etiquettes[0].mor, undefined);
});

test('simulation : un premier choc peut annuler le suivant, quel que soit l’ordre de déclaration', () => {
  for (const ordre of [false,true]) {
    const chocs = ['%! evenement \\x>=.75 : compte=\\compte+10','%! evenement \\x>=.25 : v=-1, compte=\\compte+1'];
    const D = directives(['%! etat x=0, v=1, compte=0','%! derive x=\\v','%! pas 1',...(ordre?chocs.reverse():chocs)].join('\n'));
    const V = {}, S = new Simulation(D,V,envDe(V));
    S.init(); S.avance(1);
    proche(V.x,-.5,1e-6);
    assert.equal(V.compte,1);
    assert.throws(()=>S.avance(-.01), /Durée/);
    assert.throws(()=>S.avance(Infinity), /Durée/);
  }
  for (const dt of ['0','-1','Infinity','abc']) assert.throws(()=>directives('%! pas '+dt), /pas de simulation/);
});

test('simulation discrète : valeurs simultanées, identiques après redémarrage et découpage du temps', () => {
  const D = directives('%! etat x=2, y=5\n%! chaque .1 : x=\\y, y=\\x');
  const V={}, S=new Simulation(D,V,envDe(V));
  S.init(); S.avance(.3); assert.deepEqual([V.x,V.y],[5,2]);
  S.init(); for(let i=0;i<30;i++) S.avance(.01);
  assert.deepEqual([V.x,V.y],[5,2]);
});
