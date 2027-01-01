/* Où est un point : coordonnées, calculs de la bibliothèque calc, ancres, intersections.
   Méthodes de l'interprète (voir interprete.js), `this` est l'interprète. */
import { ap, lin, comp, inv, rot, dist, croise, croiseSeg } from './geometrie.js';
import { ANCRES, possede } from './etat.js';
import { compile, porteUnite, sinus, cosinus, ErreurTikz, DEG } from './expression.js';
import { options, coupe, nu, coordonnee } from './lecture.js';
import { relaxe } from './repere.js';
import { rencontres } from './intersections.js';

export class Points {
  /* ---------- coordonnées ---------- */
  /** Renvoie { p: point absolu en cm, q: nœud éventuel }. */
  coord(c, e, env) {
    switch (c.t) {
      case 'xy': {
        const x = compile(c.x), y = compile(c.y), ux = porteUnite(c.x, env), uy = porteUnite(c.y, env), a = x(env), b = y(env);
        if (e.ax && e.ax.nl && !ux && !uy && (c.z === null || c.z === undefined)) { const q = e.ax.nl([a, b]) || [0, 0]; return { p: ap(e.m, [q[0] * e.x[0] + q[1] * e.y[0], q[0] * e.x[1] + q[1] * e.y[1]]) }; }
        let X = (ux ? a : a * e.x[0]) + (uy ? 0 : b * e.y[0]), Y = (ux ? 0 : a * e.x[1]) + (uy ? b : b * e.y[1]);
        if (c.z !== null && c.z !== undefined) { const z = compile(c.z)(env); X += z * e.z[0]; Y += z * e.z[1]; }
        if (!Number.isFinite(X + Y)) this.sansValeur([[c.x, a], [c.y, b], [c.z, NaN]]);
        return { p: ap(e.m, [X, Y]) };
      }
      case 'pol': {
        const a = compile(c.a)(env), r = compile(c.r)(env), u = porteUnite(c.r, env), r2 = c.r2 ? compile(c.r2)(env) : r, C = r * cosinus(a), S = r2 * sinus(a);
        if (!Number.isFinite(C + S)) this.sansValeur([[c.a, a], [c.r, r], [c.r2, r2]]);
        return { p: ap(e.m, u ? [C, S] : [C * e.x[0] + S * e.y[0], C * e.x[1] + S * e.y[1]]) };
      }
      case 'nom': return this.pointNomme(c.n, e, env);
      case 'cond': return this.coord(coordonnee(this.calculs(c.s, env)[0]), e, env);
      case 'calc': return { p: this.calc(c.l, e, env) };
      case 'perp': { const a = this.coord(c.a, e, env).p, b = this.coord(c.b, e, env).p; return { p: c.s === '|-' ? [a[0], b[1]] : [b[0], a[1]] }; }
      case 'opt': { const f = this.applique(c.o, e, env), q = this.coord(c.c, f, env); if (f.m === e.m || !/^(?:nom|calc|perp|inter)/.test(c.c.t)) return q; /* un point nommé suit aussi le décalage : ([xshift=1ex]A.east) */ const P = this.coord(c.c, e, env); if (Math.hypot(P.p[0] - q.p[0], P.p[1] - q.p[1]) > 1e-9) return q; return { p: ap(comp(f.m, inv(e.m)), P.p) }; }
      case 'inter': { const [a, b, q, d] = c.l.map(x => this.coord(x, e, env).p), p = croise(a, b, q, d); if (!p) this.impossible('Droites parallèles : pas d’intersection.'); return { p: p || [NaN, NaN] }; }
      case 'bary': { let s = 0, x = 0, y = 0; for (const [n, v] of c.l) { const w = compile(v)(env), p = this.pointNomme(n, e, env).p; s += w; x += w * p[0]; y += w * p[1]; } if (Math.abs(s) < 1e-12) this.impossible('Barycentre impossible : la somme des poids est nulle.'); return { p: [x / s, y / s] }; }
      case 'relaxe': return { p: relaxe(this, c, e, env) };
      default: throw new ErreurTikz('Coordonnée illisible.');
    }
  }
  /** Une valeur qui n'existe pas : 1/0, √−1. Une figure fixe s'arrête et le dit, avec sa ligne. Une figure réglable ou animée
      passe peut-être par un instant limite : la faute est notée dans « fautes », et le reste se dessine. */
  impossible(message) {
    let mobile = false; for (const _ in this.verrou) { mobile = true; break; }
    if (!mobile) throw new ErreurTikz(message);
    if (this.fautes.length < 60 && !this.fautes.some(f => f.message === message && f.ligne === this.ligne)) this.fautes.push({ ligne: this.ligne, message, impossible: true });
  }
  /** L : [écriture, valeur] de chaque coordonnée. Le long d'une courbe (`sonde`), un point sans valeur est une coupure, pas une faute. */
  sansValeur(L) {
    if (this.sonde) return;
    const q = L.find(([s, v]) => s !== null && s !== undefined && !Number.isFinite(v)); this.impossible(`Point impossible${q ? ` : « ${q[0].trim()} » n’a pas de valeur` : ''}.`);
  }
  /** Les morceaux d'un tracé qui existent : un point sans valeur le coupe, au lieu d'effacer ce qui le suit. */
  existants(S) {
    const bon = p => Number.isFinite(p[0] + p[1]), suit = z => bon(z.p) && (!z.c1 || (bon(z.c1) && bon(z.c2))), R = []; let coupe = false;
    for (const q of S) {
      if (!q.g.length) continue;
      if (bon(q.p0) && q.g.every(suit)) { R.push(q); continue; }
      coupe = true; let a = q.p0, m = null;
      for (const z of q.g) { if (!bon(a) || !suit(z)) m = null; else { if (!m) R.push(m = { p0: a, g: [], n0: null }); m.g.push(z); } a = z.p; }
    }
    if (coupe && !this.fautes.some(f => f.impossible)) this.impossible('Tracé impossible : un rayon ou un point n’a pas de valeur.');
    return R;
  }
  pointNomme(brut, e, env) {
    let s = brut;
    if (s.includes('\\')) { s = this.subst(s, env); if (/[,:$]/.test(s)) return this.coord(coordonnee(s), e, env); }
    s = s.trim();
    let q = this.lisPoint(s);
    if (q) return { p: q.p, q: q.b ? q : null };
    const g = /^([^{}]*)\.\s*\{([\s\S]*)\}$/.exec(s); if (g) s = `${g[1]}.${g[2]}`;
    let i = g ? g[1].length : s.lastIndexOf('.');
    if (/\.\s*-?\d*\.\d+$/.test(s)) { const j = s.lastIndexOf('.', i - 1); if (!this.lisPoint(s.slice(0, i).trim())) i = j; } /* (N1-1.17.65) : l'angle a sa virgule */
    if (s === 'current page' || s.startsWith('current page.')) {
      const a = s === 'current page' ? 'center' : s.slice(13).trim();
      if (possede(ANCRES, a)) {
        const [x, y] = ANCRES[a];
        return { p: [(1 + x) * this.num('\\paperwidth', env) / 2, (1 + y) * this.num('\\paperheight', env) / 2] };
      }
    }
    if (i > 0) {
      const n = s.slice(0, i).trim(), a = s.slice(i + 1).trim();
      if (n === 'current bounding box') { const b = this.derniereBoite, u = ANCRES[a] || [0, 0]; return { p: [((b[0] + b[2]) / 2 + (u[0] * (b[2] - b[0])) / 2) / this.k, -((b[1] + b[3]) / 2 - (u[1] * (b[3] - b[1])) / 2) / this.k] }; }
      q = this.lisPoint(n);
      if (q) return { p: this.ancre(q, a, env) };
    }
    throw new ErreurTikz(`Point inconnu : (${s})`);
  }
  calc(l, e, env) {
    /* calc raisonne dans le repère local ; les points nommés y sont ramenés */
    const M = inv(e.m), loc = c => ap(M, this.coord(c, e, env).p);
    let R = [0, 0];
    for (const t of l) {
      let a = loc(t.c);
      for (const m of t.m) {
        const b = loc(m.b);
        if (m.t === 'proj') { const c = loc(m.c), u = [b[0] - a[0], b[1] - a[1]], n = u[0] ** 2 + u[1] ** 2 || 1e-12, k = ((c[0] - a[0]) * u[0] + (c[1] - a[1]) * u[1]) / n; a = [a[0] + k * u[0], a[1] + k * u[1]]; } else {
          let u = [b[0] - a[0], b[1] - a[1]];
          if (m.a !== null) u = lin(rot(compile(m.a)(env)), u);
          let k = compile(m.d)(env);
          if (porteUnite(m.d, env)) k /= Math.hypot(u[0], u[1]) || 1;
          a = [a[0] + k * u[0], a[1] + k * u[1]];
        }
      }
      const k = t.signe * (t.k === null ? 1 : compile(t.k)(env));
      R = [R[0] + k * a[0], R[1] + k * a[1]];
    }
    return ap(e.m, R);
  }
  /* ancres et bords d'un nœud : q.b = { w, h (px), f: forme, pg: polygone (px), rot } */
  ancre(q, a, env) {
    const b = q.b;
    if (!b) return q.p;
    if (b.ancres && possede(b.ancres, a)) { const v = b.droites ? b.ancres[a] : lin(rot(b.rot || 0), b.ancres[a]); return [q.p[0] + v[0], q.p[1] + v[1]]; } /* borne d'un symbole */
    if (/^corner \d+$/.test(a) && b.pg) { const v = b.pg[(+a.slice(7) - 1) % b.pg.length]; return [q.p[0] + v[0] / this.k, q.p[1] + v[1] / this.k]; }
    const u = ANCRES[a];
    if (!u && /^[A-Za-z][A-Za-z ]*\d*$/.test(a.trim()) && env.lire(a.trim()) === undefined) { this.ignores.add(`ancre « ${a} »`); return q.p; } /* la forme n'a pas cette ancre : son centre */
    if (!u) { const t = (compile(a)(env) + (b.rot || 0)) * DEG; return this.bord(q, [q.p[0] + 99 * Math.cos(t), q.p[1] + 99 * Math.sin(t)]); }
    if (!u[0] && !u[1]) return q.p;
    let v = [(u[0] * b.w) / 2, (u[1] * b.h) / 2];
    if (b.f === 'circle' || b.f === 'ellipse') { const n = Math.hypot(u[0], u[1]); v = [v[0] / n, v[1] / n]; } else if (b.pg) { return this.bord(q, [q.p[0] + u[0] * 99, q.p[1] + u[1] * 99]); }
    if (b.rot) v = lin(rot(b.rot), v);
    return [q.p[0] + v[0] / this.k, q.p[1] + v[1] / this.k];
  }
  bord(q, vers) {
    const b = q.b, k = this.k;
    if (!b) return q.p;
    let d = [(vers[0] - q.p[0]) * k, (vers[1] - q.p[1]) * k];
    if (b.rot) d = lin(rot(-b.rot), d);
    const L = Math.hypot(d[0], d[1]);
    if (!L) return q.p;
    let t;
    const w = b.w / 2 + (b.o || 0), h = b.h / 2 + (b.o || 0);
    if (b.f === 'circle' || b.f === 'ellipse') t = 1 / Math.hypot(d[0] / w, d[1] / h);
    else if (b.pg) { t = Infinity; b.pg.forEach((p, i) => { const r = b.pg[(i + 1) % b.pg.length], x = croiseSeg([0, 0], d, p, r); if (x !== null && x < t) t = x; }); } else t = Math.min(d[0] ? w / Math.abs(d[0]) : Infinity, d[1] ? h / Math.abs(d[1]) : Infinity);
    if (!(t < Infinity)) return q.p;
    let v = [d[0] * t, d[1] * t];
    if (b.rot) v = lin(rot(b.rot), v);
    return [q.p[0] + v[0] / k, q.p[1] + v[1] / k];
  }
  intersections(brut, env) {
    const o = Object.fromEntries(options(brut)), m = /^([\s\S]+?)\s+and\s+([\s\S]+)$/.exec(o.of || '');
    if (!m) throw new ErreurTikz('name intersections attend of=A and B');
    const A = this.lisPoint('§c' + this.subst(m[1], env).trim()), B = this.lisPoint('§c' + this.subst(m[2], env).trim());
    if (!A || !B) throw new ErreurTikz(`Chemin inconnu : ${!A ? m[1] : m[2]}`);
    const S = rencontres(A.S, B.S, this.k), tri = o['sort by'] && this.subst(nu(o['sort by']), env).trim();
    if (tri) { const c = tri === this.subst(m[1], env).trim() ? 'a' : tri === this.subst(m[2], env).trim() ? 'b' : ''; if (!c) throw new ErreurTikz(`sort by attend l’un des deux chemins : ${m[1].trim()} ou ${m[2].trim()}`); S.sort((z, w) => z[c] - w[c]); }
    const R = S.map(z => z.p);
    this.compte(A.l.length * B.l.length);
    const noms = o.by ? coupe(this.subst(nu(o.by), env), ',').map(x => x.trim().replace(/^\[[^\]]*\]/, '')).filter(x => x && x !== '...') : [], base = o.name ? this.subst(o.name, env).trim() : 'intersection';
    R.forEach((p, i) => { this.ecrisPoint(`${base}-${i + 1}`, { p, b: null }); if (noms[i]) this.ecrisPoint(noms[i], { p, b: null }); });
    noms.slice(R.length).forEach(n => this.ecrisPoint(n, undefined));
    if (o.total) this.ecrisVar(env, o.total.replace('\\', '').trim(), R.length);
  }
}
