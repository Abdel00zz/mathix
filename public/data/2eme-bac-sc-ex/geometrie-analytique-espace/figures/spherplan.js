export default {
  sliders: [
    { min: 0, max: 2.75, step: 0.25, value: 1.25, aria: "Distance d du centre au plan" },
  ],
  make: ({ B, sqrt, max, nb, eq, espace, O, plan }) => (id, x) => {
    const E = espace(id, { az: -60, el: 17, vue: 3.95, centre: [0, 0, -.6] }), R = 2, H = () => [0, 0, -x()], r = () => sqrt(max(0, R * R - x() * x())), M = () => [r(), 0, -x()], co = () => x() < R, so = { sauf: ['S'] };
    E.sphere(O, R); E.plan(H, () => [2.6, 0, 0], () => [0, 2.15, 0], { nom: 'P' }); E.cercle(H, () => [r(), 0, 0], () => [0, r(), 0], { w: 2.5, c: B, si: co, layer: 7 });
    E.seg(O, H, { w: 2, si: () => x() > 0 }); E.seg(H, M, { w: 2, c: B, si: () => co() }); E.seg(O, M, { w: 1.6, si: () => co() && x() > 0 }); E.droit(H, () => [0, 0, 1], () => [1, 0, 0], { si: () => x() > .3, t: .06 });
    E.pt(O); E.pt(H, { c: B, si: () => x() > 0 }); E.pt(M, { c: B, si: co }); E.nom(O, '\\Omega', { sens: () => [0, 0, 1] }); E.nom(H, 'H', { c: B, si: () => x() > .3, sens: () => [-1, 0, -.6] }); E.nom(M, 'M', { c: B, si: co, sens: () => [1, 0, -.5] }); E.nom(() => [0, 0, -x() / 2], 'd', { e: 12, si: () => x() > .6, sens: () => [-1, 0, 0] }); E.nom(() => [r() / 2, 0, -x()], 'r', { c: B, e: 12, si: () => co() && r() > .5, sens: () => [0, 0, -1] }); E.nom(() => [-2.15, 1.75, -x()], '(P)', { c: B, e: 1 });
    return { E, dire: () => `d=${nb(x())}`, lu: () => x() > R ? [['d>R', 'intersection vide']] : x() === R ? [['d=R', 'un seul point, $H$ : plan tangent']] : [['d\\lt R', 'un cercle de centre $H$'], [`r=\\sqrt{4-${nb(x() * x(), 4)}}${eq(r())}${nb(r())}`, 'son rayon']] };
  },
};
