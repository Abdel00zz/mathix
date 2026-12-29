import { a2, arcs, f2 } from './geometrie.js';

// Demi-ellipse normalisée, du haut vers le bas. Les cubiques sont aussi
// lisibles par le calcul des collisions et des distances aux étiquettes.
const DEMI = arcs([1, 0], [0, 1], -90, 90);

/** Nœud TikZ dans son repère local, axe horizontal et face visible à droite. */
export function cylindreNoeud(it, c, bw, bh, n, a) {
  if (!(bw > 0 && bh > 0)) return;
  const [x, y] = c, ry = bh / 2, rx = Math.min(bw / 2, ry * Math.max(0, n.aspect ?? 1));
  const gauche = x - bw / 2 + rx, droite = x + bw / 2 - rx;
  const demi = (cx, dx, dy) => {
    const p = ([u, v]) => a2([cx + u * dx, y + v * dy]);
    return DEMI.map(q => 'C' + p(q.c1) + ' ' + p(q.c2) + ' ' + p(q.p)).join('');
  };
  const flanc = 'M' + a2([gauche, y - ry]) + demi(gauche, -rx, ry) + 'H' + f2(droite);
  const contour = flanc + demi(droite, rx, -ry) + 'Z';
  const joint = demi(droite, -rx, -ry);
  const personnalise = n.cylPerso && (!a.fill || a.fill === 'none');
  const corps = personnalise ? n.cylCorps ?? it.pal.couleur('white') : a.fill;
  const face = personnalise ? n.cylBase ?? it.pal.couleur('white') : a.fill;
  const fond = { transform: a.transform, 'fill-opacity': a['fill-opacity'] };
  // Deux surfaces disjointes pour ne pas cumuler les opacités sur la face.
  if (corps && corps !== 'none') {
    it.ajoute('path', { ...fond, fill: corps, d: corps === face ? contour : flanc + joint + 'Z' });
  }
  if (corps !== face && face && face !== 'none' && rx > 0) {
    it.ajoute('ellipse', { ...fond, fill: face, cx: f2(droite), cy: f2(y), rx: f2(rx), ry: f2(ry) });
  }
  // Un seul passage d'encre, y compris sur la jonction entre les deux teintes.
  if (a.stroke && a.stroke !== 'none') {
    const bord = rx > 0 && droite > gauche ? 'M' + a2([droite, y + ry]) + joint : '';
    it.ajoute('path', { ...a, fill: 'none', d: contour + bord });
  }
}
