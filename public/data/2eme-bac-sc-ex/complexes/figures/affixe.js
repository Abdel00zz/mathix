// Affixe du vecteur AB : z_B − z_A, le même vecteur dessiné depuis O.
export default (H) => ({
  box: [-0.75, 5.25, -0.75, 5.25],
  state: { A: [1, 2.5], B: [3.5, 4.1] },
  handles: { A: { bounds: [0, 4.4, 0, 4.7] }, B: { bounds: [0, 4.4, 0, 4.7] } },
  ok: ({ A, B }) => H.inBox(H.sub(B, A), [-0.5, 4.2, -0.5, 4.6]) && H.len(H.sub(B, A)) > 0.6,
  draw(K, { A, B }) {
    const w = H.sub(B, A), t = H.deg(w);
    K.seg('a', [0, 0], A, { dash: true, fine: true, color: 'gris' });
    K.seg('b', [0, 0], B, { dash: true, fine: true, color: 'gris' });
    K.vec('d', [0, 0], w, { color: 'noir' });
    K.vec('v', A, B);
    K.pt('A', A); K.pt('B', B);
    K.lab('lA', A, 'A(z_A)', t + 180, { sep: 5 });
    K.lab('lB', B, 'B(z_B)', t < 60 ? 0 : 90, { sep: 5 });
    K.lab('ld', w, 'z_B-z_A', t - 70, { sep: 4 });
    K.show('ld', H.fait('z_B-z_A'));
  },
  read: ({ A, B }) => (H.fait('z_B-z_A')
    ? [`z_B-z_A=${H.par(B)}-${H.par(A)}=${H.cx(H.sub(B, A))}`]
    : [`z_A=${H.cx(A)}`, `z_B=${H.cx(B)}`, `\\overrightarrow{AB}:\\ ${H.cx(H.sub(B, A))}`]),
  names: ['départ', 'arrivée', 'le vecteur'],
  guide: [
    ['A lA', 'Déplacez $A$.'], ['B lB', 'Déplacez $B$.'],
    ['v', 'Le vecteur $\\overrightarrow{AB}$'], ['d ld', 'Le même vecteur, dessiné depuis $O$'],
    ['a', '$\\overrightarrow{OA}$, d’affixe $z_A$'], ['b', '$\\overrightarrow{OB}$, d’affixe $z_B$'],
  ],
});
