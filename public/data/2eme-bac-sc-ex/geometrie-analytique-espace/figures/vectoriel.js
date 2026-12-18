export default {
  sliders: [
    { min: -165, max: 165, step: 15, value: 75, aria: "Angle orienté de u vers v en degrés" },
  ],
  make: ({ B, Rg, D, cos, sin, abs, add, vec, len, nb, eq, espace, O, pi }) => (id, x) => {
    const E = espace(id, { az: -52, el: 24, vue: 3.5, centre: [.5, .1, 0] }), t = () => x() * D, u = () => [2, 0, 0], v = () => [1.4 * cos(t()), 1.4 * sin(t()), 0], w = () => vec(u(), v());
    E.plan(() => [.6, 0, 0], () => [2.5, 0, 0], () => [0, 1.9, 0], { nom: 'P', c: '#8D92A6', a: .045 });
    E.face(() => [O(), u(), add(u(), v()), v()], { a: .22 }); E.seg(u, () => add(u(), v()), { w: 1, c: B }); E.seg(v, () => add(u(), v()), { w: 1, c: B });
    E.vect(O, u); E.vect(O, v); E.vect(O, w, { c: B, w: 2.8, si: () => x() !== 0 }); E.droit(O, u, w, { si: () => x() !== 0 }); E.droit(O, v, w, { si: () => x() !== 0 });
    E.arc(O, u, v, .48, { si: () => x() !== 0 }); E.nom(() => [.82 * cos(t() / 2), .82 * sin(t() / 2), 0], '\\theta', { c: Rg, e: 1, si: () => x() !== 0 });
    E.pt(O); E.nom(u, '\\vec u', { de: O }); E.nom(v, '\\vec v', { de: O }); E.nom(w, '\\vec u\\wedge\\vec v', { c: B, de: O, e: 22, si: () => x() !== 0 });
    return { E, w, u, v, dire: () => `\\theta=${pi(abs(x()))}`, lu: () => [[`\\lVert\\vec u\\wedge\\vec v\\rVert=2\\times1{,}4\\times\\sin\\theta${eq(len(w()))}${nb(len(w()))}`, x() === 0 ? 'vecteurs colinéaires : produit nul' : x() > 0 ? 'vers le haut : base directe' : '$\\vec v$ passe de l’autre côté : la flèche se retourne']] };
  },
};
