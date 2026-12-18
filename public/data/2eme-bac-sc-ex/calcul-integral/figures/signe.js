/* f(x) = 0,6(x − 2)(x − 6) : positive, négative, puis positive */
export default {
  sliders: [
    { min: 1, max: 7, step: 0.25, value: 5, aria: "Borne b" },
  ],
  make: ({ N, B, min, max, nb, plan, val, aire }) => (id, b, box) => {
    const f = x => .6 * (x - 2) * (x - 6), F = x => .2 * x ** 3 - 2.4 * x * x + 7.2 * x, z = () => 0, a = 1, E = plan(id, [-.9, 8.3, -3.5, 4]);
    E.surface(f, z, a, () => min(2, b()), { a: .2 }); E.surface(f, z, 2, () => min(6, max(2, b())), { c: N, a: .13 }); E.surface(f, z, 6, () => max(6, b()), { a: .2 }); E.courbe(f, .86, 7.12);
    E.seg([a, 0], [a, f(a)], { w: 1.4 }); E.seg([b, 0], [b, () => f(b())], { w: 2, c: B }); E.pt(b, () => f(b()), { c: B });
    E.nom(() => a + (min(b(), 2) - a) * .36, .62, '+', { c: B, si: () => b() > 1.6 }); E.nom(() => b() < 4 ? (2 + b()) / 2 + .12 : min(4, (2 + b()) / 2 + .3), () => b() < 4 ? -.45 - .25 * (b() - 2) : -1, '-', { si: () => b() >= 3 }); E.nom(() => b() - .24, .55, '+', { c: B, si: () => b() > 6.7 });
    E.borne(a, 'a'); E.nom(b, () => b() > 2 && b() < 6 ? .16 : -.16, 'b', { c: B, v: 'bottom', si: () => b() > 2 && b() < 6 }); E.borne(() => b() + (b() >= 6 && b() < 6.6 ? .24 : b() > 1.5 && b() <= 2 ? -.12 : 0), 'b', { c: B, si: () => b() >= 6 || (b() <= 2 && b() > 1.2) }); E.nom(7.25, 3.05, '\\mathcal C_f', { h: 'left' }); E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `b=${nb(b())}`], lu: () => { const t = b(), i = F(t) - F(1), A = t <= 2 ? i : t <= 6 ? 2 * F(2) - F(1) - F(t) : 2 * F(2) - F(1) - 2 * F(6) + F(t); return [['\\int_a^b f(x)\\,\\mathrm dx' + val(i), t <= 2 ? 'positive ou nulle' : i < -1e-9 ? 'négative' : 'positive'], ['\\mathcal A' + val(A), 'l’aire, en u.a.']]; } };
  },
};
