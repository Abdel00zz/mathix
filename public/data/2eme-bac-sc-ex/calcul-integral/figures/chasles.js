/* F(x) = 0,02x⁴ − 0,32x³ + 1,65x² − x ; aire totale de 1 à 7 : 11,76 */
export default {
  sliders: [
    { min: 1, max: 7, step: 0.5, value: 4, aria: "Position de la coupure c" },
  ],
  make: ({ B, plan, val }) => (id, c, box) => {
    const f = x => .08 * x ** 3 - .96 * x * x + 3.3 * x - 1, F = x => .02 * x ** 4 - .32 * x ** 3 + 1.65 * x * x - x, z = () => 0, a = 1, b = 7, E = plan(id, [-.9, 8.3, -.55, 3.35]);
    E.surface(f, z, a, c, { a: .1 }); E.surface(f, z, c, b, { a: .26 }); E.courbe(f, .72, 7.3); for (const t of [a, b]) E.seg([t, 0], [t, f(t)], { w: 1.4 });
    E.seg([c, 0], [c, () => f(c())], { w: 2, c: B }); E.pt(c, () => f(c()), { c: B });
    E.nom(() => (a + c()) / 2, .85, '\\mathcal A_1', { si: () => c() > 1.8 }); E.nom(() => (b + c()) / 2, .85, '\\mathcal A_2', { c: B, si: () => c() < 6.2 });
    E.borne(a, 'a'); E.borne(b, 'b'); E.borne(c, 'c', { c: B, si: () => c() > a && c() < b }); E.nom(7.45, f(7.3) + .05, '\\mathcal C_f', { h: 'left' }); E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => c() === a ? 'c=a' : c() === b ? 'c=b' : 'c'], lu: () => { const p = F(c()) - F(a), q = F(b) - F(c()); return [['\\mathcal A_1' + val(p), 'de $a$ à $c$'], ['\\mathcal A_2' + val(q), 'de $c$ à $b$'], ['\\mathcal A_1+\\mathcal A_2=11{,}76', 'de $a$ à $b$']]; } };
  },
};
