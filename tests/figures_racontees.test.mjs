// Une figure de l'application se raconte, elle ne se règle pas : ni curseur, ni bouton, ni case, ni
// point à déplacer dans une fiche, un exercice, un quiz ou un problème. Dans le cours d'une fiche,
// toute figure est animée et expliquée, un moment après l'autre.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { chiffreEtape, commentaires } from '../assets/js/express/tikz-kit.js';
import { verifie } from '../assets/js/express/tikz-verif.js';
import * as MT from '../engines/tikz/src/index.js';

const PUBLIC = path.resolve(import.meta.dirname, '../public');
const DATA = path.join(PUBLIC, 'data');
const REGLAGE = /^\s*%!\s*(curseur|choix|bascule|point|mission|rotation)\b/m;

const fichiers = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? fichiers(path.join(d, e.name)) : [path.join(d, e.name)]));
const tous = fichiers(DATA);
const nom = (f) => path.relative(DATA, f);

/** Toutes les figures d'un document : `ref` d'une fiche, `src` d'un exercice, code écrit sur place. */
function figures(v, dans, out = []) {
  if (Array.isArray(v)) v.forEach((x) => figures(x, dans, out));
  else if (v && typeof v === 'object') {
    if (v.kind === 'tikz' || v.kind === 'media' || /\.tikz$/.test(v.src || '')) out.push({ f: v, dans });
    for (const [k, x] of Object.entries(v)) figures(x, v.type === 'application' || k === 'etapes' ? 'application' : dans, out);
  }
  return out;
}

const docs = tous.filter((f) => f.endsWith('.json') && !/(offline-packs|manifest)\.json$/.test(f))
  .map((f) => ({ f, d: JSON.parse(fs.readFileSync(f, 'utf8')) }))
  .map(({ f, d }) => ({ f, d, figs: figures(d, 'cours') })).filter((x) => x.figs.length);

const code = (f, g) => {
  if (g.code) return g.code;
  // `src` part du site (`data/…`) ou, dans une fiche, du chapitre (`figures/…`).
  const d = path.dirname(f), chapitre = path.basename(d) === 'problemes' ? d : path.dirname(d);
  const p = !g.src ? path.join(chapitre, 'figures', `${g.ref}.tikz`) : path.join(g.src.startsWith('figures/') ? chapitre : PUBLIC, g.src);
  return p.endsWith('.tikz') ? fs.readFileSync(p, 'utf8') : '';
};

test('aucune figure à régler dans les fiches, les exercices, les quiz et les problèmes', () => {
  assert.ok(docs.length > 300, 'les figures ont été trouvées');
  const fautes = docs.flatMap(({ f, figs }) => figs.filter(({ f: g }) => REGLAGE.test(code(f, g))).map(({ f: g }) => `${nom(f)} : ${g.ref || g.src}`));
  assert.deepEqual(fautes, []);
});

test('aucun fichier de figure à régler ne reste dans les chapitres', () => {
  assert.deepEqual(tous.filter((f) => f.endsWith('.tikz') && REGLAGE.test(fs.readFileSync(f, 'utf8'))).map(nom), []);
});

test('les nombres du récit suivent le dessin sans remplacer les commandes LaTeX', () => {
  const it = new MT.Interprete({ palette: MT.palette('clair') });
  const v = { h: 2.2, vec: 8 };
  const env = { lire: (n) => v[n] };
  const phrase = 'Avec $\\vec u$, le volume vaut $\\num[precision=1,zerofill]{4*\\h}$.';
  for (const [h, resultat] of [[2.2, '8{,}8'], [0.625, '2{,}5'], [0, '0{,}0']]) {
    v.h = h;
    assert.equal(chiffreEtape(phrase, it, env), 'Avec $\\vec u$, le volume vaut $' + resultat + '$.');
  }
  const faux = '% etape {Départ.} : h=1\n% bilan {$\\num{4*\\inconnue}$.} : h=0\n\\draw (0,0) -- (1,1);';
  const [erreur] = verifie(MT, faux).erreurs;
  assert.equal(erreur.etat, 'étape 2');
  assert.match(erreur.message, /inconnue/);
});

test('le signe du produit scalaire et le calcul de la projection figurent sous le dessin', () => {
  const lire = (id) => fs.readFileSync(path.join(DATA, '2eme-bac-sc-ex/geometrie-analytique-espace/figures', id + '.tikz'), 'utf8');
  const dessin = (s) => s.replace(/^\s*%.*$/gm, '');
  const angle = lire('angle'), aplomb = lire('aplomb');
  assert.doesNotMatch(dessin(angle), /\\cdot/);
  assert.match(dessin(angle), /\\vec u/);
  assert.match(dessin(angle), /\\vec v/);
  const signes = commentaires(angle).etape.filter((e) => e.t.includes('\\cdot'));
  assert.deepEqual(signes.map((e) => Math.sign(90 - e.v.c)), [1, 0, -1]);
  assert.doesNotMatch(dessin(aplomb), /x-y\+z|\\num/);
  const it = new MT.Interprete({ palette: MT.palette('clair') });
  const lectures = commentaires(aplomb).etape.filter((e) => e.t.includes('\\num'));
  assert.deepEqual(lectures.map((e) => chiffreEtape(e.t, it, { lire: (n) => e.v[n] }).match(/x-y\+z=([^$]+)/)[1]), ['1{,}5', '0{,}0']);
});

test('une figure à étapes est annoncée par « recit », et seulement elle', () => {
  const fautes = docs.flatMap(({ f, figs }) => figs.filter(({ f: g }) => g.kind !== 'media' && !!g.recit !== commentaires(code(f, g)).etape.length > 0).map(({ f: g }) => `${nom(f)} : ${g.ref || g.src}`));
  assert.deepEqual(fautes, []);
});

test('dans le cours d’une fiche, chaque figure est racontée et porte une question ou un titre', () => {
  const fautes = docs.filter(({ f, d }) => d.format === 'express')
    .flatMap(({ f, figs }) => figs.filter(({ f: g, dans }) => dans === 'cours' && !(g.recit && g.legend && g.alt && g.aspect)).map(({ f: g }) => `${nom(f)} : ${g.ref || g.src}`));
  assert.deepEqual(fautes, []);
});

test('Continuité : le même style classique partout, aucun mot dans le dessin, jamais le mot « étape »', () => {
  const c = '2eme-bac-sc-ex/continuite';
  const siens = docs.filter(({ f }) => nom(f).startsWith(c + path.sep)).flatMap(({ f, d, figs }) => figs.map(({ f: g }) => ({ f, g, fiche: d.format === 'express' })));
  const id = (g) => g.ref || path.basename(g.src, '.tikz');
  const lecon = siens.filter((x) => x.fiche).map(({ f, g }) => ({ g, s: code(f, g), C: commentaires(code(f, g)) }));
  assert.equal(lecon.length, 14, 'les figures de la leçon ont été trouvées');
  const mal = (raison, garde) => assert.deepEqual(lecon.filter(garde).map(({ g }) => id(g)), [], raison);
  mal('deux à quatre moments et un bilan', ({ g, C }) => !(g.recit && C.etape.length >= 3 && C.etape.length <= 5 && C.etape.at(-1).bilan));
  mal('la figure dit sa largeur, et la fiche annonce la même', ({ g, C }) => !(C.largeur >= 400 && C.largeur <= 600 && C.largeur === g.width));
  mal('la bibliothèque classique : mêmes traits, mêmes flèches, mêmes couleurs', ({ s }) => !/\\usetikzlibrary\{classique\}/.test(s));
  // La dichotomie place ses intervalles sous un seul axe : elle dessine elle-même sa grille.
  mal('le repère classique', ({ g, s }) => id(g) !== 'moities' && !/\\repere\[classique/.test(s));
  // Les proportions annoncées pendant l'attente sont celles du dessin : la page ne saute pas quand il arrive.
  mal('les proportions du dessin', ({ g, s }) => { const v = /%!\s*vue\s+(\S+):(\S+)\s+(\S+):(\S+)/.exec(s).slice(1).map(Number); return Math.abs(g.aspect - (v[1] - v[0]) / (v[3] - v[2])) > 0.002; });
  // L'expression de la fonction se lit dans la phrase : aucune équation n'est écrite sur le dessin.
  mal('une équation sur le dessin', ({ s }) => /\{\$[^$}]*(?:y|f\(x\)|g\(x\))\s*=[^$]*\$\}/.test(s.replace(/^\s*%.*$/gm, '')));
  mal('le mot « étape »', ({ g, C }) => /étape/i.test([g.legend, g.alt, ...C.etape.map((e) => e.t)].join(' ')));
  // Des lettres, des nombres et des formules : les phrases expliquent, dessous.
  mal('un mot dans le dessin', ({ s }) => [...s.matchAll(/\)\s*\{((?:[^{};]|\{(?:[^{}]|\{[^{}]*\})*\})*)\}\s*;/g)].some((m) => /\p{L}{3,}/u.test(m[1].replace(/\$[^$]*\$/g, '').replace(/\\[a-z]+/g, ''))));
  // Chaque figure est dans le cadre de son résultat, ou dans une application : jamais seule entre deux paragraphes.
  const express = docs.find(({ f }) => nom(f).startsWith(path.join(c, 'revisions')));
  const seules = express.d.sections.flatMap((s) => s.blocs || s.blocks).filter((b) => !b.title && b.type !== 'application' && figures(b, 'cours').length);
  assert.deepEqual(seules.map((b) => b.rang), [], 'une figure hors de son cadre');
  // Les dessins de la version encore publiée au Studio : à retirer avec elle.
  const PUBLIEE = ['approche', 'trois', 'cotes', 'escalier', 'raccord', 'image', 'crochets', 'tvi', 'unique', 'dichotomie', 'signe', 'retour', 'reciproque', 'parite'];
  const servies = new Set([...siens.map(({ g }) => id(g)), ...PUBLIEE]);
  assert.deepEqual(fs.readdirSync(path.join(DATA, c, 'figures')).filter((x) => !servies.has(path.parse(x).name)), []);
});

// « recul » change d'échelle à chaque instant : une grille fixe y serait fausse. « developper » est un tableau de
// quatre cases, et « cocycliques » un cercle : ni l'un ni l'autre n'a d'axes.
for (const [titre, chapitre, nombre, sansAxes] of [['Dérivation', 'derivation-etude-fonctions', 17, ['recul']], ['Nombres complexes', 'complexes', 23, ['developper', 'cocycliques']]]) test(`${titre} : le même style classique que Continuité, sans mot ni équation dans le dessin`, () => {
  const c = '2eme-bac-sc-ex/' + chapitre;
  const lecon = docs.filter(({ f, d }) => nom(f).startsWith(c + path.sep) && d.format === 'express').flatMap(({ f, figs }) => figs.map(({ f: g }) => ({ g, s: code(f, g), C: commentaires(code(f, g)) }))).filter(({ g }) => g.recit);
  assert.equal(lecon.length, nombre, 'les animations de la leçon ont été trouvées');
  const mal = (raison, garde) => assert.deepEqual(lecon.filter(garde).map(({ g }) => g.ref), [], raison);
  mal('deux à cinq moments et un bilan', ({ C }) => !(C.etape.length >= 3 && C.etape.length <= 5 && C.etape.at(-1).bilan));
  mal('la figure dit sa largeur, et la fiche annonce la même', ({ g, C }) => !(C.largeur >= 400 && C.largeur <= 600 && C.largeur === g.width));
  mal('la bibliothèque classique', ({ s }) => !/\\usetikzlibrary\{classique\}/.test(s));
  mal('le repère classique', ({ g, s }) => !sansAxes.includes(g.ref) && !/\\repere\[classique/.test(s));
  mal('les proportions du dessin', ({ g, s }) => { const v = /%!\s*vue\s+(\S+):(\S+)\s+(\S+):(\S+)/.exec(s).slice(1).map(Number); return Math.abs(g.aspect - (v[1] - v[0]) / (v[3] - v[2])) > 0.002; });
  mal('une équation sur le dessin', ({ s }) => /\{\$[^$}]*(?:y|f\(x\)|g\(x\))\s*=[^$]*\$\}/.test(s.replace(/^\s*%.*$/gm, '')));
  mal('un mot dans le dessin', ({ s }) => [...s.matchAll(/\)\s*\{((?:[^{};]|\{(?:[^{}]|\{[^{}]*\})*\})*)\}\s*;/g)].some((m) => /\p{L}{3,}/u.test(m[1].replace(/\$[^$]*\$/g, '').replace(/\\[a-z]+/g, ''))));
  mal('le mot « étape »', ({ g, C }) => /étape/i.test([g.legend, g.alt, ...C.etape.map((e) => e.t)].join(' ')));
});
