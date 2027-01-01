/* La voix enregistrée d'une leçon animée : les textes à dire, puis les prises montées et calées phrase par phrase.
     node scripts/voix.mjs textes <leçon>               écrit dist/voix-<leçon>/textes.md : une ligne à dire par prise
     node scripts/voix.mjs assemble <leçon> <dossier>   monte 1-01.wav, 1-02.wav… ou 1.wav, 2.wav… et cale la leçon
     node scripts/voix.mjs monte <leçon>                monte les prises faites dans l'onglet « Animations & voix » de l'admin
   Les prises peuvent être en wav, aiff, mp3 ou m4a. macOS les lit et les compresse avec afconvert : aucun paquet à ajouter. */
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { execFileSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';
import { lisVideo } from './video-page.mjs';
import { enMots } from './videos/son.mjs';
import { HZ, PROFIL, monte, mots, nomDePrise, passages, prononce as dicte, regle, textePrise, wav } from '../engines/tikz/src/manim/prises.js';
import { ouvreParole } from '../engines/tikz/src/manim/parole.js';

export { PROFIL, monte, mots, passages, regle };
const RACINE = path.resolve(import.meta.dirname, '..');
const PRONONCE = JSON.parse(fs.readFileSync(path.join(RACINE, 'scripts/videos/prononciations.json'), 'utf8'));

export const prononce = s => dicte(s, PRONONCE);

/** Une prise par phrase, puis une par question, dans l'ordre où le lecteur les demande. */
export async function textesADire(id) {
  const V = await lisVideo(id), prof = await ouvreParole(fs.readFileSync(path.join(RACINE, 'engines/manim_engine.wasm')));
  return { V, chapitres: V.chapitres.map((c, k) => [...c.etapes.map(e => e.texte), ...c.questions.map(q => q.texte)].map((s, i) => {
    const texte = textePrise(s, t => prof.analyse(t).lecture || enMots(t), V.libelles);
    return { prise: `${k + 1}-${String(i + 1).padStart(2, '0')}`, texte, dit: prononce(texte) };
  })) };
}

/* ---------- le son ---------- */
function lisSon(f, tmp) {
  const w = path.join(tmp, 'lu.wav');
  execFileSync('afconvert', ['-f', 'WAVE', '-d', `LEI16@${HZ}`, '-c', '1', f, w]);
  const b = fs.readFileSync(w); let o = 12;
  while (b.toString('latin1', o, o + 4) !== 'data') o += 8 + b.readUInt32LE(o + 4) + (b.readUInt32LE(o + 4) & 1);
  return Float32Array.from({ length: Math.min(b.readUInt32LE(o + 4), b.length - o - 8) >> 1 }, (_, i) => b.readInt16LE(o + 8 + 2 * i) / 32768);
}
function ecrisSon(x, f, tmp) {
  const w = path.join(tmp, 'monte.wav');
  fs.writeFileSync(w, wav(x));
  execFileSync('afconvert', ['-f', 'm4af', '-d', 'aac', '-b', String(1000 * PROFIL.kbit), w, f]);
}

/* ---------- les commandes ---------- */
async function ecrisTextes(id) {
  const { V, chapitres } = await textesADire(id), D = path.join(RACINE, `dist/voix-${id}`), total = chapitres.flat().reduce((s, l) => s + mots(l.texte), 0);
  fs.mkdirSync(D, { recursive: true });
  fs.writeFileSync(path.join(D, 'textes.md'), `# ${V.titre} : textes à dire

**La voix.** Féminine, claire et chaleureuse, un peu lumineuse. Français standard. Une enseignante bienveillante, curieuse et dynamique.
**Le débit.** ${PROFIL.debit} mots par minute en moyenne. Une courte pause après « Définition », « Propriété », « Application » ou « Attention ».
**Le son.** Micro proche, sans écho ni musique. Une prise par ligne, nommée par son numéro : \`1-01.wav\`, \`1-02.wav\`…
**Ou un seul fichier par chapitre**, \`1.wav\`, \`2.wav\`… avec une seconde de silence entre deux lignes, et jamais plus d'une demi-seconde dans une ligne.

${total} mots, environ ${Math.round(total / PROFIL.debit * 60)} secondes. Les mots difficiles sont écrits comme ils se disent.

${chapitres.map((L, k) => `## ${k + 1}. ${V.chapitres[k].titre}\n\n| Prise | À dire | Durée visée |\n|---|---|---|\n${L.map(l => `| ${l.prise} | ${l.dit} | ${(mots(l.texte) / PROFIL.debit * 60).toFixed(1).replace('.', ',')} s |`).join('\n')}`).join('\n\n')}
`);
  fs.writeFileSync(path.join(D, 'textes.json'), JSON.stringify(chapitres.flat().map(({ prise, dit }) => ({ prise, dit })), null, 1));
  console.log(`dist/voix-${id}/textes.md : ${chapitres.flat().length} prises, ${total} mots`);
}
async function assembleVoix(id, dossier) {
  const { V, chapitres } = await textesADire(id), D = path.join(RACINE, 'public/lecons', id), tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'voix-'));
  const trouve = n => ['wav', 'aiff', 'aif', 'm4a', 'mp3'].map(e => path.join(dossier, `${n}.${e}`)).find(f => fs.existsSync(f)), pistes = [], hors = [];
  try {
    for (const [k, L] of chapitres.entries()) {
      const entier = trouve(k + 1); let brutes;
      if (entier) {
        const x = lisSon(entier, tmp), P = passages(x);
        if (P.length !== L.length) throw Error(`${path.basename(entier)} : ${P.length} passages parlés, ${L.length} lignes à dire. Laisser une seconde de silence entre deux lignes.`);
        brutes = P.map(([a, b]) => x.slice(Math.max(0, a - 0.2 * HZ), b + 0.2 * HZ));
      } else brutes = L.map(({ prise }) => { const f = trouve(prise); if (!f) throw Error(`Il manque la prise ${prise}.`); return lisSon(f, tmp); });
      const prises = brutes.map(regle);
      for (const [i, y] of prises.entries()) { const m = mots(L[i].texte), v = m / (y.length / HZ) * 60; if (m > 5 && (v < 0.6 * PROFIL.debit || v > 1.6 * PROFIL.debit)) hors.push(`${L[i].prise} : ${Math.round(v)} mots par minute`); }
      pistes.push(monte(prises));
    }
    // Rien n'est écrit dans la leçon avant que toutes les prises soient bonnes.
    fs.mkdirSync(path.join(D, 'voix'), { recursive: true });
    const f = path.join(D, 'video.json'), J = JSON.parse(fs.readFileSync(f, 'utf8'));
    for (const [k, { x, reperes }] of pistes.entries()) { const fichier = `voix/chapitre-${k + 1}.m4a`; ecrisSon(x, path.join(D, fichier), tmp); J.chapitres[k].narration = { fichier, reperes }; }
    fs.writeFileSync(f, JSON.stringify(J, null, 1));
  } finally { fs.rmSync(tmp, { recursive: true, force: true }); }
  console.log(`${V.titre} : ${pistes.length} chapitres, ${pistes.reduce((s, p) => s + p.reperes.length, 0)} prises calées, ${Math.round(pistes.reduce((s, p) => s + p.x.length / HZ, 0))} s de voix`);
  if (hors.length) console.log(`Débit à réécouter :\n${hors.join('\n')}`);
}
/** Les prises de l'onglet portent le nom de leur texte : on les retrouve, même si l'ordre des phrases a changé. */
async function monteVoix(id) {
  const { chapitres } = await textesADire(id), D = path.join(RACINE, `dist/voix-${id}/prises`), tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'prises-'));
  try {
    for (const { prise, dit } of chapitres.flat()) {
      const f = path.join(D, `${await nomDePrise(dit)}.wav`);
      if (!fs.existsSync(f)) throw Error(`Il manque la prise ${prise} : « ${dit} »`);
      fs.copyFileSync(f, path.join(tmp, `${prise}.wav`));
    }
    await assembleVoix(id, tmp);
  } finally { fs.rmSync(tmp, { recursive: true, force: true }); }
}
if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const [, , commande, id, dossier] = process.argv;
  if (commande === 'textes' && id) await ecrisTextes(id);
  else if (commande === 'assemble' && id && dossier) await assembleVoix(id, path.resolve(dossier));
  else if (commande === 'monte' && id) await monteVoix(id);
  else { console.error('node scripts/voix.mjs textes <leçon>\nnode scripts/voix.mjs monte <leçon>\nnode scripts/voix.mjs assemble <leçon> <dossier des prises>'); process.exit(1); }
}
