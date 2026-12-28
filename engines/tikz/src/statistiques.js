/* Le serveur reçoit seulement les six nombres ou choix de l'expérience.
   Aucun appel réseau pendant la lecture ou le déplacement de la caméra. */
import { chargerCoeur, experienceRust } from './coeur.js';
import { ErreurTikz } from './expression.js';

const modes = ['remise', 'successif', 'simultane'];
const entier = (x, min, max) => Number.isInteger(x) && x >= min && x <= max;
const invalide = () =>
  new ErreurTikz('Expérience incorrecte. Vérifiez les effectifs, le mode et le nombre de tirages.');

function parametres({ n, k, mode = 'remise', seuil = 1, essais = 1000, graine = 1 }) {
  if (
    !entier(n, 1, 32) ||
    !entier(k, 1, 8) ||
    !modes.includes(mode) ||
    (mode !== 'remise' && k > n) ||
    !entier(seuil, 0, n) ||
    !entier(essais, 1, 250000) ||
    !entier(graine, 0, 0xffffffff)
  )
    throw invalide();
  return { n, k, mode, seuil, essais, graine };
}

// Partagé par la fonction HTTP Node et le navigateur en mode hors ligne.
export function calculLocal(options) {
  const { n, k, mode, seuil, essais, graine } = parametres(options);
  const brut = experienceRust([n, k, modes.indexOf(mode), seuil, essais, graine]);
  if (!brut) throw new ErreurTikz('Le cœur de calcul des expériences est indisponible.');
  const etapes = [];
  for (let i = k + 2; i < brut.length; i += k + 1) etapes.push(Array.from(brut.subarray(i, i + k + 1)));
  return { moteur: 'wasm', cardinal: brut[0], favorables: Array.from(brut.subarray(1, k + 2)), etapes };
}

function resultat(p, r, lieu) {
  const { cardinal, favorables, etapes, moteur } = r;
  const taille = Math.min(32, p.essais);
  const ligne = (v, somme, prec) =>
    Array.isArray(v) &&
    v.length === p.k + 1 &&
    v.every((x, i) => entier(x, prec ? prec[i] : 0, somme)) &&
    v.reduce((a, b) => a + b, 0) === somme;
  if (
    !['rust', 'wasm'].includes(moteur) ||
    !entier(cardinal, 1, 32 ** 8) ||
    !ligne(favorables, cardinal) ||
    !Array.isArray(etapes) ||
    etapes.length !== taille ||
    !etapes.every((v, i) => ligne(v, Math.floor(((i + 1) * p.essais) / taille), etapes[i - 1]))
  )
    throw new ErreurTikz('Résultat de simulation incomplet.');
  return { ...p, lieu, moteur, cardinal, favorables, etapes, observes: etapes.at(-1) };
}

async function distant(p, signal) {
  const controle = new AbortController();
  const stop = () => controle.abort();
  const delai = setTimeout(stop, 3000);
  signal?.addEventListener('abort', stop, { once: true });
  try {
    const r = await fetch('/api/figure-engine', {
      method: 'POST',
      redirect: 'error',
      credentials: 'omit',
      signal: controle.signal,
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(p),
    });
    if (!r.ok) throw new ErreurTikz('Calcul indisponible sur le serveur (' + r.status + ').');
    return resultat(p, await r.json(), 'serveur');
  } finally {
    clearTimeout(delai);
    signal?.removeEventListener('abort', stop);
  }
}

/** Loi exacte et effectifs cumulés du nombre de succès parmi k objets tirés. */
export async function simulerTirages(options, { lieu = 'auto', signal } = {}) {
  const p = parametres(options);
  signal?.throwIfAborted();
  if (!['local', 'serveur', 'auto'].includes(lieu)) throw invalide();
  if (
    lieu === 'serveur' ||
    (lieu === 'auto' && /^https?:$/.test(globalThis.location?.protocol) && globalThis.navigator?.onLine !== false)
  ) {
    try {
      const r = await distant(p, signal);
      signal?.throwIfAborted();
      return r;
    } catch (e) {
      signal?.throwIfAborted();
      if (lieu === 'serveur') throw e;
    }
  }
  await chargerCoeur();
  signal?.throwIfAborted();
  return resultat(p, calculLocal(p), 'local');
}
