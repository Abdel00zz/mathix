// Milieu I de [AB] : z_I = (z_A + z_B) / 2.
export default (H) => ({
  box: [-0.75, 5.25, -0.75, 5.25],
  state: { A: [1, 1], B: [4.4, 3.8] },
  handles: { A: { bounds: [0.3, 4.7, 0.4, 4.7], color: 'noir' }, B: { bounds: [0.3, 4.7, 0.4, 4.7], color: 'noir' } },
  ok: ({ A, B }) => H.len(H.sub(B, A)) > 0.8,
  draw(K, { A, B }) {
    const w = H.sub(B, A), n0 = [-w[1], w[0]], n = n0[1] < 0 ? H.mul(-1, n0) : n0, I = H.mid(A, B), up = H.deg(n);
    K.seg('s', A, B);
    K.tick('m1', A, I); K.tick('m2', I, B);
    K.pt('A', A, { color: 'noir' }); K.pt('B', B, { color: 'noir' }); K.pt('I', I);
    K.lab('lA', A, 'A(z_A)', up); K.lab('lB', B, 'B(z_B)', up); K.lab('lI', I, 'I', up + 180, { color: 'bleu' });
  },
  read: ({ A, B }) => {
    const I = H.mid(A, B);
    return H.fait('\\dfrac{z_A+z_B}{2}') ? [`z_I=\\dfrac{${H.par(A)}+${H.par(B)}}{2}=${H.cx(I)}`] : [`z_A=${H.cx(A)}`, `z_B=${H.cx(B)}`, `z_I=${H.cx(I)}`];
  },
  names: ['une extrémité', 'l’autre', 'le milieu'],
  guide: [
    ['A lA', 'Déplacez $A$ : $I$ suit.'], ['B lB', 'Déplacez $B$ : $I$ suit.'],
    ['I lI', '$I$, le milieu de $[AB]$'], ['s m1 m2', 'Deux moitiés de même longueur'],
  ],
});
