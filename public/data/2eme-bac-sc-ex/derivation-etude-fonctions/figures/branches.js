/* vue d'échelle S : Y = f(SX)/S. La courbe s'aligne sur sa direction. */
export default {
  sliders: [
    { min: 1, max: 3, step: 1, value: 1, aria: "Fonction étudiée" },
    { min: 0, max: 8, step: 1, value: 2, aria: "Recul de la vue" },
  ],
  make: ({ N, B, sqrt, round, plan, val }) => (id, c, box, n) => {
    const S = () => 2 ** n(), k = () => round(c()) - 1, g = [x => x * x, x => sqrt(x), x => x + sqrt(x)], E = plan(id, [-.13, 1.14, -.13, 1.14]), Y = X => g[k()](S() * X) / S(), fin = () => [1 / sqrt(S()), 1, (() => { const s = S(), u = (-1 + sqrt(1 + 4 * s)) / 2; return u * u / s; })()][k()];
    E.seg([0, 0], [() => [0, 1, 1][k()], () => [1, 0, 1][k()]], { c: B, w: 6.5, layer: 4, strokeOpacity: .28 });
    E.b.create('curve', [[], []], { strokeColor: N, strokeWidth: 2.6, lineCap: 'round', highlight: false, fixed: true, layer: 7, tabindex: null }).updateDataArray = function () { const e = fin(), X = Array.from({ length: 161 }, (_, i) => e * (i / 160) ** 2); this.dataX = X; this.dataY = X.map(Y); };
    E.seg([1, -.012], [1, .012], { w: 1.2 }); E.seg([-.012, 1], [.012, 1], { w: 1.2 }); for (let j = 0; j <= 8; j++) { const si = () => n() === j; E.nom(1, -.03, String(2 ** j), { v: 'top', si }); E.nom(-.025, 1, String(2 ** j), { h: 'right', si }); }
    E.nom(.1, .62, '\\text{direction }(Oy)', { c: B, h: 'left', si: () => k() === 0 && n() > 4 }); E.nom(.62, .19, '\\text{direction }(Ox)', { c: B, si: () => k() === 1 && n() > 4 }); E.nom(.6, .42, '\\text{direction }y=x', { c: B, h: 'left', si: () => k() === 2 });
    const noms = ['x^2', '\\sqrt x', 'x+\\sqrt x'];
    return { E, dire: [() => `f(x)=${noms[k()]}`, () => `x\\leq${S()}`], lu: () => { const s = S(), q = g[k()](s) / s; return [[`f(x)/x${val(q)}`, `pour $x=${s}$`], k() === 2 ? [`f(x)-x${val(sqrt(s))}`, 'grandit sans fin'] : [k() === 0 ? '+\\infty' : '0', 'limite de $f(x)/x$']]; } };
  },
};
