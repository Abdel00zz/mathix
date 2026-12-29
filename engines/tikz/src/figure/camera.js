import { ErreurTikz } from '../expression.js';
import { chronologie } from '../animation.js';
import { trajetCamera, parcoursCamera } from '../camera.js';
import { calme } from './outils.js';

/* ---------- caméra ---------- */
export function vueCamera(figure) {
  if (!figure.base) return null;
  const r = figure.D.rotation,
    p = {
      x: (figure.ox + figure.W / 2) / figure.k,
      y: -(figure.oy + figure.H / 2) / figure.k,
      zoom: figure.k / figure.base.k,
    };
  if (r) p.azimut = figure.V[r.az];
  if (r?.el) p.elevation = figure.V[r.el];
  return p;
}
/** Travelling et orbite partagent la chronologie du film, y compris pause et reprise.
      Une cible nulle rend la main au cadrage du code. */
export function camera(figure, cible, ms = 800) {
  if (!figure.base || figure.mort) return Promise.resolve(figure);
  if (!Number.isFinite(ms)) throw new ErreurTikz('Durée de caméra incorrecte.');
  const depart = figure.vueCamera,
    r = figure.D.rotation;
  const plans = Array.isArray(cible);
  const trajet = plans
    ? parcoursCamera(depart, cible, Math.max(0, ms))
    : trajetCamera(depart, cible ?? (figure.objectif ? figure.objectif(figure.env) : figure.base));
  figure.arrete();
  const cadrer = (u) => {
    const p = trajet(u);
    if (p.azimut !== undefined) figure.V[r.az] = p.azimut;
    if (p.elevation !== undefined) figure.V[r.el] = p.elevation;
    figure.cadrage = u === 1 && cible == null ? null : p;
  };
  if (figure.o?.fixe || calme() || ms <= 0) {
    cadrer(1);
    figure.dessine();
    figure.emet('change', figure.variables);
    return Promise.resolve(figure);
  }
  return figure.lance(
    chronologie([{ v: { u: 1 }, duree: ms, allure: plans ? 'lineaire' : 'lisse' }], { u: 0 }),
    cadrer
  );
}
/** Reprojection à l'échelle finale. Les fontes, tracés et poignées restent en pixels CSS. */
export function projette(figure) {
  const b = figure.base,
    p = figure.cadrage || (figure.objectif && figure.objectif(figure.env));
  const k = p ? b.k * p.zoom : b.k,
    x = p ? p.x * k - figure.W / 2 : b.ox,
    y = p ? -p.y * k - figure.H / 2 : b.oy;
  if (figure.r.mobile !== !!p) {
    figure.r.mobile = !!p;
    figure.r.replacer = true;
    figure.r.boite.classList.toggle('mt-camera', !!p);
  }
  if (figure.k === k && figure.ox === x && figure.oy === y) return;
  figure.k = k;
  figure.ox = x;
  figure.oy = y;
  figure.effaceToile = true;
  figure.r.vise(x, y, figure.W, figure.H);
  const [g, h, d, bas] = figure.marge;
  if (g + h + d + bas > 0) figure.r.fenetre([x + g, y + h, figure.W - g - d, figure.H - h - bas]);
}
