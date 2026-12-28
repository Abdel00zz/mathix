/* Une seule demande d'image par figure. Sur le même battement, on applique
   la simulation, les variables du film et le cadrage avant de peindre une fois. */
import { avanceFilm, termineFilm } from './lecture.js';

export function planifie(figure) {
  if (figure.mort || figure.attente != null) return;
  const film = figure.film;
  const lecture = film?.marche && film.repos == null;
  if (!lecture && !figure.aRedessiner && !(figure.enMarche && figure.visible)) return;
  figure.battement ??= (t) => battement(figure, t);
  figure.attente = requestAnimationFrame(figure.battement);
}

export function annule(figure) {
  if (figure.attente != null) cancelAnimationFrame(figure.attente);
  figure.attente = null;
}

export function visibilite(figure, visible) {
  if (figure.visible === visible) return;
  figure.visible = visible;
  figure.dernier = null;
  if (visible && figure.enRetard) {
    figure.enRetard = false;
    figure.aRedessiner = true;
  }
  if (!visible && !figure.film?.marche) annule(figure);
  planifie(figure);
}

function battement(figure, instant) {
  figure.attente = null;
  if (figure.mort) return;
  const film = figure.film;
  const lecture = film?.marche && film.repos == null;
  let dessin = figure.aRedessiner;
  figure.aRedessiner = false;
  let fin = false;
  try {
    if (figure.enMarche && figure.visible) {
      const dt = figure.dernier == null ? 1 / 60 : Math.max(0, Math.min(0.1, (instant - figure.dernier) / 1000));
      figure.dernier = instant;
      fin = !avanceSimulation(figure, dt * figure.D.vitesse * (figure.allure || 1));
      dessin = true;
    }
    if (lecture) dessin = avanceFilm(figure, film, instant) || dessin;
    if (dessin) figure.dessine();
    if (lecture) termineFilm(figure, film);
    if (fin) finSimulation(figure);
  } catch (e) {
    figure.arrete();
    figure.erreur(e);
  }
  planifie(figure);
}

export function avanceSimulation(figure, dt) {
  const suite = figure.sim.avance(dt, figure.apresPas);
  if (figure.D.boucle && figure.V.t >= figure.D.boucle) figure.remet();
  return suite;
}

export function finSimulation(figure) {
  figure.pause();
  figure.emet('fin', figure.variables);
}
