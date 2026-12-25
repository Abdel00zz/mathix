/* Physique (src/mouvement.js, src/physique.js) : le calcul suit-il la loi du cours ? */
import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { equivalents, versLatex } from '../src/latex.js';
import { PHYSIQUE } from '../src/physique.js';
import { MOUVEMENT } from '../src/mouvement.js';

const neuf = () => new Interprete({ palette: palette('clair'), mesure: t => ({ w: t.length * 5, h: 14 }) });
const rend = (code, variables = {}, it = neuf()) => it.rend(code, { k: 40, variables, points: {} });
/** Les valeurs d'expressions après un mouvement, lues par des points. */
const lis = (code, L, variables = {}) => { const s = rend(`${code}\n${L.map((x, i) => `\\coordinate (r${i}) at ({${x}},0);`).join('\n')}`, variables); return L.map((_, i) => s.points.get(`r${i}`).p[0]); };
const proche = (a, b, e = 1e-4) => { assert.equal(a.length, b.length); a.forEach((x, i) => assert.ok(Math.abs(x - b[i]) < e, `${a} ≠ ${b}`)); };
const plat = n => (n.t === 'g' ? n.e.flatMap(plat) : [n]);
const RESSORT = "\\mouvement{\\t}{0:10}{x=2,v=0}{x'=\\v,v'=-4*\\x}";
const EXEMPLES = {
  mouvement: `${RESSORT} \\fill (\\x,0) circle (2pt);`, trajectoire: `${RESSORT}\\trajectoire[estompe,releve=.5]{\\t,\\x}`,
  ressort: '\\coordinate (A) at (0,0); \\ressort[spires=8]{A}{(3,1)}', support: '\\support{(0,0)}{(3,0)}', forces: '\\forces[echelle=.2,avance=\\u]{(1,1)}{(0,-9.8)/$\\vec P$,(3,4)/$\\vec T$/orange}',
  lignesdechamp: '\\lignesdechamp[par=8,potentiels={.5},avance=\\u]{1/(-1.5,0),-1/(1.5,0)}{-3:3}{-2:2}', ondes: '\\ondes[lambda=.5,rayon=3,vitesse=.4]{(0,0)}{-3:3}{-2:2}', refraction: '\\refraction[n2=1.33,milieux={air,eau},avance=\\u]{45}',
  lentille: '\\lentille[avance=\\u]{2}{-3}{1}', circuit: '\\circuit[courant=.3]{pile/$E$;interrupteur/$K$/1,resistance/$R$;condensateur/$C$/.5;lampe/$L$/.7,bobine/$L$}', gaz: '\\gaz[n=20,marque]{4}{3}{1.5}', noyaux: '\\noyaux[lambda=.4]{40}{1}',
};

test('chaque commande se dessine à toutes les étapes, sans option ignorée, et s’exporte', () => {
  assert.deepEqual(Object.keys(EXEMPLES).sort(), [...Object.keys(PHYSIQUE), ...Object.keys(MOUVEMENT)].sort());
  for (const [n, code] of Object.entries(EXEMPLES)) {
    for (const u of [0, 0.5, 1.7, 9]) { const s = rend(code, { u }); assert.deepEqual(s.ignores, [], n); assert.ok(u === 0 || s.svg.length, n); assert.doesNotMatch(JSON.stringify(s.svg), /NaN/, n); }
    const plein = code.replace(/,?avance=\\u/, ''); rend(plein); const e = equivalents(plein), t = versLatex(plein, {}, {}, { document: true, equivalents: e });
    assert.doesNotMatch(t, new RegExp(`\\\\${n}(?![a-z])`), `${n} est écrit en TikZ ordinaire`);
  }
});
test('mouvement : oscillateur, chute avec frottement et énergie, comparés aux formules', () => {
  for (const t of [0, 1, 3.7, 10]) proche(lis(RESSORT, ['\\x', '\\v', 'x(2)'], { t }), [2 * Math.cos(2 * t), -4 * Math.sin(2 * t), 2 * Math.cos(4)]);
  proche(lis("\\mouvement{\\t}{0:6}{v=0}{v'=9.8-.5*\\v}", ['\\v'], { t: 4 }), [19.6 * (1 - Math.exp(-2))]);
  const [E0, E1] = lis("\\mouvement{\\t}{0:30}{x=1,y=0,a=0,b=1.2}{x'=\\a,y'=\\b,a'=-\\x/(\\x^2+\\y^2)^1.5,b'=-\\y/(\\x^2+\\y^2)^1.5}", ['a(0)^2/2+b(0)^2/2-1/veclen(x(0),y(0))', 'a(30)^2/2+b(30)^2/2-1/veclen(x(30),y(30))']); assert.ok(Math.abs(E0 - E1) < 1e-4, `${E0} ${E1}`);
});
test('mouvement : le temps peut reculer, un réglage change la solution, le reste est repris de mémoire', () => {
  const it = neuf(), code = "\\mouvement{\\t}{0:5}{x=1}{x'=-\\k*\\x}\\coordinate (r) at (\\x,0);", x = (t, k) => rend(code, { t, k }, it).points.get('r').p[0];
  proche([x(3, 1), x(1, 1), x(3, 1), x(1, 2), x(1, 1)], [-3, -1, -3, -2, -1].map(Math.exp));
});
test('mouvement : rebonds au bon instant, puis la balle reste posée', () => {
  const code = "\\mouvement[chocs={\\y<0 : y=0,v=-.8*\\v}]{\\t}{0:20}{y=1.25,v=0}{y'=\\v,v'=-10}"; /* choc à 0,5 s, vitesse 5 puis 4 : sommet 0,8 à 0,9 s */
  proche(lis(code, ['y(.9)', 'y(.5)'], { t: 0 }), [0.8, 0], 2e-2); proche(lis(code, ['y(20)'], { t: 0 }), [0], 1e-2);
  const L = lis(code, Array.from({ length: 40 }, (_, i) => `y(${i / 2})`), { t: 0 }); assert.ok(Math.min(...L) > -1e-2, `${Math.min(...L)}`);
});
test('trajectoire : elle s’arrête à l’instant voulu et relève des points réguliers', () => {
  const s = rend("\\mouvement{\\t}{0:4}{x=0}{x'=2}\\trajectoire[releve=.5]{\\x,0}", { t: 2 }).svg.flatMap(plat), d = s.find(n => /L/.test(n.a.d || '')).a.d.match(/-?[\d.]+/g).map(Number); proche([d[0] / 40, d.at(-2) / 40], [0, 4], 1e-2); assert.equal(s.filter(n => n.a.fill && n.a.fill !== 'none').length, 5);
});
test('réfraction : Snell-Descartes, réflexion totale au-delà de l’angle limite', () => {
  const r = (c, i) => lis(`\\refraction[${c}]{${i}}`, ['\\anglerefracte', '\\partreflechie']); proche([r('n2=1.5', 30)[0]], [Math.asin(0.5 / 1.5) * 180 / Math.PI]); proche([r('n2=1.5', 0)[1]], [0.04]); proche(r('n1=1.5,n2=1', 45), [90, 1]); assert.ok(r('n1=1.5,n2=1', 41)[0] < 90);
});
test('lentille : les rayons sortants passent tous par l’image', () => {
  for (const [f, o] of [[2, -3], [2, -1], [-2, -3]]) {
    const p = 1 / (1 / f + 1 / o), h = 0.5, y = (h * p) / o, L = rend(`\\lentille[largeur=8]{${f}}{${o}}{${h}}`).svg.flatMap(plat).map(n => (n.a.d || '').match(/-?[\d.]+/g)?.map(z => z / 40)).filter(d => d && d.length === 6 && Math.abs(d[0] - o) < 0.02 && Math.abs(d[4] - 8) < 0.02);
    assert.ok(L.length >= 2, `f = ${f}`); for (const d of L) { const m = (d[5] - d[3]) / 8; assert.ok(Math.abs(-(d[3] + m * p) - y) < 0.03, `f = ${f}, objet ${o} : ${-(d[3] + m * p)} ≠ ${y}`); }
  }
});
test('lignes de champ : entre deux charges opposées, elles partent de + et arrivent à −', () => {
  const D = rend('\\lignesdechamp[par=12]{1/(-1,0),-1/(1,0)}{-9:9}{-9:9}').svg.flatMap(plat).filter(n => (n.a.d || '').length > 400).map(n => n.a.d.match(/-?[\d.]+/g).map(z => z / 40)); assert.ok(D.length >= 6); for (const d of D.slice(0, 6)) assert.ok(Math.hypot(d[0] + 1, d[1]) < 0.05, `départ ${d.slice(0, 2)}`); assert.ok(D.filter(d => Math.hypot(d.at(-2) - 1, d.at(-1)) < 0.05).length >= 6);
});
test('gaz et noyaux : personne ne sort de la boîte, la moitié reste après une demi-vie', () => {
  for (const t of [0, 3.3, 50]) for (const n of rend(`\\gaz[n=60]{4}{3}{${t}}`).svg.flatMap(plat)) { const b = (n.a.d || '').match(/-?[\d.]+/g); if (b) { const [x, y] = b.map(z => z / 40); assert.ok(x > -0.1 && x < 4.1 && y < 0.1 && y > -3.1); } }
  proche(lis(`\\noyaux[lambda=.5]{100}{${Math.log(2) / 0.5}}`, ['\\restants']), [50], 0.6); proche(lis('\\noyaux[lambda=.5]{100}{0}', ['\\restants']), [100]);
});
test('erreurs en clair', () => {
  for (const [c, m] of [["\\mouvement{\\t}{0:1}{x=1}{y'=1}", /valeur de départ de y/], ["\\mouvement{\\t}{0:9}{x=1}{x'=\\x*\\x}", /infini vers t/], ["\\mouvement{\\t}{0:1}{x=1}{x=1}", /écrivez x'/], ['\\trajectoire{\\x,0}', /d’abord \\mouvement/], ['\\circuit{pil/$E$}', /composant inconnu/], ['\\lentille{2}{3}{1}', /objet à gauche/], ['\\refraction{95}', /0 à 90/], ['\\ressort[spires=0]{(0,0)}{(1,0)}', /spires/]]) assert.throws(() => rend(c), m, c);
});
