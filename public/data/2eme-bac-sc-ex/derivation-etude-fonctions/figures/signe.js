/* f(x) = 0,2(x³ − 10,5x² + 30x) − 0,9 ; f′(x) = 0,6(x − 2)(x − 5) */
export default {
  sliders: [
    { min: 1, max: 6.2, step: 0.1, value: 1.5, aria: "Abscisse x" },
  ],
  make: ({ B, abs, nb, plan, val, GR, droite }) => (id, x, box) => {
    const f = t => .2 * (t ** 3 - 10.5 * t * t + 30 * t) - .9, df = t => .6 * (t - 2) * (t - 5), E = plan(id, [-.8, 7.1, -1.75, 5.2]), Y = -1.12, q = () => 1.35 / Math.hypot(1, df(x())), nul = () => abs(df(x())) < 1e-9;
    E.courbe(f, .82, 6.4, { w: 2.3 }); droite(E, x, () => f(x()), () => df(x()), () => 0, () => 0, {}); E.seg([() => x() - q(), () => f(x()) - q() * df(x())], [() => x() + q(), () => f(x()) + q() * df(x())], { c: B, w: 2.6, layer: 7 }); E.pt(x, () => f(x()), { c: B }); E.seg([x, Y], [x, () => f(x())], { d: 1, c: B });
    for (const t of [2, 5]) E.seg([t, Y], [t, f(t)], { d: 1, c: GR }); for (const [p, r, s, c] of [[.82, 2, '+', B], [2, 5, '-', '#4A4D57'], [5, 6.4, '+', B]]) { E.seg([p, Y], [r, Y], { w: 5, c: c === B ? '#8B99EC' : '#A3A7B3', layer: 4 }); E.nom((p + r) / 2, Y - .14, s, { c, v: 'top' }); }
    E.pt(2, Y); E.pt(5, Y); E.nom(.62, Y, 'f^{\\prime}', { h: 'right' }); E.nom(2, f(2) + .42, '\\text{maximum}', { c: GR, si: () => abs(x() - 2) > .95 }); E.nom(5, f(5) - .34, '\\text{minimum}', { c: GR, si: () => abs(x() - 5) > .45 }); E.nom(6.5, f(6.4) + .1, '\\mathcal C_f', { h: 'left' }); E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `x=${nb(x())}`], lu: () => [[`f^{\\prime}(${nb(x())})${val(df(x()))}`, nul() ? 'tangente horizontale : extremum local' : df(x()) > 0 ? 'pente positive : $f$ croît' : 'pente négative : $f$ décroît']] };
  },
};
