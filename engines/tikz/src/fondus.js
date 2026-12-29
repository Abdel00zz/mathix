/* Les fondus de la bibliothèque fadings : \tikzfading, tikzfadingfrompicture, « path fading », « scope fading ».
   Un fondu devient un masque SVG : blanc, on voit l'objet ; noir ou vide, on ne le voit pas.
   Méthodes de l'interprète (voir interprete.js), `this` est l'interprète. */
import { ID, f2, unionBoite } from './geometrie.js';
import { palette, NATIVES } from './couleurs.js';
import { options } from './lecture.js';

const TONS = palette('clair', { ...NATIVES, transparent: '#000000', pgftransparent: '#000000' });
const COTE = 1.7639; /* 50 bp en cm : la part d'un fondu qui couvre la boîte de l'objet */
/* Ceux que la bibliothèque fournit : le côté nommé est celui qui s'efface. */
const FOURNIS = { east: 'left color=transparent!0,right color=transparent!100', west: 'left color=transparent!100,right color=transparent!0', north: 'bottom color=transparent!0,top color=transparent!100', south: 'bottom color=transparent!100,top color=transparent!0', 'circle with fuzzy edge 10 percent': '§bord=.8', 'circle with fuzzy edge 15 percent': '§bord=.7', 'circle with fuzzy edge 20 percent': '§bord=.6', 'fuzzy ring 15 percent': '§anneau=.7' };
const blanc = o => ({ 'stop-color': '#ffffff', 'stop-opacity': +Math.max(0, Math.min(1, o)).toFixed(4) });

export class Fondus {
  /** La visibilité d'une couleur de fondu : transparent!0 → 1, transparent!100 → 0. */
  visible(c, env) { const m = /rgb\((\d+),(\d+),(\d+)\)/.exec(TONS.couleur(c.includes('\\') ? this.subst(c, env) : c) || ''); return m ? (0.2126 * m[1] + 0.7152 * m[2] + 0.0722 * m[3]) / 255 : 1; }
  definisFondu(c, env) {
    const O = options(c.o || ''), nom = c.n ?? (O.find(q => q[0] === 'name') || [])[1]; if (!nom || nom === true) return;
    const q = c.n !== undefined && /\\pgfuseshading\s*\{([^}]*)\}/.exec(c.v);
    this.ecrisVar(env, '§fondu ' + this.subst(nom, env).trim(), q ? { nuance: q[1].trim() } : c.corps ? { image: c } : { o: O.filter(z => z[0] !== 'name') });
  }
  /** Les paliers [place, visibilité] d'un dégradé, et son genre : 'l', 't' ou 'i'. */
  paliers(F, env) {
    if (F.nuance) { const q = env.lire('§nuance ' + F.nuance); if (!q) return null; const L = q.l.map(([t, c]) => [t * 28.4528 / 25, this.visible(c, env)]); return q.genre === 'h' || q.genre === 'v' ? { g: q.genre === 'h' ? 'l' : 'b', L: L.map(([t, v]) => [t - 0.5, v]) } : { g: 'i', L }; }
    const O = Object.fromEntries(F.o), v = (...K) => { for (const k of K) if (O[k] !== undefined) return O[k] === true ? 1 : this.visible(O[k], env); return undefined; }, m = v('middle color');
    if (O['§bord']) return { g: 'i', L: [[0, 1], [+O['§bord'], 1], [1, 0]] }; if (O['§anneau']) return { g: 'i', L: [[+O['§anneau'], 0], [(1 + +O['§anneau']) / 2, 1], [1, 0]] };
    const suite = (g, a, b) => ({ g, L: [[0, a ?? 1], ...(m === undefined ? [] : [[0.5, m]]), [1, b ?? 1]] });
    if ('inner color' in O || 'outer color' in O) return suite('i', v('inner color'), v('outer color'));
    if ('top color' in O || 'bottom color' in O) return suite('t', v('top color'), v('bottom color'));
    return suite('l', v('left color'), v('right color'));
  }
  /** Passe les éléments G (de boîte B, en px) dans le fondu f. */
  masque(G, B, f, env) {
    const F = env.lire('§fondu ' + f.nom) || (FOURNIS[f.nom] ? { o: options(FOURNIS[f.nom]) } : null); if (!F) { this.ignores.add(`fondu ${f.nom}`); return G; }
    if (!B || !G.length) return G;
    const k = this.k, c = [(B[0] + B[2]) / 2, (B[1] + B[3]) / 2], u = COTE * k / 2, [zx, zy] = f.libre ? [1, 1] : [(B[2] - B[0]) / 2 / u || 1e-3, (B[3] - B[1]) / 2 / u || 1e-3], [a, b, p, q, x, y] = f.m || ID;
    const M = `translate(${f2(c[0] + x * k)} ${f2(c[1] - y * k)}) matrix(${[a, -b, -p, q, 0, 0].map(v => +v.toFixed(5)).join(' ')}) scale(${+zx.toFixed(5)} ${+zy.toFixed(5)})`;
    let e;
    if (F.image) {
      const pal = this.pal, r = (() => { this.pal = TONS; try { return this.isole(() => this.bloc(F.image.corps, { m: ID, x: [1, 0], y: [0, 1], z: [-0.385, -0.385], s: { ...this.e0.s, col: TONS.couleur('black') }, n: {}, niv: 0, ax: null }, env.enfant())); } finally { this.pal = pal; } })(), b0 = r.b || [0, 0, 0, 0];
      this.sortie.defs.push(...r.defs); e = [{ t: 'g', a: { transform: `translate(${f2(-(b0[0] + b0[2]) / 2)} ${f2(-(b0[1] + b0[3]) / 2)})` }, e: [...r.fond, ...r.g] }];
    } else {
      const P = this.paliers(F, env); if (!P) { this.ignores.add(`fondu ${f.nom}`); return G; }
      const S = (P.g === 'b' ? P.L.map(([t, v]) => [1 - t, v]).reverse() : P.L).map(([t, v]) => ({ t: 'stop', a: { offset: +Math.max(0, Math.min(1, t)).toFixed(4), ...blanc(v) } })), z = f2(u);
      const id = this.def('fondu' + JSON.stringify([P, z]), id => (P.g === 'i' ? { t: 'radialGradient', a: { id, gradientUnits: 'userSpaceOnUse', cx: 0, cy: 0, r: z }, e: S } : { t: 'linearGradient', a: { id, gradientUnits: 'userSpaceOnUse', x1: P.g === 'l' ? -z : 0, x2: P.g === 'l' ? z : 0, y1: P.g === 'l' ? 0 : -z, y2: P.g === 'l' ? 0 : z }, e: S }));
      e = [{ t: 'rect', a: { x: -40 * z, y: -40 * z, width: 80 * z, height: 80 * z, fill: id } }];
    }
    const m = 4, id = this.def('masque' + JSON.stringify([f.nom, M, B, e]), id => ({ t: 'mask', a: { id, maskUnits: 'userSpaceOnUse', x: f2(B[0] - m), y: f2(B[1] - m), width: f2(B[2] - B[0] + 2 * m), height: f2(B[3] - B[1] + 2 * m) }, e: [{ t: 'g', a: { transform: M }, e }] }));
    return [{ t: 'g', a: { mask: id }, e: G }];
  }
  /** Dessine avec `dessin`, puis passe le résultat dans le fondu. `boite` : la boîte du chemin seul, au besoin. */
  avecFondu(f, env, dessin, boite) {
    const r = this.isole(dessin), s = this.sortie; if (boite) boite = this.isole(boite).b;
    s.g.push(...this.masque([...r.fond, ...r.g], boite || r.b, f, env)); s.defs.push(...r.defs); s.et.push(...r.et); s.b = unionBoite(s.b, r.b); if (r.cadre) s.cadre = r.cadre;
  }
}
