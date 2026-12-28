import { CLAIR } from '../couleurs.js';

// Tous les éléments et la zone de saisie restent montés pendant la lecture.
// Les coordonnées projetées sont en pixels CSS, indépendamment de la densité.
export const dessin = `<svg class="dessin" role="group" aria-label="Construction géométrique">
  <g aria-hidden="true">
    <path class="graduations" stroke="#c1cddc" stroke-width="1.1"/>
    <g class="nombres" text-anchor="middle" fill="#677895" font-size="13"></g>
    <path class="guide" stroke="#318b82" stroke-width="1.6" stroke-linecap="round"/>
    <path class="projection" fill="none" stroke="currentColor" stroke-opacity=".55" stroke-width="1.3" stroke-dasharray="4 5"/>
    <path class="trait" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"/>
  </g>
  <g class="point" tabindex="0" role="slider" aria-valuemin="0" aria-valuemax="100">
    <circle r="23" fill="transparent"/>
    <circle class="halo" r="15" fill="currentColor" fill-opacity=".12"/>
    <circle class="centre" r="8" fill="currentColor" stroke="white" stroke-width="2.5"/>
    <text class="lettre" pointer-events="none" fill="#162a4a"></text>
  </g>
</svg>`;

export const nombre = n => Number(n.toFixed(2)).toString().replace('.', ',');
export const coordonnees = p => `(${p.map(nombre).join(' ; ')})`;

export function construire(svg, c) {
  const q = classe => svg.querySelector('.' + classe);
  const poignee = q('point'), lettre = q('lettre'), trait = q('trait'), rappel = q('projection');
  const [a, b] = c.segment, o = c.origine;
  const dx = b[0] - a[0], dy = b[1] - a[1];
  const bornes = [0, 1].map(i => [Math.min(a[i], b[i], o[i]), Math.max(a[i], b[i], o[i])]);
  const [[x0, x1], [y0, y1]] = bornes;
  const centre = [(x0 + x1) / 2, (y0 + y1) / 2];
  const axe = !dy && o[1] < a[1] && Number.isInteger(dx) && Math.abs(dx) <= 8;
  svg.style.color = CLAIR[c.couleur];
  poignee.setAttribute('aria-label', `Déplacer ${c.nom} le long du segment`);
  lettre.textContent = c.etiquette;
  const [ancrage, u, v] = { above: ['middle', 0, -24], below: ['middle', 0, 43],
    left: ['end', -23, 8], right: ['start', 23, 8] }[c.ancre];
  lettre.setAttribute('text-anchor', ancrage);
  lettre.setAttribute('x', u);
  lettre.setAttribute('y', v);
  const graduations = [];
  if (axe) for (let i = 0; i <= Math.abs(dx); i++) {
    const t = document.createElementNS(svg.namespaceURI, 'text');
    const x = a[0] + i * Math.sign(dx);
    t.textContent = nombre(x);
    q('nombres').append(t);
    graduations.push({ x, t });
  }

  let echelle, tx, ty, largeur, hauteur, depart;
  const projette = ([x, y]) => [tx + x * echelle, ty - y * echelle];
  function taille() {
    largeur = svg.clientWidth;
    hauteur = svg.clientHeight;
  }
  function cadre(zoom) {
    // Réserver le même espace à la lettre jusqu'au grossissement maximal.
    const marge = Math.min(largeur * 0.30, Math.max(28, c.etiquette.length * 10 + Math.abs(u) + 5));
    const haut = 100, bas = c.ancre === 'below' ? 56 : 42;
    const horizontal = x1 === x0 ? Infinity : Math.max(1, largeur - 2 * marge) / (x1 - x0);
    const vertical = y1 === y0 ? Infinity : Math.max(1, hauteur - haut - bas) / (y1 - y0);
    echelle = Math.min(horizontal, vertical) * zoom / 1.25;
    tx = largeur / 2 - centre[0] * echelle;
    ty = (hauteur + haut - bas) / 2 + centre[1] * echelle;
    const [ax, ay] = projette(a), [bx, by] = projette(b);
    const n = 5 / Math.hypot(dx, dy), nx = -dy * n, ny = -dx * n;
    depart = projette(o);
    const butee = (x, y) => `M${x - nx} ${y - ny}l${2 * nx} ${2 * ny}`;
    q('guide').setAttribute('d', `M${ax} ${ay}L${bx} ${by}${butee(ax, ay)}${butee(bx, by)}`);
    if (axe) {
      const base = depart[1];
      let d = `M${ax} ${base}H${bx}`;
      let dernier = -Infinity;
      for (const { x, t } of graduations) {
        const px = projette([x, 0])[0];
        const visible = Math.abs(px - dernier) > 12 + 7 * t.textContent.length;
        if (visible) dernier = px;
        t.setAttribute('x', px);
        t.setAttribute('y', base + 24);
        t.setAttribute('visibility', visible ? 'visible' : 'hidden');
        d += `M${px} ${base - 4}v8`;
      }
      q('graduations').setAttribute('d', d);
    }
  }
  function affiche(p) {
    const [x,y] = projette(p);
    poignee.setAttribute('transform', `translate(${x} ${y})`);
    poignee.setAttribute('aria-valuenow', Math.round(100 * fraction(p)));
    poignee.setAttribute('aria-valuetext', coordonnees(p));
    trait.setAttribute('d', `M${depart[0]} ${depart[1]}L${x} ${y}`);
    if (axe) {
      rappel.setAttribute('d', `M${x} ${y}V${depart[1]}`);
      rappel.style.opacity = Math.min(1, Math.abs(x - depart[0]) / 16);
    }
  }
  const fraction = p => Math.abs(dx) > Math.abs(dy) ? (p[0] - a[0]) / dx : (p[1] - a[1]) / dy;
  function clavier(p, touche, pas) {
    const u = fraction(p);
    const f = { Home: 0, End: 1, ArrowLeft: u - pas, ArrowDown: u - pas, ArrowRight: u + pas, ArrowUp: u + pas }[touche];
    return f === undefined ? null : [a[0] + f * dx, a[1] + f * dy];
  }
  function position(e) {
    const r = svg.getBoundingClientRect();
    return [(e.clientX - r.left - tx) / echelle, (ty - e.clientY + r.top) / echelle];
  }
  return { taille, cadre, affiche, position, poignee, clavier };
}
