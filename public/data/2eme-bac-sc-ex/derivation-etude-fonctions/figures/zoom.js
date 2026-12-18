/* loupe centrée en (1 ; 1) sur y = x² : Y = X + rX²/2, tangente Y = X */
export default {
  sliders: [
    { min: 0, max: 6, step: 1, value: 0, aria: "Nombre de zooms" },
  ],
  make: ({ B, Rg, sqrt, abs, min, nb, plan, GR }) => (id, n) => {
    const r = () => 2 / 2 ** n(), E = plan(id, [-1.06, 1.06, -1.06, 1.06], { sansAxes: 1 }), f = X => X + r() * X * X / 2, bas = () => -1.05;
    /* quadrillage qui s'écarte avec le grossissement */
    for (let i = -8; i <= 8; i++) { const p = () => i * .132 * 2 ** n(), o = { w: .7, c: '#DDE1EC', layer: 1, si: () => abs(p()) < 1.06 }; E.seg([p, -1.06], [p, 1.06], o); E.seg([-1.06, p], [1.06, p], o); }
    E.courbe(X => f(X), -1.05, () => { const q = r(); return min(1.05, (-1 + sqrt(1 + 2 * q * 1.05)) / q); }, { w: 2.6 }); E.seg([-1.05, -1.05], [1.05, 1.05], { c: B, w: 2.2, layer: 7 });
    const ok = () => f(.5) < 1.04; E.seg([.5, .5], [.5, () => f(.5)], { c: Rg, w: 2.2, layer: 8 }); E.pt(0, 0); E.seg([0, 0], [.5, 0], { d: 1, c: GR }); E.seg([.5, 0], [.5, .5], { d: 1, c: GR }); E.nom(.25, -.07, 'h', { v: 'top' }); E.nom(-.05, .1, 'M_0', { h: 'right' }); E.nom(.56, .4, '\\text{écart}', { h: 'left', c: Rg });
    E.nom(.97, .78, '(T)', { c: B, h: 'right' }); E.nom(() => .5, () => f(.5) + .12, '\\mathcal C_f', { h: 'right', si: ok });
    return { E, dire: [() => `\\text{Zoom}\\times${2 ** n()}`], lu: () => { const h = r() / 2; return [[`h=${nb(h, 6)}`, 'écart horizontal'], [`h^2${abs(h * h - +(h * h).toFixed(5)) < 1e-9 ? '=' : '\\approx '}${nb(h * h, 5)}`, 'écart avec la tangente']]; } };
  },
};
