#!/usr/bin/env node
/**
 * scripts/rasm.mjs — compile et vérifie des figures écrites en Rasm.
 *
 *   node scripts/rasm.mjs figure.rasm            le TikZ, sur la sortie
 *   node scripts/rasm.mjs figure.rasm --fiche    la figure à enregistrer (TikZ et programme)
 *   node scripts/rasm.mjs *.rasm --verifie       compile et dessine tout, sans rien écrire
 *   node scripts/rasm.mjs figure.rasm --json     le résultat et les avis, pour un outil ou un modèle d'IA
 *   node scripts/rasm.mjs --vocabulaire          fonctions, schémas et mots-clés, en JSON
 *   node scripts/rasm.mjs --grammaire            la grammaire GBNF
 *   node scripts/rasm.mjs --reference [--ecrire] la référence de doc/guides/RASM.md
 *
 * `-` lit l'entrée standard. Code de sortie 1 dès qu'une figure est fausse.
 */
import fs from 'node:fs';
import { compile, emballe, grammaire, reference, vocabulaire } from './lib/rasm.mjs';

const args = process.argv.slice(2), options = new Set(args.filter((a) => a.startsWith('--'))), fichiers = args.filter((a) => !a.startsWith('--'));
if (options.has('--vocabulaire')) { console.log(JSON.stringify(vocabulaire(), null, 1)); process.exit(0); }
if (options.has('--grammaire')) { console.log(grammaire()); process.exit(0); }
if (options.has('--reference')) {
  if (!options.has('--ecrire')) { console.log(reference()); process.exit(0); }
  const guide = new URL('../doc/guides/RASM.md', import.meta.url);
  fs.writeFileSync(guide, fs.readFileSync(guide, 'utf8').replace(/(<!-- reference:debut -->\n)[\s\S]*(<!-- reference:fin -->)/, (_, a, b) => `${a}\n${reference()}\n\n${b}`));
  process.exit(0);
}
if (!fichiers.length) { console.error('Usage : node scripts/rasm.mjs figure.rasm [--fiche | --verifie | --json]'); process.exit(2); }

const MT = await import('../vendor/mathix-tikz/mathix-tikz.js');
const { verifie } = await import('../assets/js/express/tikz-verif.js');
let fausses = 0;
for (const f of fichiers) {
  const programme = fs.readFileSync(f === '-' ? 0 : f, 'utf8'), r = compile(programme);
  if (r.juste) {
    const v = verifie(MT, r.tikz, { complet: true });
    for (const e of v.erreurs) r.avis.push({ code: 'R20', grave: true, ligne: 1, col: 1, fin: 2, texte: `Le moteur refuse la figure (${e.etat}) : ${e.message}`, aide: '' });
    r.juste = !v.erreurs.length;
  }
  fausses += !r.juste;
  if (options.has('--json')) { console.log(JSON.stringify({ fichier: f, ...r }, null, 1)); continue; }
  for (const a of r.avis) console.error(`${f}:${a.ligne}:${a.col} ${a.grave ? 'erreur' : 'conseil'} ${a.code} : ${a.texte}${a.aide ? ` ${a.aide}` : ''}`);
  if (options.has('--verifie')) console.log(`${r.juste ? '✓' : '✗'} ${f} : ${r.objets} objets, ${r.etapes} étapes, ${r.reglages} réglages`);
  else if (r.juste) console.log(options.has('--fiche') ? emballe(programme, r.tikz) : r.tikz);
}
process.exit(fausses ? 1 : 0);
