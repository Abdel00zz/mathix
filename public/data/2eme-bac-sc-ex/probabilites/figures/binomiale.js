export default {
  sliders: [
    { min: 2, max: 12, step: 1, value: 8, aria: "Nombre n d’épreuves" },
    { min: 0.1, max: 0.9, step: 0.1, value: 0.5, aria: "Probabilité p du succès" },
  ],
  make: ({ N, B, Rg, round, nb, val, cadre, aire, rect, nom2 }) => (id, n, box, p) => {
    const E = cadre(id), M = () => round(n()), X = x => 1 + 8 * x / 12, y0 = 2, c = (a, b) => { let r = 1; for (let i = 1; i <= b; i++) r = r * (a - b + i) / i; return r; }, P = k => k > M() ? 0 : c(M(), k) * p() ** k * (1 - p()) ** (M() - k), pic = () => Math.max(...Array.from({ length: M() + 1 }, (_, k) => P(k))), h = k => 6.5 * P(k) / pic(), mode = () => { let b = 0; for (let k = 0; k <= M(); k++) if (P(k) > P(b) + 1e-12) b = k; return b; }, m = () => M() * p();
    for (let k = 0; k <= 12; k++) { aire(E, () => rect(X(k) - .2, y0, X(k) + .2, y0 + h(k)), { a: .3, w: 1.4, b: B, si: () => k <= M() && h(k) > .004 }); nom2(E, X(k), y0 - .45, String(k), () => false, { c: N }); }
    E.seg([.5, y0], [9.5, y0], { w: 1.8 }); E.seg([() => X(m()), y0], [() => X(m()), 8.75], { c: Rg, d: 1, w: 1.5, layer: 7 }); E.nom(() => X(m()), 9.2, 'E(X)', { c: Rg }); 
    return { E, dire: [() => `n=${M()}`, () => `p=${nb(p())}`], lu: () => `$E(X)=${nb(m())}$ et $V(X)${val(m() * (1 - p()))}$` };
  },
};
