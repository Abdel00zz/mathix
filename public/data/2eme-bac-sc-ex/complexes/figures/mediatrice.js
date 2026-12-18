// Médiatrice de [AB] : |z − a| = |z − b|.
const A = [0, 0], B = [3.2, 0.8];
export default (H) => {
  const e = H.mul(1 / H.len(B), B), m = H.mul(0.5, B), n = [-e[1], e[0]];
  return {
    box: [-0.9, 4.1, -1.6, 3.4],
    grid: false, axes: false,
    state: { M: [1.1635, 2.1462] },
    handles: { M: { bounds: [-0.3, 3.3, -0.1, 3], free: (p) => { const w = H.sub(p, m), t = w[0] * e[0] + w[1] * e[1]; return H.abs(t) < 0.13 ? H.sub(p, H.mul(t, e)) : p; } } },
    ok: ({ M }) => H.len(M) > 0.35 && H.len(H.sub(M, B)) > 0.35,
    scene(K) {
      K.seg('ab', A, B);
      K.seg('med', H.add(m, H.mul(-1.6, n)), H.add(m, H.mul(3.4, n)), { color: 'bleu', fine: true });
      K.right('dr', m, e, n, 0.2, { color: '#8C8C8C' });
      K.pt('pA', A, { color: 'noir' }); K.pt('pB', B, { color: 'noir' });
      K.lab('lA', A, 'A(a)', -90, { sep: 6 }); K.lab('lB', B, 'B(b)', -90, { sep: 6 });
    },
    draw(K, { M }) {
      const a = H.len(M), b = H.len(H.sub(M, B)), on = H.abs(a - b) < 1e-3;
      K.seg('a', A, M); K.seg('b', B, M);
      K.tick('m1', A, M); K.tick('m2', M, B); K.show('m1', on); K.show('m2', on);
      K.pt('M', M); K.lab('lM', M, 'M(z)', a < b - 0.02 ? 180 : 0, { sep: 7 });
    },
    read: ({ M }) => { const a = H.len(M), b = H.len(H.sub(M, B)); return [H.abs(a - b) < 1e-3 ? '|z-a|=|z-b|' : `|z-a|${a < b ? '<' : '>'}|z-b|`]; },
    say: ({ M }) => { const a = H.len(M), b = H.len(H.sub(M, B)); return H.abs(a - b) < 1e-3 ? 'M est sur la médiatrice' : a < b ? 'M est plus près de A' : 'M est plus près de B'; },
    guide: [['M lM', 'Éloignez $M$ de la droite.'], ['a m1', 'La distance $AM=|z-a|$'], ['b m2', 'La distance $BM=|z-b|$'], ['med', 'La médiatrice de $[AB]$']],
  };
};
