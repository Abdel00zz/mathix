// Rotation de centre Ω et d'angle θ : z' − ω = e^{iθ}(z − ω).
const TRI = [[0, 0], [0.4, 0.35], [-0.1, 0.5]];
export default (H) => ({
  box: [-2.3, 2.5, -2.3, 2.5],
  axes: false,
  state: { M: [1.2, 0.1], t: 60 },
  handles: { M: { bounds: [-1.4, 1.4, -1.4, 1.4] } },
  sliders: { t: { min: -180, max: 180, step: 15, label: (t) => `\\theta=${H.piFrac(t)}`, aria: 'Angle thêta en degrés' } },
  ok: ({ M }) => H.len(M) > 0.85 && TRI.every((v) => H.len(H.add(M, v)) < 1.74),
  scene(K) { K.pt('pO', [0, 0], { color: 'noir' }); },
  draw(K, { M, t }) {
    const T = TRI.map((v) => H.add(M, v)), e = H.pol(1, t), G = T.map((v) => H.cmul(v, e)), a = H.deg(M), N = G[0];
    K.seg('r1', [0, 0], M, { dash: true, fine: true }); K.seg('r2', [0, 0], N, { dash: true, fine: true });
    K.poly('f', T, { fill: '#E4E8FB', color: 'bleu', w: 1 }); K.poly('g', G, { fill: '#EDEDED', color: 'noir', w: 1 });
    K.pt('M', M); K.pt('N', N, { color: 'noir' });
    K.arc('t', [0, 0], 0.6, a, a + t); K.show('t', H.abs(t) >= 15);
    K.at('lt', H.pol(0.86, a + t / 2), '\\theta', { color: 'rouge' }); K.show('lt', H.abs(t) >= 30);
    K.lab('lM', M, 'M', a - 90, { color: 'bleu', sep: 7 }); K.lab('lN', N, "M'", a + t - (t === 0 ? 0 : 90), { sep: 7 });
    K.lab('lO', [0, 0], '\\Omega', a + t / 2 + 180, { sep: 6 });
  },
  read: ({ t }) => [t === 0 ? "z'=z" : H.abs(t) === 180 ? "z'-\\omega=-(z-\\omega)" : H.abs(t) === 90 ? `z'-\\omega=${t < 0 ? '-' : ''}i\\,(z-\\omega)` : `z'-\\omega=e^{${t < 0 ? '-' : ''}i${H.piFrac(H.abs(t))}}(z-\\omega)`],
  say: ({ t }) => (t === 0 ? 'Identité' : H.abs(t) === 180 ? 'C’est aussi l’homothétie de rapport −1' : ''),
  guide: [
    ['M lM f', 'Déplacez le triangle.'], ['N lN g', 'L’image : même taille, tournée'], ['t lt', 'L’angle $\\theta$ de la rotation'],
    ['r1 r2', '$\\Omega M\'=\\Omega M$'], ['lO pO', 'Le centre $\\Omega$'],
  ],
});
