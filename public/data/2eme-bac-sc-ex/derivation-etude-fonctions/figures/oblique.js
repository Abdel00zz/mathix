/* f(x) = x/2 + 1 + 1,5/x ; (D) : y = x/2 + 1 */
export default {
  sliders: [
    { min: 0.5, max: 8, step: 0.25, value: 1, aria: "Abscisse x du point M" },
  ],
  make: ({ B, Rg, D, nb, plan, val, GR }) => (id, x, box) => {
    const f = t => t / 2 + 1 + 1.5 / t, D0 = t => t / 2 + 1, E = plan(id, [-.95, 9.4, -.8, 6.9]);
    E.surface(f, D0, x, 8.9, { a: .12 }); E.seg([-.8, .6], [9, 5.5], { c: B, w: 1.9 }); E.courbe(f, .31, 8.9, { w: 2.4 }); E.seg([x, () => D0(x())], [x, () => f(x())], { c: Rg, w: 2.6, layer: 7 }); E.seg([x, 0], [x, () => D0(x())], { d: 1, c: GR }); E.pt(x, () => f(x()), { c: B });
    E.borne(x, 'x', { c: B, si: () => x() < 8.2 }); E.nom(() => x() + .12, () => f(x()) + .42, 'M', { h: 'left', c: B }); E.nom(7.2, 4.12, '(D)', { c: B, h: 'left' }); E.nom(.62, 5.9, '\\mathcal C_f', { h: 'left' }); E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `x=${nb(x())}`], lu: () => [[`f(x)/x${val(f(x()) / x())}`, 'tend vers $a=0{,}5$'], [`f(x)-(ax+b)${val(1.5 / x())}`, 'tend vers $0$']] };
  },
};
