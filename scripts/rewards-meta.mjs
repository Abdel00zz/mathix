#!/usr/bin/env node
/**
 * rewards-meta.mjs — métadonnées de récompense dérivées du contenu.
 *
 * Le moteur de points (json_engine::rewards) pondère chaque gain par la difficulté
 * et le barème. Pour ne pas charger tous les fichiers de contenu sur le tableau de
 * bord, ce script les résume une fois dans public/data/rewards-meta.json :
 *   - par chapitre : questions de quiz et exercices par difficulté (dont estimées) ;
 *   - par question : difficulté, pour pondérer exactement chaque bonne réponse ;
 *   - par épreuve (examens, olympiades) : barème, durée, exercices et leurs points.
 * Déterministe (aucune date) : l'audit le régénère en mémoire et compare.
 *
 * Usage : node scripts/rewards-meta.mjs [--check]
 */
import fs from 'node:fs';
import path from 'node:path';

const ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname), '..');
const PUB = path.join(ROOT, 'public');
const OUT = path.join(PUB, 'data', 'rewards-meta.json');
const CHECK = process.argv.includes('--check');
const LEVELS = ['facile', 'moyen', 'difficile'];

const readJson = (rel) => {
  try {
    return JSON.parse(fs.readFileSync(path.join(PUB, rel), 'utf8'));
  } catch {
    return null;
  }
};
const tally = () => ({ facile: 0, moyen: 0, difficile: 0, auto: 0, total: 0 });
const count = (t, item) => {
  const d = LEVELS.includes(item?.difficulty) ? item.difficulty : 'moyen';
  t[d] += 1;
  t.total += 1;
  if (item?.difficultyAuto) t.auto += 1;
  return d;
};
// Code court par question : f/m/d, majuscule = estimée (difficultyAuto).
const code = (item) => {
  const d = LEVELS.includes(item?.difficulty) ? item.difficulty : 'moyen';
  const c = d[0];
  return item?.difficultyAuto ? c.toUpperCase() : c;
};

export function buildRewardsMeta() {
  const classesDir = path.join(PUB, 'data', 'classes');
  const classes = {};
  for (const f of fs.readdirSync(classesDir).filter((n) => n.endsWith('.json')).sort()) {
    const cls = readJson(`data/classes/${f}`);
    if (!cls?.id || !Array.isArray(cls.chapters)) continue;
    const chapters = {};
    for (const ch of cls.chapters) {
      const man = readJson(ch.manifestPath || `data/${cls.id}/${ch.id}/manifest.json`) || {};
      const quiz = tally();
      const quizzes = {};
      for (const q of [...(ch.quizzes || []), ...(man.quizzes || [])]) {
        if (!q?.path || quizzes[q.path]) continue;
        const doc = readJson(q.path);
        const qs = Array.isArray(doc?.questions) ? doc.questions : [];
        quizzes[q.path] = qs.map((qq) => {
          count(quiz, qq);
          return code(qq);
        }).join('');
      }
      const exercises = tally();
      const exDiff = {};
      for (const e of man.exercises || []) {
        const doc = e?.path ? readJson(e.path) : null;
        if (!doc) continue;
        count(exercises, doc);
        exDiff[e.id || doc.id] = code(doc);
      }
      chapters[ch.id] = { quiz, exercises, quizzes, exDiff };
    }
    classes[cls.id] = { chapters };
  }

  // Épreuves : tout document doté d'un barème (examens nationaux, olympiades).
  const exams = {};
  const walk = (dir) => {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, ent.name);
      if (ent.isDirectory()) walk(p);
      else if (ent.name.endsWith('.json')) {
        let doc;
        try {
          doc = JSON.parse(fs.readFileSync(p, 'utf8'));
        } catch {
          continue;
        }
        if (!doc || typeof doc !== 'object' || doc.totalPoints == null || !Array.isArray(doc.exercises)) continue;
        const rel = path.relative(PUB, p).split(path.sep).join('/');
        exams[doc.id || rel] = {
          path: rel,
          classId: doc.classId || rel.split('/')[1],
          type: doc.type || '',
          points: Number(doc.totalPoints) || 0,
          duration: Number(doc.duration) || 0,
          exercises: doc.exercises.map((e) => ({
            id: e.id || '',
            points: Number(e.points) || 0,
            d: code(e),
          })),
        };
      }
    }
  };
  walk(path.join(PUB, 'data'));
  const sortedExams = Object.fromEntries(Object.entries(exams).sort(([a], [b]) => (a < b ? -1 : 1)));
  return { v: 1, classes, exams: sortedExams };
}

const isMain = process.argv[1] && path.resolve(process.argv[1]) === path.resolve(new URL(import.meta.url).pathname);
if (isMain) {
  const text = `${JSON.stringify(buildRewardsMeta())}\n`;
  const cur = fs.existsSync(OUT) ? fs.readFileSync(OUT, 'utf8') : '';
  if (CHECK) {
    if (cur !== text) {
      console.error('public/data/rewards-meta.json périmé : lancer node scripts/rewards-meta.mjs');
      process.exitCode = 1;
    } else console.log('rewards-meta à jour');
  } else {
    fs.writeFileSync(OUT, text, 'utf8');
    console.log(`rewards-meta écrit (${(text.length / 1024).toFixed(1)} Ko)`);
  }
}
