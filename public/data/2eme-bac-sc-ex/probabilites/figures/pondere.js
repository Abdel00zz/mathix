/* P_A(B) = 0,8 et P_Ā(B) = 0,4 ; l'épaisseur d'une branche suit sa probabilité */
export default {
  sliders: [
    { min: 0.1, max: 0.9, step: 0.1, value: 0.3, aria: "Probabilité de A" },
  ],
  make: ({ B, round, nb, GR, CL, cadre }) => (id, a) => {
    const E = cadre(id), R = [.7, 5], q = () => 1 - a(), tr = (p, z, w, c) => { for (let i = 1; i <= 9; i++) E.seg(p, z, { c, w: 1 + .55 * i, si: () => round(10 * w()) === i }); }, dec = (x, y, w, o) => { for (let i = 1; i <= 9; i++) E.nom(x, y, nb(i / 10), { ...o, si: () => round(10 * w()) === i }); };
    tr(R, [3.75, 7.4], a, B); tr(R, [3.75, 2.6], q, B); tr([4.65, 7.4], [7.3, 8.7], () => .8, B); tr([4.65, 7.4], [7.3, 6.1], () => .2, CL); tr([4.65, 2.6], [7.3, 3.9], () => .4, B); tr([4.65, 2.6], [7.3, 1.3], () => .6, CL);
    E.nom(4.2, 7.4, 'A', { c: B }); E.nom(4.2, 2.6, '\\overline A', { c: B }); E.nom(7.72, 8.7, 'B', { c: B }); E.nom(7.72, 6.1, '\\overline B', { c: GR }); E.nom(7.72, 3.9, 'B', { c: B }); E.nom(7.72, 1.3, '\\overline B', { c: GR });
    dec(1.8, 6.95, a, { c: B }); dec(1.8, 3, q, { c: B }); E.nom(5.75, 8.7, '0{,}8', { c: B }); E.nom(5.75, 6, '0{,}2', { c: GR }); E.nom(5.75, 3.9, '0{,}4', { c: B }); E.nom(5.75, 1.15, '0{,}6', { c: GR });
    for (let i = 1; i <= 9; i++) { const si = () => round(10 * a()) === i; E.nom(8.15, 8.7, nb(.08 * i), { h: 'left', si }); E.nom(8.15, 3.9, nb(.04 * (10 - i)), { h: 'left', si }); } E.pt(...R);
    return { E, dire: [() => `P(A)=${nb(a())}`], lu: () => `$P(B)=${nb(a())}\\times0{,}8+${nb(q())}\\times0{,}4=${nb(.4 + .4 * a())}$` };
  },
};
