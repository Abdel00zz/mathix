#!/usr/bin/env node
/** Calcule les lignes « %! exact » et garde les réponses dans la figure (ligne « %= »), comme le fait l'atelier en
 *  enregistrant : l'élève ne charge pas le moteur de calcul.
 *    node scripts/exact.mjs figure.tikz…        fichiers TikZ
 *    node scripts/exact.mjs contenu.json…       toutes les figures d'une fiche, d'un exercice ou d'un quiz
 *    node scripts/exact.mjs --lit "integre(x^2, x, 0, 1)"   une question, sa réponse                                   */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import * as MT from '../engines/tikz/src/index.js';

const RACINE = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
MT.brancherCalcul(new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.join(RACINE, 'engines/calcul.wasm'))), {}).exports);

const [premier, ...suite] = process.argv.slice(2);
if (!premier) { console.error('usage : node scripts/exact.mjs figure.tikz… | contenu.json… | --lit "question"'); process.exit(2); }
if (premier === '--lit') {
  for (const r of MT.calcule(suite.join('\n'))) console.log(r.faute ? `✗ ${r.faute}` : `${r.exact ? '=' : '≈'} ${r.liste ? r.liste.map((x) => x.texte + (x.periode ? ` + k·${x.periode}` : '')).join(' ; ') || r.note : r.texte}${r.valeur === null || r.liste ? '' : `   (${r.valeur})`}`);
  process.exit(0);
}
let fautes = 0;
for (const f of [premier, ...suite]) {
  const brut = fs.readFileSync(f, 'utf8');
  let n = 0;
  const scelle = (code, ou) => {
    if (!/^\s*%!\s*exact\b|\\(?:exact|egal)\s*\{/m.test(code)) return code;
    try { const r = MT.scelle(code); if (r !== code) n++; return r; } catch (e) { fautes++; console.error(`✗ ${ou}${e.ligne ? `, ligne ${e.ligne}` : ''} : ${e.message}`); return code; }
  };
  const va = (v, ou) => (typeof v === 'string' ? scelle(v, ou) : Array.isArray(v) ? v.map((x, i) => va(x, `${ou}[${i}]`)) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, va(x, `${ou}.${k}`)])) : v);
  // Un contenu garde sa mise en page : seules les chaînes changées sont réécrites.
  if (f.endsWith('.json')) {
    const avant = JSON.parse(brut), apres = va(avant, path.basename(f));
    let sortie = brut;
    const remplace = (a, b) => { if (typeof a === 'string') { if (a !== b) sortie = sortie.split(JSON.stringify(a)).join(JSON.stringify(b)); } else if (a && typeof a === 'object') for (const k of Object.keys(a)) remplace(a[k], b[k]); };
    remplace(avant, apres);
    if (n) fs.writeFileSync(f, sortie);
  } else { const r = scelle(brut, path.basename(f)); if (r !== brut) fs.writeFileSync(f, r); }
  console.log(`${n ? '✓' : '·'} ${f} : ${n ? `${n} figure${n > 1 ? 's' : ''} calculée${n > 1 ? 's' : ''}` : 'rien à calculer'}`);
}
process.exit(fautes ? 1 : 0);
