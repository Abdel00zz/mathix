/* carré unité : P(A)=0,4 ; P_A(B)=0,6 ; q = P_Ā(B) */
export default {
  sliders: [
    { min: 0.1, max: 1, step: 0.1, value: 0.2, aria: "Probabilité de B sachant A contraire" },
  ],
  make: ({ N, B, abs, nb, GR, cadre, aire, rect }) => (id, q) => {
    const E = cadre(id), x0 = 1.55, y0 = 1.35, L = 7.6, X = t => x0 + L * t, Y = t => y0 + L * t, ok = () => abs(q() - .6) < 1e-9, pb = () => .24 + .6 * q();
    aire(E, () => rect(X(0), Y(0), X(.4), Y(.6)), { a: .42 }); aire(E, () => rect(X(.4), Y(0), X(1), Y(q())), { a: .2 }); E.b.create('curve', [rect(X(0), Y(0), X(1), Y(1)).map(p => p[0]), rect(X(0), Y(0), X(1), Y(1)).map(p => p[1])], { strokeColor: N, strokeWidth: 1.6, highlight: false, fixed: true, layer: 5, tabindex: null });
    E.seg([X(.4), Y(0)], [X(.4), Y(1)], { w: 1.4 }); E.seg([X(0), Y(.6)], [X(.4), Y(.6)], { c: B, w: 2.4 }); E.seg([X(.4), () => Y(q())], [X(1), () => Y(q())], { c: B, w: 2.4 }); E.seg([X(.4), Y(.6)], [X(1), Y(.6)], { c: GR, d: 1, si: () => !ok() });
    E.nom(X(.2), Y(1) + .5, 'A'); E.nom(X(.7), Y(1) + .5, '\\overline A'); E.nom(X(.2), Y(0) - .5, 'P(A)=0{,}4', { c: GR }); E.nom(X(.7), Y(0) - .5, 'P(\\overline A)=0{,}6', { c: GR }); E.nom(X(0) - .22, Y(.6), '0{,}6', { c: B, h: 'right' }); E.nom(X(.2), Y(.3), 'A\\cap B', { c: N }); E.nom(X(.7), () => Y(q() / 2), '\\overline A\\cap B', { si: () => q() > .15 });
    return { E, dire: [() => `P_{\\overline A}(B)=${nb(q())}`], lu: () => ok() ? '$P_A(B)=P(B)=0{,}6$ : $A$ et $B$ sont indépendants.' : `$P_A(B)=0{,}6$ mais $P(B)=${nb(pb())}$ : $A$ et $B$ ne sont pas indépendants.` };
  },
};
