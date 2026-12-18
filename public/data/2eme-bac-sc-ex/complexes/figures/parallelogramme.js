// OABC parallélogramme : z_C = z_B − z_A.
export default (H) => ({
  box: [-1.5, 5.5, -1.25, 5.75],
  state: { A: [3, 1], B: [4, 4] },
  handles: { A: { bounds: [0, 4.5, -0.5, 5] }, B: { bounds: [0, 4.5, 0, 5] } },
  ok: ({ A, B }) => H.inBox(H.sub(B, A), [-0.7, 4.5, 0, 5]) && H.len(A) > 0.6 && H.len(H.sub(B, A)) > 0.4,
  draw(K, { A, B }) {
    const C = H.sub(B, A), G = H.mul(0.5, B);
    K.poly('f', [[0, 0], A, B, C]);
    K.seg('ab', A, B, { fine: true }); K.seg('oc', [0, 0], C, { fine: true });
    K.vec('oa', [0, 0], A); K.vec('cb', C, B);
    K.pt('A', A); K.pt('B', B); K.pt('C', C, { color: 'noir' });
    K.lab('lA', A, 'A(z_A)', H.deg(H.sub(A, G)));
    K.lab('lB', B, 'B(z_B)', H.deg(H.sub(B, G)));
    K.lab('lC', C, 'C(z_C)', H.deg(H.sub(C, G)));
  },
  read: ({ A, B }) => [`z_C=z_B-z_A=${H.par(B)}-${H.par(A)}=${H.cx(H.sub(B, A))}`],
  guide: [
    ['A lA', 'Déplacez $A$.'], ['B lB', 'Déplacez $B$.'], ['C lC', '$C$, le quatrième sommet'],
    ['oa cb', '$\\overrightarrow{OA}=\\overrightarrow{CB}$'], ['ab oc', '$\\overrightarrow{OC}=\\overrightarrow{AB}$'], ['f', 'Le parallélogramme $OABC$'],
  ],
});
