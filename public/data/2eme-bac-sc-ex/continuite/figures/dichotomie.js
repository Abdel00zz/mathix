/* f croissante, f(α) = 0 avec α = π ; [1 ; 6] coupé en deux n fois */
export default {
  sliders: [
    { min: 0, max: 6, step: 1, value: 1, aria: "Nombre d’étapes" },
  ],
  make: ({ val2, B, Rg, PI, nb, plan, GR }) => (id, n) => {
    const f = x => 2 * Math.log(x / PI), E = plan(id, [-.8, 7, -5.4, 2.4]), I = k => { let a = 1, b = 6; for (let i = 0; i < k; i++) { const m = (a + b) / 2; if (f(a) * f(m) < 0) b = m; else a = m; } return [a, b]; }, A = () => I(n())[0], Z = () => I(n())[1];
    E.surface(() => 1.75, () => -2.45, A, Z, { a: .12 }); E.courbe(f, 1, 6.3, { w: 2.3 }); for (const t of [A, Z]) E.seg([t, -5], [t, 1.75], { d: 1, c: B });
    for (let k = 0; k <= 6; k++) { const [p, q] = I(k), y = -2.8 - .36 * k, si = () => n() >= k, act = () => n() === k; E.seg([p, y], [q, y], { w: 2.2, c: '#A9AFC0', si: () => n() > k }); E.seg([p, y], [q, y], { w: 4.5, c: B, si: act, layer: 7 }); for (const t of [p, q]) E.seg([t, y - .1], [t, y + .1], { w: 1.4, c: '#8D92A6', si }); if (k % 2 === 0 || true) E.nom(-.35, y, String(k), { c: GR, si }); }
    E.pt(A, () => f(A())); E.pt(Z, () => f(Z())); E.pt(PI, 0, { c: Rg }); E.nom(PI + .16, -.18, '\\alpha', { h: 'left', v: 'top', c: Rg }); E.nom(6.42, f(6.3) + .05, '\\mathcal C_f', { h: 'left' });
    return { E, dire: [() => `n=${n()}`], lu: () => [[`${nb(A(), 6)}\\lt\\alpha\\lt${nb(Z(), 6)}`, n() ? `après ${n()} étape${n() > 1 ? 's' : ''}` : 'au départ'], [`${val2(Z() - A())}`, 'amplitude']] };
  },
};
