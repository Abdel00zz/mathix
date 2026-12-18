/* f − g = 2,64 − 0,24(x − 3,5)² : aire 10,7, quelle que soit la translation */
export default {
  sliders: [
    { min: -2, max: 2.5, step: 0.25, value: 0, aria: "Translation verticale des deux courbes" },
  ],
  make: ({ B, sin, abs, min, max, plan, GR }) => (id, k, box) => {
    const w = x => .3 * sin(1.15 * (x - 1)), f = x => 1.44 - .12 * (x - 3.5) ** 2 + w(x) + k(), g = x => -1.2 + .12 * (x - 3.5) ** 2 + w(x) + k(), a = 1, b = 6, E = plan(id, [-.9, 7.4, -4.3, 4.9]), t = 2.35;
    E.surface(f, g, a, b, { a: .17 }); E.courbe(f, a, b, { c: B }); E.courbe(g, a, b);
    for (const x of [a, b]) E.seg([x, () => min(0, g(x))], [x, () => max(0, f(x))], { w: 1, d: 1, c: GR }), E.seg([x, () => g(x)], [x, () => f(x)], { w: 1.4 });
    E.fleche([t, () => (f(t) + g(t)) / 2], [t, () => f(t)], { w: 1.4 }); E.fleche([t, () => (f(t) + g(t)) / 2], [t, () => g(t)], { w: 1.4 }); E.nom(t + .2, () => { const y = (f(t) + g(t)) / 2 + .1; return abs(y) < .35 ? (y < 0 ? -.42 : .42) : y; }, 'f(x)-g(x)', { h: 'left' });
    E.nom(a - .12, -.12, 'a', { h: 'right', v: 'top' }); E.nom(b + .14, -.12, 'b', { h: 'left', v: 'top' }); E.nom(3.6, () => f(3.6) + .42, '\\mathcal C_f', { c: B }); E.nom(4.1, () => g(4.1) - .45, '\\mathcal C_g'); E.suivre(box.querySelector('input'), 'y');
    const M = () => { let hf = 1e9, hg = -1e9; for (let x = a; x <= b; x += .02) { hf = min(hf, g(x)); hg = max(hg, f(x)); } return [hf, hg]; };
    return { E, dire: [() => '\\text{Hauteur}'], lu: () => { const [lo, hi] = M(); return [['\\int_a^b\\left(f(x)-g(x)\\right)\\mathrm dx=10{,}7', lo > 0 ? 'les deux courbes sont au-dessus de l’axe' : hi < 0 ? 'les deux courbes sont sous l’axe' : 'l’axe traverse la surface']]; } };
  },
};
