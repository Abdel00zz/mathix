/* ==========================================================================
   Les trois types de figures, avec les mêmes mots partout : l'Atelier, le TikZ (« %! type … ») et les scènes
   Manim (« #! type … », engines/rust/manim_engine/src/reglages.rs). Le type se déduit de ce que fait la figure ;
   l'écrire en tête permet à l'Atelier de signaler un oubli. Sans DOM : sert aussi aux contrôles du projet.
   ========================================================================== */
export const TYPES = {
  figure: { nom: 'Figure', pluriel: 'Figures', dit: 'rien ne bouge' },
  animation: { nom: 'Animation', pluriel: 'Animations', dit: 'elle bouge toute seule' },
  dynamique: { nom: 'Figure dynamique', pluriel: 'Figures dynamiques', dit: 'l’élève peut la régler' },
};
/** Type d'une figure TikZ lue : `D`, ses directives ; `C`, ses commentaires d'étapes. */
export function typeTikz(D, C) {
  if (D.reglages.length || D.points.length || D.missions.length || D.touches?.length || D.tuiles?.length || D.saisies?.length || D.rotation || D.explore) return 'dynamique';
  return C.etape.length || D.simulation ? 'animation' : 'figure';
}
/** Phrase d'une contradiction entre le type écrit et la figure, ou `null`. */
export const contredit = (ecrit, vrai) => (ecrit && ecrit !== vrai ? `Le type écrit est « ${ecrit} », mais cette figure est de type « ${vrai} » : ${TYPES[vrai].dit}.` : null);
/** Liste déroulante « tous les types », commune aux deux ateliers. */
export const choixDeType = () => `<select class="atl-type-choix" aria-label="Type de figure"><option value="">Tous les types</option>${Object.entries(TYPES).map(([k, t]) => `<option value="${k}">${t.pluriel}</option>`).join('')}</select>`;
