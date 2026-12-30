/* Les images d'une figure (\fractale) : le cœur Rust donne une nuance par pixel, la toile les colore.
   Pendant un mouvement, l'image se calcule en plus gros grain ; elle s'affine dès que tout s'arrête. */
import { imageRust } from '../coeur.js';

const nombres = (c) => c.match(/[\d.]+/g).slice(0, 3).map(Number);
const mel = (a, b, t) => a.map((x, i) => Math.round(x + (b[i] - x) * t));

/** 256 couleurs, chacune un entier de 32 bits prêt à poser dans l'image. 0 : transparent ; 255 : l'intérieur. */
function nuancier(I) {
  const T = new Uint8ClampedArray(1024),
    C = I.teintes.map(nombres);
  for (let i = 1; i < 256; i++) {
    let c;
    if (i === 255 && I.fond) c = nombres(I.fond);
    else if (I.net) c = C[(i - 1) % C.length];
    else {
      const u = ((i - 1) / 254) * (C.length - 1),
        j = Math.min(C.length - 2, Math.floor(u));
      c = C.length < 2 ? C[0] : mel(C[j], C[j + 1], u - j);
    }
    T.set([...c, 255], 4 * i);
  }
  return new Uint32Array(T.buffer);
}
function calcule(I, w, h, r) {
  const q = I.r.slice();
  if (I.grain) q[I.grain] = Math.max(1, Math.round(I.epais * r)); // un point du hasard garde sa taille à l'écran
  const O = imageRust([I.genre, w, h, ...q]);
  if (!O || O.length !== w * h) return null;
  const t = document.createElement('canvas');
  t.width = w;
  t.height = h;
  const c = t.getContext('2d'),
    d = c.createImageData(w, h),
    P = new Uint32Array(d.data.buffer),
    N = nuancier(I);
  for (let i = 0; i < O.length; i++) P[i] = N[O[i]];
  c.putImageData(d, 0, 0);
  return t;
}

/** La découpe d'un « \\clip », rendue à la toile. */
function contour(noeuds) {
  const p = new Path2D(),
    n = (a, k) => +(a[k] || 0);
  for (const { t, a } of noeuds) {
    if (t === 'path') p.addPath(new Path2D(a.d));
    else if (t === 'circle' || t === 'ellipse') p.ellipse(n(a, 'cx'), n(a, 'cy'), n(a, 'rx') || n(a, 'r'), n(a, 'ry') || n(a, 'r'), 0, 0, 7);
    else if (t === 'rect') p.rect(n(a, 'x'), n(a, 'y'), n(a, 'width'), n(a, 'height'));
  }
  return p;
}

/** Peint les images de la scène, avant les traces. `c` compte en pixels de la figure. */
export function peintImages(figure, c) {
  const L = figure.scene?.images || [],
    M = (figure.imagesPretes ||= new Map()),
    mobile = figure.r.enMouvement,
    k = figure.k,
    dpr = figure.r.toile.width / figure.W;
  figure.imagesFloues = false;
  const avant = figure.imagesVues || new Set(),
    vues = (figure.imagesVues = new Set());
  for (const I of L) {
    const [x0, y0, x1, y1] = I.boite,
      W = (x1 - x0) * k,
      H = (y1 - y0) * k;
    // Seules les images longues à calculer (le plan complexe) passent en gros grain.
    // Une image qui ne bouge plus se calcule au net une seule fois, même si le reste de la figure s'anime.
    const idem = [I.genre, ...I.r, I.boite].join(),
      gros = I.genre <= 2 && mobile && !avant.has(idem);
    vues.add(idem);
    const r = I.genre <= 2 ? Math.min(gros ? 0.8 : dpr, 2) : dpr,
      w = Math.min(2000, Math.max(1, Math.round(W * r))),
      h = Math.min(2000, Math.max(1, Math.round(H * r)));
    if (gros) figure.imagesFloues = true;
    const cle = [I.genre, w, h, ...I.r, I.teintes, I.fond, I.epais].join();
    let t = M.get(cle);
    if (!t) {
      t = calcule(I, w, h, r);
      if (!t) continue;
      M.set(cle, t);
      if (M.size > 6) M.delete(M.keys().next().value);
    }
    c.save();
    for (const g of I.coupes || []) c.clip(contour(g));
    c.globalAlpha = I.op;
    c.imageSmoothingEnabled = !I.net;
    c.imageSmoothingQuality = 'high';
    if (I.sous) c.drawImage(decouvert(figure, I, t, dpr), figure.ox, figure.oy, figure.W, figure.H);
    else c.drawImage(t, x0 * k, -y1 * k, W, H);
    c.restore();
  }
}
/** L'image ne paraît que là où le point nommé est passé (« pinceau=M », avec « %! trace M »). */
function decouvert(figure, I, t, dpr) {
  const k = figure.k,
    m = (figure.masque ||= document.createElement('canvas')),
    T = figure.traces.find((z) => z.nom === I.sous),
    p = T ? T.p : [];
  m.width = Math.round(figure.W * dpr);
  m.height = Math.round(figure.H * dpr);
  const c = m.getContext('2d');
  c.setTransform(dpr, 0, 0, dpr, -figure.ox * dpr, -figure.oy * dpr);
  c.lineCap = c.lineJoin = 'round';
  c.lineWidth = 2 * I.rayon * k;
  c.beginPath();
  for (let i = 0; i < p.length; i += 2) c[i ? 'lineTo' : 'moveTo'](p[i] * k, -p[i + 1] * k + (i ? 0 : 0.01));
  if (p.length === 2) c.lineTo(p[0] * k, -p[1] * k);
  c.stroke();
  c.globalCompositeOperation = 'source-in';
  c.drawImage(t, I.boite[0] * k, -I.boite[3] * k, (I.boite[2] - I.boite[0]) * k, (I.boite[3] - I.boite[1]) * k);
  return m;
}
