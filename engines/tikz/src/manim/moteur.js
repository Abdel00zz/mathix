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

const TETE = 11; // épaisseur, trait RVBA, fond RVBA, bouts ronds, taille de la suite
const css = (n) => `#${n.toString(16).padStart(6, '0')}`;
const teinte = (r, v, b, a) => (a >= 0.999 ? `rgb(${Math.round(r * 255)} ${Math.round(v * 255)} ${Math.round(b * 255)})` : `rgb(${Math.round(r * 255)} ${Math.round(v * 255)} ${Math.round(b * 255)} / ${a.toFixed(3)})`);
/** Couleur `c`, ou dégradé vers la couleur `c2` quand la suite en porte un en `g`. */
function encre(ctx, f, g, c, a, c2, parts) {
  if (!g) return teinte(f[c], f[c + 1], f[c + 2], a);
  const p = ctx.createLinearGradient(f[g + 1], f[g + 2], f[g + 3], f[g + 4]);
  p.addColorStop(0, teinte(f[c], f[c + 1], f[c + 2], parts ? a * f[g + 11] : a));
  p.addColorStop(1, teinte(f[g + c2], f[g + c2 + 1], f[g + c2 + 2], parts ? a * f[g + 12] : a));
  return p;
}
/** Halo : des traits de plus en plus fins et présents, comme dans rendu/svg.rs. */
const HALOS = 12;
function halo(ctx, couleur, epais, large, force) {
  ctx.strokeStyle = couleur; ctx.lineCap = 'round';
  for (let j = 0; j < HALOS; j++) { ctx.globalAlpha = 0.3 * force * ((j + 1) / HALOS) ** 2; ctx.lineWidth = epais + large * (1 - j / HALOS); ctx.stroke(); }
  ctx.globalAlpha = 1;
}
/** Trace la suite `f`, de `i` à `fin`. Une épaisseur de -1 ouvre une découpe (l'écran d'une loupe), -2 la ferme. */
function trace(ctx, f, i, fin) {
  ctx.lineJoin = 'round';
  while (i < fin) {
    const suite = i + TETE + f[i + 10], epais = f[i];
    if (epais === -2) { ctx.restore(); i = suite; continue; }
    let k = i + TETE, g = 0, lueur = 0;
    if (f[k] === 5) { g = k; k += 13; }
    if (f[k] === 6) { lueur = k; k += 3; }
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
    const trait = epais > 0 ? encre(ctx, f, g, i + 1, f[i + 4], 5, false) : null, fond = f[i + 8] > 0 ? encre(ctx, f, g, i + 5, f[i + 8], 8, true) : null;
    if (lueur) halo(ctx, trait ?? fond, epais, f[lueur + 1], f[lueur + 2]);
    if (fond) { ctx.fillStyle = fond; ctx.fill(); }
    if (trait) { ctx.lineWidth = epais; ctx.lineCap = f[i + 9] ? 'round' : 'butt'; ctx.strokeStyle = trait; ctx.stroke(); }
    i = suite;
  }
}
/** Le décor (axes, courbes, textes) ne bouge pas : il est peint une fois à part, puis recopié d'un bloc. */
const DECOR_MIN = 900, DECOR_IMAGES = 3;

/** Lit une scène Manim. Rend le film, ou jette une erreur avec `ligne` et `message`. */
export async function ouvrirManim(scene, { sombre = false, module = partage } = {}) {
  if (!module) throw new Error('Chargez d’abord le moteur Manim.');
  return lireManim((await WebAssembly.instantiate(await module, {})).exports, scene, { sombre });
}
/** La même lecture dans une instance déjà prête, sans attente (contrôle d'une fiche). Une instance ne tient qu'un film. */
export function lireManim(exports, scene, { sombre = false } = {}) {
  let e = exports;
  if (e.manim_version?.() !== 4) throw new Error('Version du moteur Manim incompatible.');
  const texte = () => { const t = new TextDecoder().decode(new Uint8Array(e.memory.buffer, e.out_ptr(), e.out_len())); e.out_free(); return t; };
  const octets = new TextEncoder().encode(scene);
  const ouvre = (nuit) => {
    const p = e.alloc(octets.length);
    new Uint8Array(e.memory.buffer, p, octets.length).set(octets);
    const ok = e.manim_ouvre(p, octets.length, nuit ? 1 : 0);
    e.dealloc(p, octets.length);
    const lu = JSON.parse(texte());
    if (!ok) throw Object.assign(new Error(lu.message), { ligne: lu.ligne });
    return lu;
  };
  const lu = ouvre(sombre);
  const faute = () => { const f = JSON.parse(texte() || '{"message":"Image impossible."}'); return Object.assign(new Error(f.message), { ligne: f.ligne }); };
  let decor = null, peint = 0, stable = 0, vues = 0; // `peint` : ce que le décor contient de la suite
  const lisImage = () => {
    const fige = e.manim_fige();
    if (fige < peint) peint = 0;
    stable = vues++ && fige ? Math.min(stable, fige) : fige;
    if (!fige) vues = 0;
    return new Float32Array(e.memory.buffer, e.manim_flux(), e.manim_taille());
  };
  /** `nu` : le fond ordinaire laisse voir la page ; un fond choisi par la scène reste peint. */
  function peins(ctx, f, nu) {
    const { width: l, height: h } = ctx.canvas, fond = e.manim_fond();
    const vide = (c) => { if (nu && fond === (sombre ? 0 : 0xffffff)) c.clearRect(0, 0, l, h); else { c.fillStyle = css(fond); c.fillRect(0, 0, l, h); } };
    if (vues > DECOR_IMAGES && stable > peint + DECOR_MIN) {
      decor ??= document.createElement('canvas').getContext('2d');
      if (decor.canvas.width !== l || decor.canvas.height !== h) Object.assign(decor.canvas, { width: l, height: h });
      vide(decor);
      trace(decor, f, 0, stable);
      peint = stable;
    }
    if (vues > 8) { vues = 1; stable = Infinity; } // un décor plus grand peut s'installer plus tard
    if (peint) { ctx.globalCompositeOperation = 'copy'; ctx.drawImage(decor.canvas, 0, 0); ctx.globalCompositeOperation = 'source-over'; } else vide(ctx);
    trace(ctx, f, peint, f.length);
  }
  const film = {
    ...lu,
    /** Suite de nombres de l'image à `t` secondes ; valable jusqu'au prochain appel. */
    image(t, largeur) {
      if (!e) throw new Error('Cette scène est fermée.');
      if (!e.manim_pose(t, largeur)) throw faute();
      return lisImage();
    },
    /** Dessine l'instant `t` sur un canevas, à sa largeur. */
    dessine(ctx, t, nu = false) { peins(ctx, film.image(t, ctx.canvas.width), nu); },
    /** Dessine la scène telle que l'élève l'a réglée. */
    dessineReglee(ctx, nu = false) { if (!e.manim_pose_reglee(ctx.canvas.width)) throw faute(); peins(ctx, lisImage(), nu); },
    /** Règle : un nombre pour un curseur, une place dans l'image (0 à 1) pour un point. Dessine le résultat. */
    regle(ctx, k, x, y = 0, nu = false) { if (!e.manim_regle(k, x, y, ctx.canvas.width)) throw faute(); peins(ctx, lisImage(), nu); },
    /** Valeur présente de chaque réglage : [x, y]. */
    valeurs() { e.manim_valeurs(); const v = JSON.parse(texte()); return lu.reglages.map((_, i) => [v[2 * i], v[2 * i + 1]]); },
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
