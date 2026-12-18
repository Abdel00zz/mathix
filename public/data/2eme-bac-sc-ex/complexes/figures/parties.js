// Partie réelle et partie imaginaire : les projections de M sur les axes.
export default (H) => ({
  box: [-3.5, 3.5, -3.5, 3.5],
  axes: { re: '\\color{#3B4FD8}{\\mathbb{R}}', im: 'i\\mathbb{R}' },
  state: { M: [2, 1.5] },
  handles: { M: { bounds: [-2.7, 2.7, -2.9, 2.9] } },
  draw(K, { M }) {
    const [x, y] = M;
    K.seg('px', M, [x, 0], { dash: true, fine: true, color: 'bleu' });
    K.seg('py', M, [0, y], { dash: true, fine: true });
    K.pt('M', M); K.pt('X', [x, 0]); K.pt('Y', [0, y], { color: 'noir' });
    K.lab('lx', [x, 0], '\\operatorname{Re}(z)', y >= 0 ? -90 : 90, { sep: 7, color: 'bleu' });
    K.lab('ly', [0, y], '\\operatorname{Im}(z)', x >= 0 ? 180 : 0, { sep: 7 });
    K.lab('lM', M, 'M(z)', H.quad(x, y), { sep: 5 });
    K.show('lO', !(H.abs(x) < 0.9 && y >= 0) && !(H.abs(y) < 0.5 && x >= 0));
    K.show('lx', x !== 0); K.show('ly', y !== 0);
  },
  read: ({ M: [x, y] }) => [
    `z=${H.cx([x, y])}`, `\\operatorname{Re}(z)=${H.num(x)}`, `\\operatorname{Im}(z)=${H.num(y)}`,
    x === 0 && y === 0 ? 'z=0\\in\\mathbb{R}\\cap i\\mathbb{R}' : y === 0 ? 'z\\in\\mathbb{R}' : x === 0 ? 'z\\in i\\mathbb{R}' : '',
  ],
  names: ['le nombre', 'partie réelle', 'partie imaginaire', 'sa nature'],
  guide: [
    ['M lM', 'Déplacez $M$ jusqu’à un axe.'],
    ['X px lx', '$\\operatorname{Re}(z)$, l’abscisse de $M$'],
    ['Y py ly', '$\\operatorname{Im}(z)$, l’ordonnée de $M$ : un réel'],
  ],
});
