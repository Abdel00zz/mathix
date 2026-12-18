// Forme trigonométrique : module r, argument θ.
export default (H) => ({
  box: [-3.6, 3.6, -3.6, 3.6],
  state: { M: [2.4, 1.8] },
  handles: { M: { bounds: [-2.9, 2.9, -3, 3] } },
  ok: ({ M }) => H.len(M) > 0.7 && H.len(M) <= 3.15,
  draw(K, { M }) {
    const [x, y] = M, r = H.len(M), t = H.deg(M) === -180 ? 180 : H.deg(M), ar = H.min(0.75, r * 0.55), v = y >= 0 ? -90 : 90;
    K.circ('c', [0, 0], r, { color: 'clair', fine: true });
    K.seg('x', [0, 0], [x, 0]); K.seg('y', [x, 0], M); K.vec('v', [0, 0], M); K.pt('M', M);
    K.arc('t', [0, 0], ar, 0, t); K.at('lt', H.pol(ar + 0.28, t / 2), '\\theta', { color: 'rouge' });
    K.show('lt', H.abs(t) > 14); K.show('t', H.abs(t) > 1);
    K.lab('lx', [x / 2, 0], 'r\\cos\\theta', v, { sep: 6 });
    K.lab('ly', [x, y / 2], 'r\\sin\\theta', x >= 0 ? 0 : 180, { sep: 6 });
    K.lab('lr', H.mul(0.5, M), 'r', t + ((y >= 0) === (x >= 0) ? 90 : -90), { sep: 4, color: 'bleu' });
    K.lab('lM', M, 'M(z)', H.quad(x, y), { sep: 5 });
    K.show('lx', H.abs(x) > 0.9); K.show('ly', H.abs(y) > 0.45);
    K.lab('lO', [0, 0], 'O', x < 0 && y < 0 ? -45 : y < 0 ? 135 : -135, { sep: 3, petit: true });
    K.show('lO', !(y >= 0 && x < 0 && x > -1.6));
  },
  read: ({ M }) => {
    const r = H.len(M), t = H.deg(M) === -180 ? 180 : H.deg(M), n = H.nearest(t, 0.01), th = n === null ? `${H.num(t * H.D)}` : H.piFrac(n);
    return [`r${H.eq(r)}${H.num(r)}`, n === null ? `\\theta\\approx${th}\\ \\text{rad}` : `\\theta=${th}`, `z=${H.cx(M)}`, `z${H.isR(r) && n !== null ? '=' : '\\approx '}[\\,${H.num(r)}\\,;${th}\\,]`];
  },
  names: ['module', 'argument', 'forme algébrique', 'forme trigo.'],
  guide: [
    ['M lM', 'Promenez $M$ dans les quatre quadrants.'], ['t lt', '$\\theta$, un argument de $z$'],
    ['x lx', '$r\\cos\\theta$, l’abscisse de $M$'], ['y ly', '$r\\sin\\theta$, l’ordonnée de $M$'],
    ['v lr', '$r=|z|$, la distance $OM$'], ['c', 'Tous les points de module $r$'],
  ],
});
