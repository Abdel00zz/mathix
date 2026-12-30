/* Une page autonome avec les activités d'une classe : un seul fichier, qui s'ouvre sans serveur et sans réseau.
     node scripts/activites-page.mjs [2eme-annee-college]   →   dist/activites-<classe>.html
   Les activités sont dans public/activites/<classe>/ (liste.json et des .tikz), la page et son habit dans scripts/activites/. */
import { assemble, texte } from './pages/assemble.mjs';

const classe = process.argv[2] || '2eme-annee-college', D = `public/activites/${classe}`, liste = JSON.parse(texte(`${D}/liste.json`));
for (const c of liste.chapitres) { c.code = texte(`${D}/${c.image}`); for (const a of c.activites) a.code = texte(`${D}/${a.src}`); }
const sortie = `activites-${classe}.html`;
const poids = await assemble({ titre: 'Activités de mathématiques, 2e année du collège', module: 'scripts/activites/page.mjs', options: { liste }, styles: ['scripts/activites/style.css'], sortie });
console.log(`dist/${sortie} : ${liste.chapitres.length} chapitres, ${liste.chapitres.reduce((s, c) => s + c.activites.length, 0)} activités, ${(poids / 1e6).toFixed(2)} Mo`);
