/* Version 3.19 : une étiquette dit vrai. Elle est à côté de son point, à la même distance de son trait que ses voisines,
   lisible sur son fond, et elle ne saute pas quand la figure bouge. */
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { brancherCoeur, lisibilite, place } from '../src/coeur.js';
import { contraste, detache } from '../src/contraste.js';
import { finition } from '../src/figure/etiquettes.js';
import { protege } from '../src/protection.js';

const { instance } = await WebAssembly.instantiate(readFileSync(new URL('../../figure_engine.wasm', import.meta.url)));
assert.ok(brancherCoeur(instance.exports));
const cadre = [-170, -170, 170, 170], pal = palette('clair'), P = 17, K = 42;
/* Une police plausible : la ligne fait 21 px ; un « a » commence plus bas qu'un « b », un « g » descend sous la ligne. */
const mesure = tx => {
  const t = tx.replace(/\\[a-z]+/g, 'a').replace(/[$^{}_]/g, ''), haut = /[A-Zb-df-lt0-9ü]/.test(t) ? -7 : -2.5, bas = /[gjpqy]/.test(t) ? 9 : 5;
  return { w: 8 * t.length + 1, h: 21, e: [haut, bas] };
};
const rend = (code, { fixes = false, p = pal, v = {} } = {}) => { const it = new Interprete({ palette: p, police: P, mesure }); it.fixes = fixes; return it.rend(code, { k: K, v }); };
const figure = (s, plus = {}) => ({ ox: -170, oy: -170, W: 340, H: 340, pal, o: {}, D: {}, r: {}, decalages: new Map(), poses: place([s], cadre, P).poses, ...plus });
const fini = s => finition(figure(s), s);
const juge = (s, c = cadre) => lisibilite([s], c, P);
const de = (s, tx) => s.etiquettes.find(e => e.tx === tx);
const ecart = (a, b) => Math.hypot(a.x - b.x, a.y - b.y);
const sur = (a, b) => Object.keys(b).filter(k => ecart(a[k], b[k]) > 0.01);

/* ---------- points proches ---------- */
test('des noms plus larges que l’écart entre leurs points restent chacun devant le sien', () => {
  for (const [pas, noms] of [[0.3, 'ABC'], [0.3, 'ABCDE'], [0.2, 'ABCDE'], [0.15, 'ABCDE']]) {
    const X = [...noms].map((n, i) => i * pas - 0.5), s = rend('\\draw (-2,0)--(3,0);' + [...noms].map((n, i) => `\\fill (${X[i]},0) circle (1.3pt) node[above] {$${n}_{1}$};`).join('')), r = fini(s), c = juge(r);
    assert.equal(c.ambigues, 0, `${noms} à ${pas} cm`); assert.equal(c.superposees, 0, `${noms} à ${pas} cm`); assert.equal(c.barrees, 0);
    for (const cote of [1, -1]) { // de chaque côté de la droite, les noms suivent l'ordre des points
      const x = r.etiquettes.filter(e => Math.sign(e.y) === cote).map(e => e.x); assert.deepEqual(x, [...x].sort((a, b) => a - b));
    }
    for (const e of r.etiquettes) assert.ok((e.z ?? 1) >= 0.7, 'jamais plus petit que les sept dixièmes');
  }
});
test('un nom placé devant le point voisin revient au sien', () => {
  const s = rend('\\fill (0,0) circle (2pt) (.3,0) circle (2pt); \\node[above right=1pt] at (0,0) {$A$};');
  assert.equal(juge(s).ambigues, 1); const r = fini(s); assert.equal(juge(r).ambigues, 0); assert.ok(r.etiquettes[0].x < 0.3 * K / 2);
});
test('un nom dont le point est à quelques pixels de l’ancre écrite ne bouge pas', () => {
  const s = rend('\\fill (.06,.04) circle (2pt); \\node[above right=1pt] at (0,0) {$A$};'), r = fini(s);
  assert.equal(juge(s).ambigues, 0); assert.equal(ecart(r.etiquettes[0], s.etiquettes[0]), 0);
});
test('un point qui ne fait que passer près d’un nom ne le chasse pas', () => {
  const etat = x => rend(`\\fill (0,0) circle (2pt) node[above right] {$A$}; \\fill[red] (${x},.42) circle (2pt);`);
  const p = place([etat(-3), etat(0.45), etat(3), etat(3.2)], cadre, P).poses; assert.equal(p.size, 0);
});

/* ---------- lisibilite() ---------- */
const DEUX = 'abcdefghijklmn', FAUTES = {
  'mot qui sort du cadre': ['\\node at (3.7,0) {abcdef};', 'coupees', 1], 'mot au bord, dedans': ['\\node at (3.2,0) {abcdef};', 'coupees', 0],
  'haut du cadre': ['\\node at (0,3.95) {abcdef};', 'coupees', 1], 'mot tourné dehors': ['\\node[rotate=90] at (3.98,0) {abcdef};', 'coupees', 1], 'mot tourné dedans': ['\\node[rotate=90] at (3.6,0) {abcdef};', 'coupees', 0],
  'deux mots se touchent': [`\\node at (0,0) {${DEUX}}; \\node at (2.3,0) {${DEUX}};`, 'superposees', 1], 'deux mots côte à côte': [`\\node at (-1.45,0) {${DEUX}}; \\node at (1.45,0) {${DEUX}};`, 'superposees', 0],
  'deux lignes serrées': [`\\node at (0,0) {${DEUX}}; \\node at (0,.2) {${DEUX}};`, 'superposees', 1], 'deux lignes normales': [`\\node at (0,0) {${DEUX}}; \\node at (0,.5) {${DEUX}};`, 'superposees', 0],
  'deux lettres à moitié': ['\\node at (0,0) {A}; \\node at (.12,0) {B};', 'superposees', 1],
  'mots penchés parallèles': ['\\node[rotate=45] at (0,0) {abcdefghijkl}; \\node[rotate=45] at (.6,-.6) {abcdefghijkl};', 'superposees', 0], 'mots penchés confondus': ['\\node[rotate=45] at (0,0) {abcdefghijkl}; \\node[rotate=45] at (.1,-.1) {abcdefghijkl};', 'superposees', 1],
  'droite dans un mot': ['\\node at (0,0) {abcdef}; \\draw (-2,-.05)--(2,-.05);', 'barrees', 1], 'droite à travers une lettre': ['\\node at (0,0) {A}; \\draw (-1,-1)--(1,1);', 'barrees', 1], 'droite juste dessous': ['\\node at (0,0) {abcdef}; \\draw (-2,-.3)--(2,-.3);', 'barrees', 0],
  'courbe dans un mot': ['\\node at (0,0) {abcdef}; \\draw plot[domain=-2:2] (\\x,{.1*\\x});', 'barrees', 1], 'pointillé dans un mot': ['\\node at (0,0) {abcdef}; \\draw[dashed] (-2,0)--(2,0);', 'barrees', 1],
  'nœud nommé barré': ['\\node (a) at (0,0) {abc}; \\draw (-2,0)--(2,0);', 'barrees', 1], 'flèche au bord d’un nœud': ['\\node (a) at (0,0) {abc}; \\draw (a)--(2,0);', 'barrees', 0],
  'nœud à fond blanc': ['\\draw (-2,0)--(2,0); \\node[fill=white] (a) at (0,0) {abc};', 'barrees', 0], 'trait par-dessus un nœud blanc': ['\\node[fill=white] (a) at (0,0) {abc}; \\draw (-2,0)--(2,0);', 'barrees', 1],
  'nom devant le voisin': ['\\fill (0,0) circle (2pt) (.3,0) circle (2pt); \\node[above right=1pt] at (0,0) {$A$};', 'ambigues', 1], 'nom devant le sien': ['\\fill (0,0) circle (2pt) (.3,0) circle (2pt); \\node[above] at (0,0) {$A$};', 'ambigues', 0],
};
for (const [nom, [code, quoi, combien]] of Object.entries(FAUTES)) test(`lisibilité : ${nom}`, () => assert.equal(juge(rend(code))[quoi], combien));

/* ---------- le jour entre un trait et son texte ---------- */
/* De l'encre au trait porté par (a, b), en pixels d'écran ; le mot est droit et le trait horizontal ou vertical. */
test('a, b, c et « longueur » sont à la même distance de leur segment, dessus comme dessous', () => {
  const s = rend('\\draw (-3,1)--(-1,1) node[midway,above] {$a$}; \\draw (0,1)--(2,1) node[midway,above] {$b$}; \\draw (-3,-1)--(-1,-1) node[midway,above] {$c$}; \\draw (0,-1)--(2,-1) node[midway,above] {longueur}; \\draw (-3,-3)--(-1,-3) node[midway,below] {$b$}; \\draw (0,-3)--(2,-3) node[midway,below] {$g$};');
  const jours = s.etiquettes.map((e, i) => { const y = -K * [1, 1, -1, -1, -3, -3][i], [h, b] = mesure(e.tx).e; return i < 4 ? y - (e.y + b) : e.y + h - y; });
  for (const j of jours) assert.ok(Math.abs(j - jours[0]) < 0.3, jours.join()); assert.ok(jours[0] > 4 && jours[0] < 8, jours[0]);
});
test('ce que l’auteur a réglé ne change pas : distance écrite, place au bout, étiquettes fixes', () => {
  for (const code of ['\\draw (0,0)--(2,0) node[midway,above=7pt] {$a$};', '\\draw (0,0)--(2,0) node[above] {$a$};', '\\draw (0,0)--(2,0) node[midway] {$a$};']) assert.deepEqual(rend(code).etiquettes[0].y, rend(code, { fixes: true }).etiquettes[0].y, code);
  const code = '\\draw (0,0)--(2,0) node[midway,above] {$a$};'; assert.notEqual(rend(code).etiquettes[0].y, rend(code, { fixes: true }).etiquettes[0].y);
});

/* ---------- la lettre d'un angle ---------- */
test('la lettre d’un angle aigu reste entre les deux côtés', () => {
  for (const a of [12, 20, 30, 45, 60]) {
    const s = rend(`\\coordinate (A) at (4,0); \\coordinate (O) at (0,0); \\coordinate (B) at (${a}:4); \\draw (A) -- (O) -- (B); \\pic[draw,"$\\theta$"] {angle=A--O--B};`), e = s.etiquettes[0], [h, b] = mesure(e.tx).e, t = Math.tan((a * Math.PI) / 180);
    assert.ok(e.y + b < -1, `${a}° : au-dessus du premier côté`); assert.ok(-(e.y + h) < (e.x - e.w / 2 + 3) * t, `${a}° : sous le second côté`);
    const r = fini(s); assert.ok(ecart(r.etiquettes[0], e) < 1, `${a}° : rien ne l’en chasse`);
  }
});
test('un angle large garde sa lettre où l’auteur l’a mise', () => {
  const code = '\\coordinate (A) at (3,0); \\coordinate (O) at (0,0); \\coordinate (B) at (120:3); \\draw (A) -- (O) -- (B); \\pic[draw,angle radius=1.2cm,"$\\theta$"] {angle=A--O--B};';
  assert.ok(ecart(rend(code).etiquettes[0], rend(code, { fixes: true }).etiquettes[0]) < 0.01);
});

/* ---------- le texte et son fond ---------- */
test('un nombre dans sa case ne fuit pas le trait caché dessous', () => {
  for (const forme of ['circle (.4)', 'rectangle +(.8,.8)']) for (const c of ['white', 'blue!20']) {
    const o = forme[0] === 'c' ? '(0,0)' : '(-.4,-.4)', s = rend(`\\draw[thick] (-3,0)--(3,0); \\draw[thick] (0,-3)--(0,3); \\filldraw[fill=${c},draw=black] ${o} ${forme}; \\node at (0,0) {$6$};`), r = fini(s);
    assert.equal(ecart(r.etiquettes[0], s.etiquettes[0]), 0, forme); assert.equal(juge(r).barrees, 0);
  }
});
test('un fond ne cache que ce qu’il couvre vraiment', () => {
  const dessus = rend('\\fill[white] (0,0) circle (.4); \\draw[thick] (-3,0)--(3,0); \\node at (0,0) {$6$};'); assert.equal(juge(dessus).barrees, 1); assert.ok(ecart(fini(dessus).etiquettes[0], dessus.etiquettes[0]) > 3);
  const triangle = rend('\\draw[thick] (-3,.9)--(3,.9); \\fill[white] (-1,-1)--(1,-1)--(0,1.2)--cycle; \\node at (.6,.9) {$r$};'); assert.equal(juge(triangle).barrees, 1, 'hors du triangle, le trait se voit');
});
test('une couleur illisible sur sa surface reçoit un liseré, sans changer de couleur ni de place', () => {
  assert.equal(contraste([0, 0, 0], [255, 255, 255]), 21); assert.equal(contraste([9, 9, 9], [9, 9, 9]), 1);
  for (const theme of ['clair', 'sombre']) {
    const p = palette(theme), s = rend('\\fill[blue!60] (-1,-1) rectangle (1,1); \\node[red] at (0,.5) {$h$}; \\node[black] at (0,-.5) {$f$}; \\node[red] at (2,0) {$k$};', { p }), r = detache(s, p.couleur('white'), p.couleur('black'));
    assert.ok([p.couleur('white'), p.couleur('black')].includes(de(r, '$h$').lisere), theme); assert.equal(de(r, '$f$').lisere, undefined); assert.equal(de(r, '$k$').lisere, undefined, 'rien sur le papier nu');
    s.etiquettes.forEach((e, i) => assert.deepEqual({ ...r.etiquettes[i], lisere: undefined }, { ...e, lisere: undefined }));
  }
});

/* ---------- mots penchés ---------- */
test('des mots penchés côte à côte, qui ne se touchent pas, gardent leur place', () => {
  const s = rend([0, 0.75, 1.5, 2.25].map((x, i) => `\\node[rotate=45,left] at (${x},-.1) {${['janvier', 'février', 'mars', 'avril'][i]}};`).join('')); assert.deepEqual(sur(fini(s).etiquettes, s.etiquettes), []);
  const t = rend('\\draw (0,0) -- (3,1.5) node[midway,sloped,above] {pente} node[midway,sloped,below] {base};'); assert.deepEqual(sur(fini(t).etiquettes, t.etiquettes), []);
});

/* ---------- contrat ---------- */
test('étiquettes fixes : rien ne bouge, ni la rangée, ni l’angle, ni le nombre barré', () => {
  const code = '\\fill (0,0) circle (2pt) node[above] {$A_1$} (.3,0) circle (2pt) node[above] {$B_1$}; \\draw (-3,2)--(3,2); \\node at (0,2) {$C$};', s = rend(code, { fixes: true }), f = figure(s, { D: { etiquettes: 'fixes' }, poses: null }); // le cœur n'est pas consulté
  assert.deepEqual(sur(finition(f, s).etiquettes, s.etiquettes), []); assert.deepEqual(sur(finition(f, s, 100).etiquettes, s.etiquettes), []);
});
test('`v` va toujours du point au texte, là où il est vraiment', () => {
  const s = rend('\\draw (-3,.35)--(3,.35); \\fill (0,0) circle (2pt) node[above] {$A$};'), r = fini(s), e = r.etiquettes[0]; assert.ok(ecart(e, s.etiquettes[0]) > 1);
  assert.ok(Math.abs(e.x - e.v[0]) < 0.02 && Math.abs(e.y - e.v[1]) < 0.02, `point en ${e.x - e.v[0]}, ${e.y - e.v[1]}`);
});
test('avec le cœur d’avant la 3.19, la figure se dessine comme avant', () => {
  const x = instance.exports; let vide = false; // l'ancien cœur ne répond rien aux demandes qu'il ne connaît pas
  const ancien = { memory: x.memory, alloc: n => x.alloc(n), dealloc: (p, n) => x.dealloc(p, n), out_ptr: () => x.out_ptr(), out_len: () => (vide ? 0 : x.out_len()), process: (p, n) => { vide = [31, 33].includes(new Float64Array(x.memory.buffer.slice(p, p + 8))[0]); if (!vide) x.process(p, n); } };
  const s = rend('\\fill (0,0) circle (2pt) node[above right] {$A$}; \\draw (0,0)--(2,2);');
  try { assert.ok(brancherCoeur(ancien)); const p = place([s], cadre, P); assert.ok(p && p.apres <= p.avant); assert.equal(juge(s).ambigues, 0); assert.ok(juge(s).barrees > 0); assert.ok(finition(figure(s), s).etiquettes.length === 1); } finally { assert.ok(brancherCoeur(x)); }
});

/* ---------- figure qui bouge ---------- */
/* Un point fait le tour du repère à pas réguliers ; renvoie le plus grand saut de son nom, son propre chemin retiré. */
const tour = (code, N, dt = 1000 / 60, plus = {}) => {
  const memoire = new Map(); let avant = null, pire = 0, fondus = 0;
  for (let i = 0; i <= N; i++) {
    const s = rend(code(i / N)), r = protege(s, { cadre, papier: 1, memoire, dt, ...plus }), e = r.etiquettes[0], d = [e.x - s.etiquettes[0].x, e.y - s.etiquettes[0].y], fondu = r.etiquettes.some(q => q.sortie); fondus += fondu;
    if (avant && !fondu) pire = Math.max(pire, Math.hypot(d[0] - avant[0], d[1] - avant[1])); avant = fondu ? null : d;
  }
  return { pire, fondus };
};
test('le nom d’un point qui traverse des traits change de côté en douceur, jamais d’un bond', () => {
  const croix = t => { const a = 2 * Math.PI * t; return `\\fill (${2 * Math.cos(a)},${2 * Math.sin(a)}) circle (2pt) node[above right] {$M$}; \\draw[->] (-4,0)--(4,0); \\draw[->] (0,-4)--(0,4); \\draw (-3,-3)--(3,3);`; };
  const etroit = t => `\\fill (${3 * t - 1.5},0) circle (2pt) node[above] {$K$}; \\draw (-3,.25)--(3,.25) (-3,-.9)--(3,.7) (0,-2)--(0,2) (-2,-2)--(2,2) (-2,2)--(2,-2);`;
  for (const f of [croix, etroit]) { const r = tour(f, 300); assert.ok(r.pire <= 5, `saut de ${r.pire.toFixed(1)} px`); }
});
test('après une pause, l’étape suivante se montre d’un coup, sans glisser ni s’effacer', () => {
  const E = ['.35', '.6'].map(y => rend(`\\draw (-3,${y})--(3,${y}); \\fill (0,0) circle (2pt) node[above] {$A$};`)), memoire = new Map(), o = { cadre, papier: 1, dt: 1000 / 60 };
  const a = protege(E[0], { ...o, memoire }).etiquettes[0]; assert.ok(ecart(a, E[0].etiquettes[0]) > 5);
  const suite = protege(E[1], { ...o, memoire: new Map(memoire) }), pause = protege(E[1], { ...o, memoire: new Map(memoire), suite: false });
  assert.ok(suite.etiquettes.length === 2 || ecart(suite.etiquettes[0], a) <= 5, 'en mouvement : un fondu, ou un petit pas');
  assert.equal(pause.etiquettes.length, 1); assert.equal(juge(pause).barrees, 0, 'après une pause : tout de suite à sa place');
});
