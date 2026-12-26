// Calligraphie des écrans d'attente : chaque lettre est découverte par le passage de la plume.
// Ce fichier tourne dans un fil à part : l'écriture reste fluide pendant que la page se prépare.
// Sans fil disponible, assets/js/qalam.js l'importe et dessine sur la page.
// Tracés : Bouazzi Maghribi (SIL OFL 1.1, assets/fonts/QALAM-LICENCE.txt).
import { formes, versets } from './qalam-traces.json';

const DUREE_MS = 2500; // tout le verset, quelle que soit sa longueur ; il reste une seconde pour le lire
const FIN_MS = 240; // ce qui reste, quand la page est prête
const POINT_MS = 420, VOYELLE_MS = 600; // en temps d'origine, comme `at` et `t` des tracés
const ENCRES = {
  clair: { encre: ['#174788', '#132f66', '#102452'], voyelle: ['#ae4727', '#cf6739', '#b65229'] },
  sombre: { encre: ['#dce8ff', '#c3d6fb', '#a5c0f0'], voyelle: ['#e2855a', '#f3a878', '#e59267'] },
};

/** Courbe cubic-bezier(x1, y1, x2, y2) de CSS, inversée par dichotomie. */
const courbe = (x1, y1, x2, y2) => (p) => {
  const b = (a, c, u) => 3 * a * u * (1 - u) ** 2 + 3 * c * u * u * (1 - u) + u ** 3;
  let bas = 0, haut = 1, u = p;
  for (let k = 0; k < 14; k++) {
    if (b(x1, x2, u) < p) bas = u; else haut = u;
    u = (bas + haut) / 2;
  }
  return b(y1, y2, u);
};
const plume = courbe(0.38, 0.05, 0.24, 1), pose = courbe(0.19, 0.78, 0.24, 1);
const chemins = [];
const chemin = (k) => (chemins[k] ??= new Path2D(formes[k]));

/**
 * Dessine `nom` sur `toile` (déjà à sa taille en pixels). `ecoule()` : temps depuis le début, en ms.
 * `fini()` est appelé quand la dernière goutte est posée. Rend `{ acheve, arrete }`.
 */
export function ecris(toile, { nom, sombre, calme }, ecoule, fini = () => {}) {
  const { v, i: items } = versets[nom];
  const { encre, voyelle } = ENCRES[sombre ? 'sombre' : 'clair'];
  const ctx = toile.getContext('2d');
  const { width: L, height: H } = toile;
  const page = () => {
    const c = typeof OffscreenCanvas === 'function' ? new OffscreenCanvas(L, H) : Object.assign(document.createElement('canvas'), { width: L, height: H });
    return c.getContext('2d');
  };
  const fond = page(), lettre = page();
  const e = L / v[2];
  const noir = ctx.createLinearGradient(0, -625, 135, 460);
  noir.addColorStop(0, encre[0]);
  noir.addColorStop(0.58, encre[1]);
  noir.addColorStop(1, encre[2]);
  const place = (c, [, sx, sy, x, y]) => {
    c.setTransform(e, 0, 0, e, -v[0] * e, -v[1] * e);
    c.transform(sx, 0, 0, sy, x, y);
  };
  const forme = (c, it) => {
    const [bx, by, bw, bh] = it[6];
    let teinte = noir;
    if (it[0] === 1) {
      teinte = c.createLinearGradient(bx, by + bh, bx + bw, by);
      teinte.addColorStop(0, voyelle[0]);
      teinte.addColorStop(1, voyelle[1]);
    }
    c.fillStyle = teinte;
    c.strokeStyle = it[0] === 1 ? voyelle[2] : noir;
    c.lineWidth = it[0] === 1 ? 7 : 14;
    c.lineJoin = 'round';
    c.fill(chemin(it[5]));
    c.stroke(chemin(it[5]));
  };
  const pose1 = (it) => { place(fond, it); forme(fond, it); };

  // Fond d'encre claire : la composition se lit tout de suite, la plume la remplit.
  if (!calme) {
    for (const it of items) { place(lettre, it); forme(lettre, it); }
    fond.globalAlpha = 0.24;
    fond.drawImage(lettre.canvas, 0, 0);
    fond.globalAlpha = 1;
  }

  const duree = (it) => (it[0] === 0 ? it[8] : it[0] === 1 ? VOYELLE_MS : POINT_MS);
  const total = Math.max(...items.map((it) => it[7] + duree(it)));
  let restants = [...items], acheve = null, arrete = false;
  const temps = () => {
    const t = ecoule();
    if (calme) return total;
    const normal = (t / DUREE_MS) * total;
    if (!acheve) return normal;
    return acheve.t0 + (total - acheve.t0) * Math.min(1, (t - acheve.a) / FIN_MS);
  };

  function image() {
    const t = temps();
    const encours = [];
    restants = restants.filter((it) => {
      if (t >= it[7] + duree(it)) { pose1(it); return false; }
      if (t > it[7]) encours.push(it);
      return true;
    });
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, L, H);
    ctx.drawImage(fond.canvas, 0, 0);
    for (const it of encours) {
      const p = (t - it[7]) / duree(it);
      const [bx, by, bw, bh] = it[6];
      if (it[0] === 0) {
        // La lettre entière, puis on ne garde que ce que la plume a déjà parcouru.
        lettre.setTransform(1, 0, 0, 1, 0, 0);
        lettre.globalCompositeOperation = 'source-over';
        lettre.clearRect(0, 0, L, H);
        place(lettre, it);
        forme(lettre, it);
        lettre.globalCompositeOperation = 'destination-in';
        lettre.lineCap = 'round';
        lettre.lineWidth = it[10];
        lettre.setLineDash([it[11] * plume(p), it[11] * 4]);
        lettre.stroke(chemin(it[9]));
        lettre.setLineDash([]);
        ctx.setTransform(1, 0, 0, 1, 0, 0);
        ctx.drawImage(lettre.canvas, 0, 0);
      } else {
        // Un point tombe, une voyelle se pose : ils tournent et grandissent autour de leur centre.
        const q = pose(p), r = 1 - q, x = bx + bw / 2, y = by + bh / 2, v1 = it[0] === 1;
        place(ctx, it);
        ctx.globalAlpha = Math.min(1, p / 0.55);
        ctx.translate(x + (v1 ? 25 * r : 0), y - (v1 ? 54 : 120) * r);
        if (v1) ctx.rotate(-0.157 * r);
        ctx.scale(1 - (v1 ? 0.46 : 0.6) * r, 1 - (v1 ? 0.46 : 0.6) * r);
        ctx.translate(-x, -y);
        forme(ctx, it);
        ctx.globalAlpha = 1;
      }
    }
    if (!restants.length) fini();
    return restants.length > 0;
  }
  const suivante = globalThis.requestAnimationFrame?.bind(globalThis) || ((f) => setTimeout(f, 16));
  const boucle = () => { if (!arrete && image()) suivante(boucle); };
  boucle();
  return {
    acheve() { acheve ??= { a: ecoule(), t0: temps() }; },
    arrete() { arrete = true; },
  };
}

if (typeof WorkerGlobalScope === 'function' && globalThis instanceof WorkerGlobalScope) {
  const scenes = new Map();
  onmessage = ({ data: { id, toile, debut, ordre, ...choix } }) => {
    if (toile) scenes.set(id, ecris(toile, choix, () => performance.timeOrigin + performance.now() - debut));
    else {
      scenes.get(id)?.[ordre]();
      if (ordre === 'arrete') scenes.delete(id);
    }
  };
  postMessage('pret');
}
