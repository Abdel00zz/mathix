/* X vaut 0 (0,5), 1 (0,5 − t), 5 (t) : E(X) = 0,5 + 4t */
export default {
  sliders: [
    { min: 0, max: 0.5, step: 0.1, value: 0.1, aria: "Probabilité de la valeur 5" },
  ],
  make: ({ N, B, Rg, abs, nb, cadre, aire, rect }) => (id, t) => {
    const E = cadre(id), X = x => 1.6 + 1.35 * x, y0 = 2.6, H = 11, p = () => [.5, .5 - t(), t()], m = () => .5 + 4 * t();
    [0, 1, 5].forEach((x, i) => { aire(E, () => rect(X(x) - .34, y0, X(x) + .34, y0 + H * p()[i]), { a: .3, w: 1.6, b: B, si: () => p()[i] > 1e-9 }); [0, .1, .2, .3, .4, .5].forEach(v => E.nom(X(x), y0 + H * v + .45, nb(v), { c: B, si: () => abs(p()[i] - v) < 1e-9 })); });
    E.seg([.6, y0], [9.4, y0], { w: 2.2 }); for (let x = 0; x <= 5; x++) { E.seg([X(x), y0], [X(x), y0 - .14], { w: 1.2 }); E.nom(X(x), y0 - 1.3, String(x), { c: [0, 1, 5].includes(x) ? N : '#B4B8C6' }); }
    aire(E, () => [[X(m()), y0 - .03], [X(m()) - .42, y0 - .8], [X(m()) + .42, y0 - .8], [X(m()), y0 - .03]], { a: 1, c: Rg, layer: 7 }); E.nom(() => X(m()) + .55, y0 - .46, 'E(X)', { c: Rg, h: 'left' });
    return { E, dire: [() => `P(X=5)=${nb(t())}`], lu: () => `$E(X)=0\\times${nb(p()[0])}+1\\times${nb(p()[1])}+5\\times${nb(p()[2])}=${nb(m())}$` };
  },
};
