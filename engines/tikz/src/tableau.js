/* Tableaux de signes et de variations, avec la syntaxe de tkz-tab. */
import { ErreurTikz } from './expression.js';
import { options, coupe, nu } from './lecture.js';
import { ap } from './geometrie.js';

export function tableau(it, c, e, env) {
  if (c.q === 'init') {
    const O = Object.fromEntries(options(c.o)), d = (k, v) => (O[k] ? it.lon(O[k], env) : v);
    const lignes = coupe(it.texte(c.l, env), ',').map(x => { const i = coupe(x, '/'); return { t: nu(i.slice(0, -1).join('/')), h: it.lon(i[i.length - 1], env) }; }), x = coupe(it.texte(c.x, env), ',').map(nu);
    loge(lignes, l => (1.06 * mesure(it, l.t).h) / it.k);
    const T = { lgt: d('lgt', 2), esp: d('espcl', 2), del: d('deltacl', 0.5), x, lignes, i: 1, y: 0, der: null };
    // Le texte des bords tient dans le cadre : on prend la place sur les colonnes, la largeur ne change pas.
    const bord = Math.max(T.del, (Math.max(mesure(it, x[0]).w, mesure(it, x[x.length - 1]).w) / 2 + 4 * it.px) / it.k);
    if (x.length > 1 && bord > T.del) { T.esp = Math.max(0.6 * T.esp, T.esp - (2 * (bord - T.del)) / (x.length - 1)); T.del = bord; }
    T.L = T.lgt + 2 * T.del + (x.length - 1) * T.esp; T.H = lignes.reduce((a, l) => a + l.h, 0); T.X = j => T.lgt + T.del + j * T.esp;
    it.tab = T;
    it.envC = env;
    const tr = etat(it, e, env, 'line width=.5pt'), seg = [];
    if (!('nocadre' in O)) seg.push([[0, 0], [T.L, 0], [T.L, -T.H], [0, -T.H], [0, 0]]);
    let y = 0; lignes.forEach((l, k) => { if (k) seg.push([[0, y], [T.L, y]]); texte(it, e, env, l.t, [T.lgt / 2, y - l.h / 2]); y -= l.h; });
    seg.push([[T.lgt, 0], [T.lgt, -T.H]]);
    trait(it, tr, seg);
    x.forEach((t, j) => texte(it, e, env, t, [T.X(j), -lignes[0].h / 2]));
    T.y = -lignes[0].h; return;
  }
  const T = it.tab; if (!T) throw new ErreurTikz('\\tkzTabInit doit venir en premier.');
  it.envC = env;
  if (c.q === 'image') { const [i, j, k] = c.a.slice(0, 3).map(z => it.num(nu(z), env)), v = T.der; if (!v) return; const A = v[i - 1].d, B = v[j - 1].g; if (!A || !B) return; const x = T.X(k - 1), t = (x - A[0]) / (B[0] - A[0]); texte(it, e, env, it.texte(c.a[3], env), [x, A[1] + t * (B[1] - A[1])], 'fill=white,inner sep=2pt'); return; }
  if (c.q === 'valeur') { /* \\tkzTabVal[draw]{départ}{arrivée}{position}{x}{image} : une valeur entre deux colonnes */
    const [i, j] = c.a.slice(0, 2).map(z => Math.round(it.num(nu(z), env))), u = it.num(nu(c.a[2]), env), v = T.der; if (!v || !v[i - 1] || !v[j - 1]) throw new ErreurTikz('\\tkzTabVal suit une ligne de variations.');
    const A = v[i - 1].d || v[i - 1].g, B = v[j - 1].g || v[j - 1].d; if (!A || !B) return; const x = A[0] + u * (B[0] - A[0]), y = A[1] + u * (B[1] - A[1]), h = T.lignes[0].h;
    if (/draw/.test(c.o)) trait(it, etat(it, e, env, 'densely dashed,gray,line width=.4pt'), [[[x, -h], [x, y]]]);
    texte(it, e, env, it.texte(c.a[3], env), [x, -h / 2], 'fill=white,inner sep=2pt'); texte(it, e, env, it.texte(c.a[4], env), [x, y], 'fill=white,inner sep=2pt'); return;
  }
  if (c.q === 'tangente') { const v = T.der, j = Math.round(it.num(nu(c.a[1]), env)), P = v && v[j - 1] && (v[j - 1].g || v[j - 1].d); if (!P) return; trait(it, etat(it, e, env, '<->,line width=.6pt'), [[[P[0] - T.esp * 0.3, P[1] + 0.21], [P[0] + T.esp * 0.3, P[1] + 0.21]]]); texte(it, e, env, it.texte(c.a[3], env), [P[0] + T.esp * 0.3, P[1] + 0.27], 'right=1pt,inner sep=2pt'); return; }
  if (c.q === 'pente') { /* \\tkzTabSlope{i/gauche/droite,…} : nombres dérivés de part et d'autre d'une valeur */
    const y = T.y + T.lignes[T.i - 1].h / 2; for (const s of coupe(it.texte(c.l, env), ',')) { const q = coupe(s, '/').map(nu), x = T.X(Math.round(+q[0]) - 1); if (q[1]) texte(it, e, env, q[1], [x, y], 'left=3pt,inner sep=1pt,font=\\small'); if (q[2]) texte(it, e, env, q[2], [x, y], 'right=3pt,inner sep=1pt,font=\\small'); } return;
  }
  const l = T.lignes[T.i++]; if (!l) throw new ErreurTikz('Trop de lignes pour ce tableau.');
  const h = l.h, y0 = T.y, y1 = y0 - h, ym = y0 - h / 2; T.y = y1;
  const double = x => trait(it, etat(it, e, env, 'line width=.5pt'), [[[x - 0.035, y0], [x - 0.035, y1]], [[x + 0.035, y0], [x + 0.035, y1]]]);
  const hachure = (a, b) => it.trace([rect(e, a, y0, b, y1)], etat(it, e, env, 'pattern=north east lines,pattern color=gray'), 'path');
  if (c.q === 'signe') {
    coupe(it.texte(c.l, env), ',').forEach((s, i) => {
      s = nu(s); if (!s) return;
      const x = T.lgt + T.del + (i / 2) * T.esp;
      if (i % 2 === 0) {
        if (s === 'd') { double(x); return; }
        if (s === 'z' || s === 't' || s === '0') {
          // Le pointillé s'arrête avant le zéro : pas de fond blanc, qui couperait les traits du tableau.
          const r = s === 't' ? 0 : (0.5 * mesure(it, '$0$').h + 1.5 * it.px) / it.k, f = etat(it, e, env, 'densely dotted,line width=.6pt');
          if (!r) trait(it, f, [[[x, y0], [x, y1]]]);
          else { if (r < h / 2) trait(it, f, [[[x, y0], [x, ym + r]], [[x, ym - r], [x, y1]]]); texte(it, e, env, '$0$', [x, ym], 'inner sep=0pt'); }
          return;
        }
      }
      if (s === 'h') { hachure(x - T.esp / 2, x + T.esp / 2); return; }
      texte(it, e, env, /^[-+]$/.test(s) ? `$${s}$` : s, [x, ym]);
    });
    return;
  }
  /* variations */
  const haut = y0 - Math.min(0.32, h * 0.2), bas = y1 + Math.min(0.32, h * 0.2), P = [], K = coupe(it.texte(c.l, env), ',');
  K.forEach((s, j) => {
    const q = coupe(s, '/').map(nu), code = q[0].replace(/\s/g, ''), x = T.X(j), y = z => (z === '+' ? haut : bas), r = { g: null, d: null };
    if (code === 'R' || code === '') { P.push({ saute: true }); return; }
    const pose = (sg, t, cote) => { const o = cote === 'g' ? 'anchor=east,inner sep=4pt' : cote === 'd' ? 'anchor=west,inner sep=4pt' : 'inner sep=3pt', N = texte(it, e, env, t, [x + (cote === 'g' ? -0.03 : cote === 'd' ? 0.03 : 0), y(sg)], o); const w = N ? N.b.w / it.k : 0.1, cx = cote === 'g' ? x - w / 2 : cote === 'd' ? x + w / 2 : x; return [cx, y(sg), w / 2]; };
    const m = /^([-+])?(D|C|V)?(H)?([-+])?(H)?$/.exec(code);
    if (!m) throw new ErreurTikz(`Code de variation inconnu : ${code}`);
    if (m[2] === 'D') { double(x); let t = 1; if (m[1]) r.g = pose(m[1], q[t++] || '', 'g'); if (m[4]) r.d = pose(m[4], q[t] || '', 'd'); }
    else if (m[2] && m[1] && m[4]) { r.g = pose(m[1], q[1] || '', 'g'); r.d = pose(m[4], q[2] || '', 'd'); }
    else if (m[1]) r.g = r.d = pose(m[1], q[1] || '', '');
    if (m[3] || m[5]) { r.h = true; r.d = null; hachure(x, T.X(j + 1)); }
    P.push(r);
  });
  T.der = P;
  let av = null; const F = [];
  P.forEach(p => { if (p.saute) return; if (av && av.d && p.g) { const a = av.d, b = p.g, dx = b[0] - a[0], dy = b[1] - a[1], sa = a[2] + 0.04, sb = b[2] + 0.04; const t0 = Math.min(0.4, sa / dx), t1 = Math.min(0.4, sb / dx); F.push([[a[0] + dx * t0, a[1] + dy * t0], [b[0] - dx * t1, b[1] - dy * t1]]); } av = p; });
  for (const s of F) trait(it, etat(it, e, env, '->,line width=.6pt'), [s]);
}
const etat = (it, e, env, o) => it.applique(o, { ...e, n: {}, s: { ...e.s } }, env);
const trait = (it, f, S) => it.trace(S.map(l => ({ p0: ap(f.m, l[0]), g: l.slice(1).map(p => ({ p: ap(f.m, p) })), ferme: l.length > 4 ? 1 : 0 })), f, 'draw');
const rect = (e, a, y0, b, y1) => ({ p0: ap(e.m, [a, y0]), g: [[b, y0], [b, y1], [a, y1], [a, y0]].map(p => ({ p: ap(e.m, p) })), ferme: 1 });
/* Sur un petit écran, une ligne reste assez haute pour son texte : elle prend la place aux lignes plus hautes,
   et le tableau ne grandit que si toutes sont trop basses. */
function loge(lignes, minimum) {
  const M = lignes.map(minimum); let manque = 0, reste = 0;
  lignes.forEach((l, i) => { if (l.h < M[i]) { manque += M[i] - l.h; l.h = M[i]; } else reste += l.h - M[i]; });
  const f = reste > 0 ? Math.min(1, manque / reste) : 0;
  lignes.forEach((l, i) => { if (l.h > M[i]) l.h -= f * (l.h - M[i]); });
}
const mesure = (it, t) => (t && t.trim() ? it.mesure(t, { taille: it.police }) : { w: 0, h: 0 });
const texte = (it, e, env, t, p, o = '') => (t && t.trim() ? it.noeud({ fixe: true, tx: t, p: ap(e.m, p), f: it.etatNoeud({ ...e, n: {} }, o, env) }, env) : null);
