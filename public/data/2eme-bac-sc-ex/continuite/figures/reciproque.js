/* f(x) = x²/2 sur [0 ; +∞[ ; réciproque √(2x) ; repère orthonormé */
export default {
  sliders: [
    { min: 0, max: 3, step: 0.1, value: 2.7, aria: "Abscisse a du point M" },
  ],
  make: ({ B, Rg, sqrt, abs, round, nb, eq, plan, val, GR }) => (id, a, box) => {
    const f = x => x * x / 2, g = x => sqrt(2 * x), E = plan(id, [-.75, 5.35, -.75, 5.35]), b = () => f(a()), loin = () => abs(a() - b()) > .34;
    E.seg([-.5, -.5], [4.95, 4.95], { c: GR, w: 1.2 }); E.courbe(f, 0, 3.17, { w: 2.3 }); E.courbe(x => x, 0, 0); E.b.create('curve', [Array.from({ length: 121 }, (_, i) => f(3.17 * i / 120)), Array.from({ length: 121 }, (_, i) => 3.17 * i / 120)], { strokeColor: B, strokeWidth: 2.3, lineCap: 'round', highlight: false, fixed: true, layer: 6, tabindex: null });
    for (const [x, y] of [[a, b], [b, a]]) { E.seg([x, 0], [x, y], { d: 1, c: GR, w: .9 }); E.seg([0, y], [x, y], { d: 1, c: GR, w: .9 }); }
    E.seg([a, b], [b, a], { c: Rg, w: 1.6, si: loin }); const m = () => (a() + b()) / 2, t = .13; /* angle droit sur le miroir */
    E.b.create('curve', [[], []], { strokeColor: Rg, strokeWidth: 1.3, highlight: false, fixed: true, layer: 7, tabindex: null }).updateDataArray = function () { const c = m(); if (abs(a() - b()) < .7) { this.dataX = [NaN]; this.dataY = [NaN]; return; } const u = t, p = [[c + u, c + u], [c + 2 * u, c], [c + u, c - u]]; this.dataX = p.map(q => q[0]); this.dataY = p.map(q => q[1]); };
    E.pt(a, b); E.pt(b, a, { c: B }); const ht = () => b() > a(); E.nom(() => a() + (ht() ? -.3 : .3), () => b() + (ht() ? .2 : -.2), 'M', { si: loin }); E.nom(() => b() + (ht() ? .32 : -.3), () => a() + (ht() ? -.22 : .22), 'M^{\\prime}', { c: B, si: loin }); E.nom(() => a() + .3, () => b() - .28, 'M=M^{\\prime}', { h: 'left', c: B, si: () => !loin() });
    E.borne(a, 'a', { si: () => a() > .3 }); E.nom(-.13, a, 'a', { h: 'right', c: B, si: () => a() > .3 }); E.borne(b, 'b', { c: B, si: () => loin() && b() > .3 }); E.nom(-.13, b, 'b', { h: 'right', si: () => loin() && b() > .3 });
    E.nom(3.3, 5.05, '\\mathcal C_f', { h: 'left' }); E.nom(4.78, 2.72, '\\mathcal C_{f^{-1}}', { c: B }); E.nom(4.4, 3.95, 'y=x', { c: GR, h: 'left' }); E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `a=${nb(a())}`], lu: () => [[`f(${nb(a())})${val(b())}`, '$M$ est sur $\\mathcal C_f$'], [`f^{-1}(${nb(b())})${eq(b())}${nb(a())}`, '$M^{\\prime}$ est sur $\\mathcal C_{f^{-1}}$']] };
  },
};
