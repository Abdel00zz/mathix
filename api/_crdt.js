/**
 * api/_crdt.js — Fusion CRDT déterministe côté serveur (zéro dépendance npm)
 * + validation stricte des identifiants et agrégation des statistiques élèves.
 *
 * Aligne exactement sa sémantique sur `json_engine::exercise::op_merge_progress` :
 *   - progress-revision : max(sheets[path]), union(blanks), max(lastActiveAt)
 *   - progress-quiz     : max(answeredPct), union dédupliquée(history, cap 20), max(lastActiveAt),
 *                         union par fichier des questions réussies / manquées (okIds, koIds)
 *   - progress-exercises: par exercice, max(lastActiveAt), union des drapeaux/évaluations,
 *                         union datée de l'historique d'auto-évaluation ; séances d'épreuve (union)
 *   - progress-core     : union(sticky), union(masteredSkills), max(concours attempts & bestPct)
 *   - profile           : fusion non destructive (les champs non vides prévalent, freeMode booléen)
 */

export const VALID_NS = new Set([
  'users',
  'overrides',
  'config',
  'history',
  'progress-core',
  'progress-quiz',
  'progress-exercises',
  'progress-revision',
  'profile',
]);

export const ADMIN_WRITE_NS = new Set(['users', 'overrides', 'config', 'history']);
export const ADMIN_ONLY_READ_NS = new Set(['users', 'history']);
export const PROGRESS_NS = new Set([
  'progress-core',
  'progress-quiz',
  'progress-exercises',
  'progress-revision',
]);
export const STUDENT_NS = new Set([
  'progress-core',
  'progress-quiz',
  'progress-exercises',
  'progress-revision',
  'profile',
]);

const FORBIDDEN_KEYS = new Set(['__proto__', 'constructor', 'prototype']);
const KEY_RE = /^[a-zA-Z0-9_.:/-]{1,160}$/;
const STUDENT_ID_RE = /^[a-zA-Z0-9_-]{3,48}$/;

export function isPlainObject(v) {
  return Boolean(v) && typeof v === 'object' && !Array.isArray(v);
}

export function isValidKey(key) {
  return typeof key === 'string' && KEY_RE.test(key) && !FORBIDDEN_KEYS.has(key);
}

export function isValidStudentId(id) {
  return typeof id === 'string' && STUDENT_ID_RE.test(id) && !FORBIDDEN_KEYS.has(id);
}

export function sanitizeStr(val, maxLen = 200) {
  if (typeof val !== 'string') return '';
  return val.replace(/[\u0000-\u001f\u007f]/g, '').trim().slice(0, maxLen);
}

function safeClone(obj) {
  if (!isPlainObject(obj)) return {};
  const out = {};
  for (const [k, v] of Object.entries(obj)) {
    if (FORBIDDEN_KEYS.has(k)) continue;
    out[k] = v;
  }
  return out;
}

function mergeRevision(local, remote) {
  const out = safeClone(local);
  for (const [chapKey, rRec] of Object.entries(remote || {})) {
    if (FORBIDDEN_KEYS.has(chapKey) || !isPlainObject(rRec)) continue;
    const lRec = isPlainObject(out[chapKey]) ? out[chapKey] : {};

    const sheets = safeClone(lRec.sheets);
    if (isPlainObject(rRec.sheets)) {
      for (const [p, pct] of Object.entries(rRec.sheets)) {
        if (FORBIDDEN_KEYS.has(p)) continue;
        const n = Math.min(100, Math.max(0, Number(pct) || 0));
        const prev = Math.min(100, Math.max(0, Number(sheets[p]) || 0));
        sheets[p] = Math.max(prev, n);
      }
    }

    const blanks = safeClone(lRec.blanks);
    if (isPlainObject(rRec.blanks)) {
      for (const [bid, v] of Object.entries(rRec.blanks)) {
        if (FORBIDDEN_KEYS.has(bid)) continue;
        if (Array.isArray(v) || Array.isArray(blanks[bid])) {
          const set = new Set([
            ...(Array.isArray(blanks[bid]) ? blanks[bid] : []),
            ...(Array.isArray(v) ? v : []),
          ]);
          blanks[bid] = Array.from(set).slice(0, 100);
        } else if (v === true) {
          blanks[bid] = true;
        }
      }
    }

    // Signaux pédagogiques par fiche (temps actif, défilement, blocs ouverts, qualité des
    // blancs) : fusion monotone, identique à `pedagogy::merge_signals_value`. Les ignorer
    // faisait diverger serveur et poste : le poste renvoyait sans fin les mêmes signaux.
    const signals = safeClone(lRec.signals);
    if (isPlainObject(rRec.signals)) {
      for (const [sid, rSig] of Object.entries(rRec.signals)) {
        if (FORBIDDEN_KEYS.has(sid) || !isValidKey(sid)) continue;
        if (!Object.hasOwn(signals, sid) && Object.keys(signals).length >= 120) continue;
        signals[sid] = mergeSignals(signals[sid], rSig);
      }
    }

    const lastActiveAt = Math.max(Number(lRec.lastActiveAt) || 0, Number(rRec.lastActiveAt) || 0);
    const next = { ...lRec, sheets, blanks, lastActiveAt };
    if (Object.keys(signals).length) next.signals = signals;
    out[chapKey] = next;
  }
  return out;
}

function intSet(v) {
  const out = new Set();
  if (Array.isArray(v)) {
    for (const x of v) {
      const n = Number(x);
      if (Number.isInteger(n) && n >= 0 && n < 10000) out.add(n);
      if (out.size >= 500) break;
    }
  }
  return out;
}

function readSignals(v) {
  const o = isPlainObject(v) ? v : {};
  const uint = (x, max) => Math.min(max, Math.max(0, Math.trunc(Number(x) || 0)));
  const quality = {};
  if (isPlainObject(o.blankQuality)) {
    for (const [bid, q] of Object.entries(o.blankQuality)) {
      const n = Number(q);
      if (FORBIDDEN_KEYS.has(bid) || !Number.isFinite(n) || n <= 0) continue;
      quality[bid] = Math.min(1, Math.max(0.45, n));
    }
  }
  return {
    scrollPct: uint(o.scrollPct, 100),
    activeSec: uint(o.activeSec, 86400),
    openedBlocks: intSet(o.openedBlocks),
    focusBlocks: intSet(o.focusBlocks),
    visitedSections: intSet(o.visitedSections),
    blankQuality: quality,
    manualDone: o.manualDone === true,
    blanksTotal: Number.isInteger(o.blanksTotal) && o.blanksTotal >= 0 ? o.blanksTotal : null,
  };
}

/** Fusion monotone de deux signaux de fiche (miroir de `merge_signals_value`). */
export function mergeSignals(local, remote) {
  const a = readSignals(local);
  const b = readSignals(remote);
  const union = (x, y) => [...new Set([...x, ...y])].sort((p, q) => p - q);
  const quality = { ...a.blankQuality };
  for (const [bid, q] of Object.entries(b.blankQuality)) {
    if (q > (quality[bid] || 0)) quality[bid] = q;
  }
  const blankQuality = {};
  for (const bid of Object.keys(quality).sort()) blankQuality[bid] = Math.round(quality[bid] * 100) / 100;
  const out = {
    scrollPct: Math.max(a.scrollPct, b.scrollPct),
    activeSec: Math.max(a.activeSec, b.activeSec),
    openedBlocks: union(a.openedBlocks, b.openedBlocks),
    focusBlocks: union(a.focusBlocks, b.focusBlocks),
    visitedSections: union(a.visitedSections, b.visitedSections),
    blankQuality,
    manualDone: a.manualDone || b.manualDone,
  };
  const bt = [a.blanksTotal, b.blanksTotal].filter((x) => x !== null);
  if (bt.length) out.blanksTotal = Math.max(...bt);
  return out;
}

/** `{ f: [réussies, posées], m: …, d: … }` borné, ou null. */
function sanitizeByDiff(v) {
  if (!isPlainObject(v)) return null;
  const out = {};
  for (const k of ['f', 'm', 'd']) {
    const p = v[k];
    if (!Array.isArray(p) || p.length !== 2) continue;
    const n = Math.min(1000, Math.max(0, Math.floor(Number(p[1]) || 0)));
    out[k] = [Math.min(n, Math.max(0, Math.floor(Number(p[0]) || 0))), n];
  }
  return Object.keys(out).length ? out : null;
}

/** Union par clé de `{ fichier: [ids] }` (questions réussies / manquées). */
function mergeIdSetMaps(a, b) {
  if (!isPlainObject(a) && !isPlainObject(b)) return null;
  const out = {};
  for (const src of [a, b]) {
    if (!isPlainObject(src)) continue;
    for (const [k, list] of Object.entries(src)) {
      const key = sanitizeStr(k, 120);
      if (FORBIDDEN_KEYS.has(k) || !key || !Array.isArray(list)) continue;
      const cur = new Set(out[key] || []);
      for (const x of list) if (typeof x === 'string' && x.length <= 120) cur.add(x);
      out[key] = Array.from(cur).sort().slice(0, 600);
    }
  }
  return out;
}

/** Union de listes d'objets datés, dédupliqués par `key`, triés, bornés aux `cap` derniers. */
function mergeDatedLists(a, b, key, cap, pick) {
  if (!Array.isArray(a) && !Array.isArray(b)) return null;
  const by = new Map();
  for (const src of [a, b]) {
    if (!Array.isArray(src)) continue;
    for (const it of src) {
      if (!isPlainObject(it)) continue;
      const k = Number(it[key]) || 0;
      // Normalisée même seule (pick(it, it)) : la fusion reste idempotente.
      by.set(k, pick(by.has(k) ? by.get(k) : safeClone(it), it));
    }
  }
  return [...by.entries()].sort((x, y) => x[0] - y[0]).map(([, v]) => v).slice(-cap);
}

function mergeQuiz(local, remote) {
  const out = safeClone(local);
  for (const [chapKey, rRec] of Object.entries(remote || {})) {
    if (FORBIDDEN_KEYS.has(chapKey) || !isPlainObject(rRec)) continue;
    const lRec = isPlainObject(out[chapKey]) ? out[chapKey] : {};

    const answeredPct = Math.min(
      100,
      Math.max(Number(lRec.answeredPct) || 0, Number(rRec.answeredPct) || 0)
    );

    const seen = new Set();
    const combined = [];
    for (const src of [lRec.history, rRec.history]) {
      if (!Array.isArray(src)) continue;
      for (const item of src) {
        if (!isPlainObject(item)) continue;
        const key = `${item.at ?? ''}:${item.score ?? ''}:${item.total ?? ''}`;
        if (seen.has(key)) continue;
        seen.add(key);
        const entry = {
          at: Number(item.at) || 0,
          score: Number(item.score) || 0,
          total: Number(item.total) || 0,
          pct: Math.min(100, Math.max(0, Number(item.pct) || 0)),
          durationSec: Number(item.durationSec) || 0,
        };
        // Détail pour les points d'étude (fichier de quiz, réussites par difficulté,
        // indices, essai « refaire mes erreurs ») : recopié s'il est bien formé.
        if (typeof item.quiz === 'string') entry.quiz = sanitizeStr(item.quiz, 120);
        if (typeof item.quizId === 'string') entry.quizId = sanitizeStr(item.quizId, 120);
        const bd = sanitizeByDiff(item.byDiff);
        if (bd) entry.byDiff = bd;
        if (Number(item.hints) > 0) entry.hints = Math.min(500, Math.floor(Number(item.hints)));
        if (item.retry === true) entry.retry = true;
        combined.push(entry);
      }
    }
    combined.sort((a, b) => a.at - b.at);
    const history = combined.slice(-20);
    const lastActiveAt = Math.max(Number(lRec.lastActiveAt) || 0, Number(rRec.lastActiveAt) || 0);
    // Tentative en cours (reprise) : la plus récente l'emporte ; effacée dès qu'une
    // tentative terminée (historique) lui est postérieure.
    const lastHistAt = history.reduce((m, h) => Math.max(m, h.at), 0);
    const attempt = [lRec.attempt, rRec.attempt]
      .filter(isPlainObject)
      .sort((a, b) => (Number(b.at) || 0) - (Number(a.at) || 0))[0];
    const merged = { ...lRec, answeredPct, history, lastActiveAt };
    for (const field of ['okIds', 'koIds']) {
      const u = mergeIdSetMaps(lRec[field], rRec[field]);
      if (u) merged[field] = u;
      else delete merged[field];
    }
    if (attempt && (Number(attempt.at) || 0) > lastHistAt) merged.attempt = attempt;
    else delete merged.attempt;
    out[chapKey] = merged;
  }
  return out;
}

function mergeExercises(local, remote) {
  const out = safeClone(local);
  for (const [chapKey, rRec] of Object.entries(remote || {})) {
    if (FORBIDDEN_KEYS.has(chapKey) || !isPlainObject(rRec)) continue;
    const lRec = isPlainObject(out[chapKey]) ? out[chapKey] : {};
    const exercises = safeClone(lRec.exercises);
    if (isPlainObject(rRec.exercises)) {
      for (const [exId, rItem] of Object.entries(rRec.exercises)) {
        if (FORBIDDEN_KEYS.has(exId) || !isPlainObject(rItem)) continue;
        const lItem = isPlainObject(exercises[exId]) ? exercises[exId] : {};
        const lAt = Number(lItem.lastActiveAt) || 0;
        const rAt = Number(rItem.lastActiveAt) || 0;
        const next = rAt >= lAt
          ? { ...lItem, ...rItem, lastActiveAt: Math.max(lAt, rAt) }
          : { ...rItem, ...lItem, lastActiveAt: Math.max(lAt, rAt) };
        // Historique des auto-évaluations : union par date, jamais écrasé par l'autre appareil.
        const hist = mergeDatedLists(lItem.history, rItem.history, 'at', 12, (a, b) =>
          Object.keys(b).length > Object.keys(a).length ? b : a);
        if (hist) next.history = hist;
        exercises[exId] = next;
      }
    }
    const lastActiveAt = Math.max(Number(lRec.lastActiveAt) || 0, Number(rRec.lastActiveAt) || 0);
    const rec = { ...lRec, exercises, lastActiveAt };
    // Séances d'épreuve : union par début de séance.
    const sessions = mergeDatedLists(lRec.sessions, rRec.sessions, 'start', 10, (a, b) => ({
      ...a,
      evals: Array.from(new Set([...(Array.isArray(a.evals) ? a.evals : []), ...(Array.isArray(b.evals) ? b.evals : [])]
        .filter((x) => typeof x === 'string'))).sort().slice(0, 40),
      end: Math.max(Number(a.end) || 0, Number(b.end) || 0),
      sec: Math.max(Number(a.sec) || 0, Number(b.sec) || 0),
      hints: Math.max(Number(a.hints) || 0, Number(b.hints) || 0),
      ...((a.all || b.all) ? { all: true } : {}),
      ...((a.theme || b.theme) ? { theme: true } : {}),
    }));
    if (sessions) rec.sessions = sessions;
    out[chapKey] = rec;
  }
  return out;
}

function mergeCore(local, remote) {
  const out = safeClone(local);
  const r = safeClone(remote);

  // sticky unlocks (union)
  const sticky = safeClone(out.sticky);
  if (isPlainObject(r.sticky)) {
    for (const [chapKey, stages] of Object.entries(r.sticky)) {
      if (FORBIDDEN_KEYS.has(chapKey) || !isPlainObject(stages)) continue;
      const cur = safeClone(sticky[chapKey]);
      for (const [st, val] of Object.entries(stages)) {
        if (!FORBIDDEN_KEYS.has(st) && val === true) cur[st] = true;
      }
      sticky[chapKey] = cur;
    }
  }
  if (Object.keys(sticky).length) out.sticky = sticky;

  // masteredSkills & legacy cadre (union per classId)
  for (const field of ['masteredSkills', 'cadre']) {
    const mapOut = safeClone(out[field]);
    if (isPlainObject(r[field])) {
      for (const [cid, list] of Object.entries(r[field])) {
        if (FORBIDDEN_KEYS.has(cid) || !Array.isArray(list)) continue;
        const prev = Array.isArray(mapOut[cid]) ? mapOut[cid] : [];
        mapOut[cid] = Array.from(new Set([...prev, ...list.filter((x) => typeof x === 'string')])).slice(0, 300);
      }
    }
    if (Object.keys(mapOut).length) out[field] = mapOut;
  }

  // concours (max attempts, max bestPct, max lastAt)
  const concours = safeClone(out.concours);
  if (isPlainObject(r.concours)) {
    for (const [schoolId, modes] of Object.entries(r.concours)) {
      if (FORBIDDEN_KEYS.has(schoolId) || !isPlainObject(modes)) continue;
      const curSchool = safeClone(concours[schoolId]);
      for (const [mode, rec] of Object.entries(modes)) {
        if (FORBIDDEN_KEYS.has(mode) || !isPlainObject(rec)) continue;
        const prev = isPlainObject(curSchool[mode]) ? curSchool[mode] : {};
        curSchool[mode] = {
          attempts: Math.max(Number(prev.attempts) || 0, Number(rec.attempts) || 0),
          bestPct: Math.min(100, Math.max(Number(prev.bestPct) || 0, Number(rec.bestPct) || 0)),
          lastAt: Math.max(Number(prev.lastAt) || 0, Number(rec.lastAt) || 0),
        };
      }
      concours[schoolId] = curSchool;
    }
  }
  if (Object.keys(concours).length) out.concours = concours;

  return out;
}

export function mergeProgress(ns, local, remote) {
  const l = isPlainObject(local) ? local : {};
  const r = isPlainObject(remote) ? remote : {};
  switch (ns) {
    case 'progress-revision':
      return mergeRevision(l, r);
    case 'progress-quiz':
      return mergeQuiz(l, r);
    case 'progress-exercises':
      return mergeExercises(l, r);
    case 'progress-core':
      return mergeCore(l, r);
    case 'profile':
      return {
        ...l,
        ...r,
        firstName: sanitizeStr(r.firstName ?? l.firstName ?? '', 60),
        lastName: sanitizeStr(r.lastName ?? l.lastName ?? '', 60),
        school: sanitizeStr(r.school ?? l.school ?? '', 100),
        phone: sanitizeStr(r.phone ?? l.phone ?? '', 40),
        authProvider: sanitizeStr(r.authProvider ?? l.authProvider ?? '', 20),
      };
    default:
      return r;
  }
}

/**
 * Construit un résumé compact d'un élève pour le tableau de bord Admin (Suivi élèves).
 * Evite de transférer l'intégralité des blobs bruts de tous les élèves à la console Admin.
 */
export function summarizeStudent(studentId, record) {
  const profile = isPlainObject(record?.profile) ? record.profile : {};
  const rev = isPlainObject(record?.['progress-revision']) ? record['progress-revision'] : {};
  const quiz = isPlainObject(record?.['progress-quiz']) ? record['progress-quiz'] : {};
  const exos = isPlainObject(record?.['progress-exercises']) ? record['progress-exercises'] : {};
  const core = isPlainObject(record?.['progress-core']) ? record['progress-core'] : {};

  const chapKeys = new Set([
    ...Object.keys(rev),
    ...Object.keys(quiz),
    ...Object.keys(exos),
  ]);

  let blanksCount = 0;
  let quizAttempts = 0;
  let exercisesDone = 0;
  let lastActiveAt = Number(record?.updatedAt) || 0;
  const chapters = [];

  for (const k of chapKeys) {
    if (!k.includes('::')) continue;
    const [classId, chapterId] = k.split('::');
    const r = rev[k] || {};
    const q = quiz[k] || {};
    const e = exos[k] || {};

    const sheets = isPlainObject(r.sheets) ? Object.values(r.sheets).map((n) => Number(n) || 0) : [];
    const revPct = sheets.length ? Math.min(100, Math.max(...sheets)) : 0;
    const blanks = isPlainObject(r.blanks) ? Object.keys(r.blanks).length : 0;
    const hist = Array.isArray(q.history) ? q.history : [];
    const qBest = hist.length ? Math.max(...hist.map((h) => Number(h.pct) || 0)) : null;
    const qAns = Number(q.answeredPct) || 0;
    const exObj = isPlainObject(e.exercises) ? e.exercises : {};
    const exDone = Object.values(exObj).filter((v) => v && typeof v.evaluated === 'string').length;

    blanksCount += blanks;
    quizAttempts += hist.length;
    exercisesDone += exDone;
    lastActiveAt = Math.max(
      lastActiveAt,
      Number(r.lastActiveAt) || 0,
      Number(q.lastActiveAt) || 0,
      Number(e.lastActiveAt) || 0
    );

    const sticky = isPlainObject(core.sticky?.[k]) ? core.sticky[k] : {};
    chapters.push({
      key: k,
      classId,
      chapterId,
      revPct,
      blanks,
      quizBest: qBest,
      quizAttempts: hist.length,
      quizAnsweredPct: qAns,
      exercisesDone: exDone,
      stickyQuiz: Boolean(sticky.quiz),
      stickyExercises: Boolean(sticky.exercises),
    });
  }

  let cadreMastered = 0;
  if (isPlainObject(core.masteredSkills)) {
    for (const list of Object.values(core.masteredSkills)) {
      if (Array.isArray(list)) cadreMastered += list.length;
    }
  }

  const fullName =
    `${sanitizeStr(profile.firstName || '', 60)} ${sanitizeStr(profile.lastName || '', 60)}`.trim() ||
    sanitizeStr(record?.displayName || profile.displayName || '', 100);
  const email = sanitizeStr(record?.email || profile.email || '', 160);
  const phone = sanitizeStr(record?.phone || profile.phone || '', 40);
  const photoURL = sanitizeStr(record?.photoURL || profile.photoURL || '', 512);
  const authProvider = phone ? 'phone' : (email ? 'google' : 'local');

  return {
    studentId,
    name: fullName || (phone || (email ? email.split('@')[0] : `Élève ${studentId.slice(-5)}`)),
    email,
    phone,
    photoURL,
    authProvider,
    classId: sanitizeStr(profile.classId || '', 60),
    school: sanitizeStr(profile.school || '', 100),
    chaptersCount: chapters.length,
    blanksCount,
    quizAttempts,
    exercisesDone,
    cadreMastered,
    lastActiveAt,
    chapters: chapters.slice(0, 40),
  };
}

/* ── Publications Studio (`overrides`) : fusion par clé + tombstones ─────────
 * Miroir exact de `mathix_frontend::store::merge_overrides` (Rust) :
 *   - Last-Writer-Wins par chemin sur `publishedAt` ;
 *   - égalité stricte : la tombstone `{ deleted: true }` l'emporte, puis le contenu
 *     canonique le plus grand (départage stable, indépendant de l'ordre d'arrivée) ;
 *   - les tombstones de plus de 30 jours sont purgées côté serveur.
 * Deux postes admin qui publient des fichiers différents ne s'écrasent plus.
 */
export const OVERRIDE_TOMBSTONE_TTL_MS = 30 * 24 * 3600 * 1000;

function canonicalStringify(v) {
  if (Array.isArray(v)) return `[${v.map(canonicalStringify).join(',')}]`;
  if (isPlainObject(v)) {
    return `{${Object.keys(v).sort().map((k) => `${JSON.stringify(k)}:${canonicalStringify(v[k])}`).join(',')}}`;
  }
  return JSON.stringify(v);
}

export function isOverrideTombstone(v) {
  return isPlainObject(v) && v.deleted === true;
}

export function mergeOverrides(local, remote, { now = Date.now(), pruneTombstones = true } = {}) {
  const out = safeClone(local);
  for (const [k, rv] of Object.entries(isPlainObject(remote) ? remote : {})) {
    if (FORBIDDEN_KEYS.has(k) || !isPlainObject(rv)) continue;
    const lv = out[k];
    let takeRemote;
    if (!isPlainObject(lv)) {
      takeRemote = true;
    } else {
      const ls = Number(lv.publishedAt) || 0;
      const rs = Number(rv.publishedAt) || 0;
      if (rs !== ls) takeRemote = rs > ls;
      else if (isOverrideTombstone(rv) !== isOverrideTombstone(lv)) takeRemote = isOverrideTombstone(rv);
      else takeRemote = canonicalStringify(rv) > canonicalStringify(lv);
    }
    if (takeRemote) out[k] = rv;
  }
  if (pruneTombstones) {
    for (const [k, v] of Object.entries(out)) {
      if (isOverrideTombstone(v) && now - (Number(v.publishedAt) || 0) > OVERRIDE_TOMBSTONE_TTL_MS) {
        delete out[k];
      }
    }
  }
  return out;
}
