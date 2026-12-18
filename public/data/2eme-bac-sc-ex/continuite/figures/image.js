/* f(x) = 0,2(x³ − 10,5x² + 30x) − 1,6 : f(1)=2,5 ; max 3,6 en 2 ; min 0,9 en 5 ; f(6)=2 */
export default {
  sliders: [
    { min: 1.5, max: 6, step: 0.25, value: 3.5, aria: "Borne b" },
  ],
  make: ({ B, min, nb, eq, plan, GR }) => (id, b, box) => {
    const f = x => .2 * (x ** 3 - 10.5 * x * x + 30 * x) - 1.6, a = 1, E = plan(id, [-1.1, 7.2, -.65, 4.45]), M = () => b() < 2 ? f(b()) : 3.6, m = () => b() < 5 ? min(2.5, f(b())) : .9, xM = () => min(b(), 2), xm = () => b() >= 5 ? 5 : f(b()) < 2.5 ? b() : a;
    E.surface(() => M(), () => m(), a, b, { a: .07 }); E.courbe(f, .72, 6.5, { c: '#A9AFC0', w: 1.6, layer: 5 }); E.courbe(f, a, b, { c: B, w: 2.8 });
    E.seg([a, 0], [b, 0], { c: B, w: 5, layer: 7 }); E.seg([0, m], [0, M], { c: B, w: 5, layer: 7 });
    E.seg([0, M], [xM, M], { d: 1, c: GR }); E.seg([0, m], [xm, m], { d: 1, c: GR }); for (const t of [() => a, b]) E.seg([t, 0], [t, () => f(t())], { d: 1, c: GR }); E.pt(xM, M); E.pt(xm, m);
    E.borne(a, 'a', { c: B }); E.borne(b, 'b', { c: B }); E.nom(-.18, M, 'M', { h: 'right' }); E.nom(-.18, m, 'm', { h: 'right' }); E.nom(6.62, f(6.5), '\\mathcal C_f', { h: 'left' }); E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `b=${nb(b())}`], lu: () => [[`[a\\,;b]=[1\\,;${nb(b())}]`, 'intervalle de départ'], [`[m\\,;M]${eq(m()) === '=' && eq(M()) === '=' ? '=' : '\\approx'}[${nb(m())}\\,;${nb(M())}]`, 'image de $[a\\,;b]$']] };
  },
};
