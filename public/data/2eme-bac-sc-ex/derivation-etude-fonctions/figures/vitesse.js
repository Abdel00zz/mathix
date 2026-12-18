/* d(t) = 6t² − t³ : départ arrêté, 32 m en 4 s ; v(t) = 12t − 3t² */
export default {
  sliders: [
    { min: 0, max: 4, step: 0.1, value: 1.2, aria: "Temps en secondes" },
  ],
  make: ({ N, B, Rg, cos, sin, PI, vec, nb, plan, val, GR, droite }) => (id, t, box) => {
    const d = s => 6 * s * s - s ** 3, v = s => 12 * s - 3 * s * s, E = plan(id, [-.8, 4.9, -14.5, 37.5], { nx: 't', ny: 'd' }), sol = -9.6, px = m => m / 32 * 3.6 + .25, X = () => px(d(t()));
    E.courbe(d, 0, 4, { w: 2.3 }); const g = () => 1.05 / Math.hypot(1, v(t()) / 9); droite(E, t, () => d(t()), () => v(t()), g, g, { c: B, w: 2.2 }); E.seg([t, 0], [t, () => d(t())], { d: 1, c: GR }); E.seg([0, () => d(t())], [t, () => d(t())], { d: 1, c: GR }); E.pt(t, () => d(t()), { c: B });
    E.nom(t, -.9, 't_0', { c: B, v: 'top', si: () => t() > .3 }); E.nom(-.08, () => d(t()), 'd(t_0)', { h: 'right', c: B, si: () => d(t()) > 3 }); E.nom(4.1, 31.4, '\\mathcal C_d', { h: 'left' });
    /* la route et la voiture */
    E.seg([.02, sol], [4.6, sol], { w: 2, c: '#4A4D57' }); for (const m of [0, 8, 16, 24, 32]) { E.seg([px(m), sol], [px(m), sol - .9], { w: 1.2, c: '#4A4D57' }); E.nom(px(m), sol - 1.3, String(m), { v: 'top', c: GR }); } E.nom(4.62, sol - 1.3, '\\text{m}', { v: 'top', c: GR });
    const forme = (P, o) => E.b.create('curve', [[], []], { strokeWidth: 0, strokeOpacity: 0, fillOpacity: 1, highlight: false, fixed: true, layer: 7, tabindex: null, ...o }).updateDataArray = function () { const L = P(); L.push(L[0]); this.dataX = L.map(p => p[0]); this.dataY = L.map(p => p[1]); };
    forme(() => [[-.24, 1], [-.24, 2.5], [-.17, 2.75], [-.1, 4.1], [.08, 4.1], [.15, 2.8], [.24, 2.4], [.24, 1]].map(([a, b]) => [X() + a, sol + b]), { fillColor: B });
    for (const q of [-.14, .14]) forme(() => Array.from({ length: 20 }, (_, i) => [X() + q + .058 * cos(i * PI / 10), sol + .62 + .058 * 9.42 * sin(i * PI / 10)]), { fillColor: N, layer: 8 });
    E.fleche([() => X() + .26, sol + 1.9], [() => X() + .26 + v(t()) * .062, sol + 1.9], { c: Rg, w: 2, si: () => v(t()) > 1 }); E.nom(() => X() + .26 + v(t()) * .031, sol + 4.1, '\\vec v', { c: Rg, si: () => v(t()) > 4 });
    E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `t_0=${nb(t())}\\ \\text{s}`], lu: () => { const a = 12 - 6 * t(); return [[`d(t_0)${val(d(t()))}\\ \\text{m}`, 'distance parcourue'], [`d^{\\prime}(t_0)${val(v(t()))}\\ \\text{m/s}`, v(t()) < 1e-9 ? 'vitesse nulle' : a > 1e-9 ? 'vitesse : elle augmente' : a < -1e-9 ? 'vitesse : elle diminue' : 'vitesse maximale']]; } };
  },
};
