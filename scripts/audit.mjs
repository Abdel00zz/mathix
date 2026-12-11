import { execFileSync } from 'node:child_process';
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
