/**
 * api/_auth.js — Authentification serveur Mathix (console `/admin` + comptes élèves téléphone).
 *
 * Modèle de sécurité :
 *  - Accès exclusif `/admin` vérifié côté serveur à temps constant par empreinte SHA-256
 *    (aucun code en clair exposé dans les bundles clients JS ou WASM).
 *  - Jetons Bearer HMAC-SHA256 sans état (TTL 4 h), conservés uniquement en mémoire JS
 *    côté client (jamais dans localStorage / sessionStorage).
 *  - Limitation anti-force-brute par adresse IP (fenêtre glissante 5 min).
 */

import crypto from 'node:crypto';
import {
  createStudentAccount,
  getOrCreateTokenSecret,
  getStudentAccountByPhone,
  isDistributedJtiRevoked,
  revokeDistributedJti,
  rotateTokenSecret,
} from './_store.js';
import { sanitizeStr } from './_crdt.js';

const EXCLUSIVE_ADMIN_SHA256 = Buffer.from(
  '7e071fd9b023ed8f18458a73613a0834f6220bd5cc50357ba3493c6040a9ea8c',
  'hex'
);
const TOKEN_TTL_MS = 4 * 60 * 60 * 1000;
const STUDENT_TOKEN_TTL_MS = 7 * 24 * 60 * 60 * 1000;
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

export function checkAuthRateLimit(req) {
  const ip = clientIp(req);
  const now = Date.now();
  const entry = rateState.get(ip) || { failures: [], lockedUntil: 0 };
  if (entry.lockedUntil > now) {
    return { allowed: false, retryAfterSec: Math.max(1, Math.ceil((entry.lockedUntil - now) / 1000)) };
  }
  entry.lockedUntil = 0;
  entry.failures = entry.failures.filter((t) => now - t < RATE_WINDOW_MS);
  if (entry.failures.length >= RATE_MAX_ATTEMPTS) {
    entry.lockedUntil = now + RATE_LOCKOUT_MS;
    rateState.set(ip, entry);
    return { allowed: false, retryAfterSec: Math.ceil(RATE_LOCKOUT_MS / 1000) };
  }
  rateState.set(ip, entry);
  return { allowed: true, remainingAttempts: RATE_MAX_ATTEMPTS - entry.failures.length };
}

export function recordAuthFailure(req) {
  const ip = clientIp(req);
  const now = Date.now();
  const entry = rateState.get(ip) || { failures: [], lockedUntil: 0 };
  entry.failures = entry.failures.filter((t) => now - t < RATE_WINDOW_MS);
  entry.failures.push(now);
  let retryAfterSec = null;
  if (entry.failures.length >= RATE_MAX_ATTEMPTS) {
    entry.lockedUntil = now + RATE_LOCKOUT_MS;
    retryAfterSec = Math.ceil(RATE_LOCKOUT_MS / 1000);
  }
  rateState.set(ip, entry);
  return {
    remainingAttempts: Math.max(0, RATE_MAX_ATTEMPTS - entry.failures.length),
    retryAfterSec,
  };
}

export function clearAuthFailures(req) {
  rateState.delete(clientIp(req));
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
  try {
    const secret = await resolveSigningSecret();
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

/* ── Authentification Élève (Téléphone + Nom + Prénom + Mot de passe) ───── */

export function normalizePhone(raw) {
  const s = String(raw || '').trim();
  if (!s) return null;
  let cleaned = s.replace(/[^\d+]/g, '');
  if (cleaned.startsWith('00')) cleaned = '+' + cleaned.slice(2);
  let digits = cleaned.replace(/\D/g, '');
  if (cleaned.startsWith('+')) {
    if (digits.startsWith('2120') && digits.length === 13) {
      digits = '212' + digits.slice(4);
    }
  } else if (digits.startsWith('0') && digits.length === 10) {
    digits = '212' + digits.slice(1);
  } else if (digits.startsWith('2120') && digits.length === 13) {
    digits = '212' + digits.slice(4);
  }
  if (digits.length < 8 || digits.length > 15) return null;
  const normalized = '+' + digits;
  const hash = crypto.createHash('sha256').update(normalized).digest('hex').slice(0, 16);
  const studentId = `st-p-${hash}`;
  return { normalized, studentId };
}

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

async function issueStudentToken(account) {
  const secret = await resolveSigningSecret();
  const iat = Date.now();
  const exp = iat + STUDENT_TOKEN_TTL_MS;
  const jti = crypto.randomBytes(16).toString('hex');
  const displayName = `${account.firstName || ''} ${account.lastName || ''}`.trim();
  const payload = b64url(JSON.stringify({
    role: 'student',
    sub: account.studentId,
    phone: account.phone,
    firstName: account.firstName || '',
    lastName: account.lastName || '',
    name: displayName,
    iat,
    exp,
    jti,
  }));
  const sig = crypto.createHmac('sha256', secret).update(payload).digest('base64url');
  return { token: `${payload}.${sig}`, expiresAt: exp };
}

async function decodeVerifiedStudentPayload(req) {
  const token = extractStudentToken(req);
  if (!token) return null;
  const parts = token.split('.');
  if (parts.length !== 2) return null;
  const [payloadB64, sigB64] = parts;
  try {
    const secret = await resolveSigningSecret();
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

function toPublicStudentUser(payload) {
  if (!payload) return null;
  const firstName = sanitizeStr(payload.firstName || '', 60);
  const lastName = sanitizeStr(payload.lastName || '', 60);
  const displayName = sanitizeStr(payload.name || `${firstName} ${lastName}`.trim(), 120);
  return {
    uid: payload.sub,
    phone: sanitizeStr(payload.phone || '', 40),
    email: '',
    provider: 'phone',
    firstName,
    lastName,
    displayName: displayName || payload.phone || 'Élève',
    photoURL: '',
  };
}

export async function verifyStudentRequest(req) {
  const payload = await decodeVerifiedStudentPayload(req);
  if (!payload) return null;
  return {
    uid: String(payload.sub),
    phone: String(payload.phone || ''),
    firstName: String(payload.firstName || ''),
    lastName: String(payload.lastName || ''),
    name: String(payload.name || `${payload.firstName || ''} ${payload.lastName || ''}`.trim()),
    exp: payload.exp,
  };
}

export async function getStudentAuthStatus(req) {
  const payload = await decodeVerifiedStudentPayload(req);
  if (!payload) {
    return { scope: 'student', authenticated: false, expiresAt: null, user: null };
  }
  return {
    scope: 'student',
    authenticated: true,
    expiresAt: typeof payload.exp === 'number' ? payload.exp : null,
    user: toPublicStudentUser(payload),
  };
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

export async function registerStudentPhone({ phone, firstName, lastName, password, classId } = {}) {
  const norm = normalizePhone(phone);
  if (!norm) {
    return { ok: false, status: 400, error: 'Numéro de téléphone invalide (ex. 06 12 34 56 78).' };
  }
  const fn = sanitizeStr(String(firstName || ''), 60);
  const ln = sanitizeStr(String(lastName || ''), 60);
  if (fn.length < 2 || ln.length < 2) {
    return { ok: false, status: 400, error: 'Saisissez votre prénom et votre nom (2 caractères min.).' };
  }
  const pass = String(password || '');
  if (pass.length < 6 || pass.length > 128) {
    return { ok: false, status: 400, error: 'Choisissez un mot de passe d’au moins 6 caractères.' };
  }
  if (new Set(pass).size < 3) {
    return { ok: false, status: 400, error: 'Mot de passe trop répétitif : utilisez au moins 3 caractères différents.' };
  }

  const { salt, hash } = hashPasscode(pass);
  const now = Date.now();
  const record = {
    studentId: norm.studentId,
    phone: norm.normalized,
    firstName: fn,
    lastName: ln,
    classId: sanitizeStr(String(classId || ''), 60),
    salt,
    hash,
    createdAt: now,
    updatedAt: now,
  };
  const created = await createStudentAccount(record);
  if (!created.ok) {
    return {
      ok: false,
      status: 409,
      error: 'Un compte existe déjà avec ce numéro. Connectez-vous avec votre mot de passe.',
    };
  }
  const issued = await issueStudentToken(record);
  const user = toPublicStudentUser({
    sub: record.studentId,
    phone: record.phone,
    firstName: record.firstName,
    lastName: record.lastName,
  });
  return { ok: true, ...issued, user };
}

export async function authenticateStudentPhone({ phone, password } = {}) {
  const norm = normalizePhone(phone);
  const pass = String(password || '');
  if (!norm || !pass) {
    return { ok: false, status: 400, error: 'Numéro de téléphone et mot de passe requis.' };
  }
  const account = await getStudentAccountByPhone(norm.normalized);
  if (!account || !verifyScrypt(pass, account.salt, account.hash)) {
    return { ok: false, status: 401, error: 'Numéro de téléphone ou mot de passe incorrect.' };
  }
  const issued = await issueStudentToken(account);
  const user = toPublicStudentUser({
    sub: account.studentId,
    phone: account.phone,
    firstName: account.firstName,
    lastName: account.lastName,
  });
  return { ok: true, ...issued, user };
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
