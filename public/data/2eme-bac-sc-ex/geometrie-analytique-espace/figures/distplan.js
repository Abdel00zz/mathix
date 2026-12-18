export default {
  sliders: [
    { min: -2, max: 2, step: 0.5, value: 2, aria: "Position du point M dans le plan" },
  ],
  make: ({ B, abs, sub, mul, len, uni, lin, nb, eq, espace, O }) => (id, x) => {
    const E = espace(id, { az: -58, el: 20, vue: 3.05, centre: [0, 0, .85] }), A = () => [0, 0, 2.4], e = uni([1, .25, 0]), M = () => mul(x(), e);
    E.plan(O, () => [2.4, 0, 0], () => [0, 1.55, 0], { nom: 'P' }); E.seg(A, O, { w: 2.6, c: B }); E.seg(A, M, { w: 1.8, si: () => x() !== 0 }); E.seg(O, M, { w: 1.1, si: () => x() !== 0 }); E.droit(O, () => [0, 0, 1], () => mul(x() < 0 ? -1 : 1, e));
    E.pt(A); E.pt(O, { c: B }); E.pt(M, { si: () => x() !== 0 }); E.nom(A, 'A', { sens: () => [0, 0, 1] }); E.nom(O, 'H', { c: B, sens: () => [0, -.4, -1] }); E.nom(M, 'M', { si: () => x() !== 0, sens: () => lin([x(), e], [-1.1, [0, 0, 1]]) }); E.nom(() => [0, 0, 1.2], 'd', { c: B, e: 13, sens: () => mul(x() < 0 ? 1 : -1, e) }); E.nom(() => [-1.95, 1.2, 0], '(P)', { c: B, e: 1 });
    return { E, dire: () => `HM=${nb(abs(x()))}`, lu: () => { const l = len(sub(M(), A())); return [['AH=2{,}4', 'la distance $d$'], [`AM${eq(l)}${nb(l)}`, x() === 0 ? '$M$ est en $H$ : minimum' : 'plus long que $AH$']]; } };
  },
};
