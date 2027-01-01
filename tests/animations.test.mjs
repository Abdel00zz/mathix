// Les animations de l'application : le moteur et le lecteur sont communs et chargés une fois ; une animation n'est que son code.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { citees, compileAnimations } from '../scripts/animations.mjs';
import { lisVideo } from '../scripts/video-page.mjs';
import { genre } from '../engines/tikz/src/manim/phrase.js';

const lis = (f) => fs.readFileSync(f, 'utf8'), animations = citees().map(({ id, fichier }) => ({ id, fichier, A: JSON.parse(lis(fichier)) }));
const adresses = (f) => new Set([...lis(f).matchAll(/[\w./-]*\/manim\.js\?v=[0-9a-f]+/g)].map((m) => m[0].slice(m[0].lastIndexOf('/'))));

test('chaque animation citée par un chapitre suit sa source', async () => {
  assert.ok(animations.length);
  assert.deepEqual(await compileAnimations({ ecrit: false }), [], 'lancer npm run build');
});
test('une animation ne pèse que son propre code', () => {
  for (const { id, fichier, A } of animations) {
    // 64 Ko pour cinq chapitres, la première animation : la limite suit le nombre de chapitres.
    assert.ok(fs.statSync(fichier).size < (64 * 1024 * A.chapitres.length) / 5, `${id} : ${fs.statSync(fichier).size} octets pour ${A.chapitres.length} chapitres`);
    assert.doesNotMatch(lis(fichier), /data:|base64/, `${id} : un son ou une image se nomme par son adresse`);
    for (const c of A.chapitres) assert.ok(!c.scene.includes(A.commun.trim()), `${id}/${c.id} : la partie commune est répétée`);
    for (const u of [...Object.values(A.fichiers ?? {}), ...A.chapitres.flatMap((c) => c.narration?.src ?? [])]) assert.ok(fs.existsSync(u.slice(1)), u);
  }
});
test('une animation réduite rejoue les mêmes scènes que sa leçon', async () => {
  for (const { id, A } of animations) {
    const V = await lisVideo(id);
    assert.equal(A.duree, Math.round(V.chapitres.reduce((s, c) => s + c.duree, 0)), id);
    for (const [k, c] of A.chapitres.entries()) {
      assert.equal(`${A.commun}\n${c.scene}`, V.chapitres[k].scene, `${id}/${c.id}`);
      if (c.narration) assert.equal(c.narration.reperes.length, V.chapitres[k].etapes.length + c.questions.length, `${id}/${c.id} : une plage de voix par phrase`);
      assert.ok(V.chapitres[k].etapes.every((e) => genre(e.texte)[1]), `${id}/${c.id}`);
    }
  }
});
test('les fiches et les animations chargent le même moteur, à la même adresse', () => {
  const [seule, ...autres] = new Set(['assets/min/host.min.js', 'assets/min/express-static.min.js', 'vendor/mathix-tikz/animation.js'].flatMap((f) => { const a = [...adresses(f)]; assert.equal(a.length, 1, `${f} : ${a.length} adresse(s) du moteur`); return a; }));
  assert.ok(seule && !autres.length, `${[seule, ...autres]}`);
  assert.ok(fs.statSync('vendor/mathix-tikz/animation.js').size < 96 * 1024, 'le lecteur emporte autre chose que lui-même');
  assert.ok(fs.statSync('vendor/mathix-tikz/animation.css').size < 64 * 1024, 'le style du lecteur grossit');
});
test('hors ligne, une classe qui a une animation emporte le moteur et le lecteur', () => {
  const { classes } = JSON.parse(lis('public/data/offline-packs.json'));
  for (const { id, fichier } of animations) {
    const p = Object.values(classes).find((c) => c.requiredFiles.includes(`/${fichier}`));
    assert.ok(p, `${id} : absente des paquets`);
    for (const n of ['manim.js', 'manim_engine.wasm', 'animation.js', 'animation.css', 'jakarta.woff2', 'arabe.woff2']) assert.ok(p.requiredFiles.includes(`/vendor/mathix-tikz/${n}`), n);
  }
});
test('une leçon qui tient lieu de cours a des questions, et le hors ligne emporte ses photos', () => {
  const classes = fs.readdirSync('public/data/classes').map((f) => JSON.parse(lis(`public/data/classes/${f}`)));
  const cours = classes.flatMap((c) => c.chapters.filter((ch) => !ch.revisions?.length && ch.animations?.length).map((ch) => [c.id, ch.animations[0]]));
  const { classes: paquets } = JSON.parse(lis('public/data/offline-packs.json'));
  for (const [classe, { id, path, questionsCount }] of cours) {
    assert.ok(questionsCount > 0, `${id} : sans question, l'avancée resterait à zéro et le quiz fermé`);
    for (const u of Object.values(JSON.parse(lis(`public/${path}`)).photos ?? {})) assert.ok(paquets[classe].requiredFiles.includes(u), u);
  }
});
