/* « %! explore » : l'élève agrandit et déplace la vue. Tout est redessiné à la nouvelle échelle : les graduations
   changent de pas, les courbes sont recalculées sur \xmin:\xmax, les traits et les nombres gardent leur taille.
   Le geste ne prend jamais la page en otage : un doigt fait défiler, deux doigts agrandissent. */
import { h, borne } from './outils.js';

const MIN = 0.1, MAX = 40, CRAN = 1.35;

/** Les bords visibles, dans l'unité des axes : \xmin, \xmax, \ymin, \ymax. */
export function bords(figure) {
  if (!figure.D?.explore) return;
  const V = figure.V, v = figure.D.vue, e = figure.D.ey || 1;
  if (!figure.base) { [V.xmin, V.xmax] = v; V.ymin = v[2] / e; V.ymax = v[3] / e; return; }
  const [g, ht, d, b] = figure.marge, k = figure.k;
  V.xmin = (figure.ox + g) / k; V.xmax = (figure.ox + figure.W - d) / k;
  V.ymin = -(figure.oy + figure.H - b) / k / e; V.ymax = -(figure.oy + ht) / k / e;
}

function centre(figure) { const c = figure.cadrage; return c ? { x: c.x, y: c.y, zoom: c.zoom } : { x: figure.base.x, y: figure.base.y, zoom: 1 }; }
function va(figure, c) {
  figure.cadrage = { x: c.x, y: c.y, zoom: borne(c.zoom, MIN, MAX) };
  figure.manipule(); figure.emet('change', figure.variables);
}
/** Agrandit de f autour du point p (en cm) ; sans p, autour du milieu. */
export function agrandit(figure, f, p) {
  if (!figure.base || figure.fige_) return;
  const c = centre(figure), z = borne(c.zoom * f, MIN, MAX), q = p || [c.x, c.y], r = c.zoom / z;
  va(figure, { x: q[0] + (c.x - q[0]) * r, y: q[1] + (c.y - q[1]) * r, zoom: z });
}
export function recentre(figure) { if (figure.cadrage) { figure.cadrage = null; figure.manipule(); figure.emet('change', figure.variables); } }

export function explore(figure) {
  figure.finExplore?.(); figure.finExplore = null;
  if (!figure.D.explore || figure.o.fixe) return;
  const s = figure.r.boite, doigts = new Map(); let ecart = 0;
  const place = e => { const b = figure.r.svg.getBoundingClientRect(), z = b.width / figure.W || 1; return [(e.clientX - b.left) / z, (e.clientY - b.top) / z]; };
  const cm = q => [(q[0] + figure.ox) / figure.k, -(q[1] + figure.oy) / figure.k];
  const milieu = () => { const L = [...doigts.values()]; return [L.reduce((a, q) => a + q[0], 0) / L.length, L.reduce((a, q) => a + q[1], 0) / L.length]; };
  const distance = () => { const [a, b] = [...doigts.values()]; return b ? Math.hypot(a[0] - b[0], a[1] - b[1]) : 0; };
  const bas = e => {
    if (figure.fige_ || e.button || e.target.closest('.mt-main,.mt-objet') || doigts.size > 1) return;
    doigts.set(e.pointerId, place(e)); ecart = distance();
    try { s.setPointerCapture(e.pointerId); } catch (_) { /* pointeur déjà relâché */ }
  };
  const bouge = e => {
    if (!doigts.has(e.pointerId) || figure.fige_ || !figure.base) return;
    const m0 = milieu(); doigts.set(e.pointerId, place(e)); const m1 = milieu(), d = distance();
    if (Math.hypot(m1[0] - m0[0], m1[1] - m0[1]) < 0.01 && d === ecart) return;
    figure.arrete();
    const c = centre(figure), z = borne(d && ecart ? c.zoom * d / ecart : c.zoom, MIN, MAX), q = cm(m0), r = c.zoom / z, k = figure.base.k * z; ecart = d;
    // Le point tenu reste sous le doigt : agrandir autour de lui, puis suivre le milieu.
    va(figure, { x: q[0] + (c.x - q[0]) * r - (m1[0] - m0[0]) / k, y: q[1] + (c.y - q[1]) * r + (m1[1] - m0[1]) / k, zoom: z });
  };
  const haut = e => { if (doigts.delete(e.pointerId)) ecart = distance(); };
  // Le pavé tactile écarté envoie une molette avec Ctrl. Une molette simple fait défiler la page.
  const roue = e => { if (!(e.ctrlKey || e.metaKey) || figure.fige_) return; e.preventDefault(); agrandit(figure, Math.exp(-e.deltaY * (e.deltaMode ? 0.05 : 0.008)), cm(place(e))); };
  const A = { pointerdown: bas, pointermove: bouge, pointerup: haut, pointercancel: haut, lostpointercapture: haut, wheel: roue };
  for (const t in A) s.addEventListener(t, A[t], t === 'wheel' ? { passive: false } : undefined);
  s.classList.add('mt-explore');
  if (figure.o.commandes) {
    const g = h('div', 'mt-loupe', figure.barre); g.setAttribute('role', 'group'); g.setAttribute('aria-label', 'Vue');
    for (const [t, nom, f] of [['−', 'Réduire', () => agrandit(figure, 1 / CRAN)], ['+', 'Agrandir', () => agrandit(figure, CRAN)], ['Recentrer', 'Recentrer', () => recentre(figure)]]) { const b = h('button', 'mt-bouton', g, t); b.type = 'button'; b.setAttribute('aria-label', nom); b.addEventListener('click', f); }
  }
  figure.finExplore = () => { for (const t in A) s.removeEventListener(t, A[t]); s.classList.remove('mt-explore'); };
}
