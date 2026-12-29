/* Sphère projetée. Les parallèles, méridiens et sections sont des ellipses.
   La profondeur donne les deux angles de changement de visibilité avant
   toute projection. La même frontière sert aux traits pleins et cachés. */
import { DEG, ErreurTikz } from './expression.js';
import { arcs } from './geometrie.js';
import { STYLE } from './etat.js';
import { add, sub, pdt, vec, unite } from './vecteurs3.js';
import { sectionRust } from './coeur.js';

const limite = x => Math.max(-1, Math.min(1, x));
const horizontal = n => unite(vec(n, Math.abs(n[2]) < .9 ? [0, 0, 1] : [1, 0, 0]));

function arc(c, u, w, debut = 0, fin = 360) {
  const translate = p => [c[0] + p[0], c[1] + p[1]];
  const g = arcs(u, w, debut, fin).map(b => ({
    c1: translate(b.c1), c2: translate(b.c2), p: translate(b.p),
  }));
  const a = debut * DEG;
  const p0 = translate([u[0] * Math.cos(a) + w[0] * Math.sin(a), u[1] * Math.cos(a) + w[1] * Math.sin(a)]);
  return { p0, g, ferme: fin - debut === 360 ? 1 : 0 };
}

// a suit la ligne des nœuds, b pointe vers le spectateur dans le plan.
function base(n, vue) {
  const axe = vec(n, vue);
  const a = Math.hypot(...axe) < 1e-12 ? horizontal(n) : unite(axe);
  return [a, vec(a, n)];
}

function ellipse(s, centre, [a, b], rayon) {
  const c = s.P(centre);
  const direction = u => s.P(add(centre, u, rayon)).map((v, i) => v - c[i]);
  const u = direction(a), w = direction(b);
  return (debut, fin) => arc(c, u, w, debut, fin);
}

function partage(cercle, seuil, avant, arriere) {
  if (seuil <= -1) avant.push(cercle());
  else if (seuil >= 1) arriere.push(cercle());
  else {
    const t = Math.asin(seuil) / DEG;
    avant.push(cercle(t, 180 - t));
    arriere.push(cercle(180 - t, 360 + t));
  }
}

function frontiere(h, rayon, sin, cos) {
  if (cos < 1e-12) return h * sin < 0 ? 1 : -1;
  return limite(-h * sin / (rayon * cos));
}

function reseau(s, r) {
  const np = Math.round(s.num('paralleles', 1)), nm = Math.round(s.num('meridiens', 0));
  if (!(np >= 0 && np <= 40 && nm >= 0 && nm <= 40)) throw new ErreurTikz('paralleles et meridiens : 40 au plus.');
  const avant = [], arriere = [];
  let tourne = p => p;
  if (s.O.tourne || s.O.axe) {
    const { O, o } = s;
    s.O = { ...O, centre: undefined, base: undefined };
    s.place({ V: [] });
    tourne = s.T;
    s.O = O;
    s.o = o;
  }
  function cercle(n, h, rayon) {
    const sin = pdt(n, s.v), cos = Math.hypot(...vec(n, s.v));
    const courbe = ellipse(s, add(s.o, n, h), base(n, s.v), rayon);
    partage(courbe, frontiere(h, rayon, sin, cos), avant, arriere);
  }
  const axe = tourne([0, 0, 1]);
  for (let i = 1; i <= np; i++) {
    const a = -Math.PI / 2 + Math.PI * i / (np + 1);
    cercle(axe, r * Math.sin(a), r * Math.cos(a));
  }
  for (let i = 0; i < nm; i++) {
    const a = Math.PI * i / nm;
    cercle(tourne([-Math.sin(a), Math.cos(a), 0]), 0, r);
  }
  s.aretes(arriere, true);
  if (typeof s.O['style reseau'] === 'string') {
    const style = s.it.applique(s.O['style reseau'], { ...s.f, s: { ...s.f.s, trait: s.trait } }, s.env).s;
    s.peint(avant, { ...style, fond: null, motif: null, g2: null });
  } else s.aretes(avant, false);
}

function coupeSphere(s, r, [normal, constante]) {
  const norme = Math.hypot(...normal);
  if (!(norme > 0) || !Number.isFinite(norme + constante)) throw new ErreurTikz('Coupe de sphère : plan invalide.');
  const n = unite(normal);
  // Soustraire avant de normaliser préserve le contact des plans translatés.
  const h = (constante - pdt(normal, s.o)) / norme;
  const pied = add(s.o, n, h);
  const nom = s.O['nom coupe'], point = s.O['point coupe'];
  if (typeof s.O['nom pied'] === 'string') s.nomme(s.O['nom pied'].trim(), pied);
  const sin = pdt(n, s.v), cos = Math.hypot(...vec(n, s.v));
  const angle = s.num('angle coupe', 30) * DEG;
  const section = sectionRust(r, h, Math.atan2(sin, cos), angle);
  // L'arrondi ne doit pas changer une tangence en plan extérieur.
  const d = Math.abs(Math.abs(h) - r) < 1e-12 * r ? r : Math.abs(h);
  if (d > r) return;
  if (typeof nom === 'string') s.nomme(nom.trim(), pied);
  const style = typeof s.O['style coupe'] === 'string' ? s.O['style coupe'] : '';
  const defaut = { ...STYLE, col: s.f.s.col, ep: Math.max(.8, s.f.s.ep), an: s.f.s.an };
  const st = s.it.applique(style, { ...s.f, s: defaut }, s.env).s;
  const couleur = st.trait || st.col;
  if (d === r) {
    if (typeof point === 'string') s.nomme(point.trim(), pied);
    const taille = (1.5 + st.ep / 2) * s.it.px / s.it.k;
    const fond = couleur === 'none' ? st.fond : couleur;
    if (fond) s.peint([arc(s.P(pied), [taille, 0], [0, taille])], { ...st, trait: 'none', fond, of: st.od ?? st.op });
    return;
  }

  // Même construction avant le chargement du WASM, notamment pour l'export.
  const rayon = section?.[1] ?? r * Math.sqrt(((r - d) / r) * (1 + d / r));
  const axes = base(n, s.v);
  const courbe = ellipse(s, pied, axes, rayon);
  if (typeof point === 'string') {
    // Un point construit dans le plan garde sa position si la vue tourne.
    const x = Math.abs(n[0]) < .9 ? [1, 0, 0] : [0, 1, 0];
    const u = unite(add(x, n, -pdt(x, n))), w = vec(n, u);
    s.nomme(point.trim(), add(add(pied, u, rayon * Math.cos(angle)), w, rayon * Math.sin(angle)));
  }
  if (typeof nom === 'string') {
    // Les références historiques H1 à H72 restent valides, sans facetter le dessin.
    const u = horizontal(n), w = vec(n, u);
    for (let j = 0; j < 72; j++) {
      const a = j * 5 * DEG;
      s.nomme(nom.trim() + (j + 1), add(add(pied, u, rayon * Math.cos(a)), w, rayon * Math.sin(a)));
    }
  }
  const avant = [], arriere = [];
  const seuil = cos < 1e-12 ? frontiere(h, rayon, sin, cos) : section?.[8] ?? frontiere(h, rayon, sin, cos);
  partage(courbe, seuil, avant, arriere);
  if (!/(?:^|,)\s*fill\s*=\s*none\b/.test(style)) {
    s.peint([courbe()], { ...st, trait: 'none', fond: st.fond || (couleur === 'none' ? st.col : couleur), of: st.of ?? .22 });
  }
  if (couleur === 'none') return;
  // De profil, les deux demi-ellipses se confondent. Le trait avant suffit.
  if (Math.abs(sin) > 1e-12 && !['none', 'non', 'false'].includes(s.O.cachees)) {
    s.peint(arriere, { ...st, trait: couleur, fond: null, g2: null, tir: [3.4, 2.6] });
  }
  s.peint(avant, { ...st, trait: couleur, fond: null, g2: null, cap: 'round', join: 'round' });
}

export function dessineSphere(s, teinte) {
  const r = s.num('rayon', 1), style = s.f.s;
  if (!(r > 0) || !Number.isFinite(r)) throw new ErreurTikz('Le rayon de la sphère doit être positif.');
  if (s.O.garde) throw new ErreurTikz('garde ne s’applique pas à la sphère.');
  s.o = s.O.centre ? s.point(s.O.centre) : s.O.base ? add(s.point(s.O.base), [0, 0, r]) : [0, 0, 0];
  const a = horizontal(s.v);
  const contour = ellipse(s, s.o, [a, vec(s.v, a)], r)();
  if (s.fond || style.g2) {
    const degrade = s.fond && !style.g2 && !['non', 'false'].includes(s.O.ombrage) ? {
      g1: teinte(s.fond, 'rgb(255,255,255)', s.it.pal.theme === 'sombre' ? .16 : .7), gm: s.fond, // sur fond sombre, un reflet discret
      g2: teinte(s.fond, 'rgb(0,0,0)', .105), gd: 'b!',
    } : {};
    s.peint([contour], { trait: 'none', fond: s.fond, ...degrade });
  }
  reseau(s, r);
  if (s.trait) s.peint([contour], { trait: s.trait, fond: null, g2: null, motif: null });
  const plan = s.plan();
  if (plan) coupeSphere(s, r, plan);
  if (typeof s.O.sommets === 'string') s.nomme(s.O.sommets.trim(), s.o);
}
