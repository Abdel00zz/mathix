/* Une animation dans l'application : la même page que la vidéo autonome, ouverte par-dessus le chapitre.
   Le moteur est celui des fiches, déjà chargé ; ce fichier n'apporte que l'habillage, commun à toutes les animations.
   La page vit dans une ombre : son style ne touche pas l'application, et celui de l'application ne l'atteint pas. */
import { demarre } from './page.mjs';
import { cree } from './outils.mjs';
import { STYLE, DOCUMENT } from 'style:animation'; // l'adresse du style de la page, et ses règles de document (scripts/lib/lecteur-animations.mjs)

const feuille = (href, ombre, faute) => new Promise((ok, non) => { const l = Object.assign(document.createElement('link'), { rel: 'stylesheet', href }); l.onload = ok; l.onerror = faute ? () => non(Error(faute)) : ok; ombre.append(l); });

/** animation : le fichier écrit par scripts/animations.mjs ; formules : l'adresse de la feuille de KaTeX ; calcul : celle de calcul.wasm ;
    cle : où ranger l'avancée de l'élève ; sortie : { nom, va } ; surAvancee(pct) : où il en est. Rend { boite, quitte } : la boîte reste invisible, à qui l'ouvre de la montrer. */
export async function ouvre({ animation, katex, formules, calcul, cle, sortie, surAvancee }) {
  if (!document.getElementById('anim-regles')) Object.assign(cree('style', '', document.head), { id: 'anim-regles', textContent: DOCUMENT });
  const boite = cree('div', 'anim-boite'), ombre = boite.attachShadow({ mode: 'open' }); boite.tabIndex = -1; boite.style.cssText = 'opacity:0;outline:none;border-radius:0'; // le contour de l'application ne la cerne pas
  const habit = Promise.all([feuille(STYLE, ombre, 'Le style de l’animation ne se charge pas.'), feuille(formules, ombre)]), hote = cree('main', '', cree('div', 'act', ombre)); document.body.append(boite);
  try {
    await habit;
    const avec = s => `${animation.commun}\n${s}`, { experience, chapitres, ...V } = animation;
    const video = { ...V, chapitres: chapitres.map(c => ({ ...c, scene: avec(c.scene) })), experience: experience && { ...experience, scene: avec(experience.scene) } };
    const ecrit = chapitres.some(c => c.questions.some(q => q.type === 'ecrire')); // seule question qui demande le calcul exact
    const page = await demarre({ video, katex, manim: null, calcul: ecrit ? calcul : null, fichiers: animation.fichiers, hote, sortie, surAvancee, cle });
    return { boite, quitte() { page.quitte(); boite.remove(); } };
  } catch (e) { boite.remove(); throw e; }
}
