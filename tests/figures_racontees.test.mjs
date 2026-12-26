// Une figure de l'application se raconte, elle ne se règle pas : ni curseur, ni bouton, ni case, ni
// point à déplacer dans une fiche, un exercice, un quiz ou un problème. Dans le cours d'une fiche,
// toute figure est animée et expliquée étape par étape.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { commentaires } from '../assets/js/express/tikz-kit.js';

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
  const d = path.dirname(f), p = g.src ? path.join(PUBLIC, g.src) : path.join(path.basename(d) === 'problemes' ? d : path.dirname(d), 'figures', `${g.ref}.tikz`);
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

test('une figure à étapes est annoncée par « recit », et seulement elle', () => {
  const fautes = docs.flatMap(({ f, figs }) => figs.filter(({ f: g }) => g.kind !== 'media' && !!g.recit !== commentaires(code(f, g)).etape.length > 0).map(({ f: g }) => `${nom(f)} : ${g.ref || g.src}`));
  assert.deepEqual(fautes, []);
});

test('dans le cours d’une fiche, chaque figure est racontée et porte une question ou un titre', () => {
  const fautes = docs.filter(({ d }) => d.format === 'express')
    .flatMap(({ f, figs }) => figs.filter(({ f: g, dans }) => dans === 'cours' && !(g.recit && g.legend && g.alt && g.aspect)).map(({ f: g }) => `${nom(f)} : ${g.ref || g.src}`));
  assert.deepEqual(fautes, []);
});
