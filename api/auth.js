import {
  accountMessage,
  authenticateAdminPasscode,
  authenticateStudentGoogle,
  authenticateStudentPhone,
  buildStudentCookieHeader,
  checkAuthRateLimit,
  clearAuthFailures,
  countLookup,
  getAuthStatus,
  lookupStudentPhone,
  readPhone,
  recordAuthFailure,
  refreshAdminToken,
  registerStudentPhone,
  resumeStudentSession,
  revokeAdminRequest,
  revokeStudentRequest,
} from './_auth.js';
import {
  appendEvent,
  parseJsonBody,
  persistenceMode,
  setCommonHeaders,
} from './_store.js';

const sessionCookie = (req, issued) =>
  buildStudentCookieHeader(req, issued.token, (issued.expiresAt - Date.now()) / 1000);

/**
 * Demandes d'un élève : `lookup` (ce numéro a-t-il un compte ?), `login`, `register`, `google`.
 * Chaque refus porte un `code` stable ; l'écran affiche le message dans la langue de l'élève.
 */
async function studentPost(req, res, body, action) {
  const num = action === 'google' ? { phone: '' } : readPhone(body?.phone);
  const fail = (status, code, extra = {}) => {
    const minutes = Math.ceil((extra.retryAfterSec || 0) / 60);
    return res.status(status).json({ ok: false, code, minutes, error: accountMessage(code, body?.lang, minutes), ...extra });
  };
  const key = num.phone || 'google';
  const rl = checkAuthRateLimit(req, key);
  if (!rl.allowed) return fail(429, 'locked', { retryAfterSec: rl.retryAfterSec });

  if (action === 'lookup') {
    const retryAfterSec = countLookup(req);
    if (retryAfterSec) return fail(429, 'locked', { retryAfterSec });
    const found = await lookupStudentPhone(num);
    if (!found.ok) return fail(found.status, found.code);
    return res.status(200).json({ ok: true, scope: 'student', exists: found.exists, phone: found.phone });
  }

  const result = action === 'google' ? await authenticateStudentGoogle(req, body)
    : action === 'register' ? await registerStudentPhone(num, body || {})
      : await authenticateStudentPhone(num, body?.password);

  if (!result.ok) {
    if (result.code !== 'password-wrong' && result.code !== 'exists') return fail(result.status, result.code);
    const count = recordAuthFailure(req, key);
    if (count.retryAfterSec) return fail(429, 'locked', { retryAfterSec: count.retryAfterSec });
    return fail(result.status, result.code, { remainingAttempts: count.remainingAttempts });
  }

  clearAuthFailures(req, key);
  res.setHeader('Set-Cookie', sessionCookie(req, result));
  await appendEvent(
    result.created ? 'student-register' : 'student-login',
    `${result.created ? 'Nouveau compte élève' : 'Connexion élève'} (${result.user.displayName})`,
    'eleve'
  );
  return res.status(200).json({
    ok: true,
    backend: 'vercel',
    persistence: persistenceMode,
    scope: 'student',
    created: result.created,
    token: result.token,
    expiresAt: result.expiresAt,
    user: result.user,
  });
}

export default async function handler(req, res) {
  setCommonHeaders(res);
  res.setHeader('Cache-Control', 'no-store');
  try {
    const reqUrl = new URL(req.url || '/', 'http://localhost');
    const queryScope = req.query?.scope ?? reqUrl.searchParams.get('scope') ?? '';

    if (req.method === 'GET') {
      if (queryScope === 'student') {
        const { user, expiresAt, issued } = await resumeStudentSession(req);
        if (issued) res.setHeader('Set-Cookie', sessionCookie(req, issued));
        return res.status(200).json({
          ok: true,
          backend: 'vercel',
          persistence: persistenceMode,
          scope: 'student',
          authenticated: Boolean(user),
          expiresAt,
          user,
        });
      }
      const status = await getAuthStatus(req);
      return res.status(200).json({
        ok: true,
        backend: 'vercel',
        persistence: persistenceMode,
        ...status,
      });
    }

    if (req.method === 'POST') {
      const body = await parseJsonBody(req);
      const scope = String(body?.scope || queryScope || 'admin');
      const action = String(body?.action || 'login');
      if (scope === 'student') return await studentPost(req, res, body, action);

      const rl = checkAuthRateLimit(req);
      if (!rl.allowed) {
        const mins = Math.ceil((rl.retryAfterSec || 60) / 60);
        return res.status(429).json({
          ok: false,
          error: `Accès temporairement bloqué. Réessayez dans ${mins} min.`,
          retryAfterSec: rl.retryAfterSec,
        });
      }

      if (action === 'refresh') {
        const ref = await refreshAdminToken(req);
        if (!ref.ok) {
          return res.status(ref.status || 401).json({ ok: false, error: ref.error });
        }
        return res.status(200).json({
          ok: true,
          backend: 'vercel',
          persistence: persistenceMode,
          mode: ref.mode,
          token: ref.token,
          expiresAt: ref.expiresAt,
        });
      }

      const passcode = String(body?.passcode ?? body?.pass ?? '');
      const result = await authenticateAdminPasscode(passcode);

      if (!result.ok) {
        const fail = recordAuthFailure(req);
        const bodyErr = {
          ok: false,
          error: result.error || 'Authentification refusée.',
          remainingAttempts: fail.remainingAttempts,
        };
        if (fail.retryAfterSec) bodyErr.retryAfterSec = fail.retryAfterSec;
        return res.status(result.status || 401).json(bodyErr);
      }

      clearAuthFailures(req);
      await appendEvent('admin-login', 'Connexion console administration', 'admin');

      return res.status(200).json({
        ok: true,
        backend: 'vercel',
        persistence: persistenceMode,
        mode: result.mode,
        token: result.token,
        expiresAt: result.expiresAt,
      });
    }

    if (req.method === 'DELETE') {
      if (queryScope === 'student') {
        const revoked = await revokeStudentRequest(req);
        res.setHeader('Set-Cookie', buildStudentCookieHeader(req, '', 0));
        return res.status(200).json({ ok: true, scope: 'student', revoked });
      }
      const revoked = await revokeAdminRequest(req);
      if (revoked) {
        await appendEvent('admin-logout', 'Déconnexion console administration', 'admin');
      }
      return res.status(200).json({ ok: true, revoked });
    }

    return res.status(405).json({ ok: false, error: 'Méthode non autorisée' });
  } catch (err) {
    const status = Number(err?.statusCode) || 500;
    return res.status(status).json({
      ok: false,
      error: status >= 500 ? 'Erreur interne d’authentification' : String(err?.message || err),
    });
  }
}
