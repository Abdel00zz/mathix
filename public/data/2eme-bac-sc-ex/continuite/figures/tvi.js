/* f(a)=0,6 ; max local 2,625 ; min local 1,825 ; f(b)=3,85 */
export default {
  sliders: [
    { min: 0.25, max: 4.2, step: 0.05, value: 3.2, aria: "Hauteur lambda de la droite" },
  ],
  make: ({ B, abs, nb, plan, GR }) => (id, l, box) => {
    const f = x => .6 * (x ** 3 / 3 - 3.5 * x * x + 11.25 * x) - 4.25, a = 1, b = 6, E = plan(id, [-1.25, 7.15, -.65, 4.85]), fa = .6, fb = 3.85, dedans = () => l() >= fa - 1e-9 && l() <= fb + 1e-9;
    const sol = () => { const S = [], n = 400, g = x => f(x) - l(), z = t => abs(t) < 1e-9; for (let i = 0; i < n; i++) { let p = a + (b - a) * i / n, q = a + (b - a) * (i + 1) / n; if (z(g(p))) { S.push(p); continue; } if (g(p) * g(q) < 0 && !z(g(q))) { for (let k = 0; k < 40; k++) { const m = (p + q) / 2; if (g(p) * g(m) <= 0) q = m; else p = m; } S.push((p + q) / 2); } } if (z(g(b))) S.push(b); return S; };
    for (const [t, y] of [[a, fa], [b, fb]]) { E.seg([t, 0], [t, y], { d: 1, c: GR }); E.seg([0, y], [t, y], { d: 1, c: GR }); E.pt(t, y); }
    E.seg([0, fa], [0, fb], { w: 4, c: '#A9B4F0', layer: 4 }); E.courbe(f, a, b, { w: 2.5 }); E.seg([-.1, l], [6.75, l], { c: B, w: 1.8 });
    for (const i of [0, 1, 2]) { const s = () => sol()[i], si = () => sol().length > i; E.pt(() => si() ? s() : 0, l, { c: B, si }); E.seg([() => si() ? s() : 0, 0], [() => si() ? s() : 0, l], { d: 1, c: B, si }); }
    E.borne(a, 'a'); E.borne(b, 'b'); E.nom(-.14, fa, 'f(a)', { h: 'right', si: () => abs(l() - fa) > .28 }); E.nom(-.14, fb, 'f(b)', { h: 'right', si: () => abs(l() - fb) > .28 }); E.nom(-.18, l, '\\lambda', { h: 'right', c: B }); E.nom(5.15, () => abs(l() - 3.2) < .4 ? 3.75 : 3.1, '\\mathcal C_f', { h: 'right', si: () => true }); E.suivre(box.querySelector('input'), 'y');
    return { E, dire: [() => `\\lambda=${nb(l())}`], lu: () => { const n = dedans() ? sol().length : 0; return [[`f(x)=${nb(l())}`, dedans() ? '$\\lambda$ est entre $f(a)$ et $f(b)$' : '$\\lambda$ est hors de $[f(a)\\,;f(b)]$'], [String(n), n > 1 ? 'solutions dans $[a\\,;b]$' : 'solution dans $[a\\,;b]$']]; } };
  },
};
