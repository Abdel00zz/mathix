/* ---------- taille ---------- */
export function taille(figure, force) {
  const L = figure.racine.clientWidth;
  if (!L || figure.mort) return;
  if (!force && L === figure.largeur) return;
  figure.largeur = L;
  figure.poses = null;
  figure.marge = [0, 0, 0, 0];
  figure.r.fenetre(null);
  if (figure.it.police !== figure.o.police) {
    figure.it.police = figure.o.police;
    figure.it.oublie();
  }
  // Sur une planche, la taille dépend du cadre imprimé et non de la fenêtre de l'auteur.
  const Hm = Math.max(140, Math.min(figure.o.hauteurMax, figure.o.fixe ? Infinity : (globalThis.innerHeight || 900) * 0.72)),
    D = figure.D;
  if (!D) return;
  const v = figure.o.vue || D.vue;
  if (v) {
    const w = v[1] - v[0],
      q = v[3] - v[2];
    figure.k = Math.min(L / w, Hm / q, figure.o.echelleMax || Infinity);
    figure.vue = v;
    figure.r.cadre(v[0] * figure.k, -v[3] * figure.k, w * figure.k, q * figure.k);
    figure.W = w * figure.k;
    figure.H = q * figure.k;
    figure.ox = v[0] * figure.k;
    figure.oy = -v[3] * figure.k;
    prevoit(figure, figure.k);
    figure.arrange(L, Hm);
    recadre(figure);
    figure.dessine(true);
    return;
  }
  try {
    while (!ajuste(figure, L, Hm));
  } catch (e) {
    figure.erreur(e);
    return;
  }
  figure.dessine(true);
}
/** La plus petite lettre d'une image LaTeX réduite, en pixels. */
const PLANCHER = 6;
/* Vue automatique : l'échelle de LaTeX, réduite si la figure est trop large. Répond faux quand il faut
   recommencer avec un texte plus petit. */
function ajuste(figure, L, Hm) {
  let k = figure.o.police * 2.845 * (figure.o.echelle || 1);
  const m = 6;
  const mes = (k0) => {
    const pts = {};
    for (const n in figure.P) pts[n] = figure.P[n].p;
    figure.resous();
    return figure.it.rend(figure.code, {
      k: k0,
      variables: figure.variables,
      points: pts,
      graine: figure.graineFigure,
    });
  };
  figure.it.largeur = L;
  const image = figure.D.proportions; // le texte suit l'échelle, comme dans l'image imprimée par LaTeX
  prevoit(figure, k);
  const premier = mes(k), page = premier.planche; // plusieurs images : elles vont à la ligne, la hauteur est libre
  if (page || image) figure.D.etiquettes = 'fixes';
  let b = premier.boite || [0, 0, 60, 40];
  for (const n in figure.P) {
    const p = figure.P[n].p;
    b = [
      Math.min(b[0], p[0] * k - 14),
      Math.min(b[1], -p[1] * k - 14),
      Math.max(b[2], p[0] * k + 14),
      Math.max(b[3], -p[1] * k + 14),
    ];
  }
  for (let i = 0; i < 5; i++) {
    const w = b[2] - b[0] + 2 * m,
      q = b[3] - b[1] + 2 * m,
      r = Math.min((L - 1) / w, page ? Infinity : Hm / q);
    if (r >= 1 && (i || page || r < 1.02 || figure.o.agrandir === false)) break;
    let z = r >= 1 ? Math.min(r, 1.25) : r * 0.985;
    if (image) {
      if (r >= 1 && i) break;
      const p = Math.max(PLANCHER, figure.it.police * (r >= 1 ? Math.min(r, 1.2) : r > 0.985 ? r * 0.995 : r));
      figure.it.police = p;
      figure.it.oublie();
      if (p > PLANCHER) z = (p * 2.845 * (figure.o.echelle || 1)) / k;
    }
    k *= z;
    b = mes(k).boite || b;
    if (r >= 1) {
      const w2 = b[2] - b[0] + 2 * m;
      if (w2 <= L) break;
    }
  }
  /* Les étiquettes gardent leur taille : si elles remplissent seules la largeur, réduire l'échelle écrase la
     figure sans la faire entrer. On reprend alors avec un texte un peu plus petit. */
  const trop = (b[2] - b[0] + 2 * m) / L;
  if (trop > 1.01 && !page && !image && figure.it.police > 10.5) {
    figure.it.police = Math.max(10.5, (figure.it.police / trop) * 0.99);
    figure.it.oublie();
    return false;
  }
  figure.k = k;
  figure.ox = Math.floor(b[0] - m);
  figure.oy = Math.floor(b[1] - m);
  figure.W = Math.min(L, Math.ceil(b[2] - b[0] + 2 * m));
  figure.H = Math.ceil(b[3] - b[1] + 2 * m);
  figure.vue = [figure.ox / k, (figure.ox + figure.W) / k, -(figure.oy + figure.H) / k, -figure.oy / k];
  figure.r.cadre(figure.ox, figure.oy, figure.W, figure.H);
  figure.arrange(L, Hm);
  recadre(figure);
  return true;
}
/* Avant le premier dessin, un tour à blanc relève les textes à mesurer. */
export function prevoit(figure, k) {
  if (figure.scene) return;
  figure.r.prevoit(() => {
    figure.resous();
    const pts = {};
    for (const n in figure.P) pts[n] = figure.P[n].p;
    figure.it.rend(figure.code, { k, variables: figure.variables, points: pts, graine: figure.graineFigure });
  });
  figure.it.oublie();
}
export function recadre(figure) {
  figure.base = {
    k: figure.k,
    ox: figure.ox,
    oy: figure.oy,
    x: (figure.ox + figure.W / 2) / figure.k,
    y: -(figure.oy + figure.H / 2) / figure.k,
    zoom: 1,
  };
  if (figure.traces?.length || figure.peintre) figure.r.canevas(figure.W, figure.H);
  for (const t of figure.traces || []) t.dessine = 0;
  figure.effaceToile = true;
}
