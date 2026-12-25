// Entrée avec Google : ouvre la fenêtre de Google et rend la preuve d'identité, rien d'autre.
// Le serveur du site l'échange contre sa propre session ; Google n'est plus appelé ensuite.
// Ce module est servi par le site et chargé seulement quand l'écran de connexion s'ouvre :
// un bloqueur de publicité ne peut donc gêner que ce bouton, jamais le reste.
import { initializeApp } from '@firebase/app';
import { GoogleAuthProvider, getAuth, signInWithPopup, signOut } from '@firebase/auth';

const auth = getAuth(initializeApp({
  apiKey: 'AIzaSyCLvv5KNn_tHtQhNlF6IqKHY40-jXeyi48',
  authDomain: 'mathix-5a799.firebaseapp.com',
  projectId: 'mathix-5a799',
  appId: '1:335465310291:web:9a4d1b70273f5c095e7ea6',
}));

const REFUS = {
  'auth/popup-closed-by-user': 'cancelled',
  'auth/cancelled-popup-request': 'cancelled',
  'auth/user-cancelled': 'cancelled',
  'auth/popup-blocked': 'google-popup',
  'auth/operation-not-supported-in-this-environment': 'google-popup',
  'auth/network-request-failed': 'google-blocked',
  'auth/internal-error': 'google-blocked',
  'auth/timeout': 'google-blocked',
  'auth/web-storage-unsupported': 'google-blocked',
};

/** À appeler directement depuis le clic, sinon le navigateur bloque la fenêtre. */
export async function ouvrir(langue) {
  auth.languageCode = langue;
  const provider = new GoogleAuthProvider();
  provider.setCustomParameters({ prompt: 'select_account' });
  try {
    return { preuve: await (await signInWithPopup(auth, provider)).user.getIdToken() };
  } catch (err) {
    console.warn('[Mathix] Connexion Google :', err?.code || err);
    const code = REFUS[err?.code] || 'google-failed';
    return { code: code === 'google-blocked' && navigator.onLine === false ? 'offline' : code };
  }
}

/** Compte Google déjà ouvert ici par une ancienne version de l'application. */
export async function reprendre() {
  await auth.authStateReady();
  return auth.currentUser ? auth.currentUser.getIdToken() : null;
}

export const fermer = () => signOut(auth);
