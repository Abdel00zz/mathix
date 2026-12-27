/* Schémas pédagogiques (src/pedagogie.js) : le dessin dit-il la bonne mathématique ? */
import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete } from '../src/interprete.js';
import { palette } from '../src/couleurs.js';
import { equivalents, versLatex } from '../src/latex.js';
import { PEDAGOGIE } from '../src/pedagogie.js';

const rend = (code, variables = {}) => new Interprete({ palette: palette('clair'), mesure: t => ({ w: t.length * 5, h: 14 }) }).rend(code, { k: 40, variables, points: {} });
const textes = s => s.etiquettes.map(e => e.tx.replace(/\\small|\s|\$/g, ''));
const proche = (a, b, e = 1e-3) => a.forEach((x, i) => assert.ok(Math.abs(x - b[i]) < e, `${a} ≠ ${b}`));
const plat = n => (n.t === 'g' ? n.e.flatMap(plat) : [n]);
const EXEMPLES = {
  balance: '\\balance[penche=\\t]{$2x+3$}{$11$}', bande: '\\bande[pris=2,total={$60$ DH},valeur={$24$ DH},avance=\\u]{5}', sauts: '\\sauts[nom=u,avance=\\u]{0}{3}{4}', pente: '\\pente[avance=\\u]{(0,1)}{2}',
  dichotomie: '\\dichotomie[etapes=4,avance=\\u]{\\x*\\x-2}{1:2}', projete: '\\projete[mesure,avance=\\u]{(0,0)}{(4,0)}{(1,3)}', chasles: '\\chasles[noms={A,B,C},avance=\\u]{(0,0),(2,1),(3,0)}',
  tableausignes: '\\tableausignes[produit=$P(x)$,avance=\\u]{$-2$,$1$}{$x+2$/-0+|+, $x-1$/-|-0+}', trianglerectangle: '\\trianglerectangle[noms={A,B,C},angle=$\\alpha$,marque=cos,mots,avance=\\u]{4}{3}',
  lecture: '\\lecture[noms={$a$,$f(a)$},avance=\\u]{\\x*\\x/2}{\\a}', antecedents: '\\antecedents[nom=$k$,solution=<,noms={$x_1$,$x_2$},avance=\\u]{\\x*\\x-1}{-2:2}{\\k}',
};
const V = { u: 9, t: 0, a: 2, k: 1 };

test('chaque schéma se dessine, à toutes les étapes, sans option ignorée, et s’exporte', () => {
  assert.deepEqual(Object.keys(EXEMPLES).sort(), Object.keys(PEDAGOGIE).sort());
  for (const [n, code] of Object.entries(EXEMPLES)) {
    for (const u of [0, 0.5, 1.7, 9]) { const s = rend(code, { ...V, u }); assert.deepEqual(s.ignores, [], n); assert.ok(s.svg.length, n); }
    const plein = code.replace(/,?avance=\\u/, '').replace('\\a}', '2}').replace('\\k}', '1}').replace('penche=\\t', 'penche=0'), e = equivalents(plein); rend(plein);
    const t = versLatex(plein, {}, {}, { document: true, equivalents: equivalents(plein) }); assert.doesNotMatch(t, new RegExp(`\\\\${n}(?![a-z])`), `${n} est écrit en TikZ ordinaire`); assert.ok(e.size, n);
  }
});
test('le projeté est orthogonal, et son nom sert plus loin', () => {
  const p = rend('\\projete[nom=K]{(1,1)}{(5,3)}{(2,4)}').points.get('K').p; proche(p, [1 + 4 * 0.5, 1 + 2 * 0.5]);
  assert.ok(Math.abs((2 - p[0]) * 4 + (4 - p[1]) * 2) < 1e-9);
});
test('le signe du produit suit la règle, la valeur interdite l’emporte', () => {
  const fin = code => textes(rend(code)).slice(-6);
  assert.deepEqual(fin('\\tableausignes[produit=$P$]{$-2$,$1$}{$x+2$/-0+|+, $x-1$/-|-0+}'), ['P', '+', '0', '-', '0', '+']);
  assert.deepEqual(textes(rend('\\tableausignes[produit=$Q$]{$1$}{$x$/-|+, $x-1$/-d+}')).slice(-3), ['Q', '+', '+']);
  assert.throws(() => rend('\\tableausignes{$1$}{$x$/-+}'), /un signe par intervalle/);
});
test('sauts : le nom des termes tombe au bon endroit', () => {
  const s = rend('\\sauts[nom=u]{1}{2,-1}{3}'), x = t => s.etiquettes.find(e => e.tx.includes(t)).x / 40;
  proche([x('_{0}'), x('_{1}'), x('_{2}'), x('_{3}')], [1, 3, 2, 4]); assert.ok(textes(s).includes('+2') && textes(s).includes('-1'));
});
test('antécédents : toutes les solutions, et rien là où la fonction saute', () => {
  const noms = code => textes(rend(code)).filter(t => /^x/.test(t)).length, M = 'noms={$x_1$,$x_2$,$x_3$,$x_4$}';
  assert.equal(noms(`\\antecedents[${M}]{\\x^3-3*\\x}{-3:3}{0}`), 3); assert.equal(noms(`\\antecedents[${M}]{\\x*\\x}{-3:3}{0}`), 1);
  assert.equal(noms(`\\antecedents[${M}]{1/\\x}{-3:3.1}{0.5}`), 1); assert.equal(noms(`\\antecedents[${M}]{\\x*\\x}{-3:3}{-1}`), 0);
});
test('dichotomie : chaque intervalle est deux fois plus court et garde la solution', () => {
  const L = rend('\\dichotomie[etapes=4]{\\x*\\x-2}{1:2}').svg.flatMap(plat).filter(n => n.a.stroke && /^M\S+ \S+L\S+ \S+$/.test(n.a.d)).map(n => n.a.d.match(/-?[\d.]+/g).map(Number)).filter(q => q[1] === q[3]).map(q => [q[0] / 40, q[2] / 40]);
  assert.equal(L.length, 5); L.forEach(([a, b], i) => { proche([b - a], [2 ** -i]); assert.ok(a <= Math.SQRT2 && Math.SQRT2 <= b); });
  assert.throws(() => rend('\\dichotomie{\\x*\\x+1}{0:1}'), /signes contraires/);
});
test('pente : le triangle monte de m quand x avance de dx', () => {
  assert.deepEqual(textes(rend('\\pente[dx=2]{(0,1)}{-1.5}')), ['2', '-3'].map(x => x)); assert.deepEqual(textes(rend('\\pente[noms={$1$,$a$}]{(0,1)}{2}')), ['1', 'a']);
});
test('erreurs en clair', () => {
  for (const [c, m] of [['\\bande{0}', /1 à 60/], ['\\sauts{0}{a}', /./], ['\\trianglerectangle{0}{3}', /positifs/], ['\\trianglerectangle[marque=sec]{4}{3}', /cos, sin ou tan/], ['\\chasles{(0,0),(1,1)}', /3 à 12/], ['\\antecedents[solution=x]{\\x}{0:1}{0}', /solution/]]) assert.throws(() => rend(c), m, c);
});

test('dichotomie agrandie : on lit les bornes, on s’arrête sur une valeur exacte', () => {
  const s = rend('\\dichotomie[largeur=4,etapes=3,ecart=1]{\\x*\\x-2}{1:2}');
  assert.deepEqual(textes(s).slice(-2),['1{,}375','1{,}5']);
  const t = rend('\\dichotomie[largeur=4,etapes=3]{\\x-1}{0:2}');
  assert.deepEqual(textes(t),['0','2','1']);
});
