// Notation exponentielle : e^{iθ} parcourt le cercle unité.
export default (H) => ({
  box: [-1.4, 1.4, -1.4, 1.4],
  grid: 0.5,
  axes: { origin: '' },
  state: { t: 60 },
  handles: { M: { angle: 't' } },
  scene(K) {
    K.circ('cercle', [0, 0], 1, { color: '#4C4C4C', fine: true });
    for (const a of [30, 45, 60, 120, 135, 150, -30, -45, -60, -120, -135, -150]) K.seg('tk' + a, H.pol(0.97, a), H.pol(1.03, a), { color: '#4C4C4C', fine: true });
    const p = { petit: true, sep: 4 };
    K.lab('e1', [1, 0], '1', -45, p); K.lab('ei', [0, 1], 'i', 45, p); K.lab('em', [-1, 0], '-1', -135, p); K.lab('emi', [0, -1], '-i', -45, p);
  },
  draw(K, { t }) {
    const M = H.pol(1, t), [x, y] = M;
    K.seg('x', [0, 0], [x, 0]); K.seg('y', [x, 0], M); K.vec('v', [0, 0], M); K.pt('M', M);
    K.arc('t', [0, 0], 0.24, 0, t); K.show('t', H.abs(t) > 1);
    K.at('lt', H.pol(0.36, t / 2), '\\theta', { color: 'rouge' }); K.show('lt', H.abs(t) > 18);
    K.lab('lx', [x / 2, 0], '\\cos\\theta', y >= 0 ? -90 : 90, { petit: true, sep: 5 }); K.show('lx', H.abs(x) > 0.3);
    K.lab('ly', [x, y / 2], '\\sin\\theta', x >= 0 ? 0 : 180, { petit: true, sep: 5 }); K.show('ly', H.abs(y) > 0.22);
    K.lab('lM', M, 'e^{i\\theta}', H.abs(t) < 12 ? 40 : H.abs(t) > 168 ? 140 : H.abs(t - 90) < 12 ? 150 : H.abs(t + 90) < 12 ? -150 : t, { sep: 7 });
  },
  read: ({ t }) => {
    const n = H.nearest(t, 0.01);
    if (n === null) return [`\\theta\\approx${H.num(t * H.D)}\\ \\text{rad}`, `e^{i\\theta}\\approx ${H.cx(H.pol(1, t))}`];
    const c = H.exCos(n), s = H.exSin(n), neg = s[0] === '-', m = s.replace('-', ''), im = m === '0' ? '' : (m === '1' ? '' : m) + 'i';
    return [`\\theta=${H.piFrac(n)}`, `e^{i\\theta}=${c === '0' ? (neg ? '-' : '') + im : c + (im ? (neg ? '-' : '+') + im : '')}`];
  },
  names: ['l’angle', 'le point'],
  guide: [
    ['M lM', 'Faites tourner le point.'], ['t lt', '$\\theta$, un argument de $e^{i\\theta}$'],
    ['x lx', '$\\cos\\theta$, l’abscisse'], ['y ly', '$\\sin\\theta$, l’ordonnée'], ['v', 'Le rayon du cercle : $1$'],
  ],
});
