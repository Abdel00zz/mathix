#!/usr/bin/env node
/**
 * Les listes d'une classe (chapitres, manifestes, problèmes) reprises de ses fichiers.
 * Le calcul est en Rust (`json_engine::catalogue`) ; ici, seulement lire et écrire.
 *
 * Usage : node scripts/manifests.mjs [--check]
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { run } from '../api/_json-engine.js';

const lis = (f) => JSON.parse(fs.readFileSync(f, 'utf8'));

function fichiersDe(dir) {
  if (!fs.existsSync(dir)) return [];
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((d) => (d.isDirectory() ? fichiersDe(path.join(dir, d.name)) : [path.join(dir, d.name)]));
}

/** Le moteur rend des clés triées : on garde l'ordre du fichier, pour ne montrer que ce qui change. */
function ordre(ancien, neuf) {
  if (Array.isArray(neuf)) {
    const cle = (x) => x?.path ?? x?.id;
    return neuf.map((x, i) => ordre(Array.isArray(ancien) ? (cle(x) ? ancien.find((y) => cle(y) === cle(x)) : ancien[i]) : undefined, x));
  }
  if (!neuf || typeof neuf !== 'object') return neuf;
  const cles = [...Object.keys(ancien ?? {}).filter((k) => k in neuf), ...Object.keys(neuf).filter((k) => !(k in (ancien ?? {})))];
  return Object.fromEntries(cles.map((k) => [k, ordre(ancien?.[k], neuf[k])]));
}

/** `ecrit: false` : dit ce qui changerait. Renvoie { changes: [chemins], erreurs: [phrases] }. */
export function reprendreManifestes({ root = process.cwd(), ecrit = true } = {}) {
  const pub = path.join(root, 'public'), rel = (f) => path.relative(pub, f).replace(/\\/g, '/');
  const changes = [], erreurs = [];
  for (const f of fichiersDe(path.join(pub, 'data/classes')).filter((x) => x.endsWith('.json'))) {
    const classe = rel(f), classId = path.basename(f, '.json'), fichiers = fichiersDe(path.join(pub, 'data', classId));
    const docs = Object.fromEntries([f, ...fichiers.filter((x) => x.endsWith('.json') && !/\/(?:examen|olympiad)\//.test(x))].map((x) => [rel(x), lis(x)]));
    const r = run({ op: 'catalogue', classId, classe, docs, fichiers: fichiers.map(rel) });
    erreurs.push(...r.erreurs);
    for (const [p, neuf] of Object.entries(r.docs)) {
      changes.push(p);
      if (!ecrit) continue;
      const cible = path.join(pub, p), brut = fs.readFileSync(cible, 'utf8');
      const marge = /^[[{]\n( +)/.exec(brut)?.[1].length ?? 2;
      fs.writeFileSync(cible, JSON.stringify(ordre(docs[p], neuf), null, marge) + (brut.endsWith('\n') ? '\n' : ''));
    }
  }
  return { changes, erreurs };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const check = process.argv.includes('--check'), { changes, erreurs } = reprendreManifestes({ ecrit: !check });
  for (const e of erreurs) console.error(`✗ ${e}`);
  for (const c of changes) console.log(`${check ? '≠' : '✓'} ${c}`);
  if (!erreurs.length && !changes.length) console.log('✓ Les listes suivent les fichiers');
  if (erreurs.length || (check && changes.length)) process.exitCode = 1;
}
