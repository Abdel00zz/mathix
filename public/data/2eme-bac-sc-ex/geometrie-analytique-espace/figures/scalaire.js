/* ‖u‖ = 3, ‖v‖ = 2 : u·v = 6 cos θ */
export default {
  sliders: [
    { min: 0, max: 180, step: 15, value: 60, aria: "Angle theta en degrés" },
  ],
  make: ({ B, Rg, D, cos, sin, abs, sub, vec, nb, eq, espace, O, pi }) => (id, x) => {
    const E = espace(id, { az: -68, el: 42, vue: 3.45, centre: [.45, .6, 0] }), t = () => x() * D, u = () => [3, 0, 0], v = () => [2 * cos(t()), 2 * sin(t()), 0], K = () => [2 * cos(t()), 0, 0];
    E.plan(() => [.45, .7, 0], () => [2.8, 0, 0], () => [0, 1.6, 0], { nom: 'P', c: '#8D92A6', a: .05 });
    E.seg(O, K, { w: 1, si: () => cos(t()) < -1e-9 }); E.vect(O, u, { c: B }); E.vect(O, v); E.seg(v, K, { w: 1.2, pas: 12, si: () => x() % 180 !== 0 }); E.droit(K, () => sub(v(), K()), () => [cos(t()) > .2 ? -1 : 1, 0, 0], { si: () => x() % 180 !== 0 && abs(cos(t())) > .2, t: .05 });
    E.arc(O, u, v, .42, { si: () => x() > 0 }); E.nom(() => [.7 * cos(t() / 2), .7 * sin(t() / 2), 0], '\\theta', { c: Rg, e: 1, si: () => x() > 0 }); E.pt(O);
    E.nom(u, '\\vec u', { c: B }); E.nom(v, '\\vec v', { de: O }); E.nom(O, 'O', { sens: () => [-.5, -1, 0] });
    return { E, dire: () => `\\theta=${pi(x())}`, lu: () => { const s = 6 * cos(t()); return [[`\\vec u\\cdot\\vec v=3\\times2\\times\\cos\\theta${eq(s)}${nb(s)}`, abs(s) < 1e-9 ? 'nul : angle droit' : s > 0 ? 'positif : angle aigu ou nul' : 'négatif : angle obtus ou plat']]; } };
  },
};
