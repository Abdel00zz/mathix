/* x ↦ aˣ = e^{x ln a} : croissante si a > 1, décroissante si 0 < a < 1 ; toutes passent par (0 ; 1) */
export default {
  sliders: [
    { min: 0.2, max: 3, step: 0.05, value: 2, aria: "Base a" },
  ],
  make: ({ B, Rg, abs, min, max, nb, plan, val, GR, CL }) => (id, a, box) => {
    const E = plan(id, [-3.3, 3.3, -.8, 5.7]), la = () => Math.log(a()), f = x => Math.exp(x * la()), H = 5.55;
    const p = () => la() < -1e-9 ? max(-3.25, Math.log(H) / la()) : -3.25, q = () => la() > 1e-9 ? min(3.25, Math.log(H) / la()) : 3.25;
    E.courbe(Math.exp, -3.25, Math.log(H), { c: CL, w: 1.4 });
    E.courbe(f, p, q, { w: 2.4, c: B });
    E.seg([1, 0], [1, a], { d: 1, c: GR, w: .9 }); E.seg([0, a], [1, a], { d: 1, c: GR, w: .9 });
    E.pt(0, 1, { c: Rg }); E.pt(1, a, { c: B });
    E.nom(-.14, 1.3, '1', { h: 'right', c: Rg }); E.nom(-.13, a, 'a', { h: 'right', c: B, si: () => abs(a() - 1) > .25 }); E.borne(1, '1');
    E.nom(1.75, 5.35, 'e^{x}', { c: GR, h: 'left' }); E.nom(() => la() >= 0 ? 2.9 : -2.9, 4.6, 'a^{x}', { c: B, h: 'middle' });
    return { E, dire: [() => `a=${nb(a())}`], lu: () => [[`\\ln a${val(la())}`, abs(la()) < 1e-9 ? '$a=1$ : fonction constante' : la() > 0 ? '$\\ln a>0$ : $a^{x}$ croît' : '$\\ln a\\lt0$ : $a^{x}$ décroît'], [`a^{x}=e^{x\\ln a}`, 'courbe toujours au-dessus de l’axe']] };
  },
};
