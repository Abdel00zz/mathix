/* Une scène manipulable en dehors du film. Le temps de la leçon et les réponses
   restent intacts lorsque l'élève essaie les paramètres de l'expérience. */
import { monterImage } from '../../engines/tikz/src/manim/index.js';
import { bouton, cree } from './outils.mjs';

export function experienceRoulement(page, experience, dis) {
  let ouverte = false;
  return async () => {
    if (ouverte) return;
    ouverte = true;
    const fenetre = cree('dialog', 'experience', page);
    fenetre.setAttribute('aria-label', experience.titre);
    const grille = cree('div', 'experience-grille', fenetre);
    const image = cree('div', 'experience-image', grille);
    const choix = cree('div', 'experience-choix', grille);
    dis(cree('h2', '', choix), experience.titre);
    dis(cree('p', '', choix), experience.consigne);
    const reglages = cree('div', 'experience-reglages', choix);
    const bilan = cree('p', 'experience-mesure', choix);
    const actions = cree('div', 'actes', choix);
    const lance = bouton('mot suite', actions, 'Lancer', () => jouer());
    lance.disabled = true;
    bouton('mot petit', actions, 'Retour', () => fenetre.close());
    let v, raf = 0, avant = null;
    function stop() {
      cancelAnimationFrame(raf);
      raf = 0; avant = null;
      lance.textContent = 'Lancer';
    }
    const cache = () => { if (document.hidden) stop(); };
    document.addEventListener('visibilitychange', cache);
    fenetre.addEventListener('close', () => {
      stop();
      document.removeEventListener('visibilitychange', cache);
      v?.detruis();
      fenetre.remove();
      ouverte = false;
    }, { once: true });
    fenetre.showModal();
    v = await monterImage(image, experience.scene, { sombre: true, nu: true, densite: 2 });
    if (!fenetre.open) { v.detruis(); return; }
    v.toile.setAttribute('role','img');
    v.toile.setAttribute('aria-label','Une roue orange roule autour du disque fixe. Le point doré trace sa trajectoire.');
    const nombre = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 4 });
    function curseur(nom, titre, suffixe) {
      const k = v.film.reglages.findIndex(x => x.nom === nom), r = v.film.reglages[k];
      const ligne = cree('label', '', reglages);
      dis(cree('span', '', ligne), titre);
      const lu = cree('span', '', ligne);
      const champ = cree('input', '', ligne);
      Object.assign(champ, { type:'range', min:r.min, max:r.max, step:r.pas, value:r.valeur });
      champ.setAttribute('aria-label', r.texte);
      const valeur = () => champ.valueAsNumber;
      const maj = (change = true) => {
        lu.textContent = nombre.format(valeur()) + suffixe;
        champ.setAttribute('aria-valuetext',lu.textContent);
        if (change) v.change(k, valeur());
      };
      maj(false);
      champ.oninput = () => { stop(); maj(); compte(); };
      return { valeur, pose: x => { champ.value = x; maj(); } };
    }
    const rapport = curseur(experience.mesure, 'Rapport $R/r$', '');
    const part = curseur(experience.animation, 'Circuit parcouru', ' %');
    function compte() {
      const n = (rapport.valeur() + 1) * part.valeur() / 100;
      bilan.textContent = nombre.format(n) + (n >= 2 ? ' tours' : ' tour');
      if (!raf) lance.textContent = part.valeur() >= 100 ? 'Rejouer' : part.valeur() ? 'Poursuivre' : 'Lancer';
    }
    function avance(t) {
      const pas = Math.min(100, t - (avant ?? t)); avant = t;
      temps = Math.min(100, temps + pas / (10 * experience.duree));
      part.pose(temps);
      if (temps >= 100) stop();
      else raf = requestAnimationFrame(avance);
      compte();
    }
    let temps;
    function jouer() {
      if (raf) { stop(); compte(); return; }
      temps = part.valeur() >= 100 ? 0 : part.valeur();
      lance.textContent = 'Pause';
      raf = requestAnimationFrame(avance);
    }
    compte();
    lance.disabled = false;
  };
}
