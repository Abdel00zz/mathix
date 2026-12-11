#!/usr/bin/env node
/**
 * normalize-difficulty.mjs — un seul vocabulaire de difficulté dans le contenu.
 *
 * 1. Libellés : easy/medium/hard (et variantes) → facile/moyen/difficile.
 * 2. Questions de quiz sans difficulté : estimation reproductible, calibrée sur les
 *    712 questions déjà étiquetées par l'auteur (56 % exact, 95 % à un niveau près,
 *    contre 37 % pour « toujours le plus fréquent »). Marquée `difficultyAuto: true`
 *    pour que le professeur la revoie dans le Studio et que le barème de récompense
 *    la rapproche de « moyen » (rewards.json, estimatedBlend).
 * 3. Exercices sans difficulté : « moyen » (même défaut que le Studio), marqué
 *    `difficultyAuto: true` — aucun estimateur fiable sur ce corpus (38 % exact).
 *
 * Idempotent : une valeur déjà présente et canonique n'est jamais réécrite.
 * Usage : node scripts/normalize-difficulty.mjs [--check]
 */
import fs from 'node:fs';
import path from 'node:path';

const ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname), '..');
const DATA = path.join(ROOT, 'public', 'data');
const CHECK = process.argv.includes('--check');

const CANON = {
  facile: 'facile', easy: 'facile', simple: 'facile', '1': 'facile',
  moyen: 'moyen', moyenne: 'moyen', medium: 'moyen', intermediaire: 'moyen', '2': 'moyen',
  difficile: 'difficile', hard: 'difficile', avance: 'difficile', '3': 'difficile',
};
const fold = (s) => String(s ?? '').normalize('NFD').replace(/[̀-ͯ]/g, '').trim().toLowerCase();
export const canonDifficulty = (v) => CANON[fold(v)] || null;

const TYPE_W = { boolean: 0, 'true-false': 0, mcq: 0.6, order: 1, ordering: 1, error: 1.4, 'error-spotting': 1.4 };
const TH_EASY = 0.6;
const TH_HARD = 1.75;

/** Score de difficulté estimée d'une question (voir l'en-tête). */
export function quizScore(q, i, n) {
  const opts = (q.options || q.items || []).map((o) => (o && typeof o === 'object' ? o.text || '' : String(o))).join(' ');
  const all = `${q.question || ''} ${opts}`;
  const formulas = (all.match(/\$[^$]+\$/g) || []).length;
  const cat = fold(q.category);
  let s = TYPE_W[q.type] ?? 0.6;
  if (cat.startsWith('defin')) s -= 0.6;
  else if (cat && !cat.startsWith('propri')) s += 0.3;
  s += Math.min(formulas, 8) * 0.12;
  s += (Math.min(all.length, 600) / 600) * 0.6;
  s += (i / Math.max(1, n - 1)) * 0.5;
  return s;
}
export const quizLevel = (s) => (s < TH_EASY ? 'facile' : s < TH_HARD ? 'moyen' : 'difficile');

/** Bornes [début, fin) des éléments du tableau `key` de premier niveau (texte JSON). */
function arrayElements(src, key) {
  const m = new RegExp(`\\n?\\s*"${key}"\\s*:\\s*\\[`).exec(src);
  if (!m) return [];
  let i = m.index + m[0].length;
  const out = [];
  let depth = 0;
  let start = -1;
  let inStr = false;
  for (; i < src.length; i++) {
    const c = src[i];
    if (inStr) {
      if (c === '\\') i++;
      else if (c === '"') inStr = false;
      continue;
    }
    if (c === '"') { inStr = true; continue; }
    if (c === '{' || c === '[') {
      if (depth === 0 && c === '{') start = i;
      depth++;
    } else if (c === '}' || c === ']') {
      if (depth === 0) break;
      depth--;
      if (depth === 0 && start >= 0) { out.push([start, i + 1]); start = -1; }
    }
  }
  return out;
}

/**
 * Insère `"difficulty": …, "difficultyAuto": true` dans l'objet src[a, b) — après la
 * paire `after` si elle existe, sinon en tête — en reprenant son style (multiligne
 * ou en ligne). Le reste du fichier reste octet pour octet identique.
 */
function insertPair(src, a, b, after, level) {
  const obj = src.slice(a, b);
  const multi = /^\{\s*\n/.test(obj);
  const ind = multi ? (obj.match(/^\{\s*\n([ \t]*)/) || [, '  '])[1] : '';
  const pairRe = new RegExp(`"${after}"\\s*:\\s*"(?:[^"\\\\]|\\\\.)*"\\s*,`);
  const pm = pairRe.exec(obj);
  const pos = a + (pm ? pm.index + pm[0].length : 1);
  const ins = multi
    ? `\n${ind}"difficulty": "${level}",\n${ind}"difficultyAuto": true,`
    : pm ? ` "difficulty": "${level}", "difficultyAuto": true,` : ` "difficulty": "${level}", "difficultyAuto": true,`;
  // Insertion en tête d'objet multiligne : la paire suivante garde sa propre ligne.
  return src.slice(0, pos) + ins + src.slice(pos);
}

function walk(dir, out = []) {
  for (const f of fs.readdirSync(dir)) {
    const p = path.join(dir, f);
    if (fs.statSync(p).isDirectory()) walk(p, out);
    else if (/[\\/](quiz|exercises)[\\/][^\\/]+\.json$/.test(p)) out.push(p);
  }
  return out;
}

const isMain = process.argv[1] && path.resolve(process.argv[1]) === path.resolve(new URL(import.meta.url).pathname);
const stats = { files: 0, relabeled: 0, estimatedQuiz: 0, estimatedEx: 0 };
const byLevel = { facile: 0, moyen: 0, difficile: 0 };
const pending = [];

for (const file of isMain ? walk(DATA) : []) {
  const src = fs.readFileSync(file, 'utf8');
  let doc;
  try {
    doc = JSON.parse(src);
  } catch {
    continue;
  }
  const isQuiz = /[\\/]quiz[\\/]/.test(file);
  // 1. Libellés : remplacement en place de la seule valeur.
  let out = src.replace(/("difficulty"\s*:\s*)"([^"]*)"/g, (all, head, v) => {
    const c = canonDifficulty(v);
    if (!c || c === v) return all;
    stats.relabeled++;
    return `${head}"${c}"`;
  });
  const expected = JSON.parse(out);
  // 2. Valeurs absentes : insertion d'une paire, de la fin vers le début (bornes stables).
  if (isQuiz && Array.isArray(expected.questions)) {
    const n = expected.questions.length;
    const spans = arrayElements(out, 'questions');
    if (spans.length !== n) throw new Error(`${file} : ${spans.length} objets lus pour ${n} questions`);
    for (let i = n - 1; i >= 0; i--) {
      const q = expected.questions[i];
      if (!q || typeof q !== 'object' || (q.difficulty != null && q.difficulty !== '')) continue;
      const lvl = quizLevel(quizScore(q, i, n));
      const [a, b] = spans[i];
      out = insertPair(out, a, b, 'type', lvl);
      q.difficulty = lvl;
      q.difficultyAuto = true;
      byLevel[lvl]++;
      stats.estimatedQuiz++;
    }
  } else if (!isQuiz && expected && typeof expected === 'object' && !Array.isArray(expected)
    && Array.isArray(expected.questions) && (expected.difficulty == null || expected.difficulty === '')) {
    out = insertPair(out, 0, out.length, 'topic', 'moyen');
    expected.difficulty = 'moyen';
    expected.difficultyAuto = true;
    stats.estimatedEx++;
  }
  if (out === src) continue;
  // Contrôle : le document obtenu est exactement celui attendu (aucune autre clé touchée).
  const got = JSON.parse(out);
  const norm = (o) => JSON.stringify(o, (k, v) => (v && typeof v === 'object' && !Array.isArray(v)
    ? Object.fromEntries(Object.entries(v).sort(([x], [y]) => (x < y ? -1 : 1))) : v));
  if (norm(got) !== norm(expected)) throw new Error(`${file} : contenu altéré par l'insertion`);
  stats.files++;
  pending.push(path.relative(ROOT, file));
  if (!CHECK) fs.writeFileSync(file, out, 'utf8');
}

if (isMain) console.log(
  `${CHECK ? '[vérification] ' : ''}${stats.files} fichier(s) · ${stats.relabeled} libellé(s) unifié(s) · `
  + `${stats.estimatedQuiz} question(s) estimée(s) (${byLevel.facile} facile, ${byLevel.moyen} moyen, ${byLevel.difficile} difficile) · `
  + `${stats.estimatedEx} exercice(s) à « moyen »`,
);
if (isMain && CHECK && pending.length) process.exitCode = 1;
