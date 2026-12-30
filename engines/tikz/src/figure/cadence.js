import { cles } from '../coeur.js';
import { calme } from './outils.js';

/* ---------- dessin ---------- */
/** Le film, la simulation et le geste peuvent se chevaucher. On ne recale
      les glyphes sur la grille de pixels qu'une fois tous les mouvements finis. */
export function mouvement(figure) {
  const actif = !!(figure.geste || figure.enMarche || figure.film?.marche);
  figure.r.mouvement(actif);
  if (!actif && figure.scene?.etiquettes.at(-1)?.sortie) {
    // Garder la pose qui domine à la pause, y compris dans la mémoire du suivi.
    const etiquettes = figure.scene.etiquettes.filter((e) => !e.sortie),
      C = cles(etiquettes);
    for (const q of figure.scene.etiquettes.slice(etiquettes.length)) {
      const i = q.sortieDe,
        e = etiquettes[i],
        d = figure.decalages.get(C[i]);
      const visible = q.op > e.op ? q : e;
      etiquettes[i] = { ...e, x: visible.x, y: visible.y, op: e.original, original: undefined };
      if (d) figure.decalages.set(C[i], [d[0] + visible.x - e.x, d[1] + visible.y - e.y]);
    }
    figure.scene = { ...figure.scene, etiquettes };
    figure.r.affiche(figure.scene);
  }
  if (!actif) {
    if (figure.imagesFloues) figure.marque(); // l'image s'affine une fois tout arrêté
    figure.debutMesure = null;
    figure.temps.support = 'svg';
  }
}
export function mesureCadence(figure, t) {
  if (!figure.r.enMouvement) return;
  if (figure.debutMesure == null || t - figure.dernierRendu > 250) {
    figure.debutMesure = t;
    figure.nbRendus = 0;
  } else if (t > figure.dernierRendu) {
    figure.nbRendus++;
    if (t - figure.debutMesure >= 250) {
      figure.temps.fps = Math.round((10000 * figure.nbRendus) / (t - figure.debutMesure)) / 10;
      figure.debutMesure = t;
      figure.nbRendus = 0;
    }
  }
  figure.dernierRendu = t;
  figure.temps.support = figure.r.enGPU ? 'webgl2' : 'svg';
}
export function manipule(figure) {
  if (figure.mort) return;
  if (calme()) {
    marque(figure);
    return;
  }
  figure.geste = true;
  mouvement(figure);
  marque(figure);
  clearTimeout(figure.finGeste);
  figure.finGeste = setTimeout(() => {
    figure.geste = false;
    mouvement(figure);
  }, 100);
}
/** Demande un dessin à la prochaine image. Plusieurs demandes n'en font qu'une. */
export function marque(figure) {
  if (figure.mort) return;
  figure.aRedessiner = true;
  figure.planifie();
}
