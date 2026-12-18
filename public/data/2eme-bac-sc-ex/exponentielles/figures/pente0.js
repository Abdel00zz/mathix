/* sécante (AM) avec A(0 ; 1), M(h ; eʰ) : sa pente (eʰ − 1)/h tend vers 1 ; la courbe reste au-dessus de y = x + 1 */
export default {
  sliders: [
    { min: -2, max: 1.5, step: 0.05, value: 1.4, aria: "Abscisse h du point M" },
  ],
  make: ({ B, Rg, abs, min, max, nb, plan, val, GR }) => (id, h, box) => {
    const ex = Math.exp, E = plan(id, [-2.6, 2.3, -1, 5.2]), nul = () => abs(h()) < 1e-6, m = () => nul() ? 1 : (ex(h()) - 1) / h(), S = t => 1 + m() * t;
    E.surface(ex, t => t + 1, -2.5, 1.62, { a: .1 });
    E.seg([-1.9, -.9], [2.2, 3.2], { c: B, w: 1.8 });
    E.courbe(ex, -2.55, 1.63, { w: 2.4 });
    E.seg([() => min(0, h()) - .7, () => S(min(0, h()) - .7)], [() => max(0, h()) + .7, () => S(max(0, h()) + .7)], { c: Rg, w: 1.8, si: () => !nul() });
    E.seg([h, 0], [h, () => ex(h())], { d: 1, c: GR, w: .9 });
    E.pt(0, 1); E.pt(h, () => ex(h()), { c: Rg });
    E.nom(-.14, 1.32, 'A', { h: 'right' }); E.nom(() => h() + .14, () => ex(h()) + .3, 'M', { c: Rg, h: 'left', si: () => abs(h()) > .2 });
    E.borne(h, 'h', { c: Rg, si: () => abs(h()) > .25 });
    E.nom(2.15, 2.62, 'y=x+1', { c: B, h: 'right' }); E.nom(1.05, 4.9, '\\mathcal C_{\\exp}', { h: 'right' });
    E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `h=${nb(h())}`], lu: () => [nul() ? ['\\text{tangente}', 'pente $e^{0}=1$'] : [`\\dfrac{e^{h}-1}{h}${val(m())}`, 'pente de la sécante $(AM)$'], [`e^{h}-(h+1)${val(ex(h()) - h() - 1)}`, 'jamais négatif : la courbe est au-dessus de sa tangente']] };
  },
};
