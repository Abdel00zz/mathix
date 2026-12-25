/**
 * api/_store.js — Moteur de persistance multi-niveaux haute scalabilité (100 % Free Tier) :
 *   • Niveau 1 (L1 RAM)   : cache chaud par instance (TTL 15 s sur `platform/public`, 8 s Admin)
 *                           → absorbe les pics de trafic simultanés (0 lecture facturée répétée).
 *   • Niveau 2 (Redis)    : Upstash Redis / Vercel KV (compteurs atomiques O(1) `rev`/`pub_rev`,
 *                           résumés `students_meta`, anti-force-brute et révocation JTI distribués).
 *   • Niveau 3 (Firestore): Cloud Firestore Standard (`mathix-5a799`, Spark gratuit) :
 *                           - `platform/public`      (1 doc unique : overrides + config + pubRev)
 *                           - `platform_admin/state` (1 doc consolidé : adminAuth, users, history, events)
 *                           - `students/{uid}`       (1 doc CRDT par élève connecté via Google Auth)
 */

import { createHash } from 'node:crypto';
import {
  STUDENT_NS,
  VALID_NS,
  isPlainObject,
  isValidKey,
  isValidStudentId,
  mergeOverrides,
  mergeProgress,
  sanitizeStr,
  summarizeStudent,
} from './_crdt.js';
import {
  fsCreateDoc,
  fsDeleteDoc,
  fsGetDoc,
  fsQueryStudentSummaries,
  fsQueryStudentsFull,
  fsSetDoc,
  getFirebaseProjectId,
  isFirestoreConfigured,
  isServiceAccountConfigured,
} from './_firebase.js';

export { VALID_NS, isValidKey, isValidStudentId };

function getKvConfig() {
  const url = (process.env.UPSTASH_REDIS_REST_URL || process.env.KV_REST_API_URL || '').replace(/\/+$/, '');
  const token = process.env.UPSTASH_REDIS_REST_TOKEN || process.env.KV_REST_API_TOKEN || '';
  return { url, token, enabled: Boolean(url && token) };
}

export function getPersistenceMode() {
  const kv = getKvConfig().enabled;
  const fsOk = isFirestoreConfigured();
  const saOk = isServiceAccountConfigured();
  if (kv && fsOk) return 'firestore+redis';
  if (fsOk) return saOk ? 'firestore' : 'firestore-user+memory';
  if (kv) return 'redis';
  return 'memory';
}

export const persistenceMode = getPersistenceMode();

const P = 'mathix:v2:';
const K_REV = `${P}rev`;
const K_PUB_REV = `${P}pub_rev`;
const K_EVENTS = `${P}events`;
const K_STUDENTS_META = `${P}students_meta`;
const K_ST_REV = `${P}st_rev`;
const K_STUDENT_ACCOUNTS = `${P}student_accounts`;
const K_ACCOUNTS = `${P}accounts`;
const K_TOKEN_SECRET = `${P}token_secret`;

const MAX_EVENTS = 200;
const MAX_BODY_BYTES = 2 * 1024 * 1024;
const PUBLIC_CACHE_TTL_MS = 2_000;
const ADMIN_SUMMARIES_TTL_MS = 8_000;

const mem = globalThis.__MATHIX_CLOUD_DB || (globalThis.__MATHIX_CLOUD_DB = {
  rev: 1,
  pubRev: 1,
  namespaces: {
    users: [],
    overrides: {},
    config: {},
    history: {},
    'progress-core': {},
    'progress-quiz': {},
    'progress-exercises': {},
    'progress-revision': {},
    profile: {},
  },
  students: {},
  studentsMeta: {},
  stRev: {},
  events: [],
  studentAccounts: {},
  tokenSecret: null,
  publicDocCache: { data: null, fetchedAt: 0 },
  adminStateCache: { data: null, fetchedAt: 0 },
  fsSummariesCache: { list: null, fetchedAt: 0 },
});

async function kvPipeline(commands) {
  const { url, token } = getKvConfig();
  const res = await fetch(`${url}/pipeline`, {
    method: 'POST',
    headers: {
      Authorization: `Bearer ${token}`,
      'Content-Type': 'application/json',
    },
    body: JSON.stringify(commands),
  });
  if (!res.ok) {
    throw new Error(`Redis REST HTTP ${res.status}`);
  }
  const rows = await res.json();
  if (!Array.isArray(rows)) throw new Error('Redis REST invalid pipeline response');
  return rows.map((r) => {
    if (r && r.error) throw new Error(`Redis error: ${r.error}`);
    return r?.result ?? null;
  });
}

export async function kvCmd(cmd) {
  const [result] = await kvPipeline([cmd]);
  return result;
}

function safeJsonParse(raw, fallback) {
  if (raw === null || raw === undefined || raw === '') return fallback;
  if (typeof raw !== 'string') return raw;
  try {
    return JSON.parse(raw);
  } catch {
    return fallback;
  }
}

/* ── Helpers Firestore L1-cachés (zéro gaspillage de lectures Spark) ────── */

async function readFirestorePublicDoc({ force = false } = {}) {
  if (!isFirestoreConfigured()) return null;
  const now = Date.now();
  if (!force && mem.publicDocCache.data && now - mem.publicDocCache.fetchedAt < PUBLIC_CACHE_TTL_MS) {
    return mem.publicDocCache.data;
  }
  try {
    const doc = await fsGetDoc('platform/public');
    const exists = Boolean(doc);
    const normalized = {
      exists,
      pubRev: exists ? Math.max(1, Number(doc?.pubRev) || 1) : 0,
      updatedAt: Number(doc?.updatedAt) || 0,
      overrides: isPlainObject(doc?.overrides) ? doc.overrides : {},
      config: isPlainObject(doc?.config) ? doc.config : {},
    };
    mem.publicDocCache = { data: normalized, fetchedAt: now };
    if (normalized.pubRev > 0) {
      mem.pubRev = Math.max(mem.pubRev, normalized.pubRev);
    }
    if (exists && !getKvConfig().enabled) {
      mem.namespaces.overrides = normalized.overrides;
      mem.namespaces.config = normalized.config;
    }
    return normalized;
  } catch {
    return mem.publicDocCache.data || null;
  }
}

async function writeFirestorePublicDoc({ overrides, config, pubRev }) {
  if (!isServiceAccountConfigured()) return false;
  const payload = {
    pubRev: Math.max(1, Math.trunc(Number(pubRev) || 1)),
    updatedAt: Math.trunc(Date.now()),
    overrides: isPlainObject(overrides) ? overrides : {},
    config: isPlainObject(config) ? config : {},
  };
  await fsSetDoc('platform/public', payload);
  mem.publicDocCache = { data: { exists: true, ...payload }, fetchedAt: Date.now() };
  return true;
}

async function readFirestoreAdminState({ force = false } = {}) {
  if (!isServiceAccountConfigured()) return null;
  const now = Date.now();
  if (!force && mem.adminStateCache.data && now - mem.adminStateCache.fetchedAt < ADMIN_SUMMARIES_TTL_MS) {
    return mem.adminStateCache.data;
  }
  try {
    const doc = await fsGetDoc('platform_admin/state');
    const state = doc || {};
    mem.adminStateCache = { data: state, fetchedAt: now };
    return state;
  } catch {
    return mem.adminStateCache.data || null;
  }
}

async function patchFirestoreAdminState(fields) {
  if (!isServiceAccountConfigured()) return false;
  const keys = Object.keys(fields);
  if (!keys.length) return false;
  const saved = await fsSetDoc('platform_admin/state', fields, { mergeFields: keys });
  mem.adminStateCache = {
    data: { ...(mem.adminStateCache.data || {}), ...(saved || fields) },
    fetchedAt: Date.now(),
  };
  return true;
}

/* ── Santé globale (Firestore + Redis) ───────────────────────────────────── */

export async function pingStore() {
  const t0 = Date.now();
  const kvOn = getKvConfig().enabled;
  const fsOn = isFirestoreConfigured();
  const saOn = isServiceAccountConfigured();
  let redisOk = null;
  let firestoreOk = null;
  let rev = mem.rev;
  let pubRev = mem.pubRev;

  if (kvOn) {
    try {
      const [pong, revRaw, pubRevRaw] = await kvPipeline([
        ['PING'],
        ['GET', K_REV],
        ['GET', K_PUB_REV],
      ]);
      redisOk = pong === 'PONG' || Boolean(pong);
      rev = Math.max(rev, Number(revRaw) || 1);
      pubRev = Math.max(pubRev, Number(pubRevRaw) || 1);
    } catch {
      redisOk = false;
    }
  }

  if (fsOn) {
    const pubDoc = await readFirestorePublicDoc({ force: false });
    firestoreOk = pubDoc !== null;
    if (pubDoc?.pubRev) pubRev = Math.max(pubRev, pubDoc.pubRev);
  }

  const ok = (redisOk !== false) && (firestoreOk !== false);
  return {
    ok,
    persistence: getPersistenceMode(),
    projectId: getFirebaseProjectId(),
    firestore: fsOn ? (saOn ? 'rw-admin' : 'direct-client+user-jwt') : 'off',
    firestoreReachable: firestoreOk,
    redis: kvOn ? (redisOk ? 'connected' : 'degraded') : 'off',
    rev,
    pubRev,
    latencyMs: Date.now() - t0,
  };
}

/* ── Comptes élèves (téléphone + mot de passe) ─────────────────────────────
 * Un document par compte : `student_accounts/{studentId}`, créé seulement s'il n'existe pas.
 * L'ancien stockage rangeait tous les comptes dans un champ de `platform_admin/state`, relu puis
 * réécrit en entier : deux inscriptions simultanées en perdaient une. On le lit encore, et un
 * compte retrouvé là passe dans son propre document à la première modification.
 * Une panne de lecture ou d'écriture remonte toujours : « compte introuvable » doit être vrai.
 */

const accountPath = (studentId) => `student_accounts/${studentId}`;
export const studentIdOfPhone = (phone) =>
  `st-p-${createHash('sha256').update(phone).digest('hex').slice(0, 16)}`;

async function legacyAccounts() {
  if (isServiceAccountConfigured()) {
    const state = await fsGetDoc('platform_admin/state');
    return isPlainObject(state?.studentAccounts) ? state.studentAccounts : {};
  }
  if (getKvConfig().enabled) return safeJsonParse(await kvCmd(['GET', K_STUDENT_ACCOUNTS]), {}) || {};
  return {};
}

async function readAccount(studentId) {
  if (isServiceAccountConfigured()) return fsGetDoc(accountPath(studentId));
  if (getKvConfig().enabled) return safeJsonParse(await kvCmd(['HGET', K_ACCOUNTS, studentId]), null);
  return mem.studentAccounts[studentId] || null;
}

async function writeAccount(record) {
  const id = record.studentId;
  if (isServiceAccountConfigured()) await fsSetDoc(accountPath(id), record);
  else if (getKvConfig().enabled) await kvCmd(['HSET', K_ACCOUNTS, id, JSON.stringify(record)]);
  else mem.studentAccounts[id] = record;
  return record;
}

/** Cherche un compte par ses écritures possibles du numéro (la forme actuelle d'abord). */
export async function findStudentAccount(phones) {
  for (const phone of phones) {
    const found = await readAccount(studentIdOfPhone(phone));
    if (found) return found;
  }
  const old = await legacyAccounts();
  for (const phone of phones) if (isPlainObject(old[phone])) return old[phone];
  return null;
}

export async function getStudentAccountById(studentId) {
  if (!/^st-p-[0-9a-f]{16}$/.test(String(studentId || ''))) return null;
  const found = await readAccount(studentId);
  if (found) return found;
  return Object.values(await legacyAccounts()).find((rec) => rec?.studentId === studentId) || null;
}

/** Crée le compte ; `ok: false` seulement si le numéro en a déjà un. */
export async function createStudentAccount(record) {
  const { studentId, phone } = record;
  let created;
  if (isServiceAccountConfigured()) created = await fsCreateDoc(accountPath(studentId), record);
  else if (getKvConfig().enabled) created = Number(await kvCmd(['HSETNX', K_ACCOUNTS, studentId, JSON.stringify(record)])) === 1;
  else {
    created = !mem.studentAccounts[studentId];
    if (created) mem.studentAccounts[studentId] = record;
  }
  if (!created) return { ok: false };

  // Le compte existe : le dossier et l'annuaire se complètent aussi à la première synchronisation.
  const name = `${record.firstName} ${record.lastName}`.trim();
  await mergeStudentSync(
    studentId,
    { profile: { firstName: record.firstName, lastName: record.lastName, phone, authProvider: 'phone',
      ...(record.classId ? { classId: record.classId } : {}) } },
    [],
    { phoneUser: { uid: studentId, phone, firstName: record.firstName, lastName: record.lastName, name } }
  ).catch(() => {});
  await patchUsers((list) => {
    const entry = {
      id: studentId, name: name || phone, phone, classId: record.classId || '', role: 'student',
      status: 'approved', authProvider: 'phone', createdAt: record.createdAt,
    };
    const idx = list.findIndex((u) => u && (u.id === studentId || u.phone === phone));
    if (idx >= 0) list[idx] = { ...list[idx], ...entry };
    else list.unshift(entry);
  }).catch(() => {});
  return { ok: true };
}

/** Modifie l'annuaire à partir d'une lecture fraîche ; une lecture ratée n'écrit rien. */
async function patchUsers(change) {
  const fresh = isServiceAccountConfigured()
    ? (await fsGetDoc('platform_admin/state'))?.users
    : await getNamespace('users');
  const list = Array.isArray(fresh) ? [...fresh] : [];
  change(list);
  await setNamespaceValue('users', list, { bumpPubRev: false });
}

async function deleteStudentAccount(studentId) {
  const account = await getStudentAccountById(studentId);
  if (!account) return;
  if (isServiceAccountConfigured()) {
    await fsDeleteDoc(accountPath(studentId));
    // Un champ cité dans le masque et absent des données est effacé, sans toucher aux autres.
    await fsSetDoc('platform_admin/state', {}, { mergeFields: [`studentAccounts.\`${account.phone}\``] });
  } else if (getKvConfig().enabled) {
    await kvCmd(['HDEL', K_ACCOUNTS, studentId]);
    const old = await legacyAccounts();
    if (old[account.phone]) {
      delete old[account.phone];
      await kvCmd(['SET', K_STUDENT_ACCOUNTS, JSON.stringify(old)]);
    }
  } else delete mem.studentAccounts[studentId];
}

export async function getOrCreateTokenSecret(generatorFn) {
  if (getKvConfig().enabled) {
    const existing = await kvCmd(['GET', K_TOKEN_SECRET]);
    if (existing && typeof existing === 'string' && existing.length >= 32) {
      return existing;
    }
    const candidate = generatorFn();
    await kvCmd(['SET', K_TOKEN_SECRET, candidate, 'NX']);
    const finalVal = await kvCmd(['GET', K_TOKEN_SECRET]);
    return typeof finalVal === 'string' && finalVal.length >= 32 ? finalVal : candidate;
  }
  if (isServiceAccountConfigured()) {
    if (mem.tokenSecret) return mem.tokenSecret;
    // Lecture directe : une panne remonte. En créer une autre fermerait toutes les sessions.
    const st = await fsGetDoc('platform_admin/state');
    if (typeof st?.tokenSecret === 'string' && st.tokenSecret.length >= 32) {
      mem.tokenSecret = st.tokenSecret;
      return st.tokenSecret;
    }
    const candidate = generatorFn();
    await patchFirestoreAdminState({ tokenSecret: candidate });
    mem.tokenSecret = candidate;
    return candidate;
  }
  if (!mem.tokenSecret) mem.tokenSecret = generatorFn();
  return mem.tokenSecret;
}

/** Remplace la clé de signature persistée (rotation forcée d'une clé compromise). */
export async function rotateTokenSecret(nextSecret) {
  if (getKvConfig().enabled) {
    await kvCmd(['SET', K_TOKEN_SECRET, nextSecret]);
  } else if (isServiceAccountConfigured()) {
    await patchFirestoreAdminState({ tokenSecret: nextSecret }).catch(() => {});
  }
  mem.tokenSecret = nextSecret;
  return nextSecret;
}

export async function revokeDistributedJti(jti, expMs) {
  if (!getKvConfig().enabled || !jti) return;
  const ttlSec = Math.max(1, Math.ceil((expMs - Date.now()) / 1000));
  if (ttlSec <= 0) return;
  await kvCmd(['SET', `${P}revoked:${jti}`, '1', 'EX', ttlSec]).catch(() => {});
}

export async function isDistributedJtiRevoked(jti) {
  if (!getKvConfig().enabled || !jti) return false;
  try {
    const v = await kvCmd(['GET', `${P}revoked:${jti}`]);
    return v === '1' || v === 1;
  } catch {
    return false;
  }
}

/* ── Événements temps réel ───────────────────────────────────────────────── */

export async function listEvents(limit = 120) {
  const n = Math.min(MAX_EVENTS, Math.max(1, Number(limit) || 120));
  if (getKvConfig().enabled) {
    const items = await kvCmd(['LRANGE', K_EVENTS, 0, n - 1]);
    if (Array.isArray(items)) {
      return items.map((s) => safeJsonParse(s, null)).filter(Boolean);
    }
  }
  if (isServiceAccountConfigured()) {
    const st = await readFirestoreAdminState({ force: false });
    if (Array.isArray(st?.events)) return st.events.slice(0, n);
  }
  return mem.events.slice(0, n);
}

export async function appendEvents(list = []) {
  const clean = [];
  for (const item of list.slice(0, 25)) {
    const message = sanitizeStr(item?.message || '', 240);
    if (!message) continue;
    clean.push({
      id: sanitizeStr(item?.id || '', 64) || `e-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
      at: Number(item?.at) || Date.now(),
      type: sanitizeStr(item?.type || 'sync', 40) || 'sync',
      message,
      actor: sanitizeStr(item?.actor || 'client', 24) || 'client',
    });
  }
  if (!clean.length) return 0;

  for (const ev of clean) mem.events.unshift(ev);
  if (mem.events.length > MAX_EVENTS) mem.events.length = MAX_EVENTS;
  mem.rev += 1;

  if (getKvConfig().enabled) {
    await kvPipeline([
      ['LPUSH', K_EVENTS, ...clean.map((e) => JSON.stringify(e))],
      ['LTRIM', K_EVENTS, 0, MAX_EVENTS - 1],
      ['INCR', K_REV],
    ]).catch(() => {});
  } else if (isServiceAccountConfigured()) {
    const st = await readFirestoreAdminState({ force: false });
    const prev = Array.isArray(st?.events) ? st.events : [];
    const merged = [...clean, ...prev].slice(0, MAX_EVENTS);
    await patchFirestoreAdminState({ events: merged, rev: (Number(st?.rev) || 1) + 1 }).catch(() => {});
  }

  return clean.length;
}

export async function appendEvent(type, message, actor = 'client') {
  return (await appendEvents([{ type, message, actor }])) > 0;
}

/* ── Namespaces globaux (/api/store/:ns) ─────────────────────────────────── */

function defaultForNs(ns) {
  return ns === 'users' ? [] : {};
}

export async function getNamespace(ns) {
  if (!VALID_NS.has(ns)) return {};
  const kvOn = getKvConfig().enabled;
  if ((ns === 'overrides' || ns === 'config') && isFirestoreConfigured()) {
    const pub = await readFirestorePublicDoc({ force: false });
    if (pub?.exists && (!kvOn || isServiceAccountConfigured())) {
      if (pub[ns] !== undefined) return pub[ns];
    }
  }
  if (kvOn) {
    const raw = await kvCmd(['GET', `${P}ns:${ns}`]);
    return safeJsonParse(raw, defaultForNs(ns));
  }
  if (isServiceAccountConfigured() && (ns === 'users' || ns === 'history')) {
    const st = await readFirestoreAdminState({ force: false });
    if (st && st[ns] !== undefined) return st[ns];
  }
  const v = mem.namespaces[ns];
  return v !== undefined ? v : defaultForNs(ns);
}

export async function setNamespaceValue(ns, value, { bumpPubRev = false } = {}) {
  if (!VALID_NS.has(ns)) return false;
  mem.namespaces[ns] = value;
  mem.rev += 1;
  if (bumpPubRev) mem.pubRev += 1;

  let nextPubRev = mem.pubRev;
  if (getKvConfig().enabled) {
    const cmds = [
      ['SET', `${P}ns:${ns}`, JSON.stringify(value)],
      ['INCR', K_REV],
    ];
    if (bumpPubRev) cmds.push(['INCR', K_PUB_REV]);
    const r = await kvPipeline(cmds);
    if (bumpPubRev && r[2]) nextPubRev = Number(r[2]) || nextPubRev;
  }

  if (isServiceAccountConfigured()) {
    if (ns === 'overrides' || ns === 'config') {
      const curPub = (await readFirestorePublicDoc({ force: false })) || {
        overrides: mem.namespaces.overrides,
        config: mem.namespaces.config,
        pubRev: nextPubRev,
      };
      await writeFirestorePublicDoc({
        overrides: ns === 'overrides' ? value : curPub.overrides,
        config: ns === 'config' ? value : curPub.config,
        pubRev: bumpPubRev ? Math.max(nextPubRev, (curPub.pubRev || 1) + 1) : curPub.pubRev,
      }).catch(() => {});
    } else if (ns === 'users' || ns === 'history') {
      await patchFirestoreAdminState({ [ns]: value, rev: mem.rev }).catch(() => {});
    }
  }
  return true;
}

/* ── Stockage Élève : Firestore direct (`students/{uid}`) + Redis hot meta ─ */

function fromFirestoreStudentDoc(doc) {
  if (!doc) return null;
  return {
    uid: doc.uid || '',
    email: doc.email || '',
    phone: doc.phone || '',
    authProvider: doc.authProvider || (doc.phone ? 'phone' : (doc.email ? 'google' : 'local')),
    displayName: doc.displayName || '',
    photoURL: doc.photoURL || '',
    stRev: Number(doc.stRev) || 0,
    resetAt: Number(doc.resetAt) || 0,
    updatedAt: Number(doc.updatedAt) || 0,
    profile: isPlainObject(doc.profile) ? doc.profile : {},
    'progress-revision': isPlainObject(doc.progressRevision) ? doc.progressRevision : {},
    'progress-quiz': isPlainObject(doc.progressQuiz) ? doc.progressQuiz : {},
    'progress-exercises': isPlainObject(doc.progressExercises) ? doc.progressExercises : {},
    'progress-core': isPlainObject(doc.progressCore) ? doc.progressCore : {},
  };
}

/** Plafond des cartes imposé par `firestore.rules` : on garde les entrées les plus récentes. */
function capMap(obj, max) {
  if (!isPlainObject(obj)) return {};
  const entries = Object.entries(obj);
  if (entries.length <= max) return obj;
  const recency = (v, depth = 0) => {
    if (!isPlainObject(v)) return 0;
    let best = Number(v.lastActiveAt) || Number(v.updatedAt) || 0;
    if (depth < 2) for (const c of Object.values(v)) if (isPlainObject(c)) best = Math.max(best, recency(c, depth + 1));
    return best;
  };
  return Object.fromEntries(entries.sort((a, b) => recency(b[1]) - recency(a[1])).slice(0, max));
}

function toFirestoreStudentDoc(uid, rec, summary) {
  return {
    uid,
    email: sanitizeStr(rec.email || '', 160),
    phone: sanitizeStr(rec.phone || '', 40),
    authProvider: sanitizeStr(rec.authProvider || (rec.phone ? 'phone' : (rec.email ? 'google' : 'local')), 20),
    displayName: sanitizeStr(rec.displayName || '', 120),
    photoURL: sanitizeStr(rec.photoURL || '', 512),
    stRev: Number(rec.stRev) || 1,
    resetAt: Number(rec.resetAt) || 0,
    updatedAt: Number(rec.updatedAt) || Date.now(),
    profile: capMap(rec.profile, 20),
    progressRevision: capMap(rec['progress-revision'], 120),
    progressQuiz: capMap(rec['progress-quiz'], 120),
    progressExercises: capMap(rec['progress-exercises'], 120),
    progressCore: capMap(rec['progress-core'], 20),
    summary: capMap(summary, 25),
  };
}

async function getStudentRecord(studentId, fbUser = null, phoneUser = null) {
  const authActor = fbUser || phoneUser;
  const effectiveUid = authActor?.uid || studentId || '';
  const empty = {
    uid: effectiveUid,
    email: fbUser?.email || '',
    phone: phoneUser?.phone || '',
    authProvider: phoneUser?.phone ? 'phone' : (fbUser?.uid ? 'google' : 'local'),
    displayName: authActor?.name || '',
    photoURL: fbUser?.picture || '',
    stRev: 0,
    resetAt: 0,
    updatedAt: 0,
    profile: {},
    'progress-revision': {},
    'progress-quiz': {},
    'progress-exercises': {},
    'progress-core': {},
  };

  // Une lecture ratée remonte : repartir d'un dossier vide effacerait celui de l'élève.
  if (fbUser?.uid && isFirestoreConfigured()) {
    const parsed = fromFirestoreStudentDoc(await fsGetDoc(`students/${fbUser.uid}`, { userToken: fbUser.rawToken }));
    if (parsed) {
      return {
        ...empty,
        ...parsed,
        email: fbUser.email || parsed.email,
        displayName: fbUser.name || parsed.displayName,
        photoURL: fbUser.picture || parsed.photoURL,
      };
    }
  } else if (phoneUser?.uid && isServiceAccountConfigured()) {
    const parsed = fromFirestoreStudentDoc(await fsGetDoc(`students/${phoneUser.uid}`));
    if (parsed) {
      return {
        ...empty,
        ...parsed,
        phone: phoneUser.phone || parsed.phone,
        authProvider: 'phone',
        displayName: phoneUser.name || parsed.displayName,
      };
    }
  }

  if (!isValidStudentId(effectiveUid)) return empty;
  if (getKvConfig().enabled) {
    const raw = await kvCmd(['GET', `${P}st:${effectiveUid}`]);
    return { ...empty, ...safeJsonParse(raw, {}) };
  }
  return mem.students[effectiveUid] ? { ...empty, ...mem.students[effectiveUid] } : empty;
}

export async function mergeStudentSync(studentId, namespaces = {}, events = [], { fbUser = null, phoneUser = null, reset = false, resetAt = null } = {}) {
  const authActor = fbUser || phoneUser;
  const effectiveId = authActor?.uid || studentId;
  if (!fbUser?.uid && !isValidStudentId(effectiveId)) {
    throw new Error('Identifiant élève invalide');
  }

  const current = await getStudentRecord(effectiveId, fbUser, phoneUser);
  const now = Date.now();
  const nextStRev = (Number(current.stRev) || Number(mem.stRev[effectiveId]) || 0) + 1;
  const nextPhone = phoneUser?.phone || current.phone || '';
  const nextProvider = nextPhone ? 'phone' : (fbUser?.uid ? 'google' : (current.authProvider || 'local'));

  const next = reset
    ? {
        ...current,
        uid: effectiveId,
        email: fbUser?.email || current.email || '',
        phone: nextPhone,
        authProvider: nextProvider,
        displayName: authActor?.name || current.displayName || '',
        photoURL: fbUser?.picture || current.photoURL || '',
        stRev: nextStRev,
        resetAt: now,
        updatedAt: now,
        profile: isPlainObject(namespaces?.profile)
          ? mergeProgress('profile', current.profile, namespaces.profile)
          : current.profile,
        'progress-revision': {},
        'progress-quiz': {},
        'progress-exercises': {},
        'progress-core': {},
      }
    : {
        ...current,
        uid: effectiveId,
        email: fbUser?.email || current.email || '',
        phone: nextPhone,
        authProvider: nextProvider,
        displayName: authActor?.name || current.displayName || '',
        photoURL: fbUser?.picture || current.photoURL || '',
        stRev: nextStRev,
        updatedAt: now,
      };

  let updated = reset ? 4 : 0;
  if (!reset && isPlainObject(namespaces)) {
    // Appareil synchronisé avant une remise à zéro faite ailleurs : il ne la défait pas.
    const stale = Number.isFinite(resetAt) && resetAt < (Number(current.resetAt) || 0);
    for (const [ns, val] of Object.entries(namespaces)) {
      if (!STUDENT_NS.has(ns) || !isPlainObject(val) || (stale && ns !== 'profile')) continue;
      next[ns] = mergeProgress(ns, current[ns], val);
      updated += 1;
    }
  }

  // Enrichit automatiquement le prénom/nom/téléphone depuis le compte connecté
  if (phoneUser && isPlainObject(next.profile)) {
    next.profile = {
      ...next.profile,
      firstName: next.profile.firstName || sanitizeStr(phoneUser.firstName || '', 60),
      lastName: next.profile.lastName || sanitizeStr(phoneUser.lastName || '', 60),
      phone: phoneUser.phone || next.profile.phone || '',
      authProvider: 'phone',
    };
  } else if (fbUser?.name && isPlainObject(next.profile) && !next.profile.firstName && !next.profile.lastName) {
    const parts = fbUser.name.trim().split(/\s+/);
    next.profile = {
      ...next.profile,
      firstName: sanitizeStr(parts[0] || '', 60),
      lastName: sanitizeStr(parts.slice(1).join(' ') || '', 60),
    };
  }

  const summary = summarizeStudent(effectiveId, next);

  // 1. Écriture directe dans Cloud Firestore pour les élèves authentifiés (Google ou Téléphone via Admin SDK)
  if (fbUser?.uid && isFirestoreConfigured()) {
    const fsPayload = toFirestoreStudentDoc(fbUser.uid, next, summary);
    if (!isServiceAccountConfigured()) {
      // Écriture avec le jeton de l'élève : `firestore.rules` (isValidStudent) s'applique
      // et refuse tout champ hors liste — `phone` / `authProvider` faisaient échouer
      // chaque synchronisation des comptes Google (PERMISSION_DENIED → 500 en boucle).
      delete fsPayload.phone;
      delete fsPayload.authProvider;
    }
    await fsSetDoc(`students/${fbUser.uid}`, fsPayload, { userToken: fbUser.rawToken });
    mem.fsSummariesCache.fetchedAt = 0;
  } else if (phoneUser?.uid && isServiceAccountConfigured()) {
    // Pas de `.catch` muet : un échec remonte au client, qui garde l'envoi en file.
    const fsPayload = toFirestoreStudentDoc(phoneUser.uid, next, summary);
    await fsSetDoc(`students/${phoneUser.uid}`, fsPayload);
    mem.fsSummariesCache.fetchedAt = 0;
  }

  // 2. Mise à jour du cache chaud Redis / mémoire pour lecture O(1) côté Admin
  const cleanEvents = [];
  if (Array.isArray(events)) {
    for (const ev of events.slice(0, 15)) {
      const msg = sanitizeStr(ev?.message || '', 240);
      if (!msg) continue;
      cleanEvents.push({
        id: sanitizeStr(ev?.id || '', 64) || `e-${now}-${Math.random().toString(36).slice(2, 7)}`,
        at: Number(ev?.at) || now,
        type: sanitizeStr(ev?.type || 'eleve', 40) || 'eleve',
        message: msg,
        actor: 'eleve',
      });
    }
  }

  mem.students[effectiveId] = next;
  mem.studentsMeta[effectiveId] = summary;
  mem.stRev[effectiveId] = nextStRev;
  mem.rev += 1;
  for (const ev of cleanEvents) mem.events.unshift(ev);
  if (mem.events.length > MAX_EVENTS) mem.events.length = MAX_EVENTS;

  let pubRev = mem.pubRev;
  if (getKvConfig().enabled) {
    const cmds = [
      ['HSET', K_STUDENTS_META, effectiveId, JSON.stringify(summary)],
      ['HSET', K_ST_REV, effectiveId, String(nextStRev)],
      ['INCR', K_REV],
      ['GET', K_PUB_REV],
    ];
    if (!fbUser?.uid) {
      cmds.unshift(['SET', `${P}st:${effectiveId}`, JSON.stringify(next)]);
    }
    if (cleanEvents.length) {
      cmds.push(['LPUSH', K_EVENTS, ...cleanEvents.map((e) => JSON.stringify(e))]);
      cmds.push(['LTRIM', K_EVENTS, 0, MAX_EVENTS - 1]);
    }
    const res = await kvPipeline(cmds);
    const pubIdx = fbUser?.uid ? 3 : 4;
    pubRev = Number(res[pubIdx]) || pubRev;
  } else if (isFirestoreConfigured()) {
    const pubDoc = await readFirestorePublicDoc({ force: false });
    if (pubDoc?.pubRev) pubRev = Math.max(pubRev, pubDoc.pubRev);
    if (cleanEvents.length && isServiceAccountConfigured()) {
      await appendEvents(cleanEvents).catch(() => {});
    }
  }

  return {
    updated,
    rev: mem.rev,
    pubRev,
    stRev: nextStRev,
    student: next,
  };
}

export async function getStudentSyncSnapshot(studentId, { sincePub = 0, sinceSt = 0, fbUser = null, phoneUser = null } = {}) {
  const authActor = fbUser || phoneUser;
  const effectiveId = authActor?.uid || studentId;
  const validSt = Boolean(authActor?.uid) || isValidStudentId(effectiveId);

  // Étape 1 : vérification ultra-rapide O(1) via Redis ou cache L1 (0 lecture Firestore si à jour)
  let pubRev = mem.pubRev;
  let stRev = validSt ? (mem.stRev[effectiveId] || 0) : 0;

  if (getKvConfig().enabled) {
    const checkCmds = [['GET', K_PUB_REV]];
    if (validSt) checkCmds.push(['HGET', K_ST_REV, effectiveId]);
    const checkRes = await kvPipeline(checkCmds);
    pubRev = Math.max(pubRev, Number(checkRes[0]) || 1);
    if (validSt && checkRes[1] !== null) {
      stRev = Math.max(stRev, Number(checkRes[1]) || 0);
    }
  } else if (isFirestoreConfigured()) {
    const pubDoc = await readFirestorePublicDoc({ force: false });
    if (pubDoc?.pubRev) pubRev = Math.max(pubRev, pubDoc.pubRev);
  }

  // Si l'élève authentifié se connecte sur un nouvel appareil (sinceSt === 0) ou si pubRev a avancé, on charge Firestore
  const needsFirestoreStudent = Boolean(
    ((fbUser?.uid && isFirestoreConfigured()) || (phoneUser?.uid && isServiceAccountConfigured()))
    && (sinceSt === 0 || stRev > sinceSt)
  );

  if (!needsFirestoreStudent && sincePub > 0 && pubRev <= sincePub && stRev <= sinceSt) {
    return { changed: false, rev: pubRev, stRev, syncedAt: Date.now() };
  }

  // Étape 2 : lecture groupée (réconcilie Redis et Firestore `platform/public` selon `pubRev`)
  let overrides = mem.namespaces.overrides || {};
  let config = mem.namespaces.config || {};
  let student = null;
  let kvPubRev = 0;

  if (getKvConfig().enabled) {
    const [ovRaw, cfgRaw, pubRevRaw] = await kvPipeline([
      ['GET', `${P}ns:overrides`],
      ['GET', `${P}ns:config`],
      ['GET', K_PUB_REV],
    ]);
    overrides = safeJsonParse(ovRaw, {});
    config = safeJsonParse(cfgRaw, {});
    kvPubRev = Number(pubRevRaw) || 0;
    pubRev = Math.max(pubRev, kvPubRev);
  }

  if (isFirestoreConfigured()) {
    const pubDoc = await readFirestorePublicDoc({ force: sincePub === 0 });
    if (pubDoc?.exists && (pubDoc.pubRev >= kvPubRev || !getKvConfig().enabled)) {
      overrides = pubDoc.overrides;
      config = pubDoc.config;
      pubRev = Math.max(pubRev, pubDoc.pubRev);
    }
  }

  if ((fbUser?.uid && isFirestoreConfigured()) || (phoneUser?.uid && isServiceAccountConfigured())) {
    const rec = await getStudentRecord(effectiveId, fbUser, phoneUser);
    stRev = Math.max(stRev, Number(rec?.stRev) || 0);
    if (sincePub > 0 && pubRev <= sincePub && stRev <= sinceSt && sinceSt > 0) {
      return { changed: false, rev: pubRev, stRev, syncedAt: Date.now() };
    }
    student = rec;
  } else if (validSt) {
    if (getKvConfig().enabled) {
      const raw = await kvCmd(['GET', `${P}st:${effectiveId}`]);
      student = safeJsonParse(raw, null);
    } else {
      student = mem.students[effectiveId] || null;
    }
  }

  return {
    changed: true,
    rev: pubRev,
    stRev,
    overrides,
    config,
    student,
    syncedAt: Date.now(),
  };
}

/* ── Synchronisation Admin (Firestore + Redis unifiés) ───────────────────── */

export async function getAdminSyncSnapshot({ since = 0 } = {}) {
  let rev = mem.rev;
  if (getKvConfig().enabled) {
    const revRaw = await kvCmd(['GET', K_REV]);
    rev = Math.max(rev, Number(revRaw) || 1);
    if (since > 0 && rev <= since) {
      return { changed: false, rev, syncedAt: Date.now() };
    }
  } else if (isServiceAccountConfigured()) {
    const st = await readFirestoreAdminState({ force: false });
    if (st?.rev) rev = Math.max(rev, Number(st.rev) || 1);
    if (since > 0 && rev <= since) {
      return { changed: false, rev, syncedAt: Date.now() };
    }
  } else if (since > 0 && mem.rev <= since) {
    return { changed: false, rev: mem.rev, pubRev: mem.pubRev, syncedAt: Date.now() };
  }

  let pubRev = mem.pubRev;
  let overrides = mem.namespaces.overrides || {};
  let config = mem.namespaces.config || {};
  let users = Array.isArray(mem.namespaces.users) ? mem.namespaces.users : [];
  let history = mem.namespaces.history || {};
  let events = mem.events.slice(0, 120);
  const summaryById = new Map();

  for (const [sid, sum] of Object.entries(mem.studentsMeta)) {
    if (sum) summaryById.set(sid, sum);
  }

  if (getKvConfig().enabled) {
    const [pubRevRaw, ovRaw, cfgRaw, usrRaw, histRaw, evList, stMetaRaw] = await kvPipeline([
      ['GET', K_PUB_REV],
      ['GET', `${P}ns:overrides`],
      ['GET', `${P}ns:config`],
      ['GET', `${P}ns:users`],
      ['GET', `${P}ns:history`],
      ['LRANGE', K_EVENTS, 0, 119],
      ['HGETALL', K_STUDENTS_META],
    ]);
    pubRev = Math.max(pubRev, Number(pubRevRaw) || 1);
    overrides = safeJsonParse(ovRaw, overrides);
    config = safeJsonParse(cfgRaw, config);
    users = safeJsonParse(usrRaw, users);
    history = safeJsonParse(histRaw, history);
    if (Array.isArray(evList)) {
      events = evList.map((s) => safeJsonParse(s, null)).filter(Boolean);
    }
    if (Array.isArray(stMetaRaw)) {
      for (let i = 0; i + 1 < stMetaRaw.length; i += 2) {
        const parsed = safeJsonParse(stMetaRaw[i + 1], null);
        if (parsed) summaryById.set(stMetaRaw[i], parsed);
      }
    } else if (isPlainObject(stMetaRaw)) {
      for (const [k, val] of Object.entries(stMetaRaw)) {
        const parsed = safeJsonParse(val, null);
        if (parsed) summaryById.set(k, parsed);
      }
    }
  }

  if (isFirestoreConfigured()) {
    const pubDoc = await readFirestorePublicDoc({ force: false });
    if (pubDoc?.exists && (pubDoc.pubRev >= pubRev || !getKvConfig().enabled)) {
      pubRev = Math.max(pubRev, pubDoc.pubRev);
      overrides = pubDoc.overrides;
      config = pubDoc.config;
    }
  }

  if (isServiceAccountConfigured()) {
    const st = await readFirestoreAdminState({ force: false });
    if (st && !getKvConfig().enabled) {
      if (Array.isArray(st.users)) users = st.users;
      if (isPlainObject(st.history)) history = st.history;
      if (Array.isArray(st.events)) events = st.events.slice(0, 120);
    }
    const now = Date.now();
    let fsList = mem.fsSummariesCache.list;
    if (!fsList || now - mem.fsSummariesCache.fetchedAt >= ADMIN_SUMMARIES_TTL_MS) {
      try {
        fsList = await fsQueryStudentSummaries(60);
        mem.fsSummariesCache = { list: fsList, fetchedAt: now };
      } catch {
        fsList = mem.fsSummariesCache.list || [];
      }
    }
    if (Array.isArray(fsList)) {
      for (const s of fsList) {
        if (s?.studentId) summaryById.set(s.studentId, s);
      }
    }
  }

  const studentsSummary = Array.from(summaryById.values()).sort(
    (a, b) => (b.lastActiveAt || 0) - (a.lastActiveAt || 0)
  );

  return {
    changed: true,
    rev,
    pubRev,
    overrides,
    config,
    users,
    history,
    events,
    studentsSummary,
    syncedAt: Date.now(),
  };
}

export async function mergeAdminSync({ namespaces = {}, events = [] } = {}) {
  let updated = 0;
  let bumpPubRev = false;
  const cmds = [];

  let nextOverrides = null;
  let nextConfig = null;
  const adminStatePatch = {};

  if (isPlainObject(namespaces)) {
    if (isPlainObject(namespaces.overrides)) {
      // Fusion par clé (LWW `publishedAt` + tombstones) au lieu d'un remplacement global :
      // deux postes admin publiant des fichiers différents ne s'écrasent plus mutuellement.
      const prevOv = await getNamespace('overrides');
      const mergedOv = mergeOverrides(isPlainObject(prevOv) ? prevOv : {}, namespaces.overrides);
      mem.namespaces.overrides = mergedOv;
      nextOverrides = mergedOv;
      if (getKvConfig().enabled) cmds.push(['SET', `${P}ns:overrides`, JSON.stringify(mergedOv)]);
      bumpPubRev = true;
      updated += 1;
    }
    if (isPlainObject(namespaces.config)) {
      const prevCfg = await getNamespace('config');
      const mergedCfg = {
        ...(isPlainObject(prevCfg) ? prevCfg : {}),
        ...namespaces.config,
      };
      if (isPlainObject(prevCfg?.unlockedChapters) || isPlainObject(namespaces.config.unlockedChapters)) {
        mergedCfg.unlockedChapters = {
          ...(isPlainObject(prevCfg?.unlockedChapters) ? prevCfg.unlockedChapters : {}),
          ...(isPlainObject(namespaces.config.unlockedChapters) ? namespaces.config.unlockedChapters : {}),
        };
      }
      if (isPlainObject(prevCfg?.pilotage) || isPlainObject(namespaces.config.pilotage)) {
        const nextPilotage = {
          ...(isPlainObject(prevCfg?.pilotage) ? prevCfg.pilotage : {}),
        };
        if (isPlainObject(namespaces.config.pilotage)) {
          for (const [cid, val] of Object.entries(namespaces.config.pilotage)) {
            if (val === null) delete nextPilotage[cid];
            else if (isPlainObject(val)) nextPilotage[cid] = val;
          }
        }
        mergedCfg.pilotage = nextPilotage;
      }
      if (Array.isArray(namespaces.config.announcementHistory)) {
        mergedCfg.announcementHistory = namespaces.config.announcementHistory.slice(0, 50);
      }
      mem.namespaces.config = mergedCfg;
      nextConfig = mergedCfg;
      if (getKvConfig().enabled) cmds.push(['SET', `${P}ns:config`, JSON.stringify(mergedCfg)]);
      bumpPubRev = true;
      updated += 1;
    }
    if (Array.isArray(namespaces.users)) {
      mem.namespaces.users = namespaces.users;
      adminStatePatch.users = namespaces.users;
      if (getKvConfig().enabled) cmds.push(['SET', `${P}ns:users`, JSON.stringify(namespaces.users)]);
      updated += 1;
    }
    if (isPlainObject(namespaces.history)) {
      mem.namespaces.history = namespaces.history;
      adminStatePatch.history = namespaces.history;
      if (getKvConfig().enabled) cmds.push(['SET', `${P}ns:history`, JSON.stringify(namespaces.history)]);
      updated += 1;
    }
  }

  const cleanEvents = [];
  if (Array.isArray(events)) {
    for (const ev of events.slice(0, 20)) {
      const msg = sanitizeStr(ev?.message || '', 240);
      if (!msg) continue;
      cleanEvents.push({
        id: sanitizeStr(ev?.id || '', 64) || `e-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
        at: Number(ev?.at) || Date.now(),
        type: sanitizeStr(ev?.type || 'admin', 40) || 'admin',
        message: msg,
        actor: 'admin',
      });
    }
  }

  if (updated > 0 || cleanEvents.length > 0) {
    mem.rev += 1;
    if (bumpPubRev) mem.pubRev += 1;
    for (const ev of cleanEvents) mem.events.unshift(ev);
    if (mem.events.length > MAX_EVENTS) mem.events.length = MAX_EVENTS;
  }

  let finalPubRev = mem.pubRev;
  if (getKvConfig().enabled && (cmds.length || cleanEvents.length)) {
    if (cleanEvents.length) {
      cmds.push(['LPUSH', K_EVENTS, ...cleanEvents.map((e) => JSON.stringify(e))]);
      cmds.push(['LTRIM', K_EVENTS, 0, MAX_EVENTS - 1]);
    }
    cmds.push(['INCR', K_REV]);
    if (bumpPubRev) cmds.push(['INCR', K_PUB_REV]);
    const r = await kvPipeline(cmds);
    if (bumpPubRev) {
      const pubVal = Number(r[r.length - 1]);
      if (pubVal > 0) finalPubRev = pubVal;
    }
  }

  if (isServiceAccountConfigured()) {
    if (bumpPubRev) {
      const curPub = (await readFirestorePublicDoc({ force: true })) || {
        overrides: mem.namespaces.overrides,
        config: mem.namespaces.config,
        pubRev: 1,
      };
      finalPubRev = Math.max(finalPubRev, (curPub.pubRev || 1) + 1);
      await writeFirestorePublicDoc({
        overrides: nextOverrides ?? curPub.overrides,
        config: nextConfig ?? curPub.config,
        pubRev: finalPubRev,
      });
    }
    if (cleanEvents.length && !getKvConfig().enabled) {
      const st = await readFirestoreAdminState({ force: false });
      const prevEv = Array.isArray(st?.events) ? st.events : [];
      adminStatePatch.events = [...cleanEvents, ...prevEv].slice(0, MAX_EVENTS);
    }
    if (Object.keys(adminStatePatch).length > 0) {
      adminStatePatch.rev = mem.rev;
      await patchFirestoreAdminState(adminStatePatch).catch(() => {});
    }
  }

  const snap = await getAdminSyncSnapshot({ since: 0 });
  return { updated, ...snap };
}

/* ── Inspection Portfolio Élève, Capteurs Pilotage & Gestion Comptes (Admin) ─ */

function isValidAdminLookupId(id) {
  return typeof id === 'string' && /^[a-zA-Z0-9_.:@-]{2,128}$/.test(id.trim());
}

/**
 * Lit le dossier cloud complet d'un élève pour la vue Portfolio Admin.
 * Priorité : Firestore (`students/{uid}`) → Redis (`st:{uid}`) → mémoire locale.
 * Ne renvoie jamais de mot de passe ni de sel cryptographique.
 */
export async function getAdminStudentDetail(studentId) {
  const sid = String(studentId || '').trim();
  if (!isValidAdminLookupId(sid)) {
    return { found: false, studentId: sid, record: null, summary: null };
  }

  let rec = null;
  if (isServiceAccountConfigured()) {
    try {
      const fsDoc = await fsGetDoc(`students/${sid}`);
      const parsed = fromFirestoreStudentDoc(fsDoc);
      if (parsed) rec = parsed;
    } catch {}
  }
  if (!rec && getKvConfig().enabled) {
    try {
      const raw = await kvCmd(['GET', `${P}st:${sid}`]);
      const parsed = safeJsonParse(raw, null);
      if (isPlainObject(parsed)) rec = parsed;
    } catch {}
  }
  if (!rec && isPlainObject(mem.students[sid])) {
    rec = mem.students[sid];
  }

  // Enrichissement depuis l'annuaire Admin (users) si présent
  const usersList = await getNamespace('users').catch(() => []);
  const dirEntry = Array.isArray(usersList)
    ? usersList.find((u) => u && (u.id === sid || u.studentId === sid))
    : null;

  if (!rec) {
    const fallbackProfile = {
      firstName: '',
      lastName: '',
      classId: dirEntry?.classId || '',
      phone: dirEntry?.phone && dirEntry.phone !== '—' ? dirEntry.phone : '',
      email: dirEntry?.email || '',
      school: dirEntry?.school || '',
    };
    return {
      found: false,
      studentId: sid,
      record: {
        uid: sid,
        displayName: dirEntry?.name || '',
        phone: fallbackProfile.phone,
        email: fallbackProfile.email,
        authProvider: dirEntry?.authProvider || (fallbackProfile.phone ? 'phone' : 'local'),
        stRev: 0,
        updatedAt: Number(dirEntry?.createdAt) || 0,
        profile: fallbackProfile,
        'progress-revision': {},
        'progress-quiz': {},
        'progress-exercises': {},
        'progress-core': {},
      },
      summary: null,
    };
  }

  const summary = summarizeStudent(sid, rec);
  return {
    found: true,
    studentId: sid,
    record: {
      uid: rec.uid || sid,
      email: rec.email || dirEntry?.email || '',
      phone: rec.phone || (dirEntry?.phone && dirEntry.phone !== '—' ? dirEntry.phone : ''),
      authProvider: rec.authProvider || dirEntry?.authProvider || 'local',
      displayName: rec.displayName || dirEntry?.name || '',
      photoURL: rec.photoURL || '',
      stRev: Number(rec.stRev) || 0,
      updatedAt: Number(rec.updatedAt) || 0,
      profile: capMap(rec.profile, 20),
      'progress-revision': isPlainObject(rec['progress-revision']) ? rec['progress-revision'] : {},
      'progress-quiz': isPlainObject(rec['progress-quiz']) ? rec['progress-quiz'] : {},
      'progress-exercises': isPlainObject(rec['progress-exercises']) ? rec['progress-exercises'] : {},
      'progress-core': isPlainObject(rec['progress-core']) ? rec['progress-core'] : {},
    },
    summary,
  };
}

function extractChapterSensorSlice(studentId, rec, classId, chapterId) {
  const key = `${classId}::${chapterId}`;
  const profile = isPlainObject(rec?.profile) ? rec.profile : {};
  const r = isPlainObject(rec?.['progress-revision']?.[key]) ? rec['progress-revision'][key] : {};
  const q = isPlainObject(rec?.['progress-quiz']?.[key]) ? rec['progress-quiz'][key] : {};
  const e = isPlainObject(rec?.['progress-exercises']?.[key]) ? rec['progress-exercises'][key] : {};

  const sheets = isPlainObject(r.sheets) ? Object.values(r.sheets).map((n) => Number(n) || 0) : [];
  const revPct = sheets.length ? Math.min(100, Math.max(...sheets)) : 0;
  const hist = Array.isArray(q.history) ? q.history : [];
  const quizBest = hist.length ? Math.max(...hist.map((h) => Number(h.pct) || 0)) : null;
  const quizAnsweredPct = Number(q.answeredPct) || 0;
  const exObj = isPlainObject(e.exercises) ? e.exercises : {};
  const exercisesDone = Object.values(exObj).filter((v) => v && typeof v.evaluated === 'string').length;
  const chapterLastActiveAt = Math.max(
    Number(r.lastActiveAt) || 0,
    Number(q.lastActiveAt) || 0,
    Number(e.lastActiveAt) || 0
  );
  const hasChapterProgress = Boolean(
    rec?.['progress-revision']?.[key] ||
    rec?.['progress-quiz']?.[key] ||
    rec?.['progress-exercises']?.[key]
  );
  // Une activité dans un autre chapitre ne doit pas rendre celui-ci artificiellement récent.
  const lastActiveAt = chapterLastActiveAt || (hasChapterProgress ? (Number(rec?.updatedAt) || 0) : 0);

  const fullName =
    `${sanitizeStr(profile.firstName || '', 60)} ${sanitizeStr(profile.lastName || '', 60)}`.trim() ||
    sanitizeStr(rec?.displayName || '', 100) ||
    sanitizeStr(rec?.phone || rec?.email || studentId, 80);

  return {
    studentId,
    name: fullName,
    phone: sanitizeStr(rec?.phone || profile.phone || '', 40),
    email: sanitizeStr(rec?.email || profile.email || '', 160),
    authProvider: rec?.authProvider || (rec?.phone ? 'phone' : (rec?.email ? 'google' : 'local')),
    revPct,
    quizBest,
    quizAttempts: hist.length,
    quizAnsweredPct,
    exercises: exObj,
    exercisesDone,
    lastActiveAt,
  };
}

/**
 * Capteurs temps réel d'une classe sur un chapitre piloté (1 requête groupée max).
 */
export async function getAdminClassSensors(classId, chapterId) {
  const cid = sanitizeStr(classId || '', 64);
  const chid = sanitizeStr(chapterId || '', 96);
  if (!cid || !chid) return [];

  const byId = new Map();
  const usersList = await getNamespace('users').catch(() => []);
  const usersById = new Map(
    (Array.isArray(usersList) ? usersList : [])
      .filter((u) => u && u.id)
      .map((u) => [u.id, u])
  );
  const isEligibleStudent = (sid) => {
    const user = usersById.get(sid);
    if (!user) return true;
    const role = user.role || 'student';
    const status = user.status || 'approved';
    return role !== 'prof' && role !== 'admin' && status === 'approved';
  };

  // 1. Firestore : filtre serveur sur la classe pour éviter de tronquer
  // l'effectif en ne lisant que les 100 derniers dossiers de toute la plateforme.
  if (isServiceAccountConfigured()) {
    try {
      const docs = await fsQueryStudentsFull(500, cid);
      if (Array.isArray(docs)) {
        for (const d of docs) {
          const parsed = fromFirestoreStudentDoc(d);
          if (!parsed?.uid) continue;
          const pCid = parsed.profile?.classId || d?.summary?.classId || '';
          const hasCh = Boolean(
            parsed['progress-revision']?.[`${cid}::${chid}`] ||
            parsed['progress-quiz']?.[`${cid}::${chid}`] ||
            parsed['progress-exercises']?.[`${cid}::${chid}`]
          );
          if (isEligibleStudent(parsed.uid) && (pCid === cid || (!pCid && hasCh))) {
            byId.set(parsed.uid, extractChapterSensorSlice(parsed.uid, parsed, cid, chid));
          }
        }
      }
    } catch {}
  }

  // 2. Mémoire locale (complément dev / instances chaudes)
  for (const [sid, rec] of Object.entries(mem.students)) {
    if (byId.has(sid) || !isPlainObject(rec)) continue;
    const pCid = rec.profile?.classId || '';
    const hasCh = Boolean(
      rec['progress-revision']?.[`${cid}::${chid}`] ||
      rec['progress-quiz']?.[`${cid}::${chid}`] ||
      rec['progress-exercises']?.[`${cid}::${chid}`]
    );
    if (isEligibleStudent(sid) && (pCid === cid || (!pCid && hasCh))) {
      byId.set(sid, extractChapterSensorSlice(sid, rec, cid, chid));
    }
  }

  // 3. Complète avec les élèves de la classe présents dans l'annuaire `users` (même sans progression)
  if (Array.isArray(usersList)) {
    for (const u of usersList) {
      if (!u || !u.id) continue;
      if (!isEligibleStudent(u.id)) continue;
      if (u.classId !== cid) continue;
      if (byId.has(u.id)) continue;
      byId.set(u.id, {
        studentId: u.id,
        name: u.name || u.phone || u.id,
        phone: u.phone && u.phone !== '—' ? u.phone : '',
        email: u.email || '',
        authProvider: u.authProvider || (u.phone && u.phone !== '—' ? 'phone' : 'local'),
        revPct: 0,
        quizBest: null,
        quizAttempts: 0,
        quizAnsweredPct: 0,
        exercises: {},
        exercisesDone: 0,
        // La création du compte n'est pas une activité élève.
        lastActiveAt: 0,
      });
    }
  }

  return Array.from(byId.values());
}

/**
 * Met à jour la configuration d'un compte (classe, rôle, statut, professeur référent, nom).
 */
export async function adminUpdateUser({ accountId, patch = {} } = {}) {
  const uid = String(accountId || '').trim();
  if (!isValidAdminLookupId(uid)) {
    return { ok: false, status: 400, error: 'Identifiant compte invalide' };
  }

  const curUsers = await getNamespace('users').catch(() => []);
  const list = Array.isArray(curUsers) ? [...curUsers] : [];
  const idx = list.findIndex((u) => u && u.id === uid);

  const cleanPatch = {};
  if (typeof patch.name === 'string' && patch.name.trim()) {
    cleanPatch.name = sanitizeStr(patch.name, 100);
  }
  if (typeof patch.classId === 'string') {
    cleanPatch.classId = sanitizeStr(patch.classId, 60);
  }
  if (patch.role === 'prof' || patch.role === 'student') {
    cleanPatch.role = patch.role;
  }
  if (patch.status === 'approved' || patch.status === 'pending' || patch.status === 'rejected') {
    cleanPatch.status = patch.status;
  }
  if (typeof patch.profId === 'string') {
    cleanPatch.profId = sanitizeStr(patch.profId, 80);
  }
  if (typeof patch.school === 'string') {
    cleanPatch.school = sanitizeStr(patch.school, 100);
  }
  if (typeof patch.phone === 'string') {
    cleanPatch.phone = sanitizeStr(patch.phone, 40);
  }

  if (idx >= 0) {
    list[idx] = { ...list[idx], ...cleanPatch, updatedAt: Date.now() };
  } else {
    list.unshift({
      id: uid,
      name: cleanPatch.name || 'Compte',
      phone: cleanPatch.phone || '—',
      classId: cleanPatch.classId || '',
      role: cleanPatch.role || 'student',
      status: cleanPatch.status || 'approved',
      profId: cleanPatch.profId || '',
      school: cleanPatch.school || '',
      createdAt: Date.now(),
      updatedAt: Date.now(),
    });
  }

  await setNamespaceValue('users', list, { bumpPubRev: false });

  // Reporte la classe et le nom sur le compte téléphone, s'il y en a un.
  if (cleanPatch.classId !== undefined || cleanPatch.name) {
    const account = await getStudentAccountById(uid);
    if (account) {
      const [first, ...rest] = String(cleanPatch.name || '').split(/\s+/);
      await writeAccount({
        ...account,
        ...(cleanPatch.classId !== undefined ? { classId: cleanPatch.classId } : {}),
        ...(cleanPatch.name ? { firstName: first || account.firstName, lastName: rest.join(' ') || account.lastName } : {}),
        updatedAt: Date.now(),
      });
    }
  }

  // Synchronise le profil cloud de l'élève (`students/{uid}.profile.classId`) si la classe change
  if (cleanPatch.classId !== undefined) {
    const detail = await getAdminStudentDetail(uid);
    if (detail.found && detail.record) {
      const updatedRec = {
        ...detail.record,
        updatedAt: Date.now(),
        stRev: (Number(detail.record.stRev) || 0) + 1,
        profile: {
          ...(isPlainObject(detail.record.profile) ? detail.record.profile : {}),
          classId: cleanPatch.classId,
        },
      };
      const nextSummary = summarizeStudent(uid, updatedRec);
      mem.students[uid] = updatedRec;
      mem.studentsMeta[uid] = nextSummary;
      mem.fsSummariesCache.fetchedAt = 0;
      if (isServiceAccountConfigured()) {
        await fsSetDoc(`students/${uid}`, toFirestoreStudentDoc(uid, updatedRec, nextSummary)).catch(() => {});
      }
      if (getKvConfig().enabled) {
        await kvPipeline([
          ['HSET', K_STUDENTS_META, uid, JSON.stringify(nextSummary)],
          ['HSET', K_ST_REV, uid, String(updatedRec.stRev)],
        ]).catch(() => {});
      }
    }
  }

  await appendEvent('user-config', `Compte ${cleanPatch.name || uid} mis à jour`, 'admin');
  return { ok: true, users: list };
}

/**
 * Réinitialise ou définit le mot de passe d'un compte élève téléphone (hash scrypt salé).
 */
export async function adminSetStudentPassword({ accountId, phones = [], newPassword, hashFn } = {}) {
  const pass = String(newPassword || '');
  if (pass.length < 6 || pass.length > 128) {
    return { ok: false, status: 400, error: 'Le mot de passe doit contenir au moins 6 caractères.' };
  }
  const account = (await getStudentAccountById(accountId)) || (await findStudentAccount(phones));
  if (!account) {
    return {
      ok: false,
      status: 404,
      error: 'Aucun compte téléphone associé à cet utilisateur (les comptes Google se gèrent via Google).',
    };
  }
  const now = Date.now();
  // `passwordAt` ferme les sessions ouvertes avec l'ancien mot de passe.
  await writeAccount({ ...account, ...hashFn(pass), passwordAt: now, updatedAt: now });
  await appendEvent('user-password', `Mot de passe réinitialisé pour ${account.phone}`, 'admin');
  return { ok: true };
}

/**
 * Supprime proprement un compte utilisateur (annuaire + téléphone + dossier cloud).
 */
export async function adminDeleteUser({ accountId } = {}) {
  const uid = String(accountId || '').trim();
  if (!isValidAdminLookupId(uid)) {
    return { ok: false, status: 400, error: 'Identifiant compte invalide' };
  }

  await patchUsers((list) => {
    const kept = list.filter((u) => u && u.id !== uid);
    list.splice(0, list.length, ...kept);
  });
  await deleteStudentAccount(uid);

  // Nettoie les caches et le document cloud élève
  delete mem.students[uid];
  delete mem.studentsMeta[uid];
  delete mem.stRev[uid];
  mem.fsSummariesCache.fetchedAt = 0;

  if (getKvConfig().enabled) {
    await kvPipeline([
      ['DEL', `${P}st:${uid}`],
      ['HDEL', K_STUDENTS_META, uid],
      ['HDEL', K_ST_REV, uid],
    ]).catch(() => {});
  }
  if (isServiceAccountConfigured()) {
    await fsDeleteDoc(`students/${uid}`).catch(() => {});
  }

  await appendEvent('user-delete', `Compte ${uid} supprimé`, 'admin');
  return { ok: true };
}

/* ── Utilitaires HTTP communs ────────────────────────────────────────────── */

export function setCommonHeaders(res) {
  res.setHeader('Cache-Control', 'no-store');
  res.setHeader('X-Content-Type-Options', 'nosniff');
}

export async function parseJsonBody(req) {
  if (req.body !== undefined && req.body !== null) {
    if (typeof req.body === 'object') return req.body;
    if (typeof req.body === 'string') {
      if (Buffer.byteLength(req.body, 'utf8') > MAX_BODY_BYTES) {
        const err = new Error('Payload trop volumineux');
        err.statusCode = 413;
        throw err;
      }
      return req.body.trim() ? JSON.parse(req.body) : {};
    }
  }
  const chunks = [];
  let total = 0;
  for await (const chunk of req) {
    total += chunk.length;
    if (total > MAX_BODY_BYTES) {
      const err = new Error('Payload trop volumineux');
      err.statusCode = 413;
      throw err;
    }
    chunks.push(chunk);
  }
  const raw = Buffer.concat(chunks).toString('utf8').trim();
  if (!raw) return {};
  try {
    return JSON.parse(raw);
  } catch {
    const err = new Error('Corps JSON invalide');
    err.statusCode = 400;
    throw err;
  }
}
