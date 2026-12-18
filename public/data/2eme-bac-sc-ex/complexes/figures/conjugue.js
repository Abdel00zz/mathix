// Conjugué, opposé : trois reflets de M.
export default (H) => ({
  box: [-3.5, 3.5, -3.5, 3.5],
  axes: { unit: true },
  state: { M: [2, 1.5] },
  handles: { M: { bounds: [-2.5, 2.5, -2.9, 2.9] } },
  draw(K, { M }) {
    const [x, y] = M, N = [x, -y], P = [-x, -y], Q = [-x, y], a = H.sx(x), b = H.sx(y);
    K.seg('r1', M, N, { dash: true, fine: true }); K.seg('r2', M, Q, { dash: true, fine: true }); K.seg('r3', M, P, { dash: true, fine: true });
    K.pt('M', M); K.pt('N', N, { color: 'noir' }); K.pt('P', P, { color: 'noir' }); K.pt('Q', Q, { color: 'noir' });
    K.lab('lM', M, 'M(z)', H.deg([a, b]), { sep: 4, color: 'bleu' });
    K.lab('lN', N, "M'(\\bar z)", H.deg([a, -b]), { sep: 4 });
    K.lab('lP', P, 'P(-z)', H.deg([-a, -b]), { sep: 4 });
    K.lab('lQ', Q, 'Q(-\\bar z)', H.deg([-a, b]), { sep: 4 });
    K.show('lO', H.abs(x) > 1 || H.abs(y) > 0.8); K.show('u1', H.abs(y) > 0.3); K.show('ui', H.abs(x) > 0.6);
  },
  read: ({ M: [x, y] }) => [`z=${H.cx([x, y])}`, `\\bar z=${H.cx([x, -y])}`, `z+\\bar z=${H.num(2 * x)}`, `z\\bar z=${H.num(x * x + y * y)}`],
  names: ['le nombre', 'son reflet', 'leur somme', 'leur produit'],
  guide: [
    ['M lM', 'Déplacez $M$ : les trois autres suivent.'], ['N lN r1', '$M\'$, d’affixe $\\bar z$'],
    ['P lP r3', '$P$, symétrique de $M$ par rapport à $O$'], ['Q lQ r2', '$Q$, symétrique de $M$ par rapport à l’axe imaginaire'],
  ],
});
