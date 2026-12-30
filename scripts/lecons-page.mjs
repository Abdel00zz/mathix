/* Les leçons interactives, chacune dans un seul fichier qui s'ouvre sans serveur et sans réseau.
     node scripts/lecons-page.mjs [cercle fractales]   →   dist/lecon-<id>.html
   Le contenu est dans public/lecons/<id>/ (lecon.json et un texte par chapitre) ; son format, dans scripts/lecons/lis.mjs. */
import fs from 'node:fs';
import path from 'node:path';
import { assemble, texte, RACINE } from './pages/assemble.mjs';
import { chapitre, mots } from './lecons/lis.mjs';

export function lisLecon(id) {
  const D = `public/lecons/${id}`, L = JSON.parse(texte(`${D}/lecon.json`));
  // Un mot se lit en un tiers de seconde ; une figure ou un trou demande une demi-minute.
  const chapitres = L.chapitres.map(c => { const C = chapitre(texte(`${D}/${c.src}`), `${id}/${c.src}`), n = C.morceaux.reduce((s, m) => s + m.trous + m.L.filter(b => b.t === 'figure').length, 0); return { id: c.id, ...C, duree: Math.max(3, Math.round(mots(C) / 180 + n / 2)) }; });
  return { ...L, id, art: texte(`${D}/${L.art}`), chapitres };
}
if (process.argv[1] === import.meta.filename) {
  const L = process.argv.slice(2).length ? process.argv.slice(2) : fs.readdirSync(path.join(RACINE, 'public/lecons')).filter(d => fs.existsSync(path.join(RACINE, 'public/lecons', d, 'lecon.json')));
  await Promise.all(L.map(async id => {
    const lecon = lisLecon(id), sortie = `lecon-${id}.html`, F = lecon.chapitres.flatMap(c => c.morceaux).flatMap(m => m.L).filter(b => b.t === 'figure').length;
    const poids = await assemble({ titre: `${lecon.titre}, leçon interactive`, module: 'scripts/lecons/page.mjs', options: { lecon }, styles: ['scripts/lecons/style.css'], sortie });
    console.log(`dist/${sortie} : ${lecon.chapitres.length} chapitres, ${lecon.chapitres.reduce((s, c) => s + c.morceaux.length, 0)} morceaux, ${F} figures, ${(poids / 1e6).toFixed(2)} Mo`);
  }));
}
