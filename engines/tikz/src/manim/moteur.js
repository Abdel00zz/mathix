// Passerelle vers engines/rust/manim_engine : le module compilé est partagé, chaque scène a sa mémoire.
// Une image est une suite de tracés lue sur place dans la mémoire du module, sans copie ni JSON.
let partage;
async function compiler(origine) {
  let source = await origine;
  if (source instanceof WebAssembly.Module) return source;
  if (typeof source === 'string' || source instanceof URL) source = await fetch(source);
  if (globalThis.Response && source instanceof Response) {
    const r = source;
    if (!r.ok) throw new Error(`Moteur Manim indisponible (HTTP ${r.status}).`);
    if (WebAssembly.compileStreaming && /^application\/wasm\b/i.test(r.headers.get('content-type') || '')) return WebAssembly.compileStreaming(r);
    source = await r.arrayBuffer();
  }
  return WebAssembly.compile(source);
}
/** Charge le module une seule fois ; un échec laisse la tentative suivante libre. `source` : adresse, réponse déjà demandée, octets ou module. `neuf` : remplace le module chargé. */
export function chargerManim(source, neuf = false) { if (neuf) partage = null; return partage ??= compiler(source).catch((e) => { partage = null; throw e; }); }

const TETE = 11; // épaisseur, trait RVBA, fond RVBA, bouts et angles, taille de la suite
const css = (n) => `#${n.toString(16).padStart(6, '0')}`;
const teinte = (r, v, b, a) => (a >= 0.999 ? `rgb(${Math.round(r * 255)} ${Math.round(v * 255)} ${Math.round(b * 255)})` : `rgb(${Math.round(r * 255)} ${Math.round(v * 255)} ${Math.round(b * 255)} / ${a.toFixed(3)})`);
/** Couleur `c`, ou dégradé vers la couleur `c2` quand la suite en porte un en `g` ; `p1` : ce qui reste de l'opacité à chaque bout. */
function encre(ctx, f, g, c, a, c2, p1) {
  if (!g) return teinte(f[c], f[c + 1], f[c + 2], a);
  const p = ctx.createLinearGradient(f[g + 1], f[g + 2], f[g + 3], f[g + 4]);
  p.addColorStop(0, teinte(f[c], f[c + 1], f[c + 2], a * f[g + p1]));
  // Teintes intermédiaires, à intervalles égaux : celle du trait (d = 0), celle du fond (d = 3).
  const m = g + 15, n = f[m] === 7 ? f[m + 1] : 0, d = c2 === 5 ? 0 : 3;
  for (let k = 0; k < n; k++) { const x = m + 2 + 6 * k + d, t = (k + 1) / (n + 1); p.addColorStop(t, teinte(f[x], f[x + 1], f[x + 2], a * (f[g + p1] + (f[g + p1 + 1] - f[g + p1]) * t))); }
  p.addColorStop(1, teinte(f[g + c2], f[g + c2 + 1], f[g + c2 + 2], a * f[g + p1 + 1]));
  return p;
}
/** Halo : des traits de plus en plus fins et présents, comme dans rendu/svg.rs. */
const HALOS = 12;
function halo(ctx, couleur, epais, large, force) {
  ctx.strokeStyle = couleur; ctx.lineCap = ctx.lineJoin = 'round';
  for (let j = 0; j < HALOS; j++) { ctx.globalAlpha = 0.3 * force * ((j + 1) / HALOS) ** 2; ctx.lineWidth = epais + large * (1 - j / HALOS); ctx.stroke(); }
  ctx.globalAlpha = 1;
}
/** Un carré de surface lisse, d'une seule teinte : la carte graphique l'éclaire pixel par pixel, le canevas non. */
function carre(ctx, f, i) {
  const x = i + TETE, c = [0, 1, 2, 3].map((k) => [f[x + 4 * k], f[x + 4 * k + 1]]), s = x + 16;
  ctx.beginPath();
  c.forEach((p, k) => (k ? ctx.lineTo(...p) : ctx.moveTo(...p)));
  ctx.closePath();
  ctx.fillStyle = teinte(f[i + 1], f[i + 2], f[i + 3], f[i + 4]);
  ctx.fill();
  if (f[i + 4] >= 0.995) { ctx.lineJoin = 'round'; ctx.lineWidth = 0.6; ctx.strokeStyle = ctx.fillStyle; ctx.stroke(); }
  ctx.strokeStyle = teinte(f[s + 2], f[s + 3], f[s + 4], f[s + 5]); ctx.lineCap = 'round';
  for (const [bit, demi] of [[4, f[s]], [0, f[i + 9]]]) for (let k = 0; k < 4; k++) {
    if (!(demi > 0) || !((f[s + 1] >> (bit + k)) & 1)) continue;
    ctx.beginPath(); ctx.moveTo(...c[k]); ctx.lineTo(...c[(k + 1) % 4]); ctx.lineWidth = 2 * demi; ctx.stroke();
  }
}
/** L'image d'un champ, posée sur ses quatre coins. En perspective, elle est coupée en petits carrés, chacun presque plat. */
let carton;
function image(ctx, f, i, pixels) {
  const x = i + TETE, l = f[i + 2], h = f[i + 3], c = [0, 1, 2, 3].map((k) => [f[x + 3 * k], f[x + 3 * k + 1], f[x + 3 * k + 2]]);
  carton ??= document.createElement('canvas').getContext('2d');
  if (carton.canvas.width !== l || carton.canvas.height !== h) Object.assign(carton.canvas, { width: l, height: h });
  carton.putImageData(new ImageData(new Uint8ClampedArray(pixels.subarray(4 * f[i + 4], 4 * f[i + 4] + 4 * l * h)), l, h), 0, 0);
  ctx.save();
  ctx.globalAlpha = f[i + 1]; ctx.imageSmoothingEnabled = true; ctx.imageSmoothingQuality = 'high';
  const penche = c.some((p) => Math.abs(p[2] - c[0][2]) > 1e-4), n = penche ? 16 : 1;
  // Un point de l'image vers l'écran : chaque coin pèse d'autant plus qu'il est proche.
  const ici = (u, v) => { const w = [(1 - u) * (1 - v), u * (1 - v), u * v, (1 - u) * v].map((p, k) => p / c[k][2]), s = w[0] + w[1] + w[2] + w[3]; return [0, 1].map((d) => (w[0] * c[0][d] + w[1] * c[1][d] + w[2] * c[2][d] + w[3] * c[3][d]) / s); };
  const lieu = penche ? ((m) => (u, v) => { const w = m[6] * u + m[7] * v + 1; return [(m[0] * u + m[1] * v + m[2]) / w, (m[3] * u + m[4] * v + m[5]) / w]; })(projection(c)) : ici;
  for (let a = 0; a < n; a++) for (let b = 0; b < n; b++) {
    const p = lieu(a / n, b / n), q = lieu((a + 1) / n, b / n), r = lieu(a / n, (b + 1) / n), sx = l / n, sy = h / n, plus = penche ? 0.6 : 0;
    ctx.setTransform((q[0] - p[0]) / sx, (q[1] - p[1]) / sx, (r[0] - p[0]) / sy, (r[1] - p[1]) / sy, p[0], p[1]);
    ctx.drawImage(carton.canvas, a * sx, b * sy, sx, sy, 0, 0, sx + plus, sy + plus);
  }
  ctx.restore();
}
/** La projection qui envoie le carré unité sur quatre points de l'écran (coins depuis le haut gauche, dans le sens d'une montre). */
function projection([a, b, c, d]) {
  const x = a[0] - b[0] + c[0] - d[0], y = a[1] - b[1] + c[1] - d[1], [ux, uy, vx, vy] = [b[0] - c[0], b[1] - c[1], d[0] - c[0], d[1] - c[1]], n = ux * vy - vx * uy;
  const g = (x * vy - vx * y) / n, h = (ux * y - x * uy) / n;
  return [b[0] - a[0] + g * b[0], d[0] - a[0] + h * d[0], a[0], b[1] - a[1] + g * b[1], d[1] - a[1] + h * d[1], a[1], g, h];
}
/** Des grains, par suites d'une même teinte ; une bille porte un reflet. */
function grains(ctx, f, i, fin) {
  ctx.save();
  const billes = f[i + 2] > 0, large = f[i + 3], force = f[i + 4], tour = 2 * Math.PI;
  for (let k = i + TETE + 4; k < fin;) {
    const c = f[k + 3], voile = f[k + 4], de = k;
    ctx.beginPath();
    for (; k < fin && f[k + 3] === c && f[k + 4] === voile && (!billes || k === de); k += 5) { ctx.moveTo(f[k] + f[k + 2], f[k + 1]); ctx.arc(f[k], f[k + 1], f[k + 2], 0, tour); }
    if (large > 0) { ctx.lineWidth = large; ctx.strokeStyle = css(c); ctx.globalAlpha = 0.3 * force * voile * f[i + 1]; ctx.stroke(); }
    ctx.globalAlpha = voile * f[i + 1];
    if (billes && f[de + 2] > 1.5) { const [x, y, r] = [f[de], f[de + 1], f[de + 2]], g = ctx.createRadialGradient(x - 0.35 * r, y - 0.42 * r, 0.05 * r, x, y, 1.05 * r), m = (p, q) => css([16, 8, 0].reduce((s, b) => (s << 8) | Math.round(((c >> b) & 255) * p + 255 * q), 0)); g.addColorStop(0, m(0.6, 0.4)); g.addColorStop(0.3, m(1, 0)); g.addColorStop(1, m(0.5, 0)); ctx.fillStyle = g; } else ctx.fillStyle = css(c);
    ctx.fill();
  }
  ctx.restore();
}
/** Bouts et angles d'un trait, dans l'ordre de rendu/liste.rs. */
const BOUTS = ['butt', 'round', 'square'], COINS = ['round', 'miter', 'bevel'];
/**
 * Un trait dont la teinte suit le chemin (la trace d'un point) : ses arrêts sont en `g`, ses commandes de `k` à `fin`. Une page à part
 * reçoit d'abord les couleurs, un peu trop larges : chaque morceau efface sa place puis s'y ajoute, sans raccord. Le trait entier les découpe.
 */
let page;
const MORCEAUX = 96;
function ruban(ctx, f, i, g, k, fin) {
  const { width, height } = ctx.canvas, epais = f[i], n = f[g + 1], debuts = [];
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (let j = k; j < fin; ) { const m = [1, 2, 2, 6][f[j] % 4] * (f[j] < 4); debuts.push(j); for (let q = j + 1; q <= j + m; q += 2) { x0 = Math.min(x0, f[q]); x1 = Math.max(x1, f[q]); y0 = Math.min(y0, f[q + 1]); y1 = Math.max(y1, f[q + 1]); } j += 1 + m; }
  const m = epais + 2; [x0, y0] = [Math.max(0, Math.floor(x0 - m)), Math.max(0, Math.floor(y0 - m))]; [x1, y1] = [Math.min(width, Math.ceil(x1 + m)), Math.min(height, Math.ceil(y1 + m))];
  if (!(x1 > x0 && y1 > y0)) return;
  page ??= document.createElement('canvas').getContext('2d');
  if (page.canvas.width !== width || page.canvas.height !== height) Object.assign(page.canvas, { width, height });
  const chemin = (c, de, a) => { c.beginPath(); for (let j = de; j < a; j++) { const q = debuts[j], t = f[q]; if (j === de && t > 1 && q > k) { const p = debuts[j - 1]; c.moveTo(...(f[p] === 3 ? [f[p + 5], f[p + 6]] : [f[p + 1], f[p + 2]])); } if (t === 1) c.moveTo(f[q + 1], f[q + 2]); else if (t === 2) c.lineTo(f[q + 1], f[q + 2]); else if (t === 3) c.bezierCurveTo(f[q + 1], f[q + 2], f[q + 3], f[q + 4], f[q + 5], f[q + 6]); else c.closePath(); } };
  const a = (t) => { const u = t * (n - 1), j = Math.min(Math.floor(u), n - 2), x = g + 2 + 4 * j; return [0, 1, 2, 3].map((q) => f[x + q] + (f[x + 4 + q] - f[x + q]) * (u - j)); };
  const total = debuts.length, par = Math.max(1, Math.ceil(total / MORCEAUX));
  page.save(); page.beginPath(); page.rect(x0, y0, x1 - x0, y1 - y0); page.clip(); page.clearRect(x0, y0, x1 - x0, y1 - y0);
  page.lineCap = page.lineJoin = 'round'; page.lineWidth = epais + 1.5;
  for (let j = 0; j < total; j += par) {
    const [r, v, b, part] = a(Math.min(1, (j + par / 2) / total));
    chemin(page, j, Math.min(total, j + par));
    page.globalCompositeOperation = 'destination-out'; page.strokeStyle = '#000'; page.stroke();
    page.globalCompositeOperation = 'lighter'; page.strokeStyle = teinte(r, v, b, part * f[i + 4]); page.stroke();
  }
  chemin(page, 0, total);
  page.globalCompositeOperation = 'destination-in'; page.lineWidth = epais; page.lineCap = BOUTS[f[i + 9] & 3]; page.strokeStyle = '#000'; page.stroke();
  page.restore();
  ctx.drawImage(page.canvas, x0, y0, x1 - x0, y1 - y0, x0, y0, x1 - x0, y1 - y0);
}
/** Formes collées (rendu/mosaique.rs) : sur une page à part, leurs parts d'un même pixel s'ajoutent, et le fond ne passe plus entre elles. */
function mosaique(ctx, f, i, fin) {
  const { width, height } = ctx.canvas, x = Math.max(0, Math.floor(f[i + 2]) - 1), y = Math.max(0, Math.floor(f[i + 3]) - 1), l = Math.min(width, Math.ceil(f[i + 4]) + 1) - x, h = Math.min(height, Math.ceil(f[i + 5]) + 1) - y;
  if (!(l > 0 && h > 0)) return;
  page ??= document.createElement('canvas').getContext('2d');
  if (page.canvas.width !== width || page.canvas.height !== height) Object.assign(page.canvas, { width, height });
  page.clearRect(x, y, l, h);
  page.globalCompositeOperation = 'lighter';
  trace(page, f, i + TETE, fin - TETE);
  page.globalCompositeOperation = 'source-over';
  ctx.drawImage(page.canvas, x, y, l, h, x, y, l, h);
}
/** Trace la suite `f`, de `i` à `fin`. Une épaisseur de -1 ouvre une découpe (l'écran d'une loupe), -2 la ferme. */
function trace(ctx, f, i, fin, pixels) {
  ctx.miterLimit = 4;
  while (i < fin) {
    const suite = i + TETE + f[i + 10], epais = f[i];
    if (epais === -2) { ctx.restore(); i = suite; continue; }
    if (epais === -3) { carre(ctx, f, i); i = suite; continue; }
    if (epais === -4) { image(ctx, f, i, pixels); i = suite; continue; }
    if (epais === -5) { grains(ctx, f, i, suite); i = suite; continue; }
    if (epais === -6) { const apres = i + f[i + 1]; mosaique(ctx, f, i, apres); i = apres; continue; }
    let k = i + TETE, g = 0, lueur = 0, long = 0;
    if (f[k] === 5) { g = k; k += 15; if (f[k] === 7) k += 2 + 6 * f[k + 1]; }
    if (f[k] === 8) { long = k; k += 2 + 4 * f[k + 1]; }
    if (f[k] === 6) { lueur = k; k += 3; }
    const debut = k;
    ctx.beginPath();
    while (k < suite) {
      switch (f[k]) {
        case 1: ctx.moveTo(f[k + 1], f[k + 2]); k += 3; break;
        case 2: ctx.lineTo(f[k + 1], f[k + 2]); k += 3; break;
        case 3: ctx.bezierCurveTo(f[k + 1], f[k + 2], f[k + 3], f[k + 4], f[k + 5], f[k + 6]); k += 7; break;
        default: ctx.closePath(); k += 1;
      }
    }
    if (epais === -1) { ctx.save(); ctx.clip(); i = suite; continue; }
    const trait = epais > 0 ? encre(ctx, f, g, i + 1, f[i + 4], 5, 13) : null, fond = f[i + 8] > 0 ? encre(ctx, f, g, i + 5, f[i + 8], 8, 11) : null;
    if (lueur) halo(ctx, trait ?? fond, epais, f[lueur + 1], f[lueur + 2]);
    if (fond) { ctx.fillStyle = fond; ctx.fill(); }
    if (long && trait) { ruban(ctx, f, i, long, debut, suite); i = suite; continue; }
    if (trait) { ctx.lineWidth = epais; ctx.lineCap = BOUTS[f[i + 9] & 3]; ctx.lineJoin = COINS[f[i + 9] >> 2]; ctx.strokeStyle = trait; ctx.stroke(); }
    i = suite;
  }
}
/** Le décor (axes, courbes, textes) ne bouge pas : il est peint une fois à part, puis recopié d'un bloc. */
const DECOR_MIN = 900, DECOR_IMAGES = 3;

/** Les photos qu'une scène nomme : `ImageMobject("euler.webp")`, ou le même nom confié à une fonction de la scène. */
export const photosDe = (scene) => [...new Set([...scene.matchAll(/["']([\w./-]+\.(?:webp|png|jpe?g|avif))["']/gi)].map((x) => x[1]))];
const lues = new WeakMap(); // les photos déjà lues, oubliées avec la liste qui les nomme
/** Une photo prête pour le moteur : sa taille, et ses points en rouge, vert, bleu et opacité. `de` : son adresse, ou { l, h, pixels }. */
async function photo(de) {
  if (typeof de !== 'string') return { ...de, pixels: de.pixels ?? new Uint8Array(4 * de.l * de.h).fill(128) }; // sans ses points, sa place suffit à mesurer la scène
  const i = new Image(); i.crossOrigin = 'anonymous'; i.src = de; await i.decode();
  const c = Object.assign(document.createElement('canvas'), { width: i.naturalWidth, height: i.naturalHeight }).getContext('2d', { willReadFrequently: true });
  c.drawImage(i, 0, 0);
  return { l: c.canvas.width, h: c.canvas.height, pixels: c.getImageData(0, 0, c.canvas.width, c.canvas.height).data };
}
/** Lit une scène Manim. `photos` : { nom: adresse } des images que la scène peut montrer. Rend le film, ou jette une erreur avec `ligne` et `message`. */
export async function ouvrirManim(scene, { sombre = false, soin = false, photos, module = partage } = {}) {
  if (!module) throw new Error('Chargez d’abord le moteur Manim.');
  const noms = photos ? photosDe(scene).filter((n) => photos[n]) : [], deja = noms.length ? (lues.get(photos) ?? lues.set(photos, new Map()).get(photos)) : null;
  for (const n of noms) if (!deja.has(n)) { const p = photo(photos[n]); deja.set(n, p); p.catch(() => deja.delete(n)); }
  const [{ exports }, ...images] = await Promise.all([WebAssembly.instantiate(await module, {}), ...noms.map((n) => deja.get(n).catch(() => { throw new Error(`La photo « ${n} » ne se charge pas.`); }))]);
  return lireManim(exports, scene, { sombre, soin, photos: Object.fromEntries(noms.map((n, k) => [n, images[k]])) });
}
/** La même lecture dans une instance déjà prête, sans attente (contrôle d'une fiche). Une instance ne tient qu'un film. */
export function lireManim(exports, scene, { sombre = false, soin = false, photos = {} } = {}) {
  let e = exports;
  if (e.manim_version?.() !== 8) throw new Error('Version du moteur Manim incompatible.');
  const texte = () => { const t = new TextDecoder().decode(new Uint8Array(e.memory.buffer, e.out_ptr(), e.out_len())); e.out_free(); return t; };
  const octets = new TextEncoder().encode(scene);
  for (const [nom, { l, h, pixels }] of Object.entries(photos)) {
    const n = new TextEncoder().encode(nom), taille = n.length + pixels.length, p = e.alloc(taille);
    const m = new Uint8Array(e.memory.buffer, p, taille); m.set(n); m.set(pixels, n.length);
    const ok = e.manim_photo(p, taille, n.length, l, h);
    e.dealloc(p, taille);
    if (!ok) throw new Error(`La photo « ${nom} » est trop grande, ou incomplète.`);
  }
  const ouvre = (nuit) => {
    const p = e.alloc(octets.length);
    new Uint8Array(e.memory.buffer, p, octets.length).set(octets);
    const ok = e.manim_ouvre(p, octets.length, (nuit ? 1 : 0) + (soin ? 2 : 0));
    e.dealloc(p, octets.length);
    const lu = JSON.parse(texte());
    if (!ok) throw Object.assign(new Error(lu.message), { ligne: lu.ligne });
    return lu;
  };
  const lu = ouvre(sombre);
  const faute = () => { const f = JSON.parse(texte() || '{"message":"Image impossible."}'); return Object.assign(new Error(f.message), { ligne: f.ligne }); };
  const simule = !!e.manim_simule();
  let decor = null, peint = 0, stable = 0, vues = 0; // `peint` : ce que le décor contient de la suite
  const lisImage = () => {
    const fige = e.manim_fige();
    if (fige < peint) peint = 0;
    stable = vues++ && fige ? Math.min(stable, fige) : fige;
    if (!fige) vues = 0;
    return new Float32Array(e.memory.buffer, e.manim_flux(), e.manim_taille());
  };
  /** `ctx` : un contexte 2D, ou une surface de carte.js. `nu` : le fond ordinaire laisse voir la page ; un fond choisi par la scène reste peint. */
  function peins(ctx, f, nu) {
    const { width: l, height: h } = ctx.canvas, pixels = new Uint8Array(e.memory.buffer, e.manim_pixels(), e.manim_pixels_taille()), fond = e.manim_fond(), voir = nu && fond === (sombre ? 0 : 0xffffff);
    if (ctx.montre) { ctx.montre(e, voir ? -1 : fond); return; }
    const vide = (c) => { if (voir) c.clearRect(0, 0, l, h); else { c.fillStyle = css(fond); c.fillRect(0, 0, l, h); } };
    if (vues > DECOR_IMAGES && stable > peint + DECOR_MIN) {
      decor ??= document.createElement('canvas').getContext('2d');
      if (decor.canvas.width !== l || decor.canvas.height !== h) Object.assign(decor.canvas, { width: l, height: h });
      vide(decor);
      trace(decor, f, 0, stable, pixels);
      peint = stable;
    }
    if (vues > 8) { vues = 1; stable = Infinity; } // un décor plus grand peut s'installer plus tard
    if (peint) { ctx.globalCompositeOperation = 'copy'; ctx.drawImage(decor.canvas, 0, 0); ctx.globalCompositeOperation = 'source-over'; } else vide(ctx);
    trace(ctx, f, peint, f.length, pixels);
  }
  const film = {
    ...lu,
    /** Suite de nombres de l'image à `t` secondes ; valable jusqu'au prochain appel. */
    image(t, largeur) {
      if (!e) throw new Error('Cette scène est fermée.');
      if (!e.manim_pose(t, largeur)) throw faute();
      return lisImage();
    },
    /**
     * Prépare l'instant `t` pendant `ms` millisecondes au plus. Rend la part de calcul qui reste : 0 quand `dessine` répondra aussitôt.
     * Sauter loin dans une simulation demande de la rejouer jusque-là : la page reste libre entre deux appels.
     */
    approche(t, ms = 12) {
      if (!e) throw new Error('Cette scène est fermée.');
      if (!simule) return 0;
      const debut = performance.now();
      for (let cout = 2e6; ; cout *= 2) {
        const reste = e.manim_approche(t, cout), passe = performance.now() - debut;
        if (reste < 0) throw faute();
        // Le prochain essai doublera à peu près le temps déjà pris.
        if (!reste || 3 * passe > ms) return reste;
      }
    },
    /** Dessine l'instant `t` sur un canevas ou une surface de la carte graphique, à sa largeur. */
    dessine(ctx, t, nu = false) { peins(ctx, film.image(t, ctx.canvas.width), nu); },
    /** Dessine la scène telle que l'élève l'a réglée. */
    dessineReglee(ctx, nu = false) { if (!e.manim_pose_reglee(ctx.canvas.width)) throw faute(); peins(ctx, lisImage(), nu); },
    /** Règle : un nombre pour un curseur, une place dans l'image (0 à 1) pour un point. Dessine le résultat. */
    regle(ctx, k, x, y = 0, nu = false) { if (!e.manim_regle(k, x, y, ctx.canvas.width)) throw faute(); peins(ctx, lisImage(), nu); },
    /** Valeur présente de chaque réglage : [x, y]. */
    valeurs() { e.manim_valeurs(); const v = JSON.parse(texte()); return lu.reglages.map((_, i) => [v[2 * i], v[2 * i + 1]]); },
    /** De combien la page agrandit la toile (1 : pas du tout). Les étiquettes se réduisent d'autant. Vrai si l'image est à refaire. */
    agrandi: (k) => !!e?.manim_agrandi?.(k),
    /** Vrai si l'image est la même à ces deux instants. */
    repos: (a, b) => !!e.manim_repos(a, b),
    svg(t, largeur = 1280) { film.image(t, largeur); e.manim_svg(); return texte(); },
    /** L'instant `t` pour le papier : sur fond blanc, même si l'écran est sombre. */
    planche(t, largeur) {
      if (!sombre) return film.svg(t, largeur);
      ouvre(false);
      try { return film.svg(t, largeur); } finally { ouvre(true); }
    },
    ferme() { e?.manim_ferme(); e = null; },
  };
  return film;
}
