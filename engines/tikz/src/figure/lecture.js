import { scenario, chronologie } from '../animation.js';
import { calme } from './outils.js';

/**
 * Anime vers de nouvelles valeurs ; renvoie une promesse, tenue à l'arrivée ou à l'arrêt.
 * v : { a: 5 }, ou une suite de temps « u=1, v=1 ~cascade | k=2 ~rebond 0.8s ».
 */
export function anime(figure, v, ms) {
  const suite = typeof v === 'string' ? scenario(v) : Array.isArray(v) ? v : [{ v, duree: ms ?? 700 }],
    noms = new Set(suite.flatMap((s) => Object.keys(s.v || {}))),
    a = {};
  arrete(figure);
  for (const n of noms) {
    if (figure.P[n]) a[n] = figure.P[n].p.slice();
    else {
      const x = suite.find((s) => s.v && n in s.v).v[n];
      if (!Array.isArray(x)) a[n] = +figure.V[n] || 0;
    }
  }
  const c = chronologie(suite, a, ms ?? 1200);
  if (figure.o?.fixe || calme() || ms <= 0 || !c.duree) {
    figure.regle(c.fin);
    return Promise.resolve(figure);
  }
  return lance(figure, c);
}
export function lance(figure, c, cadrer) {
  return new Promise((ok) => {
    figure.film = { c, cadrer, t: 0, ok, marche: false };
    reprend(figure);
  });
}
/** Suspend le mouvement en cours, à l'instant près. */
export function suspend(figure) {
  const f = figure.film;
  if (f && f.marche) {
    f.marche = false;
    clearTimeout(f.delai);
    if (f.repos != null) {
      f.t += Math.min(f.c.repos(f.t), performance.now() - f.repos);
      f.repos = null;
    }
    figure.mouvement();
  }
  return figure;
}
/** Reprend un mouvement suspendu ; faux s'il n'y en a pas. */
export function reprend(figure) {
  const f = figure.film;
  if (!f || figure.mort) return false;
  if (f.marche) return true;
  f.marche = true;
  f.der = null;
  figure.mouvement();
  figure.planifie();
  return true;
}

export function avanceFilm(figure, f, instant) {
  if (f.der != null) f.t += Math.min(64, Math.max(0, instant - f.der));
  f.der = instant;
  const fini = f.t >= f.c.duree,
    v = fini ? f.c.fin : f.c.a(f.t);
  let change = false;
  if (f.cadrer) {
    f.cadrer(v.u);
    change = true;
  } else
    for (const n in v) {
      if (Array.isArray(v[n])) {
        if (figure.P[n]) change = figure.contraint(n, v[n]) || change;
      } else if (figure.V[n] !== v[n]) {
        figure.V[n] = v[n];
        change = true;
      }
    }
  return change;
}

export function termineFilm(figure, f) {
  if (figure.film !== f || !f.marche) return;
  if (f.t >= f.c.duree || !figure.message.hidden) {
    arrete(figure);
    figure.emet('change', figure.variables);
    return;
  }
  const repos = f.c.repos(f.t);
  if (!(repos > 80)) return;
  f.repos = performance.now();
  f.delai = setTimeout(() => {
    if (figure.film !== f || !f.marche) return;
    f.repos = f.der = null;
    f.t += repos;
    figure.planifie();
  }, repos);
}
/** Abandonne le mouvement en cours : la figure reste où elle est. */
export function arrete(figure) {
  const f = figure.film;
  if (!f) return figure;
  suspend(figure);
  figure.film = null;
  f.ok(figure);
  return figure;
}
