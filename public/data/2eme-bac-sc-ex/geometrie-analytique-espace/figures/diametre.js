export default {
  sliders: [
    { min: 0, max: 345, step: 15, value: 60, aria: "Position du point M sur la sphère" },
  ],
  make: ({ B, Rg, D, cos, sin, sqrt, sub, mul, dot, vec, len, uni, lin, nb, espace, O }) => (id, x) => {
    const E = espace(id, { az: -60, el: 18, vue: 2.75 }), R = 2, a = uni([.95, .15, .28]), b1 = uni(vec([0, 0, 1], a)), b2 = vec(a, b1), A = () => mul(-R, a), Z = () => mul(R, a), M = () => lin([.5, a], [sqrt(3.75) * cos(x() * D), b1], [sqrt(3.75) * sin(x() * D), b2]);
    E.sphere(O, R, { equateur: 1 }); E.cercle(() => mul(.5, a), () => mul(sqrt(3.75), b1), () => mul(sqrt(3.75), b2), { w: 1, c: '#A9AFCB', layer: 4 }); E.face(() => [A(), Z(), M()], { a: .12 }); const so = { sauf: ['S'] };
    E.seg(A, Z, { w: 1.6, ...so }); E.seg(M, A, { w: 2.3, c: B, ...so }); E.seg(M, Z, { w: 2.3, c: B, ...so }); E.droit(M, () => sub(A(), M()), () => sub(Z(), M()), { c: Rg, w: 1.5, ...so }); E.pt(O); E.pt(A); E.pt(Z); E.pt(M, { c: B });
    E.nom(A, 'A', { e: 25 }); E.nom(Z, 'B', { e: 25 }); E.nom(M, 'M', { c: B }); E.nom(O, '\\Omega', { sens: () => [0, 0, -1] });
    return { E, M, A, Z, dire: () => '\\text{Position de }M', lu: () => { const p = len(sub(M(), A())), q = len(sub(M(), Z())); return [[`\\overrightarrow{MA}\\cdot\\overrightarrow{MB}=${nb(dot(sub(A(), M()), sub(Z(), M())))}`, 'toujours nul'], [`\\Omega M=${nb(len(M()))}`, 'le rayon']]; } };
  },
};
