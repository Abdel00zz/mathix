/* Simulation : équations différentielles (Runge-Kutta 4 à pas fixe), événements
   localisés par dichotomie, mises à jour discrètes. Indépendante de l'affichage. */
import { compile } from './expression.js';

export class Simulation {
  /** env : { lire, fonction, alea } ; V : variables partagées avec la figure. */
  constructor(D, V, env) {
    this.V = V; this.env = env; this.D = D;
    this.f = D.derive.map(([n, s]) => ({ n, f: compile(s) }));
    this.ev = D.evenements.map(e => ({ c: compile(e.c), a: e.a.map(([n, s]) => [n, compile(s)]), av: false }));
    this.ch = D.chaque.map(c => ({ dt: compile(c.dt), a: c.a.map(([n, s]) => [n, compile(s)]), reste: 0 }));
    this.fin = D.fin && compile(D.fin);
    this.h = D.pas || 1 / 240; this.y = new Float64Array(this.f.length); this.k = [0, 1, 2, 3].map(() => new Float64Array(this.f.length));
    this.reste = 0; this.finie = false;
  }
  init() {
    this.V.t = 0; const val = this.D.etat.map(([n, s]) => [n, compile(s)(this.env)]); for (const [n, x] of val) this.V[n] = x;
    this.reste = 0; this.finie = false; for (const c of this.ch) c.reste = 0; for (const e of this.ev) e.av = !!e.c(this.env);
  }
  affecte(a) { const L = a.map(([n, f]) => [n, f(this.env)]); for (const [n, x] of L) this.V[n] = x; }
  /** Un pas RK4 depuis l'état y0 au temps t0. */
  pas(y0, t0, h) {
    const { V, f, k, env } = this, N = f.length, pose = (q, c) => { for (let i = 0; i < N; i++) V[f[i].n] = y0[i] + (q ? c * q[i] : 0); };
    V.t = t0; pose(null, 0); for (let i = 0; i < N; i++) k[0][i] = f[i].f(env);
    V.t = t0 + h / 2; pose(k[0], h / 2); for (let i = 0; i < N; i++) k[1][i] = f[i].f(env);
    pose(k[1], h / 2); for (let i = 0; i < N; i++) k[2][i] = f[i].f(env);
    V.t = t0 + h; pose(k[2], h); for (let i = 0; i < N; i++) k[3][i] = f[i].f(env);
    for (let i = 0; i < N; i++) V[f[i].n] = y0[i] + (h / 6) * (k[0][i] + 2 * k[1][i] + 2 * k[2][i] + k[3][i]);
  }
  /** Avance de dt secondes de simulation. apres() est appelé après chaque pas. */
  avance(dt, apres) {
    if (this.finie) return false;
    this.reste += dt;
    let garde = 0;
    while (this.reste >= this.h - 1e-12 && garde++ < 4000) {
      this.reste -= this.h; this.unPas(this.h); if (apres) apres();
      if (this.fin && this.fin(this.env)) { this.finie = true; return false; }
    }
    if (garde >= 4000) this.reste = 0;
    return true;
  }
  unPas(h) {
    const { V, f, env } = this, t0 = V.t;
    if (f.length) {
      const y0 = this.y; for (let i = 0; i < f.length; i++) y0[i] = V[f[i].n];
      this.pas(y0, t0, h);
      for (const e of this.ev) {
        const ici = !!e.c(env);
        if (ici && !e.av) { /* on recule jusqu'à l'instant exact du choc */
          let a = 0, b = h; for (let i = 0; i < 24; i++) { const m = (a + b) / 2; this.pas(y0, t0, m); if (e.c(env)) b = m; else a = m; }
          this.pas(y0, t0, b); this.affecte(e.a); V.t = t0 + b;
          const y1 = Float64Array.from(f, x => V[x.n]); if (h - b > 1e-9) { this.pas(y1, t0 + b, h - b); if (e.c(env)) this.affecte(e.a); /* déjà retombé : l'objet est posé */ }
        }
        e.av = !!e.c(env);
      }
      V.t = t0 + h;
    } else { V.t = t0 + h; for (const e of this.ev) { const ici = !!e.c(env); if (ici && !e.av) this.affecte(e.a); e.av = !!e.c(env); } }
    for (const c of this.ch) { c.reste += h; const d = c.dt(env); let g = 0; while (d > 0 && c.reste >= d - 1e-12 && g++ < 200) { c.reste -= d; this.affecte(c.a); if (this.surDiscret) this.surDiscret(); } }
  }
}
