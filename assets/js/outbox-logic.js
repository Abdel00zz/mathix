// outbox-logic.js — Logique pure et testable de la file d'envoi hors ligne
// (isolation par propriétaire sur appareil partagé, récupération des lots `inFlight`,
// déduplication des événements et identifiant d'opération idempotent `opId`).

export const MAX_OUTBOX_EVENTS = 20;

export function createOpId(now = Date.now(), rand = Math.random()) {
  const ts = Math.max(0, Math.floor(now)).toString(36);
  const r = Math.floor(rand * 0xffffffff).toString(36).padStart(6, '0').slice(0, 6);
  return `op_${ts}_${r}`;
}

export function isValidOpId(raw) {
  return typeof raw === 'string' && /^op_[a-z0-9_]{4,40}$/.test(raw);
}

// Une réponse perdue peut suivre une écriture réussie. Conserver aussi le
// curseur envoyé, même si une lecture intermédiaire a avancé la révision.
export function prepareSyncBatch(ownerId, namespaces, events, sincePub, previous) {
  const same = previous && previous.ownerId === ownerId && isValidOpId(previous.opId)
    && JSON.stringify(previous.namespaces) === JSON.stringify(namespaces)
    && JSON.stringify(previous.events) === JSON.stringify(events);
  return {
    ownerId, namespaces, events,
    opId: same ? previous.opId : createOpId(),
    sincePub: same ? (previous.sincePub ?? sincePub) : sincePub,
  };
}

/**
 * Empêche qu'un élève B sur la même tablette ne rejoue l'outbox d'un élève A.
 * Une entrée sans `ownerId` (héritée) est tolérée uniquement si le compte courant est vide
 * ou anonyme local (`st-<16 hex>`).
 */
export function isOwnerMatch(savedOwnerId, currentOwnerId) {
  const saved = String(savedOwnerId || '').trim();
  const current = String(currentOwnerId || '').trim();
  if (!saved) {
    return !current || /^st-[0-9a-f]{16}$/.test(current);
  }
  return Boolean(current && saved === current);
}

export function eventKey(ev) {
  return `${ev?.at || ''}:${ev?.type || ''}:${ev?.message || ''}`;
}

export function dedupeEvents(base = [], incoming = [], limit = MAX_OUTBOX_EVENTS) {
  const seen = new Set();
  const out = [];
  for (const ev of [...base, ...incoming]) {
    if (!ev || typeof ev !== 'object') continue;
    const k = eventKey(ev);
    if (seen.has(k)) continue;
    seen.add(k);
    out.push(ev);
    if (out.length >= limit) break;
  }
  return out;
}

/**
 * Fusionne de manière sûre une sauvegarde outbox au rechargement :
 * - si le propriétaire ne correspond pas → refuse le rejeu (`isolated: true`) ;
 * - sinon, réintègre un éventuel lot `inFlight` interrompu sous les écritures plus récentes
 *   de `saved.namespaces` afin qu'aucune modification ne soit perdue.
 */
export function recoverOutboxEntry(saved, currentOwnerId) {
  if (!saved || typeof saved !== 'object') {
    return { allowed: true, isolated: false, namespaces: {}, events: [], recoveredInFlight: false };
  }
  if (!isOwnerMatch(saved.ownerId, currentOwnerId)) {
    return { allowed: false, isolated: true, namespaces: {}, events: [], recoveredInFlight: false };
  }
  const inFlightNs = (saved.inFlight && typeof saved.inFlight.namespaces === 'object' && saved.inFlight.namespaces)
    ? saved.inFlight.namespaces
    : {};
  const pendingNs = (saved.namespaces && typeof saved.namespaces === 'object') ? saved.namespaces : {};
  const namespaces = { ...inFlightNs, ...pendingNs };

  const inFlightEv = Array.isArray(saved.inFlight?.events) ? saved.inFlight.events : [];
  const pendingEv = Array.isArray(saved.events) ? saved.events : [];
  const events = dedupeEvents(inFlightEv, pendingEv, MAX_OUTBOX_EVENTS);
  const recoveredInFlight = Boolean(Object.keys(inFlightNs).length || inFlightEv.length);

  return { allowed: true, isolated: false, namespaces, events, recoveredInFlight };
}

/**
 * Réinjecte un lot échoué (réseau ou 401/403) dans les collections mémoire `pendingNamespaces`
 * et `pendingEvents` sans écraser des écritures plus récentes sur les mêmes clés.
 */
export function restoreFailedBatch(pendingNamespaces, pendingEvents, failedNamespaces, failedEvents) {
  for (const [k, v] of Object.entries(failedNamespaces || {})) {
    if (!pendingNamespaces.has(k)) pendingNamespaces.set(k, v);
  }
  const merged = dedupeEvents(pendingEvents, failedEvents || [], MAX_OUTBOX_EVENTS);
  pendingEvents.length = 0;
  pendingEvents.push(...merged);
}

export function isPackReady(entry) {
  if (!entry || typeof entry !== 'object') return false;
  if (entry.status) return entry.status === 'ready';
  return Boolean(entry.files > 0 && !(entry.missing?.length));
}
