// Figure, animation, figure dynamique : les mêmes trois mots en TikZ, dans une scène Manim et dans l'Atelier.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import * as MT from '../vendor/mathix-tikz/mathix-tikz.js';
import { verifie } from '../assets/js/express/tikz-verif.js';
import { TYPES } from '../assets/js/express/types.js';
import { sceneAEnregistrer } from '../assets/js/express/atelier-modeles.js';
import { lireManim } from '../engines/tikz/src/manim/moteur.js';
import { fichierMp4 } from '../engines/tikz/src/manim/video.js';

const RACINE = path.resolve(import.meta.dirname, '..');
const moteur = new WebAssembly.Module(fs.readFileSync(path.join(RACINE, 'engines/manim_engine.wasm')));
const scene = (code) => { const f = lireManim(new WebAssembly.Instance(moteur, {}).exports, code); f.ferme(); return f; };
const tete = 'from manim import *\n', corps = (l) => `class S(Scene):\n    def construct(self):\n${l.map((x) => `        ${x}\n`).join('')}`;

const TIKZ = {
  figure: '\\draw (0,0) circle (1);',
  animation: '% etape {A.} : u=0 | u=1 1s\n% bilan {B.} : u=0 1s\n\\draw (0,0) circle ({1+\\u});',
  dynamique: '%! curseur a = 1 [0:3:0.1] {$a$}\n\\draw (0,0) circle (\\a);',
};
const MANIM = {
  figure: tete + corps(['self.add(Circle())']),
  animation: tete + corps(['self.next_section("A.")', 'self.play(Create(Circle()))']),
  dynamique: `${tete}#! curseur a [0:3:0.1] {a}\n${corps(['a = ValueTracker(1)', 'self.add(always_redraw(lambda: Circle(radius=a.get_value())))'])}`,
};

test('le type se déduit de ce que fait la figure, en TikZ comme en Manim', () => {
  assert.deepEqual(Object.keys(TYPES), ['figure', 'animation', 'dynamique']);
  for (const t of Object.keys(TYPES)) {
    assert.equal(verifie(MT, TIKZ[t]).type, t);
    assert.equal(scene(MANIM[t]).type, t);
  }
});

test('un objet à toucher ou une tuile rendent la figure dynamique, et leur contrôle nomme la ligne fautive', () => {
  const touche = '%! touche a = 0 {Voyant}\n\\fill[touche=a] (0,0) circle (.4);', tuile = '%! case K = (0,0)\n%! tuile A = (0,2) {$x$}\n%! verifie\n%! mission {Oui.} : \\Kn==1';
  for (const code of [touche, tuile]) {
    const r = verifie(MT, code, { complet: true });
    assert.deepEqual([r.type, r.erreurs, r.ignores], ['dynamique', [], []], code);
  }
  assert.ok(verifie(MT, tuile, { complet: true }).essais >= 3);
  const oubli = verifie(MT, '%! vue 0:1 0:1\n%! touche a = 0 {Voyant}\n\\fill (0,0) circle (.4);').erreurs[0], inconnu = verifie(MT, '%! vue 0:1 0:1\n\\fill[touche=b] (0,0) circle (.4);').erreurs[0];
  assert.deepEqual([oubli.ligne, inconnu.ligne], [2, 2]);
  assert.match(oubli.message, /touche=a/);
  assert.match(inconnu.message, /%! touche b/);
});

test('le type écrit en tête est contrôlé, avec sa ligne', () => {
  for (const vrai of Object.keys(TYPES)) for (const ecrit of Object.keys(TYPES)) {
    const r = verifie(MT, `% note\n%! type ${ecrit}\n${TIKZ[vrai]}`), film = scene(`#! type ${ecrit}\n${MANIM[vrai]}`);
    assert.equal(r.erreurs.length, +(vrai !== ecrit), `${ecrit} pour ${vrai}`);
    assert.equal(film.avis.length, +(vrai !== ecrit), `${ecrit} pour ${vrai}`);
    if (vrai !== ecrit) { assert.equal(r.erreurs[0].ligne, 2); assert.match(r.erreurs[0].message, new RegExp(`« ${ecrit} ».*« ${vrai} »`)); }
  }
  assert.match(verifie(MT, '%! type film\n\\draw (0,0) -- (1,1);').erreurs[0].message, /Écrivez figure, animation ou dynamique/);
});

test('une scène choisie dans l’Atelier s’enregistre par son nom, puis par son texte dès qu’on la change', () => {
  const s = { type: 'chapitre', id: 'poignee', code: 'x' }, film = { type: 'animation', cadre: [8, 6] };
  assert.deepEqual(sceneAEnregistrer(s, 'x', 'A', film), { kind: 'manim', ref: 'poignee', code: null, alt: 'A', aspect: 1.3333, recit: true });
  assert.deepEqual(sceneAEnregistrer(s, 'y', 'A', { ...film, type: 'figure' }), { kind: 'manim', ref: null, code: 'y', alt: 'A', aspect: 1.3333, recit: null });
});

test('le fichier MP4 range les images à la place annoncée', async () => {
  const images = [5, 7, 3].map((n, i) => ({ octets: new Uint8Array(n).fill(i + 1), cle: i === 0 }));
  const o = Buffer.from(await fichierMp4({ largeur: 16, hauteur: 8, cadence: 60, avcC: new Uint8Array([1, 2]), images }).arrayBuffer());
  const boites = [];
  for (let k = 0; k < o.length; k += o.readUInt32BE(k)) boites.push(o.toString('latin1', k + 4, k + 8));
  assert.deepEqual(boites, ['ftyp', 'moov', 'mdat']);
  const debut = o.readUInt32BE(o.indexOf('stco') + 12);
  assert.deepEqual([...o.subarray(debut)], [1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3]);
  assert.equal(o.readUInt32BE(o.indexOf('stsz') + 12), 3);
});
