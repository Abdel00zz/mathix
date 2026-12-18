/* axe x = a : 0,05u⁴ − 0,5u² + 3 ; centre Ω(a ; b) : 2,4 + 0,9u − 0,1u³ ; u = x − 3 */
export default {
  sliders: [
    { min: 1, max: 2, step: 1, value: 1, aria: "Axe ou centre de symétrie" },
    { min: 0.25, max: 2.75, step: 0.25, value: 1.75, aria: "Distance au centre" },
  ],
  make: ({ N, B, Rg, round, nb, plan, val, GR }) => (id, c, box, d) => {
    const axe = () => round(c()) === 1, u = x => x - 3, f = x => axe() ? .05 * u(x) ** 4 - .5 * u(x) ** 2 + 3 : 2.4 + .9 * u(x) - .1 * u(x) ** 3, E = plan(id, [-.85, 7, -.75, 5.2]), x = () => 3 + d(), y = () => 3 - d();
    E.b.create('curve', [[], []], { strokeColor: N, strokeWidth: 2.3, lineCap: 'round', highlight: false, fixed: true, layer: 6, tabindex: null }).updateDataArray = function () { const X = Array.from({ length: 121 }, (_, i) => -.05 + 6.1 * i / 120); this.dataX = X; this.dataY = X.map(f); };
    E.seg([3, 0], [3, 4.9], { c: B, w: 1.8, si: axe }); E.seg([3, 0], [3, 2.4], { d: 1, c: GR, si: () => !axe() }); E.seg([0, 2.4], [3, 2.4], { d: 1, c: GR, si: () => !axe() }); E.seg([y, () => f(y())], [x, () => f(x())], { c: Rg, w: 1.7 });
    for (const t of [x, y]) E.seg([t, 0], [t, () => f(t())], { d: 1, c: GR }); E.pt(x, () => f(x()), { c: B }); E.pt(y, () => f(y()), { c: B }); E.pt(3, 2.4, { c: Rg, si: () => !axe() }); E.nom(3.1, 2.06, '\\Omega', { h: 'left', c: Rg, si: () => !axe() }); E.nom(-.13, 2.4, 'b', { h: 'right', si: () => !axe() });
    E.nom(() => x() + .12, () => f(x()) + .34, 'M', { c: B, h: 'left' }); E.nom(() => y() - .12, () => f(y()) + (axe() ? .34 : -.34), 'M^{\\prime}', { c: B, h: 'right' }); E.borne(3, 'a', { si: () => d() > .4 }); E.borne(x, 'x', { c: B, si: () => d() > .4 }); E.borne(y, '2a-x', { c: B, si: () => d() > .9 }); E.nom(6.2, () => f(6.05) + .1, '\\mathcal C_f', { h: 'left' });
    return { E, dire: [() => axe() ? '\\text{Axe}' : '\\text{Centre}', () => 'M'], lu: () => axe() ? [['f(2a-x)=f(x)', 'même hauteur'], [`f(x)${val(f(x()))}`, 'hauteur de $M$ et de $M^{\\prime}$']] : [['f(2a-x)+f(x)=2b', '$\\Omega$ est le milieu de $[MM^{\\prime}]$'], [`${nb(f(y()), 3)}+${nb(f(x()), 3)}=4{,}8`, 'avec $b=2{,}4$']] };
  },
};
