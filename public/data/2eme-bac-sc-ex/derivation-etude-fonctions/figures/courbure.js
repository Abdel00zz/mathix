/* f″ = 0,9(x − 3) : concave avant 3, convexe après */
export default {
  sliders: [
    { min: 0.5, max: 5.5, step: 0.25, value: 1.25, aria: "Abscisse x" },
  ],
  make: ({ B, Rg, abs, min, max, nb, plan, val, GR }) => (id, x, box) => {
    const f = t => .15 * (t - 3) ** 3 - .75 * (t - 3) + 2.3, df = t => .45 * (t - 3) ** 2 - .75, d2 = t => .9 * (t - 3), E = plan(id, [-.8, 6.7, -.75, 5.1]), P = () => max(.25, x() - 1.25), R = () => min(5.75, x() + 1.25), T = t => f(x()) + df(x()) * (t - x()), nul = () => abs(d2(x())) < 1e-9;
    E.surface(f, T, P, R, { a: .2 }); E.courbe(f, .25, 3, { w: 2.4 }); E.courbe(f, 3, 5.75, { w: 2.4, c: B }); E.seg([P, () => T(P())], [R, () => T(R())], { c: Rg, w: 2 }); E.pt(x, () => f(x())); E.seg([3, 0], [3, 2.3], { d: 1, c: GR }); E.pt(3, 2.3, { c: Rg }); E.borne(3, 'x_0');
    E.nom(1.45, .55, '\\text{concave}'); E.nom(4.6, .55, '\\text{convexe}', { c: B }); E.nom(3.14, 2.62, 'M_0', { h: 'left', c: Rg, si: () => abs(x() - 3) > .9 }); E.nom(5.88, f(5.75) + .1, '\\mathcal C_f', { h: 'left', c: B }); E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `x=${nb(x())}`], lu: () => [[`f^{\\prime\\prime}(${nb(x())})${val(d2(x()))}`, nul() ? 'point d’inflexion' : d2(x()) > 0 ? '$f^{\\prime\\prime}>0$ : convexe' : '$f^{\\prime\\prime}\\lt0$ : concave'], [nul() ? '\\text{traverse}' : d2(x()) > 0 ? '\\text{au-dessus}' : '\\text{en dessous}', '$\\mathcal C_f$ et sa tangente']] };
  },
};
