/* ABC quelconque, D au-dessus de l'orthocentre : les arêtes opposées sont orthogonales */
export default {
  sliders: [
    { min: 1, max: 3, step: 1, value: 1, aria: "Paire d’arêtes opposées" },
  ],
  make: ({ B, D, sub, dot, nb, espace }) => (id, x) => {
    const A = () => [0, 0, 0], Bb = () => [4, 0, 0], C = () => [1, 3, 0], Dd = () => [1, 1, 3], g = [1.5, 1, .75], E = espace(id, { az: -62, el: 20, vue: 3.15, centre: [1.75, 1.15, 1.1] });
    [[A, Bb, C], [A, Bb, Dd], [A, C, Dd], [Bb, C, Dd]].forEach(F => { E.ecrans.push({ tri: 1, f: () => [F[0](), sub(F[1](), F[0]()), sub(F[2](), F[0]())] }); E.face(() => F.map(p => p()), { a: .035 }); });
    const P = [[A, Bb, C, Dd], [A, C, Bb, Dd], [A, Dd, Bb, C]], nomA = ['AB', 'AC', 'AD'], nomB = ['CD', 'BD', 'BC'];
    P.forEach(([a, b2, c, d], i) => { for (const [p, q] of [[a, b2], [c, d]]) { E.seg(p, q, { w: 1.3, si: () => x() !== i + 1 }); E.seg(p, q, { w: 3, c: B, layer: 7, si: () => x() === i + 1 }); } });
    for (const [p, s] of [[A, 'A'], [Bb, 'B'], [C, 'C'], [Dd, 'D']]) { E.pt(p); E.nom(p, s, { de: () => g }); }
    return { E, dire: () => `(${nomA[x() - 1]}),\\ (${nomB[x() - 1]})`, lu: () => { const [a, b2, c, d] = P[x() - 1], s = dot(sub(b2(), a()), sub(d(), c())); return [[`\\overrightarrow{${nomA[x() - 1]}}\\cdot\\overrightarrow{${nomB[x() - 1]}}=${nb(s)}`, x() < 3 ? 'donné par l’énoncé' : 'à démontrer']]; } };
  },
};
