// La finition des leçons animées : étiquettes qui gardent leur taille à l'écran, bouts et angles ronds, calculs coupés entre deux idées.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { lireManim } from '../engines/tikz/src/manim/moteur.js';
import { ligne } from '../engines/tikz/src/manim/phrase.js';

const module = new WebAssembly.Module(readFileSync(new URL('../engines/manim_engine.wasm', import.meta.url)));
const ouvre = (corps, o) => lireManim(new WebAssembly.Instance(module, {}).exports, `from manim import *\nclass S(Scene):\n    def construct(self):\n${corps.split('\n').map(l => '        ' + l).join('\n')}\n`, o);
const nombres = s => [...s.matchAll(/[ MLC"](-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)/g)].map(m => [+m[1], +m[2]]);
const boite = s => { const P = nombres(s), x = P.map(p => p[0]), y = P.map(p => p[1]); return [Math.min(...x), Math.min(...y), Math.max(...x), Math.max(...y)]; };
const image = (corps, { k, ...o } = {}) => { const f = ouvre(corps, o); const change = k && f.agrandi(k), s = f.svg(.5, 1280); f.ferme(); return { s, change }; };
const chemins = s => [...s.matchAll(/<path[^>]*\sd="([^"]+)"/g)].map(m => m[1]);

test('une étiquette se réduit d’autant que la page agrandit, autour de son centre ; un autre texte suit la page', () => {
  const corps = m => `t = Tex("AB", font_size=60)${m}\nself.add(t)\nself.wait()`, taille = s => { const P = chemins(s).filter(d => d.length > 20).join(' '), b = boite(P); return [b[2] - b[0], (b[0] + b[2]) / 2]; };
  const [l1, c1] = taille(image(corps('.etiquette()')).s), r = image(corps('.etiquette()'), { k: 1.25 }), [l2, c2] = taille(r.s);
  assert.equal(r.change, true); assert.ok(Math.abs(l2 * 1.25 / l1 - 1) < .01, `${l1} puis ${l2}`); assert.ok(Math.abs(c1 - c2) < .5);
  const libre = image(corps(''), { k: 1.25 }); assert.equal(libre.change, false); assert.equal(libre.s, image(corps('')).s);
});
test('un agrandissement impossible est refusé', () => { const f = ouvre('self.add(Tex("A").etiquette())\nself.wait()'); for (const k of [0, -1, NaN, Infinity, 50]) assert.equal(f.agrandi(k), false, `${k}`); f.ferme(); });
test('le soin arrondit les bouts dont la scène n’a rien dit, et respecte les autres', () => {
  const trait = (o = '') => `l = Line(LEFT, RIGHT, stroke_width=20${o})\nself.add(l)\nself.wait()`;
  const sans = image(trait()).s, avec = image(trait(), { soin: true }).s;
  assert.notEqual(sans, avec); assert.match(avec, /stroke-linecap="round"/); assert.doesNotMatch(sans, /stroke-linecap="round"/);
  const dit = 'l = Line(LEFT, RIGHT, stroke_width=20)\nl.set_cap_style(CapStyleType.BUTT)\nself.add(l)\nself.wait()'; assert.doesNotMatch(image(dit, { soin: true }).s, /stroke-linecap="round"/);
});
test('une ligne de calcul se lit : sa liaison, son côté gauche, son signe, et ce que dit la voix', () => {
  const l = ligne(String.raw`\ligne[Donc]{x+2=0}{on retire deux}`); assert.ok(l); assert.match(JSON.stringify(l), /Donc/); assert.equal(l.voix, 'on retire deux');
  assert.equal(ligne('Une phrase ordinaire avec $x=2$.'), null);
  assert.ok(ligne(String.raw`\resultat[Donc]{$\begin{cases}x=1\\y=2\end{cases}$}{un et deux}`));
});
