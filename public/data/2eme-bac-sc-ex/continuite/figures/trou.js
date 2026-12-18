/* f tend vers 2,5 en 3 ; seule la valeur f(3) change */
export default {
  sliders: [
    { min: 0, max: 4, step: 0.25, value: 1.25, aria: "Valeur de f en x zéro" },
  ],
  make: ({ B, abs, max, nb, plan, GR, rond }) => (id, v, box) => {
    const f = x => 2.5 + .55 * (x - 3) - .07 * (x - 3) ** 3, E = plan(id, [-1.25, 6.6, -.65, 4.75]), ok = () => abs(v() - 2.5) < 1e-9;
    E.courbe(f, .35, 5.7); E.seg([3, 0], [3, () => max(v(), 2.5)], { d: 1, c: GR }); E.seg([0, 2.5], [3, 2.5], { d: 1, c: GR }); E.seg([0, v], [3, v], { d: 1, c: B, si: () => !ok() });
    rond(E, 3, 2.5, { si: () => !ok() }); E.pt(3, v, { c: B }); E.borne(3, 'x_0'); E.nom(-.14, 2.5, '\\ell', { h: 'right', si: () => abs(v() - 2.5) > .3 }); E.nom(-.14, v, 'f(x_0)', { h: 'right', c: B, si: () => v() > .3 }); E.nom(5.85, f(5.7), '\\mathcal C_f', { h: 'left' }); E.suivre(box.querySelector('input'), 'y');
    return { E, dire: [() => 'f(x_0)'], lu: () => [['\\ell=2{,}5', 'limite en $x_0$'], [`f(x_0)=${nb(v())}`, 'valeur en $x_0$'], [ok() ? '\\ell=f(x_0)' : '\\ell\\neq f(x_0)', ok() ? 'continue en $x_0$' : 'discontinue en $x_0$']] };
  },
};
