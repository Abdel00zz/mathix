import { Env } from '../etat.js';
import { peintImages } from './images.js';

/* ---------- traces ---------- */
export function echantillonne(figure, discret) {
  const aDiscret = figure.D.chaque.length > 0 && !figure.D.derive.length;
  if (aDiscret && !discret && figure.sim && figure.V.t > 0) return;
  for (const t of figure.traces || []) {
    if (!t.fx) continue;
    if (t.fs && !t.fs(figure.env)) {
      if (!t.points) t.coupe = true;
      continue;
    }
    const x = t.fx(figure.env),
      y = t.fy(figure.env) * figure.D.ey;
    if (!isFinite(x + y)) {
      t.coupe = true;
      continue;
    }
    ajoutePoint(figure, t, x, y);
  }
}
// Pour une traîne de longueur imposée, réutiliser la place du plus ancien couple.
// L’indice de tête reste pair. Une coupure occupe aussi un couple.
function inscrit(figure, t, x, y) {
  const p = t.p;
  if (t.max && p.length === 2 * t.max) {
    const i = t.debut || 0;
    p[i] = x;
    p[i + 1] = y;
    t.debut = i + 2 === p.length ? 0 : i + 2;
    t.dessine = -1;
    return;
  }
  p.push(x, y);
  // Sans limite explicite, amortir les effacements de la toile.
  if (!t.max && p.length > 120000) {
    p.splice(0, 30000);
    t.dessine = 0;
    figure.effaceToile = true;
  }
}

export function ajoutePoint(figure, t, x, y) {
  const p = t.p;
  if (t.coupe && p.length && !t.points) {
    inscrit(figure, t, NaN, NaN);
  } else if (p.length && !t.points) {
    const d = figure.k ? 0.6 / figure.k : 0.01;
    const fin = t.debut || p.length;
    if (Math.abs(p[fin - 2] - x) < d && Math.abs(p[fin - 1] - y) < d) return;
  }
  t.coupe = false;
  inscrit(figure, t, x, y);
}

function indice(t, i) {
  const j = (t.debut || 0) + 2 * i;
  return j < t.p.length ? j : j - t.p.length;
}

export function dessineTraces(figure) {
  const T = figure.traces || [];
  for (const t of T)
    if (t.nom && figure.scene) {
      if (t.fs && !t.fs(figure.env)) {
        t.coupe = true;
        continue;
      }
      const q = figure.scene.points.get(t.nom),
        n = t.debut || t.p.length;
      if (q && q.p && !(t.points && n && t.p[n - 2] === q.p[0] && t.p[n - 1] === q.p[1]))
        ajoutePoint(figure, t, q.p[0], q.p[1]);
    }
  const images = !!figure.scene?.images?.length;
  if (!T.length && !figure.peintre && !images) {
    if (figure.avecImages) figure.r.efface();
    figure.avecImages = false;
    return;
  }
  const neuve = images || figure.peintre || figure.avecImages; // tout se repeint, image comprise
  figure.avecImages = images;
  if (figure.r.canevas(figure.W, figure.H)) figure.effaceToile = true;
  const c = figure.r.toile.getContext('2d'),
    ex = figure.r.toile.width / figure.W,
    ey = figure.r.toile.height / figure.H,
    k = figure.k;
  if (figure.effaceToile || neuve || T.some((t) => t.dessine < 0)) {
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.clearRect(0, 0, figure.r.toile.width, figure.r.toile.height);
    for (const t of T) t.dessine = 0;
    figure.effaceToile = false;
  }
  c.setTransform(ex, 0, 0, ey, -figure.ox * ex, -figure.oy * ey);
  if (images) peintImages(figure, c);
  for (const t of T) {
    const p = t.p,
      n = p.length / 2;
    if (t.dessine >= n) continue;
    const s = figure.it.applique(
        t.o,
        { ...figure.it.e0, n: {} },
        figure.it.sortie ? new Env(figure.it, figure.it.racine) : figure.env
      ).s,
      w = figure.it.epais(s);
    c.strokeStyle = c.fillStyle = s.col;
    c.globalAlpha = s.op;
    c.lineWidth = Math.max(0.6, w);
    c.lineJoin = c.lineCap = 'round';
    if (t.points) {
      const r = Math.max(1.1, w * 1.05);
      c.beginPath();
      for (let i = t.dessine; i < n; i++) {
        const j = indice(t, i),
          x = p[j] * k,
          y = -p[j + 1] * k;
        c.moveTo(x + r, y);
        c.arc(x, y, r, 0, 6.2832);
      }
      c.fill();
    } else {
      if (s.tir) c.setLineDash(s.tir.map((v) => v * figure.it.px));
      c.beginPath();
      let haut = true;
      for (let i = Math.max(0, t.dessine - 1); i < n; i++) {
        const j = indice(t, i),
          x = p[j];
        if (x !== x) {
          haut = true;
          continue;
        }
        if (haut) {
          c.moveTo(x * k, -p[j + 1] * k);
          haut = false;
        } else c.lineTo(x * k, -p[j + 1] * k);
      }
      c.stroke();
      c.setLineDash([]);
    }
    c.globalAlpha = 1;
    t.dessine = n;
  }
  if (figure.peintre) {
    c.save();
    figure.peintre(c, {
      X: (x) => x * k,
      Y: (y) => -y * figure.D.ey * k,
      k,
      V: figure.variables,
      couleur: (n) => figure.pal.couleur(n),
      t: figure.V.t,
    });
    c.restore();
  }
}
