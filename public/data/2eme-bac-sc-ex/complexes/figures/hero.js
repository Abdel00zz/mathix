// Le nombre z = x + iy : un point, un vecteur et un nombre.
export default (H) => ({
  box: [-0.75, 4.25, -0.75, 4.25],
  axes: { unit: true },
  state: { M: [3, 2] },
  handles: { M: { bounds: [0, 3.4, 0, 3.6] } },
  draw(K, { M }) {
    const [x, y] = M;
    K.seg('px', M, [x, 0], { dash: true, fine: true });
    K.seg('py', M, [0, y], { dash: true, fine: true });
    K.vec('v', [0, 0], M);
    K.pt('M', M);
    K.lab('lx', [x, 0], 'x', -90, { sep: 6 });
    K.lab('ly', [0, y], 'y', 180, { sep: 6 });
    K.lab('lM', M, 'z=x+iy', 90, { sep: 5 });
    K.show('lx', x > 0.25); K.show('ly', y > 0.25);
    K.show('u1', H.abs(x - 1) > 0.4); K.show('ui', H.abs(y - 1) > 0.4);
  },
  read: ({ M }) => [`z=${H.cx(M)}`],
  guide: [
    ['M v lM', '$z$ : à la fois un point, un vecteur et un nombre. Déplacez-le.'],
    ['px lx', '$x$, la partie réelle'],
    ['py ly', '$y$, la partie imaginaire'],
  ],
});
