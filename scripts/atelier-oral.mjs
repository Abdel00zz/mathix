// node scripts/atelier-oral.mjs — fichier autonome avec le vrai moteur Rust.
import fs from 'node:fs';
import path from 'node:path';
import { assemble, texte, RACINE } from './pages/assemble.mjs';
import { ouvreParole } from '../engines/tikz/src/manim/parole.js';

const dossier = 'public/lecons/atelier-oral';
const prof = await ouvreParole(fs.readFileSync(path.join(RACINE,'engines/manim_engine.wasm')));
const lexique = JSON.parse(texte('public/data/lexique-mathematique.json'));
const normalise = s => s.trim().toLowerCase().replace(/[.?!]+$/u,'');
const exemples = JSON.parse(texte(`${dossier}/exemples.json`)).map(({nom, tex, fichier, transcription}) => {
  const p = prof.analyse(tex);
  if (!p.complet || !p.explication) throw Error(`Lecture incomplète de ${tex}`);
  if (!fichier) return { nom, tex };
  // Une évolution du moteur ne doit pas faire entendre le mauvais texte.
  if (normalise(p.lecture + '. ' + p.explication) !== normalise(transcription)) {
    throw Error(`Transcription à vérifier pour ${nom} — ${p.lecture}. ${p.explication}`);
  }
  const data = fs.readFileSync(path.join(RACINE,dossier,'voix',fichier));
  return { nom, tex, audio: 'data:audio/mp4;base64,' + data.toString('base64') };
});
const taille = await assemble({
  titre: 'Les maths à voix haute · TikZ-Dyna',
  module: 'scripts/videos/atelier-oral.mjs',
  options: { exemples, lexique },
  coeurs: { manim: 'manim_engine' },
  styles: ['scripts/videos/atelier-oral.css'],
  sortie: 'atelier-oral.html'
});
console.log(`dist/atelier-oral.html · ${lexique.length} termes, ${exemples.length} exemples, ${exemples.filter(x=>x.audio).length} pistes · ${(taille/1e6).toFixed(2)} Mo`);
