/* ==========================================================================
   « Animations & voix » : une leçon animée se regarde, s'écrit et se dit au même endroit.
   À gauche les chapitres, au centre le film joué par le vrai moteur, à droite sa scène, ses phrases avec leur voix, ses questions.

   Sur l'ordinateur du projet, le serveur local écrit dans public/lecons/ (server/lecons.mjs). En ligne, on lit les leçons et on garde
   un brouillon, que l'on exporte : rien ne s'écrit sur le site.
   Chargé à la demande par l'hôte ; la vue Rust ne pose que le cadre (views/admin.rs).
   ========================================================================== */
import { chargerManim, ouvrirManim, photosDe } from '../../../engines/tikz/src/manim/moteur.js';
import { decoupe, genre, GENRES, simple } from '../../../engines/tikz/src/manim/phrase.js';
import { ouvreParole } from '../../../engines/tikz/src/manim/parole.js';
import { DEBIT, HZ, mots, nomDePrise, PROFIL, prononce, textePrise, wav } from '../../../engines/tikz/src/manim/prises.js';
import { enMots } from '../../../scripts/videos/son.mjs';
import prononciations from '../../../scripts/videos/prononciations.json';
import { ech, monteEditeur } from '../express/editeur-python.js';
import { monteFormulaire, questionNeuve, TYPES_QUESTION } from './formulaire.js';
import { ouvreMicro, prepare } from './micro.js';
import communNeuf from './modele-commun.py';
import sceneNeuve from './modele-scene.py';
import style from './atelier.css';
import { habille, monterManim } from '../../../engines/tikz/src/manim/lecteur.js';

const ONGLETS = { scene: 'Scène', voix: 'Phrases et voix', questions: 'Questions', retenir: 'À retenir', lecon: 'Leçon' };
const s1 = (x) => x.toFixed(1).replace('.', ','), mn = (t) => `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, '0')}`;
const pluriel = (n, x) => `${n} ${x}${n > 1 ? 's' : ''}`;
const slug = (s) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 48);
const ecritJson = (J) => `${JSON.stringify(J, null, 1)}\n`;

/** Les textes entre guillemets d'un programme Python, avec leur place : pour changer une phrase sans chercher sa ligne. */
export function litteraux(code) {
  const L = [], R = /#.*|([rR]?)("""|'''|"|')((?:\\[\s\S]|(?!\2)[\s\S])*?)\2/g;
  for (let m; (m = R.exec(code));) if (m[2]) L.push({ debut: m.index, fin: R.lastIndex, texte: m[1] ? m[3] : m[3].replace(/\\(.)/g, (_, c) => ({ n: '\n', t: '\t' }[c] ?? (/["'\\]/.test(c) ? c : `\\${c}`))) });
  return L;
}
/** Le même texte, écrit en Python. */
export function enPython(t) {
  const g = !t.includes('"') ? '"' : !t.includes("'") ? "'" : '"""';
  return t.includes('\\') && !t.endsWith('\\') ? `r${g}${t}${g}` : `${g}${t.replace(/\\/g, '\\\\')}${g}`;
}

const HTML = `
<header class="lec-tete">
  <label class="lec-choix"><span class="sr-only">Leçon</span><select data-a="choisit"></select></label>
  <button type="button" class="btn sm" data-a="neuve">Nouvelle leçon</button>
  <span class="lec-etat" role="status"></span>
  <span class="lec-actes">
    <button type="button" class="btn sm" data-a="abandonne" hidden>Abandonner les changements</button>
    <button type="button" class="btn sm" data-a="exporte">Exporter</button>
    <button type="button" class="btn sm" data-a="page">Voir la leçon entière</button>
    <button type="button" class="btn sm primary" data-a="enregistre" disabled>Enregistrer</button>
  </span>
</header>
<div class="lec-corps">
  <nav class="lec-chapitres" aria-label="Chapitres"><ol></ol><button type="button" class="btn sm" data-a="chapitre">Ajouter un chapitre</button></nav>
  <section class="lec-vue" aria-label="Aperçu"><div class="lec-film"></div><ul class="lec-controles"></ul></section>
  <section class="lec-edite" aria-label="Édition">
    <div class="st-seg lec-onglets" role="group" aria-label="Partie à modifier">${Object.entries(ONGLETS).map(([k, n]) => `<button type="button" data-o="${k}" aria-pressed="false">${n}</button>`).join('')}</div>
    <div class="lec-panneau"></div>
  </section>
</div>
<dialog class="modal lec-dialogue" aria-labelledby="lec-dt"><form method="dialog"><header class="modal__header"><h2 class="modal__title" id="lec-dt"></h2></header><div class="modal__body"></div><footer class="modal__footer"><button class="btn" value="">Annuler</button><button class="btn primary" value="oui"></button></footer></form></dialog>`;

/**
 * Remplit `hote`. `o` : { wasm, lecons (celles connues à la construction), autorise() (en-têtes de la session), tex(formule) → html, avise(texte, ton) }.
 * Rend aussitôt { place(hote), quitte(), pret } : l'hôte peut redessiner sa page, même pendant l'ouverture ; l'onglet garde son état.
 */
export function monteLecons(hote, o) {
  const racine = Object.assign(document.createElement('div'), { className: 'lec-racine', innerHTML: HTML });
  habille(document, style);
  hote.replaceChildren(racine);
  hote.removeAttribute('aria-busy');
  const q = (s) => racine.querySelector(s), tous = (s) => [...racine.querySelectorAll(s)];
  const etat = q('.lec-etat'), panneau = q('.lec-panneau'), ouvrage = { local: false, liste: [], L: null, k: 0, onglet: 'scene', phrase: 0 };
  let prof = null, lecteur = null, editeur = null, jeton = 0, delai = 0, filet = 0, voixJouee = null;
  const films = new Map(); // code d'une scène → { duree, etapes, avis } ou { faute }
  const dits = new Map(); // phrase → { texte, dit, nom }

  /* ---------- le serveur local, ou les fichiers du site ---------- */
  async function api(reste = '', options = {}) {
    const r = await fetch(`/api/lecons${reste}`, { ...options, headers: { ...o.autorise(), ...options.headers } }), type = r.headers.get('content-type') || '';
    if (type.includes('application/json')) { const J = await r.json(); if (!r.ok || !J.ok) throw Object.assign(Error(J.error || `Erreur ${r.status}`), { code: r.status, ailleurs: J.ailleurs }); return J; }
    if (!r.ok) throw Object.assign(Error(`Erreur ${r.status}`), { code: r.status });
    return r;
  }
  const lisFixe = async (f) => { const r = await fetch(`/public/lecons/${f}`); if (!r.ok || /text\/html/.test(r.headers.get('content-type') || '')) throw Error('Cette leçon n’est pas sur le site.'); return r.text(); };
  async function charge(id) {
    if (ouvrage.local) return api(`?id=${id}`);
    const fichiers = { 'video.json': await lisFixe(`${id}/video.json`) }, J = JSON.parse(fichiers['video.json']);
    await Promise.all([J.commun, ...J.chapitres.map((c) => c.scene), J.experience?.scene].filter(Boolean).map(async (f) => { fichiers[f] = await lisFixe(`${id}/${f}`); }));
    return { id, fichiers, empreintes: {}, prises: [] };
  }

  /* ---------- l'état de la leçon ---------- */
  const garde = {
    cle: (id) => `mathix:brouillon-lecon:${id}`,
    lis(id) { try { return JSON.parse(localStorage.getItem(this.cle(id))); } catch { return null; } },
    ecris(id, v) { try { if (v) localStorage.setItem(this.cle(id), JSON.stringify(v)); else localStorage.removeItem(this.cle(id)); } catch { /* stockage plein : le brouillon reste à l'écran */ } },
  };
  const changes = () => { const { L } = ouvrage; L.fichiers['video.json'] = ecritJson(L.J); return Object.fromEntries(Object.entries(L.fichiers).filter(([f, s]) => s !== L.depart[f])); };
  function note() {
    const { L } = ouvrage, C = changes(), n = Object.keys(C).length;
    garde.ecris(L.id, n ? { fichiers: C, empreintes: L.empreintes, neuve: L.neuve } : null);
    etat.textContent = n ? (ouvrage.local ? `${pluriel(n, 'fichier')} à enregistrer` : 'Brouillon gardé dans ce navigateur') : ouvrage.local ? 'Enregistré' : 'Lecture seule : exportez vos changements';
    etat.classList.toggle('a-faire', n > 0);
    q('[data-a="enregistre"]').disabled = !n || !ouvrage.local;
    q('[data-a="abandonne"]').hidden = !n;
  }
  function pose(lue, brouillon) {
    const J = JSON.parse(lue.fichiers['video.json']), depart = { ...lue.fichiers, 'video.json': ecritJson(J) };
    ouvrage.L = { id: lue.id, neuve: !!lue.neuve, J, fichiers: { ...depart }, depart: lue.neuve ? {} : depart, empreintes: lue.empreintes, prises: new Set(lue.prises) };
    if (brouillon) { Object.assign(ouvrage.L.fichiers, brouillon.fichiers); ouvrage.L.J = JSON.parse(ouvrage.L.fichiers['video.json']); ouvrage.L.empreintes = brouillon.empreintes; }
  }
  const chapitre = () => ouvrage.L.J.chapitres[ouvrage.k];
  const codeDe = (c) => { const { L } = ouvrage, tete = L.J.commun ? `${L.fichiers[L.J.commun] ?? ''}\n` : ''; return { tete, code: `${tete}${L.fichiers[c.scene] ?? ''}` }; };
  /** Les photos que nomme une scène : elles sont posées à côté d'elle. */
  const photosDuCode = (code) => Object.fromEntries(photosDe(code).map((n) => [n, `/public/lecons/${ouvrage.L.id}/${n}`]));
  /** La ligne d'une faute, dans le fichier où elle se trouve. */
  function situe(e, c) {
    const avant = codeDe(c).tete.split('\n').length - 1;
    return !e.ligne ? [0, e.message] : e.ligne > avant ? [e.ligne - avant, `Ligne ${e.ligne - avant} : ${e.message}`] : [0, `${ouvrage.L.J.commun}, ligne ${e.ligne} : ${e.message}`];
  }
  /** La durée et les phrases d'un chapitre, lues une fois par version de son code. */
  async function film(c) {
    const { code } = codeDe(c); let f = films.get(code);
    if (!f) {
      try { const x = await ouvrirManim(code, { sombre: true, photos: photosDuCode(code) }); f = { duree: x.duree, etapes: x.etapes, avis: x.avis }; x.ferme(); } catch (e) { f = { faute: e, duree: 0, etapes: [], avis: [] }; }
      if (films.size > 200) films.clear();
      films.set(code, f);
    }
    return f;
  }
  const phrases = (c, f) => [...f.etapes.map((e) => ({ t: e.t, s: e.texte })), ...c.questions.map((x, i) => ({ question: i, s: x.texte }))];
  async function dite(s) {
    const { libelles } = ouvrage.L.J, cle = `${JSON.stringify(libelles ?? '')}${s}`; let d = dits.get(cle);
    if (!d) { const texte = textePrise(s, (t) => prof.analyse(t).lecture || enMots(t), libelles), dit = prononce(texte, prononciations); d = { texte, dit, nom: await nomDePrise(dit), vise: (mots(texte) / PROFIL.debit) * 60 }; dits.set(cle, d); }
    return d;
  }
  /** Les phrases du chapitre, en mots : une liste déroulante n'affiche pas de formule. */
  const passages = (f) => f.etapes.map((e) => textePrise(e.texte, (t) => prof.analyse(t).lecture || enMots(t), ouvrage.L.J.libelles));
  const formule = (s) => {
    const [g, t] = genre(simple(s));
    return `${g ? `<b class="lec-genre">${GENRES[g]}</b> ` : ''}${decoupe(t).map((p) => { const x = p.tex ? o.tex(p.t) ?? ech(p.t) : ech(p.t); return p.gras || p.ton ? `<b class="${p.ton || 'cle'}">${x}</b>` : x; }).join('')}`;
  };

  /* ---------- le film ---------- */
  async function joue({ debut = false } = {}) {
    const n = ++jeton, c = chapitre(), boite = document.createElement('div'), { code } = codeDe(c);
    const lisait = !lecteur || lecteur.joue || debut, depart = debut || !lecteur ? 0 : lecteur.temps;
    const faux = (e) => { const [l, m] = situe(e, c); if (editeur) { editeur.faute = l; } controle(m); };
    let neuf;
    try { neuf = await monterManim(boite, code, { sombre: true, nu: true, auto: false, depart, photos: photosDuCode(code), surFaute: faux }); } catch (e) { if (n === jeton) { if (debut) { lecteur?.ferme(); lecteur = null; q('.lec-film').replaceChildren(); } faux(e); } return; }
    if (n !== jeton) { neuf.ferme(); return; }
    lecteur?.ferme(); lecteur = neuf;
    q('.lec-film').replaceChildren(boite);
    if (editeur) editeur.faute = 0;
    films.set(code, { duree: neuf.film.duree, etapes: neuf.film.etapes, avis: neuf.film.avis });
    if (lisait && !matchMedia('(prefers-reduced-motion: reduce)').matches) neuf.lis();
    if (ouvrage.onglet === 'voix') await panneauVoix();
    controle(); rail();
  }
  /** Ce qu'une leçon doit respecter, dit pendant qu'on l'écrit. Les mêmes règles que le contrôle des leçons. */
  async function controle(faute) {
    const c = chapitre(), f = await film(c), dernier = ouvrage.k === ouvrage.L.J.chapitres.length - 1, L = [];
    if (c !== chapitre()) return;
    if (faute || f.faute) { q('.lec-controles').innerHTML = `<li class="faux" role="alert">${ech(faute ?? situe(f.faute, c)[1])}</li>`; return; }
    L.push(['', [`${s1(f.duree)} s`, pluriel(f.etapes.length, 'phrase'), pluriel(c.questions.length, 'question')].join(' · ')]);
    if (!dernier && (f.duree < 25 || f.duree > 40)) L.push(['doute', `Ce chapitre dure ${s1(f.duree)} s. Visez entre 25 et 40 s.`]);
    if (!c.questions.length && !c.reflexions?.length && !c.recit) L.push(['doute', 'Ce chapitre ne demande rien à l’élève : il lui faut une pause.']);
    f.etapes.forEach((e, i) => { const n = mots(textePrise(e.texte, (t) => t)); if (n > 20) L.push(['doute', `La phrase ${i + 1} a ${n} mots. Visez 20 mots au plus.`]); if (/[—–]/.test(e.texte)) L.push(['doute', `La phrase ${i + 1} contient un tiret long.`]); });
    for (const x of c.questions) if (x.revoir >= f.etapes.length) L.push(['faux', `« ${x.texte.slice(0, 40)}… » renvoie à une phrase qui n’existe plus.`]);
    if (c.narration && c.narration.reperes.length !== f.etapes.length + c.questions.length) L.push(['faux', 'La voix montée ne suit plus les phrases : montez-la de nouveau.']);
    for (const a of f.avis) L.push(['doute', situe(a, c)[1]]);
    q('.lec-controles').innerHTML = L.map(([k, t]) => `<li class="${k}">${ech(t)}</li>`).join('');
  }
  function rail() {
    const { L, k } = ouvrage;
    q('.lec-chapitres ol').innerHTML = L.J.chapitres.map((c, i) => { const f = films.get(codeDe(c).code); return `<li><button type="button" class="lec-chap" data-k="${i}"${i === k ? ' aria-current="true"' : ''}><b>${i + 1}</b><span>${formule(c.titre)}</span><small>${f?.faute ? 'à corriger' : f ? `${Math.round(f.duree)} s` : ''}</small></button></li>`; }).join('');
  }
  /** Les autres chapitres s'ouvrent ensuite, un par un : leurs durées et leurs phrases servent au compte des prises. */
  async function resume(n) { for (const c of ouvrage.L.J.chapitres) { await film(c); if (n !== jeton || !racine.isConnected) return; rail(); } if (ouvrage.onglet === 'voix') compte(); }

  /* ---------- les panneaux ---------- */
  function change({ rejoue = false } = {}) { note(); clearTimeout(delai); if (rejoue) delai = setTimeout(joue, 300); else controle(); }
  function panneauScene() {
    const { L } = ouvrage, noms = [chapitre().scene, L.J.commun].filter(Boolean);
    panneau.innerHTML = `<div class="lec-outils"><div class="st-seg" role="group" aria-label="Fichier">${noms.map((f, i) => `<button type="button" data-fichier="${ech(f)}" aria-pressed="${!i}">${i ? 'Partagé par les chapitres' : 'Ce chapitre'}</button>`).join('')}</div><button type="button" class="btn sm" data-a="svg">Image SVG</button><button type="button" class="btn sm" data-a="video">Vidéo MP4</button></div>
      <div class="atl-code lec-code"><div class="atl-zone"><pre class="atl-ecran" aria-hidden="true"></pre><textarea class="atl-texte" spellcheck="false" autocapitalize="off" autocomplete="off" autocorrect="off" aria-label="Code de la scène"></textarea></div></div>`;
    editeur?.ferme();
    editeur = monteEditeur(panneau.querySelector('.atl-zone'), { surSortie: () => q('.lec-onglets button[aria-pressed="true"]').focus() });
    let ici = noms[0];
    const montre = (f) => { ici = f; editeur.zone.value = L.fichiers[f] ?? ''; editeur.peins(); panneau.querySelector('.atl-zone').scrollTop = 0; panneau.querySelectorAll('[data-fichier]').forEach((b) => b.setAttribute('aria-pressed', b.dataset.fichier === f)); };
    editeur.zone.addEventListener('input', () => { L.fichiers[ici] = editeur.zone.value; editeur.peins(); change({ rejoue: true }); });
    panneau.querySelector('.lec-outils').addEventListener('click', (e) => { const b = e.target.closest('[data-fichier]'); if (b) montre(b.dataset.fichier); });
    montre(ici);
  }
  function panneauForme(objet, cles) {
    const boite = document.createElement('div'); panneau.append(boite);
    return film(chapitre()).then((f) => monteFormulaire(boite, objet, { cles, passages: passages(f), formule, surChange: () => { change(); rail(); } }));
  }
  function panneauQuestions() {
    const c = chapitre();
    panneau.innerHTML = '';
    c.questions.forEach((x, i) => {
      const b = Object.assign(document.createElement('details'), { className: 'lec-question', open: c.questions.length < 3 });
      b.innerHTML = `<summary><b>Question ${i + 1}</b> ${ech(TYPES_QUESTION[x.type] ?? x.type)}<span>${i ? `<button type="button" class="ib" data-a="monte" data-i="${i}" aria-label="Monter la question">↑</button>` : ''}<button type="button" class="ib" data-a="ote" data-i="${i}" aria-label="Retirer la question">×</button></span></summary>`;
      panneau.append(b);
      const boite = b.appendChild(document.createElement('div'));
      film(c).then((f) => monteFormulaire(boite, x, { cles: Object.keys(x).filter((n) => n !== 'type'), passages: passages(f), formule, surChange: () => change() }));
    });
    panneau.insertAdjacentHTML('beforeend', `<div class="lec-ajout"><label class="lec-champ"><span class="lec-nom">Ajouter une question</span><select data-a="question"><option value="">Choisir un type…</option>${Object.entries(TYPES_QUESTION).map(([t, n]) => `<option value="${t}">${n}</option>`).join('')}</select></label></div>`);
  }
  function panneauRetenir() { const c = chapitre(); c.retenir ??= []; panneau.innerHTML = '<p class="lec-aide">Ce que l’élève relit à la fin du chapitre. Deux phrases suffisent.</p>'; panneauForme(c, ['retenir']); }
  function panneauLecon() {
    const { J } = ouvrage.L, c = chapitre();
    panneau.innerHTML = `<h3 class="lec-h">Ce chapitre</h3>`;
    panneauForme(c, ['titre']).then(() => {
      panneau.insertAdjacentHTML('beforeend', `<div class="lec-ajout"><button type="button" class="btn sm" data-a="avance" ${ouvrage.k ? '' : 'disabled'}>Placer plus tôt</button><button type="button" class="btn sm" data-a="recule" ${ouvrage.k < J.chapitres.length - 1 ? '' : 'disabled'}>Placer plus tard</button><button type="button" class="btn sm danger" data-a="retire" ${J.chapitres.length > 1 ? '' : 'disabled'}>Retirer de la leçon</button></div><h3 class="lec-h">Toute la leçon</h3>`);
      panneauForme(J, Object.keys(J).filter((n) => !['chapitres', 'commun'].includes(n)));
    });
  }

  /* ---------- les phrases et leur voix ---------- */
  const micro = ouvreMicro({ surNiveau: (v) => racine.style.setProperty('--niveau', v) });
  const taises = () => { voixJouee?.pause(); voixJouee = null; speechSynthesis?.cancel(); };
  async function prisesDe(c) { return Promise.all(phrases(c, await film(c)).map(async (x) => ({ ...x, ...await dite(x.s) }))); }
  async function compte() {
    const { L } = ouvrage; let n = 0, t = 0, pret = true;
    for (const c of L.J.chapitres) { if (!films.has(codeDe(c).code)) { pret = false; continue; } for (const x of await prisesDe(c)) { t++; if (L.prises.has(x.nom)) n++; } }
    const b = panneau.querySelector('.lec-compte'); if (!b) return;
    const montee = L.J.chapitres.every((c) => c.narration);
    b.querySelector('progress').max = Math.max(1, t); b.querySelector('progress').value = n;
    b.querySelector('p').textContent = !ouvrage.local ? 'Les voix s’enregistrent sur l’ordinateur où se trouve le projet.' : !pret ? 'Lecture des chapitres…' : n === t ? 'Toutes les phrases sont dites. La voix peut être montée.' : `${n} ${n > 1 ? 'phrases dites' : 'phrase dite'} sur ${t}${montee ? '. La leçon a déjà une voix montée.' : ''}`;
    b.querySelector('[data-a="assemble"]').disabled = !ouvrage.local || !pret || n < t;
    b.querySelector('[data-a="sansvoix"]').hidden = !montee;
  }
  async function panneauVoix() {
    const c = chapitre(), { L } = ouvrage, P = await prisesDe(c);
    if (c !== chapitre() || ouvrage.onglet !== 'voix' || micro.enregistre) return;
    const haut = panneau.scrollTop, i = ouvrage.phrase = Math.min(ouvrage.phrase, Math.max(0, P.length - 1)), x = P[i], code = L.fichiers[c.scene] ?? '', lit = litteraux(code);
    panneau.innerHTML = `<div class="lec-compte"><p role="status"></p><progress aria-label="Phrases dites"></progress><button type="button" class="btn sm" data-a="assemble" disabled>Monter la voix</button><button type="button" class="btn sm" data-a="sansvoix" hidden>Retirer la voix</button></div>
      ${x ? `<div class="lec-souffleur"><p class="lec-dire">${ech(x.dit)}</p>
        <div class="lec-micro"><button type="button" class="lec-rond" data-a="micro" ${ouvrage.local ? '' : 'disabled'} aria-label="Enregistrer la phrase"></button><span class="lec-info">${L.prises.has(x.nom) ? 'Cette phrase est dite.' : `À dire en ${s1(x.vise)} s environ.`}</span>
        ${L.prises.has(x.nom) ? '<button type="button" class="btn sm" data-a="ecoute">Écouter</button><button type="button" class="btn sm" data-a="jette">Jeter</button>' : '<button type="button" class="btn sm" data-a="machine">Entendre la machine</button>'}
        <label class="btn sm lec-son${ouvrage.local ? '' : ' eteint'}">Choisir un son<input type="file" accept="audio/*" data-a="importe" ${ouvrage.local ? '' : 'disabled'}></label></div>
        <p class="lec-aide">Touche R : enregistrer, puis arrêter. La phrase suivante vient seule. Flèches haut et bas : changer de phrase.</p></div>` : ''}
      <ol class="lec-phrases">${P.map((y, j) => { const unique = y.question === undefined && lit.filter((l) => l.texte === y.s).length === 1; return `<li class="${j === i ? 'ici' : ''}${L.prises.has(y.nom) ? ' dite' : ''}"><button type="button" class="lec-phrase" data-p="${j}"${j === i ? ' aria-current="true"' : ''}><small>${y.question === undefined ? mn(y.t) : 'Question'}</small><span>${formule(y.s)}</span><i aria-label="${L.prises.has(y.nom) ? 'dite' : 'à dire'}"></i></button>${j === i && unique ? `<label class="lec-champ"><span class="lec-nom">Changer la phrase</span><textarea rows="1" data-a="phrase" data-p="${j}">${ech(y.s)}</textarea></label>` : j === i && y.question === undefined ? '<p class="lec-aide">Cette phrase est calculée par la scène : changez-la dans le code.</p>' : ''}</li>`; }).join('')}</ol>`;
    panneau.scrollTop = haut;
    compte();
  }
  async function choisisPhrase(j, va = true) {
    const P = await prisesDe(chapitre()); if (!P.length) return;
    ouvrage.phrase = Math.max(0, Math.min(P.length - 1, j)); taises();
    if (va && P[ouvrage.phrase].t !== undefined) { lecteur?.pause(); lecteur?.va(P[ouvrage.phrase].t + 0.01); }
    await panneauVoix(); panneau.querySelector('.lec-phrases .ici')?.scrollIntoView({ block: 'nearest' });
  }
  const info = (t, faux = false) => { const e = panneau.querySelector('.lec-info'); if (e) { e.textContent = t; e.classList.toggle('faux', faux); } };
  /** Coupe, règle et range une prise ; puis passe à la phrase suivante qui n'est pas encore dite. */
  async function range(blob, j) {
    const { L } = ouvrage, P = await prisesDe(chapitre()), x = P[j]; info('Réglage du son…');
    let y; try { y = await prepare(blob); await api(`?id=${L.id}&prise=${x.nom}`, { method: 'PUT', body: wav(y), headers: { 'Content-Type': 'audio/wav' } }); } catch (e) { info(e.message, true); return; }
    L.prises.add(x.nom);
    const v = (mots(x.texte) / (y.length / HZ)) * 60, drole = mots(x.texte) > 5 && (v < DEBIT[0] || v > DEBIT[1]);
    const suite = drole ? j : P.findIndex((z, n) => n > j && !L.prises.has(z.nom));
    if (suite >= 0 && suite !== j) await choisisPhrase(suite); else await panneauVoix();
    if (drole) info(`${v > DEBIT[1] ? 'Trop vite' : 'Trop lent'} : ${Math.round(v)} mots par minute, pour ${PROFIL.debit} visés. Réécoutez.`, true);
  }
  let prend = false;
  async function bascule() {
    if (!ouvrage.local || prend) return;
    const b = panneau.querySelector('.lec-rond'); if (!b) return;
    if (micro.enregistre) { b.classList.remove('prend'); b.setAttribute('aria-label', 'Enregistrer la phrase'); await range(await micro.arrete(), ouvrage.phrase); return; }
    prend = true; taises(); lecteur?.pause();
    if (ouvrage.L.neuve) { info('Enregistrez d’abord la leçon.', true); prend = false; return; }
    try { await micro.commence(); b.classList.add('prend'); b.setAttribute('aria-label', 'Arrêter la prise'); info('Parlez. Touche R pour arrêter.'); } catch (e) { info(e.message, true); }
    prend = false;
  }

  /* ---------- les actions ---------- */
  function demande(titre, corps, oui) {
    const d = q('.lec-dialogue'); d.querySelector('.modal__title').textContent = titre; d.querySelector('.modal__body').innerHTML = corps; d.querySelector('[value="oui"]').textContent = oui; d.returnValue = ''; d.showModal(); d.querySelector('input')?.focus();
    return new Promise((ok) => { d.onclose = () => ok(d.returnValue === 'oui' ? Object.fromEntries(new FormData(d.querySelector('form'))) : null); });
  }
  const telecharge = (nom, blob) => { const a = Object.assign(document.createElement('a'), { href: URL.createObjectURL(blob), download: nom }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 4000); };
  async function enregistre(force = false) {
    const { L } = ouvrage, C = changes(); if (!Object.keys(C).length) return true;
    try {
      const r = await api(`?id=${L.id}`, { method: 'PUT', body: JSON.stringify({ fichiers: C, empreintes: L.empreintes, neuve: L.neuve, force }), headers: { 'Content-Type': 'application/json' } });
      Object.assign(L.empreintes, r.empreintes); Object.assign(L.depart, C); L.neuve = false; note(); return true;
    } catch (e) {
      if (e.code === 409 && e.ailleurs) { if (await demande('Un fichier a changé ailleurs', `<p>${ech(e.message)}</p><p>Votre version remplacera celle du disque. Pour garder celle du disque, annulez puis abandonnez vos changements.</p>`, 'Garder ma version')) return enregistre(true); }
      else o.avise(e.message, 'err');
      return false;
    }
  }
  function onglet(n) {
    if (micro.enregistre) return;
    ouvrage.onglet = n; taises(); editeur?.ferme(); editeur = null; panneau.innerHTML = ''; panneau.scrollTop = 0; panneau.dataset.o = n;
    tous('[data-o]').forEach((b) => b.tagName === 'BUTTON' && b.setAttribute('aria-pressed', b.dataset.o === n));
    ({ scene: panneauScene, voix: panneauVoix, questions: panneauQuestions, retenir: panneauRetenir, lecon: panneauLecon })[n]();
  }
  async function vaChapitre(k) { if (micro.enregistre) return; ouvrage.k = k; ouvrage.phrase = 0; rail(); onglet(ouvrage.onglet); await joue({ debut: true }); resume(jeton); }
  async function ouvre(id, { oublie = false, creee = false } = {}) {
    const n = ++filet; etat.textContent = 'Ouverture…';
    if (oublie) garde.ecris(id, null);
    const b = garde.lis(id); let lue;
    try { lue = b?.neuve ? { id, neuve: true, fichiers: b.fichiers, empreintes: {}, prises: [] } : await charge(id); } catch (e) { etat.textContent = e.message; o.avise(e.message, 'err'); return; }
    if (n !== filet) return;
    pose(lue, b); choix(); note();
    try { localStorage.setItem('mathix:lecon', id); } catch { /* sans importance */ }
    if (b && !creee) o.avise('Votre brouillon est repris.', 'ok');
    await vaChapitre(0);
  }
  function choix() {
    const { liste, L } = ouvrage, la = liste.some((x) => x.id === L?.id);
    q('.lec-choix select').innerHTML = `${L && !la ? `<option value="${L.id}" selected>${ech(L.J.titre)}</option>` : ''}${liste.map((x) => `<option value="${x.id}"${x.id === L?.id ? ' selected' : ''}>${ech(x.titre.replace(/\$/g, ''))}${x.voix ? ' · avec voix' : ''}</option>`).join('')}`;
  }
  const ACTES = {
    async neuve() {
      const r = await demande('Nouvelle leçon', '<label class="lec-champ"><span class="lec-nom">Titre</span><input name="titre" required maxlength="80" placeholder="Les suites géométriques"></label>', 'Créer'); if (!r?.titre?.trim()) return;
      const id = slug(r.titre); if (!id) { o.avise('Ce titre ne donne pas de nom de dossier.', 'err'); return; }
      if (ouvrage.liste.some((x) => x.id === id)) { o.avise('Une leçon porte déjà ce nom.', 'err'); return; }
      const J = { titre: r.titre.trim(), sous: '', commun: 'commun.py', definition: '4K', lexiqueMathematique: true, affiche: [0, 4], chapitres: [{ id: 'debut', titre: 'Premier chapitre', scene: '1-debut.py', retenir: [''], questions: [questionNeuve('choix')] }], retenir: [''], mots: [] };
      garde.ecris(id, { neuve: true, fichiers: { 'video.json': ecritJson(J), 'commun.py': communNeuf, '1-debut.py': sceneNeuve }, empreintes: {} });
      ouvrage.liste.push({ id, titre: J.titre, voix: false }); await ouvre(id, { creee: true });
    },
    async chapitre() {
      const r = await demande('Ajouter un chapitre', '<label class="lec-champ"><span class="lec-nom">Titre</span><input name="titre" required maxlength="60" placeholder="Somme des termes"></label>', 'Ajouter'); if (!r?.titre?.trim()) return;
      const { L } = ouvrage, prise = new Set(L.J.chapitres.map((c) => c.id)); let id = slug(r.titre) || 'chapitre'; for (let i = 2; prise.has(id); i++) id = `${slug(r.titre)}-${i}`;
      const scene = `${L.J.chapitres.length + 1}-${id}.py`; L.fichiers[scene] ??= sceneNeuve;
      L.J.chapitres.push({ id, titre: r.titre.trim(), scene, retenir: [''], questions: [questionNeuve('choix')] }); note(); await vaChapitre(L.J.chapitres.length - 1);
    },
    async retire() { const c = chapitre(); if (!await demande('Retirer ce chapitre ?', `<p>« ${ech(c.titre)} » ne sera plus dans la leçon. Son fichier ${ech(c.scene)} reste sur le disque.</p>`, 'Retirer')) return; ouvrage.L.J.chapitres.splice(ouvrage.k, 1); note(); await vaChapitre(Math.max(0, ouvrage.k - 1)); },
    avance: () => deplace(-1), recule: () => deplace(1),
    enregistre: () => enregistre().then((ok) => ok && o.avise('Leçon enregistrée.', 'ok')),
    async abandonne() { const { L } = ouvrage; if (!await demande('Abandonner les changements ?', '<p>La leçon revient à sa dernière version enregistrée.</p>', 'Abandonner')) return; if (L.neuve) { garde.ecris(L.id, null); ouvrage.L = null; ouvrage.liste = ouvrage.liste.filter((x) => x.id !== L.id); await ouvre(ouvrage.liste[0].id); } else await ouvre(L.id, { oublie: true }); },
    exporte() { const { L } = ouvrage; changes(); telecharge(`${L.id}.lecon.json`, new Blob([JSON.stringify({ mathix: 'lecon', version: 1, id: L.id, fichiers: L.fichiers }, null, 1)], { type: 'application/json' })); },
    async page(b) {
      if (!ouvrage.local) { o.avise('La leçon entière se construit sur l’ordinateur du projet.', 'err'); return; }
      const w = open('', '_blank'); b.disabled = true; etat.textContent = 'Construction de la leçon…';
      try { if (!await enregistre()) throw Error('La leçon n’a pas été enregistrée.'); const r = await api(`?id=${ouvrage.L.id}&action=page`, { method: 'POST' }); const u = URL.createObjectURL(await r.blob()); if (w) w.location = u; else telecharge(`video-${ouvrage.L.id}.html`, await (await fetch(u)).blob()); } catch (e) { w?.close(); o.avise(e.message, 'err'); }
      b.disabled = false; note();
    },
    svg() { if (lecteur) telecharge(`${ouvrage.L.id}-${chapitre().id}.svg`, new Blob([lecteur.film.svg(lecteur.temps)], { type: 'image/svg+xml' })); },
    async video(b) { if (!lecteur) return; b.disabled = true; try { const { fichier } = await lecteur.video({ largeur: 3840, surAvance: (p) => { b.textContent = `${Math.round(100 * p)} %`; } }); telecharge(`${ouvrage.L.id}-${chapitre().id}.${fichier.type.includes('mp4') ? 'mp4' : 'webm'}`, fichier); } catch (e) { o.avise(e.message, 'err'); } b.disabled = false; b.textContent = 'Vidéo MP4'; },
    monte(b) { const l = chapitre().questions, i = +b.dataset.i; [l[i - 1], l[i]] = [l[i], l[i - 1]]; change(); panneauQuestions(); },
    async ote(b) { const i = +b.dataset.i; if (!await demande('Retirer cette question ?', `<p>${formule(chapitre().questions[i].texte) || 'Question vide'}</p>`, 'Retirer')) return; chapitre().questions.splice(i, 1); change(); panneauQuestions(); },
    micro: bascule,
    async ecoute() { taises(); const P = await prisesDe(chapitre()); try { const r = await api(`?id=${ouvrage.L.id}&prise=${P[ouvrage.phrase].nom}`); voixJouee = new Audio(URL.createObjectURL(await r.blob())); await voixJouee.play(); } catch (e) { info(e.message, true); } },
    async jette() { const P = await prisesDe(chapitre()), { nom } = P[ouvrage.phrase]; taises(); try { await api(`?id=${ouvrage.L.id}&prise=${nom}`, { method: 'DELETE' }); ouvrage.L.prises.delete(nom); await panneauVoix(); } catch (e) { info(e.message, true); } },
    async machine() { taises(); const P = await prisesDe(chapitre()), u = new SpeechSynthesisUtterance(P[ouvrage.phrase].dit); u.lang = 'fr-FR'; u.voice = speechSynthesis.getVoices().find((v) => /^fr[-_]FR/i.test(v.lang)) ?? null; speechSynthesis.speak(u); },
    async assemble(b) {
      b.disabled = true; etat.textContent = 'Montage de la voix…';
      try { if (!await enregistre()) throw Error('La leçon n’a pas été enregistrée.'); const r = await api(`?id=${ouvrage.L.id}&action=voix`, { method: 'POST' }); pose(r); films.clear(); note(); rail(); await panneauVoix(); controle(); o.avise('La voix est montée et calée sur les phrases.', 'ok'); } catch (e) { note(); o.avise(e.message, 'err'); compte(); }
    },
    async sansvoix() { if (!await demande('Retirer la voix ?', '<p>La leçon redevient muette. Les sons montés restent sur le disque.</p>', 'Retirer')) return; for (const c of ouvrage.L.J.chapitres) delete c.narration; change(); compte(); },
  };
  async function deplace(d) { const l = ouvrage.L.J.chapitres, i = ouvrage.k, j = i + d; [l[i], l[j]] = [l[j], l[i]]; ouvrage.k = j; note(); rail(); onglet('lecon'); controle(); }

  racine.addEventListener('click', (e) => {
    const c = e.target.closest('[data-k]'); if (c) { vaChapitre(+c.dataset.k); return; }
    const g = e.target.closest('button[data-o]'); if (g) { onglet(g.dataset.o); return; }
    const p = e.target.closest('button[data-p]'); if (p) { if (!micro.enregistre) choisisPhrase(+p.dataset.p); return; }
    const b = e.target.closest('button[data-a]'); if (b) { e.preventDefault(); ACTES[b.dataset.a]?.(b); }
  });
  racine.addEventListener('change', async (e) => {
    const t = e.target;
    if (t.dataset.a === 'choisit') { if (micro.enregistre) { choix(); return; } ouvre(t.value); }
    if (t.dataset.a === 'question' && t.value) { chapitre().questions.push(questionNeuve(t.value)); change(); panneauQuestions(); panneau.querySelector('.lec-question:last-of-type').open = true; }
    if (t.dataset.a === 'importe' && t.files[0]) range(t.files[0], ouvrage.phrase);
    if (t.dataset.a === 'phrase') {
      const c = chapitre(), { L } = ouvrage, y = (await film(c)).etapes[+t.dataset.p], l = litteraux(L.fichiers[c.scene]).filter((x) => x.texte === y?.texte);
      if (l.length !== 1 || !t.value.trim()) return;
      L.fichiers[c.scene] = L.fichiers[c.scene].slice(0, l[0].debut) + enPython(t.value.trim()) + L.fichiers[c.scene].slice(l[0].fin);
      note(); clearTimeout(delai); joue();
    }
  });
  const touche = (e) => {
    if (!racine.isConnected || ouvrage.onglet !== 'voix' || e.ctrlKey || e.metaKey || e.altKey || q('.lec-dialogue').open || e.target.closest?.('input, textarea, select')) return;
    if (e.key === 'r' || e.key === 'R') { e.preventDefault(); if (!e.repeat) bascule(); }
    if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && !micro.enregistre) { e.preventDefault(); choisisPhrase(ouvrage.phrase + (e.key === 'ArrowDown' ? 1 : -1)); }
  };
  document.addEventListener('keydown', touche);
  racine.addEventListener('keydown', (e) => { if ((e.ctrlKey || e.metaKey) && e.key === 's') { e.preventDefault(); if (ouvrage.local) ACTES.enregistre(); } });

  async function demarre() {
    etat.textContent = 'Chargement du moteur…';
    const wasm = new URL(o.wasm, document.baseURI).href;
    await chargerManim(wasm); prof = await ouvreParole(wasm);
    try { ouvrage.liste = (await api()).lecons; ouvrage.local = true; } catch (e) { if (e.code === 401) o.avise('Session expirée : reconnectez-vous pour enregistrer.', 'err'); ouvrage.liste = o.lecons; }
    // Une leçon commencée ici et jamais enregistrée reste dans la liste.
    for (const cle of Object.keys(localStorage)) { const n = cle.startsWith(garde.cle('')) && cle.slice(garde.cle('').length), b = n && garde.lis(n); if (b?.neuve && !ouvrage.liste.some((x) => x.id === n)) ouvrage.liste.push({ id: n, titre: JSON.parse(b.fichiers['video.json']).titre, voix: false }); }
    choix();
    let id; try { id = localStorage.getItem('mathix:lecon'); } catch { /* sans importance */ }
    if (!ouvrage.liste.some((x) => x.id === id) && !garde.lis(id)) id = ouvrage.liste[0]?.id;
    if (id) await ouvre(id); else etat.textContent = 'Aucune leçon pour l’instant.';
  }
  const pret = demarre();
  pret.catch((e) => { console.warn('[lecons]', e); etat.textContent = 'Le moteur n’a pas pu être chargé. Vérifiez la connexion, puis rechargez la page.'; });
  return {
    pret,
    place(h) { if (h.firstChild === racine) return; h.replaceChildren(racine); h.removeAttribute('aria-busy'); if (ouvrage.L) resume(jeton); },
    quitte() { lecteur?.pause(); taises(); micro.ferme(); },
  };
}
