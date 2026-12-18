export default {
  sliders: [
    { min: -1.5, max: 1.5, step: 0.5, value: 1, aria: "Hauteur du point M" },
  ],
  make: ({ B, abs, add, sub, mul, dot, vec, uni, lin, nb, eq, espace, O, plan }) => (id, x) => {
    const n = uni([-.35, -.2, 1]), e1 = uni(vec([0, 1, 0], n)), e2 = vec(n, e1), E = espace(id, { az: -60, el: 22, vue: 3.1, centre: [0, 0, .3] }), A = () => lin([-1.1, e1], [-.35, e2]), K = () => add(A(), lin([2.1, e1], [.7, e2])), M = () => add(K(), mul(x(), n));
    E.plan(O, () => mul(2.3, e1), () => mul(1.6, e2), { nom: 'P' }); E.vect(A, () => add(A(), mul(1.5, n))); E.droit(A, () => n, () => sub(K(), A()), { si: () => abs(x()) < 1e-9 }); E.droit(A, () => n, () => mul(-1, e2), { si: () => abs(x()) > 1e-9 }); E.vect(A, M, { c: B }); E.seg(K, M, { w: 1.1, si: () => x() !== 0 }); E.pt(K, { c: '#8D92A6' }); E.nom(() => lin([.5, K()], [.5, M()]), 'h', { e: 11, sens: () => e1, si: () => abs(x()) > .4 }); E.pt(A); E.pt(M, { c: B });
    E.nom(A, 'A', { sens: () => lin([.35, e1], [-1, n]) }); E.nom(() => add(A(), mul(1.5, n)), '\\vec n', { sens: () => n }); E.nom(M, 'M', { c: B, sens: () => lin([1, e1], [.4, n]) }); E.nom(() => lin([-1.85, e1], [1.2, e2]), '(P)', { c: B, e: 1 });
    return { E, dire: () => `h=${nb(x())}`, lu: () => { const s = 1.5 * dot(sub(M(), A()), n); return [[`\\overrightarrow{AM}\\cdot\\vec n${eq(s)}${nb(s)}`, abs(s) < 1e-9 ? '$M$ est dans le plan' : '$M$ n’est pas dans le plan']]; } };
  },
};
