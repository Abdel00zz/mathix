/* rotation de y = √x sur [1 ; 4] : V = 7,5π. La surface engendrée s'ouvre vers le lecteur. */
export default {
  sliders: [
    { min: 0, max: 360, step: 15, value: 255, aria: "Angle de rotation en degrés" },
    { min: 1, max: 4, step: 0.25, value: 2.5, aria: "Abscisse x du disque" },
  ],
  make: ({ B, D, cos, sin, sqrt, abs, PI, hypot, acos, add, mul, lin, nb, eq, espace, O, val, aire }) => (id, deg, box, X) => {
    const a = 1, b = 4, f2 = Math.sqrt, E = espace(id, { az: -60, el: 17, vue: 3.55, centre: [2.4, 0, .12] }), phi = () => deg() * D, plein = () => deg() >= 360, P = (x, r, t) => [x, r * sin(t), r * cos(t)], axe = x => [x, 0, 0];
    const ang = Q => { const t = Math.atan2(Q[1], Q[2]); return t < 0 ? t + 2 * PI : t; };
    const dedans = Q => Q[0] > a + .02 && Q[0] < b - .02 && hypot(Q[1], Q[2]) < f2(Q[0]) - .03 && (plein() || (ang(Q) > .04 && ang(Q) < phi() - .04));
    E.ecrans.push({ nom: 'V', si: () => deg() > 0, test: (Q, d) => { for (let t = .06; t < 6; t += .07) if (dedans(add(Q, mul(t, d)))) return true; return false; } });
    const arc = (x, r, n = 72) => Array.from({ length: n + 1 }, (_, i) => P(x, r, phi() * i / n)), xs = Array.from({ length: 61 }, (_, i) => a + (b - a) * i / 60), nap = t => xs.map(x => P(x, f2(x), t));
    /* volume translucide : réunion des tranches */
    const K = E.b.create('curve', [[], []], { strokeWidth: 0, strokeOpacity: 0, fillColor: B, fillOpacity: .12, highlight: false, fixed: true, layer: 2, tabindex: null });
    const uni0 = () => { if (K.rendNode) K.rendNode.style.fillRule = 'nonzero'; }; uni0(); K.updateDataArray = function () { uni0(); const U = [], W = []; if (deg() > 0) for (const x of xs) { const L = [axe(x), ...arc(x, f2(x), 48), axe(x)].map(E.pr); L.forEach(p => { U.push(p[0]); W.push(p[1]); }); U.push(NaN); W.push(NaN); } this.dataX = U.length ? U : [NaN]; this.dataY = W.length ? W : [NaN]; };
    const face = (t, o) => E.face(() => [axe(a), ...nap(t()), axe(b)], o); face(() => 0, { a: .16, si: () => !plein() }); face(phi, { a: .26, si: () => deg() > 0 && !plein() });
    for (const x of [1.75, 3.25]) E.trait(() => arc(x, f2(x)), { c: '#8D92A6', w: .9, pas: 72, si: () => deg() > 0 }); for (const x of [a, b]) E.trait(() => arc(x, f2(x)), { w: 1.6, pas: 72, si: () => deg() > 0 });
    /* contour apparent : points où la normale est perpendiculaire au regard */
    for (const s of [1, -1]) E.trait(() => { const v = E.oeil(), h = hypot(v[1], v[2]), t0 = Math.atan2(v[1], v[2]), L = []; for (const x of xs) { const c = .5 / f2(x) * v[0] / h; if (abs(c) > 1) continue; let t = (t0 + s * acos(c)) % (2 * PI); if (t < 0) t += 2 * PI; if (t <= phi() + 1e-9) L.push(P(x, f2(x), t)); } return L.length > 1 ? L : [axe(a), axe(a)]; }, { w: 1.6, pas: 60, si: () => deg() > 0 });
    const rayon = (x, t, o) => E.seg(() => axe(x), () => P(x, f2(x), t()), { w: 1.1, pas: 24, ...o }); for (const x of [a, b]) { rayon(x, () => 0, { si: () => !plein() }); rayon(x, phi, { si: () => deg() > 0 && !plein() }); }
    E.trait(() => nap(0), { c: B, w: 2.6, pas: 60, layer: 7 }); E.trait(() => nap(phi()), { c: B, w: 2.6, pas: 60, layer: 7, si: () => deg() > 0 && !plein() });
    /* le disque de coupe */
    E.face(() => [axe(X()), ...arc(X(), f2(X()))], { a: .3, si: () => deg() > 0, layer: 3 }); E.trait(() => arc(X(), f2(X())), { c: B, w: 2.2, pas: 72, si: () => deg() > 0, layer: 7 }); E.seg(() => axe(X()), () => P(X(), f2(X()), phi()), { c: B, w: 2.2, pas: 30, layer: 7 }); E.pt(() => P(X(), f2(X()), phi()), { c: B }); E.pt(() => axe(X()), { c: B });
    E.vect(() => axe(-.35), () => axe(5.15), { w: 1.2, c: '#4A4D57' }); E.vect(() => [0, 0, -.5], () => [0, 0, 2.4], { w: 1.2, c: '#4A4D57' });
    E.nom(() => axe(5.15), 'x', { sens: () => [0, 0, -1], e: 14 }); E.nom(() => [0, 0, 2.4], 'y', { sens: () => [-1, 0, -.2], e: 14 }); E.nom(O, 'O', { sens: () => [-1, 0, -1] }); E.nom(() => P(b, 2, 0), '\\mathcal C_f', { c: B, sens: () => [.6, 0, 1], e: 20 });
    E.nom(() => lin([.5, axe(X())], [.5, P(X(), f2(X()), phi())]), 'f(x)', { c: B, e: 30, sens: () => [1, 0, 0] });
    return { E, dire: [() => `${deg()}^\\circ`, () => `x=${nb(X())}`], lu: () => { const A = PI * X(); return [[`\\sqrt x${val(f2(X()))}`, 'rayon $f(x)$'], [`${eq(A) === '=' ? '' : '\\approx'}${nb(A)}\\ \\text{u.a.}`, 'aire du disque'], ['\\approx23{,}56\\ \\text{u.v.}', 'volume du solide']]; } };
  },
};
