// Équation z² − 4z + c = 0 : les solutions selon le signe de Δ.
export default (H) => ({
  box: [-0.9, 5.1, -3, 3],
  state: { d: -9 },
  sliders: { d: { min: -16, max: 9, step: 1, label: (d) => `\\Delta=${d}`, aria: 'Discriminant delta' } },
  scene(K) {
    K.seg('axe', [2, -3], [2, 3], { dash: true, fine: true, color: '#8C8C8C' });
    K.pt('cm', [2, 0], { color: 'noir', size: 2 });
    K.lab('lm', [2, 0], '\\dfrac{-b}{2a}', -135, { sep: 4, petit: true });
  },
  draw(K, { d }) {
    const h = H.sqrt(H.abs(d)) / 2, neg = d < 0, Z2 = neg ? [2, h] : [2 + h, 0], Z1 = neg ? [2, -h] : [2 - h, 0];
    K.seg('g', [2, 0], Z2);
    K.pt('Z1', Z1); K.pt('Z2', Z2);
    K.lab('l2', Z2, 'z_2', neg ? 0 : -90, { sep: 7 }); K.lab('l1', Z1, 'z_1', neg ? 0 : 90, { sep: 7 });
    K.lab('ln', [2, h / 2], '\\dfrac{\\sqrt{-\\Delta}}{2a}', 0, { sep: 5, petit: true }); K.show('ln', neg && h > 0.85);
    K.lab('lp', [2 + h / 2, 0], '\\dfrac{\\sqrt{\\Delta}}{2a}', 90, { sep: 5, petit: true }); K.show('lp', d > 1);
    K.show('l1', d !== 0); K.show('l2', d !== 0);
  },
  read: ({ d }) => {
    const c = (16 - d) / 4, h = H.sqrt(H.abs(d)) / 2, e = H.eq(h), E = `z^2-4z${c ? '+' + H.num(c) : ''}=0`;
    return d < 0 ? [E, `z_1${e}${H.cx([2, -h])}`, 'z_2=\\overline{z_1}'] : d === 0 ? [E, 'z_0=2'] : [E, `z_1${e}${H.num(2 - h)}`, `z_2${e}${H.num(2 + h)}`];
  },
  say: ({ d }) => (d < 0 ? 'Deux solutions complexes conjuguées' : d === 0 ? 'Une solution double' : 'Deux solutions réelles'),
  names: ['l’équation', 'une solution', 'l’autre'],
  guide: [
    ['Z1 Z2 l1 l2', (s) => (s.d < 0 ? '$z_1$ et $z_2$, symétriques par rapport à l’axe réel' : s.d ? '$z_1$ et $z_2$, sur l’axe réel' : 'Les deux solutions se rejoignent.')],
    ['g ln lp', 'L’écart entre une solution et le centre'], ['lm cm', 'Le centre, qui ne bouge pas'],
  ],
});
