#!/usr/bin/env node
/**
 * Relit une fiche de révision express contre doc/guides/GUIDE_REVISION_EXPRESS_V2.md.
 *
 *   node scripts/check-revision.mjs <fiche.json> [...]
 *   node scripts/check-revision.mjs <fiche.json> --avant <ancienne.json>
 *
 * Erreurs (code de sortie 1) : ce qui casse l'affichage ou la progression — JSON ou formule
 * invalide, trou ou rang en double, formule d'un titre hors de $…$, mot de consigne sans traduction, renvoi qui ne mène nulle part,
 * figure sans dessin ou sans description, scène Manim qui ne s'ouvre pas sans erreur ni avis, et, avec `--avant`,
 * réponse d'élève perdue.
 * Avertissements : ce qui se relit à la main — phrase longue, réponse d'un trou visible à côté,
 * correction d'un seul bloc, vocabulaire, paragraphe sans image ou sans exercice.
 * Le tableau de bord donne les mesures ; il ne juge pas la qualité du cours.
 */
import fs from 'node:fs';
import path from 'node:path';
import { lireManim } from '../engines/tikz/src/manim/moteur.js';
import { ROOT, formuleNue, texErrors } from './lib/tex.mjs';

const lis = (f) => JSON.parse(fs.readFileSync(f, 'utf8'));
const CONSIGNES = lis(path.join(ROOT, 'public/data/consignes.json'));
const BLOCS = ['idee', 'cadre', 'questions', 'application'];
const MOTS_MAX = 20;
const VOCABULAIRE = [
  [/croissances? comparées?/i, 'écrire « limites usuelles »'], [/terme dominant/i, 'écrire « terme de plus haut degré »'],
  [/l['’]h[oô](?:p|sp)ital/i, 'écrire « nombre dérivé »'], [/développements? limités?/i, 'hors programme'],
  [/—/, 'pas de tiret long'], [/évidemment|trivial|il est clair que/i, 'ne rien dire « évident »'],
  [/il est important de|nous allons|comme on peut le voir|du coup|en gros/i, 'formule vide : la retirer'],
  [/étape \d|conclusion :/i, 'le titre de l’étape suffit'],
];

/** Fin du groupe `{…}` ouvert en `i`. */
function fin(s, i) {
  for (let n = 0, k = i; k < s.length; k++) {
    if (s[k] === '\\') k++;
    else if (s[k] === '{') n++;
    else if (s[k] === '}' && --n === 0) return k;
  }
  return s.length - 1;
}
/** Remplace `\nom[id]{a}{b}` par `par(id, groupes)`. */
function macro(s, nom, groupes, par) {
  const re = new RegExp(`\\\\${nom}(?:\\[([^\\]]*)\\])?(?=\\{)`, 'g');
  let out = '', i = 0, m;
  while ((m = re.exec(s))) {
    out += s.slice(i, m.index);
    let k = re.lastIndex;
    const g = [];
    for (let n = 0; n < groupes && s[k] === '{'; n++) { const f = fin(s, k); g.push(s.slice(k + 1, f)); k = f + 1; }
    out += par(m[1], g);
    i = re.lastIndex = k;
  }
  return out + s.slice(i);
}
/** Le texte tel que l'élève le lit, trous remplis (ou vidés). */
const lu = (s, trou = (r) => `{${r}}`) => {
  const t = macro(macro(macro(macro(macro(s, 'mot', 2, (_, g) => g[1]), 'terme', 2, (_, g) => g[1]), 'voir', 1, () => ''), 'rouge', 1, (_, g) => g[0]), 'bleu', 1, (_, g) => g[0]);
  return macro(t, 'blank', 1, (_, g) => trou(g[0]));
};
const nu = (s) => s.replace(/\\(?:displaystyle|text|dfrac|frac|left|right|[,;!: ])/g, '').replace(/[\s${}]/g, '');

/** Textes d'un contenu : { s, quoi } où `quoi` vaut `texte`, `formule` ou `dessin`. */
function textes(v, quoi = 'texte', out = []) {
  if (typeof v === 'string') out.push({ s: v, quoi });
  else if (Array.isArray(v)) v.forEach((x) => textes(x, quoi, out));
  else if (v && typeof v === 'object') {
    if (v.t === 'tkz' || v.t === 'triangle') out.push({ s: JSON.stringify(v.src ?? v.rows), quoi: 'dessin' });
    else if (v.t === 'eq') out.push({ s: v.text ?? '', quoi: /tikz|xymatrix/.test(v.text) ? 'dessin' : 'formule' });
    else if (v.t === 'calc') for (const r of v.rows ?? []) {
      if (typeof r === 'string') out.push({ s: r, quoi: 'formule' });
      else { const [n = '', ...tex] = [r[4], ...r.slice(0, 4)]; out.push({ s: tex.filter(Boolean).map((x) => `$${x}$`).join(' '), quoi: 'formule' }, { s: n, quoi: 'texte' }); }
    }
    else if (v.t === 'figure') for (const f of v.items ?? [v]) textes([f.legend, f.caption], quoi, out);
    else for (const k of ['title', 'titre', 'label', 'text', 'head', 'items', 'rows', 'parts', 'mots', 'body']) if (k in v) textes(v[k], quoi, out);
  }
  return out;
}
const figures = (v, out = []) => {
  if (Array.isArray(v)) v.forEach((x) => figures(x, out));
  else if (v && typeof v === 'object') { if (v.t === 'figure') out.push(...(v.items ?? [v])); else Object.values(v).forEach((x) => figures(x, out)); }
  return out;
};
const contenu = (b) => [b.body, b.enonce, b.prelim?.items, b.etapes].filter(Boolean);
const lettre = (i) => String.fromCharCode(65 + i);

/** Trous d'une fiche : `rang:nom` → réponse. */
function trous(doc) {
  const T = new Map();
  let n = 0;
  for (const s of doc.sections ?? []) for (const b of s.blocks ?? []) {
    const rang = b.rang ?? ++n;
    n = b.rang === undefined ? n : Math.max(n, b.rang);
    let k = 0;
    for (const { s: t } of textes(contenu(b))) macro(t, 'blank', 1, (id, g) => { k++; T.set(`${rang}:${id ?? k}`, g[0]); return ''; });
  }
  return T;
}

/* ---------- scènes Manim ---------- */
let moteurManim;
const nb = (x) => String(Math.round(x * 100) / 100).replace('.', ',');
/** Code d'une scène : écrit dans la fiche, sinon lu dans `figures/<ref>.py`, à côté du dossier de la fiche. */
function codeDeScene(f, dossier) {
  if (f.code?.trim() || !f.ref || !dossier) return f.code ?? '';
  const p = path.join(dossier, '..', 'figures', `${f.ref}.py`);
  return fs.existsSync(p) ? fs.readFileSync(p, 'utf8') : '';
}
/** Ouvre la scène d'une figure comme le fera la fiche, et la joue d'un bout à l'autre. `dossier` : celui de la fiche. */
export function relireScene(f, dossier) {
  const erreurs = [], avis = [], code = codeDeScene(f, dossier);
  if (!code.trim()) return { erreurs: [f.ref ? `scène « figures/${f.ref}.py » introuvable` : 'scène Manim sans code'], avis };
  moteurManim ??= new WebAssembly.Module(fs.readFileSync(path.join(ROOT, 'engines/manim_engine.wasm')));
  let film;
  try {
    film = lireManim(new WebAssembly.Instance(moteurManim, {}).exports, code);
    const { duree, etapes, cadre } = film, dit = (t) => film.image(t, 390).length;
    const instant = f.instant === undefined ? duree : Number(String(f.instant).replace(',', '.'));
    for (const a of film.avis) erreurs.push(`scène Manim, ligne ${a.ligne} : ${a.message}`);
    for (let k = 0; k <= 40; k++) dit((duree * k) / 40);
    for (const e of etapes) dit(e.t);
    if (!(instant >= 0 && instant <= duree)) erreurs.push(`« instant » vaut ${f.instant}, hors de la scène (0 à ${nb(duree)} s)`);
    else if (!dit(instant)) erreurs.push(`l’image du papier est vide à ${nb(instant)} s : choisir « instant »`);
    // Une figure fixe n'a rien à raconter ; une figure que l'élève règle reste dans l'Atelier.
    const fixe = film.type === 'figure';
    if (film.type === 'dynamique') erreurs.push('scène Manim à régler (curseur ou point) : une fiche s’anime par étapes, sans réglage');
    if (fixe && f.recit) erreurs.push('scène Manim fixe avec « recit » : la place des phrases resterait vide');
    if (!fixe && (etapes.length < 2 || etapes.length > 5)) erreurs.push(`scène Manim en ${etapes.length} étape(s) : 2 à 5, avec self.next_section("…")`);
    if (!fixe && !f.recit) erreurs.push('scène Manim sans « recit »');
    if (!fixe && etapes[0]?.t > 0.05) avis.push('la première phrase arrive après le début de la scène');
    for (const { texte } of fixe ? [] : etapes) {
      erreurs.push(...texErrors('phrase de la scène', texte));
      const n = texte.replace(/\$[^$]*\$/g, 'x').split(/[\s’']+/).filter((m) => /[\p{L}\d]/u.test(m)).length;
      if (n > 16) avis.push(`phrase de la scène de ${n} mots (16 au plus), « ${texte.slice(0, 50)}… »`);
    }
    const [a, b] = String(f.aspect ?? '16/9').split(/[/:]/).map(Number), forme = a / (b || 1);
    if (Math.abs(forme / (cadre[0] / cadre[1]) - 1) > 0.01) avis.push(`« aspect » vaut ${nb(forme)}, le cadre de la scène ${nb(cadre[0] / cadre[1])} : la page bougera`);
    if (cadre[0] > 10) avis.push(`cadre large de ${nb(cadre[0])} unités : textes petits sur un téléphone, écrire config.frame_width = 8`);
    if (duree > 60) avis.push(`scène de ${nb(duree)} s : une minute au plus`);
  } catch (e) {
    erreurs.push(`scène Manim, ${e.ligne ? `ligne ${e.ligne} : ` : ''}${e.message}`);
  } finally { film?.ferme(); }
  return { erreurs, avis };
}

export function relire(doc, avant, dossier) {
  const erreurs = [], avis = [], S = doc.sections ?? [];
  if (doc.format !== 'express') return { erreurs: ['« format » doit valoir « express »'], avis, mesures: {} };
  if (!doc.header?.title) erreurs.push('En-tête : titre manquant');
  if (!doc.accueil?.intro?.length) avis.push('Accueil : pas d’introduction');
  const ids = new Set(S.map((s) => s.id)), lexique = new Set((doc.lexique ?? []).map((l) => l.key)), noms = new Set(), rangs = new Set();
  const sansImage = [], sansExercice = [];
  let idees = 0, apps = 0, etapes = 0, nTrous = 0, longue = 0;
  if (ids.size < S.length) erreurs.push('Deux paragraphes ont le même « id »');

  const lire = (ou, L) => {
    for (const { s, quoi } of L) {
      const t = lu(s);
      if (quoi !== 'dessin') erreurs.push(...texErrors(ou, t));
      macro(s, 'mot', 1, (_, [k]) => { if (!(k in CONSIGNES) && !doc.consignes?.[k]) erreurs.push(`${ou} : consigne « ${k} » sans traduction`); return ''; });
      macro(s, 'terme', 1, (_, [k]) => { if (!lexique.has(k)) erreurs.push(`${ou} : terme « ${k} » absent du lexique`); return ''; });
      if (quoi !== 'texte') continue;
      for (const [re, dit] of VOCABULAIRE) if (re.test(t)) avis.push(`${ou} : « ${re.exec(t)[0]} », ${dit}`);
      for (const [, f] of t.matchAll(/(?<!\$)\$([^$]+)\$(?!\$)/g)) if (/\\(?:lim|int|sum|prod)(?![a-z])/.test(f) && !/\\displaystyle/.test(f)) avis.push(`${ou} : « $${f.slice(0, 40)}$ » sans \\displaystyle`);
      for (const p of t.replace(/\$[^$]*\$/g, 'x').replace(/\\[a-z]+|[{}]/gi, '').split(/[.!?:;]\s|\n/)) {
        const n = p.split(/[\s’']+/).filter((m) => /[\p{L}\d]/u.test(m)).length;
        longue = Math.max(longue, n);
        if (n > MOTS_MAX) avis.push(`${ou} : phrase de ${n} mots, « ${p.trim().slice(0, 60)}… »`);
      }
    }
  };
  /** La réponse d'un trou se lit-elle déjà dans le même passage ? */
  const fuites = (ou, L) => {
    const reste = L.map(({ s }) => lu(s, () => ' ▢ ')).join(' ');
    for (const { s } of L) macro(s, 'blank', 1, (_, [r]) => {
      const mot = /^[\p{L}\s-]{5,}$/u.test(r), cle = nu(r).replace(/^[+-]?\\infty$/, '');
      if (mot ? new RegExp(`(?<!\\p{L})${r.trim()}(?!\\p{L})`, 'iu').test(reste) : cle.length > 4 && nu(reste).includes(cle)) avis.push(`${ou} : la réponse « ${r} » se lit à côté du trou`);
      return '';
    });
  };

  const scene = (ou, f) => {
    if (f?.kind !== 'manim') return;
    const r = relireScene(f, dossier);
    erreurs.push(...r.erreurs.map((e) => `${ou} : ${e}`));
    avis.push(...r.avis.map((a) => `${ou} : ${a}`));
  };
  scene('Accueil', doc.accueil?.figure);

  // Un titre s'affiche en LaTeX : une formule y est toujours écrite entre dollars.
  const titreLatex = (ou, o) => { for (const k of ['title', 'titleAr', 'court', 'titre']) if (o?.[k] && formuleNue(o[k])) erreurs.push(`${ou} : la formule du titre « ${o[k]} » doit être écrite en LaTeX, entre $…$`); };
  titreLatex('En-tête', doc.header);

  S.forEach((s, i) => {
    const A = lettre(i), blocs = s.blocks ?? [];
    titreLatex(A, s);
    if (!s.title) erreurs.push(`${A} : titre manquant`);
    lire(`${A}, titre`, textes([s.title, s.titleAr, s.court]));
    if (!figures(blocs).length) sansImage.push(A);
    if (!blocs.some((b) => b.etapes?.length)) sansExercice.push(A);
    blocs.forEach((b, j) => {
      const ou = `${A}, bloc ${j + 1}${b.title ? ` (${b.title})` : ''}`, L = textes([b.title, ...contenu(b)]);
      if (!BLOCS.includes(b.type)) erreurs.push(`${ou} : type « ${b.type} » inconnu`);
      if (b.rang !== undefined && rangs.has(b.rang)) erreurs.push(`${ou} : rang ${b.rang} déjà pris`);
      rangs.add(b.rang);
      titreLatex(ou, b);
      (b.etapes ?? []).forEach((e, k) => titreLatex(`${ou}, étape ${k + 1}`, e));
      lire(ou, L);
      for (const { s: t } of L) macro(t, 'blank', 1, (id, [r]) => {
        nTrous++;
        if (!r.trim()) erreurs.push(`${ou} : trou sans réponse`);
        if (id && noms.has(id)) erreurs.push(`${ou} : trou « ${id} » en double`);
        if (id) noms.add(id); else avis.push(`${ou} : trou sans nom`);
        return '';
      });
      for (const f of figures(contenu(b))) {
        if (!f.ref && !f.code && !f.src && f.kind !== 'manim') erreurs.push(`${ou} : figure sans dessin`);
        if (!f.alt) erreurs.push(`${ou} : figure sans « alt »`);
        if (f.recit && !f.aspect && f.kind !== 'manim') avis.push(`${ou} : figure racontée sans « aspect », la page bougera`);
        scene(ou, f);
      }
      if (b.type === 'idee') idees++;
      if (b.type === 'idee' && b.title && /^(?:Ces|Cette|Cela|Elles?|Ils?(?! (?:y a|existe|suffit|faut)))\s/.test(L[1]?.s ?? '')) avis.push(`${ou} : la première phrase renvoie au titre`);
      if (!b.etapes) return fuites(ou, L);
      const E = b.etapes;
      apps++; etapes += E.length;
      if (!E.length) erreurs.push(`${ou} : exercice sans correction`);
      if (E.length === 1 && textes(E).length > 3) avis.push(`${ou} : correction d’un seul bloc, à découper`);
      if (b.type === 'application' && E.length > 5) avis.push(`${ou} : ${E.length} étapes, 5 au plus`);
      if (E.length > 1 && E.some((e) => !e.titre)) avis.push(`${ou} : étape sans titre`);
      if (!/\\blank/.test(JSON.stringify(E))) avis.push(`${ou} : correction sans trou`);
      E.forEach((e, k) => fuites(`${ou}, étape ${k + 1}`, textes(e.body)));
    });
  });

  const bilan = S.at(-1)?.bilan ?? [];
  if (bilan.length < 4 || bilan.length > 9) avis.push(`Auto-évaluation : ${bilan.length} phrases (4 à 9)`);
  for (const l of bilan) {
    const m = /^Je sais .+\\voir\{([^}]+)\}$/.exec(l);
    if (!m) avis.push(`Auto-évaluation : « ${String(l).slice(0, 50)} » n’a pas la forme « Je sais… \\voir{id} »`);
    else if (!ids.has(m[1])) erreurs.push(`Auto-évaluation : \\voir{${m[1]}} ne mène à aucun paragraphe`);
  }
  lire('Accueil', textes(doc.accueil?.intro));
  lire('Auto-évaluation', textes(bilan));
  if (sansImage.length) avis.push(`Paragraphes sans image : ${sansImage.join(', ')}`);
  if (sansExercice.length) avis.push(`Paragraphes sans exercice : ${sansExercice.join(', ')}`);
  if (avant) {
    const N = trous(doc);
    for (const [k, r] of trous(avant)) {
      if (!N.has(k)) erreurs.push(`Réponse d’élève perdue : trou ${k} (« ${r} »)`);
      else if (nu(N.get(k)) !== nu(r)) avis.push(`Trou ${k} : « ${r} » est devenu « ${N.get(k)} »`);
    }
    (avant.sections?.at(-1)?.bilan ?? []).forEach((l, i) => { if (l !== bilan[i]) avis.push(`Auto-évaluation : la phrase ${i + 1} a changé, sa case aussi`); });
  }
  const F = figures(S), n = (x, d = 1) => Math.round(x * 10 ** d) / 10 ** d;
  return {
    erreurs, avis,
    mesures: { paragraphes: S.length, idées: idees, exercices: apps, 'étapes par exercice': apps ? n(etapes / apps) : 0, figures: F.length, 'figures racontées': F.filter((f) => f.recit).length, trous: nTrous, 'phrase la plus longue': longue },
  };
}

if (process.argv[1] && path.resolve(process.argv[1]) === path.join(ROOT, 'scripts/check-revision.mjs')) {
  const args = process.argv.slice(2), k = args.indexOf('--avant'), avant = k < 0 ? undefined : lis(args.splice(k, 2)[1]);
  if (!args.length) { console.error('Usage : node scripts/check-revision.mjs <fiche.json> [--avant <ancienne.json>]'); process.exit(2); }
  for (const f of args) {
    let r;
    try { r = relire(lis(f), avant, path.dirname(path.resolve(f))); } catch (e) { r = { erreurs: [`JSON invalide : ${e.message}`], avis: [], mesures: {} }; }
    console.log(`\n${f}\n  ${Object.entries(r.mesures).map(([c, v]) => `${c} : ${v}`).join(' · ')}`);
    for (const e of r.erreurs) console.log(`  ✗ ${e}`);
    for (const a of r.avis) console.log(`  ! ${a}`);
    if (!r.erreurs.length) console.log(r.avis.length ? `  ✓ aucune erreur, ${r.avis.length} point(s) à relire` : '  ✓ conforme au guide');
    if (r.erreurs.length) process.exitCode = 1;
  }
}
