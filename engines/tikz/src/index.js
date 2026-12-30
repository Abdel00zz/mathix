/* Mathix TikZ — figures TikZ vivantes dans le navigateur. */
export { Figure, creerFigure } from './figure.js';
export { definisElement, monteTout } from './element.js';
export { choisisKatex, html as ecritTexte, inconnues } from './texte.js';
export { Interprete } from './interprete.js';
export { denombre } from './experiences.js';
export { simulerTirages } from './statistiques.js';
export { Simulation } from './simulation.js';
export { palette, CLAIR } from './couleurs.js';
export { compile, ErreurTikz } from './expression.js';
export { directives } from './directives.js';
export { objectif, parcoursCamera } from './camera.js';
export { versLatex } from './latex.js';
export { scenario, chronologie, ALLURES } from './animation.js';
export { brancherCalcul, calcule, calculPret, chargerCalcul, deploie, sansSceau, scelle, veutCalcul } from './exact.js';
export { brancherCoeur, chargerCoeur, coeurPret } from './coeur.js';
export const version = '3.13.0';
export { ouvrirSceneMixte } from './mixte/moteur.js';
export { monterSceneMixte } from './mixte/lecteur.js';
