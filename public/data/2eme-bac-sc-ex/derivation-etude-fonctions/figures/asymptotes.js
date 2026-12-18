/* f(x) = 2 + 1/(x − 1) */
export default {
  sliders: [
    { min: 1.25, max: 6.5, step: 0.25, value: 2, aria: "Abscisse x du point M" },
  ],
  make: ({ B, Rg, nb, plan, val, GR }) => (id, x, box) => {
    const f = t => 2 + 1 / (t - 1), E = plan(id, [-3.4, 7.3, -2.6, 6.6]);
    E.seg([1, -2.5], [1, 6.4], { c: B, w: 1.7 }); E.seg([-3.2, 2], [7.1, 2], { c: B, w: 1.7 }); E.courbe(f, 1 + 1 / 4.4, 7, { w: 2.4 }); E.courbe(f, -3.2, 1 - 1 / 4.5, { w: 2.4 });
    E.seg([x, 2], [x, () => f(x())], { c: Rg, w: 2, layer: 7 }); E.seg([1, () => f(x())], [x, () => f(x())], { c: GR, d: 1 }); E.pt(x, () => f(x()), { c: B }); E.nom(() => x() + .16, () => f(x()) + .3, 'M', { h: 'left', c: B }); E.nom(1.16, -2.1, 'x=1', { h: 'left', c: B }); E.nom(-3.1, 2.34, 'y=2', { h: 'left', c: B }); E.nom(-1.6, 1.1, '\\mathcal C_f'); E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `x=${nb(x())}`], lu: () => [[`x-1=${nb(x() - 1)}`, 'écart avec $x=1$'], [`f(x)-2${val(1 / (x() - 1))}`, 'écart avec $y=2$']] };
  },
};
