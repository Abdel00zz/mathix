import { hashPasscode, normalizePhone, verifyAdminRequest, verifyStudentRequest } from './_auth.js';
import { ADMIN_WRITE_NS, isPlainObject, isValidStudentId } from './_crdt.js';
import { extractFirebaseToken, verifyFirebaseIdToken } from './_firebase.js';
import {
  adminDeleteUser,
  adminSetStudentPassword,
  adminUpdateUser,
  getAdminClassSensors,
  getAdminStudentDetail,
  getAdminSyncSnapshot,
  getStudentSyncSnapshot,
  mergeAdminSync,
  mergeStudentSync,
  parseJsonBody,
  persistenceMode,
  setCommonHeaders,
} from './_store.js';

// Identifiants « appareil » anonymes générés côté client (st- + 64 bits aléatoires).
// Tout autre identifiant (comptes téléphone `st-p-<sha256(tél)>`, uid Google) est dérivable
// ou nominatif : il exige un jeton valide, sinon lecture/écriture d'un tiers possible (IDOR).
const ANON_DEVICE_ID_RE = /^st-[0-9a-f]{16}$/;
export function isAnonymousDeviceId(id) {
  return typeof id === 'string' && ANON_DEVICE_ID_RE.test(id);
}

function getQueryParam(req, name) {
  if (req.query && req.query[name] !== undefined) {
    return Array.isArray(req.query[name]) ? req.query[name][0] : String(req.query[name]);
  }
  try {
    const u = new URL(req.url || '/', 'http://localhost');
    return u.searchParams.get(name) || '';
  } catch {
    return '';
  }
}

export default async function handler(req, res) {
  setCommonHeaders(res);
  try {
    if (req.method === 'GET') {
      const scope = getQueryParam(req, 'scope') === 'admin' ? 'admin' : 'student';
      const since = Math.max(0, Number.parseInt(getQueryParam(req, 'since'), 10) || 0);
      const stSince = Math.max(0, Number.parseInt(getQueryParam(req, 'stSince'), 10) || 0);
      const studentId = getQueryParam(req, 'studentId');

      if (scope === 'admin') {
        const isAdmin = await verifyAdminRequest(req);
        if (!isAdmin) {
          return res.status(401).json({ ok: false, error: 'Authentification administrateur requise' });
        }
        const action = getQueryParam(req, 'action');
        if (action === 'student-detail') {
          const detail = await getAdminStudentDetail(studentId);
          return res.status(200).json({
            ok: true,
            backend: 'vercel',
            persistence: persistenceMode,
            scope: 'admin',
            action: 'student-detail',
            ...detail,
          });
        }
        if (action === 'class-sensors') {
          const classId = getQueryParam(req, 'classId');
          const chapterId = getQueryParam(req, 'chapterId');
          const records = await getAdminClassSensors(classId, chapterId);
          return res.status(200).json({
            ok: true,
            backend: 'vercel',
            persistence: persistenceMode,
            scope: 'admin',
            action: 'class-sensors',
            classId,
            chapterId,
            records,
          });
        }
        const snap = await getAdminSyncSnapshot({ since });
        return res.status(200).json({
          ok: true,
          backend: 'vercel',
          persistence: persistenceMode,
          scope: 'admin',
          ...snap,
        });
      }

      const rawFbToken = extractFirebaseToken(req);
      const fbUser = rawFbToken ? await verifyFirebaseIdToken(rawFbToken) : null;
      const phoneUser = fbUser ? null : await verifyStudentRequest(req);
      const readableId = fbUser || phoneUser || isAnonymousDeviceId(studentId) ? studentId : '';
      const snap = await getStudentSyncSnapshot(readableId, { sincePub: since, sinceSt: stSince, fbUser, phoneUser });
      const activeUid = fbUser?.uid || phoneUser?.uid || null;
      return res.status(200).json({
        ok: true,
        backend: 'vercel',
        persistence: persistenceMode,
        scope: 'student',
        authenticated: Boolean(fbUser || phoneUser),
        uid: activeUid,
        ...snap,
      });
    }

    if (req.method === 'POST') {
      const body = await parseJsonBody(req);
      const namespaces = isPlainObject(body?.namespaces) ? body.namespaces : {};
      const events = Array.isArray(body?.events) ? body.events : [];
      const rawOpId = typeof body?.opId === 'string' ? body.opId.trim() : '';
      const opId = /^op_[a-z0-9_]{4,40}$/.test(rawOpId) ? rawOpId : null;
      const reqScope = body?.scope === 'admin' ? 'admin' : 'student';
      const touchesAdminNs = Object.keys(namespaces).some((k) => ADMIN_WRITE_NS.has(k));

      if (reqScope === 'admin' || touchesAdminNs) {
        const isAdmin = await verifyAdminRequest(req);
        if (!isAdmin) {
          return res.status(403).json({
            ok: false,
            error: 'Droits administrateur requis pour publier ou modifier la plateforme',
          });
        }
        const adminAction = typeof body?.adminAction === 'string' ? body.adminAction : '';
        if (adminAction === 'user-update') {
          const r = await adminUpdateUser({ accountId: body?.accountId, patch: body?.patch || {} });
          if (!r.ok) return res.status(r.status || 400).json({ ok: false, error: r.error || 'Mise à jour impossible' });
          const snap = await getAdminSyncSnapshot({ since: 0 });
          return res.status(200).json({ ok: true, backend: 'vercel', persistence: persistenceMode, scope: 'admin', ...(opId ? { opId } : {}), ...snap });
        }
        if (adminAction === 'user-set-password') {
          const r = await adminSetStudentPassword({
            accountId: body?.accountId,
            phone: body?.phone,
            newPassword: body?.newPassword,
            hashFn: hashPasscode,
            normalizePhoneFn: normalizePhone,
          });
          if (!r.ok) return res.status(r.status || 400).json({ ok: false, error: r.error || 'Modification impossible' });
          return res.status(200).json({ ok: true, backend: 'vercel', persistence: persistenceMode, scope: 'admin', ...(opId ? { opId } : {}) });
        }
        if (adminAction === 'user-delete') {
          const r = await adminDeleteUser({ accountId: body?.accountId });
          if (!r.ok) return res.status(r.status || 400).json({ ok: false, error: r.error || 'Suppression impossible' });
          const snap = await getAdminSyncSnapshot({ since: 0 });
          return res.status(200).json({ ok: true, backend: 'vercel', persistence: persistenceMode, scope: 'admin', ...(opId ? { opId } : {}), ...snap });
        }
        const resAdmin = await mergeAdminSync({ namespaces, events });
        return res.status(200).json({
          ok: true,
          backend: 'vercel',
          persistence: persistenceMode,
          scope: 'admin',
          ...(opId ? { opId } : {}),
          ...resAdmin,
        });
      }

      const rawFbToken = extractFirebaseToken(req, body);
      const fbUser = rawFbToken ? await verifyFirebaseIdToken(rawFbToken) : null;
      const phoneUser = fbUser ? null : await verifyStudentRequest(req);
      const studentId = fbUser?.uid || phoneUser?.uid || String(body?.studentId || '').trim();
      if (!fbUser && !phoneUser && !isValidStudentId(studentId)) {
        return res.status(400).json({ ok: false, error: 'Identifiant élève invalide' });
      }
      if (!fbUser && !phoneUser && !isAnonymousDeviceId(studentId)) {
        return res.status(401).json({ ok: false, error: 'Session élève expirée : reconnectez-vous pour synchroniser' });
      }

      const merged = await mergeStudentSync(studentId, namespaces, events, {
        fbUser,
        phoneUser,
        reset: Boolean(body?.reset),
      });
      const sincePub = Math.max(0, Number(body?.sincePub) || 0);
      const pubSnap = sincePub < merged.pubRev
        ? await getStudentSyncSnapshot(studentId, { sincePub: 0, sinceSt: merged.stRev, fbUser, phoneUser })
        : null;

      return res.status(200).json({
        ok: true,
        backend: 'vercel',
        persistence: persistenceMode,
        scope: 'student',
        authenticated: Boolean(fbUser || phoneUser),
        uid: fbUser?.uid || phoneUser?.uid || null,
        ...(opId ? { opId } : {}),
        updated: merged.updated,
        rev: merged.pubRev,
        stRev: merged.stRev,
        student: merged.student,
        ...(pubSnap?.changed ? { overrides: pubSnap.overrides, config: pubSnap.config } : {}),
        syncedAt: Date.now(),
      });
    }

    return res.status(405).json({ ok: false, error: 'Méthode non autorisée' });
  } catch (err) {
    const status = Number(err?.statusCode) || 500;
    return res.status(status).json({
      ok: false,
      error: status >= 500 ? 'Erreur serveur de synchronisation' : String(err?.message || err),
    });
  }
}
