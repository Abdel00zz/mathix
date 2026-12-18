/* f(x) = x²/4 + 1/2 en x₀ = 2 : taux = 1 + h/4 */
export default {
  sliders: [
    { min: -1.25, max: 3, step: 0.25, value: 2.5, aria: "Écart h entre les deux points" },
  ],
  make: ({ B, abs, min, max, nb, plan, val, GR, droite }) => (id, h, box) => {
    const f = x => x * x / 4 + .5, X0 = 2, X = () => X0 + h(), E = plan(id, [-.9, 6.1, -.9, 7.6]), nul = () => abs(h()) < 1e-9, t = () => 1 + h() / 4;
    E.courbe(f, -.5, 5.25, { w: 2.2 }); droite(E, () => 2, () => 1.5, () => 1, 2.35, 3.7, { w: 1.3, c: '#8D92A6' }); E.seg([() => 2 - 2.3 / Math.hypot(1, t()), () => 1.5 - 2.3 / Math.hypot(1, t()) * t()], [() => max(X() + .4, 4.4), () => 1.5 + (max(X() + .4, 4.4) - 2) * t()], { w: 2.2, c: B });
    E.seg([2, 1.5], [X, 1.5], { d: 1, c: GR, si: () => !nul() }); E.seg([X, 1.5], [X, () => f(X())], { d: 1, c: GR, si: () => !nul() }); E.seg([2, 0], [2, 1.5], { d: 1, c: GR }); E.seg([X, 0], [X, () => min(1.5, f(X()))], { d: 1, c: GR, si: () => !nul() });
    E.pt(2, 1.5); E.pt(X, () => f(X()), { c: B }); E.borne(2, 'x_0'); E.borne(X, 'x_0+h', { c: B, si: () => h() > .9 || h() < -1.1 }); E.nom(() => 2 + h() / 2, () => h() > 0 ? 1.18 : 1.78, 'h', { si: () => abs(h()) > .6 });
    E.nom(1.82, 1.82, 'M_0', { h: 'right', si: () => h() >= 0 }); E.nom(() => X() - .16, () => f(X()) + .32, 'M', { c: B, h: 'right', si: () => h() > .6 || h() < -.6 }); E.nom(5.02, f(5.25) - .15, '\\mathcal C_f', { h: 'right' }); E.nom(5.75, 4.75, '(T)', { c: GR });
    const i = box.querySelector('input'); i.suivi = 1; E.suivre({ get value() { return i.value; }, set value(v) { i.value = v - 2; }, dispatchEvent: e => i.dispatchEvent(e) }, 'x');
    return { E, dire: [() => `h=${nb(h())}`], lu: () => nul() ? [['f^{\\prime}(x_0)=1', 'pente de la tangente']] : [[`\\text{taux}${val(t())}`, 'pente de la sécante'], ['f^{\\prime}(x_0)=1', 'pente de la tangente']] };
  },
};
