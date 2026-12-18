/* f(x) = 3 − 0,3(x − 4)² sur [1 ; 6] : aire 11,5 et moyenne 2,3 */
export default {
  sliders: [
    { min: 0, max: 3, step: 0.1, value: 1.2, aria: "Hauteur m du rectangle" },
  ],
  make: ({ N, B, sqrt, abs, max, nb, petit, plan, GR }) => (id, m, box) => {
    const f = x => 3 - .3 * (x - 4) ** 2, E = plan(id, [-.9, 7.3, -.55, 3.65]), a = 1, b = 6, egal = () => abs(m() - 2.3) < 1e-6, u = sqrt(.7 / .3);
    E.surface(f, () => 0, a, b, { a: .17 }); E.surface(() => m(), () => 0, a, b, { c: N, a: .07, layer: 3 }); E.courbe(f, .85, 6.35, { c: B });
    for (const t of [a, b]) E.seg([t, 0], [t, () => max(f(t), m())], { w: 1.3 }); E.seg([a, m], [b, m], { w: 2.2 }); E.seg([0, m], [a, m], { d: 1, c: GR });
    for (const [t, s] of [[4 - u, 'c'], [4 + u, 'c^{\\,\\prime}']]) { E.seg([t, 2.3], [t, 0], { d: 1, c: B, si: egal }); E.pt(t, 2.3, { c: B, si: egal }); E.borne(t, s, { c: B, si: egal }); }
    E.borne(a, 'a'); E.borne(b, 'b'); E.nom(-.15, m, 'm', { h: 'right', si: () => !egal() && m() > .25 }); E.nom(-.15, m, '\\mu', { h: 'right', c: B, si: egal }); E.nom(6.5, f(6.35) + .12, '\\mathcal C_f', { h: 'left', c: B }); E.suivre(box.querySelector('input'), 'y');
    return { E, dire: [() => `m=${nb(m())}`], lu: () => [[`(b-a)\\,m=${nb(5 * m())}`, egal() ? 'aires égales : $m=\\mu$' : m() < 2.3 ? 'rectangle trop petit' : 'rectangle trop grand'], ['\\mathcal A=11{,}5', 'surface bleue']] };
  },
};
