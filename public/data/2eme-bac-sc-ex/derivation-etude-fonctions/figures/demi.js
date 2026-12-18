/* à gauche, pente 0,8 ; à droite, trois raccords */
export default {
  sliders: [
    { min: 1, max: 3, step: 1, value: 2, aria: "Cas étudié" },
  ],
  make: ({ N, B, Rg, sqrt, round, max, plan, GR, droite }) => (id, c) => {
    const u = x => x - 3, g = x => 2.2 + .8 * u(x) + .13 * u(x) ** 2, H = [x => 2.2 + .8 * u(x) - .1 * u(x) ** 2, x => 2.2 - .9 * u(x) + .17 * u(x) ** 2, x => 2.2 + 1.25 * sqrt(max(0, u(x)))], k = () => round(c()) - 1, E = plan(id, [-.9, 6.6, -.75, 5.2]);
    E.courbe(g, .35, 3, { w: 2.3 }); E.b.create('curve', [[], []], { strokeColor: N, strokeWidth: 2.3, lineCap: 'round', highlight: false, fixed: true, layer: 6, tabindex: null }).updateDataArray = function () { const X = Array.from({ length: 121 }, (_, i) => 3 + 2.9 * (i / 120) ** 2); this.dataX = X; this.dataY = X.map(H[k()]); };
    E.fleche([3, 2.2], [3 - 1.55, 2.2 - 1.55 * .8], { c: B, w: 2.2 }); E.fleche([3, 2.2], [() => [4.55, 4.45, 3][k()], () => [2.2 + 1.55 * .8, 2.2 - 1.45 * .9, 4.15][k()]], { c: Rg, w: 2.2 });
    E.seg([3, 0], [3, 2.2], { d: 1, c: GR }); E.pt(3, 2.2); E.borne(3, 'x_0'); E.nom(() => 5.95, () => H[k()](5.9) + (k() === 2 ? .3 : k() === 1 ? .3 : -.35), '\\mathcal C_f'); E.nom(1.2, .72, 'f^{\\prime}_g', { c: B }); E.nom(() => [4.75, 4.62, 2.72][k()], () => [3.72, .72, 3.95][k()], 'f^{\\prime}_d', { c: Rg });
    return { E, dire: [() => `\\text{Cas }${k() + 1}`], lu: () => [['f^{\\prime}_g(x_0)=0{,}8', 'à gauche'], [['f^{\\prime}_d(x_0)=0{,}8', '\\,f^{\\prime}_d(x_0)=-0{,}9', '\\text{taux}\\to+\\infty'][k()], 'à droite'], [['0{,}8=0{,}8', '0{,}8\\neq-0{,}9', '+\\infty\\notin\\mathbb{R}'][k()], ['dérivable en $x_0$', 'point anguleux', 'verticale à droite'][k()]]] };
  },
};
