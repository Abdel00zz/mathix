// Homothétie de centre Ω et de rapport λ : z' − ω = λ(z − ω).
const FR = [-2, 2.2, -2, 2.2], TRI = [[0, 0], [0.25, 0.4], [-0.2, 0.5]];
export default (H) => ({
  box: [-2.3, 2.5, -2.3, 2.5],
  axes: false,
  state: { M: [0.8, 0.2], k: 2 },
  handles: { M: { bounds: [-1.1, 1.1, -0.9, 1.1] } },
  sliders: { k: { min: -1.5, max: 2, step: 0.25, label: (k) => `\\lambda=${H.num(k)}`, aria: 'Rapport lambda', fix: (v) => (v === 0 ? 0.25 : v) } },
  ok: ({ M, k }) => H.len(M) > 0.35 && TRI.every((v) => H.inBox(H.mul(k, H.add(M, v)), FR) && H.inBox(H.mul(-1.5, H.add(M, v)), [-2.05, 2.25, -2.05, 2.25]) && H.inBox(H.mul(2, H.add(M, v)), FR)),
  scene(K) { K.pt('pO', [0, 0], { color: 'noir' }); },
  draw(K, { M, k }) {
    const T = TRI.map((v) => H.add(M, v)), G = T.map((v) => H.mul(k, v)), N = G[0], a = H.deg(M);
    ['r1', 'r2', 'r3'].forEach((r, i) => (k < 0 ? K.seg(r, G[i], T[i], { dash: true, fine: true }) : K.seg(r, [0, 0], k > 1 ? G[i] : T[i], { dash: true, fine: true })));
    K.poly('f', T, { fill: '#E4E8FB', color: 'bleu', w: 1 }); K.poly('g', G, { fill: '#EDEDED', color: 'noir', w: 1 });
    K.pt('M', M); K.pt('N', N, { color: 'noir' });
    K.lab('lM', M, 'M', k > 0 && k < 1 ? a - 15 : a - 90, { color: 'bleu', sep: 7 });
    K.lab('lN', N, "M'", k < 0 ? a + 90 : k >= 1 && k < 1.6 ? a : a - 90, { sep: 7 });
    K.lab('lO', [0, 0], '\\Omega', k < 0 ? a + 100 : a + 180, { sep: 6 });
  },
  read: ({ k }) => [k === 1 ? "z'=z" : k === -1 ? "z'-\\omega=-(z-\\omega)" : `z'-\\omega=${H.num(k)}\\,(z-\\omega)`],
  say: ({ k }) => (k === 1 ? 'Identité' : k === -1 ? 'C’est aussi la rotation d’angle π' : ''),
  guide: [
    ['M lM f', 'Déplacez le triangle.'], ['N lN g', 'L’image : agrandie, réduite ou retournée'],
    ['r1 r2 r3', 'Chaque point et son image sont alignés avec $\\Omega$.'], ['lO pO', 'Le centre $\\Omega$'],
  ],
});
