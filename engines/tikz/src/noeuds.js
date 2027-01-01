/* Nœuds, étiquettes, matrices et angles.
   Méthodes de l'interprète (voir interprete.js), `this` est l'interprète. */
import { PT, ID, ap, lin, rot, dist, angle, f2, a2, unionBoite, arcs } from './geometrie.js';
import { possede, POSITIONS, POLICES, lisse01, redresse } from './etat.js';
import { borne01 } from './animation.js';
import { DEG } from './expression.js';
import { analyse, options, coupe, nu, groupe, coordonnee, CAPS } from './lecture.js';
import { delimiteur } from './complements.js';
import { symbole, formeSymbole } from './circuits.js';
import { cylindreNoeud } from './cylindre-noeud.js';
import { contourNuage, dimensionsForme } from './formes-noeuds.js';
import { passage } from './termes.js';

// « on grid » mesure les distances entre centres. Avec une seule longueur,
// la diagonale garde cette longueur. Avec deux, TikZ donne d'abord la verticale.
function ecartNoeuds(n, f, reference, w, h) {
  const [x, y] = POSITIONS[n.pos];
  const d = x && y && n.dist2 == null ? n.dist * Math.SQRT1_2 : n.dist;
  const dx = f.surGrille ? 0 : ((reference?.w || 0) + w) / 2;
  const dy = f.surGrille ? 0 : ((reference?.h || 0) + h) / 2;
  return [x * (dx + (n.dist2 ?? d)), y * (dy + d)];
}

// Agrandir le nom seul avant la mesure, pour que les ancrages et les tests de
// collision utilisent la boîte réellement affichée. Une formule garde son corps.
const nomUV = /^\s*(?:\$|\\\()?\s*(?:\\(?:vec|vv|overrightarrow)\b\s*)?(?:[uv]|\{\s*[uv]\s*\})\s*(?:\$|\\\))?\s*$/;

// Avec \fontsize{10pt}{14pt}\selectfont, le second argument règle la
// distance entre lignes. La même échelle s'applique aux deux longueurs.
const corpsExplicite = /\\fontsize\s*\{\s*(\d*\.?\d+)(?:pt)?\s*\}\s*\{\s*(\d*\.?\d+)(?:pt)?\s*\}/;

/* Le jour entre un segment et le texte posé en son milieu se mesure à l'encre, perpendiculairement au trait : TikZ y met
   « inner sep », un tiers de la taille des lettres. Compté à la ligne de texte, il double au-dessus d'un « a » et
   disparaît sous la jambe d'un « g ». Renvoie le pas à faire, en pixels d'écran ; rien quand l'auteur a réglé la place. */
function jour([a, b], o, c, w, [haut, bas], tourne, vise) {
  const l = Math.hypot(b[0] - a[0], b[1] - a[1]); if (l < 1e-9) return null;
  const N = [(b[1] - a[1]) / l, (b[0] - a[0]) / l], v = [c[0] - o[0], c[1] - o[1]], d = v[0] * N[0] + v[1] * N[1];
  if (Math.abs(d) < 0.3 * Math.hypot(...v)) return null; // un texte rangé le long du trait n'a pas de côté
  /* Ce que le mot avance vers le trait : un rectangle aux coins ronds, car une lettre ne remplit pas ses coins. */
  const s = Math.sign(d), C = Math.cos(tourne * DEG), S = Math.sin(tourne * DEG), x = -s * (N[0] * C + N[1] * S), y = -s * (N[1] * C - N[0] * S);
  const avance = (Math.abs(x) * w) / 2 + y * (y > 0 ? bas : haut) - 0.35 * Math.min(w, bas - haut) * (Math.abs(x) + Math.abs(y) - 1);
  const pas = vise - s * d + avance; return Math.abs(pas) > 2.5 * (bas - haut) ? null : [s * pas * N[0], s * pas * N[1]];
}

/* La lettre d'un angle reste dans son angle : là où l'auteur la met si elle y tient, sinon plus loin sur la bissectrice,
   passé l'arc, dès que ses lettres ont la place entre les deux côtés. Une lettre poussée dehors nommerait l'angle voisin.
   `o` : le sommet en pixels, `h` : la bissectrice, `demi` : la moitié de l'angle, `r` : l'arc, `bord` : le côté le plus court. */
function dansAngle({ h, demi, r, bord }, o, c, w, [haut, bas]) {
  const AIR = 3, mi = (haut + bas) / 2, m = (bas - haut) / 2, u = [Math.cos(h), -Math.sin(h)], coins = 0.35 * Math.min(w, 2 * m);
  const avance = a => { const x = Math.abs(Math.sin(a)), y = Math.abs(Math.cos(a)); return (x * w) / 2 + y * m - coins * (x + y - 1); }; // ce que le mot avance vers un côté d'angle a
  const sommet = demi < Math.PI / 2 ? (Math.max(avance(h - demi), avance(h + demi)) + AIR) / Math.sin(demi) : 0;
  const d = (c[0] - o[0]) * u[0] + (c[1] + mi - o[1]) * u[1], coin = Math.hypot(Math.abs(c[0] - o[0]) + w / 2, Math.abs(c[1] + mi - o[1]) + m) - coins * 0.4;
  if (d >= sommet && (coin <= r - 1.5 || d >= r + avance(h + Math.PI / 2) + 1.5)) return null;
  const x = Math.max(d, sommet, r + avance(h + Math.PI / 2) + AIR); return x > Math.max(bord, r + 2 * m + 2 * AIR) ? null : [o[0] + x * u[0], o[1] + x * u[1] - mi];
}

export class Noeuds {
  /* ---------- nœuds ---------- */
  /** Pose un nœud déjà mis en style. N : { nom, tx, p, f (état), inc } */
  noeud(N, env) {
    const f = N.f, s = f.s, n = f.n, k = this.k, u1 = this.px;
    let ch = null;
    if (n.chaine) { /* start chain, on chain, join */
      const z = env.lire('§chaine') || { nom: 'chain', dir: 'right', n: 0, av: null }; ch = { ...z, n: z.n + 1 };
      if (z.av && !n.de) { const d = n.chaine === true ? z.dir : n.chaine; n.de = z.av; n.pos = possede(POSITIONS, d) ? d : 'right'; n.dist = f.nd ?? k; n.dist2 = null; n.anc = null; }
      const nom = N.nom || n.nom || `${z.nom}-${ch.n}`; N = { ...N, nom }; ch.av = nom;
    }
    let parts = null; if (n.parts && N.tx) parts = N.tx.split(/\\nodepart\s*(?:\[[^\]]*\])?\s*\{[^{}]*\}/).map(z => z.trim());
    if (N.tx && (n.avant || n.apres)) N = { ...N, tx: this.texte((n.avant || '') + N.tx + (n.apres || ''), env) }; /* execute at begin node=$ */
    let p = N.p, tx = N.tx, forme = n.forme || (s.trait && s.trait !== 'none' ? 'rectangle' : s.fond || s.motif || s.g2 ? 'rectangle' : null);
    if (forme === 'coordinate' || N.coord) { this.nomme(N, n, { p, b: null }); return; }
    if (n.dec) p = [p[0] + n.dec[0], p[1] + n.dec[1]];
    if (n.symbole) { const q = symbole(this, { ...N, p: this.placeSymbole(n, f, env) || N.p }, env); this.nomme(N, n, q); if (n.labs) for (const l of n.labs) this.label(l, q, f, env); return q; }
    const sx = n.sx ?? 3.333 * u1, sy = n.sy ?? (tx ? 2.6 : 3.333) * u1;
    let w = 0, h = 0, encre = null, fmt = null, rotation = (N.inc ?? 0) + (n.rot || 0), ech = n.ech || 1;
    if (f.forme) { ech *= Math.sqrt(Math.abs(f.m[0] * f.m[3] - f.m[1] * f.m[2])); rotation += Math.atan2(f.m[1], f.m[0]) / DEG; }
    if (tx) {
      const t = f.police || '', g = /\\(tiny|scriptsize|footnotesize|small|normalsize|large|Large|LARGE|huge|Huge)\b/.exec(t);
      const dim = corpsExplicite.exec(t);
      const corps = (dim && +dim[1] > 0 ? u1 * +dim[1] : this.police * (g ? POLICES[g[1]] : 1)) * ech;
      fmt = { taille: f2(!this.cases && !parts && nomUV.test(tx) ? corps * 1.1 : corps), gras: /bfseries/.test(t), ital: /itshape/.test(t), sans: /sffamily/.test(t), largeur: n.tw ? n.tw * ech : null, align: n.al || (n.tw ? 'left' : null) };
      if (dim && +dim[2] > 0) fmt.interligne = f2(u1 * +dim[2] * ech);
      if (parts) { /* rectangle split, circle split : une boîte par partie */
        parts = parts.map(t => ({ tx: t, ...(t ? this.mesure(t, fmt) : { w: 0, h: this.police }) })); const H = n.parts.h, W = Math.max(...parts.map(q => q.w)), T = Math.max(...parts.map(q => q.h));
        parts.forEach(q => { q.cw = H ? q.w + 2 * sx : W + 2 * sx; q.ch = H ? T + 2 * sy : q.h + 2 * sy; });
        w = (H ? parts.reduce((a, q) => a + q.cw, 0) : W + 2 * sx) - 2 * sx; h = (H ? T + 2 * sy : parts.reduce((a, q) => a + q.ch, 0)) - 2 * sy;
      } else { const q = this.mesure(tx, fmt); w = q.w; h = q.h; encre = q.e; }
    }
    let bw = Math.max(w + 2 * sx * ech, (n.minw || 0) * ech), bh = Math.max(h + 2 * sy * ech, (n.minh || 0) * ech), pg = null;
    if (n.fit) { let b = null; const re = /\(([^()]*(?:\([^()]*\)[^()]*)*)\)/g; let m; while ((m = re.exec(n.fit))) { const q = this.coord(coordonnee(m[1]), f, env), z = this.P(q.p), d = q.q ? [q.q.b.w / 2, q.q.b.h / 2] : [0, 0]; b = unionBoite(b, [z[0] - d[0], z[1] - d[1], z[0] + d[0], z[1] + d[1]]); } if (b) { p = [(b[0] + b[2]) / 2 / k, -(b[1] + b[3]) / 2 / k]; bw = b[2] - b[0] + 2 * sx; bh = b[3] - b[1] + 2 * sy; n.pos = n.anc = null; } }
    if (forme === 'circle') {
      if (n.par) { const q = this.coord(coordonnee(n.par.trim().replace(/^\(|\)$/g, '')), f, env).p; bw = bh = 2 * dist(p, q) * k; } else if (n.fit) bw = bh = Math.hypot(bw, bh); else bw = bh = Math.max(Math.hypot(w + 2 * sx * ech, (tx ? h * 0.72 : 0) + 2 * sy * ech), Math.max(n.minw || 0, n.minh || 0) * ech);
    } else if (forme === 'ellipse') { bw = Math.max(w * 1.41 + 2 * sx, n.minw || 0); bh = Math.max(h * 1.3 + 2 * sy, n.minh || 0);
    } else if (forme === 'regular polygon' || forme === 'star') {
      const c = Math.min(200, Math.max(3, Math.round(n.cotes || 5))), E = forme === 'star' && n.etoile, r0 = Math.hypot(w, h) / 2 + sx, R = E ? Math.max(E.q ? r0 * E.q : r0 + E.h * ech, (n.minw || 0) * ech / 2) : Math.max(Math.hypot(w, h) / 2 + sx * 1.3, (n.minw || 0) / 2), creux = E ? (E.q ? 1 / E.q : Math.max(0.05, 1 - (E.h * ech) / R)) : 0.45, a0 = c % 2 ? 90 : 90 + 180 / c; pg = [];
      for (let i = 0; i < c; i++) { const a = (a0 + (i * 360) / c) * DEG; pg.push([R * Math.cos(a), R * Math.sin(a)]); if (forme === 'star') { const b = a + (180 / c) * DEG; pg.push([R * creux * Math.cos(b), R * creux * Math.sin(b)]); } }
      bw = bh = 2 * R;
    } else if (['trapezium', 'isosceles triangle', 'diamond', 'cloud', 'cylinder', 'signal'].includes(forme)) {
      [bw, bh, pg] = dimensionsForme(forme, n, w + 2 * sx * ech, h + 2 * sy * ech, (n.minw || 0) * ech, (n.minh || 0) * ech);
    }
    const angleBord = rotation + (n.rotForme || 0);
    /* placement : le point d'ancrage du nœud vient en p */
    let c = this.P(p), dx = 0, dy = 0, auJour = false;
    if (n.deCentre) { const [d, A] = n.deCentre, u = POSITIONS[d], q = this.pointNomme(A, f, env), o = this.P(q.p), L = f.nd ?? 28.45 * u1, z = u[0] && u[1] ? 0.7071 : 1; c = [o[0] + u[0] * L * z, o[1] - u[1] * L * z]; } else if (n.de) {
      const q = this.pointNomme(n.de, f, env), o = this.P(q.p);
      const [ax, ay] = ecartNoeuds(n, f, q.q?.b, bw, bh);
      c = [o[0] + ax, o[1] - ay];
    } else {
      if (n.pos) { const u = POSITIONS[n.pos], d = (n.dist || 0) * (u[0] && u[1] ? 0.7071 : 1); dx = u[0] * (bw / 2 + d); dy = u[1] * (bh / 2 + d); if (n.dist2 != null) { dx = u[0] * (bw / 2 + n.dist2); dy = u[1] * (bh / 2 + n.dist); } /* « above right=1pt and 2pt » */ if (u[0] && u[1] && (forme === 'circle' || forme === 'ellipse')) { dx *= 0.7071; dy *= 0.7071; } } else if (n.anc) { const m = /^(outer|inner) point (\d+)$/.exec(n.anc), v = m && pg && pg[(2 * m[2] - (m[1] === 'outer' ? 2 : 1)) % pg.length], q = { p: [0, 0], b: { w: bw, h: bh, f: forme, pg } }, a = v ? [v[0] / k, v[1] / k] : this.ancre(q, n.anc, env); dx = -a[0] * k; dy = -a[1] * k; } else if (n.vers) { const u = n.vers, t = Math.abs(u[0]) * bw / 2 + Math.abs(u[1]) * bh / 2; dx = u[0] * t; dy = u[1] * t; }
      const d = rotation ? lin(rot(rotation), [dx, dy]) : [dx, dy];
      c = [c[0] + d[0], c[1] - d[1]];
      if (N.trait && encre && !forme && !this.fixes && (n.pos || n.vers) && !n.dist && n.dist2 == null && !n.dec && (n.sx === undefined || n.vers)) {
        const q = jour(N.trait, this.P(N.p), c, w, encre, -redresse(rotation, N.inc != null), sx * ech);
        if (q) { c = [c[0] + q[0], c[1] + q[1]]; dx += q[0]; dy -= q[1]; auJour = true; }
      }
    }
    if (N.angle && !forme && !this.fixes) { const a = encre || [-0.4 * h, 0.4 * h], q = dansAngle(N.angle, this.P(N.angle.o), c, w, a); if (q) c = q; auJour = !!encre; }
    /* un nœud animé garde sa place pour le reste de la figure : seul son dessin bouge */
    const an = s.an; if (an && an.def) { const z = this.deforme([{ p0: [c[0] / k, -c[1] / k], g: [{ p: [c[0] / k + 1e-3, -c[1] / k] }] }], an.def)[0]; if (z) c = this.P(z.p0); }
    const q = an ? this.geste(an, [c[0] / k, -c[1] / k]) : null, mo = q ? q.op * (an.tr ? borne01((an.tr[1] - 0.6) / 0.4) : 1) * (an.ecris !== undefined ? borne01(an.ecris * 3) : 1) : 1;
    const o = (s.of ?? s.op) * mo, od = (s.od ?? s.op) * mo;
    if (mo > 0 && forme && ((s.trait && s.trait !== 'none') || s.fond || s.motif || s.g2 || (forme === 'cylinder' && n.cylPerso))) {
      const tour = angleBord ? `rotate(${f2(-angleBord)} ${a2(c)})` : null, ew = this.epais(s);
      const a = { fill: this.remplissage(s) || 'none', 'fill-opacity': o < 1 ? o : null, stroke: s.trait && s.trait !== 'none' ? s.trait : null, 'stroke-width': f2(ew), 'stroke-dasharray': this.tirets(s), 'stroke-opacity': od < 1 ? od : null, transform: tour };
      const forme1 = (q, interieur = false) => (
        forme === 'cylinder' ? cylindreNoeud(this, c, bw, bh, interieur ? { ...n, cylPerso: false } : n, q) :
        forme === 'cloud' ? this.ajoute('path', { d: contourNuage(c, bw, bh, n), ...q }) :
        forme === 'circle' ? this.ajoute('circle', { cx: f2(c[0]), cy: f2(c[1]), r: f2(bw / 2), ...q }) : forme === 'ellipse' ? this.ajoute('ellipse', { cx: f2(c[0]), cy: f2(c[1]), rx: f2(bw / 2), ry: f2(bh / 2), ...q }) : forme === 'cross out' ? this.ajoute('path', { d: `M${a2([c[0] - bw / 2, c[1] - bh / 2])}L${a2([c[0] + bw / 2, c[1] + bh / 2])}M${a2([c[0] - bw / 2, c[1] + bh / 2])}L${a2([c[0] + bw / 2, c[1] - bh / 2])}`, ...q, fill: 'none' }) : pg ? this.ajoute('path', { d: 'M' + pg.map(v => a2([c[0] + v[0], c[1] - v[1]])).join('L') + 'Z', ...q }) : this.ajoute('rect', { x: f2(c[0] - bw / 2), y: f2(c[1] - bh / 2), width: f2(bw), height: f2(bh), rx: forme === 'rounded rectangle' ? f2(bh / 2) : s.rc ? f2(s.rc) : null, ...q }));
      const contour = () => { if (s.dbl && a.stroke) { const d = s.dbl.d * u1; forme1({ ...a, 'stroke-width': f2(2 * ew + d) }); forme1({ ...a, fill: 'none', stroke: s.dbl.c, 'stroke-width': f2(d) }, true); } else forme1(a); };
      if (n.ombre) this.ombre(n.ombre, o, q => forme1({ ...q, transform: tour }), env, a);
      const bulle = n.bulle && (() => { const b = n.bulle, v = b.a ? this.P(b.a) : [c[0] + Math.sign(b.r[0]) * bw / 2 + b.r[0] * k, c[1] - Math.sign(b.r[1]) * bh / 2 - b.r[1] * k], z = Math.hypot(v[0] - c[0], v[1] - c[1]) || 1, u = [-(v[1] - c[1]) / z, (v[0] - c[0]) / z], e = Math.min(bw, bh) * 0.24, X = m => `M${a2([c[0] + u[0] * e * m, c[1] + u[1] * e * m])}L${a2(v)}L${a2([c[0] - u[0] * e * m, c[1] - u[1] * e * m])}Z`; this.etend(v[0], v[1], v[0], v[1]); return [X(1), X(0.9)]; })();
      if (bulle) this.ajoute('path', { ...a, d: bulle[0], 'stroke-linejoin': 'round' });
      if (q) this.deplace(q, c, contour); else contour();
      if (bulle && a.stroke) { const r = this.isole(() => forme1({ fill: '#000' })), id = this.def('b' + c + bw, id => ({ t: 'clipPath', a: { id }, e: r.g })); this.ajoute('g', { 'clip-path': id }, [{ t: 'path', a: { d: bulle[1], fill: a.fill, stroke: a.fill, 'stroke-width': f2(ew) } }]); this.ajoute('path', { d: bulle[1], fill: a.fill, 'fill-opacity': a['fill-opacity'] }); }
      if (n.post) for (const z of n.post) { const f1 = this.applique(z, { ...f, n: {}, s: { ...s, trait: null, fond: null, motif: null, g1: null, g2: null, fl: null } }, env), t = f1.s; if (f1.n.deco) { this.ignores.add('postaction sur un nœud'); continue; } const v = t.of ?? t.op, w = t.od ?? t.op; if (t.fond || t.motif || t.g2 || (t.trait && t.trait !== 'none')) forme1({ fill: this.remplissage(t) || 'none', 'fill-opacity': v < 1 ? v : null, stroke: t.trait && t.trait !== 'none' ? t.trait : null, 'stroke-width': f2(this.epais(t)), 'stroke-opacity': w < 1 ? w : null, transform: tour }); }
    }
    if (parts) {
      const col = s.txt || s.col, ew = f2(this.epais(s)), tr_ = s.trait && s.trait !== 'none' ? s.trait : null; let x = c[0] - bw / 2, y = c[1] - bh / 2; const plus = n.parts.h ? (bw - (w + 2 * sx)) / parts.length : (bh - (h + 2 * sy)) / parts.length;
      parts.forEach((q, i) => {
        const cw = n.parts.h ? q.cw + plus : bw, chh = n.parts.h ? bh : n.parts.rond ? bh / parts.length : q.ch + plus;
        if (i && tr_) this.ajoute('path', { d: n.parts.h ? `M${f2(x)} ${f2(y)}v${f2(bh)}` : `M${f2(x)} ${f2(y)}h${f2(bw)}`, stroke: tr_, 'stroke-width': ew, fill: 'none' });
        if (q.tx) this.sortie.et.push({ x: f2(x + cw / 2), y: f2(y + chh / 2), rot: 0, tx: q.tx, fmt, coul: col, op: o, w: q.w, h: q.h });
        if (n.parts.h) x += cw; else y += chh;
      });
    } else if (tx) {
      const col = s.txt || s.col;
      const l = { x: f2(c[0]), y: f2(c[1]), rot: f2(-redresse(rotation, N.inc != null)), tx, fmt, coul: col, op: s.ot != null ? s.ot * mo : o, w, h, li: this.ligne };
      /* ce que le cœur a le droit d'en faire : rien (nœud encadré, nommé ou fixe), un petit pas, ou le tour du point */
      if (!forme && !N.nom && !n.nom && !N.fixe && !this.cases && !(an && an.dev)) { l.mv = (dx || dy) && !rotation && !n.de ? 2 : 1; l.v = [dx, -dy]; } else if (N.fixe) l.fixe = true; // une case de tableau ou une légende ne quitte pas sa place
      /* une jambe, un radical ou une fraction débordent de la ligne : ce que les lettres occupent vraiment */
      if (encre && (auJour || encre[0] < -0.4 * h - 0.5 || encre[1] > 0.4 * h + 0.5)) l.en = auJour ? encre : [Math.min(encre[0], -0.4 * h), Math.max(encre[1], 0.4 * h)];
      if (q) { l.x = f2(c[0] + q.x); l.y = f2(c[1] + q.y); if (q.z !== 1) l.z = +q.z.toFixed(4); if (an.ecris < 1) l.part = +borne01(an.ecris).toFixed(4); if (q.r) l.rot = f2(l.rot + q.r); }
      if (an && an.dev && an.dev.tx !== undefined) { /* une formule en devient une autre : terme à terme si possible, sinon en fondu */
        const u = an.dev.u, r = u > 0 && u < 1 ? passage(tx, an.dev.tx) : null, v = this.mesure(an.dev.tx, fmt), op = l.op; this.etend(c[0] - v.w / 2, c[1] - v.h / 2, c[0] + v.w / 2, c[1] + v.h / 2);
        if (r) this.sortie.et.push({ ...l, mor: { r, c: 0, u } }, { ...l, tx: an.dev.tx, w: v.w, h: v.h, en: undefined, mor: { r, c: 1, u } }); else {
        if (u < 1) this.sortie.et.push({ ...l, op: op * borne01(1 - 1.6 * u), z: +((l.z ?? 1) * (1 + 0.06 * u)).toFixed(4) }); if (u > 0) this.sortie.et.push({ ...l, tx: an.dev.tx, w: v.w, h: v.h, en: undefined, op: op * borne01(1.6 * u - 0.6), z: u < 1 ? +((l.z ?? 1) * (0.94 + 0.06 * u)).toFixed(4) : l.z }); }
      } else this.sortie.et.push(l);
    }
    if (an && an.flash > 0 && an.flash < 1) this.eclat([c[0] + q.x, c[1] + q.y], (forme ? bw : w) / 2, (forme ? bh : h) / 2, an.flash, s);
    if (an && an.souligne > 0) { const u = borne01(an.souligne), y = f2(c[1] + (forme ? bh : h) / 2 + 1.5 * u1), x = c[0] - w / 2; this.ajoute('path', { d: `M${f2(x)} ${y}L${f2(x + w * u)} ${y}`, fill: 'none', stroke: s.col, 'stroke-width': f2(1.3 * u1), 'stroke-linecap': 'round' }); }
    if (an && an.suit) this.etendSuit(an.suit, () => this.etend(c[0] - bw / 2, c[1] - bh / 2, c[0] + bw / 2, c[1] + bh / 2));
    if (an && an.cerne > 0 && an.cerne < 1) { /* le cadre se trace, puis s'efface par le même bout */
      const u = lisse01(borne01(an.cerne * 2)), v = lisse01(borne01(an.cerne * 2 - 1)), x = (forme ? bw : w) / 2 + 4 * u1, y = (forme ? bh : h) / 2 + 2.5 * u1;
      this.ajoute('rect', { x: f2(c[0] - x), y: f2(c[1] - y), width: f2(2 * x), height: f2(2 * y), rx: f2(4 * u1), fill: 'none', stroke: s.col, 'stroke-width': f2(1.1 * u1), pathLength: 1, 'stroke-dasharray': `${+(u - v).toFixed(4)} 2`, 'stroke-dashoffset': +(-v).toFixed(4), 'stroke-linecap': 'round' });
    }
    if (tx || forme) { const R = Math.abs(Math.cos(angleBord * DEG)), Q = Math.abs(Math.sin(angleBord * DEG)), W = forme ? bw : w, H = forme ? bh : h, m = forme === 'cloud' ? Math.max(bw, bh) * Math.sin(Math.PI / Math.max(3, n.ondes ?? 10)) * Math.tan(Math.min(270, n.arcNuage ?? 135) * DEG / 4) / 2 : 0, x = (W * R + H * Q) / 2 + m, y = (W * Q + H * R) / 2 + m; this.etend(c[0] - x, c[1] - y, c[0] + x, c[1] + y); }
    const sommets = pg && (forme === 'star' || forme === 'regular polygon') ? Object.fromEntries(pg.map((v, i) => [forme === 'star' ? `${i % 2 ? 'inner' : 'outer'} point ${(i >> 1) + 1}` : `corner ${i + 1}`, [v[0] / k, v[1] / k]])) : null;
    const pose = { p: [c[0] / k, -c[1] / k], b: { ...(sommets ? { ancres: sommets } : {}), w: bw, h: bh, f: forme, pg, rot: angleBord, o: n.out ?? (s.trait && s.trait !== 'none' ? (s.ep * u1) / 2 : 0) } };
    this.nomme(N, n, pose);
    if (n.dg || n.dd) { const D = [[n.dg, c[0] - bw / 2, -1], [n.dd, c[0] + bw / 2, 1]]; for (const [z, x, q] of D) if (z) delimiteur(this, z, x, c[1] - bh / 2, c[1] + bh / 2, q, s.txt || s.col); }
    if (n.initial) { const z = N.nom || n.nom || '§initial', d = { left: ['west', '-.65cm,0', 'left'], right: ['east', '.65cm,0', 'right'], above: ['north', '0,.65cm', 'above'], below: ['south', '0,-.65cm', 'below'] }[n.initial.trim()] || ['west', '-.65cm,0', 'left']; if (z[0] === '§') this.ecrisPoint(z, pose); this.bloc(analyse(`\\draw[->] ($(${z}.${d[0]})+(${d[1]})$) node[${d[2]},inner sep=2pt] {\\small ${n.initTexte ?? 'début'}} -- (${z}.${d[0]});`), { ...this.e0, s: { ...this.e0.s, defFl: s.defFl, col: s.col } }, env.enfant()); }
    if (ch) { const av = (env.lire('§chaine') || {}).av, q = n.joint; this.ecrisGlobal(env, '§chaine', ch); if (q !== undefined && av) { const m = /^(?:with\s+(\S+)\s*)?(?:by\s+([\s\S]+))?$/.exec(q.trim()) || [], j = env.lire('/every join'); this.bloc(analyse(`\\draw[${[j || (m[2] ? '' : '-'), m[2] && nu(m[2])].filter(Boolean).join(',')}] (${m[1] || av}) -- (${ch.av});`), { ...this.e0, s: { ...this.e0.s, defFl: s.defFl } }, env.enfant()); } }
    if (n.labs) for (const l of n.labs) this.label(l, pose, f, env);
    if (n.lib) this.label((n.libo ? `[${n.libo}]` : '') + 'above:' + n.lib, pose, f, env);
    return pose;
  }
  /* « right=of A » pour un symbole électrique : son centre suit le bord de A. */
  placeSymbole(n, f, env) {
    if (!n.de) return null;
    const q = this.pointNomme(n.de, f, env), s = formeSymbole(n, env, this);
    const [x, y] = ecartNoeuds(n, f, q.q?.b, s.w * this.k, s.h * this.k);
    n.pos = null;
    return [q.p[0] + x / this.k, q.p[1] + y / this.k];
  }
  nomme(N, n, q) { for (const nom of new Set([N.nom || n.nom, n.alias])) if (nom) { this.ecrisPoint(nom, q); if (q.sous) for (const k in q.sous) this.ecrisPoint(`${nom}-${k}`, q.sous[k]); } return q; }
  label(brut, q, f, env) {
    let t = brut.trim(), o = '';
    if (t[0] === '[') { const g = groupe(t, 0); o = t.slice(1, g); t = t.slice(g + 1); }
    const i = coupe(t, ':');
    let pos = i.length > 1 ? this.subst(i[0].trim(), env) : 'above', tx = nu(i.length > 1 ? i.slice(1).join(':') : t);
    if (possede(CAPS, pos)) pos = CAPS[pos];
    const base = { ...f, n: {}, m: ID, s: { ...f.s, trait: null, fond: null, motif: null, g2: null, rc: 0 } };
    let p, etat;
    if (pos === 'center') { p = q.p; etat = this.applique(o, base, env, true); } else if (POSITIONS[pos]) { const u = POSITIONS[pos]; p = this.ancre(q, { '0,1': 'north', '0,-1': 'south', '-1,0': 'west', '1,0': 'east', '-1,1': 'north west', '1,1': 'north east', '-1,-1': 'south west', '1,-1': 'south east' }[u.join()], env); etat = this.applique(pos + (o ? ',' + o : ''), base, env, true); } else { const a = this.num(pos, env); p = this.ancre(q, String(a), env); const z = ((a % 360) + 360) % 360, w = z < 20 || z > 340 ? 'right' : z < 70 ? 'above right' : z < 110 ? 'above' : z < 160 ? 'above left' : z < 200 ? 'left' : z < 250 ? 'below left' : z < 290 ? 'below' : 'below right'; etat = this.applique(w + (o ? ',' + o : ''), base, env, true); }
    this.noeud({ tx: this.texte(tx, env), p, f: etat }, env);
  }
  /** État de départ d'un nœud : il hérite la couleur, pas le trait ni le fond. */
  etatNoeud(e, o, env) {
    const base = { ...e, n: {}, s: { ...e.s, trait: null, fond: null, motif: null, g1: null, g2: null, gm: null, fl: null, rc: 0, dbl: null, tir: null, ot: null } };
    const every = env.lire('/every node');
    return this.applique((every ? every + ',' : '') + (e.nds ? e.nds + ',' : '') + o, base, env, true);
  }
  matrice(c, e, env) {
    const f = this.applique(c.o, e, env), O = Object.fromEntries(options(c.o)), math = 'matrix of math nodes' in O, k = this.k, ori = k => /between origins/.test(O[k] || ''), sp = k => (O[k] ? this.lpx(O[k].replace(/,?\s*between origins/, ''), env) : 0), rs = sp('row sep'), cs = sp('column sep'), EC = { tiny: '.45em', small: '.9em', scriptsize: '1.35em', normal: '1.8em', large: '2.7em', huge: '3.6em' };
    /* écart avant chaque ligne et chaque colonne ; « between origins » compte de centre à centre */
    const ecart = (k, G, T, s, o) => T.map((x, i) => (i ? s + (G && G[i] ? this.lpx(EC[G[i]] || G[i], env) : 0) - (o ? (T[i - 1] + x) / 2 : 0) : 0));
    ['matrix of math nodes', 'matrix of nodes', 'row sep', 'column sep', 'ampersand replacement', 'between origins', 'nodes in empty cells'].forEach(x => this.ignores.delete(x));
    const T = c.lignes.map(l => l.map(x => { let o = ''; const m = /^\|\[([\s\S]*?)\]\|\s*/.exec(x); if (m) { o = m[1]; x = x.slice(m[0].length); } x = this.texte(x, env); const g = this.etatNoeud({ ...f, n: {} }, o, env), q = x ? this.mesure(math ? `$${x}$` : x, { taille: this.police }) : { w: 0, h: 0 }; return { tx: x && math ? `$${x}$` : x, g, w: Math.max(q.w + 6.6 * this.px, g.n.minw || 0), h: Math.max(q.h + 5.2 * this.px, g.n.minh || 0) }; }));
    const nc = Math.max(...T.map(l => l.length)), W = [...Array(nc)].map((_, j) => Math.max(...T.map(l => (l[j] ? l[j].w : 0)))), H = T.map(l => Math.max(...l.map(x => x.h))), GL = ecart('l', c.gl, H, rs, ori('row sep')), GC = ecart('c', c.gc, W, cs, ori('column sep')), tw = W.reduce((a, b) => a + b, 0) + GC.reduce((a, b) => a + b, 0), th = H.reduce((a, b) => a + b, 0) + GL.reduce((a, b) => a + b, 0);
    const o = this.P(c.at ? this.coord(c.at, e, env).p : ap(e.m, [0, 0]));
    let y = o[1] - th / 2;
    T.forEach((l, i) => { let x = o[0] - tw / 2; y += GL[i]; l.forEach((z, j) => { x += GC[j]; if (z.tx || (c.nom && 'nodes in empty cells' in O)) this.noeud({ fixe: true, nom: c.nom ? `${c.nom}-${i + 1}-${j + 1}` : null, tx: z.tx, p: [(x + W[j] / 2) / k, -(y + H[i] / 2) / k], f: z.g }, env); x += W[j]; }); y += H[i]; });
    for (const [z, x, q] of [[f.n.dg, o[0] - tw / 2, -1], [f.n.dd, o[0] + tw / 2, 1]]) if (z) delimiteur(this, z, x, o[1] - th / 2, o[1] + th / 2, q, f.s.txt || f.s.col);
    if (c.nom) this.ecrisPoint(c.nom, { p: [o[0] / k, -o[1] / k], b: { w: tw, h: th, f: 'rectangle' } });
  }
  /** Demi-épaisseur, en cm, du trait déjà tracé qui part de B dans la direction t (degrés). */
  demiCote(B, t) {
    const x = Math.cos(t * DEG), y = Math.sin(t * DEG); let w = 0;
    for (let s = this.sortie; s; s = s.dessous || s.parent) for (const [a, b, e] of s.cotes || []) {
      const l = dist(a, b); if (!(l > 1e-6)) continue;
      const u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l], v = [B[0] - a[0], B[1] - a[1]];
      if (Math.abs(u[0] * y - u[1] * x) > 1e-3 || Math.abs(v[0] * u[1] - v[1] * u[0]) > 1e-3) continue;
      const m = v[0] * u[0] + v[1] * u[1], sens = u[0] * x + u[1] * y > 0 ? 1 : -1;
      if (sens > 0 ? m > -1e-3 && m < l - 1e-3 : m > 1e-3 && m < l + 1e-3) w = Math.max(w, e);
    }
    return w / 2 / this.k;
  }
  /** Le sommet du secteur (a0, a1) quand ses deux bords s'arrêtent au bord des traits, et les degrés à retirer de chaque côté. */
  retrait(B, a0, a1, r) {
    const h0 = this.demiCote(B, a0), h1 = this.demiCote(B, a1), D = Math.sin((a1 - a0) * DEG), rien = { o: B, d0: 0, d1: 0 };
    if (!(h0 || h1) || Math.max(h0, h1) > 0.25 * r || a1 - a0 > 359) return rien;
    const n0 = [-Math.sin(a0 * DEG), Math.cos(a0 * DEG)], n1 = [Math.sin(a1 * DEG), -Math.cos(a1 * DEG)], q = n0[0] * n1[1] - n0[1] * n1[0];
    const u = Math.abs(D) < 0.05 ? (a1 - a0 < 90 ? null : [n0[0] * h0, n0[1] * h0]) : [(h0 * n1[1] - h1 * n0[1]) / q, (n0[0] * h1 - n1[0] * h0) / q];
    if (!u || Math.hypot(...u) > 0.8 * r) return rien;
    return { o: [B[0] + u[0], B[1] + u[1]], d0: Math.asin(h0 / r) / DEG, d1: Math.asin(h1 / r) / DEG };
  }
  /** Marque d'angle : angle=A--B--C ou right angle=A--B--C. */
  angle(m, f, env) {
    const [A, B, K] = m[2].split('--').map(z => this.coord(coordonnee(z.trim()), f, env).p), S = f.s, r = (f.n.ar ?? 14.2 * this.px) / this.k, a0 = angle(B, A);
    let a1 = angle(B, K);
    if (m[1]) {
      const z = r, p = t => [B[0] + z * Math.cos(t * DEG), B[1] + z * Math.sin(t * DEG)], P = p(a0), R = p(a1), M = [P[0] + R[0] - B[0], P[1] + R[1] - B[1]];
      const q = (((a1 - a0) % 360) + 360) % 360, [x, y] = q <= 180 ? [a0, a0 + q] : [a1, a1 + 360 - q], T = this.retrait(B, x, y, r), hx = Math.sin(T.d0 * DEG) * r, hy = Math.sin(T.d1 * DEG) * r, [hP, hR] = q <= 180 ? [hx, hy] : [hy, hx], vers = (A, C, h) => [A[0] + ((C[0] - A[0]) * h) / z, A[1] + ((C[1] - A[1]) * h) / z];
      if (S.fond || S.motif) this.trace([{ p0: T.o, g: [{ p: vers(P, M, hP) }, { p: M }, { p: vers(R, M, hR) }], ferme: 1 }], { ...f, n: {}, s: { ...S, trait: null, fl: null } }, 'path');
      this.trace([{ p0: P, g: [{ p: M }, { p: R }] }], { ...f, n: {}, s: { ...S, fond: null, motif: null, trait: S.trait || S.col, fl: null } }, 'draw');
      a1 = a0 + ((((a1 - a0) % 360) + 540) % 360) - 180;
    } else {
      while (a1 <= a0 + 1e-9) a1 += 360;
      while (a1 > a0 + 360 + 1e-9) a1 -= 360;
      // Le secteur ne mord pas sur les côtés : la moitié de leur trait resterait sinon sous la couleur.
      const R = this.retrait(B, a0, a1, r), b0 = a0 + (S.fl ? 0 : R.d0), b1 = a1 - (S.fl ? 0 : R.d1), arc = (x, y) => arcs([1, 0], [0, 1], x, y).map(z => ({ c1: [B[0] + r * z.c1[0], B[1] + r * z.c1[1]], c2: [B[0] + r * z.c2[0], B[1] + r * z.c2[1]], p: [B[0] + r * z.p[0], B[1] + r * z.p[1]] })), p = t => [B[0] + r * Math.cos(t * DEG), B[1] + r * Math.sin(t * DEG)];
      if (S.fond || S.motif || S.g2) this.trace([{ p0: R.o, g: [{ p: p(a0 + R.d0) }, ...arc(a0 + R.d0, a1 - R.d1)], ferme: 1 }], { ...f, n: {}, s: { ...S, trait: null, fl: null } }, 'path');
      if (S.trait) this.trace([{ p0: p(b0), g: arc(b0, b1) }], { ...f, n: {}, s: { ...S, fond: null, motif: null, g2: null, cap: S.cap || (R.d0 || R.d1 ? 'butt' : null) } }, 'draw');
    }
    if (f.n.lib) { const bord = 0.9 * this.k * Math.min(Math.hypot(A[0] - B[0], A[1] - B[1]), Math.hypot(K[0] - B[0], K[1] - B[1])); if (f.n.libo2) f = this.applique(f.n.libo2, f, env, false); const h = ((a0 + a1) / 2) * DEG, x = (f.n.ex ?? 0.6) * r; this.noeud({ tx: this.texte(f.n.lib, env), p: [B[0] + x * Math.cos(h), B[1] + x * Math.sin(h)], angle: m[1] ? null : { o: B, h, demi: ((a1 - a0) / 2) * DEG, r: r * this.k, bord }, f: { ...f, n: { sx: 0, sy: 0 }, s: { ...S, trait: null, fond: null, motif: null, g2: null } } }, env); }
  }
}
