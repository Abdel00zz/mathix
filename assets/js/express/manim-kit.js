/* ==========================================================================
   Scènes Manim des fiches express : la scène se joue dans la carte d'une figure racontée, avec la même phrase
   sous l'image, les mêmes traits d'étape et le même bouton qu'une figure TikZ (figure-commune.js).
   Une scène de type « figure » ne bouge pas : son image seule, sans phrase ni bouton.
   L'écran d'une scène est celui de l'application : le fond de la page, clair ou sombre, comme pour une figure TikZ.
   Sur le papier, son image est sur fond blanc.
   Le lecteur et son moteur Rust (vendor/mathix-tikz/manim.js) sont chargés par runtime.js à la première scène.
   ========================================================================== */
import { creerFilm, el, estSombre, monterRecit, releve, surTheme, tempsDeLire } from './figure-commune.js';

/**
 * Joue la scène `code` dans `box` (.fig-box) ; `cible` (.xp-tikz) reçoit l'image.
 * M : le lecteur chargé ; formule(el, tex) : écrit une formule dans une phrase.
 */
export async function monterScene(box, cible, code, { M, formule }) {
  if (box._fig) return box._fig;
  const stage = box.querySelector('.stage'), sombre = estSombre();
  let E = [], film = null, recit = null, vue = null, montree = -2;
  let aLire = false; // l'élève voit l'image choisie pour le papier : la lecture partira du début
  /** La phrase suit l'image. */
  function surEtat() {
    const i = vue && recit ? vue.rang() : montree;
    if (i !== montree) { montree = i; recit.montrer(i); }
  }
  vue = await M.monterImage(cible, code, {
    sombre, nu: true, surEtat,
    tenue: (i) => (i < 0 ? 0 : tempsDeLire(E[i].texte) / 1000),
    surFin() { if (film.joue) film.laisser(); }, // à la fin du film, la figure rend son tour
    surFaute: (e) => console.warn('[express] scène', e),
  });
  if (!box.isConnected) { vue.detruis(); return null; }
  E = vue.film.etapes;
  const { duree, cadre } = vue.film, fixe = vue.film.type === 'figure';
  const voulu = Number.parseFloat(box.dataset.instant), instant = voulu >= 0 && !fixe ? Math.min(voulu, duree) : duree;
  vue.toile.setAttribute('aria-hidden', 'true'); // la boîte porte déjà le texte alternatif
  stage.style.aspectRatio = `${cadre[0]} / ${cadre[1]}`;
  box.classList.add('anime');

  if (!fixe) {
    recit = monterRecit(stage, E.map((e) => (b) => M.ecrisPhrase(b, e.texte, formule)), {
      bilan: (i) => i === E.length - 1,
      surEtape(i) { film.laisser(); aLire = false; vue.va(E[i].t); vue.lis(i); },
    });
    film = creerFilm(stage, recit.bouton, {
      jouer() { if (aLire) { aLire = false; vue.va(0); } vue.lis(); },
      suspendre() { vue.pause(); },
    });
    if (!film.voulu) { aLire = true; vue.va(instant); } // animations réduites
    recit.poser();
    film.peindre();
    surEtat();
    film.observer();
  }

  // La page change de thème : la scène se recompose avec les couleurs du nouveau.
  const cesser = surTheme(() => {
    if (estSombre() === sombre || !box._fig) return;
    box._fig.destroy();
    monterScene(box, cible, code, { M, formule }).catch((e) => console.warn('[express] scène', e));
  });

  box._fig = {
    get vue() { return vue; },
    /** Sur le papier, l'image choisie remplace le film (express.css) ; une page statique la porte déjà. */
    papier(oui) {
      if (!oui) { film?.peindre(); releve(); return; }
      if (film?.joue) { const v = film.voulu; film.voulu = false; film.arreter(); film.voulu = v; }
      if (cible.querySelector('.xp-planche')) return;
      const p = el('div', 'xp-planche');
      try { p.innerHTML = vue.film.planche(instant); } catch (e) { console.warn('[express] scène', e); return; }
      vue.repeins();
      cible.prepend(p);
    },
    maj() {},
    destroy() { cesser(); film?.detruis(); recit?.detruis(); vue.detruis(); box.classList.remove('anime'); delete box._fig; },
  };
  return box._fig;
}
