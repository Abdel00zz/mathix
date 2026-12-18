/* aire / base = hauteur, quelle que soit la longueur du vecteur directeur */
export default {
  sliders: [
    { min: 0.5, max: 2.5, step: 0.5, value: 1.5, aria: "Longueur du vecteur directeur" },
  ],
  make: ({ B, D, add, mul, vec, len, uni, lin, nb, espace, O, aire }) => (id, x) => {
    const E = espace(id, { az: -66, el: 30, vue: 3, centre: [.85, .5, .4] }), d = [1, 0, 0], h = uni([0, 1, .8]), U = () => mul(x(), d), M = () => lin([.7, d], [1.6, h]), K = () => mul(.7, d);
    E.seg(() => mul(-1.5, d), () => mul(3.35, d), { w: 1.3 }); E.face(() => [O(), U(), add(U(), M()), M()], { a: .15 }); E.seg(U, () => add(U(), M()), { w: 1, c: B }); E.seg(M, () => add(U(), M()), { w: 1, c: B });
    E.vect(O, U, { w: 2.8 }); E.vect(O, M, { w: 1.8 }); E.seg(M, K, { w: 2.6, c: B }); E.droit(K, () => h, () => d); E.pt(O); E.pt(M); E.pt(K, { c: B });
    E.nom(O, 'A', { sens: () => [-.5, 0, -1] }); E.nom(M, 'M', { sens: () => h }); E.nom(() => mul(.5, U()), '\\vec u', { sens: () => [0, 0, -1] }); E.nom(() => lin([.5, M()], [.5, K()]), 'd', { c: B, e: 12, sens: () => d }); E.nom(() => mul(3.05, d), '(D)', { sens: () => [0, 0, -1] });
    return { E, M, U, dire: () => `\\lVert\\vec u\\rVert=${nb(x())}`, lu: () => { const a = len(vec(M(), U())); return [[`${nb(a)}`, 'l’aire bleue'], [`${nb(x())}`, 'la base'], [`\\dfrac{${nb(a)}}{${nb(x())}}=${nb(a / x())}`, 'la distance $d$']]; } };
  },
};
