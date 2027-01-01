/* Les calculs du moteur rendent ce qu'on trouve à la main. Les réponses sont écrites ici, ou refaites par un calcul à part. */
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as MT from '../src/index.js';
import { compile, FONCTIONS } from '../src/expression.js';
import { verifie } from '../../../assets/js/express/tikz-verif.js';

const wasm = async nom => (await WebAssembly.instantiate(readFileSync(new URL(`../../${nom}.wasm`, import.meta.url)))).instance.exports;
MT.brancherCoeur(await wasm('figure_engine')); MT.brancherCalcul(await wasm('calcul'));
const S = String.raw, { abs, sqrt, sin, cos, tan, exp, log, atan, PI } = Math;
const env = (v = {}) => ({ lire: n => v[n], fonction: () => undefined, alea: () => 0.5, radians: false }), val = (s, v) => compile(s)(env(v));
const neuf = () => new MT.Interprete({ police: 14, palette: MT.palette('clair'), mesure: t => ({ w: 7 * t.length, h: 14 }) });
const rend = (c, variables = {}, it = neuf()) => ({ it, s: it.rend(c, { k: 40, variables, points: {} }) });
const feuilles = n => (n.e ? n.e.flatMap(feuilles) : [n]), traces = s => s.svg.flatMap(feuilles).filter(n => n.a?.d).map(n => n.a.d);
const textes = (c, v) => rend(c, v).s.etiquettes.map(e => e.tx);
const proche = (a, b, t = 1e-9, m = '') => assert.ok(a === b || abs(a - b) <= t * (1 + abs(b)), `${m} ${a} au lieu de ${b}`);

/* ---------- expressions ---------- */
test('un arrondi de la machine ne change ni une partie entière, ni un reste', () => {
  for (const [s, r] of [['floor(2*sin(30))', 1], ['int(0.29*100)', 29], ['floor(4.35*100)', 435], ['ceil(1.1*3)', 4], ['ceil(0.07*100)', 7], ['div(0.3,0.1)', 3], ['mod(0.3,0.1)', 0], ['Mod(-0.3,0.1)', 0], ['Mod(-7,3)', 2], ['mod(-7,3)', -1], ['mod(7.5,2)', 1.5], ['frac(0.1*30)', 0], ['isodd(0.29*100)', 1], ['iseven(0.28*100)', 1], ['floor(2.999)', 2], ['floor(-0.5)', -1], ['int(-2.7)', -2], ['floor(0.000001)', 0], ['ceil(0.000001)', 1]]) assert.equal(val(s), r, s);
});
test('une moitié s’arrondit en s’éloignant de zéro', () => {
  for (const [s, r] of [['round(-2.5)', -3], ['round(-0.5)', -1], ['round(2.5)', 3], ['round(0.5)', 1], ['round(-2.4)', -2], ['round(1.005*100)', 101], ['round(-0.2)', 0], ['round(7)', 7]]) assert.equal(val(s), r, s);
});
test('de deux nombres, un seul est vrai : plus petit, égal ou plus grand', () => {
  let t = 0; for (let i = 0; i < 3; i++) t += 0.1;
  for (const [a, b] of [[t, 0.3], [0.3, t], [0.1 + 0.7, 0.8], [1, 2], [2, 1], [3e-9, 5e-9], [1e6 + 0.1, 1e6 + 0.1], [0, 1e-20], [1e12, 1e12 + 1]]) {
    const q = s => val(s, { a, b }), [m, e, p] = [q('\\a<\\b'), q('\\a==\\b'), q('\\a>\\b')];
    assert.equal(m + e + p, 1, `${a} et ${b}`);
    assert.deepEqual([q('\\a<=\\b'), q('\\a>=\\b'), q('\\a!=\\b')], [m | e, p | e, 1 - e]);
    assert.deepEqual(['less', 'equal', 'greater', 'notgreater', 'notless', 'notequal'].map(f => q(`${f}(\\a,\\b)`)), [m, e, p, m | e, p | e, 1 - e]);
  }
  assert.equal(val('\\t<=0.3', { t }), 1); assert.equal(val('\\t>0.3', { t }), 0); assert.equal(val('3e-9<5e-9'), 1);
});
test('les angles remarquables sont exacts', () => {
  for (const [s, r] of [['sin(30)', 0.5], ['cos(60)', 0.5], ['tan(45)', 1], ['sin(36000)', 0], ['cos(36090)', 0], ['sin(-30)', -0.5], ['cos(240)', -0.5], ['sec(60)', 2], ['cosec(30)', 2], ['cot(45)', 1], ['cot(90)', 0], ['asin(0.5)', 30], ['acos(0.5)', 60], ['atan(1)', 45], ['atan2(1,-1)', 135], ['tan(90)', Infinity], ['sec(90)', Infinity], ['asin(0.1+0.2+0.7)', 90], ['acos(1.0000000000000002)', 0], ['sin((pi/6) r)', 0.5], ['cos(pi r)', -1], ['deg(pi/3)', 60]]) assert.equal(val(s), r, s);
  for (let a = -400; a < 400; a += 0.37) { proche(val('sin(\\a)', { a }), sin((a * PI) / 180), 1e-14); proche(val('cos(\\a)', { a }), cos((a * PI) / 180), 1e-14); }
  assert.ok(Number.isNaN(val('asin(1.001)')) && Number.isNaN(val('acos(-2)')));
});
test('une racine cubique n’existe que pour un nombre positif, comme au programme marocain', () => {
  assert.ok(Number.isNaN(val('(-8)^(1/3)'))); assert.equal(val('8^(1/3)'), 2); assert.equal(val('cbrt(-8)'), -2);
});
test('la factorielle refuse un nombre négatif ou à virgule', () => {
  assert.equal(val('factorial(5)'), 120); assert.equal(val('0!'), 1); assert.equal(val('factorial(0.3*10)'), 6);
  for (const s of ['factorial(-1)', 'factorial(2.5)', '(-3)!']) assert.throws(() => val(s), /entier positif ou nul/, s);
});
test('fonctions et unités de pgfmath', () => {
  for (const [s, r] of [['hex(255)', 'ff'], ['Hex(255)', 'FF'], ['oct(8)', '10'], ['bin(5)', '101'], ['real(3)', 3], ['dim({1,2,3})', 3], ['array({4,7,9},1)', 7], ['add(2,3)', 5], ['subtract(2,3)', -1], ['multiply(2,3)', 6], ['neg(2)', -2], ['isprime(97)', 1], ['isprime(91)', 0]]) assert.equal(val(s), r, s);
  assert.equal(val('dim(\\L)+array(\\L,2)', { L: '{5,6,7}' }), 10);
  for (const [s, cm] of [['1pc', 12 * 0.035146], ['1dd', (1238 / 1157) * 0.035146], ['1cc', ((12 * 1238) / 1157) * 0.035146], ['65536sp', 0.035146], ['72bp', 2.54]]) proche(val(s), cm, 1e-4, s);
  const avec = { ...env(), fonction: n => (n === 'add' ? () => 42 : undefined) }; assert.equal(compile('add(1,2)')(avec), 42); // le nom de l'auteur passe avant
  assert.ok(rend(S`\pgfmathsetmacro{\l}{width("abc")}\draw (0,0) -- (\l pt,0);`).s.svg.length);
});
test('les fonctions de mouvement n’ont pas bougé d’un bit', () => {
  for (const [f, x, r] of [['adoucit', [0.3], 0.16308000000000003], ['etale', [0.4, 1, 3], 0.2198508544000002], ['hasard', [7, 2], 0.9187805510591716], ['hasard', [0.5], 0.7297513345256448], ['hasard', [-3.25, 1], 0.2993373521603644], ['borne', [1.2], 1], ['va', [2, 5, 0.1], 2.3]]) assert.equal(FONCTIONS[f](...x), r, f); // valeurs du moteur 3.17
});

/* ---------- nombres écrits, listes ---------- */
test('les nombres s’écrivent comme à la main', () => {
  const nb = (x, o = '') => textes(S`\node at (0,0) {\pgfmathprintnumber${o && `[${o}]`}{${x}}};`)[0];
  for (const [x, o, r] of [['2.675', 'precision=2', '2{,}68'], ['2.675', 'fixed,zerofill,precision=2', '2{,}68'], ['1.005', '', '1{,}01'], ['-0.0001', '', '0'], ['-0.001', 'fixed zerofill,precision=2', '0{,}00'], ['1e-17', '', '0'], ['0.1+0.2', '', '0{,}3'], ['-2.5', 'precision=0', '-3'], ['0.0000001', 'precision=8', '0{,}0000001'], ['1/3', 'precision=4', '0{,}3333'], ['3', 'fixed zerofill,precision=2', '3{,}00']]) assert.equal(nb(x, o), r, `${x} [${o}]`);
  assert.ok(!/e\+|NaN|Infinity/.test(nb('10^22') + nb('sqrt(-1)', 'fixed zerofill,precision=1')));
  assert.deepEqual(textes(S`\pgfmathtruncatemacro{\n}{0.29*100}\node at (0,0) {\n};`), ['29']);
  assert.deepEqual(textes(S`\node at (0,0) {\the\numexpr-5/2\relax};`), ['-3']); assert.deepEqual(textes(S`\pgfmathroundto{2.675}\let\a\pgfmathresult\node at (0,0) {\a};`), ['2{,}68']);
  assert.deepEqual(textes(S`\foreach \i in {1,2,3}{\node at (\i,0) {\ifodd\i a\else b\fi};}`), ['a', 'b', 'a']);
});
test('les points de suspension d’un foreach suivent les nombres, les lettres et ce qui les entoure', () => {
  const l = s => textes(S`\foreach \x in {${s}} \node at (0,0) {\x};`);
  for (const [s, r] of [['a,b,...,e', 'a b c d e'], ['a,...,d', 'a b c d'], ['Z,X,...,T', 'Z X V T'], ['$2^1$,$2^...$,$2^4$', '$2^1$ $2^2$ $2^3$ $2^4$'], ['A_1,A_...,A_3', 'A_1 A_2 A_3'], ['5,...,1', '5 4 3 2 1'], ['1,3,...,8', '1 3 5 7'], ['1,2,...,4,8,9,...,11', '1 2 3 4 8 9 10 11'], ['5,4.5,...,3', '5 4{,}5 4 3{,}5 3'], ['1,...,1', '1']]) assert.equal(l(s).join(' '), r, s);
  assert.equal(l('0,0.1,...,1').length, 11); assert.equal(l('0,0.01,...,1').length, 101); assert.equal(l('0,1/3,...,1').length, 4);
  assert.deepEqual(textes(S`\def\a{2}\def\b{4}\def\e{8}\foreach \x in {\a,\b,...,\e} \node at (0,0) {\x};`), ['2', '4', '6', '8']);
});
test('un foreach donne les points qui suivent « -- »', () => {
  const d = c => traces(rend(c).s)[0];
  assert.equal(d(S`\draw (0,0) -- \foreach \p in {(1,1),(2,0)} { \p -- } (3,1);`), 'M0 0L40 -40L80 0L120 -40');
  assert.equal(d(S`\draw (0,0) -- \foreach \x in {1,2,3} {(\x,1) -- } (4,0);`), 'M0 0L40 -40L80 -40L120 -40L160 0');
  assert.equal(d(S`\draw (0,0) -- \foreach \x in {1,2} {(\x,1) -- } cycle;`), d(S`\draw (0,0) -- (1,1) -- (2,1) -- cycle;`));
  for (const c of [S`\draw (0,0) -- \foreach \x in {1,2} {(\x,1) -- };`, S`\draw (0,0) -- ;`]) assert.throws(() => rend(c), /Coordonnée attendue/, c);
});

/* ---------- points qui n'existent pas ---------- */
test('dans une figure fixe, un point sans valeur est nommé avec sa ligne', () => {
  for (const [s, nom] of [['1/0', '1/0'], ['sqrt(-1)', 'sqrt(-1)'], ['ln(0)', 'ln(0)'], ['tan(90)', 'tan(90)'], ['(-8)^(1/3)', '(-8)^(1/3)']]) assert.throws(() => rend(`\\draw (0,0) -- (1,1);\n\n\\draw (0,0) -- ({${s}},1);`), e => e.ligne === 3 && e.message === `Point impossible : « ${nom} » n’a pas de valeur.`, s);
  assert.throws(() => rend(S`\coordinate (A) at (0,0);\coordinate (B) at (1,0);\draw (0,0) -- (barycentric cs:A=1,B=-1);`), /somme des poids est nulle/);
});
test('une animation passe par un instant limite : le reste se dessine, la faute est notée, aucun NaN', () => {
  for (const c of [S`\draw (0,0) -- (1,{1/\t}) -- (2,0) -- (3,0);`, S`\draw (0,0) circle ({1/\t}); \draw (2,0) -- (3,0);`, S`\node at (1,{1/\t}) {a}; \draw (2,0) -- (3,0);`, S`\draw (0,0) arc (0:{1/\t}:1); \draw (2,0) -- (3,0);`, S`\draw[rotate={1/\t}] (0,0) rectangle (1,1); \draw (2,0) -- (3,0);`]) {
    const it = neuf(), image = t => { const s = rend(c, { t }, it).s; return [JSON.stringify([s.svg, s.etiquettes]), s.fautes.filter(f => f.impossible)]; };
    const avant = image(1)[0], [limite, fautes] = image(0);
    assert.ok(!/NaN|Infinity|null,null/.test(limite), c); assert.match(limite, /M80 0L120 0/); assert.equal(fautes.length, 1, c); assert.equal(fautes[0].ligne, 1);
    assert.equal(image(1)[0], avant); assert.equal(image(0)[0], limite);
  }
  const r = verifie(MT, '%! curseur \\a = 1 [0:2:1]\n\\draw (0,0) -- (1,{1/\\a});', { complet: true });
  assert.ok(r.erreurs.some(e => /Point impossible/.test(JSON.stringify(e))), 'le contrôle d’une figure le signale encore');
});
test('dans une courbe, un point impossible reste une coupure, sans message', () => {
  const { s } = rend(S`\draw plot[domain=-3:3,samples=25] (\x,{1/\x}); \draw plot[domain=-1:4,samples=25] (\x,{ln(\x)});`, { t: 0 });
  assert.deepEqual(s.fautes, []); assert.equal(traces(s)[0].match(/M/g).length, 2); assert.equal(traces(s)[1].match(/M/g).length, 1);
});

/* ---------- courbes ---------- */
/** Points fins d'un tracé, par morceau. */
function morceaux(d) {
  const T = d.match(/[MLC]|-?[\d.]+(?:e-?\d+)?/g), R = []; let i = 0, c, p; const v = () => [+T[i++], +T[i++]];
  while (i < T.length) { if (/[MLC]/.test(T[i])) c = T[i++]; if (c === 'M') { p = v(); R.push([p]); c = 'L'; } else if (c === 'L') { const q = v(); for (let j = 1; j < 5; j++) R.at(-1).push([p[0] + ((q[0] - p[0]) * j) / 4, p[1] + ((q[1] - p[1]) * j) / 4]); p = q; } else { const a = v(), b = v(), q = v(); for (let j = 1; j < 17; j++) { const t = j / 16, u = 1 - t; R.at(-1).push([0, 1].map(k => u ** 3 * p[k] + 3 * u * u * t * a[k] + 3 * u * t * t * b[k] + t ** 3 * q[k])); } p = q; } }
  return R;
}
const courbe = (e, a, b, n) => morceaux(traces(rend(S`\draw plot[domain=${a}:${b},samples=${n}] (\x,{${e}});`).s).join(''));
/** Plus grand écart, en pixels, entre le tracé et la fonction : la distance de chaque point tracé à une ligne très fine. */
function ecart(M, f, a, b) {
  const N = 24000, h = (b - a) / N, V = Array.from({ length: N + 1 }, (_, i) => [40 * (a + i * h), -40 * f(a + i * h)]); let pire = 0;
  const loin = (p, q, r) => { const [u, v] = [r[0] - q[0], r[1] - q[1]], t = Math.min(1, Math.max(0, ((p[0] - q[0]) * u + (p[1] - q[1]) * v) / (u * u + v * v))); return Math.hypot(p[0] - q[0] - t * u, p[1] - q[1] - t * v); };
  for (const p of M.flat()) { const c = Math.round((p[0] / 40 - a) / h); let m = 99; for (let i = Math.max(0, c - 250); i < Math.min(N, c + 250); i++) { const d = loin(p, V[i], V[i + 1]); if (d < m) m = d; } if (m > pire) pire = m; }
  return pire;
}
const NOMBRES = [20, 21, 25, 26, 33, 40, 50, 64, 75, 99, 100, 101, 151, 200];
test('une asymptote ne se trace jamais, quel que soit le nombre de points', () => {
  for (const [e, a, b, branches, poles] of [['1/\\x', -3, 3, 2, [0]], ['1/(\\x-1)', -3, 3, 2, [1]], ['1/\\x^2', -3, 3, 2, [0]], ['-1/(\\x-.37)^2', -3, 3, 2, [0.37]], ['tan(60*\\x)', -4, 4, 3, [-1.5, 1.5]], ['\\x/(\\x^2-1)', -3, 3, 3, [-1, 1]]]) for (const n of NOMBRES) {
    const M = courbe(e, a, b, n); assert.equal(M.length, branches, `${e}, ${n} points`);
    for (const m of M) for (const p of poles) assert.ok(!(m[0][0] < 40 * p && m.at(-1)[0] > 40 * p), `${e}, ${n} points : un trait passe par ${p}`);
  }
});
test('bord du domaine, tangente verticale, coin et sauts : la courbe va jusqu’au bout', () => {
  for (const n of NOMBRES) {
    for (const [e, f, a, b, t] of [['sqrt(\\x)', sqrt, -1, 4, 0.6], ['sqrt(4-\\x^2)', x => sqrt(4 - x * x), -3, 3, 0.6], ['abs(\\x-.3)', x => abs(x - 0.3), -2, 2, 0.6], ['abs(\\x^2-1)', x => abs(x * x - 1), -2, 2, 0.6], ['cbrt(\\x)', Math.cbrt, -3, 3, 0.6], ['\\x*ln(\\x)', x => x * log(x), -1, 3, 0.6]]) { const M = courbe(e, a, b, n); assert.equal(M.length, 1, e); assert.ok(ecart(M, f, a, b) < t, `${e}, ${n} points : ${ecart(M, f, a, b)} px`); }
    const bas = e => Math.max(...courbe(...e, n).flat().map(p => p[1])); assert.ok(bas(['sqrt(\\x)', -1, 4]) > -0.4); assert.ok(bas(['abs(\\x-.3)', -2, 2]) > -0.4); assert.ok(bas(['sqrt(4-\\x^2)', -3, 3]) > -0.4);
    for (const e of ['floor(\\x)', '\\x-floor(\\x)']) { const M = courbe(e, -2, 2.5, n); assert.equal(M.length, 5, `${e}, ${n} points`); M.forEach((m, i) => { proche(m[0][0], 40 * (i - 2), 0.01); if (i < 4) proche(m.at(-1)[0], 40 * (i - 1), 0.01); }); }
  }
  for (const n of [100, 200, 400]) assert.equal(courbe('.1*floor(3*\\x)', -1, 1, n).length, 6, `petites marches, ${n} points`);
});
test('une oscillation rapide n’est pas remplacée par une onde lente', () => {
  for (const [e, f] of [['sin(8*\\x r)', x => sin(8 * x)], ['sin(20*\\x r)', x => sin(20 * x)], ['sin(25*\\x r)', x => sin(25 * x)]]) for (const n of [20, 25, 26, 40, 50, 100]) { const M = courbe(e, -3, 3, n); assert.equal(M.length, 1); assert.ok(ecart(M, f, -3, 3) < 1.5, `${e}, ${n} points : ${ecart(M, f, -3, 3)} px`); }
  // près de l'axe, une branche presque verticale ne se bombe pas et ne revient pas en arrière
  for (const n of [20, 21, 25, 40, 64]) for (const m of courbe('sin((1/\\x) r)', 0.1, 2, n)) for (const p of m) assert.ok(p[0] > 3.3, `${n} points : ${p}`);
});
test('une courbe tirée au sort garde ses points : ni coupure, ni tirage de plus', () => {
  const c = n => rend(S`\draw plot[domain=0:4,samples=${n}] (\x,{rand*.5}); \draw (0,0) -- (rand,1);`).s, l = t => traces(t).at(-1);
  assert.equal(traces(c(40))[0].match(/M/g).length, 1);
  const it = rend(S`\foreach \i in {1,...,40} \pgfmathsetmacro{\z}{rand}; \draw (0,0) -- (rand,1);`).s; assert.equal(l(c(40)), l(it));
});

/* ---------- intersections, calc ---------- */
const communs = (a, b, o = '') => { const { it } = rend(S`\path[name path=A] ${a}; \path[name path=B] ${b}; \path[name intersections={of=A and B${o}}]; \draw (0,0) -- (1,1);`), R = []; for (let i = 1; it.pts.get(`intersection-${i}`); i++) R.push(it.pts.get(`intersection-${i}`).p); return R; };
const memes = (P, V, t, nom) => { assert.equal(P.length, V.length, `${nom} : ${JSON.stringify(P)}`); V.forEach((v, i) => assert.ok(Math.hypot(P[i][0] - v[0], P[i][1] - v[1]) < t, `${nom} : ${P[i]} au lieu de ${v}`)); };
test('une tangente touche en un point et un seul, dans toutes les directions', () => {
  for (let t = 0; t < 360; t += 7.3) for (const [r, x, y] of [[1.5, 0, 0], [3.3, 1, -1]]) {
    const [c, s] = [cos((t * PI) / 180), sin((t * PI) / 180)], p = [x + r * c, y + r * s], rond = `(${x},${y}) circle (${r})`;
    memes(communs(rond, `(${p[0] + 2 * s},${p[1] - 2 * c}) -- (${p[0] - 2 * s},${p[1] + 2 * c})`), [p], 1e-3, `tangente à ${t}°`);
    memes(communs(rond, `(${x + (r + 0.8) * c},${y + (r + 0.8) * s}) circle (0.8)`), [p], 1e-3, `cercles tangents, ${t}°`);
    memes(communs(rond, `(${x + (r - 0.8) * c},${y + (r - 0.8) * s}) circle (0.8)`), [p], 1e-3, `cercles tangents intérieurement, ${t}°`);
  }
  const P = 'plot[domain=-2:2,samples=80] (\\x,{\\x*\\x-1})'; memes(communs(P, '(-3,-1) -- (3,-1)'), [[0, -1]], 0.01, 'sommet'); memes(communs(P, '(-1,-2.89) -- (2,1.31)'), [[0.7, -0.51]], 0.01, 'tangente en 0,7');
  memes(communs('plot[domain=-2:1,samples=60] (\\x,{exp(\\x)})', '(-2,-1) -- (1,2)'), [[0, 1]], 0.01, 'exp');
});
test('intersections : places justes, sans doublon, dans un ordre stable', () => {
  const d = sqrt(3.75), h = (1 + sqrt(5)) / 2;
  memes(communs('(0,0) circle (2)', '(-3,0.5) -- (3,0.5)'), [[d, 0.5], [-d, 0.5]], 1e-4, 'droite et cercle');
  memes(communs('(0,0) circle (10)', '(-12,3) -- (12,3)'), [[sqrt(91), 3], [-sqrt(91), 3]], 1e-4, 'grand cercle');
  memes(communs('(0,0) circle (1)', '(1,0) circle (1)'), [[0.5, sqrt(0.75)], [0.5, -sqrt(0.75)]], 1e-4, 'deux cercles');
  memes(communs('plot[domain=-2:2,samples=80] (\\x,{\\x*\\x-1})', '(-2,-2) -- (2,2)'), [[1 - h, 1 - h], [h, h]], 3e-3, 'parabole et droite');
  memes(communs('(0,0) rectangle (2,2)', '(-1,-1) -- (3,3)'), [[0, 0], [2, 2]], 1e-9, 'sommets');
  for (const [a, b] of [['(0,0) circle (1)', '(2.01,0) circle (1)'], ['(0,0) -- (2,1)', '(0,1) -- (2,2)'], ['(0,0) circle (1)', '(0,0) circle (1)']]) assert.equal(communs(a, b).length, 0, `${a} et ${b}`);
  memes(communs('(0,0) circle (1)', '(2,0) -- (-2,0)', ',sort by=B'), [[1, 0], [-1, 0]], 1e-6, 'sort by'); memes(communs('(0,0) circle (1)', '(-2,0) -- (2,0)', ',sort by=B'), [[-1, 0], [1, 0]], 1e-6, 'sort by');
  assert.throws(() => communs('(0,0) circle (1)', '(-2,0) -- (2,0)', ',sort by=C'), /sort by/);
});
test('milieux, projections et coordonnées polaires tombent juste', () => {
  const pt = c => rend(S`\coordinate (A) at (0,0);\coordinate (B) at (4,0);\coordinate (C) at (1,3);\coordinate (P) at ${c};\draw (0,0) -- (1,1);`).it.pts.get('P').p;
  for (const [c, v] of [['($(A)!0.5!(C)$)', [0.5, 1.5]], ['($(A)!(C)!(B)$)', [1, 0]], ['($(A)!(B)!(C)$)', [0.4, 1.2]], ['($(A)!1!90:(B)$)', [0, 4]], ['($(A)!1!60:(B)$)', [2, 2 * sqrt(3)]], ['($2*(C)+.5*(B)$)', [4, 6]], ['($(A)!(C)!(A)$)', [0, 0]], ['(barycentric cs:A=1,B=1,C=2)', [1.5, 1.5]], ['(A |- C)', [0, 3]]]) v.forEach((z, i) => proche(pt(c)[i], z, 1e-12, c));
  assert.deepEqual(pt('(90:2)'), [0, 2]); assert.deepEqual(pt('(180:1)'), [-1, 0]); assert.equal(pt('(30:2)')[1], 1);
});

/* ---------- calcul exact : 220 questions du programme du bac, contrôlées par un calcul numérique écrit à part ---------- */
/** « 3*x^2 - ln(abs(x))/2 » → fonction de x. Lecteur indépendant de celui du moteur. */
function lit(s) {
  const T = s.match(/\d+(?:\.\d+)?(?:e[-+]?\d+)?|[A-Za-z]+|[-+*/^()]/g) || [], F = { sin, cos, tan, ln: log, exp, sqrt, abs, arctan: atan, arcsin: Math.asin, arccos: Math.acos, signe: Math.sign }; let i = 0;
  const suite = (ops, f) => () => { let a = f(); while (ops[T[i]]) { const o = ops[T[i++]], b = a, c = f(); a = x => o(b(x), c(x)); } return a; };
  const signe = () => { if (T[i] === '-') { i++; const a = signe(); return x => -a(x); } const a = atome(); if (T[i] !== '^') return a; i++; const b = signe(); return x => a(x) ** b(x); };
  const produit = suite({ '*': (a, b) => a * b, '/': (a, b) => a / b }, signe), somme = suite({ '+': (a, b) => a + b, '-': (a, b) => a - b }, produit);
  const atome = () => { const t = T[i++]; if (/^\d/.test(t)) return () => +t; if (t === 'pi') return () => PI; if (t === 'e') return () => Math.E; if (t === 'inf') return () => Infinity; if (t === 'x') return x => x; const g = t === '(' ? x => x : F[t]; assert.ok(g && (t === '(' || T[i++] === '('), `illisible : ${s}`); const a = somme(); assert.equal(T[i++], ')', s); return x => g(a(x)); };
  const r = somme(); assert.equal(i, T.length, s); return r;
}
const derivee = (f, x) => { const h = 1e-3 * (1 + abs(x)), c = h => (f(x + h) - f(x - h)) / (2 * h); return (64 * c(h / 4) - 20 * c(h / 2) + c(h)) / 45; };
const somme = (f, a, b) => { const N = 4000, h = (b - a) / N, x = sqrt(0.6); let s = 0; for (let i = 0; i < N; i++) { const m = a + (i + 0.5) * h; s += 5 * f(m - (x * h) / 2) + 8 * f(m) + 5 * f(m + (x * h) / 2); } return (s * h) / 18; };
const question = p => { const r = MT.calcule(p).at(-1); assert.ok(!r.faute, `${p} : ${r.faute}`); return r; }, lue = s => lit(question(`h = ${s}`).texte);
const PROCHES = [-5.3, -2.7, -1.4, -0.6, 0.35, 0.8, 1.7, 2.6, 4.2, 7.1];
const partout = (f, g, nom) => { let n = 0; for (const x of PROCHES) { const a = f(x), b = g(x); if (!Number.isFinite(a) || !Number.isFinite(b)) continue; n++; proche(b, a, 1e-5, `${nom}, x = ${x} :`); } assert.ok(n > 2, `${nom} : pas assez de points`); };
test('dérivées : la pente mesurée sur la courbe', () => {
  for (const s of ['x^3-3x+1', '(2x+1)/(x-1)', 'x*ln(x)-x', 'ln(x)/x', 'x*e^(-x)', '(x^2-3x+2)*e^x', 'sqrt(x^2+1)', 'sqrt(5-x)/x', 'sin(2x)*cos(x)', 'tan(x)', 'e^(1/x)', 'ln((x+1)/(x-1))', 'ln|x^2-4|', 'arctan(1/x)', '(x^2+1)^(3/2)', '1/(1+e^x)', 'x^x', 'cos(x)^3', '(1+ln(x))^2/x', '2^x', '|x^2-x|', 'sqrt(x)*arctan(sqrt(x))']) { const f = lue(s); partout(x => derivee(f, x), lit(question(`f(x) = ${s}\ng = derive(f(x), x)`).texte), s); }
});
test('primitives : leur pente redonne la fonction', () => {
  for (const s of ['x^2-3x+1', '1/x', '1/(x+2)^2', 'x*e^x', 'x*ln(x)', 'ln(x)/x', '1/(x*ln(x))', 'x/(x^2+1)', 'x/sqrt(x^2+1)', 'sin(x)^2', 'cos(x)^3', 'tan(x)', '1/(x^2+4)', '1/(x^2-9)', '(x+1)/(x^2+x-2)', 'e^x/(e^x+1)', 'x^2*e^(-x)', 'x*cos(2x)', 'e^x*sin(x)', 'sqrt(2x+1)', 'x*sqrt(x+1)', 'arctan(x)', 'ln(x)^2', '1/(1+e^x)', 'sin(x)*cos(x)^2', 'x^3/(x^2+1)', '1/(x^2+2x+5)', 'x*(x^2+1)^4', 'e^(sqrt(x))', '1/(sqrt(x)+1)', 'x/(x+1)^3', '1/cos(x)^2', '|x-1|']) { const G = lit(question(`g = primitive(${s}, x)`).texte); partout(lue(s), x => derivee(G, x), s); }
});
test('intégrales : l’aire mesurée, même quand la fonction change plusieurs fois de signe', () => {
  for (const [s, a, b] of [['x^2-1', '-1', '2'], ['x*e^x', '0', '1'], ['ln(x)', '1', 'e'], ['1/(1+x^2)', '0', '1'], ['x*sin(x)', '0', 'pi'], ['cos(x)^2', '0', 'pi/2'], ['sqrt(4-x^2)', '0', '2'], ['|x^2-1|', '0', '2'], ['e^x/(1+e^x)', '0', '1'], ['1/(x^2-4)', '-1', '1'], ['x^2*ln(x)', '1', '2'], ['e^(-x)*cos(x)', '0', 'pi'], ['|sin(x)|', '0', '2pi'], ['|sin(2x)|', '0', 'pi'], ['|sin(x)|', '0', '3pi/2'], ['|sin(x)|^3', '0', '2pi'], ['|sin(x)|*cos(x)^2', '0', '2pi'], ['|1-2cos(x)|', '0', 'pi'], ['|sin(x)-cos(x)|', '0', 'pi'], ['|x^3-x|', '-2', '2'], ['|x-1|+|x+1|', '-3', '3'], ['|ln(x)|', '1/2', '2'], ['sin(x)/(1+cos(x)^2)', '0', '2pi'], ['1/(2+cos(x))', '0', '2pi'], ['tan(x)', '0', 'pi/4']]) {
    const r = question(`g = integre(${s}, x, ${a}, ${b})`), v = somme(lue(s), lue(a)(0), lue(b)(0)); proche(r.valeur, v, 1e-5, `∫ ${s}`); proche(lit(r.texte)(0), v, 1e-5, `∫ ${s}`);
  }
  assert.equal(question('g = integre(|sin(x)|, x, 0, 2pi)').texte, '4');
  for (const [s, a, b] of [['1/x', '-1', '1'], ['1/x^2', '-1', '1'], ['1/(x-1)^2', '0', '2'], ['tan(x)', '0', 'pi'], ['1/cos(x)^2', '0', 'pi'], ['1/x', '1', 'inf'], ['sqrt(x)', '-1', '1']]) assert.ok(MT.calcule(`g = integre(${s}, x, ${a}, ${b})`)[0].faute, `∫ ${s} n’existe pas`);
});
test('limites du cours', () => {
  for (const [s, a, v] of [['sin(3x)/x', '0', 3], ['(1-cos(x))/x^2', '0', 0.5], ['tan(x)/x', '0', 1], ['(e^x-1)/x', '0', 1], ['ln(1+x)/x', '0', 1], ['x*ln(x)', '0', 0], ['e^x/x^5', 'inf', Infinity], ['ln(x)/sqrt(x)', 'inf', 0], ['x^2*e^(-x)', 'inf', 0], ['x^3*e^x', '-inf', 0], ['(1+2/x)^x', 'inf', exp(2)], ['sqrt(x^2+x)-x', 'inf', 0.5], ['sqrt(x^2+x)+x', '-inf', -0.5], ['(sqrt(x+1)-2)/(x-3)', '3', 0.25], ['(x^3-8)/(x^2-4)', '2', 3], ['x*sin(1/x)', 'inf', 1], ['x*sin(1/x)', '0', 0], ['(x-sin(x))/x^3', '0', 1 / 6], ['arctan(x)', '-inf', -PI / 2], ['x-ln(x)', 'inf', Infinity], ['x*(ln(x+1)-ln(x))', 'inf', 1], ['(2x^2-3)/(5-x^2)', 'inf', -2], ['(x^(1/3)-2)/(x-8)', '8', 1 / 12], ['sin(x)/(x-pi)', 'pi', -1]]) proche(lit(question(`g = limite(${s}, x, ${a})`).texte)(0), v, 1e-9, `limite de ${s} en ${a} :`);
});
test('équations : toutes les racines, et rien que des racines', () => {
  for (const s of ['x^3-3x+1', 'x^4-3x^2+2', 'x^2+x+1', '2x^3-3x^2-3x+2', 'e^(2x)-3e^x+2', 'ln(x)^2-ln(x)-2', 'ln(x)+ln(x+3)-2ln(2)', 'sqrt(x+2)-x', 'sqrt(2x+3)-x-1', 'sqrt(x-1)+2', '|x-1|-|2x+3|', '|x^2-4|-3', 'x/(x-1)-2/(x+1)-4/(x^2-1)', 'e^x-x-2', 'x+ln(x)', 'cos(x)-x', 'x^5-x-1', '4^x-5*2^x+4', 'x*e^x-e^x', '1/x-x']) {
    const f = lit(question(`h = ${s}`).texte), R = question(`R = resous(${s} = 0, x)`).liste.map(z => z.valeur), V = [], h = 0.0037;
    for (let x = -20.0007; x < 20; x += h) { let a = x, b = x + h; if (!(f(a) * f(b) < 0)) continue; for (let i = 0; i < 60; i++) { const m = (a + b) / 2; if (f(a) * f(m) <= 0) b = m; else a = m; } if (abs(f(a)) < 1e-6) V.push(a); }
    for (const z of R) assert.ok(abs(f(z)) < 1e-7 || abs(f(z + 1e-12)) < 1e-5, `${s} : ${z} n’est pas racine`);
    for (const z of V) assert.ok(R.some(w => abs(w - z) < 1e-6), `${s} : ${z} manque dans ${R}`);
  }
  for (const s of ['cos(x)-1/2', 'sin(x)+sqrt(3)/2', 'tan(x)-1', 'sin(2x)-sin(x)', '2cos(x)^2-3cos(x)+1', 'cos(x)+sin(x)-1', 'sin(3x)-1/2']) {
    const f = lit(question(`h = ${s}`).texte), R = question(`R = resous(${s} = 0, x)`).liste.flatMap(z => Array.from({ length: 41 }, (_, k) => z.valeur + (k - 20) * (z.pas || 0))).filter(z => abs(z) < 7);
    for (const z of R) assert.ok(abs(f(z)) < 1e-7, `${s} : ${z}`);
    for (let x = -6.99; x < 6.99; x += 0.001) if (f(x) * f(x + 0.001) < 0 && abs(f(x)) < 0.1) assert.ok(R.some(w => abs(w - x) < 0.003), `${s} : racine oubliée vers ${x}`);
  }
});
