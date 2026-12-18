// Angle orienté (AB, CD) : argument de (z_D − z_C) / (z_B − z_A).
const A = [0.7, 2.4], C = [3.7, 0.6];
export default (H) => ({
  box: [0, 5.4, 0, 5.4],
  axes: false,
  state: { B: [3.7, 3.4], D: [4.7, 2.6] },
  handles: {
    B: { bounds: [0.3, 5, 0.4, 4.9], free: (p, s) => H.add(A, H.magnet(H.sub(p, A), H.deg(H.sub(s.D, C)))) },
    D: { bounds: [1.9, 5, 0.3, 4.9], color: 'noir', free: (p, s) => H.add(C, H.magnet(H.sub(p, C), H.deg(H.sub(s.B, A)))) },
  },
  ok: ({ B, D }) => H.len(H.sub(B, A)) > 1 && H.len(H.sub(D, C)) > 1 && H.inBox(H.add(A, H.sub(D, C)), [0.15, 5.2, 0.2, 5.2]),
  scene(K) { K.pt('pA', A, { color: 'noir' }); K.pt('pC', C, { color: 'noir' }); },
  draw(K, { B, D }) {
    const u = H.sub(B, A), v = H.sub(D, C), a = H.deg(u), th = H.norm(H.deg(v) - a), m = a + th / 2;
    K.vec('w', A, H.add(A, v), { dash: true, fine: true, color: 'noir' });
    K.vec('v', A, B); K.vec('d', C, D, { color: 'noir' });
    K.pt('B', B); K.pt('D', D, { color: 'noir' });
    K.arc('t', A, 0.8, a, a + th); K.show('t', H.abs(th) > 2);
    K.at('lt', H.add(A, H.pol(1.08, m)), '\\theta', { color: 'rouge' }); K.show('lt', H.abs(th) > 14);
    K.lab('lB', B, 'B', a - H.sx(th) * 60); K.lab('lD', D, 'D', H.deg(v));
    K.lab('lA', A, 'A', m + 180); K.lab('lC', C, 'C', H.deg(v) + 180);
  },
  read: ({ B, D }) => {
    const u = H.sub(B, A), v = H.sub(D, C), n = u[0] ** 2 + u[1] ** 2, q = H.mul(1 / n, H.cmul(v, [u[0], -u[1]])), t = H.norm(H.deg(v) - H.deg(u));
    const droit = H.abs(t - H.round(t / 90) * 90) < 1e-6, z = q.map((c) => (H.abs(c) < 1e-9 ? 0 : c));
    return [`\\dfrac{z_D-z_C}{z_B-z_A}${H.eq(...z)}${H.cx(z)}`, droit ? `\\theta=${H.piFrac(H.round(t))}` : `\\theta\\approx${H.num(t, 0)}^\\circ`];
  },
  say: ({ B, D }) => {
    const t = H.abs(H.norm(H.deg(H.sub(D, C)) - H.deg(H.sub(B, A))));
    return H.abs(t - 90) < 1e-6 ? 'Imaginaire pur : les droites sont perpendiculaires' : t < 1e-6 || H.abs(t - 180) < 1e-6 ? 'Réel : les droites sont parallèles' : '';
  },
  names: ['le quotient', 'son argument'],
  guide: [
    ['B lB', 'Déplacez $B$.'], ['D lD', 'Déplacez $D$ jusqu’à l’angle droit.'],
    ['t lt', '$\\theta$, de $\\overrightarrow{AB}$ vers $\\overrightarrow{CD}$'],
    ['v', 'Le vecteur $\\overrightarrow{AB}$'], ['d', 'Le vecteur $\\overrightarrow{CD}$'], ['w', '$\\overrightarrow{CD}$, reporté en $A$'],
  ],
});
