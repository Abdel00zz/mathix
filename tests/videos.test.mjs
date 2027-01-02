// Les vidéos interactives de public/lecons (video.json) : chaque scène se lit, l'élève est interrogé à intervalles réguliers,
// et chaque question a une bonne réponse, des erreurs prévues qui en sont, et un extrait à revoir.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { lisVideo, videos } from '../scripts/video-page.mjs';
import { chargerCalcul, juge } from '../engines/tikz/src/exact.js';
import { decoupe, genre, ligne, nue } from '../engines/tikz/src/manim/phrase.js';
import { INSTRUMENTS, aDire, enMots } from '../scripts/videos/son.mjs';

const toutes = await Promise.all(videos().map(lisVideo));
await chargerCalcul(new Response(fs.readFileSync(new URL('../engines/calcul.wasm', import.meta.url))));
const questions = toutes.flatMap((V) => V.chapitres.flatMap((c) => c.questions.map((q, i) => ({ q, c, ou: `${V.id}/${c.id} question ${i + 1}` }))));
const pauses = toutes.flatMap((V) => V.chapitres.flatMap((c) => (c.reflexions ?? []).map((q, i) => ({ q, c, ou: `${V.id}/${c.id} pause ${i + 1}` }))));
const INTERDIT = /(?<![\p{L}])(étapes?|cqfd)(?![\p{L}])|—|–/iu;
const compteMots = (s) => s.replace(/\$(?:\\.|[^$\\])*\$/g, 'x').split(/\s+/).filter((w) => /[\p{L}\d]/u.test(w)).length;

const phrases = toutes.flatMap((V) => [...V.retenir, V.sous, ...V.chapitres.flatMap((c) => [c.titre, ...c.etapes.map((e) => (ligne(e.texte)?.voix ?? genre(e.texte)[1]).replace(/\\textbf\{((?:[^{}]|\{[^}]*\})*)\}/g, '$1')), ...c.questions.flatMap((q) => [q.texte, q.sinon, q.bravo, ...(q.erreurs ?? []).map((e) => e.avis), ...(q.options ?? []).flatMap((o) => [o.x, o.avis]), ...(Array.isArray(q.avis) ? q.avis : [])])])]).filter(Boolean);

test('chaque scène se lit sans avis, et l’élève est interrogé toutes les 25 à 40 secondes', () => {
  assert.ok(toutes.length);
  for (const V of toutes) for (const [k, c] of V.chapitres.entries()) {
    assert.deepEqual([...c.avis, ...c.debout.avis, ...c.etendu.avis], [], `${V.id}/${c.scene}`);
    // Seule l'ouverture peut être un récit : elle le dit (`recit`), et ne demande rien à l'élève.
    if (k < V.chapitres.length - 1) { assert.ok(c.questions.length || c.reflexions?.length || (k === 0 && c.recit), `${V.id}/${c.id} : ni pause ni question`); assert.ok(c.duree >= 25 && c.duree <= 40, `${V.id}/${c.id} : ${c.duree} s`); }
  }
});
test('phrases de vingt mots au plus, sans mot interdit ni tiret long', () => {
  const mal = phrases.flatMap((s) => [...(INTERDIT.test(nue(s)) ? [`interdit : ${s}`] : []), ...s.split(/(?<=[.!?…:])\s+/).filter((p) => compteMots(p) > 20).map((p) => `${compteMots(p)} mots : ${p}`)]);
  assert.deepEqual(mal, []);
});
test('chaque question a une réponse, un mot de félicitation et un extrait à revoir ; chaque pause, une suite', () => {
  for (const { q, c, ou } of [...questions, ...pauses]) {
    assert.ok(q.texte && q.bravo, ou);
    if (q.apres === undefined) assert.ok(c.etapes[q.revoir], `${ou} : extrait ${q.revoir}`);
    else assert.ok(c.etapes[q.apres + 1], `${ou} : le film s’arrête avant la réponse, il lui faut une phrase après ${q.apres}`);
    if (q.type === 'choix') {
      assert.equal(q.options.filter((o) => o.ok).length, 1, ou);
      for (const o of q.options) assert.ok(o.ok || o.avis, `${ou} : ${o.x} sans conseil`);
    } else if (q.type === 'ecrire') {
      assert.ok(q.sinon && juge(q.attend, q.attend).juste, ou);
      const vaut = (q.erreurs ?? []).map((e) => e.vaut);
      for (const [k, v] of vaut.entries()) { const r = juge(v, q.attend, vaut); assert.ok(r.lisible && !r.juste, `${ou} : ${v}`); assert.equal(r.vaut.indexOf(true), k, `${ou} : ${v} reçoit un autre conseil`); }
    } else if (q.type === 'image') {
      const r = c.reglages.find((x) => x.genre === 'point' && x.nom === q.point), [x0, y0, ux, uy] = q.repere, l = Math.min(c.cadre[0], c.debout.cadre[0]), h = Math.min(c.cadre[1], c.debout.cadre[1]);
      assert.ok(r && q.sinon, ou);
      for (const [a, b] of [...q.cibles, ...(q.erreurs ?? []).map((e) => e.en)]) assert.ok(Math.abs(x0 + a * ux) < l / 2 && Math.abs(y0 + b * uy) < h / 2, `${ou} : (${a} ; ${b}) sort de l'image`);
      for (const e of q.erreurs ?? []) assert.ok(!q.cibles.some((t) => String(t) === String(e.en)), `${ou} : ${e.en}`);
    } else if (q.type === 'toucher') {
      assert.ok(q.options.filter((o) => o.ok).length > 1 && q.options.some((o) => !o.ok), ou);
      for (const o of q.options) assert.ok(o.ok || o.avis, `${ou} : ${o.x} sans conseil`);
    } else if (q.type === 'completer') {
      const trous = [...q.lignes.join('').matchAll(/\[\[(\d+)\]\]/g)].map((m) => +m[1]);
      assert.deepEqual([...trous].sort(), q.juste.map((_, i) => i), ou);
      assert.ok(q.juste.every((x, i) => q.tuiles.includes(x) && q.avis[i]) && new Set(q.tuiles).size === q.tuiles.length, ou);
    } else if (q.type === 'pari') assert.ok(q.apres !== undefined && q.options.length > 1 && q.options.every((o) => o.ok === undefined), ou);
    else assert.fail(`${ou} : type ${q.type} inconnu`);
  }
});
test('la scène se recompose sur un écran debout sans changer de durée ni de phrases', () => {
  for (const V of toutes) for (const c of V.chapitres) {
    const d = c.debout, ou = `${V.id}/${c.scene}`;
    assert.ok(d.cadre[0] < d.cadre[1] && c.cadre[0] > c.cadre[1], `${ou} : le cadre ne suit pas l'écran`);
    assert.equal(d.duree, c.duree, ou); assert.deepEqual(d.etapes, c.etapes, ou); assert.deepEqual(d.sons, c.sons, ou);
    // L'élève tire le même point au même endroit du dessin.
    assert.deepEqual(d.reglages.map((r) => [r.nom, r.pas]), c.reglages.map((r) => [r.nom, r.pas]), ou);
    for (const [k, r] of c.reglages.entries()) { const e = d.reglages[k], place = (z, [l, h]) => [(z.x - 0.5) * l, (0.5 - z.y) * h].map((x) => Math.round(1e3 * x)); assert.deepEqual(place(e, d.cadre), place(r, c.cadre), ou); }
  }
});
test('la scène s’étire sur un écran très large : même durée, mêmes phrases, mêmes points à tirer', () => {
  for (const V of toutes) for (const c of V.chapitres) {
    const d = c.etendu, ou = `${V.id}/${c.scene}`;
    assert.equal(d.cadre[0], 21, `${ou} : la largeur demandée par le lecteur est ignorée`); assert.equal(d.cadre[1], c.cadre[1], ou);
    assert.equal(d.duree, c.duree, ou); assert.deepEqual(d.etapes, c.etapes, ou); assert.deepEqual(d.sons, c.sons, ou);
    for (const [k, r] of c.reglages.entries()) { const e = d.reglages[k], place = (z, [l, h]) => [(z.x - 0.5) * l, (0.5 - z.y) * h].map((x) => Math.round(1e3 * x)); assert.deepEqual(place(e, d.cadre), place(r, c.cadre), ou); }
  }
});
test('chaque mot du lexique se rencontre dans la vidéo et se traduit en arabe', () => {
  for (const V of toutes) {
    const dits = V.chapitres.flatMap((c) => [...c.etapes.map((e) => genre(e.texte)[1]), ...[...c.questions, ...(c.reflexions ?? [])].map((q) => q.texte)]).join('\n');
    for (const [mot, ar] of V.mots) {
      assert.match(ar, /[\u0621-\u064a]{2}/, `${mot} : pas de traduction`);
      assert.ok(mot[0] === '$' ? dits.includes(mot) : new RegExp(`(?<![\\p{L}-])(?:${mot})(?![\\p{L}-])`, 'iu').test(dits), `« ${mot} » n'apparaît nulle part`);
    }
  }
});
test('chaque vidéo a une définition, une application et une mise en garde, et ses sons existent', () => {
  for (const V of toutes) {
    const genres = new Set(V.chapitres.flatMap((c) => c.etapes.map((e) => genre(e.texte)[0])));
    for (const g of ['definition', 'application', 'attention']) assert.ok(genres.has(g), `${V.id} : aucune phrase \\${g}{…}`);
    for (const c of V.chapitres) for (const s of c.sons) assert.ok(INSTRUMENTS.includes(s.nom.split(' ')[0]) || V.fichiers[s.nom], `${V.id}/${c.scene} : son « ${s.nom} » inconnu`);
  }
});
test('la voix dit chaque formule en mots', () => {
  assert.equal(enMots('(2i)^2=-4'), '2 i, le tout au carré égale moins 4');
  assert.equal(enMots('z=x+iy'), 'z égale x plus i y');
  assert.equal(enMots('i\\,(3+i)'), 'i facteur de 3 plus i');
  assert.equal(enMots('(3+i)(3-i)'), '3 plus i fois 3 moins i');
  assert.equal(enMots('\\operatorname{Im}(z)=2{,}5'), 'partie imaginaire de z égale 2 virgule 5');
  for (const s of phrases) assert.doesNotMatch(aDire(s, decoupe), /[$\\{}^_=<>+×]/, s);
});
test('un calcul s’écrit ligne par ligne, les signes sur une même colonne', () => {
  assert.deepEqual(ligne('\\ligne{A=4\\pi r^2}{On part de la formule.}'), { lien: '', gauche: 'A', signe: '=', droite: '4\\pi r^2', tex: 'A=4\\pi r^2', voix: 'On part de la formule.', resultat: false });
  const l = ligne('\\resultat{\\iff x\\approx 27{,}3}{}');
  assert.deepEqual([l.lien, l.gauche, l.signe, l.droite, l.voix, l.resultat], ['\\iff', 'x', '\\approx', '27{,}3', '', true]);
  assert.equal(ligne('Une phrase où $x=2$.'), null);
  for (const V of toutes) for (const c of V.chapitres) for (const [k, e] of c.etapes.entries()) {
    const l = ligne(e.texte), ou = `${V.id}/${c.scene} : ${e.texte}`; if (!l) continue;
    assert.ok(k > 0, `${ou} : un calcul suit la phrase qui le pose`);
    assert.ok(l.signe || !l.gauche, `${ou} : pas de signe à aligner`);
    let debut = k; while (ligne(c.etapes[debut].texte)) debut--;
    let fin = k; while (fin < c.etapes.length && ligne(c.etapes[fin].texte)) fin++;
    assert.ok(fin - debut - 1 <= 5, `${ou} : trop de lignes pour un seul calcul`);
    assert.ok(ligne(c.etapes[fin - 1].texte).resultat, `${ou} : la dernière ligne est le résultat`);
  }
});
test('une phrase de genre se reconnaît et se dit sans sa commande', () => {
  assert.deepEqual(genre('\\definition{On note $i^{2}$.}'), ['definition', 'On note $i^{2}$.']);
  assert.deepEqual(genre('Une \\textbf{phrase}.'), ['', 'Une \\textbf{phrase}.']);
  assert.equal(nue('\\attention{Le \\textbf{signe}.}'), 'Le signe.');
});

test('une formule trop longue pour un téléphone se coupe devant un signe, jamais dans une parenthèse', async () => {
  const { termes } = await import('../scripts/videos/redaction.mjs');
  for (const [tex, attendu] of [
    [String.raw`\int_a^b f(x)\,\mathrm dx+\int_b^c f(x)\,\mathrm dx=\int_a^c f(x)\,\mathrm dx`, [String.raw`\int_a^b f(x)\,\mathrm dx`, String.raw`+\int_b^c f(x)\,\mathrm dx`, String.raw`=\int_a^c f(x)\,\mathrm dx`]],
    [String.raw`\Big[x-\dfrac{x^2}2\Big]_0^1+\Big[\dfrac{x^2}2-x\Big]_1^3`, [String.raw`\Big[x-\dfrac{x^2}2\Big]_0^1`, String.raw`+\Big[\dfrac{x^2}2-x\Big]_1^3`]],
    [String.raw`m(b-a)\le\int_a^b f(x)\,\mathrm dx\le M(b-a)`, ['m(b-a)', String.raw`\le\int_a^b f(x)\,\mathrm dx`, String.raw`\le M(b-a)`]],
    ['x^2+2x-3', ['x^2+2x-3']],
  ]) { assert.deepEqual(termes(tex), attendu); assert.equal(termes(tex).join(''), tex); }
});
