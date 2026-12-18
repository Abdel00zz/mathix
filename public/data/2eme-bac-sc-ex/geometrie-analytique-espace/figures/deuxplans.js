export default {
  sliders: [
    { min: 30, max: 150, step: 15, value: 60, aria: "Angle des deux plans en degrés" },
  ],
  make: ({ B, D, cos, sin, abs, add, mul, dot, vec, lin, espace, O, pi, droite }) => (id, x) => {
    const E = espace(id, { az: -38, el: 24, vue: 3.3, centre: [0, 0, .2] }), t = () => x() * D, e = [1, 0, 0], q = () => [0, cos(t()), sin(t())], n = () => [0, 0, 1.3], m = () => mul(1.3, [0, -sin(t()), cos(t())]), w = () => vec(n(), m()), a = () => [-.9, -1.15, 0], c = () => lin([1, e], [1.1, q()]);
    E.plan(O, () => mul(2.3, e), () => [0, 1.9, 0], { nom: 'P' }); E.plan(O, () => mul(2.3, e), () => mul(1.9, q()), { nom: 'Q', c: '#4A4D57', a: .07 });
    E.seg(() => mul(-2.3, e), () => mul(2.3, e), { w: 2.6, c: B, net: true, layer: 7 }); E.vect(a, () => add(a(), n())); E.vect(c, () => add(c(), m())); E.pt(a); E.pt(c); E.droit(a, n, () => e); E.droit(c, m, () => e); E.vect(() => mul(.2, e), () => add(mul(.2, e), w()), { c: B, w: 3.4, net: true, layer: 8 }); E.pt(() => mul(.2, e), { c: B });
    E.nom(() => add(a(), n()), '\\vec n', { sens: n }); E.nom(() => add(c(), m()), '\\vec n^{\\,\\prime}', { sens: m }); E.nom(() => add(mul(.2, e), w()), '\\vec u', { c: B, sens: () => [.3, -.2, -1] }); E.nom(() => [1.9, -1.55, 0], '(P)', { c: B, e: 1 }); E.nom(() => lin([-1.8, e], [1.5, q()]), '(P^{\\prime})', { e: 1 });
    return { E, n, m, w, dire: () => `\\varphi=${pi(x())}`, lu: () => { const s = dot(n(), m()); return [[`\\vec n\\cdot\\vec n^{\\,\\prime}${abs(s) < 1e-9 ? '=' : '\\neq '}0`, abs(s) < 1e-9 ? 'plans perpendiculaires' : 'plans sécants, non perpendiculaires'], ['\\vec u=\\vec n\\wedge\\vec n^{\\,\\prime}\\neq\\vec0', 'direction de la droite']]; } };
  },
};
