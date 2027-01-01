#!/usr/bin/env node
/* Remplit la référence de doc/guides/TIKZ.md à partir du catalogue du moteur (engines/tikz/catalogue.js).
   `--verifie` : ne change rien, et échoue si le guide n'est plus à jour. */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { CATALOGUE, SANS_EFFET } from '../engines/tikz/catalogue.js';
import { ESPACES, IGNOREES } from '../engines/tikz/src/lecture.js';

const GUIDE = path.resolve(import.meta.dirname, '../doc/guides/TIKZ.md');
const DEBUT = '<!-- reference:debut (npm run reference:tikz, ne pas modifier à la main) -->', FIN = '<!-- reference:fin -->';

const ancre = (t) => t.toLowerCase().replace(/[^\p{L}\p{N}\s-]/gu, '').replace(/\s/g, '-');
/** Une écriture entre apostrophes inverses, sûre dans un tableau Markdown. */
const code = (t) => { const s = t.replace(/\|/g, '\\|'); return s.includes('`') ? `\`\` ${s} \`\`` : `\`${s}\``; };
const combien = () => CATALOGUE.reduce((n, p) => n + p.L.reduce((k, l) => k + l[0].length, 0), 0);

export function reference() {
  const S = [`${combien()} écritures, rangées en ${CATALOGUE.length} parties.`, '', CATALOGUE.map((p) => `[${p.titre}](#${ancre(p.titre)})`).join(' · '), ''];
  for (const p of CATALOGUE) {
    S.push(`### ${p.titre}`, '');
    if (p.dit) S.push(p.dit, '');
    S.push('| Écriture | Effet |', '|---|---|');
    for (const [V, dit] of p.L) S.push(`| ${V.map(code).join('<br>')} | ${dit.replace(/\|/g, '\\|')} |`);
    S.push('');
  }
  const liste = (L) => [...L].sort().map(code).join(', ');
  S.push('### Accepté sans effet', '', 'Le moteur lit ces mots et passe : un document LaTeX se colle sans qu’on les retire.', '');
  for (const [dit, L] of Object.entries(SANS_EFFET)) S.push(`Options qui ${dit} : ${liste(L)}.`, '');
  S.push(`Commandes de mise en page : ${liste([...IGNOREES, ...ESPACES].filter((n) => !/^(?:advance|multiply|divide)$/.test(n)).map((n) => `\\${n}`))}.`, '');
  return S.join('\n');
}
/** Le guide, avec sa référence à jour. */
export function guideAJour(texte = fs.readFileSync(GUIDE, 'utf8')) {
  const a = texte.indexOf(DEBUT), b = texte.indexOf(FIN);
  if (a < 0 || b < a) throw new Error('doc/guides/TIKZ.md : les repères de la référence manquent.');
  return `${texte.slice(0, a + DEBUT.length)}\n${reference()}${texte.slice(b)}`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const avant = fs.readFileSync(GUIDE, 'utf8'), apres = guideAJour(avant);
  if (process.argv.includes('--verifie')) { if (avant !== apres) { console.error('✗ doc/guides/TIKZ.md : lancez npm run reference:tikz'); process.exit(1); } console.log('✓ doc/guides/TIKZ.md est à jour'); } else { if (avant !== apres) fs.writeFileSync(GUIDE, apres); console.log(`✓ doc/guides/TIKZ.md : ${combien()} écritures`); }
}
