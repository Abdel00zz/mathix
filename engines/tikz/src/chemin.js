import { PT, ap, lin, comp, inv, tr, mel, dist, angle, bez, f2, arcs, metre } from './geometrie.js';
import { possede, POSITIONS } from './etat.js';
import { compile, porteUnite, ErreurTikz, DEG } from './expression.js';
import { programme, chemin, options, coupe, nu, coordonnee, liste as decoupeListe } from './lecture.js';
import { echantillonne } from './echantillons.js';
import { contourSvg, lindenmayer } from './complements.js';
import { coeurPret, lisse } from './coeur.js';

/* Sous vingt points, une ligne brisée est voulue : polygone, pas d'un calcul. */
const X_ASSEZ = L => L.length >= 20;

export class Chemin {
  constructor(it, e, env, cmd, depart) {
    this.it = it; this.e = { ...e, n: { ...e.n } }; this.env = env; this.cmd = cmd; this.S = []; this.sp = null; this.cu = depart || ap(e.m, [0, 0]); this.cuN = null; this.f = null; this.N = []; this.fils = []; this.dernier = null; this.aretes = []; this.finV = null;
    it.envC = env;
  }
  nouv(p, q) { this.sp = { p0: p, g: [], n0: q || null }; this.S.push(this.sp); this.cu = p; this.cuN = q || null; }
  seg(x) { if (!this.sp) this.nouv(this.cu); this.sp.g.push(x); this.cu = x.p; }
  cible(a, env) {
    if (a === 'cycle') return { p: this.sp ? this.sp.p0 : this.cu, cycle: true };
    if (!a.rel) return this.it.coord(a.c, this.e, env);
    const b = this.cu, q = this.it.coord(a.c, { ...this.e, m: [...this.e.m.slice(0, 4), 0, 0] }, env).p;
    return { p: [b[0] + q[0], b[1] + q[1]], garde: a.rel === 1 };
  }
  /** Relie le point courant à q, en s'arrêtant au bord des nœuds. */
  droite(q) {
    const it = this.it, A = this.cuN, a = A ? it.bord(A, q.q ? q.q.p : q.p) : this.cu, b = q.q ? it.bord(q.q, A ? A.p : this.cu) : q.p;
    if (A) { if (this.sp && !this.sp.g.length) this.sp.p0 = a; else this.nouv(a); }
    this.seg({ p: b });
    if (q.q) this.cu = q.q.p;
    this.cuN = q.q || null;
    this.f = t => mel(a, b, t); this.finV = q.q ? null : b;
  }
  courbe(c1, c2, b, q) { const a = this.cu; this.seg({ c1, c2, p: b }); if (q) { this.cu = q.p; } this.cuN = q || null; this.f = t => bez(a, c1, c2, b, t); }
  places(n, env, defaut = 0.5) { for (const x of n) this.etiquette(x, env, defaut); }
  /** Nœud posé sur le dernier tronçon (défaut) ou au point courant. */
  etiquette(x, env, defaut) {
    const it = this.it, f = it.etatNoeud(this.e, x.o, env), nom = x.nom ? it.subst(x.nom, env).trim() : null;
    let p, inc = null;
    const at = x.at || (f.n.at ? coordonnee(f.n.at.trim().replace(/^\(|\)$/g, '')) : null);
    if (at) p = it.coord(at, this.e, env).p;
    else if (this.f && (f.n.t !== undefined || defaut !== null)) { const t = f.n.t ?? defaut; p = this.f(t); if (f.n.inc) { const a = this.f(Math.max(0, t - 0.01)), b = this.f(Math.min(1, t + 0.01)); inc = angle(a, b); } } else p = this.cu;
    if ((f.n.auto || f.n.swap) && this.f && !at && !f.n.pos && !f.n.anc && !x.coord) { /* auto : l'étiquette se range à gauche du trait, swap à droite */
      const t = f.n.t ?? defaut ?? 1, a = this.f(Math.max(0, t - 0.01)), b = this.f(Math.min(1, t + 0.01)), L = dist(a, b) || 1, q = (f.n.auto || 1) * (f.n.swap ? -1 : 1); f.n.vers = [(-(b[1] - a[1]) / L) * q, ((b[0] - a[0]) / L) * q];
    }
    const N = { nom, tx: it.texte(f.n.contenu || x.tx || '', env), p, f, inc, coord: x.coord, boite: x.boite };
    if (x.coord && nom && x.at && x.at.t === 'xy' && x.at.z) it.ecrisPoint('§3' + nom, [x.at.x, x.at.y, x.at.z].map(z => compile(z)(env))); /* point de l'espace : utilisable dans une section */
    if (x.coord) { const q = { p: f.n.dec ? [p[0] + f.n.dec[0], p[1] + f.n.dec[1]] : p, b: null }; it.nomme(N, f.n, q); if (f.n.labs || f.n.lib) this.N.push({ ...N, tx: '', coord: false, seulLabel: true, q }); return N; }
    this.N.push(N);
    return N;
  }
  poseTout() {
    const it = this.it;
    for (const N of this.N) { if (N.fait) continue; N.fait = true; if (N.seulLabel) { const q = { p: N.q.p, b: { w: 0, h: 0, f: 'rectangle' } }; (N.f.n.labs || []).forEach(l => it.label(l, q, N.f, this.env)); if (N.f.n.lib) it.label((N.f.n.libo ? N.f.n.libo.split(',')[0] : 'above') + ':' + N.f.n.lib, q, N.f, this.env); } else N.q = it.noeud(N, this.env) || it.pts.get(N.nom); }
  }
  /* Un nœud nommé peut servir plus loin dans le même chemin : on le mesure tout de suite. */
  noeudImmediat(x, env, defaut) {
    const N = this.etiquette(x, env, defaut);
    if (N.coord) return N;
    const it = this.it, r = it.isole(() => { N.q = it.noeud(N, env); });
    N.fait = true; N.r = r;
    return N;
  }
  execute(ops, env) {
    const it = this.it;
    for (const o of ops) {
      it.compte();
      if (this.fils.length && o.op !== 'enfant' && o.op !== 'opt') this.enfants();
      switch (o.op) {
        case 'opt': { const e = this.e, r = it.applique(o.o, e, env); this.e = r; if (r.n.np && !e.n.np) this.nomChemin = r.n.np; break; }
        case 'va': { const q = this.cible(o, env); this.nouv(q.p, q.q); if (q.garde) this.sp.relatif = true; this.f = null; break; }
        case 'ligne': { const g = this.cu, gn = this.cuN, q = this.cible(o.a, env); this.droite(q); if (q.cycle) { this.sp.ferme = 1; } this.places(o.n, env); if (q.garde) { this.cu = g; this.cuN = gn; } break; }
        case 'equerre': {
          const q = this.cible(o.a, env), a = this.cu, c = o.s === '|-' ? [a[0], q.p[1]] : [q.p[0], a[1]], A = this.cuN;
          this.droite({ p: c }); const deb = this.sp.g.length > 1 ? null : this.sp.p0, d1 = deb || (A ? it.bord(A, c) : a);
          this.droite(q); const fin = this.sp.g[this.sp.g.length - 1].p; this.f = t => (t < 0.5 ? mel(d1, c, t * 2) : mel(c, fin, t * 2 - 1)); if (q.cycle) this.sp.ferme = 1; this.places(o.n, env); break;
        }
        case 'bezier': {
          const c1 = this.cible(o.c1, env).p; let q = o.a === 'cycle' ? this.cible('cycle', env) : null;
          if (!q) { q = this.cible(o.a, env); }
          const c2 = o.c2.rel ? [q.p[0] + this.vecteur(o.c2, env)[0], q.p[1] + this.vecteur(o.c2, env)[1]] : this.cible(o.c2, env).p;
          if (this.cuN) { const a = it.bord(this.cuN, c1); if (this.sp && !this.sp.g.length) this.sp.p0 = a; else this.nouv(a); this.cu = a; }
          this.courbe(c1, c2, q.q ? it.bord(q.q, c2) : q.p, q.q); if (q.cycle) this.sp.ferme = 1; this.places(o.n, env); break;
        }
        case 'to': this.vers(o, env); break;
        case 'arete': { /* edge : chemin séparé, avec ses propres options */
          const C = new Chemin(it, it.applique(o.o, { ...this.e, n: {}, s: { ...this.e.s } }, env), env, 'draw');
          C.nouv(this.dernier ? this.dernier.p : this.cu, this.dernier || this.cuN); C.vers({ o: o.o, a: o.a, n: o.n }, env); this.aretes.push(C); break;
        }
        case 'rectangle': {
          const a = this.cu, q = this.cible(o.a, env).p, M = inv([this.e.m[0], this.e.m[1], this.e.m[2], this.e.m[3], 0, 0]), d = lin(M, [q[0] - a[0], q[1] - a[1]]), P = (x, y) => { const v = lin(this.e.m, [x, y]); return [a[0] + v[0], a[1] + v[1]]; };
          if (!this.sp || this.sp.g.length) this.nouv(a);
          [P(d[0], 0), q, P(0, d[1]), a].forEach(p => this.seg({ p })); this.sp.ferme = 1; this.nouv(q); this.f = t => mel(a, q, t); break;
        }
        case 'ellipse': {
          let rx = o.rx, ry = o.ry;
          if (o.o !== undefined) { const n = it.applique(o.o, this.e, env).n; rx = n.rx ?? n.r; ry = n.ry ?? n.r; if (rx === undefined) throw new ErreurTikz('Rayon attendu après circle'); }
          else if (rx === undefined) throw new ErreurTikz('Rayon attendu après circle');
          const [U, V] = this.rayons(rx, ry ?? rx, env), c = this.cu, T = p => [c[0] + p[0], c[1] + p[1]];
          this.nouv(T(U));
          // Un point en unités typographiques, distinct d'un disque géométrique.
          if (this.cmd === 'fill' && ry == null && /^\d*\.?\d+pt$/.test(rx) && parseFloat(rx) >= 1 && parseFloat(rx) <= 3.5) this.sp.pastille = true;
          arcs(U, V, 0, 360).forEach(z => this.seg({ c1: T(z.c1), c2: T(z.c2), p: T(z.p) })); this.sp.ferme = 1; this.nouv(c); this.f = t => { const a = t * 2 * Math.PI; return T([U[0] * Math.cos(a) + V[0] * Math.sin(a), U[1] * Math.cos(a) + V[1] * Math.sin(a)]); }; break;
        }
        case 'arc': {
          let a, b, rx = o.rx, ry = o.ry;
          if (o.o !== undefined) { const n = it.applique(o.o, this.e, env).n; a = n.a0 ?? 0; b = n.a1 ?? a + (n.da || 0); if (n.a0 === undefined && n.da !== undefined) a = n.a1 - n.da; rx = n.rx ?? n.r; ry = n.ry ?? n.r; if (rx === undefined) throw new ErreurTikz('Rayon attendu dans arc'); } else { a = compile(o.a)(env); b = compile(o.b)(env); }
          const [U, V] = this.rayons(rx, ry ?? rx, env), P = t => [U[0] * Math.cos(t * DEG) + V[0] * Math.sin(t * DEG), U[1] * Math.cos(t * DEG) + V[1] * Math.sin(t * DEG)], c0 = this.cu, d = P(a), T = p => [c0[0] + p[0] - d[0], c0[1] + p[1] - d[1]];
          if (!this.sp) this.nouv(c0);
          arcs(U, V, a, b).forEach(z => this.seg({ c1: T(z.c1), c2: T(z.c2), p: T(z.p) })); this.cuN = null; this.f = t => T(P(a + (b - a) * t)); break;
        }
        case 'grille': {
          const n = { ...this.e.n, ...it.applique(o.o, this.e, env).n }, B = comp(this.e.m, [this.e.x[0], this.e.x[1], this.e.y[0], this.e.y[1], 0, 0]), I = inv(B), a = ap(I, this.cu), q = ap(I, this.cible(o.a, env).p), pas = (x, u) => { const s = x ?? n.pas ?? '1', v = compile(s)(env); return porteUnite(s, env) ? v / (Math.hypot(u[0], u[1]) || 1) : v; }, px = pas(n.pasx, this.e.x), py = pas(n.pasy, this.e.y), x0 = Math.min(a[0], q[0]), x1 = Math.max(a[0], q[0]), y0 = Math.min(a[1], q[1]), y1 = Math.max(a[1], q[1]);
          if (!(px > 0) || !(py > 0) || (x1 - x0) / px + (y1 - y0) / py > 4000) throw new ErreurTikz('Pas de grille trop petit.');
          for (let i = Math.ceil(x0 / px - 1e-6); i * px <= x1 + 1e-6; i++) { this.nouv(ap(B, [i * px, y0])); this.seg({ p: ap(B, [i * px, y1]) }); }
          for (let i = Math.ceil(y0 / py - 1e-6); i * py <= y1 + 1e-6; i++) { this.nouv(ap(B, [x0, i * py])); this.seg({ p: ap(B, [x1, i * py]) }); }
          this.sp = null; this.cu = ap(B, q); break;
        }
        case 'plot': this.plot(o, env); break;
        case 'svg': { const M = this.e.m, c0 = this.cu; for (const q of contourSvg(o.d)) { const T = p => { const v = lin(M, [p[0] * PT, p[1] * PT]); return [c0[0] + v[0], c0[1] + v[1]]; }; this.nouv(T(q.p0)); for (const z of q.g) this.seg(z.c1 ? { c1: T(z.c1), c2: T(z.c2), p: T(z.p) } : { p: T(z.p) }); if (q.ferme) this.sp.ferme = 1; } break; }
        case 'lsysteme': { const c0 = this.cu, M = this.e.m; for (const L of lindenmayer(it, (this.e.lsys || '') + (o.o ? ',' + o.o : ''), env)) { const T = p => { const v = lin(M, p); return [c0[0] + v[0], c0[1] + v[1]]; }; this.nouv(T(L[0])); for (const p of L.slice(1)) this.seg({ p: T(p) }); } break; }
        case 'parabole': {
          const a = this.cu, q = this.cible(o.a, env).p, O = options(o.o), nom = O.map(x => x[0]);
          let b = o.b ? this.cible(o.b, env).p : nom.includes('bend at end') ? q : a; const h = O.find(x => x[0] === 'parabola height'), bp = O.find(x => x[0] === 'bend pos'); if (h) b = [a[0] + (q[0] - a[0]) * (bp ? +bp[1] : 0.5), a[1] + it.lon(h[1], env)];
          const branche = (s, e) => { const y = x => s[1] + (e[1] - s[1]) * ((x - s[0]) / (e[0] - s[0] || 1e-9)) ** 2, X = s[0] + (e[0] - s[0]) / 2; return { c: [X, s[1]], y }; };
          const quad = (p, c, r) => ({ c1: mel(p, c, 2 / 3), c2: mel(r, c, 2 / 3), p: r });
          if (!this.sp) this.nouv(a);
          if (dist(a, b) > 1e-9) this.seg(quad(a, branche(b, a).c, b)); if (dist(b, q) > 1e-9) this.seg(quad(b, branche(b, q).c, q));
          this.f = t => { const x = a[0] + (q[0] - a[0]) * t, s = b, e = (x - b[0]) * (q[0] - b[0]) > 0 ? q : a; return [x, branche(s, e).y(x)]; }; break;
        }
        case 'sinus': { const a = this.cu, q = this.cible(o.a, env).p, dx = q[0] - a[0], dy = q[1] - a[1]; if (o.cos) this.courbe([a[0] + 0.3642124 * dx, a[1]], [a[0] + 0.6735 * dx, a[1] + 0.4877 * dy], q); else this.courbe([a[0] + 0.3265 * dx, a[1] + 0.5123 * dy], [a[0] + 0.6357876 * dx, a[1] + dy], q); break; }
        case 'noeud': {
          const seul = !this.S.length || (this.S.length && !this.sp), N = this.noeudImmediat(o, env, this.f && o.coord ? 1 : null);
          if (N.coord) { break; }
          if (N.q) this.dernier = N.q;
          if (seul || (!this.f && this.sp && !this.sp.g.length)) this.parent = N.q;
          break;
        }
        case 'pic': this.pic(o, env); break;
        case 'pour': it.boucle++; try { it.pour(o, env, w => this.execute(o.corps, w)); } finally { it.boucle--; } break;
        case 'macro': { const v = env.lire(o.n); if (v === undefined) throw new ErreurTikz(`Commande inconnue dans un chemin : \\${o.n}`); this.execute(chemin(String(v)), env); break; }
        case 'soit': {
          env = env.enfant(); this.env = env; it.envC = env;
          for (const d of o.def) {
            if (d.pt) { const M = inv(this.e.m), p = ap(M, it.coord(d.c, this.e, env).p), i = d.n.slice(4); env.v['letx' + i] = `(${p[0]}cm)`; env.v['lety' + i] = `(${p[1]}cm)`; env.v['letp' + i] = `${p[0]}cm,${p[1]}cm`; } else { const v = compile(d.v)(env); env.v[d.n] = porteUnite(d.v, env) ? `(${v}cm)` : v; }
          }
          break;
        }
        case 'ferme': if (this.sp) { this.sp.ferme = 1; this.cu = this.sp.p0; } break;
        case 'enfant': this.fils.push(o); break;
        case 'parent': this.lien = o; break;
        case 'decore': { const f = it.applique(o.o, { ...this.e, n: {} }, env), C = new Chemin(it, this.e, env, 'path', this.cu); C.execute(o.corps, env); const S = it.decore(C.S.filter(q => q.g.length), f.n.deco || {}, this.e); S.forEach(q => this.S.push(q)); this.cu = C.cu; break; }
        default: throw new ErreurTikz(`Opération inconnue : ${o.op}`);
      }
    }
  }
  vecteur(a, env) { return this.it.coord(a.c, { ...this.e, m: [...this.e.m.slice(0, 4), 0, 0] }, env).p; }
  /** Vecteurs demi-axes, transformés. */
  rayons(rx, ry, env) {
    const a = compile(rx)(env), b = compile(ry)(env), U = porteUnite(rx, env) ? [a, 0] : [a * this.e.x[0], a * this.e.x[1]], V = porteUnite(ry, env) ? [0, b] : [b * this.e.y[0], b * this.e.y[1]];
    return [lin(this.e.m, U), lin(this.e.m, V)];
  }
  vers(o, env) {
    const T = this.it.applique(o.o, { ...this.e, n: {} }, env).n.libs; if (T) o = { ...o, n: [...o.n, ...T.map(([tx, q]) => ({ o: `auto,inner sep=2.6pt,${nu(q || ' ').replace(/^'\s*/, 'swap,')}`, nom: null, at: null, tx }))] };
    const it = this.it, f = it.applique(o.o, { ...this.e, n: {} }, env).n, A = this.cuN, a = this.cu;
    if (f.boucle) {
      const d = { above: 90, below: -90, left: 180, right: 0 }[f.boucle] ?? 90, N = A || { p: a, b: { w: 1, h: 1, f: 'circle' } }, p = it.bord(N, [a[0] + Math.cos((d - 15) * DEG), a[1] + Math.sin((d - 15) * DEG)]), q = it.bord(N, [a[0] + Math.cos((d + 15) * DEG), a[1] + Math.sin((d + 15) * DEG)]), L = 0.95 * (f.mou || 1), v = (t, z) => [z[0] + L * Math.cos(t * DEG), z[1] + L * Math.sin(t * DEG)];
      this.nouv(p); this.courbe(v(d - 15, p), v(d + 15, q), q); this.places(o.n.map(x => ({ ...x, o: `${possede(POSITIONS, f.boucle) ? f.boucle : 'above'},${x.o}` })), env); return;
    }
    const q = this.cible(o.a, env), b = q.p;
    if (f.pli === undefined && f.sort === undefined && f.entre === undefined) { this.droite(q); if (q.cycle) this.sp.ferme = 1; this.places(o.n, env); return; }
    const L = dist(a, b), dir = angle(a, b), rel = f.relatif ? dir : 0, ou = f.sort !== undefined ? f.sort + rel : dir + (f.pli || 0), en = f.entre !== undefined ? f.entre + rel : dir + 180 - (f.pli || 0);
    const pa = A ? it.bord(A, [a[0] + 99 * Math.cos(ou * DEG), a[1] + 99 * Math.sin(ou * DEG)]) : a, pb = q.q ? it.bord(q.q, [b[0] + 99 * Math.cos(en * DEG), b[1] + 99 * Math.sin(en * DEG)]) : b, k = 0.3915 * (A || q.q ? dist(pa, pb) : L) * (f.mou || 1);
    if (A) { if (this.sp && !this.sp.g.length) this.sp.p0 = pa; else this.nouv(pa); this.cu = pa; }
    this.courbe([pa[0] + k * Math.cos(ou * DEG), pa[1] + k * Math.sin(ou * DEG)], [pb[0] + k * Math.cos(en * DEG), pb[1] + k * Math.sin(en * DEG)], pb, q.q);
    if (q.cycle) this.sp.ferme = 1;
    this.places(o.n, env);
  }
  plot(o, env) {
    const it = this.it, f = it.applique(o.o, this.e, env), n = f.n;
    let L = [], fine = false;
    if (o.l) L = o.l.map(c => it.coord(c, this.e, env).p);
    else {
      const v = n.vari || 'x', w = env.enfant();
      let X;
      if (n.en) X = it.deplie(decoupeListe(it.subst(n.en, env)).l, env).map(z => (typeof z === 'number' ? z : compile(z)(env)));
      else { const [a, b] = coupe(n.dom || '-5:5', ':').map(z => compile(nu(z))(env)), N = Math.max(2, Math.min(4000, Math.round(n.ech_ || 25))); X = []; for (let i = 0; i < N; i++) X.push(a + ((b - a) * i) / (N - 1)); }
      it.compte(X.length);
      const f1 = x => { w.v[v] = Math.abs(x) < 1e-12 ? 0 : x; const p = it.coord(o.c, this.e, w).p; return isFinite(p[0]) && isFinite(p[1]) && Math.abs(p[1]) < 1e5 ? p : null; };
      L = n.en || n.smooth || n['smooth cycle'] || n['sharp cycle'] || n['only marks'] || n.ycomb || n.ybar || n['const plot'] || (n.marque && n.marque !== 'none') ? X.map(f1) : (fine = coeurPret(), echantillonne(X, f1, fine ? [1.5 * it.k, 1.5 * it.k] : [it.k, it.k]));
      it.compte(Math.max(0, L.length - X.length));
    }
    this.courbePoints(L, n, o.relie, fine && X_ASSEZ(L));
    const V = L.filter(Boolean);
    if (n.marque && n.marque !== 'none') this.marquage = [V, n, f];
    if (V.length) { const M = metre(V); this.f = t => M.en(t * M.total).p; }
    this.e = { ...this.e, n: { ...this.e.n } };
  }
  /** Un morceau de courbe sans coupure, en arcs de Bézier. Faux si le cœur n'est pas là. */
  arcs(L, relie, coin) {
    const k = this.it.k, r = lisse(L.map(p => [p[0] * k, p[1] * k]), coin); if (!r) return false;
    if (relie && this.sp) this.seg({ p: L[0] }); else this.nouv(L[0]);
    const v = p => [p[0] / k, p[1] / k], g = r.g.map(z => ({ c1: v(z.c1), c2: v(z.c2), p: v(z.p) })); g.at(-1).p = L.at(-1); g.forEach(z => this.seg(z)); return true;
  }
  courbePoints(L, n, relie, fine) {
    if (n['only marks']) return;
    const V = L.filter(Boolean);
    if (n.ycomb || n.ybar) { V.forEach(p => { const q = ap(inv(this.e.m), p), b = ap(this.e.m, [q[0], 0]); this.nouv(b); this.seg({ p }); }); return; }
    let deb = !relie;
    if (n.smooth && !n['smooth cycle'] && V.length >= 12 && V.length === L.length && this.arcs(V, relie, 50)) return;
    if (fine) {
      const M = [[]]; for (const p of L) if (p) M.at(-1).push(p); else if (M.at(-1).length) M.push([]);
      let r = relie; for (const m of M) { if (m.length < 2) continue; if (!this.arcs(m, r)) { if (r && this.sp) this.seg({ p: m[0] }); else this.nouv(m[0]); m.slice(1).forEach(p => this.seg({ p })); } r = false; }
      return;
    }
    if ((n.smooth || n['smooth cycle']) && V.length > 2 && V.length === L.length) {
      const cy = !!n['smooth cycle'], N = V.length, g = j => (cy ? V[(j + N) % N] : V[Math.max(0, Math.min(N - 1, j))]), u = (n.tension ?? 0.55) * 0.2775;
      if (relie && this.sp) this.seg({ p: V[0] }); else this.nouv(V[0]);
      for (let j = 0; j < (cy ? N : N - 1); j++) { const p = g(j - 1), q = g(j), r = g(j + 1), s = g(j + 2); this.seg({ c1: [q[0] + (r[0] - p[0]) * u, q[1] + (r[1] - p[1]) * u], c2: [r[0] - (s[0] - q[0]) * u, r[1] - (s[1] - q[1]) * u], p: r }); }
      if (cy) this.sp.ferme = 1;
      return;
    }
    let av = null;
    for (const p of L) { if (!p) { deb = true; av = null; continue; } if (deb) { this.nouv(p); deb = false; } else { if (n['const plot'] && av) this.seg({ p: [p[0], av[1]] }); this.seg({ p }); } av = p; }
    if (n['sharp cycle'] && this.sp) this.sp.ferme = 1;
  }
  pic(o, env) {
    const it = this.it, f = it.applique(o.o, { ...this.e, n: {}, s: { ...this.e.s, trait: null, fond: null, motif: null, fl: this.e.s.fl } }, env), c = it.subst(o.tx, env).trim(), m = /^(right )?angle\s*=\s*([\s\S]+)$/.exec(c);
    if (m) { this.sousPics = this.sousPics || []; this.sousPics.push(() => it.angle(m, f, env)); return; }
    const e = /^([^=]+?)(?:\s*=\s*([\s\S]+))?$/.exec(c), code = e && env.lire('/' + e[1].trim() + '§pic');
    if (!code) throw new ErreurTikz(`Dessin inconnu : ${c}`);
    const p = o.at ? it.coord(o.at, this.e, env).p : this.cu, g = { ...f, n: {}, s: { ...f.s, trait: null, fond: null }, m: comp(tr(p[0], p[1]), [f.m[0], f.m[1], f.m[2], f.m[3], 0, 0]) };
    this.sousPics = this.sousPics || []; this.sousPics.push(() => it.bloc(programme(code.replace(/#1/g, e[2] || env.lire('/' + e[1].trim() + '§pic§d') || '')), g, env.enfant()));
  }
  /* arbres : \node {A} child {…} child {…} */
  enfants() {
    const F = this.fils; if (!F.length) return; this.fils = [];
    const it = this.it, env = this.env, niv = (this.e.niv || 0) + 1, P = this.parent || this.dernier || { p: this.cu, b: null }, every = env.lire('/level ' + niv);
    let e = { ...this.e, niv, n: {} };
    if (every) e = it.applique(every, e, env);
    if (e.carte) { e = { ...e, carte: niv + 1, ld: niv === 1 ? 3.1 : 2.2, cy: null }; if (!this.e.cy) e.cy0 = 1; }
    const cy = this.e.cy;
    const ld = e.ld ?? 1.5, sd = e.sd ?? 1.5, dir = e.dir ?? -90, u = [Math.cos(dir * DEG), Math.sin(dir * DEG)], v = e.dirInv ? [u[1], -u[0]] : [-u[1], u[0]], N = F.length;
    F.forEach((c, i) => {
      const f = c.o ? it.applique(c.o, e, env) : e; if (/\bmissing\b/.test(c.o)) return;
      const ga = /\bgrow\s*=/.test(c.o || '') && e.carte ? f.dir : cy ? cy.a + cy.p * i * (cy.s ?? 360 / N) : e.carte ? (niv === 1 ? 90 - (360 * i) / N : dir + (i - (N - 1) / 2) * 55) : null; if (ga !== null) { const L = lin(this.e.m, [ld * Math.cos(ga * DEG), ld * Math.sin(ga * DEG)]); this.branche(c, { ...f, dir: ga, cy: null }, P, [P.p[0] + L[0], P.p[1] + L[1]], env); return; }
      const d = (i - (N - 1) / 2) * sd, l = lin(this.e.m, [u[0] * ld + v[0] * d, u[1] * ld + v[1] * d]), p = [P.p[0] + l[0], P.p[1] + l[1]];
      this.branche(c, f, P, p, env);
    });
  }
  /** Pose un enfant en p et son arête. */
  branche(c, f, P, p, env) {
    const it = this.it;
    {
      const C = new Chemin(it, f, env, 'path', p); C.execute(c.corps, env);
      const q = C.parent || C.dernier || { p, b: null }, o = C.lien, g = it.applique(o ? o.o : '', { ...f, n: {}, s: { ...f.s, trait: f.s.trait || f.s.col } }, env), ep = env.lire('/edge from parent'), h = ep ? it.applique(ep + (o && o.o ? ',' + o.o : ''), { ...f, n: {}, s: { ...f.s, trait: f.s.col } }, env) : g;
      const L = new Chemin(it, h, env, 'draw'); L.nouv(P.p, P.b ? P : null); L.droite({ p: q.p, q: q.b ? q : null }); if (o) L.places(o.n, env);
      if (f.carte) { L.e = { ...L.e, s: { ...L.e.s, trait: f.cc, ep: f.carte === 2 ? 5 : 3, op: 0.55, fl: null } }; }
      C.enfants(); this.aretes.push(L); this.aretes.push(C);
    }
  }
  termine() {
    const it = this.it, e = this.e;
    it.envC = this.env;
    const S = this.S.filter(q => q.g.length);
    if (e.n.np) it.ecrisPoint('§c' + e.n.np, { l: it.aplatit(S, 40) });
    if (this.cmd === 'useasboundingbox') { it.trace(S, { ...e, n: { ...e.n, cadre: true } }, 'path'); } else if (this.cmd === 'pattern') it.trace(S, e.s.motif ? e : { ...e, s: { ...e.s, motif: 'north east lines' } }, 'path');
    else it.trace(S, e, this.cmd);
    if (this.marquage) this.poseMarques(...this.marquage);
    for (const C of this.aretes) C.termine();
    if (this.sousPics) this.sousPics.forEach(f => f());
    for (const N of this.N) if (N.r) it.verse(N.r);
    this.poseTout();
  }
  poseMarques(V, n, f) {
    const it = this.it, r = n.mtaille ?? 2 * it.px, s = n.mopt ? it.applique(n.mopt, { ...f, n: {} }, this.env).s : f.s, c = s.trait && s.trait !== 'none' ? s.trait : s.col, w = f2(s.ep * it.px), fond = s.fond || c, op = s.op < 1 ? s.op : null;
    it.compte(V.length);
    for (const p of V) {
      const [x, y] = it.P(p); it.etend(x - r, y - r, x + r, y + r);
      if (n.marque === '*' ) it.ajoute('circle', { cx: f2(x), cy: f2(y), r: f2(r), fill: n.mopt ? fond : c, stroke: c, 'stroke-width': w, opacity: op });
      else if (n.marque === 'o') it.ajoute('circle', { cx: f2(x), cy: f2(y), r: f2(r), fill: 'none', stroke: c, 'stroke-width': w, opacity: op });
      else if (n.marque === 'square*' || n.marque === 'square') it.ajoute('rect', { x: f2(x - r * 0.88), y: f2(y - r * 0.88), width: f2(r * 1.76), height: f2(r * 1.76), fill: n.marque === 'square' ? 'none' : fond, stroke: c, 'stroke-width': w, opacity: op });
      else if (n.marque === '+' || n.marque === '|' || n.marque === '-') it.ajoute('path', { d: (n.marque !== '|' ? `M${f2(x - r)} ${f2(y)}h${f2(2 * r)}` : '') + (n.marque !== '-' ? `M${f2(x)} ${f2(y - r)}v${f2(2 * r)}` : ''), stroke: c, 'stroke-width': w, fill: 'none' });
      else if (n.marque.startsWith('triangle')) it.ajoute('path', { d: `M${f2(x)} ${f2(y - r)}L${f2(x + r * 0.87)} ${f2(y + r / 2)}L${f2(x - r * 0.87)} ${f2(y + r / 2)}Z`, fill: n.marque.endsWith('*') ? fond : 'none', stroke: c, 'stroke-width': w });
      else it.ajoute('path', { d: `M${f2(x - r * 0.75)} ${f2(y - r * 0.75)}l${f2(1.5 * r)} ${f2(1.5 * r)}M${f2(x - r * 0.75)} ${f2(y + r * 0.75)}l${f2(1.5 * r)} ${f2(-1.5 * r)}`, stroke: c, 'stroke-width': w, fill: 'none' });
    }
  }
}
