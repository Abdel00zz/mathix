// Module : |z| = OM, l'hypoténuse d'un triangle rectangle.
export default (H) => ({
  box: [-0.85, 5.15, -0.95, 5.05],
  state: { M: [4, 3] },
  handles: { M: { bounds: [0.6, 4.6, 0.6, 4.4] } },
  draw(K, { M }) {
    const [x, y] = M;
    K.poly('f', [[0, 0], [x, 0], M]);
    K.right('q', [x, 0], [-1, 0], [0, 1], 0.28);
    K.seg('x', [0, 0], [x, 0]); K.seg('y', [x, 0], M);
    K.vec('v', [0, 0], M); K.pt('M', M);
    K.lab('lx', [x / 2, 0], 'x', -90, { sep: 6 }); K.lab('ly', [x, y / 2], 'y', 0, { sep: 6 });
    K.lab('lr', H.mul(0.5, M), '|z|=OM', H.deg(M) + 90, { sep: 4, color: 'bleu' }); K.lab('lM', M, 'M(z)', 90);
  },
  read: ({ M: [x, y] }) => {
    const r = H.hypot(x, y);
    if (!H.fait('x^2+y^2')) return [`z=${H.cx([x, y])}`, `|z|${H.isR(r) ? '=' : '\\approx '}${H.num(r)}`];
    return [`|z|=\\sqrt{${H.num(x)}^2+${H.num(y)}^2}=\\sqrt{${H.num(x * x + y * y)}}${H.isR(r) && H.isR(H.sqrt(+(x * x + y * y).toFixed(6))) ? '=' : '\\approx '}${H.num(r)}`];
  },
  names: ['le nombre', 'son module'],
  guide: [
    ['M lM', 'Déplacez $M$.'], ['v lr', '$|z|=OM$, l’hypoténuse'], ['x lx', '$x$, le côté horizontal'],
    ['y ly', '$y$, le côté vertical'], ['q f', 'Un triangle rectangle : pensez à Pythagore.'],
  ],
});
