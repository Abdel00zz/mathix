export default {
  sliders: [
    { min: -2, max: 2.9, step: 0.1, value: 1.6, aria: "Abscisse x" },
  ],
  make: ({ B, nb, plan, GR, rond }) => (id, x, box) => {
    const E = plan(id, [-2.75, 3.75, -2.85, 3.65]), n = () => Math.floor(x() + 1e-9);
    E.seg([-2.5, -2.5], [3.4, 3.4], { c: '#B4B8C8', w: 1.1 }); E.nom(2.95, 3.3, 'y=x', { h: 'right', c: GR });
    for (const k of [-2, -1, 0, 1, 2]) { E.seg([k, k], [k + 1, k], { w: 2.4, si: () => n() !== k }); E.seg([k, k], [k + 1, k], { w: 3, c: B, si: () => n() === k }); E.pt(k, k, { si: () => n() !== k }); E.pt(k, k, { c: B, si: () => n() === k }); rond(E, k + 1, k); }
    for (const k of [-2, -1, 1, 2, 3]) { E.seg([k, -.05], [k, .05], { w: 1.2 }); if (k !== -1) E.nom(k, k < 0 ? .14 : -.14, String(k), { v: k < 0 ? 'bottom' : 'top' }); } E.nom(-1, .14, '-1', { v: 'bottom' });
    for (const k of [1, 2]) { E.seg([-.05, k], [.05, k], { w: 1.2 }); E.nom(-.16, k, String(k), { h: 'right' }); } for (const k of [-1, -2]) { E.seg([-.05, k], [.05, k], { w: 1.2 }); E.nom(.18, k, String(k), { h: 'left' }); }
    E.seg([x, 0], [x, x], { d: 1, c: B }); E.pt(x, n, { c: B }); E.pt(x, 0, { c: B, si: () => n() !== 0 }); E.suivre(box.querySelector('input'), 'x');
    return { E, dire: [() => `x=${nb(x())}`], lu: () => [[`E(${nb(x())})=${n()}`, 'partie entière de $x$'], [`${n()}\\leq${nb(x())}\\lt${n() + 1}`, 'encadrement de $x$']] };
  },
};
