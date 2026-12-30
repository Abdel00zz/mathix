// Écrire une réponse, relier : ce que lit le moteur, ce que juge le calcul exact, ce que tape le clavier. Les gestes eux-mêmes se font au navigateur.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { directives } from '../src/directives.js';
import { brancherCalcul } from '../src/exact.js';
import { avis, calculsDe, enLatex, frappe, touchesDe, veutJuge } from '../src/saisie.js';

const wasm = () => brancherCalcul(new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(new URL('../../calcul.wasm', import.meta.url))), {}).exports);
const saisie = (attend, ...vaut) => ({ n: 'K', attend, vaut });

test('un nombre simple se juge sans charger le calcul exact, et comme lui', () => {
  const cas = [['5/3', '5/3'], ['10/6', '5/3'], ['-0,4', '-2/5'], ['0,4', '2/5'], ['−7', '-7'], ['12', '7'], ['3/1', '3'], ['0/5', '0']], ici = [];
  for (const [s, a] of cas) { const z = saisie(a, '7'); assert.equal(veutJuge(z), false, a); ici.push(avis(z, s)); }
  wasm();
  // « x » parmi les erreurs prévues oblige à passer par calcul.wasm : les deux chemins doivent dire la même chose.
  cas.forEach(([s, a], i) => { const r = avis(saisie(a, '7', 'x'), s); for (const k of ['lisible', 'juste', 'irreductible']) assert.equal(r[k], ici[i][k], `${s} pour ${a} : ${k}`); assert.ok(Math.abs(r.valeur - ici[i].valeur) < 1e-14, s); assert.equal(r.vaut[0], ici[i].vaut[0], s); });
  for (const s of ['', '-', '5/', '1/0', '3,']) assert.equal(avis(saisie('5'), s).lisible, false, `« ${s} »`);
});

test('une formule est juste sous toutes ses écritures ; sa forme se lit à part', () => {
  wasm(); const z = saisie('x^2+10x+25', 'x^2+25', 'x^2+5x+25'), f = (s) => { const r = avis(z, s); return [r.juste, r.reduit, r.factorise, ...r.vaut].map(Number).join(''); };
  assert.equal(f('x²+10x+25'), '11000'); assert.equal(f('25+10x+x²'), '11000'); assert.equal(f('(x+5)²'), '10100');
  assert.equal(f('x²+5x+5x+25'), '10000'); assert.equal(f('x²+25'), '01010'); assert.equal(f('x²+5x+25'), '01001');
  const p = saisie('(x-3)(x+3)'); assert.equal(avis(p, '(3+x)(x-3)').factorise, true); assert.equal(avis(p, 'x²-9').factorise, false); assert.equal(avis(p, 'x²-9').juste, true);
});

test('les variables d’une saisie servent aux missions et aux conseils', () => {
  const D = directives('%! saisie K = (1,2) 2x.9 {prix} attend {12}\n%! verifie si \\Kn\n%! mission {Prix} : \\Kjuste\n%! conseil {Trop.} si K vaut {13} || K vaut {14}');
  assert.deepEqual([D.saisies[0].n, D.saisies[0].attend, D.saisies[0].vaut], ['K', '12', ['13', '14']]);
  let s = '14'; const C = calculsDe(D.saisies[0], () => s); assert.deepEqual([C.K(), C.Kn(), C.Kjuste(), C.Kvauta(), C.Kvautb()], [14, 1, 0, 0, 1]);
  s = ''; assert.deepEqual([C.K(), C.Kn(), C.Kjuste()], [0, 0, 0]);
  assert.throws(() => directives('%! saisie K = (0,0)\n%! verifie\n%! mission {a} : \\Kn\n%! conseil {b} si L vaut {3}'), /saisie L/);
});

test('ce qui est tapé s’écrit en formule, même au milieu de la frappe', () => {
  for (const [s, l] of [['5/3', '\\dfrac{5}{3}'], ['5/', '\\dfrac{5}{\\square }'], ['-0,4', '-0{,}4'], ['x²+5x', 'x^2+5x'], ['(x+1)²', '(x+1)^2'], ['(x+1', '(x+1'], ['(x+1)/2', '\\dfrac{x+1}{2}'], ['10^-4', '10^{-4}'], ['√2', '\\sqrt{2}']]) assert.equal(enLatex(s), l, s);
});

test('le clavier n’a que les touches utiles et refuse ce qui n’a pas de sens', () => {
  assert.deepEqual(touchesDe(saisie('12')).plus, []); assert.deepEqual(touchesDe(saisie('x^2+10x+25', '(x+5)^2')).plus, ['x', '²', '+', '(', ')']);
  assert.ok(touchesDe(saisie('4,2×10^-4')).plus.includes('^')); assert.ok(touchesDe(saisie('2√3')).plus.includes('√'));
  assert.equal(frappe('', '/'), null); assert.equal(frappe('5/', '/'), null); assert.equal(frappe('3,', ','), null); assert.equal(frappe('3,1', ','), null); assert.equal(frappe('', ','), '0,'); assert.equal(frappe('2', '.'), '2,');
  assert.equal(frappe('12', 'efface'), '1'); assert.equal(frappe('', 'efface'), null); assert.equal(frappe('1'.repeat(28), '1'), null);
});

test('relier : une prise et une cible, chacune avec son rang', () => {
  const D = directives('%! prise A = (0,2) 2x1 {$a$}\n%! prise B = (0,0) {$b$}\n%! cible K = (4,2) 1x1 {$1$}\n%! cible L = (4,0) nue {dessin}\n%! verifie\n%! mission {Paires} : \\A==2 && \\B==1');
  assert.equal(D.tuiles.length, 2); assert.equal(D.cases.length, 2);
  assert.throws(() => directives('%! prise A = (0,0) {a}'), /cible/);
  assert.throws(() => directives('%! prise A = (0,0) {a}\n%! cible K = (1,0) {b}\n%! case L = (2,0)\n%! tuile B = (3,0) {c}'));
});
