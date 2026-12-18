// Translation de vecteur u(a) : z' = z + a.
const FR = [-2, 2.2, -2, 2.2], TRI = [[0, 0], [0.7, 0.1], [0.15, 0.6]], a = [1.9, 1.3];
export default (H) => ({
  box: [-2.3, 2.5, -2.3, 2.5],
  axes: false,
  state: { M: [-1.2, -1] },
  handles: { M: { bounds: FR } },
  ok: ({ M }) => TRI.every((v) => H.inBox(H.add(M, v), FR) && H.inBox(H.add(H.add(M, v), a), FR)),
  draw(K, { M }) {
    const N = H.add(M, a);
    K.poly('f', TRI.map((v) => H.add(M, v)), { fill: '#E4E8FB', color: 'bleu', w: 1 });
    K.poly('g', TRI.map((v) => H.add(N, v)), { fill: '#EDEDED', color: 'noir', w: 1 });
    K.vec('v', M, N); K.pt('M', M); K.pt('N', N, { color: 'noir' });
    K.lab('lM', M, 'M', -90, { color: 'bleu', sep: 6 }); K.lab('lN', N, "M'", -50, { sep: 5 });
    K.lab('lu', H.add(M, H.mul(0.58, a)), '\\vec u(a)', H.deg(a) + 90, { sep: 4 });
  },
  read: () => ["z'=z+a"],
  guide: [['M lM f', 'Déplacez le triangle.'], ['v lu', 'Le vecteur $\\vec u$, d’affixe $a$'], ['N lN g', 'L’image du triangle']],
});
