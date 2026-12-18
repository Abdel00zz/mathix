export default {
  sliders: [
    { min: 1, max: 6, step: 1, value: 4, aria: "Événement" },
  ],
  make: ({ N, B, PI, acos, round, uni, cadre, aire, rect, arcs, boule }) => (id, k) => {
    const E = cadre(id), e = () => round(k()), CA = [3.9, 4.75], CB = [6.1, 4.75], r = 2.45, t = acos(1.1 / r), U = rect(.45, .75, 9.55, 9.25);
    const A = arcs(...CA, r), Bc = arcs(...CB, r), inter = [...arcs(...CB, r, PI - t, PI + t), ...arcs(...CA, r, -t, t)], uni = [...arcs(...CA, r, t, 2 * PI - t), ...arcs(...CB, r, t - PI, PI - t)];
    aire(E, () => [A, Bc, inter, uni, [...U, null, ...A], [...U, null, ...uni]][e() - 1], { a: .17 });
    E.b.create('curve', [U.map(p => p[0]), U.map(p => p[1])], { strokeColor: N, strokeWidth: 1.4, highlight: false, fixed: true, layer: 5, tabindex: null }); for (const c of [A, Bc]) E.b.create('curve', [c.map(p => p[0]), c.map(p => p[1])], { strokeColor: N, strokeWidth: 1.7, highlight: false, fixed: true, layer: 5, tabindex: null });
    const dans = (p, c) => Math.hypot(p[0] - c[0], p[1] - c[1]) < r, P = [[2.35, 5.6], [2.4, 3.8], [3.05, 4.7], [5, 5.5], [5, 4], [7.4, 5.5], [7.3, 3.9], [1.2, 8], [8.6, 8.1], [1.15, 1.6], [8.9, 1.7], [5, 1.5]];
    const oui = p => { const a = dans(p, CA), b = dans(p, CB); return [a, b, a && b, a || b, !a, !(a || b)][e() - 1]; };
    for (const p of P) { boule(E, p[0], p[1], { si: () => oui(p) }); boule(E, p[0], p[1], { c: '#A3A8B8', si: () => !oui(p) }); }
    E.nom(2.35, 7.35, 'A'); E.nom(7.65, 7.35, 'B'); E.nom(9.1, 8.75, '\\Omega', {});
    const S = ['A', 'B', 'A\\cap B', 'A\\cup B', '\\overline A', '\\overline{A\\cup B}'], M = ['$A$ est réalisé', '$B$ est réalisé', '$A$ et $B$', '$A$ ou $B$, ou les deux', '$A$ n’est pas réalisé', 'ni $A$, ni $B$'];
    return { E, dire: [() => S[e() - 1]], lu: () => `$${S[e() - 1]}$ : ${M[e() - 1]}, soit ${P.filter(oui).length} issues sur $12$.` };
  },
};
