// Formule d'Euler : e^{iθ} + e^{−iθ} = 2 cos θ.
export default (H) => ({
  box: [-2.4, 2.4, -2.4, 2.4],
  grid: 0.5,
  axes: { origin: '' },
  state: { t: 30 },
  handles: { M: { angle: 't' } },
  scene(K) { K.circ('cercle', [0, 0], 1, { color: 'clair', fine: true }); },
  draw(K, { t }) {
    const M = H.pol(1, t), N = [M[0], -M[1]], W = [2 * M[0], 0];
    K.poly('f', [[0, 0], M, W, N], { fill: '#F2F3FD' });
    K.seg('s1', M, W, { dash: true, fine: true, color: 'bleu' }); K.seg('s2', N, W, { dash: true, fine: true, color: 'bleu' });
    K.vec('v1', [0, 0], M); K.vec('v2', [0, 0], N); K.vec('w', [0, 0], W, { color: 'noir' }); K.pt('M', M);
    const s = t < 0 ? -1 : 1, b = H.abs(t), f = s * (b < 12 ? 90 : b > 168 ? 90 : b > 78 && b < 102 ? 35 : b);
    K.lab('lM', M, 'e^{i\\theta}', f, { sep: 6, color: 'bleu' }); K.lab('lN', N, 'e^{-i\\theta}', -f, { sep: 6, color: 'bleu' });
    K.lab('lw', W, '2\\cos\\theta', W[0] >= 0 ? 60 : 120, { sep: 5 }); K.show('lw', H.abs(W[0]) > 0.2);
  },
  read: ({ t }) => {
    const n = H.nearest(t, 0.01), v = 2 * H.cos(t * H.D);
    const ex = { 0: '2', 30: '\\sqrt3', 45: '\\sqrt2', 60: '1', 90: '0' }, a = H.abs(n), s = n === null ? '' : a <= 90 ? ex[a] : '-' + ex[180 - a];
    return [n === null ? `\\theta\\approx${H.num(t * H.D)}\\ \\text{rad}` : `\\theta=${H.piFrac(n)}`, `e^{i\\theta}+e^{-i\\theta}=2\\cos\\theta${n === null ? '\\approx ' + H.num(v) : '=' + s}`];
  },
  names: ['l’angle', 'la somme'],
  guide: [
    ['M lM v1', 'Faites tourner $e^{i\\theta}$.'], ['v2 lN', '$e^{-i\\theta}$, le conjugué'],
    ['w lw', 'La somme des deux : un réel'], ['s1 s2 f', 'Un losange : sa diagonale est sur l’axe réel.'],
  ],
});
