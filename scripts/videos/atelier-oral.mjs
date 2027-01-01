/* L'atelier s'ouvre hors connexion. Les lectures viennent du module Rust.
   Une prise de voix correspond à une formule exacte et à son explication. */
import { ouvreParole } from '../../engines/tikz/src/manim/parole.js';

const element = id => document.getElementById(id);
const mots = (parent, tag, texte, arabe = false) => {
  const e = document.createElement(tag);
  if (arabe) { e.lang = 'ar'; e.dir = 'rtl'; }
  e.textContent = texte;
  parent.append(e);
  return e;
};

// Autoriser le collage d'une formule délimitée, sans toucher au contenu.
function formuleDe(s) {
  const t = s.trim();
  for (const [a, b] of [['$$', '$$'], ['$', '$'], ['\\(', '\\)'], ['\\[', '\\]']]) {
    if (t.startsWith(a) && t.endsWith(b) && t.length >= a.length + b.length) return t.slice(a.length, -b.length).trim();
  }
  return t;
}

const normalise = s => s.normalize('NFD').toLowerCase().replace(/[\p{M}ـ]/gu, '').replace(/['’\s-]+/g, ' ').trim();

function dictionnaire(lexique) {
  const recherche = element('recherche'), entrees = element('entrees'), compte = element('compte');
  const liste = lexique.map(m => {
    const termes = [m.fr, m.ar, ...(m.alias ?? [])].map(normalise);
    return { m, termes, index: [...termes, m.domaine, m.sens, m.sensAr].map(normalise).join(' ') };
  }).sort((a, b) => a.m.fr.localeCompare(b.m.fr, 'fr'));
  let contexte = [], derniere;

  function entree(parent, m, ouverte) {
    const fiche = document.createElement('details');
    fiche.open = ouverte;
    const titre = document.createElement('summary');
    mots(titre, 'span', m.fr);
    mots(titre, 'span', m.ar, true);
    fiche.append(titre);
    mots(fiche, 'small', m.domaine);
    mots(fiche, 'p', m.sens);
    mots(fiche, 'p', m.sensAr, true);
    parent.append(fiche);
  }

  function affiche() {
    const terme = normalise(recherche.value);
    const cle = JSON.stringify([terme, ...contexte]);
    if (cle === derniere) return;
    derniere = cle;
    const priorite = [], suite = [], fragment = document.createDocumentFragment();
    for (const { m, termes, index } of liste) {
      if (terme && !index.includes(terme)) continue;
      // Préférer le terme lui-même aux mots trouvés dans une définition.
      const rang = terme ? (termes.includes(terme) ? 0 : termes.some(t => t.includes(terme)) ? 1 : -1)
        : contexte.findIndex(t => termes.includes(t));
      if (rang < 0) suite.push(m);
      else priorite.push({ m, rang });
    }
    priorite.sort((a, b) => a.rang - b.rang);
    const n = priorite.length + suite.length;
    compte.textContent = terme ? n + (n === 1 ? ' résultat' : ' résultats') : n + (n === 1 ? ' terme' : ' termes');
    if (!terme && priorite.length) mots(fragment, 'h3', 'Dans la formule');
    priorite.forEach(({ m }, i) => entree(fragment, m, i === 0));
    if (!terme && suite.length) mots(fragment, 'h3', 'De A à Z');
    suite.forEach((m, i) => entree(fragment, m, !!terme && !priorite.length && i === 0));
    if (!n) mots(fragment, 'p', 'Aucun terme trouvé. Essayez un seul mot, en français ou en arabe.');
    entrees.replaceChildren(fragment);
    entrees.scrollTop = 0;
  }
  recherche.addEventListener('input', affiche);
  return (concepts = []) => {
    contexte = concepts.map(normalise);
    affiche();
  };
}

function lecteur() {
  const barre = element('audio'), bouton = element('ecouter'), piste = element('piste'), temps = element('temps');
  const retour = element('retour-audio');
  let voix;
  const horloge = s => Math.floor(s / 60) + ':' + String(Math.floor(s % 60)).padStart(2, '0');
  function etat() {
    const lecture = voix && !voix.paused && !voix.ended;
    bouton.dataset.lecture = lecture ? 'oui' : 'non';
    element('action').textContent = lecture ? 'Pause' : voix?.ended ? 'Réécouter' : voix?.currentTime ? 'Reprendre' : 'Écouter';
  }
  function position() {
    const fini = Number.isFinite(voix?.duration) && voix.duration > 0;
    const total = fini ? voix.duration : 1, t = voix?.currentTime || 0;
    piste.disabled = !fini;
    piste.max = total;
    piste.value = t;
    piste.style.setProperty('--lu', 100 * t / total + '%');
    piste.setAttribute('aria-valuetext', horloge(t) + ' sur ' + horloge(total));
    temps.textContent = fini ? horloge(t) + ' / ' + horloge(total) : '–:––';
  }
  function echec(e) {
    if (e !== voix) return;
    barre.hidden = true;
    retour.textContent = 'La piste de cet exemple est indisponible sur cet appareil.';
  }
  bouton.addEventListener('click', () => {
    const v = voix;
    if (!v) return;
    if (!v.paused) { v.pause(); return; }
    v.play().catch(e => { if (e.name !== 'AbortError') echec(v); });
  });
  piste.addEventListener('input', () => {
    if (voix) { voix.currentTime = piste.valueAsNumber; position(); etat(); }
  });
  return src => {
    const ancienne = voix;
    voix = null;
    if (ancienne) { ancienne.pause(); ancienne.removeAttribute('src'); ancienne.load(); }
    barre.hidden = !src;
    retour.textContent = '';
    if (!src) return;
    const v = voix = new Audio();
    v.preload = 'metadata';
    for (const n of ['loadedmetadata', 'timeupdate', 'durationchange']) v.addEventListener(n, () => { if (voix === v) position(); });
    for (const n of ['play', 'pause', 'ended']) v.addEventListener(n, () => { if (voix === v) etat(); });
    v.addEventListener('error', () => echec(v));
    v.src = src;
    etat();
    position();
  };
}

export async function demarre({ katex, manim, lexique, exemples }) {
  const page = element('page');
  page.innerHTML = `
    <header>
      <div class="marque">
        <svg width="31" height="27" viewBox="0 0 31 27" stroke="currentColor" stroke-linecap="round" stroke-width="2.4" aria-hidden="true">
          <path d="M2 11v5m5-9v13m5-18v23m5-16v9m5-13v17m5-12v7"/>
        </svg>
        TikZ-Dyna
      </div>
      <a href="#recherche">Lexique <span>français · <bdi lang="ar" dir="rtl">العربية</bdi></span> ↘</a>
    </header>
    <div class="atelier">
      <section aria-labelledby="titre">
        <h1 id="titre">Les maths <em>à voix haute</em></h1>
        <div class="choix">
          <label for="exemple">Exemple</label>
          <select id="exemple" aria-label="Exemple"></select>
          <button type="button" id="avant" aria-label="Exemple précédent">←</button>
          <button type="button" id="apres" aria-label="Exemple suivant">→</button>
        </div>
        <div class="planche">
          <div id="formule" tabindex="0" role="region" aria-label="Formule mathématique"></div>
          <div id="audio" hidden>
            <button type="button" id="ecouter">
              <svg aria-hidden="true" viewBox="0 0 32 32" width="32" height="32">
                <circle cx="16" cy="16" r="16" fill="currentColor"/>
                <path class="lance" d="M12 9.8 22.2 16 12 22.2z"/>
                <path class="pause" d="M11 10h3v12h-3zM18 10h3v12h-3z"/>
              </svg>
              <span id="action">Écouter</span>
            </button>
            <input id="piste" aria-label="Position dans l’enregistrement" type="range" min="0" step="0.01">
            <span id="temps"></span>
          </div>
          <p id="retour-audio" role="status"></p>
        </div>
        <div class="saisie">
          <label for="tex">LaTeX</label>
          <input id="tex" type="text" spellcheck="false" autocomplete="off" autocapitalize="off" maxlength="512"
            placeholder="Écrire une formule" aria-describedby="message">
          <button type="button" id="reset" aria-label="Rétablir la formule de l’exemple" title="Rétablir la formule">↺</button>
        </div>
        <div id="analyse" aria-live="polite" aria-atomic="true">
          <p id="message"></p>
          <section><h2>Lecture</h2><p id="lecture"></p></section>
          <section><h2>Explication</h2><p id="explication"></p></section>
        </div>
      </section>
      <aside aria-labelledby="titre-lexique">
        <div class="ligne"><h2 id="titre-lexique">Lexique</h2><span id="compte" role="status"></span></div>
        <label class="cherche">
          <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true">
            <circle cx="10" cy="10" r="7"/><path d="M15 15l6 6"/>
          </svg>
          <input id="recherche" type="search" dir="auto" autocomplete="off" aria-label="Chercher en français ou en arabe" placeholder="Chercher un mot   ·   ابحث عن كلمة">
        </label>
        <div id="entrees"></div>
      </aside>
    </div>`;
  const exemple = element('exemple'), tex = element('tex'), formule = element('formule'), message = element('message');
  const lecture = element('lecture'), explication = element('explication'), reset = element('reset');
  const classe = dictionnaire(lexique), joue = lecteur();
  const libre = new Option('Saisie libre', '');
  exemple.add(libre);
  exemples.forEach(({ nom, audio }, i) => exemple.add(new Option(nom + (audio ? ' · audio' : ''), String(i))));
  let prof;
  try { prof = await ouvreParole(manim); } catch {
    message.textContent = 'Le moteur de lecture n’a pas pu démarrer. Le lexique reste consultable.';
    classe();
    for (const e of page.querySelectorAll('.choix button, .saisie button, #exemple, #tex')) e.disabled = true;
    return;
  }
  let index = Math.max(0, exemples.findIndex(e => e.audio)), attente;
  function analyse() {
    const t = formuleDe(tex.value), i = t ? exemples.findIndex(e => formuleDe(e.tex) === t) : -1;
    if (i >= 0) index = i;
    exemple.value = i < 0 ? '' : String(i);
    reset.disabled = !exemples.length || tex.value === exemples[index]?.tex;
    lecture.parentElement.hidden = explication.parentElement.hidden = true;
    lecture.textContent = explication.textContent = message.textContent = '';
    formule.replaceChildren();
    const avertit = texte => { message.textContent = texte; classe(); };
    if (!t) return avertit('Saisissez une formule ou choisissez un exemple.');
    try {
      katex.render(t, formule, { displayMode: true, throwOnError: true, trust: false, maxSize: 8, maxExpand: 200 });
    } catch { avertit('Vérifiez les commandes et les parenthèses de la formule LaTeX.'); return; }
    formule.scrollLeft = 0;
    let resultat;
    try { resultat = prof.analyse(t); } catch { avertit('La lecture de cette notation est indisponible.'); return; }
    const { lecture: oral, explication: sens, concepts, complet } = resultat;
    classe(concepts);
    if (!complet || !oral) {
      message.textContent = 'Le moteur ne reconnaît pas encore toute cette notation. Essayez une expression plus simple.';
      return;
    }
    lecture.textContent = oral;
    lecture.parentElement.hidden = false;
    if (sens) { explication.textContent = sens; explication.parentElement.hidden = false; }
    if (exemples[i]?.audio) joue(exemples[i].audio);
    else if (exemples.some(e => e.audio)) message.textContent = 'Lecture écrite. Pour écouter la voix, choisissez un exemple avec audio.';
  }
  function choisis(i) {
    clearTimeout(attente);
    joue(null);
    if (i < 0) { tex.value = ''; tex.focus(); }
    else { tex.value = exemples[i].tex; element('recherche').value = ''; }
    analyse();
  }
  exemple.addEventListener('change', () => choisis(exemple.value === '' ? -1 : Number(exemple.value)));
  const decale = d => choisis((index + d + exemples.length) % exemples.length);
  element('avant').onclick = () => decale(-1);
  element('apres').onclick = () => decale(1);
  for (const id of ['avant', 'apres']) element(id).hidden = exemples.length < 2;
  reset.onclick = () => choisis(index);
  tex.addEventListener('input', () => {
    clearTimeout(attente);
    joue(null);
    attente = setTimeout(analyse, 100);
  });
  choisis(exemples.length ? index : -1);
  document.documentElement.dataset.pret = '1';
}
