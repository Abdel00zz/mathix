#!/usr/bin/env node
/**
 * Vérifie un quiz contre le guide doc/guides/GUIDE_QUIZ.md.
 *
 *   node scripts/check-quiz.mjs public/data/<classe>/<chapitre>/quiz/<quiz>.json [...]
 *
 * Erreurs (code de sortie 1) : ce qui casse l'affichage ou contredit une règle
 * stricte du guide — type inconnu ou retiré (`order`), question sans réponse
 * possible, difficulté hors vocabulaire ou non progressive, KaTeX invalide,
 * légende sur une figure.
 * Avertissements : équilibre du quiz (nombre de questions, paliers, Vrai/Faux,
 * chasse à l'erreur, ambiguïté calculée) et couverture des parties du cours
 * (champ `notion` comparé aux sections de la fiche du chapitre).
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import katex from 'katex';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const LEVELS = ['facile', 'moyen', 'difficile'];
const TYPES = ['mcq', 'boolean', 'error'];
const CATEGORIES = ['Définition', 'Propriété', 'Méthode', 'Application', 'Synthèse', 'Dépassement'];

// Macros KaTeX de l'application (engines/rust/math_engine/src/macros.rs).
function loadMacros() {
  const src = fs.readFileSync(path.join(ROOT, 'engines/rust/math_engine/src/macros.rs'), 'utf8');
  const macros = {};
  const re = /\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"\s*\)/g;
  for (const m of src.matchAll(re)) macros[JSON.parse(`"${m[1]}"`)] = JSON.parse(`"${m[2]}"`);
  return macros;
}
const MACROS = loadMacros();

/** Formules `$$…$$` puis `$…$` d'un texte ; `null` si un `$` reste ouvert. */
function formulas(text) {
  const out = [];
  let rest = text.replace(/\\\$/g, '');
  rest = rest.replace(/\$\$([\s\S]*?)\$\$/g, (_, tex) => {
    out.push({ tex, display: true });
    return ' ';
  });
  rest = rest.replace(/\$([^$]*?)\$/g, (_, tex) => {
    out.push({ tex, display: false });
    return ' ';
  });
  return rest.includes('$') ? null : out;
}

function katexError(tex, display) {
  try {
    katex.renderToString(tex, { displayMode: display, throwOnError: true, strict: false, trust: true, macros: { ...MACROS } });
    return null;
  } catch (e) {
    return String(e.message || e).replace(/^KaTeX parse error: /, '');
  }
}

/** Sections de la fiche du chapitre (`../revisions/*.json`), pour la couverture. */
function courseSections(quizPath) {
  const dir = path.join(path.dirname(quizPath), '..', 'revisions');
  if (!fs.existsSync(dir)) return [];
  const titles = [];
  for (const f of fs.readdirSync(dir).filter((f) => f.endsWith('.json')).sort()) {
    try {
      const doc = JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'));
      for (const s of doc.sections || []) {
        const t = typeof s.title === 'string' ? s.title.trim() : '';
        if (t && !titles.includes(t)) titles.push(t);
      }
    } catch {
      /* fiche illisible : signalée par l'audit */
    }
  }
  return titles;
}

const norm = (s) => String(s).normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[’']/g, "'").toLowerCase().trim();

function checkFile(file) {
  const errors = [];
  const warnings = [];
  const notes = [];
  let doc;
  try {
    doc = JSON.parse(fs.readFileSync(file, 'utf8'));
  } catch (e) {
    return { errors: [`JSON invalide : ${e.message}`], warnings, notes };
  }
  const qs = Array.isArray(doc.questions) ? doc.questions : null;
  if (!qs) return { errors: ['« questions » absent'], warnings, notes };
  if (!qs.length) return { errors, warnings: ['quiz vide : masqué aux élèves tant qu\'il n\'a pas de questions'], notes };

  const ids = new Set();
  let prevLevel = 0;
  const count = { facile: 0, moyen: 0, difficile: 0 };
  let booleans = 0;
  let trues = 0;
  let errorsHunt = 0;
  let ambiguities = 0;
  const notions = new Map();
  const autoLevels = [];

  const tex = (where, text) => {
    if (typeof text !== 'string') return;
    // Un « \t », « \n », « \f »… non doublé dans le JSON devient un caractère de contrôle (ex. « \to » → tabulation + « o »).
    const ctrl = text.match(/[\u0000-\u0009\u000b-\u001f](?=[a-zA-Z])/);
    if (ctrl) errors.push(`${where} : caractère de contrôle (U+${ctrl[0].charCodeAt(0).toString(16).padStart(4, '0')}) — antislash non doublé dans le JSON ?`);
    const list = formulas(text);
    if (!list) {
      errors.push(`${where} : un « $ » n'est pas refermé`);
      return;
    }
    for (const f of list) {
      const err = katexError(f.tex, f.display);
      if (err) errors.push(`${where} : KaTeX « ${f.tex.slice(0, 50)} » — ${err}`);
    }
  };

  qs.forEach((q, i) => {
    const at = `Q${i + 1}${q && q.id ? ` (${q.id})` : ''}`;
    if (!q || typeof q !== 'object') {
      errors.push(`${at} : question invalide`);
      return;
    }
    if (typeof q.id !== 'string' || !q.id) errors.push(`${at} : « id » manquant`);
    else if (ids.has(q.id)) errors.push(`${at} : « id » en double`);
    else ids.add(q.id);

    if (q.type === 'order' || q.type === 'ordering') {
      errors.push(`${at} : le type « ${q.type} » (ordonner des étapes) est retiré du guide`);
    } else if (!TYPES.includes(q.type)) {
      errors.push(`${at} : type « ${q.type} » inconnu (attendu : ${TYPES.join(', ')})`);
    }

    const lv = LEVELS.indexOf(q.difficulty);
    if (lv < 0) errors.push(`${at} : difficulté « ${q.difficulty} » (attendu : ${LEVELS.join(', ')})`);
    else {
      count[q.difficulty] += 1;
      if (lv < prevLevel) errors.push(`${at} : difficulté « ${q.difficulty} » après une question plus difficile (progression non respectée)`);
      prevLevel = Math.max(prevLevel, lv);
    }
    if (q.difficultyAuto) autoLevels.push(q.id || `Q${i + 1}`);

    if (q.category !== undefined && !CATEGORIES.includes(q.category)) {
      warnings.push(`${at} : catégorie « ${q.category} » hors liste (${CATEGORIES.join(', ')})`);
    } else if (q.category === undefined) warnings.push(`${at} : « category » manquante`);

    if (typeof q.prompt !== 'string' || !q.prompt.trim()) errors.push(`${at} : « prompt » manquant`);
    if (typeof q.explanation !== 'string' || !q.explanation.trim()) errors.push(`${at} : « explanation » manquante`);
    if (typeof q.prompt === 'string' && q.prompt.includes('\n')) {
      warnings.push(`${at} : « \\n » ignoré à l'affichage (utiliser \\\\ ou \\begin{enumerate})`);
    }
    tex(`${at} prompt`, q.prompt);
    tex(`${at} explanation`, q.explanation);
    tex(`${at} hint`, q.hint);

    if (q.type === 'mcq' || q.type === 'error') {
      const opts = Array.isArray(q.options) ? q.options : [];
      if (q.type === 'error' && Array.isArray(q.steps) && !opts.length) {
        errors.push(`${at} : chasse à l'erreur écrite avec « steps » — l'application n'affiche que « options »`);
      } else if (opts.length !== 4) errors.push(`${at} : ${opts.length} option(s), il en faut exactement 4`);
      const good = opts.filter((o) => o && o.isCorrect === true).length;
      if (opts.length && good !== 1) errors.push(`${at} : ${good} bonne(s) réponse(s), il en faut exactement 1`);
      const seen = new Set();
      opts.forEach((o, k) => {
        const txt = o && typeof o.text === 'string' ? o.text.trim() : '';
        if (!txt) errors.push(`${at} option ${k + 1} : « text » vide`);
        else if (seen.has(txt)) errors.push(`${at} option ${k + 1} : texte identique à une autre option`);
        seen.add(txt);
        if (o && o.id !== 'abcd'[k]) warnings.push(`${at} option ${k + 1} : « id » attendu « ${'abcd'[k]} »`);
        tex(`${at} option ${k + 1}`, o && o.text);
      });
      if (q.type === 'error') errorsHunt += 1;
    }
    if (q.type === 'boolean') {
      booleans += 1;
      if (typeof q.isTrue !== 'boolean') errors.push(`${at} : « isTrue » (true/false) manquant`);
      else if (q.isTrue) trues += 1;
    }
    if (typeof q.ambiguity_note === 'string' && q.ambiguity_note.trim()) ambiguities += 1;

    if (q.media) {
      if ('caption' in q.media || 'captionStyle' in q.media) errors.push(`${at} : une figure de quiz ne porte pas de légende (caption)`);
      if (!q.media.alt) errors.push(`${at} : figure sans « alt »`);
      if (typeof q.media.src === 'string') {
        const local = path.join(ROOT, 'public', q.media.src.replace(/^\/+/, ''));
        if (!fs.existsSync(local)) errors.push(`${at} : figure introuvable (${q.media.src})`);
      }
    }
    if (typeof q.notion === 'string' && q.notion.trim()) {
      const k = norm(q.notion);
      notions.set(k, (notions.get(k) || 0) + 1);
    }
  });

  if (autoLevels.length) warnings.push(`difficulté estimée automatiquement (difficultyAuto), à fixer à la main : ${autoLevels.join(', ')}`);

  // Équilibre du quiz.
  const n = qs.length;
  if (n < 21 || n > 24) warnings.push(`${n} questions (cible : 21 à 24)`);
  if (count.facile < 5 || count.facile > 6) warnings.push(`${count.facile} question(s) « facile » (cible : 5 à 6)`);
  if (count.moyen < 6 || count.moyen > 8) warnings.push(`${count.moyen} question(s) « moyen » (cible : 6 à 8)`);
  if (count.difficile < 8 || count.difficile > 11) warnings.push(`${count.difficile} question(s) « difficile » (cible : 8 à 11, maîtrise et dépassement)`);
  if (booleans < Math.round(n * 0.18) || booleans > Math.round(n * 0.3)) warnings.push(`${booleans} Vrai/Faux sur ${n} (cible : environ 22 %)`);
  if (booleans >= 2 && Math.abs(trues - (booleans - trues)) > 1) warnings.push(`Vrai/Faux déséquilibrés : ${trues} vrai(s), ${booleans - trues} faux`);
  if (!errorsHunt) warnings.push('aucune chasse à l\'erreur (type « error »)');
  if (!ambiguities) warnings.push('aucune question à ambiguïté calculée (« ambiguity_note »)');

  // Couverture des parties du cours.
  const sections = courseSections(file);
  if (sections.length) {
    if (!notions.size) {
      warnings.push('aucun champ « notion » : couverture du cours non vérifiable');
      notes.push(`Parties de la fiche à couvrir : ${sections.join(' · ')}`);
    } else {
      const missing = sections.filter((s) => !notions.has(norm(s)));
      if (missing.length) warnings.push(`partie(s) du cours sans question : ${missing.join(' · ')}`);
      const known = new Set(sections.map(norm));
      for (const k of notions.keys()) if (!known.has(k)) warnings.push(`notion « ${k} » absente des titres de la fiche`);
    }
  }
  return { errors, warnings, notes };
}

const files = process.argv.slice(2);
if (!files.length) {
  console.error('Usage : node scripts/check-quiz.mjs <quiz.json> [...]');
  process.exit(2);
}
let failed = false;
for (const f of files) {
  const { errors, warnings, notes } = checkFile(path.resolve(f));
  console.log(`\n${path.relative(ROOT, path.resolve(f))}`);
  for (const e of errors) console.log(`  ✗ ${e}`);
  for (const w of warnings) console.log(`  ! ${w}`);
  for (const nt of notes) console.log(`  · ${nt}`);
  if (!errors.length && !warnings.length) console.log('  ✓ conforme au guide');
  else if (!errors.length) console.log('  ✓ aucune erreur bloquante');
  if (errors.length) failed = true;
}
process.exit(failed ? 1 : 0);
