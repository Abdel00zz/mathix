// Cercle de centre A et de rayon r : |z − a| = r.
const R = 1.6;
export default (H) => ({
  box: [-2.3, 2.3, -2.3, 2.3],
  grid: false, axes: false,
  state: { M: [1.28, 0.96] },
  handles: { M: { bounds: [-1.75, 1.75, -1.95, 1.95], free: (p) => { const r = H.len(p); return H.abs(r - R) < 0.16 ? H.mul(R / r, p) : p; } } },
  ok: ({ M }) => H.len(M) > 0.5,
  scene(K) { K.circ('cercle', [0, 0], R, { color: 'bleu' }); K.pt('cA', [0, 0], { color: 'noir' }); },
  draw(K, { M }) {
    const t = H.deg(M), on = H.abs(H.len(M) - R) < 1e-6;
    K.seg('v', [0, 0], M); K.pt('M', M);
    K.lab('lM', M, 'M(z)', t, { sep: 5 });
    K.lab('lr', H.mul(0.5, M), 'r', t + ((M[0] >= 0) === (M[1] >= 0) ? 90 : -90), { sep: 4 });
    K.show('lr', on);
    K.lab('lA', [0, 0], 'A(a)', M[1] >= 0 ? -90 : 90, { sep: 6 });
  },
  read: ({ M }) => { const r = H.len(M); return [H.abs(r - R) < 1e-6 ? '|z-a|=r' : `|z-a|${r < R ? '<' : '>'}r`]; },
  say: ({ M }) => (H.abs(H.len(M) - R) < 1e-6 ? 'M est sur le cercle' : H.len(M) < R ? 'M est à l’intérieur' : 'M est à l’extérieur'),
  guide: [['M lM', 'Éloignez $M$ du cercle.'], ['v lr', 'La distance $AM=|z-a|$'], ['lA cA', 'Le centre $A$, d’affixe $a$']],
});
