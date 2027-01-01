// Les prises de voix d'une leçon : le texte à dire, puis le son coupé, réglé et monté. Sans navigateur ni disque : l'onglet de
// l'admin et `scripts/voix.mjs` font exactement le même travail.
import { decoupe, genre, GENRES, ligne, simple } from './phrase.js';

export const HZ = 48000;
/** Le profil de « Figures de largeur constante » : toutes les leçons parlent de la même façon. */
export const PROFIL = { debit: 147, niveau: -19.7, crete: -2, entre: 0.2, marge: 0.05, kbit: 96 };
/** Un débit hors de cette fourchette se réécoute. */
export const DEBIT = [0.6 * PROFIL.debit, 1.6 * PROFIL.debit];

export const mots = (s) => s.split(/\s+/).filter((m) => /[\p{L}\d]/u.test(m)).length;
/** Les mots difficiles, écrits comme ils se disent. `dico` : prononciations.json. */
export const prononce = (s, dico) => Object.entries(dico).reduce((t, [mot, dit]) => t.replace(new RegExp(`(?<![\\p{L}\\d])${mot}(?=s?(?![\\p{L}\\d]))`, 'gu'), dit), s);

/** Toute une phrase dite en mots, sans ses commandes. `lit(tex)` : la lecture d'une formule. */
export function aDire(phrase, lit) {
  const calcul = ligne(phrase), texte = calcul ? calcul.voix || simple(phrase) : phrase;
  // Le nom des sommets seul suit déjà « arc », « segment », « longueur », etc.
  const oral = (t) => (/^[A-Z]{2}$/.test(t) ? t.split('').join(' ') : lit(t));
  return decoupe(texte).map((p) => (p.tex ? ` ${oral(p.t)} ` : p.t)).join('').replace(/\s+/g, ' ').replace(/ (?=[.,])/g, '').trim();
}
/** Le texte d'une prise, annoncé par « Définition », « Attention »… `libelles` : les annonces propres à la leçon. */
export function textePrise(phrase, lit, libelles) {
  const [g, t] = genre(phrase);
  return `${g ? `${libelles?.[g] ?? GENRES[g]}. ` : ''}${aDire(t, lit)}`;
}
/** Le nom d'une prise vient de son texte : une phrase ajoutée avant elle ne la déplace pas, un texte changé la redemande. */
export async function nomDePrise(dit) {
  const o = new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(dit)));
  return [...o.slice(0, 8)].map((x) => x.toString(16).padStart(2, '0')).join('');
}

const energie = (x, a, b) => { let s = 0; for (let i = a; i < b; i++) s += x[i] * x[i]; return s / Math.max(1, b - a); };
const db = (e) => 10 * Math.log10(Math.max(e, 1e-12)), PAS = HZ / 100;
const SILENCE = -44; // sous ce niveau, dix millisecondes ne contiennent pas de parole

/** Les passages parlés [début, fin], en échantillons. Un silence plus court que `trou` secondes ne coupe pas la phrase. */
export function passages(x, trou = 0.6) {
  const L = [];
  for (let i = 0; i + PAS <= x.length; i += PAS) if (db(energie(x, i, i + PAS)) > SILENCE) {
    const d = L.at(-1);
    if (d && i - d[1] < trou * HZ) d[1] = i + PAS; else L.push([i, i + PAS]);
  }
  return L.filter(([a, b]) => b - a > 0.08 * HZ);
}
/** Coupe les silences du début et de la fin, puis met la prise au niveau de référence sans dépasser la crête. */
export function regle(x) {
  const P = passages(x, Infinity)[0];
  if (!P) throw Error('prise muette');
  const y = x.slice(Math.max(0, P[0] - PROFIL.marge * HZ), Math.min(x.length, P[1] + 2 * PROFIL.marge * HZ));
  let s = 0, n = 0, pic = 0;
  for (let i = 0; i + PAS <= y.length; i += PAS) { const e = energie(y, i, i + PAS); if (db(e) > SILENCE) { s += e; n++; } }
  for (const v of y) pic = Math.max(pic, Math.abs(v));
  const g = Math.min(10 ** ((PROFIL.niveau - db(s / n)) / 20), 10 ** (PROFIL.crete / 20) / pic);
  const bord = 0.008 * HZ;
  return y.map((v, i) => v * g * Math.min(1, i / bord, (y.length - 1 - i) / bord));
}
/** Met les prises bout à bout. Rend le son du chapitre et l'intervalle de chaque phrase, en secondes. */
export function monte(prises) {
  const vide = PROFIL.entre * HZ, x = new Float32Array(prises.reduce((s, y) => s + y.length + vide, 0)), reperes = [];
  let t = 0;
  for (const y of prises) { x.set(y, t); reperes.push([t / HZ, y.length / HZ].map((v) => Math.floor(1e3 * v) / 1e3)); t += y.length + vide; }
  return { x, reperes };
}
/** Un fichier wav, une voie, 16 bits. */
export function wav(x) {
  const b = new DataView(new ArrayBuffer(44 + 2 * x.length)), t = (o, s) => [...s].forEach((c, i) => b.setUint8(o + i, c.charCodeAt(0)));
  t(0, 'RIFF'); b.setUint32(4, 36 + 2 * x.length, true); t(8, 'WAVEfmt '); b.setUint32(16, 16, true); b.setUint16(20, 1, true); b.setUint16(22, 1, true);
  b.setUint32(24, HZ, true); b.setUint32(28, 2 * HZ, true); b.setUint16(32, 2, true); b.setUint16(34, 16, true); t(36, 'data'); b.setUint32(40, 2 * x.length, true);
  for (let i = 0; i < x.length; i++) b.setInt16(44 + 2 * i, Math.round(32767 * Math.max(-1, Math.min(1, x[i]))), true);
  return new Uint8Array(b.buffer);
}
