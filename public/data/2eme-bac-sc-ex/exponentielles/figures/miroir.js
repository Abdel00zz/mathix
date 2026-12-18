/* exp et ln, symétriques par rapport à y = x : M(a ; eᵃ) sur 𝒞exp, M′(eᵃ ; a) sur 𝒞ln */
export default {
  sliders: [
    { min: -2.5, max: 1.6, step: 0.05, value: 1, aria: "Abscisse a du point M" },
  ],
  make: ({ B, Rg, abs, nb, plan, val, GR }) => (id, a, box) => {
    const E = plan(id, [-3.3, 5.7, -3.3, 5.7]), b = () => Math.exp(a()), loin = () => abs(a() - b()) > .45;
    E.seg([-3.1, -3.1], [5.45, 5.45], { c: GR, w: 1.1, d: 1 });
    E.courbe(Math.exp, -3.2, 1.72, { w: 2.4 }); E.courbe(Math.log, Math.exp(-3.2), 5.58, { w: 2.4, c: B });
    for (const [x, y, c] of [[a, b, GR], [b, a, GR]]) { E.seg([x, 0], [x, y], { d: 1, c, w: .9 }); E.seg([0, y], [x, y], { d: 1, c, w: .9 }); }
    E.seg([a, b], [b, a], { c: Rg, w: 1.6, si: loin });
    E.pt(a, b); E.pt(b, a, { c: B }); E.pt(() => (a() + b()) / 2, () => (a() + b()) / 2, { c: Rg, si: loin });
    E.nom(() => a() - .28, () => b() + .16, 'M', { h: 'right', si: loin }); E.nom(() => b() + .2, () => a() - .3, 'M^{\\prime}', { c: B, h: 'left', si: loin });
    E.borne(a, 'a', { si: () => abs(a()) > .35 }); E.nom(-.13, a, 'a', { h: 'right', c: B, si: () => abs(a()) > .35 });
    E.nom(1.85, 5.25, '\\mathcal C_{\\exp}', { h: 'left' }); E.nom(5.25, 1.25, '\\mathcal C_{\\ln}', { c: B, h: 'right' }); E.nom(4.25, 4.75, 'y=x', { c: GR, h: 'right' });
    E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `a=${nb(a())}`], lu: () => [[`e^{${nb(a())}}${val(b())}`, 'hauteur de $M$ sur $\\mathcal C_{\\exp}$'], [`\\ln\\left(e^{${nb(a())}}\\right)=${nb(a())}`, '$M^{\\prime}$ est sur $\\mathcal C_{\\ln}$']] };
  },
};
