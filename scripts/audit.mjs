#!/usr/bin/env node
// scripts/audit.mjs — Audit qualité du catalogue pédagogique, des références SW et des packs hors ligne.
import fs from 'node:fs';
import path from 'node:path';

const ROOT = process.cwd();
const DATA_DIR = path.join(ROOT, 'public', 'data');

const GENERIC_PATTERNS = [
  /exercice de base sur le chapitre/i,
  /ce quiz porte principalement/i,
  /lorem ipsum/i,
  /\bTODO\b/,
];

function walkJson(dir, out = []) {
  if (!fs.existsSync(dir)) return out;
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) walkJson(full, out);
    else if (ent.isFile() && ent.name.endsWith('.json')) out.push(full);
  }
  return out;
}

function toDisk(raw) {
  const clean = String(raw || '').trim().replace(/\\/g, '/').split('?')[0].replace(/^\.?\//, '');
  if (!clean) return '';
  if (clean.startsWith('public/')) return path.join(ROOT, clean);
  if (clean.startsWith('data/')) return path.join(ROOT, 'public', clean);
  return path.join(ROOT, 'public', 'data', clean);
}

function checkRef(errors, context, rawPath) {
  if (!rawPath || typeof rawPath !== 'string') return;
  const disk = toDisk(rawPath);
  if (!disk || !fs.existsSync(disk)) {
    errors.push(`Référence introuvable [${context}]: ${rawPath}`);
  }
}

function extractShellUrls() {
  const swPath = path.join(ROOT, 'sw.js');
  if (!fs.existsSync(swPath)) return [];
  const src = fs.readFileSync(swPath, 'utf8');
  const m = src.match(/const\s+SHELL_URLS\s*=\s*\[([\s\S]*?)\];/);
  if (!m) return [];
  return [...m[1].matchAll(/['"]([^'"]+)['"]/g)].map((x) => x[1]);
}

function main() {
  const errors = [];
  const warnings = [];
  const stats = {
    jsonFiles: 0,
    classes: 0,
    chapters: 0,
    chaptersWithoutSheet: 0,
    chaptersWithoutExercises: 0,
    quizQuestions: 0,
    questionsMissingNotion: 0,
    genericMatches: 0,
  };

  // 1. Validation syntaxique de tous les JSON de public/data/
  const allJson = walkJson(DATA_DIR);
  stats.jsonFiles = allJson.length;
  for (const file of allJson) {
    const rel = path.relative(ROOT, file).replace(/\\/g, '/');
    let raw = '';
    try {
      raw = fs.readFileSync(file, 'utf8');
      const parsed = JSON.parse(raw);

      // Détection des textes génériques (avertissement éditorial)
      for (const re of GENERIC_PATTERNS) {
        if (re.test(raw)) {
          stats.genericMatches += 1;
          warnings.push(`Formulation générique [${rel}]: ${re}`);
          break;
        }
      }

      // Comptage des questions de quiz sans champ `notion`
      if (rel.includes('/quiz/') && Array.isArray(parsed?.questions)) {
        for (const q of parsed.questions) {
          stats.quizQuestions += 1;
          if (!q || typeof q.notion !== 'string' || !q.notion.trim()) {
            stats.questionsMissingNotion += 1;
          }
        }
      }
    } catch (err) {
      errors.push(`JSON invalide [${rel}]: ${err?.message || err}`);
    }
  }

  // 2. Intégrité du manifeste & des classes
  const manifestPath = path.join(DATA_DIR, 'manifest.json');
  if (!fs.existsSync(manifestPath)) {
    errors.push('public/data/manifest.json manquant');
  } else {
    const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
    const classes = Array.isArray(manifest.classes) ? manifest.classes : [];
    stats.classes = classes.length;
    for (const c of classes) {
      const clsDisk = toDisk(c.path);
      if (!fs.existsSync(clsDisk)) {
        errors.push(`Classe manquante [${c.id}]: ${c.path}`);
        continue;
      }
      const cls = JSON.parse(fs.readFileSync(clsDisk, 'utf8'));
      const chapters = Array.isArray(cls.chapters) ? cls.chapters : [];
      for (const ch of chapters) {
        stats.chapters += 1;
        const ctx = `${c.id}/${ch.id || ch.slug}`;
        const hasSheet = Array.isArray(ch.revisions) && ch.revisions.length > 0;
        if (!hasSheet) {
          stats.chaptersWithoutSheet += 1;
          warnings.push(`Chapitre sans fiche de révision [${ctx}]`);
        }
        const exCount = Number(ch.exerciseCount || 0) || (Array.isArray(ch.exercises) ? ch.exercises.length : 0);
        if (!ch.hasExercises && exCount === 0) {
          stats.chaptersWithoutExercises += 1;
          warnings.push(`Chapitre sans exercices [${ctx}]`);
        }
        for (const arrKey of ['revisions', 'quizzes', 'exercises', 'lessons', 'fiches', 'problemes']) {
          if (Array.isArray(ch[arrKey])) {
            for (const item of ch[arrKey]) checkRef(errors, `${ctx}.${arrKey}`, item?.path || item?.url || item?.file);
          }
        }
        if (ch.manifestPath) checkRef(errors, `${ctx}.manifest`, ch.manifestPath);
      }
    }
  }

  // 3. Intégrité du pack hors ligne généré
  const packsPath = path.join(DATA_DIR, 'offline-packs.json');
  if (!fs.existsSync(packsPath)) {
    errors.push('public/data/offline-packs.json manquant (exécuter node scripts/offline-packs.mjs)');
  } else {
    const packs = JSON.parse(fs.readFileSync(packsPath, 'utf8'));
    for (const f of packs.commonFiles || []) {
      const disk = path.join(ROOT, String(f.url || '').replace(/^\//, ''));
      if (!fs.existsSync(disk)) errors.push(`Fichier commun offline-packs introuvable: ${f.url}`);
    }
    for (const [cid, pack] of Object.entries(packs.classes || {})) {
      for (const url of pack.requiredFiles || []) {
        const disk = path.join(ROOT, String(url || '').replace(/^\//, ''));
        if (!fs.existsSync(disk)) errors.push(`Fichier requis offline-packs introuvable [${cid}]: ${url}`);
      }
    }
  }

  // 4. Intégrité des ressources du shell SW (incluant les alias /vendor/ de server/server.mjs)
  const vendorAliases = [
    ['/vendor/katex/', path.join(ROOT, 'node_modules', 'katex', 'dist')],
    ['/vendor/jsxgraph/', path.join(ROOT, 'node_modules', 'jsxgraph', 'distrib')],
  ];
  const shellUrls = extractShellUrls();
  for (const rawUrl of shellUrls) {
    if (rawUrl === '/') continue;
    const cleanUrl = rawUrl.split('?')[0];
    let disk = path.join(ROOT, cleanUrl.replace(/^\//, ''));
    for (const [prefix, targetDir] of vendorAliases) {
      if (cleanUrl.startsWith(prefix)) {
        disk = path.join(targetDir, cleanUrl.slice(prefix.length));
        break;
      }
    }
    if (!fs.existsSync(disk)) errors.push(`Ressource SHELL_URLS manquante dans sw.js : ${rawUrl}`);
  }

  console.log(
    `[audit] ${stats.jsonFiles} JSON · ${stats.classes} classes · ${stats.chapters} chapitres · `
    + `${stats.quizQuestions} questions (${stats.questionsMissingNotion} sans notion) · `
    + `${stats.chaptersWithoutSheet} ch. sans fiche · ${stats.chaptersWithoutExercises} ch. sans exercices · `
    + `${stats.genericMatches} texte(s) générique(s)`,
  );

  if (warnings.length) {
    console.warn(`[audit] ${warnings.length} avertissement(s) éditorial/qualité :`);
    for (const w of warnings.slice(0, 15)) console.warn(`  ⚠ ${w}`);
    if (warnings.length > 15) console.warn(`  … et ${warnings.length - 15} autre(s).`);
  }

  if (errors.length) {
    console.error(`[audit] ÉCHEC : ${errors.length} erreur(s) bloquante(s) :`);
    for (const e of errors.slice(0, 30)) console.error(`  ✗ ${e}`);
    if (errors.length > 30) console.error(`  … et ${errors.length - 30} autre(s).`);
    process.exit(1);
  }

  console.log('[audit] OK — aucune erreur bloquante.');
}

main();
