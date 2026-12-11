import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');

let errors = 0;

function checkExists(relPath) {
  const full = path.join(ROOT, relPath);
  if (!fs.existsSync(full)) {
    console.error(`Missing required file: ${relPath}`);
    errors += 1;
  }
}

function checkJsSyntax(relPath) {
  const full = path.join(ROOT, relPath);
  if (!fs.existsSync(full)) return;
  try {
    execFileSync(process.execPath, ['--check', full], { stdio: 'pipe' });
  } catch (err) {
    console.error(`Syntax error in ${relPath}:\n${err.stderr?.toString() || err.message}`);
    errors += 1;
  }
}

// 1. Required core assets
for (const reqFile of [
  'index.html',
  'admin/index.html',
  'server/server.mjs',
  'engines/mathix_app.wasm',
  'engines/mathix_admin.wasm',
  'public/data/manifest.json',
  'node_modules/katex/dist/katex.min.js',
  'node_modules/katex/dist/katex.min.css',
]) {
  checkExists(reqFile);
}

// 2. Validate manifest JSON
try {
  const raw = fs.readFileSync(path.join(ROOT, 'public/data/manifest.json'), 'utf8');
  JSON.parse(raw);
} catch (err) {
  console.error(`Invalid JSON in public/data/manifest.json: ${err.message}`);
  errors += 1;
}

// 2b. `exerciseCount` des manifestes de classe = exercices du manifeste de chapitre.
// Ce nombre est le dénominateur de la progression (portfolio, liste des comptes).
const classesDir = path.join(ROOT, 'public/data/classes');
if (fs.existsSync(classesDir)) {
  for (const f of fs.readdirSync(classesDir).filter((n) => n.endsWith('.json'))) {
    let doc;
    try {
      doc = JSON.parse(fs.readFileSync(path.join(classesDir, f), 'utf8'));
    } catch (err) {
      console.error(`Invalid JSON in public/data/classes/${f}: ${err.message}`);
      errors += 1;
      continue;
    }
    for (const ch of Array.isArray(doc.chapters) ? doc.chapters : []) {
      const mp = path.join(ROOT, 'public', ch.manifestPath || `data/${doc.id}/${ch.id}/manifest.json`);
      if (!fs.existsSync(mp)) continue;
      let n = 0;
      try {
        const man = JSON.parse(fs.readFileSync(mp, 'utf8'));
        n = Array.isArray(man.exercises) ? man.exercises.length : 0;
      } catch {
        continue;
      }
      if (ch.exerciseCount !== n) {
        console.error(`exerciseCount ${doc.id}/${ch.id} = ${ch.exerciseCount ?? 'absent'}, attendu ${n}`);
        errors += 1;
      }
    }
  }
}

// 2c. Difficultés : un seul vocabulaire (facile/moyen/difficile), aucune absente.
// Le barème de récompense pondère chaque question et chaque exercice par sa difficulté.
{
  const r = spawnSync(process.execPath, [path.join(ROOT, 'scripts/normalize-difficulty.mjs'), '--check'], { encoding: 'utf8' });
  if (r.status !== 0) {
    console.error(`Difficultés non normalisées : ${(r.stdout || r.stderr).trim()} — lancer node scripts/normalize-difficulty.mjs`);
    errors += 1;
  }
}

// 2d. Récompenses : métadonnées à jour, barème cohérent.
{
  const r = spawnSync(process.execPath, [path.join(ROOT, 'scripts/rewards-meta.mjs'), '--check'], { encoding: 'utf8' });
  if (r.status !== 0) {
    console.error((r.stderr || r.stdout).trim());
    errors += 1;
  }
  try {
    const rw = JSON.parse(fs.readFileSync(path.join(ROOT, 'public/data/rewards.json'), 'utf8'));
    const lv = Array.isArray(rw.levels) ? rw.levels : [];
    const problems = [];
    if (!Number.isInteger(rw.rulesVersion)) problems.push('rulesVersion manquant');
    if (!lv.length || lv[0].at !== 0) problems.push('le premier palier doit commencer à 0');
    lv.forEach((l, i) => {
      if (i && !(l.at > lv[i - 1].at)) problems.push(`palier ${l.id} : seuil non croissant`);
      if (!l.fr || !l.ar || !l.note?.fr || !l.note?.ar) problems.push(`palier ${l.id} : libellé ou notice FR/AR manquant`);
    });
    const ids = new Set();
    for (const d of rw.distinctions || []) {
      if (ids.has(d.id)) problems.push(`distinction ${d.id} en double`);
      ids.add(d.id);
      if (!d.fr || !d.ar || !d.rule?.fr || !d.rule?.ar) problems.push(`distinction ${d.id} : texte FR/AR manquant`);
    }
    for (const p of problems) console.error(`rewards.json : ${p}`);
    errors += problems.length;
  } catch (err) {
    console.error(`rewards.json illisible : ${err.message}`);
    errors += 1;
  }
}

// 2e. Contenu : exercices (doc/guides/GUIDE_EXERCICES.md) et quiz (doc/guides/GUIDE_QUIZ.md).
// Seules les erreurs bloquantes (affichage cassé, contenu perdu) font échouer l'audit.
{
  const ex = spawnSync(process.execPath, [path.join(ROOT, 'scripts/check-exercises.mjs'), '--quiet'], { encoding: 'utf8' });
  if (ex.status !== 0) {
    console.error(`Exercices non conformes — node scripts/check-exercises.mjs :\n${ex.stdout.trim()}`);
    errors += 1;
  }
  const quizzes = [];
  const walk = (dir) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const f = path.join(dir, e.name);
      if (e.isDirectory()) walk(f);
      else if (e.name.endsWith('.json') && path.basename(dir) === 'quiz') quizzes.push(f);
    }
  };
  walk(path.join(ROOT, 'public/data'));
  const qz = spawnSync(process.execPath, [path.join(ROOT, 'scripts/check-quiz.mjs'), ...quizzes], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  if (qz.status !== 0) {
    const bad = qz.stdout.split('\n').filter((l, i, a) => l.includes('✗') || (a[i + 1] || '').includes('✗'));
    console.error(`Quiz non conformes — node scripts/check-quiz.mjs :\n${bad.join('\n')}`);
    errors += 1;
  }
}

// 3. Syntax check JS/MJS entrypoints and API handlers
const jsDirs = ['server', 'api', 'scripts', 'assets/js'];
for (const dir of jsDirs) {
  const fullDir = path.join(ROOT, dir);
  if (!fs.existsSync(fullDir)) continue;
  for (const ent of fs.readdirSync(fullDir, { withFileTypes: true })) {
    if (ent.isFile() && (ent.name.endsWith('.js') || ent.name.endsWith('.mjs'))) {
      checkJsSyntax(path.join(dir, ent.name));
    }
  }
}

if (errors > 0) {
  console.error(`Audit failed with ${errors} error(s).`);
  process.exit(1);
}

console.log('Audit passed.');
