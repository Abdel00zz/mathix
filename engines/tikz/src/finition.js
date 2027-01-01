/* La finition des traits : pointes posées sur la courbe, bouts coupés au bon endroit, accolades à pleins et déliés.
   Méthodes de l'interprète (voir interprete.js), `this` est l'interprète. Longueurs en pixels, chemins en cm. */
import { a2, bez, f2 } from './geometrie.js';
import { portion } from './animation.js';
import { tailleTete, longueurTete, moduleTete } from './etat.js';

/* Contours des pointes : le bout en (0 ; 0), le trait vers les l positifs. Un tronçon : [point] ou [contrôle, contrôle, point]. */
const CONTOURS = {
  // Pointe par défaut des vecteurs. Deux ailes symétriques adoucies,
  // un raccord tangent autour du fût et un sommet à l'extrémité exacte.
  V: [[[9.45, 3.8]], [[10.02, 4.03], [10.15, 3.76], [9.85, 3.31]],
    [[8.9, 1.91], [8.48, 1.1], [8.48, 0]], [[8.48, -1.1], [8.9, -1.91], [9.85, -3.31]],
    [[10.15, -3.76], [10.02, -4.03], [9.45, -3.8]], [[0, 0]]],
  S: [[[10.6, 3.6]], [[7.7, 0]], [[10.6, -3.6]], [[0, 0]]],
  L: [[[2.9, 0.5], [7.6, 2.1], [10.8, 3.6]], [[10.8, -3.6]], [[7.6, -2.1], [2.9, -0.5], [0, 0]]],
  G: [[[8.8, 3.9]], [[8.8, -3.9]], [[0, 0]]],
};
const RETOURNEE = { V: 10.1, S: 10.6, L: 10.8, G: 8.8 }; /* une pointe retournée touche le point par ses ailes */
const VIRAGE = 0.75; /* au plus 43° de courbe sous une pointe : au-delà, elle rapetisse */
const COIN = 0.45; /* au-delà de 26°, c'est un angle, pas une courbe */
// Les ailes dépassent la jonction avec le fût. Les compter pour réduire
// progressivement les pointes d'un vecteur qui tend vers zéro.
const encombre = (f, w) => {
  if (!f) return 0;
  const e = tailleTete(w) * (f.e || 1);
  if (f.t === 'T') return 5 * e;
  return longueurTete(f, w) + (f.t === 'V' ? 3 * e : f.t === 'T' ? (3 * moduleTete(w) + 0.4 * w) * (f.e || 1) : 0);
};
const angle = (a, b) => Math.abs(Math.atan2(a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1]));

// Une coordonnée répétée ou un contrôle confondu avec la pointe ne
// définit pas de direction. Remonter jusqu'à la première vraie tangente.
function direction(q, fin) {
  const g = q.g, p = fin ? g.at(-1).p : q.p0;
  const vers = b => {
    const x = p[0] - b[0], y = b[1] - p[1], l = Math.hypot(x, y);
    return l > 1e-10 ? [x / l, y / l] : null;
  };
  for (let i = 0; i < g.length; i++) {
    const j = fin ? g.length - 1 - i : i, z = g[j];
    const u = z.c1 && (vers(fin ? z.c2 : z.c1) || vers(fin ? z.c1 : z.c2));
    const v = u || vers(fin ? (j ? g[j - 1].p : q.p0) : z.p);
    if (v) return v;
  }
  return null;
}

export class Finition {
  /** Longueur d'un sous-chemin, en pixels. */
  longueur(q) { return portion([q], 0, 1).L * this.k; }

  /** Pointes plus petites quand le trait est trop court pour elles : deux pointes ne se chevauchent jamais. */
  ajustePointes(S, [fa, fb], w, sg, sd) {
    const seul = S.length === 1, A = encombre(fa, w), B = encombre(fb, w);
    const z = (place, taille) => taille ? Math.max(0, Math.min(1, place / (1.3 * taille))) : 1;
    const r = (f, e) => !e ? null : f && e < 1 ? { ...f, e: (f.e || 1) * e } : f;
    if (seul) { const e = z(this.longueur(S[0]) - sg - sd, A + B); return [r(fa, e), r(fb, e)]; }
    return [r(fa, fa ? z(this.longueur(S[0]) - sg, A) : 1), r(fb, fb ? z(this.longueur(S.at(-1)) - sd, B) : 1)];
  }

  /** Raccourcit le chemin de a px au début et de b px à la fin, en le suivant : une courbe garde sa forme. */
  coupeBouts(S, a, b) {
    if (!(a > 0) && !(b > 0)) return S;
    const T = S.slice(), coupe = (i, x, y) => { const L = this.longueur(T[i]); if (!L) return; const m = Math.min(1, (0.98 * L) / (x + y || 1)), r = portion([T[i]], (x * m) / L, 1 - (y * m) / L).S[0]; if (r) T[i] = { ...r, ferme: 0 }; };
    if (S.length === 1) coupe(0, a, b); else { if (a > 0) coupe(0, a, 0); if (b > 0) coupe(T.length - 1, 0, b); }
    return T;
  }

  /** Depuis la pointe, distance au premier coude et, sur une courbe,
      en(l, h) → pixel, tour(l) → angle balayé. Null sur une droite dégagée. */
  rail(q, fin, recul, L) {
    const G = q.g, n = G.length, P = [this.P(fin ? G[n - 1].p : q.p0)], C = [0], but = recul + L + 1;
    let coude = Infinity;
    const pose = p => {
      const a = P.at(-1), l = Math.hypot(p[0] - a[0], p[1] - a[1]);
      if (l < 1e-6) return true;
      if (P.length > 1) {
        const b = P.at(-2);
        if (angle([a[0] - b[0], a[1] - b[1]], [p[0] - a[0], p[1] - a[1]]) > COIN) {
          coude = C.at(-1);
          return false;
        }
      }
      P.push(p); C.push(C.at(-1) + l);
      return C.at(-1) < but;
    };
    for (let i = 0, ok = true; i < n && ok; i++) {
      const j = fin ? n - 1 - i : i, z = G[j], a = j ? G[j - 1].p : q.p0;
      if (z.c1) for (let t = 1; t <= 24 && ok; t++) ok = pose(this.P(bez(a, z.c1, z.c2, z.p, fin ? 1 - t / 24 : t / 24))); else ok = pose(this.P(fin ? a : z.p));
    }
    const droit = isFinite(coude) ? { coude } : null;
    if (P.length < 3) return droit;
    const D = P.slice(1).map((p, i) => { const l = C[i + 1] - C[i]; return [(p[0] - P[i][0]) / l, (p[1] - P[i][1]) / l]; }), tour = l => { let t = 0; for (let i = 1; i < D.length && C[i] < recul + l; i++) t += angle(D[i - 1], D[i]); return t; };
    if (tour(L) < 0.02) return droit;
    const N = P.map((_, i) => { const a = D[Math.max(0, i - 1)], b = D[Math.min(D.length - 1, i)], x = i ? a[0] + b[0] : 3 * D[0][0] - D[1][0], y = i ? a[1] + b[1] : 3 * D[0][1] - D[1][1], l = Math.hypot(x, y) || 1; return [x / l, y / l]; });
    const en = (l, h) => {
      const x = recul + l; let i = 0; while (i < D.length - 1 && C[i + 1] < x) i++;
      const t = Math.min(1, Math.max(0, (x - C[i]) / (C[i + 1] - C[i]))), e = x - C[i] - t * (C[i + 1] - C[i]), u = [N[i][0] + (N[i + 1][0] - N[i][0]) * t, N[i][1] + (N[i + 1][1] - N[i][1]) * t], m = Math.hypot(u[0], u[1]) || 1;
      return [P[i][0] + (P[i + 1][0] - P[i][0]) * t + (e * u[0] + h * u[1]) / m, P[i][1] + (P[i + 1][1] - P[i][1]) * t + (e * u[1] - h * u[0]) / m];
    };
    return { en, tour, coude };
  }

  /** Une pointe en p, tournée vers u. `rail` : la courbe qu'elle épouse. */
  tete(p, u, f, w, c, op, rail = null) {
    const e = tailleTete(w) * (f.e || 1), o = f.inv && f.t !== 'O' ? -1 : 1, z = o < 0 ? RETOURNEE[f.t] ?? 10.6 : 0, x = (f.t === 'O' || f.o ? w / 2 : f.t === 'H' ? 4.2 * e + w / 2 : 0) /* le contour a son épaisseur, le crochet son arrondi : rien ne dépasse le point visé */, droit = (l, h) => [p[0] - u[0] * l - u[1] * h, p[1] - u[1] * l + u[0] * h];
    const M = (l, h) => (rail ? rail.en : droit)((l * o + z) * e + x, h * e), a = (l, h) => a2(M(l, h)), q = op < 1 ? op : null, D = Math.min(9, f.d || 1);
    for (let i = 0; i < D; i++) {
      const g = i * 7.5;
      if (f.t === 'B' || f.t === 'SB') this.ajoute('path', { d: `M${a(0, 4.6)}L${a(0, -4.6)}`, stroke: c, 'stroke-width': f2(w), fill: 'none', opacity: q });
      if (f.t === 'B') continue;
      if (f.t === 'O') { const r = 3 * e, m = M(3, 0); this.ajoute('circle', { cx: f2(m[0]), cy: f2(m[1]), r: f2(r), fill: f.o ? 'none' : c, stroke: c, 'stroke-width': f2(w), opacity: q }); continue; }
      if (f.t === 'H') { const h = 5.6 * (f.cote || 1); this.ajoute('path', { d: `M${a(0, 0)}C${a(-5.6, 0)} ${a(-5.6, h)} ${a(0, h)}`, fill: 'none', stroke: c, 'stroke-width': f2(w), 'stroke-linecap': 'round', opacity: q }); continue; }
      if (f.t === 'T') { // la pointe d'origine de TikZ, celle de la flèche de Computer Modern
        const q1 = Math.min(1, f.e || 1), m = moduleTete(w) * (f.e || 1), b = 0.4 * w * q1, t = (l, h) => a2((rail ? rail.en : droit)(b + i * 3 * m + (f.inv ? 3.75 - l : l) * m, h * m));
        this.ajoute('path', { d: `M${t(3.75, 4)}C${t(3.5, 2.5)} ${t(0.75, 0.5)} ${t(0, 0)}C${t(0.75, -0.5)} ${t(3.5, -2.5)} ${t(3.75, -4)}`, fill: 'none', stroke: c, 'stroke-width': f2(0.8 * w * q1), 'stroke-linecap': 'round', 'stroke-linejoin': 'round', opacity: q }); continue;
      }
      let d = `M${a(g, 0)}`, ici = [0, 0];
      for (const s of CONTOURS[f.t] || CONTOURS.S) {
        const b = s.at(-1);
        if (!rail) d += s.length > 1 ? `C${s.map(x => a(g + x[0], x[1])).join(' ')}` : `L${a(g + b[0], b[1])}`;
        else for (let t = 1; t <= 6; t++) { const x = s.length > 1 ? bez(ici, s[0], s[1], b, t / 6) : [ici[0] + ((b[0] - ici[0]) * t) / 6, ici[1] + ((b[1] - ici[1]) * t) / 6]; d += `L${a(g + x[0], x[1])}`; }
        ici = b;
      }
      this.ajoute('path', { d: d + 'Z', fill: f.o ? this.pal.couleur('white') : c, stroke: f.o ? c : null, 'stroke-width': f.o ? f2(w) : null, ...(f.o ? { 'stroke-linejoin': 'round' } : {}), opacity: q });
    }
  }
  /** Pose une pointe au bout d'un sous-chemin ; renvoie la longueur de trait qu'elle remplace. */
  pointeAuBout(q, fin, f, recul, w, c, op) {
    const u = direction(q, fin);
    if (!u) return 0;
    const e = tailleTete(w) * (f.e || 1), r = f.t === 'B' ? null : this.rail(q, fin, recul, 11 * e + (((f.d || 1) - 1) * 7.5 * e));
    if (r) {
      const t = r.tour?.(11 * e) || 0;
      // À l'angle d'une ligne brisée, les ailes doivent tenir sur le
      // dernier tronçon et le fût doit atteindre le coude avant de tourner.
      const z = Math.min((r.coude - recul) / (1.1 * encombre(f, w)), t > VIRAGE ? Math.max(0.6, VIRAGE / t) : 1);
      if (z < 1) f = { ...f, e: (f.e || 1) * z };
    }
    const p = this.P(fin ? q.g.at(-1).p : q.p0); this.tete([p[0] - u[0] * recul, p[1] - u[1] * recul], u, f, w, c, op, r?.en ? r : null);
    return longueurTete(f, w);
  }

  /* ---------- accolades ---------- */
  /** Le squelette d'une accolade, aux proportions de TikZ. */
  accolade(a, b, am, lev, R) {
    const L = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, u = [(b[0] - a[0]) / L, (b[1] - a[1]) / L], n = [-u[1], u[0]], r = Math.min(Math.abs(am), L / 4), h = am / 2, P = (t, y) => [a[0] + u[0] * t + n[0] * (y + lev), a[1] + u[1] * t + n[1] * (y + lev)], c = (x, y, z) => ({ c1: x, c2: y, p: z }), m = L / 2;
    R.push({ plume: 1, p0: P(0, 0), g: [c(P(r * 0.12, 0.6 * h), P(r * 0.42, h), P(r, h)), { p: P(m - r, h) }, c(P(m - r * 0.42, h), P(m - r * 0.12, 1.4 * h), P(m, am)), c(P(m + r * 0.12, 1.4 * h), P(m + r * 0.42, h), P(m + r, h)), { p: P(L - r, h) }, c(P(L - r * 0.42, h), P(L - r * 0.12, 0.6 * h), P(L, 0))] });
  }
  /** Une accolade à la plume : fine à ses trois bouts, pleine sur ses bras. a et b : la part déjà tracée. */
  plume(S, w, c, op, a = 0, b = 1) {
    const plein = Math.max(1.2, w * 1.35), fin = Math.max(0.5, w * 0.5), doux = t => t * t * (3 - 2 * t); let d = '';
    for (const q of S) {
      const V = [], N = [], pt = p => this.P(p); let ici = q.p0, l = 0;
      q.g.forEach((z, i) => {
        const m = z.c1 ? 10 : 2, e = t => (i % 3 === 0 ? fin + (plein - fin) * doux(t) : i % 3 === 2 ? plein + (fin - plein) * doux(t) : plein); /* bout, bras, pointe | pointe, bras, bout */
        for (let j = i % 3 ? 1 : 0; j <= m; j++) { const p = pt(z.c1 ? bez(ici, z.c1, z.c2, z.p, j / m) : [ici[0] + ((z.p[0] - ici[0]) * j) / m, ici[1] + ((z.p[1] - ici[1]) * j) / m]), v = V.at(-1); if (v) l += Math.hypot(p[0] - v.p[0], p[1] - v.p[1]); V.push({ p, l, e: e(j / m), moitie: i < 3 ? 0 : 1 }); }
        ici = z.p;
      });
      for (const moitie of [0, 1]) {
        const H = V.filter(v => v.moitie === moitie), x = a * l, y = b * l, K = [];
        for (let i = 0; i < H.length; i++) {
          const v = H[i], o = H[i - 1], mel = s => { const t = (s - o.l) / (v.l - o.l || 1); return { p: [o.p[0] + (v.p[0] - o.p[0]) * t, o.p[1] + (v.p[1] - o.p[1]) * t], e: o.e + (v.e - o.e) * t }; };
          if (o && o.l < x && v.l > x) K.push(mel(x)); if (v.l >= x && v.l <= y) K.push(v); if (o && o.l < y && v.l > y) K.push(mel(y));
        }
        if (K.length < 2) continue; N.length = 0;
        K.forEach((v, i) => { const s = K[Math.max(0, i - 1)].p, t = K[Math.min(K.length - 1, i + 1)].p, m = Math.hypot(t[0] - s[0], t[1] - s[1]) || 1; N.push([(-(t[1] - s[1]) / m) * v.e * 0.5, ((t[0] - s[0]) / m) * v.e * 0.5]); });
        d += 'M' + K.map((v, i) => a2([v.p[0] + N[i][0], v.p[1] + N[i][1]])).join('L') + 'L' + K.map((v, i) => a2([v.p[0] - N[i][0], v.p[1] - N[i][1]])).reverse().join('L') + 'Z';
      }
    }
    if (d) this.ajoute('path', { d, fill: c, stroke: 'none', opacity: op < 1 ? op : null });
  }
}
