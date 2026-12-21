/**
 * assets/js/firebase-client.js — Authentification Google (élèves uniquement) &
 * lecture/écriture directe Cloud Firestore (`firebase-firestore-lite` v11).
 *
 * Optimisations Spark Free Tier (0 $/mois) & haute scalabilité :
 *  - Chargé paresseusement UNIQUEMENT côté élève (`!IS_ADMIN`) : la console `/admin/`
 *    conserve exclusivement son authentification serveur par code d'accès.
 *  - Utilise `firebase-firestore-lite` (REST pur sans WebChannel ouvert en continu) :
 *    empreinte réseau minimale, zéro connexion persistante inutile, scalabilité illimitée.
 *  - Coalescence d'écriture (3,5 s) + déduplication par empreinte JSON canonique :
 *    zéro écriture Firestore redondante si la progression n'a pas changé.
 *  - Fusion CRDT monotone locale ↔ Firestore à la connexion Google : un élève ayant
 *    commencé hors ligne ne perd jamais son travail en se connectant.
 */

const FB_CDN = 'https://www.gstatic.com/firebasejs/11.4.0';

export const FIREBASE_CONFIG = {
  apiKey: 'AIzaSyCLvv5KNn_tHtQhNlF6IqKHY40-jXeyi48',
  authDomain: 'mathix-5a799.firebaseapp.com',
  projectId: 'mathix-5a799',
  storageBucket: 'mathix-5a799.firebasestorage.app',
  messagingSenderId: '335465310291',
  appId: '1:335465310291:web:9a4d1b70273f5c095e7ea6',
};

const STORAGE_GOOGLE_USER = 'mathplus:google-user';
const STORAGE_RESET_AT = 'mathplus:reset-at';

// Connexion « téléphone + mot de passe » 100 % gratuite (sans SMS) : le numéro normalisé
// est mappé sur un identifiant Email/Mot de passe Firebase interne, jamais affiché.
const PHONE_EMAIL_DOMAIN = 'tel.mathix.app';
function phoneFromUser(u) {
  const e = String(u?.email || '');
  return e.endsWith(`@${PHONE_EMAIL_DOMAIN}`) ? `+${e.split('@')[0]}` : '';
}
function publicEmail(u) {
  return phoneFromUser(u) ? '' : String(u?.email || '');
}
function toLightUser(user) {
  const phone = phoneFromUser(user);
  return {
    uid: user.uid,
    email: publicEmail(user),
    phone,
    provider: phone ? 'phone' : 'google',
    displayName: user.displayName || '',
    photoURL: user.photoURL || '',
  };
}

let sdkPromise = null;
let authInstance = null;
let dbInstance = null;
let googleProvider = null;
let currentUser = null;
let lastWrittenHash = '';
let lastPublicFetchAt = 0;
let cachedPublicDoc = null;
let directWriteTimer = null;

function isPlainObj(v) {
  return Boolean(v && typeof v === 'object' && !Array.isArray(v));
}

function clampStr(v, maxLen) {
  return typeof v === 'string' ? v.trim().slice(0, maxLen) : '';
}

/** Purifie récursivement un objet pour Firestore (aucun `undefined`, clés bornées). */
function sanitizeMapForFirestore(raw, maxTopKeys = 120) {
  if (!isPlainObj(raw)) return {};
  let clean;
  try {
    clean = JSON.parse(JSON.stringify(raw));
  } catch {
    return {};
  }
  if (!isPlainObj(clean)) return {};
  const entries = Object.entries(clean).filter(
    ([k, v]) => k && k !== '__proto__' && k !== 'constructor' && k !== 'prototype' && v !== undefined
  );
  if (entries.length <= maxTopKeys) {
    return Object.fromEntries(entries);
  }
  // Au-delà du plafond des règles : on garde les entrées les plus récemment actives
  // (et non les premières par ordre alphabétique, qui écarteraient un chapitre neuf).
  return Object.fromEntries(entries.sort((a, b) => recencyOf(b[1]) - recencyOf(a[1])).slice(0, maxTopKeys));
}

/** Dernière activité connue d'une entrée de progression (lastActiveAt, au besoin imbriqué). */
function recencyOf(v, depth = 0) {
  if (!isPlainObj(v)) return 0;
  let best = Number(v.lastActiveAt) || Number(v.updatedAt) || 0;
  if (depth < 2) {
    for (const child of Object.values(v)) {
      if (isPlainObj(child)) best = Math.max(best, recencyOf(child, depth + 1));
    }
  }
  return best;
}

// Les calculs utilisent le moteur de l’interface, en WASM ou via Axum.
// Firebase garde son format camelCase et ses plafonds par document.
let runSync;

function boundedState(state) {
  return {
    profile: sanitizeMapForFirestore(state.profile, 20),
    progressRevision: sanitizeMapForFirestore(state.progressRevision, 120),
    progressQuiz: sanitizeMapForFirestore(state.progressQuiz, 120),
    progressExercises: sanitizeMapForFirestore(state.progressExercises, 120),
    progressCore: sanitizeMapForFirestore(state.progressCore, 20),
  };
}

function progressFields(state) {
  return {
    profile: state.profile,
    'progress-revision': state.progressRevision,
    'progress-quiz': state.progressQuiz,
    'progress-exercises': state.progressExercises,
    'progress-core': state.progressCore,
  };
}

async function mergeStudentNamespaces(device, remote, signIn = false) {
  const stored = { resetAt: remote.resetAt, profile: remote.profile,
    progressRevision: remote.progressRevision, progressQuiz: remote.progressQuiz,
    progressExercises: remote.progressExercises, progressCore: remote.progressCore };
  const result = await runSync({ op: 'merge-firestore', device, stored, signIn });
  if (!result?.ok || !isPlainObj(result.merged)) throw Error('Fusion Rust indisponible');
  return result.merged;
}

async function buildClientSummary(uid, user, state, updatedAt) {
  const phone = phoneFromUser(user);
  const email = publicEmail(user);
  const record = { ...progressFields(state), updatedAt, displayName: user.displayName || 'Élève' };
  const result = await runSync({ op: 'summarize-student', studentId: uid, record });
  if (!result?.ok || !isPlainObj(result.summary)) throw Error('Résumé Rust indisponible');
  // Firestore conserve un résumé compact, sans le détail des chapitres.
  const { chapters, ...summary } = result.summary;
  return {
    ...summary,
    name: clampStr(summary.name, 80) || 'Élève',
    email: clampStr(email, 160),
    phone: clampStr(phone, 20),
    photoURL: clampStr(user.photoURL, 512),
    authProvider: phone ? 'phone' : 'google',
    classId: clampStr(summary.classId, 48),
    school: clampStr(summary.school, 80),
  };
}

function readLocalStudentState() {
  const parseKey = (k) => {
    try {
      const raw = localStorage.getItem(k);
      const parsed = raw ? JSON.parse(raw) : {};
      return isPlainObj(parsed) ? parsed : {};
    } catch {
      return {};
    }
  };
  let resetAt = 0;
  try {
    resetAt = Math.max(0, Math.trunc(Number(localStorage.getItem(STORAGE_RESET_AT)) || 0));
  } catch {}
  return {
    resetAt,
    profile: parseKey('mathplus:profile'),
    progressRevision: parseKey('mathplus:progress:revision'),
    progressQuiz: parseKey('mathplus:progress:quiz'),
    progressExercises: parseKey('mathplus:progress:exercises'),
    progressCore: parseKey('mathplus:progress:core'),
  };
}

async function ensureFirebaseSdk() {
  if (sdkPromise) return sdkPromise;
  sdkPromise = (async () => {
    const [appMod, authMod, fsMod] = await Promise.all([
      import(`${FB_CDN}/firebase-app.js`),
      import(`${FB_CDN}/firebase-auth.js`),
      import(`${FB_CDN}/firebase-firestore-lite.js`),
    ]);
    const app = appMod.getApps().length ? appMod.getApp() : appMod.initializeApp(FIREBASE_CONFIG);
    authInstance = authMod.getAuth(app);
    authInstance.languageCode = 'fr';
    dbInstance = fsMod.getFirestore(app);
    googleProvider = new authMod.GoogleAuthProvider();
    googleProvider.setCustomParameters({ prompt: 'select_account' });
    return { appMod, authMod, fsMod, auth: authInstance, db: dbInstance, provider: googleProvider };
  })();
  return sdkPromise;
}

function persistCachedGoogleUser(u) {
  try {
    if (!u) localStorage.removeItem(STORAGE_GOOGLE_USER);
    else localStorage.setItem(STORAGE_GOOGLE_USER, JSON.stringify(u));
  } catch {}
}

export async function getFreshFirebaseIdToken() {
  if (!currentUser) return '';
  try {
    return await currentUser.getIdToken(false);
  } catch {
    return '';
  }
}

export function getActiveGoogleUid() {
  return currentUser?.uid || '';
}

/** Lecture directe de `/platform/public` dans Cloud Firestore (cache client 45 s). */
export async function readPublicPlatformDirect({ force = false } = {}) {
  const now = Date.now();
  if (!force && cachedPublicDoc && now - lastPublicFetchAt < 5_000) {
    return cachedPublicDoc;
  }
  try {
    const { fsMod, db } = await ensureFirebaseSdk();
    const snap = await fsMod.getDoc(fsMod.doc(db, 'platform', 'public'));
    lastPublicFetchAt = Date.now();
    if (!snap.exists()) {
      cachedPublicDoc = { exists: false, pubRev: 0, overrides: {}, config: {} };
      return cachedPublicDoc;
    }
    const d = snap.data() || {};
    cachedPublicDoc = {
      exists: true,
      pubRev: Number(d.pubRev) || 1,
      overrides: isPlainObj(d.overrides) ? d.overrides : {},
      config: isPlainObj(d.config) ? d.config : {},
    };
    return cachedPublicDoc;
  } catch {
    return cachedPublicDoc;
  }
}

// `/api/sync` réécrit lui aussi `students/{uid}` côté serveur. Si cette écriture
// tombe entre la lecture et la validation de la transaction ci-dessous, Firestore
// refuse la validation (400 FAILED_PRECONDITION) et le SDK recommence. L'hôte
// fournit ici l'envoi en cours, que l'écriture directe attend avant de lire.
let directWriteGate = null;
export function setDirectWriteGate(fn) {
  directWriteGate = typeof fn === 'function' ? fn : null;
}

/** Écriture directe et dédupliquée de `/students/{uid}` dans Cloud Firestore. */
export async function writeStudentFirestoreDirect({ stRevHint = 0, force = false, reset = false } = {}) {
  if (!currentUser?.uid) return null;
  if (directWriteGate) {
    try {
      await directWriteGate();
    } catch {}
  }
  if (!currentUser?.uid) return null;
  try {
    const { fsMod, db } = await ensureFirebaseSdk();
    const uid = currentUser.uid;
    const now = Math.trunc(Date.now());
    const local = readLocalStudentState();

    if (reset) {
      local.resetAt = now;
      local.progressRevision = {};
      local.progressQuiz = {};
      local.progressExercises = {};
      local.progressCore = {};
      try {
        localStorage.setItem(STORAGE_RESET_AT, String(now));
      } catch {}
    }

    const cleanState = boundedState(local);
    const stateHash = JSON.stringify({ resetAt: local.resetAt, ...cleanState });
    if (!force && !reset && stateHash === lastWrittenHash) {
      return { skipped: true };
    }

    const ref = fsMod.doc(db, 'students', uid);
    // Transaction lecture → fusion → écriture : un autre appareil resté ouvert ne
    // peut plus écraser une progression plus récente (setDoc seul remplaçait tout).
    const docPayload = await fsMod.runTransaction(db, async (txn) => {
      const snap = reset ? null : await txn.get(ref);
      const remote = snap?.exists() ? snap.data() || null : null;
      const remoteResetAt = Number(remote?.resetAt) || 0;
      const state = remote ? boundedState(await mergeStudentNamespaces(local, remote)) : cleanState;
      if (currentUser?.uid !== uid) throw Error('Compte élève modifié');
      const nextStRev = Math.max(1, Math.trunc(Math.max(Number(remote?.stRev) || 0, Number(stRevHint) || 0)) + 1);
      // Conforme à 100 % aux règles strictes `firestore.rules` (isValidStudent)
      const payload = {
        uid,
        email: clampStr(publicEmail(currentUser), 160),
        displayName: clampStr(currentUser.displayName || '', 120),
        photoURL: clampStr(currentUser.photoURL || '', 512),
        stRev: nextStRev,
        updatedAt: now,
        resetAt: Math.max(0, Math.trunc(Number(local.resetAt) || 0), remoteResetAt),
        profile: state.profile,
        progressRevision: state.progressRevision,
        progressQuiz: state.progressQuiz,
        progressExercises: state.progressExercises,
        progressCore: state.progressCore,
        summary: await buildClientSummary(uid, currentUser, state, now),
      };
      if (currentUser?.uid !== uid) throw Error('Compte élève modifié');
      txn.set(ref, payload);
      return payload;
    });
    lastWrittenHash = stateHash;
    return { ok: true, stRev: docPayload.stRev, doc: docPayload };
  } catch (err) {
    console.warn('[Mathix Firestore] Écriture directe élève différée :', err?.message || err);
    return null;
  }
}

export function scheduleDirectFirestoreWrite(delayMs = 3500) {
  if (!currentUser?.uid) return;
  if (directWriteTimer) clearTimeout(directWriteTimer);
  directWriteTimer = setTimeout(() => {
    directWriteTimer = null;
    writeStudentFirestoreDirect({ force: false });
  }, delayMs);
}

/** Connexion élève à la session Google : lit `students/{uid}`, fusionne en CRDT et sauvegarde. */
async function syncStudentOnSignIn(user, { onStudentMerged, onToast } = {}) {
  const { fsMod, db } = await ensureFirebaseSdk();
  const uid = user.uid;
  const local = readLocalStudentState();

  // Pré-remplit prénom / nom depuis le profil Google s'ils sont vides localement
  if (user.displayName && !local.profile.firstName && !local.profile.lastName) {
    const parts = user.displayName.trim().split(/\s+/);
    local.profile = {
      ...local.profile,
      firstName: clampStr(parts[0] || '', 60),
      lastName: clampStr(parts.slice(1).join(' ') || '', 60),
    };
  }

  let remoteDoc = null;
  try {
    const snap = await fsMod.getDoc(fsMod.doc(db, 'students', uid));
    if (snap.exists()) remoteDoc = snap.data() || null;
  } catch (err) {
    // Lecture impossible ≠ compte vierge : ne rien écrire, sinon l'état local
    // (peut-être vide sur ce poste) remplacerait la progression du cloud.
    console.warn('[Mathix Firestore] Lecture initiale élève :', err?.message || err);
    return;
  }

  const pubDoc = await readPublicPlatformDirect({ force: false });

  const remoteStRev = Number(remoteDoc?.stRev) || 0;
  const remoteResetAt = Number(remoteDoc?.resetAt) || 0;
  const finalState = remoteDoc ? await mergeStudentNamespaces(local, remoteDoc, true) : local;
  if (currentUser?.uid !== uid) return;

  if (typeof onStudentMerged === 'function') {
    onStudentMerged({
      stRev: remoteStRev,
      pubRev: pubDoc?.pubRev || 0,
      overrides: pubDoc?.exists ? pubDoc.overrides : undefined,
      config: pubDoc?.exists ? pubDoc.config : undefined,
      student: {
        uid,
        email: user.email || '',
        displayName: user.displayName || '',
        photoURL: user.photoURL || '',
        stRev: remoteStRev,
        ...progressFields(finalState),
      },
    });
  }

  // Persiste l'état unifié dans Cloud Firestore si nouveau compte ou données locales enrichies
  const remoteHash = remoteDoc ? JSON.stringify({ resetAt: remoteResetAt, ...boundedState(remoteDoc) }) : '';
  const mergedHash = JSON.stringify({
    resetAt: Math.max(local.resetAt, remoteResetAt),
    ...boundedState(finalState),
  });

  if (!remoteDoc || remoteHash !== mergedHash) {
    await writeStudentFirestoreDirect({ stRevHint: remoteStRev, force: true });
  } else {
    lastWrittenHash = mergedHash;
  }

  if (typeof onToast === 'function' && sessionStorage.getItem('mathplus:just-signed-in') === '1') {
    sessionStorage.removeItem('mathplus:just-signed-in');
    const label = user.displayName || phoneFromUser(user) || user.email || 'Google';
    onToast(`Connecté (${label}) · progression synchronisée`, 'ok');
  }
}

export async function triggerGoogleSignIn({ onToast } = {}) {
  try {
    const { authMod, auth, provider } = await ensureFirebaseSdk();
    sessionStorage.setItem('mathplus:just-signed-in', '1');
    await authMod.signInWithPopup(auth, provider);
    return true;
  } catch (err) {
    const code = String(err?.code || '');
    if (code === 'auth/popup-closed-by-user' || code === 'auth/cancelled-popup-request') {
      sessionStorage.removeItem('mathplus:just-signed-in');
      return false;
    }
    if (code === 'auth/popup-blocked' || code === 'auth/operation-not-supported-in-this-environment') {
      try {
        const { authMod, auth, provider } = await ensureFirebaseSdk();
        await authMod.signInWithRedirect(auth, provider);
        return true;
      } catch (redirectErr) {
        console.error(
          '[Mathix Firebase] Échec de la redirection Google :',
          String(redirectErr?.code || ''),
          redirectErr?.message || redirectErr
        );
      }
    }
    sessionStorage.removeItem('mathplus:just-signed-in');
    if (typeof onToast === 'function') {
      onToast(
        code === 'auth/unauthorized-domain'
          ? 'Ajoutez ce domaine aux domaines autorisés dans Firebase Console → Authentication'
          : 'Connexion Google interrompue. Vérifiez votre connexion.',
        'warn'
      );
    }
    return false;
  }
}

export async function triggerGoogleSignOut({ onToast } = {}) {
  try {
    const { authMod, auth } = await ensureFirebaseSdk();
    if (directWriteTimer) {
      clearTimeout(directWriteTimer);
      directWriteTimer = null;
      await writeStudentFirestoreDirect({ force: false });
    }
    await authMod.signOut(auth);
    lastWrittenHash = '';
    persistCachedGoogleUser(null);
    if (typeof onToast === 'function') {
      onToast('Déconnecté du compte Google (données locales conservées)', 'ok');
    }
    return true;
  } catch {
    return false;
  }
}

export async function initStudentFirebase({ onAuthState, onStudentMerged, onToast, syncEngine } = {}) {
  runSync = syncEngine;
  if (typeof window === 'undefined' || location.protocol === 'file:') return;
  try {
    const { authMod, auth } = await ensureFirebaseSdk();
    authMod.getRedirectResult(auth).catch((redirectErr) => {
      console.error(
        '[Mathix Firebase] Échec du retour OAuth Google :',
        String(redirectErr?.code || ''),
        redirectErr?.message || redirectErr
      );
    });
    authMod.onAuthStateChanged(auth, async (user) => {
      currentUser = user || null;
      if (user) {
        const lightUser = toLightUser(user);
        persistCachedGoogleUser(lightUser);
        if (typeof onAuthState === 'function') onAuthState(lightUser);
        try {
          await syncStudentOnSignIn(user, { onStudentMerged, onToast });
        } catch (error) {
          console.warn('[Mathix Firestore] Synchronisation différée', error.message);
          onToast?.('Synchronisation différée. Vos données locales sont conservées.', 'warn');
        }
      } else {
        persistCachedGoogleUser(null);
        if (typeof onAuthState === 'function') onAuthState(null);
      }
    });
  } catch (err) {
    console.warn('[Mathix Firebase] Mode local hors ligne actif :', err?.message || err);
  }
}
