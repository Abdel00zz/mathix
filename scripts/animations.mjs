#!/usr/bin/env node
/* Les animations de l'application : chacune n'est qu'un petit fichier, ses scènes, ses textes et ses questions.
   Le moteur et le lecteur sont communs (vendor/mathix-tikz/). La source d'une animation est dans public/lecons/<id>/ ; le chapitre
   qui la montre la cite dans son manifeste : "animations": [{ "id": "<id>", "path": "data/<classe>/<chapitre>/animations/<id>.json" }].

   Usage : node scripts/animations.mjs [--check] */
import fs from 'node:fs';
import path from 'node:path';
import { lisVideo, pourLaPage } from './video-page.mjs';
import { jalons } from './videos/progression.mjs';
import { RACINE } from './pages/assemble.mjs';

/** Les animations citées par les chapitres : [{ id, fichier }]. */
export function citees() {
  const data = path.join(RACINE, 'public/data'), lis = f => JSON.parse(fs.readFileSync(f, 'utf8'));
  return fs.readdirSync(path.join(data, 'classes')).filter(f => f.endsWith('.json')).flatMap(f => (lis(path.join(data, 'classes', f)).chapters ?? []).flatMap(ch => {
    const m = path.join(RACINE, 'public', ch.manifestPath ?? '');
    return ch.manifestPath && fs.existsSync(m) ? (lis(m).animations ?? []).map(a => ({ id: a.id, fichier: path.join('public', a.path) })) : [];
  }));
}

/** Le texte du fichier d'une animation. Ce que ses scènes partagent n'y est écrit qu'une fois ; une voix ou un son
    enregistrés n'y sont que nommés, par leur adresse : ils ne se chargent qu'au moment de se faire entendre. */
export async function compile(id) {
  const lue = await lisVideo(id), D = path.join(RACINE, 'public/lecons', id), adresse = f => `/public/lecons/${id}/${f}`, sons = Object.keys(lue.fichiers).map(n => [n, adresse(n)]), avis = lue.chapitres.flatMap(c => [...c.avis, ...c.debout.avis, ...c.etendu.avis].map(a => `${id}/${c.scene} : ${a.message ?? a}`));
  if (avis.length) throw new Error(avis.join('\n'));
  const source = JSON.parse(fs.readFileSync(path.join(D, 'video.json'), 'utf8')).chapitres, voix = k => source[k].narration && { ...source[k].narration, fichier: undefined, src: source[k].narration.fichier && adresse(source[k].narration.fichier) };
  const tete = lue.commun ? fs.readFileSync(path.join(D, lue.commun), 'utf8') : '', sans = s => s.slice(tete.length + 1);
  const { chapitres, experience, titre, sous, affiche, retenir, credits, mots, libelles, photos } = pourLaPage(lue), images = Object.keys(photos).map(n => [n, adresse(n)]);
  return `${JSON.stringify({
    id, titre, sous, duree: Math.round(chapitres.reduce((s, c) => s + c.duree, 0)), questionsCount: jalons(chapitres).flat().length,
    affiche, retenir, credits, mots, libelles, commun: tete, chapitres: chapitres.map((c, k) => ({ ...c, scene: sans(c.scene), narration: voix(k) })),
    experience: experience && { ...experience, scene: sans(experience.scene) }, fichiers: sons.length ? Object.fromEntries(sons) : undefined, photos: images.length ? Object.fromEntries(images) : undefined,
  })}\n`;
}

/** `ecrit: false` : dit seulement ce qui changerait. Rend les fichiers qui ne suivaient plus leur source. */
export async function compileAnimations({ ecrit = true } = {}) {
  const changes = [];
  for (const { id, fichier } of citees()) {
    const neuf = await compile(id), cible = path.join(RACINE, fichier);
    if (fs.existsSync(cible) && fs.readFileSync(cible, 'utf8') === neuf) continue;
    changes.push(fichier);
    if (ecrit) { fs.mkdirSync(path.dirname(cible), { recursive: true }); fs.writeFileSync(cible, neuf); }
  }
  return changes;
}

if (process.argv[1] === import.meta.filename) {
  const check = process.argv.includes('--check'), changes = await compileAnimations({ ecrit: !check });
  for (const c of changes) console.log(`${check ? '≠' : '✓'} ${c}`);
  if (!changes.length) console.log('✓ Les animations suivent leurs sources');
  if (check && changes.length) process.exitCode = 1;
}
