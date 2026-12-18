/* f(x) = x − 1 + 4/(eˣ + 2) : asymptotes y = x + 1 en −∞ et y = x − 1 en +∞ ; centre de symétrie I(ln 2 ; ln 2) */
export default {
  sliders: [
    { min: 0, max: 3.6, step: 0.05, value: 2.2, aria: "Distance t entre M et le centre I" },
  ],
  make: ({ B, Rg, abs, nb, plan, val, GR }) => (id, t, box) => {
    const L = Math.log(2), f = x => x - 1 + 4 / (Math.exp(x) + 2), E = plan(id, [-4.3, 5.3, -4.6, 5]), x = () => L + t(), y = () => L - t(), loin = () => t() > .3;
    E.seg([-4.2, -3.2], [3.8, 4.8], { c: B, w: 1.5, d: 1 }); E.seg([-3.4, -4.4], [5.2, 4.2], { c: B, w: 1.5, d: 1 });
    E.courbe(f, -4.25, 5.25, { w: 2.4 });
    E.seg([y, () => f(y())], [x, () => f(x())], { c: Rg, w: 1.6, si: loin });
    for (const s of [x, y]) E.seg([s, 0], [s, () => f(s())], { d: 1, c: GR, w: .9, si: loin });
    E.pt(L, L, { c: Rg }); E.pt(x, () => f(x()), { c: B }); E.pt(y, () => f(y()), { c: B });
    E.nom(L + .1, L + .42, 'I', { c: Rg, h: 'right' });
    E.nom(() => x() + .16, () => f(x()) - .36, 'M', { c: B, h: 'left', si: loin }); E.nom(() => y() - .16, () => f(y()) + .38, 'M^{\\prime}', { c: B, h: 'right', si: loin });
    E.nom(-2.1, 0.25, 'y=x+1', { c: B, h: 'right' }); E.nom(3.55, 1.15, 'y=x-1', { c: B, h: 'left' }); E.nom(4.2, 4.65, '\\mathcal C_f', { h: 'right' });
    return { E, dire: [() => `t=${nb(t())}`], lu: () => [[`f(x)+f(2\\ln2-x)${val(f(x()) + f(y()))}`, '$=2\\ln2$ : $I$ est le milieu de $[MM^{\\prime}]$'], [`f(x)-(x-1)${val(4 / (Math.exp(x()) + 2))}`, 'tend vers $0$ quand $x$ tend vers $+\\infty$']] };
  },
};
