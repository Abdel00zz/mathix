/* f(x) = x²/2 : f′(a) = a ; pente inverse sur la réciproque */
export default {
  sliders: [
    { min: 0.5, max: 3, step: 0.25, value: 2.5, aria: "Abscisse a du point M" },
  ],
  make: ({ B, Rg, abs, round, nb, plan, val, GR, droite }) => (id, a, box) => {
    const f = x => x * x / 2, E = plan(id, [-.75, 5.35, -.75, 5.35]), b = () => f(a()), m = a, loin = () => abs(a() - b()) > .34, q = () => 1.15 / Math.hypot(1, m());
    E.seg([-.5, -.5], [4.95, 4.95], { c: '#B4B8C8', w: 1.1 }); E.courbe(f, 0, 3.17, { w: 2.1 }); E.b.create('curve', [Array.from({ length: 121 }, (_, i) => f(3.17 * i / 120)), Array.from({ length: 121 }, (_, i) => 3.17 * i / 120)], { strokeColor: B, strokeWidth: 2.1, lineCap: 'round', highlight: false, fixed: true, layer: 6, tabindex: null });
    droite(E, a, b, m, () => 0, () => 0, { w: 1 }); E.seg([() => a() - q(), () => b() - q() * m()], [() => a() + q(), () => b() + q() * m()], { w: 3, c: Rg, layer: 7 }); E.seg([() => b() - q() * m(), () => a() - q()], [() => b() + q() * m(), () => a() + q()], { w: 3, c: Rg, layer: 7 });
    for (const [x, y] of [[a, b], [b, a]]) { E.seg([x, 0], [x, y], { d: 1, c: GR, w: .9 }); E.seg([0, y], [x, y], { d: 1, c: GR, w: .9 }); }
    E.pt(a, b); E.pt(b, a, { c: B }); const ht = () => b() > a(); E.nom(() => a() + (ht() ? -.3 : .3), () => b() + (ht() ? .2 : -.24), 'M', { si: loin }); E.nom(() => b() + (ht() ? .34 : -.3), () => a() + (ht() ? -.26 : .24), 'M^{\\prime}', { c: B, si: loin });
    E.borne(a, 'a', { si: () => a() > .3 }); E.nom(-.13, a, 'a', { h: 'right', c: B, si: () => a() > .3 }); E.borne(b, 'b', { c: B, si: () => loin() && b() > .3 }); E.nom(-.13, b, 'b', { h: 'right', si: () => loin() && b() > .3 });
    E.nom(2.4, 4.95, '\\mathcal C_f', { h: 'right' }); E.nom(5.05, 2.62, '\\mathcal C_{f^{-1}}', { c: B }); E.nom(4.55, 4.02, 'y=x', { c: GR, h: 'left' }); E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `a=${nb(a())}`], lu: () => [[`f^{\\prime}(a)=${nb(a())}`, 'pente en $M$'], [`\\left(f^{-1}\\right)^{\\prime}(b)=1/${nb(a())}${val(1 / a())}`, 'pente en $M^{\\prime}$']] };
  },
};
