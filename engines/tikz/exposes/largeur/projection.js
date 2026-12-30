import { ouvrirManim } from '../../src/manim/moteur.js';
import { filmer } from '../../src/manim/video.js';
import { chapitres } from './chapitres.js';
import { parole } from './parole.js';

const encre = '#17273c', vert = '#006f66';
function texte(ctx, t, x, y, police, teinte = encre, alignement = 'center') {
  ctx.font = police;
  ctx.fillStyle = teinte;
  ctx.textAlign = alignement;
  ctx.fillText(t, x, y);
}

/** Le film entier en 2K (2560 × 1440), ou en HD si l'appareil ne sait pas coder plus grand. */
export async function projection(surAvance, arret) {
  const plans = [];
  let duree = 0;
  try {
    for (const scene of chapitres) {
      const film = await ouvrirManim(scene.code);
      const paroles = [];
      plans.push({ film, scene, paroles, depart: duree, g: document.createElement('canvas').getContext('2d', { alpha: false }) });
      for (const [j, e] of film.etapes.entries()) paroles.push(await parole(scene.etapes[j], e.texte));
      duree += film.duree;
    }
    function dessine(ctx, t) {
      const i = plans.findLastIndex(p => p.depart <= t);
      const { film, scene, paroles, depart, g } = plans[i];
      const temps = t - depart, j = film.etapes.findLastIndex(e => e.t <= temps);
      const k = ctx.canvas.width / 1920;
      ctx.setTransform(k, 0, 0, k, 0, 0);
      ctx.fillStyle = '#ffffff';
      ctx.fillRect(0, 0, 1920, 1080);
      ctx.fillStyle = '#f1f8f7';
      ctx.fillRect(0, 880, 1920, 200);
      ctx.fillStyle = vert;
      ctx.fillRect(0, 1072, 1920 * t / duree, 8);
      texte(ctx, 'MATHIX    /    LES FORMES DE LARGEUR CONSTANTE', 96, 62, '600 25px system-ui', vert, 'left');
      texte(ctx, `0${i + 1}    /    ${scene.nom.toUpperCase()}`, 1824, 62, '600 25px system-ui', vert, 'right');
      // La scène est tracée à la taille de la vidéo puis posée au pixel près : l'agrandir la rendrait floue.
      const hauteur = Math.round(735 * k), largeur = Math.round(hauteur * film.cadre[0] / film.cadre[1]);
      if (g.canvas.width !== largeur || g.canvas.height !== hauteur) Object.assign(g.canvas, { width: largeur, height: hauteur });
      film.dessine(g, temps);
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.drawImage(g.canvas, Math.round((ctx.canvas.width - largeur) / 2), Math.round(142 * k));
      ctx.setTransform(k, 0, 0, k, 0, 0);
      // Après le dessin, dont le fond opaque couperait le bas des lettres.
      texte(ctx, scene.titre, 960, 135, '54px Georgia');
      paroles[j].pose(ctx, k);
    }
    return await filmer({ cadre: [16, 9], duree, dessine }, { largeur: 2560, cadence: 60, surAvance, arret });
  } finally {
    for (const { film, paroles } of plans) for (const f of [film, ...paroles]) f.ferme();
  }
}
