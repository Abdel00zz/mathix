/**
 * api/_auth.js — Authentification serveur Mathix (console `/admin` + comptes élèves téléphone).
 *
 * Modèle de sécurité :
 *  - Accès exclusif `/admin` vérifié côté serveur à temps constant par empreinte SHA-256
 *    (aucun code en clair exposé dans les bundles clients JS ou WASM).
 *  - Jetons Bearer HMAC-SHA256 sans état (TTL 4 h), conservés uniquement en mémoire JS
 *    côté client (jamais dans localStorage / sessionStorage).
 *  - Limitation anti-force-brute (fenêtre glissante 5 min) : par adresse pour la console, par
 *    numéro pour les élèves, car toute une salle partage souvent la même adresse.
 *  - Les règles des comptes élèves (numéro, mot de passe, durée de session, messages) sont
 *    écrites une seule fois, en Rust : `json_engine/src/account.rs`.
 */

import crypto from 'node:crypto';
import {
  createStudentAccount,
  findStudentAccount,
  getOrCreateTokenSecret,
  getStudentAccountById,
  isDistributedJtiRevoked,
  revokeDistributedJti,
  rotateTokenSecret,
  studentIdOfPhone,
} from './_store.js';
import { sanitizeStr } from './_crdt.js';
import { extractFirebaseToken, verifyFirebaseIdToken } from './_firebase.js';
import { run } from './_json-engine.js';

const RULES = run({ op: 'account-rules' });

const EXCLUSIVE_ADMIN_SHA256 = Buffer.from(
  '7e071fd9b023ed8f18458a73613a0834f6220bd5cc50357ba3493c6040a9ea8c',
  'hex'
);
const TOKEN_TTL_MS = 4 * 60 * 60 * 1000;
const STUDENT_COOKIE_NAME = 'mathix_student_session';
const RATE_WINDOW_MS = 5 * 60 * 1000;
const RATE_LOCKOUT_MS = 15 * 60 * 1000;
const RATE_MAX_ATTEMPTS = 6;

const rateState = globalThis.__MATHIX_AUTH_RATE || (globalThis.__MATHIX_AUTH_RATE = new Map());
const revokedJtis = globalThis.__MATHIX_REVOKED_JTIS || (globalThis.__MATHIX_REVOKED_JTIS = new Map());

function clientIp(req) {
  const fwd = req.headers?.['x-forwarded-for'];
  if (typeof fwd === 'string' && fwd.trim()) return fwd.split(',')[0].trim();
  return req.socket?.remoteAddress || 'local';
}

function rateEntry(bucket) {
  const now = Date.now();
  const entry = rateState.get(bucket) || { failures: [], lockedUntil: 0 };
  if (entry.lockedUntil && entry.lockedUntil <= now) {
    entry.lockedUntil = 0;
    entry.failures = [];
  }
  entry.failures = entry.failures.filter((t) => now - t < RATE_WINDOW_MS);
  rateState.set(bucket, entry);
  if (rateState.size > 5000) for (const [k, e] of rateState) if (!e.failures.length && !e.lockedUntil) rateState.delete(k);
  return entry;
}

/** Compteurs d'une tentative : l'adresse seule (console) ou le numéro puis l'adresse (élèves). */
function rateBuckets(req, phone = '') {
  const ip = clientIp(req);
  return phone
    ? [[`eleve:${phone}`, RULES.triesPerPhone], [`salle:${ip}`, RULES.triesPerAddress]]
    : [[`console:${ip}`, RATE_MAX_ATTEMPTS]];
}

export function checkAuthRateLimit(req, phone = '') {
  const now = Date.now();
  let remainingAttempts = Infinity;
  for (const [bucket, max] of rateBuckets(req, phone)) {
    const entry = rateEntry(bucket);
    if (entry.lockedUntil > now) {
      return { allowed: false, retryAfterSec: Math.max(1, Math.ceil((entry.lockedUntil - now) / 1000)) };
    }
    remainingAttempts = Math.min(remainingAttempts, max - entry.failures.length);
  }
  return { allowed: true, remainingAttempts };
}

/** Compte une recherche de numéro ; rend les secondes d'attente si l'adresse en a trop fait. */
export function countLookup(req) {
  const now = Date.now();
  const entry = rateEntry(`recherche:${clientIp(req)}`);
  if (!entry.lockedUntil) {
    entry.failures.push(now);
    if (entry.failures.length > RULES.lookupsPerAddress) entry.lockedUntil = now + RATE_LOCKOUT_MS;
  }
  return entry.lockedUntil ? Math.ceil((entry.lockedUntil - now) / 1000) : 0;
}

export function recordAuthFailure(req, phone = '') {
  const now = Date.now();
  let remainingAttempts = Infinity;
  let retryAfterSec = null;
  for (const [bucket, max] of rateBuckets(req, phone)) {
    const entry = rateEntry(bucket);
    entry.failures.push(now);
    if (entry.failures.length >= max) {
      entry.lockedUntil = now + RATE_LOCKOUT_MS;
      retryAfterSec = Math.ceil(RATE_LOCKOUT_MS / 1000);
    }
    remainingAttempts = Math.min(remainingAttempts, Math.max(0, max - entry.failures.length));
  }
  return { remainingAttempts, retryAfterSec };
}

export function clearAuthFailures(req, phone = '') {
  rateState.delete(rateBuckets(req, phone)[0][0]);
}

function pruneRevoked(now) {
  for (const [jti, exp] of revokedJtis.entries()) {
    if (exp <= now) revokedJtis.delete(jti);
  }
}

function b64url(buf) {
  return Buffer.from(buf).toString('base64url');
}

export function hashPasscode(passcode, saltHex) {
  const salt = saltHex || crypto.randomBytes(16).toString('hex');
  const derived = crypto.scryptSync(String(passcode), salt, 32).toString('hex');
  return { salt, hash: derived };
}

function verifyScrypt(passcode, salt, expectedHex) {
  if (!salt || !expectedHex) return false;
  const derived = crypto.scryptSync(String(passcode), salt, 32);
  const expected = Buffer.from(expectedHex, 'hex');
  if (derived.length !== expected.length) return false;
  return crypto.timingSafeEqual(derived, expected);
}

// Ancienne clé dérivée de constantes publiques du dépôt : elle permettait à quiconque lit le code
// de forger un jeton admin. Elle est désormais refusée et remplacée automatiquement.
const LEGACY_DERIVED_SECRET = crypto
  .createHmac('sha256', 'mathix-signing-key-v3')
  .update(EXCLUSIVE_ADMIN_SHA256)
  .digest('hex');

async function resolveSigningSecret() {
  const envSecret = (process.env.AUTH_SECRET || '').trim();
  if (envSecret.length >= 16) return envSecret;

  const generate = () => crypto.randomBytes(32).toString('hex');
  const secret = await getOrCreateTokenSecret(generate);
  if (secret === LEGACY_DERIVED_SECRET) {
    // Rotation unique : les sessions admin ouvertes devront se reconnecter.
    return rotateTokenSecret(generate());
  }
  return secret;
}

async function issueAdminToken() {
  const secret = await resolveSigningSecret();
  const iat = Date.now();
  const exp = iat + TOKEN_TTL_MS;
  const jti = crypto.randomBytes(16).toString('hex');
  const payload = b64url(JSON.stringify({ role: 'admin', iat, exp, jti }));
  const sig = crypto.createHmac('sha256', secret).update(payload).digest('base64url');
  return { token: `${payload}.${sig}`, expiresAt: exp };
}

function extractBearerToken(req) {
  const header = req.headers?.authorization || req.headers?.Authorization || '';
  if (typeof header !== 'string') return '';
  const m = header.match(/^Bearer\s+([A-Za-z0-9._-]{16,512})$/);
  return m ? m[1] : '';
}

async function decodeVerifiedPayload(req) {
  const token = extractBearerToken(req);
  if (!token) return null;
  const parts = token.split('.');
  if (parts.length !== 2) return null;
  const [payloadB64, sigB64] = parts;
  // Hors du `try` : une panne de lecture de la clé n'est pas un jeton refusé.
  const secret = await resolveSigningSecret();
  try {
    const expectedSig = crypto.createHmac('sha256', secret).update(payloadB64).digest('base64url');
    const a = Buffer.from(sigB64);
    const b = Buffer.from(expectedSig);
    if (a.length !== b.length || !crypto.timingSafeEqual(a, b)) return null;

    const payload = JSON.parse(Buffer.from(payloadB64, 'base64url').toString('utf8'));
    const now = Date.now();
    if (payload?.role !== 'admin') return null;
    if (typeof payload.exp !== 'number' || now > payload.exp) return null;
    if (typeof payload.jti === 'string') {
      pruneRevoked(now);
      if (revokedJtis.has(payload.jti)) return null;
      if (await isDistributedJtiRevoked(payload.jti)) {
        revokedJtis.set(payload.jti, payload.exp);
        return null;
      }
    }
    return payload;
  } catch {
    return null;
  }
}

export async function verifyAdminRequest(req) {
  return Boolean(await decodeVerifiedPayload(req));
}

/* ── Comptes élèves ─────────────────────────────────────────────────────── */

function parseCookies(req) {
  const raw = req.headers?.cookie || req.headers?.Cookie || '';
  if (typeof raw !== 'string' || !raw) return {};
  const out = {};
  for (const part of raw.split(';')) {
    const idx = part.indexOf('=');
    if (idx <= 0) continue;
    const k = part.slice(0, idx).trim();
    const v = part.slice(idx + 1).trim();
    if (k) out[k] = decodeURIComponent(v);
  }
  return out;
}

export function buildStudentCookieHeader(req, token, maxAgeSec) {
  const proto = String(req.headers?.['x-forwarded-proto'] || '').toLowerCase();
  const isHttps = proto === 'https' || Boolean(req.socket?.encrypted);
  const parts = [
    `${STUDENT_COOKIE_NAME}=${encodeURIComponent(token || '')}`,
    'Path=/api',
    'HttpOnly',
    'SameSite=Lax',
    `Max-Age=${Math.max(0, Math.trunc(maxAgeSec || 0))}`,
  ];
  if (isHttps) parts.push('Secure');
  return parts.join('; ');
}

function extractStudentToken(req) {
  const bearer = extractBearerToken(req);
  if (bearer) return bearer;
  const cookies = parseCookies(req);
  const tok = cookies[STUDENT_COOKIE_NAME] || '';
  return /^[A-Za-z0-9._-]{16,1024}$/.test(tok) ? tok : '';
}

/** Ouvre une session : même jeton pour un compte téléphone et pour un compte Google. */
async function issueStudentToken(user) {
  const secret = await resolveSigningSecret();
  const iat = Date.now();
  const exp = iat + RULES.sessionTtlMs;
  const payload = b64url(JSON.stringify({
    role: 'student',
    sub: user.uid,
    provider: user.provider,
    phone: user.phone || '',
    email: user.email || '',
    picture: user.photoURL || '',
    firstName: user.firstName || '',
    lastName: user.lastName || '',
    name: user.displayName || '',
    iat,
    exp,
    jti: crypto.randomBytes(16).toString('hex'),
  }));
  const sig = crypto.createHmac('sha256', secret).update(payload).digest('base64url');
  return { token: `${payload}.${sig}`, expiresAt: exp };
}

const accountUser = (account) => ({
  uid: account.studentId,
  provider: 'phone',
  phone: account.phone,
  email: '',
  photoURL: '',
  firstName: account.firstName || '',
  lastName: account.lastName || '',
  displayName: `${account.firstName || ''} ${account.lastName || ''}`.trim() || account.phone,
});

async function decodeVerifiedStudentPayload(req) {
  const token = extractStudentToken(req);
  if (!token) return null;
  const parts = token.split('.');
  if (parts.length !== 2) return null;
  const [payloadB64, sigB64] = parts;
  // Hors du `try` : une panne de lecture de la clé n'est pas un jeton refusé.
  const secret = await resolveSigningSecret();
  try {
    const expectedSig = crypto.createHmac('sha256', secret).update(payloadB64).digest('base64url');
    const a = Buffer.from(sigB64);
    const b = Buffer.from(expectedSig);
    if (a.length !== b.length || !crypto.timingSafeEqual(a, b)) return null;

    const payload = JSON.parse(Buffer.from(payloadB64, 'base64url').toString('utf8'));
    const now = Date.now();
    if (payload?.role !== 'student' || !payload?.sub) return null;
    if (typeof payload.exp !== 'number' || now > payload.exp) return null;
    if (typeof payload.jti === 'string') {
      pruneRevoked(now);
      if (revokedJtis.has(payload.jti)) return null;
      if (await isDistributedJtiRevoked(payload.jti)) {
        revokedJtis.set(payload.jti, payload.exp);
        return null;
      }
    }
    return payload;
  } catch {
    return null;
  }
}

/** Élève de la session en cours, ou `null`. `rawToken` vide : le serveur écrit en son nom. */
export async function verifyStudentRequest(req) {
  const p = await decodeVerifiedStudentPayload(req);
  if (!p) return null;
  const clean = (v, n) => sanitizeStr(String(v || ''), n);
  return {
    uid: String(p.sub),
    provider: p.provider === 'google' ? 'google' : 'phone',
    phone: clean(p.phone, 40),
    email: clean(p.email, 160),
    photoURL: clean(p.picture, 512),
    firstName: clean(p.firstName, 60),
    lastName: clean(p.lastName, 60),
    displayName: clean(p.name, 120) || clean(p.phone, 40) || 'Élève',
    iat: Number(p.iat) || 0,
    exp: p.exp,
  };
}

/** Identité d'une synchronisation : session du site d'abord, jeton Google ensuite. */
export async function studentIdentity(req, body) {
  const session = await verifyStudentRequest(req);
  if (session?.provider === 'phone') return { fbUser: null, phoneUser: { ...session, name: session.displayName } };
  if (session) {
    return {
      fbUser: { uid: session.uid, email: session.email, name: session.displayName, picture: session.photoURL, rawToken: '' },
      phoneUser: null,
    };
  }
  const token = extractFirebaseToken(req, body);
  return { fbUser: token ? await verifyFirebaseIdToken(token) : null, phoneUser: null };
}

const publicUser = ({ iat, exp, ...user }) => user;

/** État de la session au démarrage ; une session de plus d'un jour est prolongée. */
export async function resumeStudentSession(req) {
  const user = await verifyStudentRequest(req);
  if (!user) return { user: null, expiresAt: null, issued: null };
  const { step } = run({ op: 'account-session', iat: user.iat, exp: user.exp, now: Date.now() });
  if (step !== 'renew') return { user: publicUser(user), expiresAt: user.exp, issued: null };
  let current = publicUser(user);
  if (user.provider === 'phone') {
    const account = await getStudentAccountById(user.uid);
    // Compte supprimé, ou mot de passe changé depuis l'ouverture de la session.
    if (!account || Number(account.passwordAt) > user.iat) return { user: null, expiresAt: null, issued: null };
    current = accountUser(account);
  }
  const issued = await issueStudentToken(current);
  return { user: current, expiresAt: issued.expiresAt, issued };
}

export async function revokeStudentRequest(req) {
  const payload = await decodeVerifiedStudentPayload(req);
  if (!payload || typeof payload.jti !== 'string') return false;
  const now = Date.now();
  pruneRevoked(now);
  if (payload.exp > now) {
    revokedJtis.set(payload.jti, payload.exp);
    await revokeDistributedJti(payload.jti, payload.exp);
  }
  return true;
}

const refuse = (status, code) => ({ ok: false, status, code });

/** Numéro d'une demande : `phone` sert aussi de clé au compteur d'essais. */
export const readPhone = (raw) => run({ op: 'account-phone', phone: String(raw || '').slice(0, 40) });

export const accountMessage = (code, lang, minutes = 0) =>
  run({ op: 'account-message', code, lang: lang === 'ar' ? 'ar' : 'fr', minutes }).message;

/** Première étape : ce numéro a-t-il déjà un compte ? */
export async function lookupStudentPhone(num) {
  if (!num.phone) return refuse(400, 'phone-invalid');
  const account = await findStudentAccount(num.candidates);
  if (!account && !num.registrable) return refuse(400, 'phone-invalid');
  return { ok: true, exists: Boolean(account), phone: account?.phone || num.phone };
}

export async function authenticateStudentPhone(num, password) {
  if (!num.phone) return refuse(400, 'phone-invalid');
  const pass = String(password || '');
  if (!pass) return refuse(400, 'password-required');
  const account = await findStudentAccount(num.candidates);
  if (!account) return refuse(404, 'no-account');
  if (!verifyScrypt(pass, account.salt, account.hash)) return refuse(401, 'password-wrong');
  const user = accountUser(account);
  return { ok: true, created: false, user, ...(await issueStudentToken(user)) };
}

export async function registerStudentPhone(num, { firstName, lastName, password, classId } = {}) {
  if (!num.phone) return refuse(400, 'phone-invalid');
  const pass = String(password || '');
  const existing = await findStudentAccount(num.candidates);
  if (!existing) {
    if (!num.registrable) return refuse(400, 'phone-invalid');
    const checked = run({ op: 'account-register', firstName: String(firstName || ''), lastName: String(lastName || ''), password: pass });
    if (checked.code) return refuse(400, checked.code);
    const now = Date.now();
    const record = {
      studentId: studentIdOfPhone(num.phone),
      phone: num.phone,
      firstName: checked.firstName,
      lastName: checked.lastName,
      classId: sanitizeStr(String(classId || ''), 60),
      ...hashPasscode(pass),
      createdAt: now,
      updatedAt: now,
    };
    if ((await createStudentAccount(record)).ok) {
      const user = accountUser(record);
      return { ok: true, created: true, user, ...(await issueStudentToken(user)) };
    }
  }
  // Demande répétée (réponse perdue, double appui) : le bon mot de passe ouvre le compte.
  const back = await authenticateStudentPhone(num, pass);
  return back.ok ? back : refuse(409, 'exists');
}

/** Échange la preuve donnée par Google contre une session du site : Google n'est plus appelé ensuite. */
export async function authenticateStudentGoogle(req, body) {
  const token = extractFirebaseToken(req, body);
  const fb = token ? await verifyFirebaseIdToken(token) : null;
  if (!fb) return refuse(401, 'google-failed');
  const [firstName = '', ...rest] = fb.name.trim().split(/\s+/);
  const user = {
    uid: fb.uid,
    provider: 'google',
    phone: '',
    email: fb.email,
    photoURL: fb.picture,
    firstName,
    lastName: rest.join(' '),
    displayName: fb.name || fb.email || 'Élève',
  };
  return { ok: true, created: false, user, ...(await issueStudentToken(user)) };
}

export async function revokeAdminRequest(req) {
  const payload = await decodeVerifiedPayload(req);
  if (!payload || typeof payload.jti !== 'string') return false;
  const now = Date.now();
  pruneRevoked(now);
  if (payload.exp > now) {
    revokedJtis.set(payload.jti, payload.exp);
    await revokeDistributedJti(payload.jti, payload.exp);
  }
  return true;
}

export async function getAuthStatus(req) {
  const payload = await decodeVerifiedPayload(req);
  return {
    mode: 'exclusive',
    claimed: true,
    authenticated: Boolean(payload),
    expiresAt: typeof payload?.exp === 'number' ? payload.exp : null,
  };
}

let legacyPasscodeWarned = false;

/**
 * Vérifie le code d'accès administrateur.
 * `ADMIN_PASSCODE_HASH` (variable Vercel) fait foi dès qu'elle est définie :
 *   - « sel:hash » : scrypt (N=16384, r=8, p=1, 32 octets), généré par
 *     `node scripts/hash-admin-passcode.mjs` ; même format que le serveur Rust.
 *   - 64 caractères hexadécimaux : SHA-256 (toléré, moins robuste).
 * Sans cette variable, l'ancienne empreinte du dépôt sert de repli provisoire : elle est
 * publique, donc à remplacer au plus vite (un avertissement est journalisé).
 */
export function verifyAdminPasscode(passcode) {
  const clean = String(passcode || '').trim();
  if (!clean) return false;
  const envHash = String(process.env.ADMIN_PASSCODE_HASH || '').trim();
  if (envHash) {
    const sep = envHash.indexOf(':');
    if (sep > 0) return verifyScrypt(clean, envHash.slice(0, sep), envHash.slice(sep + 1));
    if (/^[0-9a-f]{64}$/i.test(envHash)) {
      const candidate = crypto.createHash('sha256').update(clean).digest();
      return crypto.timingSafeEqual(candidate, Buffer.from(envHash, 'hex'));
    }
    console.error('[auth] ADMIN_PASSCODE_HASH illisible : attendu « sel:hash » (scrypt) ou SHA-256 hexadécimal.');
    return false;
  }
  if (!legacyPasscodeWarned) {
    legacyPasscodeWarned = true;
    console.warn('[auth] ADMIN_PASSCODE_HASH absent : repli sur l’empreinte publique du dépôt. Définissez-la sur Vercel.');
  }
  const candidate = crypto.createHash('sha256').update(clean).digest();
  return crypto.timingSafeEqual(candidate, EXCLUSIVE_ADMIN_SHA256);
}

export async function authenticateAdminPasscode(passcode) {
  const clean = String(passcode || '').trim();
  if (!clean) return { ok: false, status: 400, error: 'Code d’accès requis.' };

  if (!verifyAdminPasscode(clean)) {
    return { ok: false, status: 401, error: 'Code d’accès incorrect.' };
  }
  const issued = await issueAdminToken();
  return { ok: true, mode: 'exclusive', ...issued };
}

export async function refreshAdminToken(req) {
  const payload = await decodeVerifiedPayload(req);
  if (!payload) {
    return { ok: false, status: 401, error: 'Session expirée. Reconnectez-vous.' };
  }
  if (typeof payload.jti === 'string' && payload.exp > Date.now()) {
    pruneRevoked(Date.now());
    revokedJtis.set(payload.jti, payload.exp);
    await revokeDistributedJti(payload.jti, payload.exp);
  }
  const issued = await issueAdminToken();
  return { ok: true, mode: 'exclusive', ...issued };
}
