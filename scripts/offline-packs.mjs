#!/usr/bin/env node
// scripts/offline-packs.mjs — Génère public/data/offline-packs.json (source de vérité unique
// pour le téléchargement hors ligne par classe dans sw.js et assets/js/offline.js).
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

function toPublicUrl(raw) {
  if (typeof raw !== 'string') return '';
  const clean = raw.trim().replace(/\\/g, '/').replace(/^\.?\//, '');
  if (!clean) return '';
  if (clean.startsWith('public/')) return `/${clean}`;
  if (clean.startsWith('data/')) return `/public/${clean}`;
  return `/public/data/${clean}`;
}

function urlToDiskPath(root, url) {
  return path.join(root, url.replace(/^\//, '').split('?')[0]);
}

function readJsonSafe(diskPath) {
  try {
    const raw = fs.readFileSync(diskPath, 'utf8');
    return { ok: true, data: JSON.parse(raw), bytes: Buffer.byteLength(raw, 'utf8'), raw };
  } catch (err) {
    return { ok: false, error: err?.message || 'read-error', data: null, bytes: 0, raw: '' };
  }
}

function sha256Short(bufOrStr, len = 12) {
  return crypto.createHash('sha256').update(bufOrStr).digest('hex').slice(0, len);
}

function collectEntries(list, targetSet) {
  if (!Array.isArray(list)) return;
  for (const item of list) {
    if (!item || typeof item !== 'object') continue;
    const raw = item.path || item.url || item.file;
    if (typeof raw === 'string' && /\.json(\?.*)?$/i.test(raw)) {
      const u = toPublicUrl(raw);
      if (u) targetSet.add(u);
    }
  }
}

export function buildOfflinePacks(options = {}) {
  const opts = typeof options === 'string' ? { root: options } : (options || {});
  const root = opts.root ? path.resolve(opts.root) : process.cwd();
  const publicDir = path.join(root, 'public');
  const dataDir = path.join(publicDir, 'data');
  const outFile = opts.outFile ? path.resolve(root, opts.outFile) : path.join(dataDir, 'offline-packs.json');
  const quiet = Boolean(opts.quiet || opts.silent);

  const manifestDisk = path.join(dataDir, 'manifest.json');
  const manifestRes = readJsonSafe(manifestDisk);
  if (!manifestRes.ok || !manifestRes.data) {
    throw new Error(`[offline-packs] Impossible de lire public/data/manifest.json : ${manifestRes.error}`);
  }

  const fileMetaCache = new Map();
  const inspectFile = (url) => {
    const cleanUrl = url.split('?')[0];
    if (fileMetaCache.has(cleanUrl)) return fileMetaCache.get(cleanUrl);
    const disk = urlToDiskPath(root, cleanUrl);
    if (!fs.existsSync(disk) || !fs.statSync(disk).isFile()) {
      fileMetaCache.set(cleanUrl, null);
      return null;
    }
    const buf = fs.readFileSync(disk);
    const meta = { url: cleanUrl, bytes: buf.byteLength, hash: sha256Short(buf, 10) };
    fileMetaCache.set(cleanUrl, meta);
    return meta;
  };

  const commonCandidates = ['/public/data/manifest.json', '/public/data/consignes.json'];
  // Le moteur de figures voyage avec les leçons : sans lui, une figure jamais vue resterait vide hors ligne.
  const moteurFigures = ['mathix-tikz.js', 'mathix-tikz.css', 'figure_engine.wasm', 'scene_mixte.wasm']
    .map(nom => `/vendor/mathix-tikz/${nom}`);
  const commonFiles = [];
  for (const u of commonCandidates) {
    const meta = inspectFile(u);
    if (!meta) throw new Error('Fichier commun obligatoire absent : ' + u);
    commonFiles.push(meta);
  }
  for (const u of moteurFigures) {
    const meta = inspectFile(u);
    if (meta) commonFiles.push(meta);
  }

  // Le moteur des scènes Manim (1,3 Mo) ne part qu'avec les classes dont une fiche, un exercice ou une animation en joue une.
  const moteurScenes = ['manim.js', 'manim_engine.wasm'].map(nom => `/vendor/mathix-tikz/${nom}`);
  // Le lecteur commun des animations, avec les classes qui en ont une. Une voix enregistrée reste en ligne, gardée après la première écoute.
  const lecteurAnimations = [...moteurScenes, ...['animation.js', 'animation.css', 'jakarta.woff2', 'arabe.woff2'].map(nom => `/vendor/mathix-tikz/${nom}`)];
  const joueUneScene = (url) => url.endsWith('.json') && /"kind"\s*:\s*"manim"|"src"\s*:\s*"[^"]+\.py"/.test(fs.readFileSync(urlToDiskPath(root, url), 'utf8'));

  const classes = {};
  const missingRefs = [];
  const manifestClasses = Array.isArray(manifestRes.data.classes) ? manifestRes.data.classes : [];

  for (const entry of manifestClasses) {
    const classId = String(entry?.id || '').trim();
    if (!classId) continue;

    const requiredSet = new Set();
    const optionalSet = new Set();
    const clsUrl = toPublicUrl(entry.path || `data/classes/${classId}.json`);
    const clsDisk = urlToDiskPath(root, clsUrl);
    const clsRes = readJsonSafe(clsDisk);
    if (!clsRes.ok || !clsRes.data) {
      missingRefs.push({ classId, url: clsUrl, reason: clsRes.error });
      continue;
    }
    requiredSet.add(clsUrl);

    const chapters = Array.isArray(clsRes.data.chapters) ? clsRes.data.chapters : [];
    const chapterManifests = new Set();
    for (const ch of chapters) {
      const slug = ch?.slug || ch?.id;
      const mUrl = toPublicUrl(ch?.manifestPath || ch?.manifest || (slug ? `data/${classId}/${slug}/manifest.json` : ''));
      if (mUrl) chapterManifests.add(mUrl);
      collectEntries(ch?.revisions, requiredSet);
      collectEntries(ch?.lessons, requiredSet);
      collectEntries(ch?.fiches, requiredSet);
      collectEntries(ch?.exercises, requiredSet);
      collectEntries(ch?.quizzes, requiredSet);
      collectEntries(ch?.problemes, requiredSet);
    }

    for (const mUrl of chapterManifests) {
      const mDisk = urlToDiskPath(root, mUrl);
      if (!fs.existsSync(mDisk)) {
        if (chapters.some(ch => toPublicUrl(ch.manifestPath || ch.manifest) === mUrl)) {
          missingRefs.push({ classId, url: mUrl, reason: 'manifest' });
        } else optionalSet.add(mUrl);
        continue;
      }
      requiredSet.add(mUrl);
      const mRes = readJsonSafe(mDisk);
      if (mRes.ok && mRes.data) {
        collectEntries(mRes.data.revisions, requiredSet);
        collectEntries(mRes.data.lessons, requiredSet);
        collectEntries(mRes.data.fiches, requiredSet);
        collectEntries(mRes.data.exercises, requiredSet);
        collectEntries(mRes.data.quizzes, requiredSet);
        collectEntries(mRes.data.problemes, requiredSet);
      }
    }

    // Index d'examens / cadre / problèmes propres à la classe
    const classIndices = [
      `/public/data/${classId}/examen/cadre_referentiel.json`,
      `/public/data/${classId}/examen/index.json`,
      `/public/data/${classId}/problemes/index.json`,
    ];
    for (const idxUrl of classIndices) {
      const idxDisk = urlToDiskPath(root, idxUrl);
      if (!fs.existsSync(idxDisk)) {
        optionalSet.add(idxUrl);
        continue;
      }
      requiredSet.add(idxUrl);
      const idxRes = readJsonSafe(idxDisk);
      if (idxRes.ok && idxRes.data) {
        collectEntries(idxRes.data.examens, requiredSet);
        collectEntries(idxRes.data.problemes, requiredSet);
        collectEntries(idxRes.data.entries, requiredSet);
      }
    }

    // Ajoute tout JSON et toute figure des sous-dossiers de la classe (examens, exercices, etc.)
    // pour garantir l'ouverture hors ligne complète sans dépendre d'un crawl runtime.
    const classDir = path.join(dataDir, classId);
    if (fs.existsSync(classDir)) {
      const walk = (dir) => {
        for (const d of fs.readdirSync(dir, { withFileTypes: true })) {
          const full = path.join(dir, d.name);
          if (d.isDirectory()) walk(full);
          else if (d.isFile() && /\.(?:json|tikz|py)$/.test(d.name)) {
            const rel = path.relative(root, full).replace(/\\/g, '/');
            requiredSet.add(`/${rel}`);
          }
        }
      };
      walk(classDir);
    }

    if ([...requiredSet].some((u) => inspectFile(u) && joueUneScene(u))) for (const u of moteurScenes) requiredSet.add(u);
    const animations = [...requiredSet].filter((u) => /\/animations\/[^/]+\.json$/.test(u));
    if (animations.length) for (const u of lecteurAnimations) requiredSet.add(u);
    // Les photos d'une leçon font partie de ses scènes : sans elles, le chapitre ne s'ouvre pas hors ligne.
    for (const a of animations) for (const u of Object.values(readJsonSafe(urlToDiskPath(root, a)).data?.photos ?? {})) requiredSet.add(u);

    const requiredFiles = [];
    let totalBytes = 0;
    const sortedUrls = [...requiredSet].sort();
    for (const u of sortedUrls) {
      const meta = inspectFile(u);
      if (!meta) {
        missingRefs.push({ classId, url: u, reason: 'missing-on-disk' });
        continue;
      }
      requiredFiles.push(meta);
      totalBytes += meta.bytes;
    }

    // Ajoute les fichiers communs dans le calcul de version (déterministe)
    const digestSource = [...commonFiles, ...requiredFiles]
      .map((f) => `${f.url}:${f.hash}:${f.bytes}`)
      .join('\n');
    const version = sha256Short(digestSource, 12);

    classes[classId] = {
      id: classId,
      title: String(clsRes.data.title || entry.title || classId),
      version,
      fileCount: requiredFiles.length + commonFiles.length,
      totalBytes: totalBytes + commonFiles.reduce((acc, f) => acc + f.bytes, 0),
      requiredFiles: requiredFiles.map((f) => f.url),
      optionalFiles: [...optionalSet].sort(),
    };
  }

  // Inclut les métadonnées globales optionnelles que le client peut tenter de charger
  const globalOptional = [
    '/public/data/concours/schools.json',
    '/public/data/orientation/index.json',
  ];

  const payload = {
    schemaVersion: 1,
    generatedBy: 'scripts/offline-packs.mjs',
    commonFiles: commonFiles.map((f) => ({ url: f.url, bytes: f.bytes, hash: f.hash })),
    optionalFiles: globalOptional,
    classes,
  };

  // Version globale stable (sans horodatage volatil)
  payload.version = sha256Short(
    Object.values(classes).map((c) => `${c.id}:${c.version}`).sort().join('|'),
    12,
  );

  if (!manifestClasses.length || Object.keys(classes).length !== manifestClasses.length || missingRefs.length) {
    throw new Error('[offline-packs] Packs obligatoires incomplets : ' + missingRefs.map(m => m.url).join(', '));
  }
  fs.writeFileSync(outFile, `${JSON.stringify(payload, null, 2)}\n`, 'utf8');
  // L'empreinte de chaque fichier, une petite liste par classe : le service worker (sw.js) ne
  // redemande que ce qui a changé.
  const listes = { commun: {} };
  for (const f of [...fileMetaCache.values()].filter(Boolean).sort((a, b) => (a.url < b.url ? -1 : 1))) {
    const classe = /^\/public\/data\/([^/]+)\//.exec(f.url)?.[1];
    (listes[classe in classes ? classe : 'commun'] ??= {})[f.url] = f.hash;
  }
  const dir = path.join(path.dirname(outFile), 'empreintes');
  fs.mkdirSync(dir, { recursive: true });
  for (const [n, l] of Object.entries(listes)) fs.writeFileSync(path.join(dir, `${n}.json`), `${JSON.stringify(l)}
`, 'utf8');

  if (!quiet) {
    const summary = Object.values(classes)
      .map((c) => `${c.id}: ${c.fileCount} fichiers (${(c.totalBytes / 1048576).toFixed(2)} Mo, v=${c.version})`)
      .join('\n  ');
    console.log(`[offline-packs] Écrit ${path.relative(root, outFile)} (v=${payload.version})\n  ${summary}`);

  }

  return {
    payload,
    outFile,
    missingRefs,
    version: payload.version,
    classes: payload.classes,
  };
}

export default buildOfflinePacks;

const isDirectRun = Boolean(process.argv[1]) && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isDirectRun) {
  try {
    buildOfflinePacks();
  } catch (err) {
    console.error(err?.message || err);
    process.exit(1);
  }
}
