/**
 * scripts/offline-packs.mjs — Génère `public/data/offline-packs.json`, l'index des
 * « packs hors ligne » que le Service Worker télécharge à la demande (une classe = un pack).
 *
 * Un pack contient tout le corpus d'une classe (manifeste de classe, chapitres, fiches,
 * quiz, exercices, examens, figures) ; `common` regroupe ce que toutes les classes partagent.
 * Chaque pack porte une `version` (empreinte du contenu) : le SW re-télécharge
 * automatiquement un pack dont la version a changé après un déploiement.
 *
 * Utilisable seul : `node scripts/offline-packs.mjs`
 */
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import url from 'node:url';

const ROOT = path.resolve(path.dirname(url.fileURLToPath(import.meta.url)), '..');
const DATA = path.join(ROOT, 'public', 'data');
const OUT = path.join(DATA, 'offline-packs.json');
// .js : modules des figures JSXGraph (data/<classe>/<chapitre>/figures/), seul code sous public/data
const ASSET_RE = /\.(json|js|svg|png|jpe?g|webp|gif)$/i;

// Ressources partagées mises en cache avec n'importe quel pack de classe.
const COMMON_DIRS = ['public/images/revision'];
const COMMON_FILES = ['public/data/manifest.json', 'public/data/consignes.json'];
// Corpus partagé rattaché à certaines classes seulement.
const EXTRA_DIRS = {
  '2eme-bac-sc-math': ['public/data/concours'],
  '2eme-bac-sc-ex': ['public/data/concours'],
};

function walk(dirAbs) {
  if (!fs.existsSync(dirAbs)) return [];
  const out = [];
  for (const entry of fs.readdirSync(dirAbs, { withFileTypes: true })) {
    const full = path.join(dirAbs, entry.name);
    if (entry.isDirectory()) out.push(...walk(full));
    else if (ASSET_RE.test(entry.name)) out.push(full);
  }
  return out;
}

const rel = (abs) => path.relative(ROOT, abs).split(path.sep).join('/');

function describe(files) {
  const sorted = [...new Set(files)].filter((f) => fs.existsSync(path.join(ROOT, f))).sort();
  const h = crypto.createHash('sha256');
  let bytes = 0;
  for (const f of sorted) {
    const buf = fs.readFileSync(path.join(ROOT, f));
    bytes += buf.length;
    h.update(f).update('\0').update(buf);
  }
  return { version: h.digest('hex').slice(0, 12), bytes, files: sorted };
}

export function buildOfflinePacks() {
  const manifest = JSON.parse(fs.readFileSync(path.join(DATA, 'manifest.json'), 'utf8'));
  const common = describe([
    ...COMMON_FILES,
    ...COMMON_DIRS.flatMap((d) => walk(path.join(ROOT, d)).map(rel)),
  ]);
  const classes = {};
  for (const c of manifest.classes || []) {
    const cid = c.id;
    const files = [
      c.path ? `public/${c.path.replace(/^\/?(public\/)?/, '')}` : `public/data/classes/${cid}.json`,
      `public/data/orientation/${cid}.json`,
      ...walk(path.join(DATA, cid)).map(rel),
      ...(EXTRA_DIRS[cid] || []).flatMap((d) => walk(path.join(ROOT, d)).map(rel)),
    ];
    classes[cid] = { title: c.title || cid, ...describe(files) };
  }
  const index = { generatedAt: new Date().toISOString().slice(0, 10), common, classes };
  fs.writeFileSync(OUT, `${JSON.stringify(index)}\n`, 'utf8');
  return index;
}

if (process.argv[1] && path.resolve(process.argv[1]) === url.fileURLToPath(import.meta.url)) {
  const idx = buildOfflinePacks();
  for (const [cid, p] of Object.entries(idx.classes)) {
    console.log(`  ✓ pack ${cid} : ${p.files.length} fichiers · ${(p.bytes / 1024 / 1024).toFixed(2)} Mo`);
  }
}
