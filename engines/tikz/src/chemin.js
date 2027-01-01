import { PT, ap, lin, comp, inv, tr, mel, dist, angle, bez, f2, arcs } from './geometrie.js';
import { possede, POSITIONS, greffe } from './etat.js';
import { compile, porteUnite, ErreurTikz, DEG } from './expression.js';
import { suite, chemin, options, coupe, nu, coordonnee } from './lecture.js';
import { developpe } from './macros.js';
import { Traces } from './plots.js';
import { contourSvg, lindenmayer } from './complements.js';
import { dipole, demiDipole, dessineDipole, nommeDipole } from './circuits.js';

/* ce qui peut séparer « -- » de son point */
const SANS_POINT = new Set(['attend', 'va', 'ferme', 'pour', 'si', 'macro', 'groupe', 'opt', 'code', 'noeud']);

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
  /** « -- a », avec les nœuds posés sur le trait. */
  relie(a, n, env) { const g = this.cu, gn = this.cuN, q = this.cible(a, env); this.droite(q); if (q.cycle) this.sp.ferme = 1; this.places(n, env); if (q.garde) { this.cu = g; this.cuN = gn; } }
  /** Relie le point courant à q, en s'arrêtant au bord des nœuds. */
  droite(q) {
    const it = this.it, A = this.cuN, a = A ? it.bord(A, q.q ? q.q.p : q.p) : this.cu, b = q.q ? it.bord(q.q, A ? A.p : this.cu) : q.p;
    if (A) { if (this.sp && !this.sp.g.length) this.sp.p0 = a; else this.nouv(a); }
    this.seg({ p: b });
    if (q.q) this.cu = q.q.p;
    this.cuN = q.q || null;
    this.f = this.droit = t => mel(a, b, t); this.finV = q.q ? null : b;
  }
  courbe(c1, c2, b, q) { const a = this.cu; this.seg({ c1, c2, p: b }); if (q) { this.cu = q.p; } this.cuN = q || null; this.f = t => bez(a, c1, c2, b, t); }
  places(n, env, defaut = 0.5) { for (const x of n) this.etiquette(x, env, defaut); }
  /** Nœud posé sur le dernier tronçon (défaut) ou au point courant. */
  etiquette(x, env, defaut) {
    const it = this.it, f = it.etatNoeud(this.e, x.o, env), nom = x.nom ? it.subst(x.nom, env).trim() : null;
    let p, inc = null, trait = null;
    const at = x.at || (f.n.at ? coordonnee(f.n.at.trim().replace(/^\(|\)$/g, '')) : null);
    if (at) p = it.coord(at, this.e, env).p;
    else if (this.f && (f.n.t !== undefined || defaut !== null)) { const t = f.n.t ?? defaut; p = this.f(t); if (this.f === this.droit && t > 0.02 && t < 0.98) trait = [this.f(0), this.f(1)]; if (f.n.inc) { const a = this.f(Math.max(0, t - 0.01)), b = this.f(Math.min(1, t + 0.01)); inc = angle(a, b); } } else p = this.cu;
    if ((f.n.auto || f.n.swap) && this.f && !at && !f.n.pos && !f.n.anc && !x.coord) { /* auto : l'étiquette se range à gauche du trait, swap à droite */
      const t = f.n.t ?? defaut ?? 1, a = this.f(Math.max(0, t - 0.01)), b = this.f(Math.min(1, t + 0.01)), L = dist(a, b) || 1, q = (f.n.auto || 1) * (f.n.swap ? -1 : 1); f.n.vers = [(-(b[1] - a[1]) / L) * q, ((b[0] - a[0]) / L) * q];
    }
    const N = { nom, tx: it.texte(f.n.contenu || x.tx || '', env), p, f, inc, trait, coord: x.coord, boite: x.boite };
    if (!x.coord && !Number.isFinite(p[0] + p[1])) { it.nomme(N, f.n, { p, b: null }); return { ...N, coord: true }; } /* sans place, rien à écrire */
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
    const it = this.it, r = it.isole(() => { N.q = it.noeud(N, env); it.saisit(N.f, this.e); });
    N.fait = true; N.r = r;
    return N;
  }
  execute(ops, env) {
    const it = this.it;
    for (const o of ops) {
      it.compte();
      if (this.attente && !SANS_POINT.has(o.op)) throw new ErreurTikz('Coordonnée attendue après « -- »');
      if (this.fils.length && o.op !== 'enfant' && o.op !== 'opt') this.enfants();
      switch (o.op) {
        case 'opt': { const e = this.e, r = it.applique(o.o, e, env); if (r.n.insere) { const I = r.n.insere; this.e = { ...r, n: { ...r.n, insere: null } }; for (const x of I) this.execute(chemin(x), env); break; } this.e = r; if (r.n.np && !e.n.np) this.nomChemin = r.n.np; break; }
        case 'groupe': { const e = this.e; this.execute(o.ops, env); this.e = e; break; } // { [xscale=-1] … } : des options pour une partie du chemin
        case 'attend': this.attente = o.n; break; // « -- » dont le point vient d'un \foreach, ou du texte qui suit
        case 'va': if (this.attente) { const n = this.attente; this.attente = null; this.relie(o, n, env); break; } { const q = this.cible(o, env); this.nouv(q.p, q.q); if (q.garde) this.sp.relatif = true; this.f = null; break; }
        case 'ligne': this.relie(o.a, o.n, env); break;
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
          const tous = env.lire('/every edge'), propre = tous ? [tous, o.o].filter(z => z && z !== true).join(',') : o.o;
          const C = new Chemin(it, it.applique(propre, { ...this.e, n: {}, s: { ...this.e.s } }, env), env, 'draw');
          C.nouv(this.dernier ? this.dernier.p : this.cu, this.dernier || this.cuN); C.vers({ o: propre, a: o.a, n: o.n }, env); this.aretes.push(C); break;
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
          // Un point en unités typographiques, distinct d'un disque géométrique. Comme un trait, il garde sa taille quand la figure est agrandie.
          const point = ry == null && /^\d*\.?\d+pt$/.test(rx) && parseFloat(rx) >= 1 && parseFloat(rx) <= 3.5 && (this.cmd === 'fill' || this.cmd === 'filldraw' || !!this.e.s.fond);
          if (point) { const r = Math.hypot(U[0], U[1]) * it.k, m = Math.max(1.9, parseFloat(rx)) * it.px * 1.3; if (r > m) for (const z of [U, V]) { z[0] *= m / r; z[1] *= m / r; } }
          this.nouv(T(U));
          if (point && this.cmd === 'fill') this.sp.pastille = true;
          arcs(U, V, 0, 360).forEach(z => this.seg({ c1: T(z.c1), c2: T(z.c2), p: T(z.p) })); this.sp.ferme = 1; if (ry == null || ry === rx) this.sp.rond = Math.hypot(U[0], U[1]); this.nouv(c); this.f = t => { const a = t * 2 * Math.PI; return T([U[0] * Math.cos(a) + V[0] * Math.sin(a), U[1] * Math.cos(a) + V[1] * Math.sin(a)]); }; break;
        }
        case 'arc': {
          let a, b, rx = o.rx, ry = o.ry;
          if (o.o !== undefined) { const n = it.applique(o.o, this.e, env).n; a = n.a0 ?? 0; b = n.a1 ?? a + (n.da || 0); if (n.a0 === undefined && n.da !== undefined) a = n.a1 - n.da; rx = n.rx ?? n.r; ry = n.ry ?? n.r; if (rx === undefined) throw new ErreurTikz('Rayon attendu dans arc'); } else { a = compile(o.a)(env); b = compile(o.b)(env); }
          if (!Number.isFinite(a + b)) { it.impossible('Arc impossible : un de ses angles n’a pas de valeur.'); break; }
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
        case 'code': { const r = it.isole(() => it.bloc(o.corps, { ...this.e, n: {} }, env)); (this.sousPics = this.sousPics || []).push(() => it.verse(r)); break; } /* \pgfextra : du code au milieu d'un chemin */
        case 'si': this.execute(it.vrai(o, env) ? o.oui : o.non, env); break;
        case 'macro': { const q = o.a && env.lire('\\' + o.n); if (q) { this.execute(chemin(developpe(q.v, o.a), true), env); break; } const v = env.lire(o.n); if (v === undefined) throw new ErreurTikz(`Commande inconnue dans un chemin : \\${o.n}`); this.execute(chemin(String(v), true), env); break; }
        case 'soit': {
          env = env.enfant(); this.env = env; it.envC = env;
          for (const d of o.def) {
            if (d.pt) { const M = inv(this.e.m), p = ap(M, it.coord(d.c, this.e, env).p), i = d.n.slice(4); env.v['letx' + i] = `(${p[0]}cm)`; env.v['lety' + i] = `(${p[1]}cm)`; env.v['letp' + i] = `${p[0]}cm,${p[1]}cm`; } else { const v = compile(d.v)(env); env.v[d.n] = porteUnite(d.v, env) ? `(${v}cm)` : v; }
          }
          break;
        }
        case 'ferme': if (this.attente) { const n = this.attente; this.attente = null; this.relie('cycle', n, env); } else if (this.sp) { this.sp.ferme = 1; this.cu = this.sp.p0; } break;
        case 'enfant': this.fils.push(o); break;
        case 'parent': this.lien = o; break;
        case 'decore': { const f = it.applique(o.o, { ...this.e, n: {} }, env), C = new Chemin(it, this.e, env, 'path', this.cu); C.execute(o.corps, env); const S = it.decore(it.existants(C.S), f.n.deco || {}, this.e); S.forEach(q => this.S.push(q)); this.cu = C.cu; break; }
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
    const D = o.o && dipole(o.o, env, this.it); if (D) return this.dipole(D, this.cu, this.cible(o.a, env), o, env);
    const T = this.it.applique(o.o, { ...this.e, n: {} }, env).n.libs; if (T) o = { ...o, n: [...o.n, ...T.map(([tx, q]) => ({ o: `auto,inner sep=2.6pt,${nu(q || ' ').replace(/^'\s*/, 'swap,')}`, nom: null, at: null, tx }))] };
    const it = this.it, f = it.applique(o.o, { ...this.e, n: {} }, env).n, A = this.cuN, a = this.cu;
    if (f.trajet) { /* « to path={…} » : l'auteur écrit lui-même la liaison */
      const w = env.enfant(), q = this.cible(o.a, env); it.ecrisPoint('mtdepart', { p: a, b: A?.b || null }); it.ecrisPoint('mtarrivee', { p: q.p, b: q.q?.b || null }); it.ecrisVar(w, 'tikztostart', 'mtdepart'); it.ecrisVar(w, 'tikztotarget', 'mtarrivee');
      this.execute(chemin(f.trajet.replace(/\\tikztonodes(?![A-Za-z])/g, '')), w); this.places(o.n, env); return;
    }
    if (f.boucle) {
      const d = { above: 90, below: -90, left: 180, right: 0 }[f.boucle] ?? 90, N = A || { p: a, b: { w: 1, h: 1, f: 'circle' } }, p = it.bord(N, [a[0] + Math.cos((d - 15) * DEG), a[1] + Math.sin((d - 15) * DEG)]), q = it.bord(N, [a[0] + Math.cos((d + 15) * DEG), a[1] + Math.sin((d + 15) * DEG)]), L = 0.95 * (f.mou || 1), v = (t, z) => [z[0] + L * Math.cos(t * DEG), z[1] + L * Math.sin(t * DEG)];
      this.nouv(p); this.courbe(v(d - 15, p), v(d + 15, q), q); this.places(o.n.map(x => ({ ...x, o: `${possede(POSITIONS, f.boucle) ? f.boucle : 'above'},${x.o}` })), env); return;
    }
    const q = this.cible(o.a, env), b = q.p;
    if (f.pli === undefined && f.sort === undefined && f.entre === undefined) { this.droite(q); if (q.cycle) this.sp.ferme = 1; this.places(o.n, env); return; }
    const L = dist(a, b), dir = angle(a, b), rel = f.relatif ? dir : 0, m = this.e.m, droit = Math.abs(m[1]) + Math.abs(m[2]) < 1e-9 && m[0] > 0 && m[3] > 0;
    // out et in se mesurent dans le repère du chemin : une rotation ou un miroir les entraîne.
    const sens = t => (droit || f.relatif ? t + rel : angle([0, 0], lin(m, [Math.cos(t * DEG), Math.sin(t * DEG)]))), ou = f.sort !== undefined ? sens(f.sort) : dir + (f.pli || 0), en = f.entre !== undefined ? sens(f.entre) : dir + 180 - (f.pli || 0);
    const pa = A ? it.bord(A, [a[0] + 99 * Math.cos(ou * DEG), a[1] + 99 * Math.sin(ou * DEG)]) : a, pb = q.q ? it.bord(q.q, [b[0] + 99 * Math.cos(en * DEG), b[1] + 99 * Math.sin(en * DEG)]) : b, k = f.ecart ?? 0.3915 * (A || q.q ? dist(pa, pb) : L) * (f.mou || 1);
    if (A) { if (this.sp && !this.sp.g.length) this.sp.p0 = pa; else this.nouv(pa); this.cu = pa; }
    this.courbe([pa[0] + k * Math.cos(ou * DEG), pa[1] + k * Math.sin(ou * DEG)], [pb[0] + k * Math.cos(en * DEG), pb[1] + k * Math.sin(en * DEG)], pb, q.q);
    if (q.cycle) this.sp.ferme = 1;
    this.places(o.n, env);
  }
  /** Un composant électrique : le fil s'arrête à ses bornes, le symbole se pose au milieu. */
  dipole(D, a, q, o, env) {
    const it = this.it, b = q.p, L = dist(a, b) || 1e-9, d = demiDipole(D, a, b), en = l => [a[0] + ((b[0] - a[0]) * l) / L, a[1] + ((b[1] - a[1]) * l) / L], e = this.e;
    if (D.D.ouvert) this.nouv(b, q.q); else { if (d) { this.droite({ p: en(L / 2 - d) }); this.nouv(en(L / 2 + d)); } this.droite(q); }
    nommeDipole(it, D, a, b, env); this.sousPics = this.sousPics || []; this.sousPics.push(() => dessineDipole(it, D, a, b, e, env));
    this.f = t => en(t * L); this.places(o.n, env);
  }
  pic(o, env) {
    env = env.enfant(); // une clé réglée ici ne vaut que pour ce dessin
    const it = this.it, f = it.applique(o.o, { ...this.e, n: {}, s: { ...this.e.s, trait: null, fond: null, motif: null, fl: this.e.s.fl } }, env), c = it.subst(o.tx, env).trim(), m = env.lire('/' + c.split('=')[0].trim() + '§pic') ? null : /^(right )?angle\s*=\s*([\s\S]+)$/.exec(c);
    if (m) { this.sousPics = this.sousPics || []; this.sousPics.push(() => it.angle(m, f, env)); return; }
    const e = /^([^=]+?)(?:\s*=\s*([\s\S]+))?$/.exec(c), code = e && env.lire('/' + e[1].trim() + '§pic');
    if (!code) throw new ErreurTikz(`Dessin inconnu : ${c}`);
    const p = o.at ? it.coord(o.at, this.e, env).p : this.cu, g = { ...f, n: {}, s: { ...f.s, trait: null, fond: null }, m: comp(tr(p[0], p[1]), [f.m[0], f.m[1], f.m[2], f.m[3], 0, 0]) };
    this.sousPics = this.sousPics || []; this.sousPics.push(() => { const S = this.e.s, w = env.enfant(); it.ecrisVar(w, '§actions', [S.trait || this.cmd === 'draw' || this.cmd === 'filldraw' ? 'draw' : '', S.fond || /^fill/.test(this.cmd) ? `fill${S.fond ? `={${S.fond}}` : ''}` : ''].filter(Boolean).join(',') + (o.o ? ',' + o.o : '')); it.ecrisVar(w, 'tikzpictext', it.texte(f.n.lib || '', env)); const n = '/' + e[1].trim() + '§pic', M = env.lire(n + '§m'), a = e[2] || env.lire(n + '§d') || '', avant = it.nomPic; it.nomPic = avant + (o.nom ? it.texte(o.nom, env) : ''); try { it.bloc(suite(it.rempli(code, M, M && M.l.length > 1 && /^\{[^]*\}\s*\{/.test(a) ? a : nu(String(a)), e[1])), g, w); } finally { it.nomPic = avant; } });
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
      const origine = f.origineArbre && P.b ? it.ancre(P, f.origineArbre, env) : P.p;
      const ga = /\bgrow\s*=/.test(c.o || '') && e.carte ? f.dir : cy ? cy.a + cy.p * i * (cy.s ?? 360 / N) : e.carte ? (niv === 1 ? 90 - (360 * i) / N : dir + (i - (N - 1) / 2) * 55) : null; if (ga !== null) { const L = lin(this.e.m, [ld * Math.cos(ga * DEG), ld * Math.sin(ga * DEG)]); this.branche(c, { ...f, dir: ga, cy: null }, P, [origine[0] + L[0], origine[1] + L[1]], env); return; }
      const d = (i - (N - 1) / 2) * sd, l = lin(this.e.m, [u[0] * ld + v[0] * d, u[1] * ld + v[1] * d]), p = [origine[0] + l[0], origine[1] + l[1]];
      this.branche(c, f, P, p, env);
    });
  }
  /** Pose un enfant en p et son arête. */
  branche(c, f, P, p, env) {
    const it = this.it;
    {
      const C = new Chemin(it, f, env, 'path', p); C.execute(c.corps, env);
      const q = C.parent || C.dernier || { p, b: null }, o = C.lien, g = it.applique(o ? o.o : '', { ...f, n: {}, s: { ...f.s, trait: f.s.trait || f.s.col } }, env), ep = env.lire('/edge from parent'), h = ep ? it.applique(ep + (o && o.o ? ',' + o.o : ''), { ...f, n: {}, s: { ...f.s, trait: f.s.col } }, env) : g;
      const extremite = (n, cle) => n.b && cle && cle !== 'border' ? { p: it.ancre(n, cle, env) } : { p: n.p, q: n.b ? n : null };
      const L = new Chemin(it, h, env, 'draw'), depart = extremite(P, f.ancreParent);
      L.nouv(depart.p, depart.q);
      L.droite(extremite(q, f.ancreEnfant));
      if (o) L.places(o.n, env);
      if (f.carte) { L.e = { ...L.e, s: { ...L.e.s, trait: f.cc, ep: f.carte === 2 ? 5 : 3, op: 0.55, fl: null } }; }
      C.enfants(); this.aretes.push(L); this.aretes.push(C);
    }
  }
  termine() {
    const it = this.it, e = this.e;
    it.envC = this.env;
    if (this.attente) throw new ErreurTikz('Coordonnée attendue après « -- »');
    const S = it.existants(this.S);
    if (e.n.np) it.ecrisPoint('§c' + e.n.np, { l: it.aplatit(S, 40), S });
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

greffe(Chemin, Traces);
