export const NS = 'http://www.w3.org/2000/svg';
export const h = (t, c, p, x) => {
  const e = document.createElement(t);
  if (c) e.className = c;
  if (x !== undefined) e.innerHTML = x;
  if (p) p.appendChild(e);
  return e;
};
export const calme = () => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
export const borne = (x, a, b) => Math.max(a, Math.min(b, x));
export const lumi = (c) => {
  const m = /rgba?\(([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)(?:[,\s/]+([\d.]+))?/.exec(c || '');
  return m && m[4] !== '0' ? (0.299 * m[1] + 0.587 * m[2] + 0.114 * m[3]) / 255 : null;
};
