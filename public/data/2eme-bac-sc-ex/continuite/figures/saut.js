/* à gauche de 3 la limite vaut 1,5 ; à droite, la valeur choisie */
export default {
  sliders: [
    { min: 0.5, max: 3.5, step: 0.25, value: 2.75, aria: "Hauteur de la partie droite" },
  ],
  make: ({ B, Rg, abs, min, nb, plan, GR, rond, droite }) => (id, v, box) => {
    const g = x => 1.5 + .3 * (x - 3) - .09 * (x - 3) ** 2, h = x => v() + .45 * (x - 3) - .07 * (x - 3) ** 2, E = plan(id, [-1.25, 6.6, -.65, 4.75]), ok = () => abs(v() - 1.5) < 1e-9;
    E.courbe(g, .35, 3); E.courbe(h, 3, 5.7, { c: B }); E.seg([3, 0], [3, () => min(v(), 1.5)], { d: 1, c: GR }); E.seg([3, 1.5], [3, v], { c: Rg, w: 1.8, d: 1, si: () => !ok(), layer: 7 });
    rond(E, 3, 1.5, { si: () => !ok() }); E.pt(3, v, { c: B }); E.borne(3, 'x_0'); E.seg([0, v], [3, v], { d: 1, c: B }); E.nom(-.14, v, 'f(x_0)', { h: 'right', c: B, si: () => v() > .3 }); E.nom(5.85, () => h(5.7), '\\mathcal C_f', { h: 'left', c: B }); E.nom(3.16, () => (v() + 1.5) / 2 + .04, '\\text{saut}', { h: 'left', c: Rg, si: () => v() > 2.4 || v() < .7 }); E.suivre(box.querySelector('input'), 'y');
    return { E, dire: [() => 'f(x_0)'], lu: () => [['1{,}5', 'limite à gauche'], [nb(v()), 'limite à droite'], [ok() ? '1{,}5=1{,}5' : `1{,}5\\neq${nb(v())}`, ok() ? 'continue en $x_0$' : 'discontinue en $x_0$']] };
  },
};
