/* Une vidéo interactive, dans un seul fichier qui s'ouvre sans serveur et sans réseau.
     node scripts/video-page.mjs [nombre-i]              →   dist/video-<id>.html
     node scripts/video-page.mjs nombre-i/naissance      →   un seul chapitre, dans dist/video-<id>-<chapitre>.html
   Le contenu est dans public/lecons/<id>/ : video.json (chapitres, questions) et une scène Manim par chapitre.
   L'image et le son ne sont pas enregistrés : le moteur les calcule en direct, à la forme et à la finesse de l'écran. */
import fs from 'node:fs';
import path from 'node:path';
import { assemble, texte, RACINE } from './pages/assemble.mjs';
import { chargerManim, ouvrirManim, photosDe } from '../engines/tikz/src/manim/moteur.js';
import { genre, GENRES, ligne } from '../engines/tikz/src/manim/phrase.js';

const FICHIER = /\.(mp3|m4a|ogg|wav)$/i, GENRE = { mp3: 'audio/mpeg', m4a: 'audio/mp4', ogg: 'audio/ogg', wav: 'audio/wav' };
/** La taille d'une photo WebP, lue dans son en-tête : { l, h }. */
function tailleWebp(b, nom) {
  const genre = b.toString('latin1', 0, 4) === 'RIFF' && b.toString('latin1', 12, 16);
  if (genre === 'VP8X') return { l: 1 + b.readUIntLE(24, 3), h: 1 + b.readUIntLE(27, 3) };
  if (genre === 'VP8L') { const n = b.readUInt32LE(21); return { l: 1 + (n & 0x3fff), h: 1 + (n >> 14 & 0x3fff) }; }
  if (genre === 'VP8 ') return { l: b.readUInt16LE(26) & 0x3fff, h: b.readUInt16LE(28) & 0x3fff };
  throw Error(`${nom} n'est pas une photo WebP.`);
}
/** Les photos que nomme une scène, lues dans le dossier de sa leçon : leur contenu pour une page, leur taille pour mesurer la scène sans écran. */
export function photosDuDossier(dossier, scene) {
  const photos = {}, mesures = {};
  for (const n of photosDe(scene)) { const b = fs.readFileSync(path.join(RACINE, dossier, n)); mesures[n] = tailleWebp(b, `${dossier}/${n}`); photos[n] = `data:image/webp;base64,${b.toString('base64')}`; }
  return { photos, mesures };
}
/** Le rectangle qu'occupe le dessin d'une image, en unités de la scène : [gauche, droite, bas, haut]. */
function boite(suite, l, [L, H]) {
  let a = [Infinity, Infinity], b = [-Infinity, -Infinity]; const N = { 1: 1, 2: 1, 3: 3, 4: 0 }, u = l / L, vu = (x, y) => { a = [Math.min(a[0], x), Math.min(a[1], y)]; b = [Math.max(b[0], x), Math.max(b[1], y)]; };
  for (let i = 0; i < suite.length;) {
    const fin = i + 11 + suite[i + 10]; let j = i + 11;
    if (suite[i] === -3) for (let q = 0; q < 4; q++) vu(suite[j + 4 * q], suite[j + 4 * q + 1]);
    else if (suite[i] === -4) { if (suite[i + 1] > 0.02) for (let q = 0; q < 4; q++) vu(suite[j + 3 * q], suite[j + 3 * q + 1]); }
    else if (suite[i] >= 0) while (j < fin) { const c = suite[j++]; if (c === 5) { j += 14; continue; } if (c === 6) { j += 2; continue; } if (c === 7 || c === 8) { j += 1 + (c === 7 ? 6 : 4) * suite[j]; continue; } for (let q = 0; q < N[c]; q++, j += 2) vu(suite[j], suite[j + 1]); }
    i = fin;
  }
  if (!(b[0] > a[0])) return null;
  const c = (x, m) => Math.max(0, Math.min(m, x)), x = [c(a[0], l), c(b[0], l)], y = [c(a[1], l * H / L), c(b[1], l * H / L)];
  return [x[0] / u - L / 2, x[1] / u - L / 2, H / 2 - y[1] / u, H / 2 - y[0] / u].map(v => Math.round(100 * v) / 100);
}
/** Lit une vidéo et ouvre chaque scène en 16:9, puis debout, puis étirée sur un écran très large. Rend les chapitres avec leur durée, et les sons enregistrés. */
export async function lisVideo(id) {
  const D = `public/lecons/${id}`, L = JSON.parse(texte(`${D}/video.json`)), commun = L.commun ? texte(`${D}/${L.commun}`) : '';
  await chargerManim(fs.readFileSync(path.join(RACINE, 'engines/manim_engine.wasm')));
  const photos = {}, mesures = {}; // ce que la page affichera, et la place que chaque photo prend ici
  const regarde = scene => { const p = photosDuDossier(D, scene); Object.assign(photos, p.photos); Object.assign(mesures, p.mesures); };
  const chapitres = await Promise.all(L.chapitres.map(async c => {
    const scene = `${commun}\n${texte(`${D}/${c.scene}`)}`; regarde(scene);
    const lit = async forme => {
      const film = await ouvrirManim(Object.entries(forme).reduce((s, [n, v]) => s.replace(new RegExp(`^${n} = .+$`, 'm'), `${n} = ${v}`), scene), { sombre: true, photos: mesures }).catch(e => { throw new Error(`${id}/${c.scene} ${JSON.stringify(forme)}, ligne ${e.ligne - commun.split('\n').length} : ${e.message}`); });
      const { duree, etapes, sons, avis, reglages, cadre } = film;
      // Ce que l'image occupe, demi-seconde par demi-seconde : la caméra de la page s'y règle.
      const boites = forme.HAUT || forme.LARGE ? [] : Array.from({ length: Math.ceil(2 * duree) + 1 }, (_, i) => boite(film.image(Math.min(duree, i / 2), 640), 640, cadre));
      film.ferme(); return { duree, etapes, sons, avis, reglages, cadre, boites };
    };
    const couche = await lit({});
    let narration;
    if (c.narration) {
      const { fichier, reperes } = c.narration;
      // null : une phrase nouvelle, dont la prise manque encore. Un chapitre sans aucune prise n'a pas de fichier.
      const prises = reperes.filter(Boolean), type = prises.length ? GENRE[FICHIER.exec(fichier)?.[1].toLowerCase()] : 'aucun';
      const nombre = couche.etapes.length + c.questions.length;
      if (!type || reperes.length !== nombre || prises.some(([a, d], i) =>
        !Number.isFinite(a + d) || a < 0 || d <= 0 || (i && a < prises[i - 1][0] + prises[i - 1][1] - 1e-6))) {
        throw Error(`${id}/${c.id} attend une piste sonore et ${nombre} intervalles distincts.`);
      }
      narration = { reperes, src: prises.length ? `data:${type};base64,${fs.readFileSync(path.join(RACINE, D, fichier)).toString('base64')}` : undefined };
    }
    return { ...c, narration, scene, ...couche, debout: await lit({ HAUT: 'True' }), etendu: await lit({ LARGE: 21 }) };
  }));
  if (chapitres.some(c => c.narration) && !chapitres.every(c => c.narration)) throw Error(`${id} doit avoir une narration complète.`);
  const fichiers = {}; for (const c of chapitres) for (const s of c.sons) if (FICHIER.test(s.nom)) fichiers[s.nom] ??= `data:${GENRE[FICHIER.exec(s.nom)[1].toLowerCase()]};base64,${fs.readFileSync(path.join(RACINE, D, s.nom)).toString('base64')}`;
  // Un mot se traduit par un terme du lexique de l'application, ou par l'arabe écrit ici.
  const lexique = JSON.parse(texte('public/data/consignes.json')), mots = (L.mots ?? []).map(([mot, ar]) => [mot, lexique[ar]?.ar ?? ar]);
  // Les traductions rédigées pour la scène gardent la priorité. Les autres
  // fiches sont résolues à la construction, sans charger le dictionnaire en lecture.
  if (L.lexiqueMathematique) {
    const entrees = JSON.parse(texte('public/data/lexique-mathematique.json'));
    const texteLu = chapitres.flatMap(c => [...c.etapes.map(e => genre(e.texte)[1]), ...[...c.questions, ...(c.reflexions ?? [])].map(q => q.texte)]).join('\n');
    const locaux = mots.filter(([mot]) => !mot.startsWith('$')).map(([mot]) => new RegExp(`^(?:${mot})$`, 'iu'));
    for (const { fr, ar, alias = [] } of entrees) for (const nom of [fr, ...alias]) {
      const motif = nom.replace(/[.*+?^\x24{}()|[\]\\]/g, '\\$&');
      if (!locaux.some(r => r.test(nom)) && new RegExp(`(?<![\\p{L}-])${motif}(?![\\p{L}-])`, 'iu').test(texteLu)) mots.push([motif, ar]);
    }
  }
  let experience;
  if (L.experience) {
    const scene = commun + '\n' + texte(`${D}/${L.experience.scene}`);
    regarde(scene);
    const essai = await ouvrirManim(scene, { sombre: true, photos: mesures });
    try {
      for (const nom of [L.experience.mesure, L.experience.animation]) {
        if (!essai.reglages.some(r => r.genre === 'curseur' && r.nom === nom)) throw Error(`Curseur manquant dans ${id} : ${nom}`);
      }
      if (essai.avis.length) throw Error(JSON.stringify(essai.avis));
    } finally { essai.ferme(); }
    experience = { ...L.experience, scene };
  }
  return { ...L, id, chapitres, fichiers, photos, mots, experience };
}
/** Ce que la page reçoit d'une vidéo lue : la scène de chaque chapitre, ses questions, et le nom de chaque annonce. */
export function pourLaPage({ commun, fichiers, ...V }) {
  // Chaque définition, propriété ou application porte son numéro dans la vidéo.
  const compte = {}, nom = s => {
    const [g] = genre(s);
    if (!g) return '';
    const libelle = V.libelles?.[g] ?? GENRES[g];
    if (g === 'attention') return libelle;
    compte[g] = (compte[g] ?? 0) + 1;
    return `${libelle} ${compte[g]}`;
  };
  return { ...V, chapitres: V.chapitres.map(({ id, titre, detail, recit, scene, duree, questions, reflexions, etapes, boites, narration }) => ({ id, titre, detail, recit, scene, duree, questions, reflexions, boites, narration, noms: etapes.map(e => (ligne(e.texte) ? '' : nom(e.texte))) })) };
}
export const videos = () => fs.readdirSync(path.join(RACINE, 'public/lecons')).filter(d => fs.existsSync(path.join(RACINE, 'public/lecons', d, 'video.json')));

if (process.argv[1] === import.meta.filename) {
  for (const demande of process.argv.slice(2).length ? process.argv.slice(2) : videos()) {
    const [id, seul] = demande.split('/'), { commun, fichiers, ...V } = await lisVideo(id), sortie = `video-${demande.replace('/', '-')}.html`;
    if (seul) {
      delete V.experience;
      const c = V.chapitres.find(c => c.id === seul); if (!c) throw new Error(`${id} n'a pas de chapitre « ${seul} » : ${V.chapitres.map(c => c.id).join(', ')}.`);
      // L'affiche montre l'image de la première chose à retenir.
      const k = Math.max(0, c.etapes.findIndex(e => /^\\(definition|propriete)\{/.test(e.texte)));
      Object.assign(V, { id: `${id}-${seul}`, titre: c.titre, chapitres: [c], retenir: c.retenir ?? V.retenir, affiche: [0, (c.etapes[k + 1]?.t ?? c.duree) - 0.1] });
    }
    for (const c of V.chapitres) for (const a of [...c.avis, ...c.debout.avis, ...c.etendu.avis]) console.warn(`${c.scene} : ${a.message ?? a}`);
    const video = pourLaPage(V);
    const poids = await assemble({ titre: `${V.titre.replace(/\$/g, '')}, vidéo interactive`, module: 'scripts/videos/page.mjs', options: { video, fichiers }, styles: ['scripts/videos/style.css'], coeurs: { manim: 'manim_engine', calcul: 'calcul' }, sortie });
    const s = V.chapitres.reduce((s, c) => s + c.duree, 0);
    console.log(`dist/${sortie} : ${V.chapitres.length} chapitres (${V.chapitres.map(c => Math.round(c.duree)).join(', ')} s), ${Math.floor(s / 60)} min ${Math.round(s % 60)} s, ${V.chapitres.reduce((n, c) => n + c.questions.length, 0)} questions, ${(poids / 1e6).toFixed(2)} Mo`);
  }
}
