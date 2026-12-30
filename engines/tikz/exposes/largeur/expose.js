import katex from 'katex';
import { chargerManim, ouvrirManim } from '../../src/manim/moteur.js';
import { monterImage } from '../../src/manim/lecteur.js';
import { ecrisPhrase } from '../../src/manim/phrase.js';
import { Figure } from '../../src/figure.js';
import { chargerCoeur } from '../../src/coeur.js';
import { choisisKatex } from '../../src/texte.js';
import { chapitres } from './chapitres.js';
import trace from './largeurs.tikz';
import { projection } from './projection.js';

const $ = s => document.querySelector(s);
const moteur = id => Uint8Array.from(atob($(id).textContent), c => c.charCodeAt(0));
const ecrire = (el, phrase) => ecrisPhrase(el, phrase, (n, tex) => katex.render(tex, n));
const numero = i => String(i + 1).padStart(2, '0');
const position = $('#position');
let lecteur, graphe, chapitre, etape, revision = 0;

function erreur(e) {
  $('#erreur').hidden = false;
  $('#erreur').textContent = 'Lecture impossible. ' + e.message;
}

function enregistrer(code, nom) {
  const a = document.createElement('a');
  a.href = URL.createObjectURL(code instanceof Blob ? code : new Blob([code], { type: 'text/plain;charset=utf-8' }));
  a.download = nom;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

function notions(parent, scene) {
  parent.replaceChildren();
  for (const [nom, texte] of scene.notions) {
    const titre = document.createElement('h3'), p = document.createElement('p');
    titre.textContent = nom;
    ecrire(p, texte);
    parent.append(titre, p);
  }
}

function courbes() {
  if (chapitre !== 0 || !$('#courbes').open || !lecteur) return;
  const a = lecteur.temps * 15;
  if (!graphe) {
    graphe = new Figure($('#graphe'), {
      code: trace, fixe: true, theme: 'clair', variables: { a }, hauteurMax: 245,
      description: 'Largeur verticale en fonction de l’angle en degrés',
    });
  } else graphe.regle({ a });
}

function actualiser() {
  if (!lecteur) return;
  const { temps, joue, film } = lecteur;
  const valeur = chapitre === 0 ? temps * 15 : temps;
  position.value = valeur;
  const mesure = valeur.toFixed(1).replace(/\.0$/, '').replace('.', ',') + (chapitre === 0 ? '°' : ' s');
  $('output').textContent = mesure;
  position.setAttribute('aria-valuetext', mesure);
  position.style.setProperty('--lu', 100 * temps / film.duree + '%');
  $('#jouer').classList.toggle('pause', joue);
  const lecture = joue ? 'Pause' : temps >= film.duree ? 'Rejouer' : 'Lire';
  $('#jouer').setAttribute('aria-label', lecture);
  $('#jouer').title = lecture;
  courbes();
  const r = lecteur.rang();
  if (r === etape) return;
  etape = r;
  $('#rang').textContent = (r + 1) + ' / ' + film.etapes.length;
  ecrire($('#etape'), chapitres[chapitre].etapes[r]);
  ecrire($('#phrase'), film.etapes[r].texte);
  $('#avant').disabled = !chapitre && !r;
  $('#apres').disabled = chapitre === chapitres.length - 1 && r === film.etapes.length - 1;
}

async function ouvrir(i, fin = false) {
  const action = ++revision;
  lecteur?.detruis();
  lecteur = null;
  chapitre = i;
  etape = -1;
  const scene = chapitres[i];
  for (const [j, b] of [...$('nav').children].entries()) b.setAttribute('aria-pressed', String(j === i));
  $('#titre').textContent = scene.titre;
  $('#cles').hidden = $('#courbes').hidden = i !== 0;
  $('#preuve').open = false;
  $('#preuve summary').textContent = ['Deux mesures suffisent-elles ?', 'Démontrer la largeur constante', 'Pourquoi le centre doit-il bouger ?', 'Calculer les trois périmètres'][i];
  notions($('#preuve div'), scene);
  const nouveau = await monterImage($('#dessin'), scene.code, {
    depart: scene.depart, nu: true, surEtat: actualiser, surFaute: erreur,
  });
  if (revision !== action) { nouveau.detruis(); return; }
  lecteur = nouveau;
  lecteur.toile.setAttribute('role', 'img');
  lecteur.toile.setAttribute('aria-label', scene.geste);
  position.max = i === 0 ? 360 : lecteur.film.duree;
  position.step = i === 0 ? 0.1 : 0.01;
  position.setAttribute('aria-label', i === 0 ? 'Angle de rotation' : 'Temps de lecture');
  if (fin) lecteur.va(scene.pauses.at(-1));
  actualiser();
}

function aller(temps) {
  lecteur?.pause();
  lecteur?.va(temps);
}
function changer(pas) {
  if (!lecteur) return;
  const cible = chapitres[chapitre].pauses[etape + pas];
  if (cible !== undefined) aller(cible);
  else if (chapitres[chapitre + pas]) ouvrir(chapitre + pas, pas < 0).catch(erreur);
}

// Même composition pour le PDF et l’impression hors ligne. Chaque vue vient du
// moteur à l’instant choisi, avec des tracés vectoriels indépendants de l’écran.
async function preparerPapier() {
  for (const [i, scene] of chapitres.entries()) {
    const page = document.createElement('article');
    page.innerHTML = `<header><div class="marque"><svg width="32" height="32"><use href="#embleme"/></svg> Mathix <span>Géométrie plane</span></div>Les formes de largeur constante</header>
      <div class="rubrique">${numero(i)} &nbsp; / &nbsp; ${scene.nom}</div><h2>${scene.titre}</h2>
      <figure><div></div><figcaption></figcaption></figure>
      <section></section><footer><span>TikZ-Dyna · Mathix</span>${numero(i)} / 04</footer>`;
    ecrire(page.querySelector('figcaption'), scene.legende);
    const film = await ouvrirManim(scene.code);
    try {
      for (const t of scene.vues) {
        // Un document SVG indépendant par pose isole les découpes des loupes.
        const image = document.createElement('img');
        image.alt = scene.geste;
        image.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(film.svg(t, 1280));
        page.querySelector('figure div').append(image);
        await image.decode();
      }
    } finally { film.ferme(); }
    notions(page.querySelector('section'), scene);
    if (i === chapitres.length - 1) page.querySelector('footer').prepend($('footer a').cloneNode(true));
    $('#papier').append(page);
  }
}

async function demarrer() {
  choisisKatex(katex);
  ecrire($('#dit'), $('#dit').textContent);
  const [, pret] = await Promise.all([chargerManim(moteur('#manim')), chargerCoeur(new Response(moteur('#figure')))]);
  if (!pret) throw new Error('Module de tracé indisponible.');
  for (const [i, section] of chapitres.entries()) {
    const bouton = document.createElement('button');
    bouton.innerHTML = `<span>${numero(i)}</span> ${section.nom}`;
    bouton.onclick = () => ouvrir(i).catch(erreur);
    $('nav').append(bouton);
  }
  $('#jouer').onclick = () => lecteur?.joue ? lecteur.pause() : lecteur?.lis();
  $('#avant').onclick = () => changer(-1);
  $('#apres').onclick = () => changer(1);
  $('#retour').onclick = () => aller(0);
  $('#source').onclick = () => enregistrer(chapitres[chapitre].code, chapitres[chapitre].fichier + '.py');
  $('#tikz').onclick = () => enregistrer(trace, 'largeurs.tikz');
  position.oninput = () => chapitre === 0 ? lecteur?.change(0, position.valueAsNumber) : aller(position.valueAsNumber);
  $('#courbes').ontoggle = courbes;
  document.addEventListener('visibilitychange', () => { if (document.hidden) lecteur?.pause(); });
  document.addEventListener('keydown', e => {
    if (e.target !== document.body || e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.code === 'Space') { e.preventDefault(); $('#jouer').click(); }
    if (e.key === 'ArrowRight') changer(1);
    if (e.key === 'ArrowLeft') changer(-1);
  });
  await ouvrir(0);
  const video = $('#video');
  video.hidden = !globalThis.VideoEncoder;
  let exportEnCours = false, annule = false;
  video.onclick = async () => {
    if (exportEnCours) { annule = true; return; }
    lecteur?.pause();
    exportEnCours = true;
    annule = false;
    const etiquette = video.textContent;
    try {
      const resultat = await projection(p => { video.textContent = `Annuler l’export · ${Math.round(p * 100)} %`; }, () => annule);
      if (resultat) enregistrer(resultat.fichier, 'largeur-constante.mp4');
      else if (!annule) throw new Error('Ce navigateur ne prend pas en charge le format MP4.');
    } catch (e) {
      $('#erreur').hidden = false;
      $('#erreur').textContent = 'Export vidéo impossible. ' + e.message;
    } finally { exportEnCours = false; video.textContent = etiquette; }
  };
  await preparerPapier();
  $('#imprimer').onclick = () => { lecteur?.pause(); window.print(); };
}

demarrer().catch(erreur);
