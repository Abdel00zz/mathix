import { compile } from '../expression.js';
import { NS, borne } from './outils.js';
import { vise } from '../point-espace.js';

/** Le point n suit le doigt, arrivé en p sur la feuille. */
function tire(figure, n, p) {
  const Q = figure.P[n],
    R = figure.D.rotation;
  if (!Q.d.espace) return figure.contraint(n, p);
  const q = vise(Q.d, p, Q.q, figure.env, figure.V[R.az], figure.V[R.el]);
  return !!q && figure.contraint(n, q);
}

export function poignee(figure, n, fixe = false) {
  const Q = figure.P[n],
    g = document.createElementNS(NS, 'g'),
    c = (r, cl) => {
      const e = document.createElementNS(NS, 'circle');
      e.setAttribute('r', r);
      e.setAttribute('class', cl);
      g.appendChild(e);
    };
  if (Q.d.couleur) g.style.setProperty('--mt-a', figure.pal.couleur(Q.d.couleur));
  figure.r.mains.appendChild(g);
  Q.g = g;
  if (fixe) {
    c(3.2, 'mt-point');
    return;
  }
  c(22, 'mt-prise');
  c(10, 'mt-halo');
  c(4, 'mt-point');
  g.setAttribute('class', 'mt-main');
  g.setAttribute('tabindex', '0');
  g.setAttribute('role', 'slider');
  g.setAttribute('aria-label', `Point ${n}`);
  figure.r.svg.setAttribute('role', 'group');
  let dec = null;
  const lit = (e) => {
    const b = figure.r.svg.getBoundingClientRect(),
      z = b.width / figure.W || 1;
    return [((e.clientX - b.left) / z + figure.ox) / figure.k, -((e.clientY - b.top) / z + figure.oy) / figure.k / figure.D.ey];
  };
  g.addEventListener(
    'touchstart',
    (e) => {
      if (!figure.fige_) e.preventDefault();
    },
    { passive: false }
  );
  g.addEventListener('pointerdown', (e) => {
    if (figure.fige_ || e.button) return;
    const p = lit(e);
    dec = [Q.p[0] - p[0], Q.p[1] - p[1]];
    try {
      g.setPointerCapture(e.pointerId);
    } catch (_) {
      /* pointeur déjà relâché */
    }
    g.classList.add('mt-tenu');
    // Le texte sous la figure garde sa hauteur : une ligne de moins ne fait pas sauter le dessin sous le doigt.
    figure.lignes.style.minHeight = `${figure.lignes.offsetHeight}px`;
    figure.arrete();
    e.preventDefault();
    g.focus({ preventScroll: true });
  });
  g.addEventListener('pointermove', (e) => {
    if (!dec) return;
    const p = lit(e);
    if (tire(figure, n, [p[0] + dec[0], p[1] + dec[1]])) {
      figure.touchee = true;
      figure.manipule();
      figure.emet('change', figure.variables);
    }
  });
  for (const t of ['pointerup', 'pointercancel', 'lostpointercapture'])
    g.addEventListener(t, () => {
      dec = null;
      g.classList.remove('mt-tenu');
    });
  g.addEventListener('keydown', (e) => {
    const u = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[e.key];
    if (!u || figure.fige_) return;
    e.preventDefault();
    const d = Q.d,
      s = d.pas ? compile(d.pas)(figure.env) : e.shiftKey ? 0.5 : 0.1;
    let p = [Q.p[0] + u[0] * s, Q.p[1] + u[1] * s];
    if (d.c && d.c.t === 'cercle') {
      const o = figure.repere(d.c.a),
        a = Q.u + (u[0] ? -u[0] : u[1]) * (d.angles ? (2 * Math.PI) / d.angles : 0.05);
      p = [o[0] + Math.cos(a), o[1] + Math.sin(a)];
    }
    if (tire(figure, n, p)) {
      figure.touchee = true;
      figure.manipule();
      figure.emet('change', figure.variables);
    }
  });
}
export function poseMains(figure) {
  for (const n in figure.P) {
    const { g, p } = figure.P[n];
    if (!g) continue;
    const t = `translate(${(p[0] * figure.k).toFixed(2)} ${(-p[1] * figure.D.ey * figure.k).toFixed(2)})`;
    if (g._t !== t) {
      g._t = t;
      g.setAttribute('transform', t);
      if (figure.o.fixe) continue;
      g.setAttribute('aria-valuetext', p.map((v) => figure.it.nombre(v).replace('{,}', ',')).join(' ; '));
      g.setAttribute('aria-valuenow', p[0].toFixed(2));
    }
  }
}
/* tourner la figure en glissant */
export function orbite(figure, R) {
  const s = figure.r.boite;
  if (figure.finOrbite) {
    figure.finOrbite();
    figure.finOrbite = null;
  }
  if (!R) return;
  let d = null;
  const bas = (e) => {
    if (figure.fige_ || d || e.button || e.target.closest('.mt-main,.mt-objet')) return;
    d = { id: e.pointerId, x: e.clientX, y: e.clientY };
    s.setPointerCapture(e.pointerId);
  };
  const va = (e) => {
    if (!d || d.id !== e.pointerId || figure.fige_) return;
    const dx = e.clientX - d.x,
      dy = e.clientY - d.y;
    if (d.az === undefined) {
      // Un simple clic ne doit pas interrompre le film.
      if (Math.hypot(dx, dy) < 2) return;
      if (figure.film?.cadrer) figure.arrete();
      d.az = figure.V[R.az];
      d.el = figure.V[R.el];
    }
    figure.V[R.az] = d.az - dx * 0.5;
    if (R.el) figure.V[R.el] = borne(d.el + dy * 0.4, -89, 89);
    figure.manipule();
    figure.emet('change', figure.variables);
  };
  const haut = (e) => {
    if (d?.id === e.pointerId) d = null;
  };
  const actions = { pointerdown: bas, pointermove: va, pointerup: haut, pointercancel: haut, lostpointercapture: haut };
  for (const t in actions) s.addEventListener(t, actions[t]);
  figure.finOrbite = () => {
    for (const t in actions) s.removeEventListener(t, actions[t]);
  };
}
