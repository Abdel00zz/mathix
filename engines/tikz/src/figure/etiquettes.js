import { compile } from '../expression.js';
import { protege } from '../protection.js';
import { cles, coeurPret, lisibilite as mesureLisibilite, place } from '../coeur.js';
import { detache } from '../contraste.js';
import { borne, lumi } from './outils.js';
import { lieux } from './objets.js';

/* ---------- étiquettes ---------- */
/** Les états à montrer : ceux que donne la page (ses étapes), sinon les réglages au départ, à leurs deux bouts. */
export function lesEtats(figure) {
  // Pour la planche fixe, la pose courante suffit. Des positions de curseur
  // jamais affichées ne doivent ni déplacer les noms ni élargir la marge.
  if (figure.o?.fixe) return [{}];
  const E = [...(figure.o.etats || [])],
    fin = E.at(-1) || {};
  if (!E.length) E.push({});
  for (const c of figure.D.curseurs.slice(0, 3))
    for (const b of [c.min, c.max]) {
      try {
        E.push({ ...fin, [c.n]: compile(b)(figure.env) });
      } catch (_) {
        /* borne qui dépend d'un autre réglage */
      }
    }
  if (figure.D.simulation || (figure.D.rotation && !figure.o.etats?.length)) E.length = 1;
  return E.slice(0, 12);
}
/** Dessine à blanc chaque état, puis remet la figure comme elle était. */
export function scenes(figure, k) {
  const V = figure.V,
    P = {},
    g = figure.semence,
    R = [];
  for (const n in figure.P) P[n] = { p: figure.P[n].p, u: figure.P[n].u, q: figure.P[n].q };
  try {
    for (const e of lesEtats(figure)) {
      figure.V = Object.assign(Object.create(null), V);
      for (const n in P) Object.assign(figure.P[n], P[n]);
      for (const n in e)
        if (!Array.isArray(e[n])) figure.V[n] = e[n];
        else if (figure.P[n]) figure.contraint(n, e[n], true);
      try {
        figure.resous();
        R.push(
          figure.it.rend(figure.source, {
            k,
            variables: figure.variables,
            points: lieux(figure),
            graine: figure.graineFigure,
          })
        );
      } catch (_) {
        /* un réglage extrême peut être impossible : le vrai dessin dira l'erreur */
      }
    }
  } finally {
    figure.V = V;
    for (const n in P) Object.assign(figure.P[n], P[n]);
    figure.semence = g;
    figure.resous();
  }
  return R;
}
/* Le coin haut droit que la page garde pour un bouton (`reserve`, en px), dans le repère de la figure. */
export function coin(figure, L, v, k, m) {
  const c = figure.o.reserve && figure.o.reserve();
  if (!c || !(c.w > 0 && c.h > 0)) return null;
  const x = v[1] * k + m[2] + Math.max(0, (L - (v[1] - v[0]) * k - m[0] - m[2]) / 2),
    y = -v[3] * k - m[1];
  return [x - c.w, y - 40, x + 40, y + c.h];
}
export function clarteFond(figure) {
  return lumi(figure.pal.couleur('white')) ?? 1;
}
/**
 * Cherche une place lisible à chaque étiquette, la même à toutes les étapes. S'il en reste une
 * coupée par le bord, la figure rétrécit un peu et le cadre s'agrandit : un mot n'est jamais coupé.
 */
export function arrange(figure, L, Hm) {
  if (!coeurPret() || figure.o.etiquettes === 'fixes' || figure.D.etiquettes === 'fixes' || !figure.vue) return;
  const v = figure.vue,
    w = v[1] - v[0],
    q = v[3] - v[2],
    k0 = figure.k,
    police = figure.o.police,
    papier = clarteFond(figure);
  let k = k0,
    m = [0, 0, 0, 0],
    r = null;
  let tours = 4;
  for (let tour = 0; tour < tours; tour++) {
    const S = scenes(figure, k);
    if (!S.length || !S.some((s) => s.etiquettes.length)) break;
    /* un schéma de plusieurs centaines de mots : deux passages suffisent, la page ne doit pas attendre */
    if (S.reduce((n, s) => n + s.etiquettes.length, 0) > 200 * S.length) tours = 2;
    r = place(S, [v[0] * k, -v[3] * k, v[1] * k, -v[2] * k], figure.it.police, papier, coin(figure, L, v, k, m));
    if (!r) return;
    m = r.marges.map((x) => (x > 1 ? Math.ceil(x + 2) : 0));
    const z = Math.min((L - m[0] - m[2]) / (w * k), (Math.max(Hm, q * k0) - m[1] - m[3]) / (q * k));
    if (z >= 0.997 || tour === tours - 1) break;
    /* un peu sur la figure, un peu sur le texte ; jamais un texte trop petit pour être lu */
    const p = Math.max(Math.min(police, 13), figure.it.police * Math.max(0.9, Math.sqrt(z)));
    if (z < 0.95 && p < figure.it.police - 0.2) {
      figure.it.police = p;
      figure.it.oublie();
    }
    k = Math.max(0.68 * k0, k * z * 0.998);
  }
  if (!r) return;
  figure.poses = r.poses.size ? r.poses : null;
  figure.k = k;
  const [g, h, d, b] = m;
  if (k !== k0 || g + h + d + b > 0) {
    figure.marge = m;
    figure.ox = v[0] * k - g;
    figure.oy = -v[3] * k - h;
    figure.W = Math.min(L, w * k + g + d);
    figure.H = q * k + h + b;
    figure.r.cadre(figure.ox, figure.oy, figure.W, figure.H);
    if (g + h + d + b > 0) figure.r.fenetre([v[0] * k, -v[3] * k, w * k, q * k]);
  }
}
/* La scène dessinée, chaque étiquette à la place trouvée par le cœur. */
export function pose(figure, s) {
  if (!figure.poses) return s;
  const C = cles(s.etiquettes),
    M = (figure.deplacees ||= new WeakMap());
  return {
    ...s,
    etiquettes: s.etiquettes.map((e, i) => {
      const p = figure.poses.get(C[i]);
      if (!p) return e;
      let r = M.get(e);
      if (!r || r.p !== p)
        M.set(
          e,
          (r = { p, e: { ...e, x: e.x + p.x, y: e.y + p.y, vAuteur: p.rang ? undefined : e.v, v: e.v && [e.v[0] + p.x, e.v[1] + p.y], ...((p.z ?? 1) !== 1 && { z: (e.z ?? 1) * p.z }) } })
        );
      return r.e;
    }),
  };
}
export function finition(figure, s, instant) {
  const dt = figure.instantPose == null ? 16.67 : instant - figure.instantPose;
  const D = figure.D;
  // Le placement commun à plusieurs vues doit rester identique entre les étapes.
  const statique = !figure.r.enMouvement && !figure.o.reserve && (figure.o.fixe || (
    !figure.r.mobile && !figure.o.etats?.length && !D.reglages?.length && !D.points?.length &&
    !D.rotation && !D.simulation && (!D.type || D.type === 'figure')
  ));
  const q = protege(pose(figure, s), {
    cadre: [figure.ox, figure.oy, figure.ox + figure.W, figure.oy + figure.H],
    papier: clarteFond(figure),
    mobile: figure.r.mobile,
    statique,
    fixes: figure.o.etiquettes === 'fixes' || figure.D.etiquettes === 'fixes',
    // Après redimensionnement d'une figure fixe, les corrections de l'ancien
    // cadre ne doivent pas empêcher le retour à la position de l'auteur.
    memoire: instant == null || statique ? null : figure.decalages,
    dt: figure.r.enMouvement ? borne(dt, 1, 40) : 0,
    // Après une pause, c'est une autre image (une étape montrée d'un coup), pas la suite du mouvement.
    suite: dt < 120,
  });
  return detache(q, figure.pal.couleur('white'), figure.pal.couleur('black'));
}
/** Ce qu'un élève voit, toutes étapes comprises : { traits, etiquettes, coupees, superposees, barrees, ambigues }. Null sans le cœur. */
export function lisibilite(figure) {
  if (!figure.k) return null;
  return mesureLisibilite(
    scenes(figure, figure.k).map((s) => finition(figure, s)),
    [figure.ox, figure.oy, figure.ox + figure.W, figure.oy + figure.H],
    figure.it.police,
    clarteFond(figure)
  );
}
