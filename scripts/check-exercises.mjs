#!/usr/bin/env node
/**
 * Vérifie les exercices de chapitre contre doc/guides/GUIDE_EXERCICES.md.
 *
 *   node scripts/check-exercises.mjs            tout le corpus (manifestes + fichiers)
 *   node scripts/check-exercises.mjs <ex.json>  des fichiers précis (structure seule)
 *   … --quiet                                   n'affiche que les erreurs
 *
 * Erreurs (code de sortie 1) : ce qui casse le chargement ou l'affichage —
 * chemin de manifeste mort, fichier orphelin, id manifeste ≠ id fichier,
 * exercice listé deux fois (progression partagée), 3e niveau de sous-questions (jamais affiché), bloc « partie » avec
 * sous-questions, difficulté hors vocabulaire, `$` non refermé ou KaTeX
 * invalide, figure introuvable.
 * Avertissements : ids de questions réutilisés dans un fichier, libellé « Partie 1 : » ou numérotation « 1) », « a) » écrits
 * en dur (affichés en double), question vide, position de figure inconnue,
 * champ `correction` (plus affiché).
 * Notes : indices au style à éviter (commandes \method, \step…), indices longs.
 */
import fs from 'node:fs';
import path from 'node:path';
import { ROOT, texErrors } from './lib/tex.mjs';
import { relireScene } from './check-revision.mjs';
import { relireTikz } from './lib/figure.mjs';

const DATA = path.join(ROOT, 'public', 'data');
const LEVELS = ['facile', 'moyen', 'difficile'];
const POSITIONS = ['top', 'bottom', 'left', 'right', 'inline', 'inline-right', 'float-left', 'float-right'];
const PART_TYPES = ['partie', 'header'];
const PART_LABEL = /^\s*(?:\*\*)?\s*(?:[Pp]artie\s+(?:[IVX]+|[A-F]|\d+)\b|PARTIE\b|(?:I{1,3}|IV|V|VI{0,3})\s*[-.):]\s|[A-F]\s*[-):]\s)/;
const MANUAL_NUM = /^\s*(?:\d+\s*[).]|[a-h]\s*\)|[a-h]\.\s|[ivx]+\s*\)|•|-\s)/;
const BADGES = /\\(?:method|step|tip|conclusion|astuce|rappel)\b/;

const args = process.argv.slice(2);
const quiet = args.includes('--quiet');
const files = args.filter((a) => !a.startsWith('--'));
const report = new Map(); // fichier → { errors, warnings, notes }
const entry = (f) => {
  const k = path.relative(ROOT, f);
  if (!report.has(k)) report.set(k, { errors: [], warnings: [], notes: [] });
  return report.get(k);
};

/** Fichier local d'une figure (`/data/…`, `data/…`, chemin relatif au fichier). */
function mediaFile(src, file) {
  if (!src || /^(?:https?:|data:)/.test(src)) return null;
  if (src.startsWith('/')) return path.join(ROOT, 'public', src);
  if (src.startsWith('data/')) return path.join(ROOT, 'public', src);
  return path.resolve(path.dirname(file), src);
}

function checkMedia(media, where, file, r) {
  if (!media) return;
  for (const m of Array.isArray(media) ? media : [media]) {
    if (!m || typeof m !== 'object') continue;
    // Le code écrit dans le contenu passe avant le fichier.
    const ecrit = typeof m.code === 'string' && !!m.code.trim(), nomme = ecrit ? 'code' : m.src;
    const local = ecrit ? null : mediaFile(m.src, file);
    const tikz = ecrit ? m.kind !== 'manim' && m.code : local?.endsWith('.tikz') && fs.existsSync(local) && fs.readFileSync(local, 'utf8');
    if (!m.src && !ecrit) r.errors.push(`${where} : figure sans « src » ni « code »`);
    else if (local && !fs.existsSync(local)) r.errors.push(`${where} : figure introuvable « ${m.src} »`);
    else if (tikz) {
      const t = relireTikz(tikz, m.aspect, { dessine: ecrit }); // les fichiers sont dessinés par tests/figures_tikz
      r.errors.push(...t.erreurs.map((e) => `${where} : figure écrite, ${e}`));
      r.warnings.push(...t.avis.map((a) => `${where} : « ${nomme} », ${a}`));
    }
    // Une scène Manim se joue d'un bout à l'autre, comme pour une fiche.
    else if (ecrit || local?.endsWith('.py')) {
      const s = relireScene({ ...m, code: ecrit ? m.code : fs.readFileSync(local, 'utf8') });
      r.errors.push(...s.erreurs.map((e) => `${where} : « ${nomme} », ${e}`));
      r.warnings.push(...s.avis.map((a) => `${where} : « ${nomme} », ${a}`));
    }
    if (m.position && !POSITIONS.includes(m.position)) {
      r.warnings.push(`${where} : position de figure « ${m.position} » (attendu : ${POSITIONS.join(', ')})`);
    }
    if ((m.src || ecrit) && !m.alt) r.warnings.push(`${where} : figure sans « alt »`);
    if (m.caption) r.errors.push(...texErrors(`${where} légende`, m.caption));
  }
}

/** Structure et contenu d'un fichier d'exercice. Renvoie son `id`. */
function checkExercise(file) {
  let ex;
  try {
    ex = JSON.parse(fs.readFileSync(file, 'utf8'));
  } catch (e) {
    entry(file).errors.push(`JSON invalide : ${e.message}`);
    return null;
  }
  checkExerciseDoc(ex, file, entry(file));
  return ex.id;
}

/** Un exercice : fichier de chapitre, ou exercice d'un sujet d'examen (`pre` = « Ex 2 : »). */
function checkExerciseDoc(ex, file, rr, pre = '') {
  const r = pre ? { errors: [], warnings: [], notes: [] } : rr;
  if (typeof ex.id !== 'string' || !ex.id) r.errors.push('« id » manquant');
  if (!LEVELS.includes(ex.difficulty)) r.errors.push(`difficulté « ${ex.difficulty} » (attendu : ${LEVELS.join(', ')})`);
  if (!pre && (typeof ex.topic !== 'string' || !ex.topic.trim())) r.warnings.push('« topic » manquant');
  if (!Array.isArray(ex.questions) || !ex.questions.length) {
    r.errors.push('« questions » absent ou vide');
  } else checkQuestions(ex, file, r);
  if (pre) for (const k of ['errors', 'warnings', 'notes']) rr[k].push(...r[k].map((x) => pre + x));
}

function checkQuestions(ex, file, r) {
  r.errors.push(...texErrors('context', ex.context));
  checkMedia(ex.media, 'exercice', file, r);

  const ids = new Set();
  const dupIds = new Set();
  const seen = (id, where) => {
    if (typeof id !== 'string' || !id) return r.warnings.push(`${where} : « id » manquant`);
    if (ids.has(id)) dupIds.add(id);
    else ids.add(id);
  };
  let badgeHints = 0;
  let longHints = 0;
  const hint = (where, h) => {
    if (typeof h !== 'string' || !h.trim()) return;
    r.errors.push(...texErrors(`${where} indice`, h));
    if (BADGES.test(h)) badgeHints++;
    if (h.replace(/\$[^$]*\$/g, 'x').length > 320) longHints++;
  };
  const text = (where, t, isPart = false) => {
    if (typeof t !== 'string') return;
    r.errors.push(...texErrors(where, t));
    if (PART_LABEL.test(t)) r.warnings.push(`${where} : libellé de partie écrit en dur (« ${t.trim().slice(0, 18)}… ») — affiché en double`);
    else if (!isPart && MANUAL_NUM.test(t)) r.warnings.push(`${where} : numérotation écrite en dur (« ${t.trim().slice(0, 8)} ») — elle est générée`);
  };

  let questionNo = 0;
  for (const q of ex.questions) {
    if (!q || typeof q !== 'object') {
      r.errors.push('question invalide');
      continue;
    }
    const type = q.type || '';
    const at = PART_TYPES.includes(type) ? `partie ${q.id ?? '?'}` : type === 'text' ? `texte ${q.id ?? '?'}` : `Q${++questionNo} (${q.id ?? '?'})`;
    seen(q.id, at);
    checkMedia(q.media, at, file, r);
    if (PART_TYPES.includes(type)) {
      if (Array.isArray(q.subQuestions) && q.subQuestions.length) r.errors.push(`${at} : un bloc « partie » ne contient pas de sous-questions (il est frère des questions)`);
      if (q.hint) r.warnings.push(`${at} : un bloc « partie » n'a pas d'indice`);
      text(at, q.content, true);
      continue;
    }
    if (type === 'text') {
      r.errors.push(...texErrors(at, q.content ?? q.text));
      continue;
    }
    if (type) r.warnings.push(`${at} : type « ${type} » inconnu (partie, text, ou aucun type)`);
    if ('correction' in q) r.warnings.push(`${at} : champ « correction » (plus affiché ; le transformer en indice)`);
    const subs = Array.isArray(q.subQuestions) ? q.subQuestions : [];
    const content = typeof q.content === 'string' ? q.content : '';
    if (!subs.length && !content.trim()) r.warnings.push(`${at} : question vide`);
    text(at, content);
    hint(at, q.hint);
    subs.forEach((s, i) => {
      const sat = `${at}.${String.fromCharCode(97 + i)} (${s?.id ?? '?'})`;
      if (!s || typeof s !== 'object') return r.errors.push(`${sat} : sous-question invalide`);
      seen(s.id, sat);
      if (Array.isArray(s.subQuestions) && s.subQuestions.length) {
        r.errors.push(`${sat} : 3e niveau de sous-questions — jamais affiché, aplatir en question > sous-question`);
      }
      if ('correction' in s) r.warnings.push(`${sat} : champ « correction » (plus affiché ; le transformer en indice)`);
      if (typeof s.content !== 'string' || !s.content.trim()) r.warnings.push(`${sat} : sous-question vide`);
      text(sat, s.content);
      hint(sat, s.hint);
      checkMedia(s.media, sat, file, r);
    });
  }
  if (dupIds.size) r.warnings.push(`ids réutilisés dans le fichier : ${[...dupIds].slice(0, 6).join(', ')}${dupIds.size > 6 ? '…' : ''} — préférer q1a, q2a… (p1q1a avec parties)`);
  if (badgeHints) r.notes.push(`${badgeHints} indice(s) avec commandes \\method/\\step/\\tip/\\conclusion (style à éviter dans un nouveau contenu)`);
  if (longHints) r.notes.push(`${longHints} indice(s) de plus de 320 caractères (1 à 2 phrases attendues)`);
}

/** Sujets d'examen (`examen/*.json` avec `exercises`) : mêmes règles par exercice. */
function checkExams(dir) {
  for (const n of fs.readdirSync(dir).filter((x) => x.endsWith('.json'))) {
    const f = path.join(dir, n);
    let doc;
    try {
      doc = JSON.parse(fs.readFileSync(f, 'utf8'));
    } catch (e) {
      entry(f).errors.push(`JSON invalide : ${e.message}`);
      continue;
    }
    if (!Array.isArray(doc.exercises)) continue;
    const r = entry(f);
    const ids = new Set();
    doc.exercises.forEach((ex, i) => {
      if (ids.has(ex.id)) r.errors.push(`exercice « ${ex.id} » en double dans le sujet`);
      ids.add(ex.id);
      checkExerciseDoc(ex, f, r, `Ex ${ex.number ?? i + 1} : `);
    });
  }
}

/** Tout le corpus : manifestes de chapitre, fichiers, orphelins, compteurs de classe. */
function checkCorpus() {
  const listed = new Set();
  for (const cls of fs.readdirSync(DATA, { withFileTypes: true })) {
    if (!cls.isDirectory()) continue;
    for (const ch of fs.readdirSync(path.join(DATA, cls.name), { withFileTypes: true })) {
      if (!ch.isDirectory()) continue;
      const dir = path.join(DATA, cls.name, ch.name);
      const manPath = path.join(dir, 'manifest.json');
      const exDir = path.join(dir, 'exercises');
      if (ch.name === 'examen') checkExams(dir);
      if (fs.existsSync(manPath)) {
        let man;
        try {
          man = JSON.parse(fs.readFileSync(manPath, 'utf8'));
        } catch (e) {
          entry(manPath).errors.push(`JSON invalide : ${e.message}`);
          continue;
        }
        const r = entry(manPath);
        const manIds = new Set();
        for (const e of Array.isArray(man.exercises) ? man.exercises : []) {
          if (manIds.has(e.id)) r.errors.push(`exercice « ${e.id} » listé deux fois (même progression)`);
          manIds.add(e.id);
          const f = path.join(ROOT, 'public', e.path || '');
          if (!e.path || !fs.existsSync(f)) {
            r.errors.push(`« ${e.id} » → fichier inexistant « ${e.path} » (le chapitre se charge sans lui)`);
            continue;
          }
          listed.add(f);
          const id = checkExercise(f);
          if (id && id !== e.id) entry(f).errors.push(`id « ${id} » ≠ id du manifeste « ${e.id} »`);
        }
      }
      if (fs.existsSync(exDir)) {
        for (const n of fs.readdirSync(exDir).filter((x) => x.endsWith('.json'))) {
          const f = path.join(exDir, n);
          if (!listed.has(f)) entry(f).errors.push('fichier orphelin : absent du manifeste, jamais affiché');
        }
      }
    }
  }
}

if (files.length) for (const f of files) checkExercise(path.resolve(f));
else checkCorpus();

let errors = 0;
let warnings = 0;
for (const [f, { errors: e, warnings: w, notes: n }] of report) {
  errors += e.length;
  warnings += w.length;
  if (quiet && !e.length) continue;
  if (!e.length && !w.length && !n.length && !files.length) continue;
  console.log(`\n${f}`);
  for (const x of e) console.log(`  ✗ ${x}`);
  if (!quiet) {
    for (const x of w) console.log(`  ! ${x}`);
    for (const x of n) console.log(`  · ${x}`);
    if (!e.length && !w.length) console.log('  ✓ conforme au guide');
    else if (!e.length) console.log('  ✓ aucune erreur bloquante');
  }
}
console.log(`\n${report.size} fichier(s) · ${errors} erreur(s) · ${warnings} avertissement(s)`);
process.exit(errors ? 1 : 0);
