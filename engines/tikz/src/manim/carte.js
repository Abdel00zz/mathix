// Dessine une scène Manim avec la carte graphique (WebGPU). Le moteur Rust a découpé l'image en carreaux de seize pixels
// (rendu/carreaux.rs) ; la carte calcule la part de chaque pixel que recouvrent la surface, le trait et le halo du tracé.
// Un seul appel de dessin par image. Sans WebGPU, moteur.js dessine sur un canevas ordinaire : l'image est la même.
const NUANCEUR = /* wgsl */ `
@group(0) @binding(0) var<uniform> taille: vec4f;
@group(0) @binding(1) var<storage, read> traits: array<vec4f>;
@group(0) @binding(2) var<storage, read> encres: array<vec4f>;
struct Carreau {
  @builtin(position) p: vec4f,
  @location(0) @interpolate(flat) genre: vec4u,
  @location(1) @interpolate(flat) suites: vec4u,
  @location(2) @interpolate(flat) coupe: vec2u,
}
@vertex fn sommet(@builtin(vertex_index) k: u32, @location(0) genre: vec4u, @location(1) suites: vec4u, @location(2) coupe: vec2u) -> Carreau {
  let coin = vec2f(f32(k & 1u) * f32(genre.y & 0xffffu), f32(k >> 1u));
  let p = 16. * (vec2f(f32(genre.x & 0xffffu), f32(genre.x >> 16u)) + coin);
  return Carreau(vec4f(p.x * taille.x - 1., 1. - p.y * taille.y, 0., 1.), genre, suites, coupe);
}
fn tour(n: u32) -> f32 { return f32(n >> 16u) - 32768.; }
/// Part du pixel posé en « p » qui est dans la surface : l'aire exacte, bord par bord.
fn surface(debut: u32, n: u32, fond: f32, p: vec2f) -> f32 {
  var aire = fond;
  for (var i = debut; i < debut + n; i++) {
    let t = traits[i];
    let d = t.zw - t.xy;
    let y = t.y - p.y;
    let y0 = clamp(y, 0., 1.);
    let y1 = clamp(y + d.y, 0., 1.);
    if (y0 == y1) { continue; }
    let x = t.x - p.x;
    let x0 = x + (y0 - y) / d.y * d.x;
    let x1 = x + (y1 - y) / d.y * d.x;
    let g = min(min(x0, x1), 1.) - 1e-6;
    let l = max(x0, x1);
    let b = min(l, 1.);
    let c = max(b, 0.);
    let e = max(g, 0.);
    aire += (b + .5 * (e * e - c * c) - g) / (l - g) * (y1 - y0);
  }
  return min(abs(aire), 1.);
}
/// Part du pixel du bon côté d'une droite : l'aire exacte. « d » : distance du centre du pixel à la droite, « n » : sa normale.
fn demi(d: f32, n: vec2f) -> f32 {
  let a = max(abs(n.x), abs(n.y));
  let b = min(abs(n.x), abs(n.y));
  let s = abs(d);
  let reste = max(.5 * (a + b) - s, 0.);
  let u = select(1. - reste * reste / max(2. * a * b, 1e-9), .5 + s / a, s <= .5 * (a - b));
  return select(1. - u, u, d > 0.);
}
/// Part recouverte par une bande de demi-largeur « h », à la distance « r » de son milieu.
fn bande(h: f32, r: f32, n: vec2f) -> f32 { return demi(h - r, n) - demi(-h - r, n); }
/// Ce qu'un plan de coupe laisse voir ; nul, il ne coupe rien.
fn garde(plan: vec4f, q: vec2f) -> f32 { return select(demi(dot(q - plan.xy, plan.zw), plan.zw), 1., all(plan.zw == vec2f())); }
fn teinte(e: u32, plein: bool, q: vec2f) -> vec4f {
  let c = encres[e + select(0u, 1u, plein)];
  // Zéro : une seule teinte. Sinon, un de plus que les deux parts d'opacité du trait, sur 8 bits chacune.
  let parts = encres[e + 2u].w;
  if (parts <= 0.) { return c; }
  let d = encres[e + 3u];
  let v = d.zw - d.xy;
  let t = clamp(dot(q - d.xy, v) / max(dot(v, v), 1e-9), 0., 1.);
  let a = encres[e + 4u];
  let b = encres[e + 5u];
  // Teintes intermédiaires, à intervalles égaux, rangées à la suite : celle du trait, puis celle du fond.
  let n = u32(parts) - 1u;
  let nb = n >> 16u;
  let u = t * f32(nb + 1u);
  let k = min(u32(u), nb);
  let cote = select(0u, 1u, plein);
  let depart = select(encres[e + 4u + 2u * k + cote].rgb, c.rgb, k == 0u);
  let arrivee = select(encres[e + 6u + 2u * k + cote].rgb, select(a.rgb, b.rgb, plein), k == nb);
  let part = select(mix(f32(n & 255u), f32((n >> 8u) & 255u), t) / 255., mix(a.w, b.w, t), plein);
  return vec4f(mix(depart, arrivee, u - f32(k)), c.a * part);
}
/// Teinte d'un trait qui la porte le long de son chemin, au rang « t » : ses arrêts se suivent à intervalles égaux.
fn le_long(e: u32, t: f32) -> vec4f {
  let nb = u32(max(-encres[e + 2u].w, 2.)) - 1u;
  let u = clamp(t, 0., 1.) * f32(nb);
  let k = min(u32(u), nb - 1u);
  let c = mix(encres[e + 3u + k], encres[e + 4u + k], u - f32(k));
  return vec4f(c.rgb, c.a * encres[e].a);
}
fn pose(dessous: vec4f, c: vec3f, a: f32) -> vec4f { return vec4f(c * a, a) + dessous * (1. - a); }
@fragment fn couleur(k: Carreau) -> @location(0) vec4f {
  let q = k.p.xy;
  let coin = floor(q);
  let coupe = k.coupe.y & 0xffffu;
  // Formes collées : leurs parts du pixel s'ajoutent, et le fond ne passe plus entre elles (rendu/mosaique.rs).
  if ((k.genre.w & 4u) != 0u) {
    var somme = 0.;
    var c = vec4f();
    for (var i = k.suites.x; i < k.suites.x + k.suites.y; i++) {
      let m = traits[i];
      let part = surface(u32(m.x), u32(m.y), m.z, coin);
      let f = teinte(u32(m.w), true, q);
      somme += part;
      c += vec4f(f.rgb, 1.) * f.a * part;
    }
    c /= max(somme, 1.);
    if (coupe > 0u) { c *= surface(k.coupe.x, coupe, tour(k.coupe.y), coin); }
    return c;
  }
  let e = k.genre.z;
  let reglage = encres[e + 2u];
  var r = 1e9;
  var trait_ = 0.;
  // Deux passages du même trait, de part et d'autre du centre du pixel, s'y ajoutent sans laisser de jour.
  var proche = 0.;
  var autre = 0.;
  var face = vec2f();
  // Un trait dont la teinte suit le chemin : ses passages viennent du plus récent au plus ancien, chacun sous les autres.
  let long = (k.genre.w & 2u) != 0u;
  let pas = select(select(1u, 3u, (k.genre.w & 1u) == 1u), 4u, long);
  var suite = vec4f();
  var reste_long = 1.;
  var vu = -1.;
  var pres = 1e9;
  var rang = 0.;
  var rang_r = 0.;
  let fin = k.suites.z + k.suites.w - 2u * (k.genre.w >> 8u);
  for (var i = k.suites.z; i < fin; i += pas) {
    let t = traits[i];
    let d = t.zw - t.xy;
    let ou = clamp(dot(q - t.xy, d) / max(dot(d, d), 1e-12), 0., 1.);
    let vers = t.xy + d * ou - q;
    let loin = length(vers);
    if (long) {
      let s = traits[i + 3u].xy;
      if (abs(s.y - vu) > 1e-6) {
        let c = le_long(e, rang);
        let part = min(proche + autre, 1.);
        suite += reste_long * part * vec4f(c.rgb * c.a, c.a);
        reste_long *= 1. - part;
        proche = 0.; autre = 0.; face = vec2f(); pres = 1e9;
      }
      vu = s.x;
      let ici = mix(s.x, s.y, ou);
      if (loin < pres) { pres = loin; rang = ici; }
      if (loin < r) { rang_r = ici; }
    }
    r = min(r, loin);
    if (loin >= reglage.x + .71) { continue; }
    let n = select(select(vec2f(d.y, -d.x) / max(length(d), 1e-9), vec2f(1., 0.), all(d == vec2f())), vers / max(loin, 1e-9), loin > 1e-3);
    var part = bande(reglage.x, loin, n);
    // Bout plat : ce qui dépasse la fin du trait est coupé.
    if (pas >= 3u) { part *= garde(traits[i + 1u], q) * garde(traits[i + 2u], q); }
    if (part <= 0.) { continue; }
    if (all(face == vec2f())) { face = n; }
    let contre = smoothstep(.3, .7, -dot(n, face));
    proche = max(proche, part * (1. - contre));
    autre = max(autre, part * contre);
  }
  trait_ = min(proche + autre, 1.);
  // Angles vifs, rangés après les traits : le point, la fin de la ligne qui arrive, le début de celle qui repart.
  for (var i = fin; i < k.suites.z + k.suites.w; i += 2u) {
    let v = traits[i];
    let s = traits[i + 1u];
    let p = q - v.xy;
    let m = v.zw - s.xy;
    // Hors du quartier de l'angle, le trait lui-même suffit.
    if (dot(p, v.zw) < -.5 || dot(p, s.xy) > .5) { continue; }
    let h = reglage.x;
    let dehors = min(demi(h - s.z * dot(p, vec2f(v.w, -v.z)), v.zw), demi(h - s.z * dot(p, vec2f(s.y, -s.x)), s.xy));
    trait_ = max(trait_, dehors * clamp(dot(p, m) / max(length(m), 1e-6) + .5, 0., 1.) * min(1., 2. * h));
  }
  var encre = teinte(e, false, q);
  if (long) {
    let c = le_long(e, rang);
    suite += reste_long * trait_ * vec4f(c.rgb * c.a, c.a);
    encre = le_long(e, rang_r);
  }
  let fond = teinte(e, true, q);
  var c = vec4f();
  if (reglage.y > 0. && k.suites.w > 0u) {
    // Halo : douze traits superposés, de plus en plus fins et présents. Une seule couleur : leurs voiles se multiplient.
    let lueur = select(fond, encre, reglage.x > 0.);
    var reste = 1.;
    for (var j = 0; j < 12; j++) {
      let u = f32(j + 1) / 12.;
      reste *= 1. - lueur.a * .3 * reglage.z * u * u * bande(reglage.x + reglage.y * .5 * (1. - f32(j) / 12.), r, vec2f(1., 0.));
    }
    c = pose(c, lueur.rgb, 1. - reste);
  }
  if (fond.a > 0.) {
    let n = tour(k.genre.y);
    var part = min(abs(n), 1.);
    if (k.suites.y > 0u) { part = surface(k.suites.x, k.suites.y, n, coin); }
    c = pose(c, fond.rgb, fond.a * part);
  }
  if (long) { c = suite + c * (1. - suite.a); } else if (k.suites.w > 0u) { c = pose(c, encre.rgb, encre.a * trait_); }
  if (coupe > 0u) { c *= surface(k.coupe.x, coupe, tour(k.coupe.y), coin); }
  return c;
}`;

/** Surfaces lisses : la lumière est calculée en chaque pixel, à partir des normales des coins (rendu/toiles.rs). */
const TOILES = /* wgsl */ `
struct Scene { taille: vec4f, lampe: vec4f }
@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var creux: texture_depth_2d;
struct Bout {
  @invariant @builtin(position) p: vec4f,
  @location(0) n: vec2f,
  @location(1) loin: f32,
  @location(2) @interpolate(flat) ab: vec4f,
  @location(3) @interpolate(flat) cd: vec4f,
  @location(4) @interpolate(flat) fond: vec4f,
  @location(5) @interpolate(flat) encre: vec4f,
  @location(6) @interpolate(flat) reglage: vec4f,
  @location(7) nue: vec3f,
}
fn nue(x: f32) -> vec3f { return unpack4x8unorm(u32(x)).zyx; }
@vertex fn sommet(@builtin(vertex_index) k: u32, @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) d: vec4f, @location(4) fond: vec4f, @location(5) encre: vec4f, @location(6) reglage: vec4f, @location(7) prof: vec4f) -> Bout {
  var s = a;
  var z = prof.x;
  var loin = 0.;
  var teinte = fond.rgb;
  if (reglage.w != 1.) {
    var coin = 0u;
    if (k == 1u) { s = b; coin = 1u; } else if (k == 2u) { s = d; coin = 3u; } else if (k == 3u) { s = c; coin = 2u; }
    z = prof[coin];
    // Chaque coin a sa teinte : l'opacité a pris la place du contour.
    if (reglage.w == 2.) { teinte = nue(fond[coin]); }
  } else {
    // Ourlet : une bande étroite vers le dehors, le long d'un bord libre.
    if ((k & 1u) == 1u) { s = b; z = prof.y; }
    if (k >= 2u) { loin = c.z; z += prof.z; s = vec4f(s.xy + c.xy * c.z, s.zw); }
  }
  return Bout(vec4f(s.x * scene.taille.x - 1., 1. - s.y * scene.taille.y, z, 1.), s.zw, loin, vec4f(a.xy, b.xy), vec4f(c.xy, d.xy), fond, encre, reglage, teinte);
}
/** Avant de peindre : la profondeur de la surface opaque la plus proche, en chaque pixel. Ourlets et voiles n'y comptent pas. */
@vertex fn creuse(@builtin(vertex_index) k: u32, @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) d: vec4f, @location(4) fond: vec4f, @location(6) reglage: vec4f, @location(7) prof: vec4f) -> @invariant @builtin(position) vec4f {
  if (reglage.w == 1. || select(fond.a, reglage.y, reglage.w == 2.) < .995) { return vec4f(-2., -2., 0., 1.); }
  var s = a;
  var z = prof.x;
  if (k == 1u) { s = b; z = prof.y; } else if (k == 2u) { s = d; z = prof.w; } else if (k == 3u) { s = c; z = prof.z; }
  return vec4f(s.x * scene.taille.x - 1., 1. - s.y * scene.taille.y, z, 1.);
}
fn pente(q: vec2i, d: f32, pas: vec2i) -> f32 {
  let a = textureLoad(creux, q + pas, 0) - d;
  let b = d - textureLoad(creux, q - pas, 0);
  return select(b, a, abs(a) < abs(b));
}
/** Part visible d'un point : tout s'il est devant, rien s'il est caché, un pixel de passage là où deux surfaces se croisent. */
fn visible(p: vec4f, sens: vec2f) -> f32 {
  let q = vec2i(p.xy);
  let d = textureLoad(creux, q, 0);
  let e = p.z - d;
  if (e > -(1e-9 + 5e-7 * p.z)) { return 1.; }
  return clamp(1. + e / max(length(sens - vec2f(pente(q, d, vec2i(1, 0)), pente(q, d, vec2i(0, 1)))), 1e-9), 0., 1.);
}
fn segment(p: vec2f, a: vec2f, b: vec2f) -> f32 { let d = b - a; return distance(p, a + d * clamp(dot(p - a, d) / max(dot(d, d), 1e-9), 0., 1.)); }
fn pose(dessous: vec4f, c: vec3f, a: f32) -> vec4f { return vec4f(c * a, a) + dessous * (1. - a); }
@fragment fn couleur(k: Bout) -> @location(0) vec4f {
  let vu = visible(k.p, vec2f(dpdx(k.p.z), dpdy(k.p.z)));
  if (vu <= 0.) { discard; }
  let n = normalize(vec3f(k.n, sqrt(max(0., 1. - dot(k.n, k.n))) + 1e-4));
  let lampe = scene.lampe.xyz;
  let jour = max(dot(n, lampe), 0.);
  let eclat = pow(max(dot(n, normalize(lampe + vec3f(0., 0., 1.))), 0.), 24.);
  let teinte = mix(min(k.nue * (.58 + .46 * jour), vec3f(1.)), vec3f(1.), .3 * eclat + .06 * jour);
  // Une paroi mince cache d'autant plus qu'on la regarde de biais.
  var part = select(k.fond.a, k.reglage.y, k.reglage.w == 2.);
  if (part < .995) { part = 1. - pow(1. - part, 1. / max(n.z, .16)); }
  if (k.reglage.w == 1.) {
    if (k.reglage.y > 0.) { return vu * pose(vec4f(), k.encre.rgb, k.encre.a * clamp(k.reglage.y - k.loin + .5, 0., 1.)); }
    return vu * pose(vec4f(), teinte, part * clamp(1. - k.loin, 0., 1.));
  }
  var c = pose(vec4f(), teinte, part);
  let masque = u32(k.reglage.z);
  var trait_ = 0.;
  let coins = array<vec2f, 4>(k.ab.xy, k.ab.zw, k.cd.xy, k.cd.zw);
  if (masque != 0u) { for (var i = 0u; i < 4u; i++) {
    let bord = ((masque >> i) & 1u) == 1u && k.reglage.y > 0. && k.reglage.w == 0.;
    let ligne = ((masque >> (i + 4u)) & 1u) == 1u && k.reglage.x > 0.;
    if (!bord && !ligne) { continue; }
    let r = segment(k.p.xy, coins[i], coins[(i + 1u) & 3u]);
    if (bord) { trait_ = max(trait_, clamp(k.reglage.y - r + .5, 0., 1.)); }
    if (ligne) { trait_ = max(trait_, clamp(k.reglage.x - r + .5, 0., 1.) * min(1., 2. * k.reglage.x)); }
  } }
  if (trait_ > 0.) { c = pose(c, k.encre.rgb, k.encre.a * trait_); }
  return vu * c;
}`;

/** L'image d'un champ, vue en perspective s'il le faut, et adoucie entre ses points (rendu/images.rs). */
const IMAGES = /* wgsl */ `
@group(0) @binding(0) var<uniform> taille: vec4f;
@group(1) @binding(0) var points: texture_2d<f32>;
@group(1) @binding(1) var filtre: sampler;
struct Coin { @builtin(position) p: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) cadre: vec4f, @location(2) @interpolate(flat) force: f32 }
@vertex fn sommet(@builtin(vertex_index) k: u32, @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f, @location(3) cadre: vec4f, @location(4) reglage: vec4f) -> Coin {
  let coins = array<vec3f, 4>(a.xyz, vec3f(a.w, b.xy), vec3f(c.yzw), vec3f(b.zw, c.x));
  let uvs = array<vec2f, 4>(vec2f(0., 0.), vec2f(1., 0.), vec2f(0., 1.), vec2f(1., 1.));
  let s = coins[k];
  return Coin(vec4f((s.x * taille.x - 1.) * s.z, (1. - s.y * taille.y) * s.z, 0., s.z), uvs[k], cadre, reglage.x);
}
/// Une courbe douce par les points voisins (Catmull et Rom), en neuf lectures.
fn douce(uv: vec2f) -> vec4f {
  let n = vec2f(textureDimensions(points));
  let p = uv * n - .5;
  let i = floor(p);
  let f = p - i;
  let w0 = f * (-.5 + f * (1. - .5 * f));
  let w1 = 1. + f * f * (-2.5 + 1.5 * f);
  let w2 = f * (.5 + f * (2. - 1.5 * f));
  let w3 = f * f * (-.5 + .5 * f);
  let m = w1 + w2;
  let x = array<vec2f, 3>((i - .5) / n, (i + .5 + w2 / m) / n, (i + 2.5) / n);
  let w = array<vec2f, 3>(w0, m, w3);
  var c = vec4f();
  for (var j = 0; j < 3; j++) { for (var k = 0; k < 3; k++) { c += w[k].x * w[j].y * textureSampleLevel(points, filtre, vec2f(x[k].x, x[j].y), 0.); } }
  return clamp(c, vec4f(), vec4f(1.));
}
fn dans(p: vec2f, cadre: vec4f) -> f32 { return f32(all(p >= cadre.xy) && all(p <= cadre.zw)); }
@fragment fn couleur(k: Coin) -> @location(0) vec4f {
  let bord = min(k.uv, 1. - k.uv) / max(fwidth(k.uv), vec2f(1e-9));
  let c = douce(k.uv);
  let a = c.a * k.force * clamp(min(bord.x, bord.y) + .5, 0., 1.) * dans(k.p.xy, k.cadre);
  return vec4f(c.rgb * a, a);
}`;
/** Des grains : disques ou billes éclairées, avec leur halo. */
const GRAINS = /* wgsl */ `
struct Scene { taille: vec4f, lampe: vec4f }
@group(0) @binding(0) var<uniform> scene: Scene;
struct Grain { @builtin(position) p: vec4f, @location(0) d: vec2f, @location(1) @interpolate(flat) rayon: f32, @location(2) @interpolate(flat) teinte: vec3f, @location(3) @interpolate(flat) reglage: vec4f, @location(4) @interpolate(flat) cadre: vec4f }
@vertex fn sommet(@builtin(vertex_index) k: u32, @location(0) g: vec4f, @location(1) reglage: vec4f, @location(2) cadre: vec4f) -> Grain {
  let d = (vec2f(f32(k & 1u), f32(k >> 1u)) * 2. - 1.) * (g.z + .5 * reglage.z + 1.);
  let s = g.xy + d;
  return Grain(vec4f(s.x * scene.taille.x - 1., 1. - s.y * scene.taille.y, 0., 1.), d, g.z, unpack4x8unorm(u32(g.w)).zyx, reglage, cadre);
}
@fragment fn couleur(k: Grain) -> @location(0) vec4f {
  let r = length(k.d);
  // Un grain plus fin qu'un point de l'écran pâlit au lieu de scintiller.
  let part = clamp(k.rayon - r + .5, 0., 1.) * min(1., 2. * k.rayon);
  var c = k.teinte;
  if (k.reglage.y > 0. && k.rayon > 1.5) {
    let q = k.d / k.rayon;
    let n = vec3f(q.x, -q.y, sqrt(max(0., 1. - dot(q, q))));
    let lampe = scene.lampe.xyz;
    c = mix(min(c * (.42 + .68 * max(dot(n, lampe), 0.)), vec3f(1.)), vec3f(1.), .45 * pow(max(dot(n, normalize(lampe + vec3f(0., 0., 1.))), 0.), 32.));
  }
  let loin = clamp(1. - (r - k.rayon) / max(.5 * k.reglage.z, 1e-6), 0., 1.);
  let a = max(part, select(0., .75 * k.reglage.w * loin * loin, k.reglage.z > 0.)) * k.reglage.x * f32(all(k.p.xy >= k.cadre.xy) && all(k.p.xy <= k.cadre.zw));
  return vec4f(c * a, a);
}`;

const NOMBRES = 10, TOILE = 32, TABLEAU = 24, GRAIN = 12; // par carreau : voir CARREAU dans rendu/carreaux.rs
let promesse;
async function ouvre() {
  const adaptateur = await globalThis.navigator?.gpu?.requestAdapter();
  // Une carte imitée par le processeur irait moins vite que le canevas ordinaire.
  if (!adaptateur || adaptateur.info?.isFallbackAdapter || adaptateur.isFallbackAdapter) return null;
  const appareil = await adaptateur.requestDevice(), format = navigator.gpu.getPreferredCanvasFormat(), module = appareil.createShaderModule({ code: NUANCEUR });
  const melange = { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' };
  const dessin = await appareil.createRenderPipelineAsync({
    layout: 'auto',
    vertex: { module, entryPoint: 'sommet', buffers: [{ arrayStride: 4 * NOMBRES, stepMode: 'instance', attributes: [{ shaderLocation: 0, offset: 0, format: 'uint32x4' }, { shaderLocation: 1, offset: 16, format: 'uint32x4' }, { shaderLocation: 2, offset: 32, format: 'uint32x2' }] }] },
    fragment: { module, entryPoint: 'couleur', targets: [{ format, blend: { color: melange, alpha: melange } }] },
    primitive: { topology: 'triangle-strip' },
  });
  const toiles = appareil.createShaderModule({ code: TOILES });
  const coins = [{ arrayStride: 4 * TOILE, stepMode: 'instance', attributes: Array.from({ length: 8 }, (_, k) => ({ shaderLocation: k, offset: 16 * k, format: 'float32x4' })) }];
  const creux = await appareil.createRenderPipelineAsync({
    layout: 'auto',
    vertex: { module: toiles, entryPoint: 'creuse', buffers: coins },
    depthStencil: { format: 'depth32float', depthWriteEnabled: true, depthCompare: 'greater' },
    primitive: { topology: 'triangle-strip' },
  });
  const surfaces = await appareil.createRenderPipelineAsync({
    layout: 'auto',
    vertex: { module: toiles, entryPoint: 'sommet', buffers: coins },
    fragment: { module: toiles, entryPoint: 'couleur', targets: [{ format, blend: { color: melange, alpha: melange } }] },
    primitive: { topology: 'triangle-strip' },
  });
  // Les simulations ne servent pas à toutes les scènes : leurs programmes se construisent à la première qui en montre une.
  const instances = (code, nombres) => {
    const module = appareil.createShaderModule({ code });
    return appareil.createRenderPipeline({
      layout: 'auto',
      vertex: { module, entryPoint: 'sommet', buffers: [{ arrayStride: 4 * nombres, stepMode: 'instance', attributes: Array.from({ length: Math.min(5, nombres / 4) }, (_, k) => ({ shaderLocation: k, offset: 16 * k, format: 'float32x4' })) }] },
      fragment: { module, entryPoint: 'couleur', targets: [{ format, blend: { color: melange, alpha: melange } }] },
      primitive: { topology: 'triangle-strip' },
    });
  };
  let images, grains, filtre;
  const carte = {
    get images() { return images ??= instances(IMAGES, TABLEAU); },
    get grains() { return grains ??= instances(GRAINS, GRAIN); },
    get filtre() { return filtre ??= appareil.createSampler({ magFilter: 'linear', minFilter: 'linear' }); },
    appareil, format, dessin, creux, toiles: surfaces, perdue: false, surfaces: new Set() };
  appareil.lost.then(() => { carte.perdue = true; promesse = null; for (const s of [...carte.surfaces]) s.reprend(); });
  return carte;
}
/** La carte graphique, partagée par toutes les figures de la page ; `null` si l'appareil n'en offre pas. */
export function ouvrirCarte() { return promesse ??= ouvre().catch(() => null); }

/** Dernière surface nourrie par chaque scène : elle seule garde ce qui n'a pas changé d'une image à l'autre. */
const nourrie = new WeakMap();
/**
 * Fait de `canvas` une surface dessinée par la carte ; `null` si elle refuse. Elle se passe à `film.dessine` à la place
 * d'un contexte 2D. `perdue(vivante)` : la carte est partie ; une autre a pris le relais, ou il faut un canevas ordinaire.
 */
export function surfaceDeCarte(carte, canvas, nu, perdue) {
  const ctx = canvas.getContext('webgpu');
  if (!ctx) return null;
  let tampons = [], liens = null, lien = null, fosse = null, propres = [], textures = [], taille = null, ferme = false, essais = 0;
  const regle = () => {
    ctx.configure({ device: carte.appareil, format: carte.format, alphaMode: nu ? 'premultiplied' : 'opaque' });
    taille = carte.appareil.createBuffer({ size: 32, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
    tampons = [];
    liens = lien = fosse = null;
    propres = [];
    textures = [];
    carte.surfaces.add(s);
  };
  /** Donne à la carte les points du `k`-ième champ ; elle garde ceux qui n'ont pas changé. */
  const texture = (e, k, x) => {
    const { appareil } = carte, [l, h, debut, a, b] = x.subarray(17, 22), cle = `${a} ${b}`;
    let t = textures[k];
    if (!t || t.l !== l || t.h !== h) {
      t?.points.destroy();
      const points = appareil.createTexture({ size: [l, h], format: 'rgba8unorm', usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST });
      t = textures[k] = { l, h, cle: '', points, lien: appareil.createBindGroup({ layout: carte.images.getBindGroupLayout(1), entries: [{ binding: 0, resource: points.createView() }, { binding: 1, resource: carte.filtre }] }) };
    }
    if (t.cle !== cle) { appareil.queue.writeTexture({ texture: t.points }, e.memory.buffer, { offset: e.manim_pixels() + 4 * debut, bytesPerRow: 4 * l }, [l, h]); t.cle = cle; }
    return t.lien;
  };
  /** Profondeur de l'image, à la taille du canevas ; elle ne sert qu'aux scènes qui ont des surfaces. */
  const profondeur = () => {
    const { appareil } = carte, l = canvas.width, h = canvas.height;
    if (fosse?.l !== l || fosse.h !== h) {
      fosse?.image.destroy();
      const image = appareil.createTexture({ size: [l, h], format: 'depth32float', usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING }), vue = image.createView();
      fosse = { l, h, image, vue, avant: appareil.createBindGroup({ layout: carte.creux.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: taille } }] }) };
      lien = appareil.createBindGroup({ layout: carte.toiles.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: taille } }, { binding: 1, resource: vue }] });
    }
    return fosse;
  };
  const s = {
    canvas,
    /** Montre l'image que le moteur `e` vient de calculer. `fond` : sa couleur, ou -1 pour laisser voir la page. */
    montre(e, fond) {
      if (carte.perdue || ferme) return;
      const { appareil, dessin } = carte, file = appareil.queue, neuve = nourrie.get(e) !== s;
      e.manim_prepare();
      nourrie.set(e, s);
      for (const k of [0, 1, 2, 3, 5, 6]) {
        const n = 4 * e.manim_suite_taille(k), droits = k === 1 || k === 2;
        if (k > 2 && !n) continue; // ni surface lisse, ni simulation
        let garde = neuve ? 0 : 4 * e.manim_suite_garde(k);
        if (!tampons[k] || tampons[k].size < n) {
          tampons[k]?.destroy();
          tampons[k] = appareil.createBuffer({ size: Math.max(4096, 2 ** Math.ceil(Math.log2(n || 1))), usage: (droits ? GPUBufferUsage.STORAGE : GPUBufferUsage.VERTEX) | GPUBufferUsage.COPY_DST });
          if (droits) liens = null;
          garde = 0;
        }
        if (n > garde) file.writeBuffer(tampons[k], garde, e.memory.buffer, e.manim_suite(k) + garde, n - garde);
      }
      file.writeBuffer(taille, 0, new Float32Array([2 / canvas.width, 2 / canvas.height, 0, 0, e.manim_lampe(0), e.manim_lampe(1), e.manim_lampe(2), 0]));
      liens ??= appareil.createBindGroup({ layout: dessin.getBindGroupLayout(0), entries: [taille, tampons[1], tampons[2]].map((buffer, binding) => ({ binding, resource: { buffer } })) });
      const ordre = appareil.createCommandEncoder(), clearValue = fond < 0 ? [0, 0, 0, 0] : [(fond >> 16) / 255, ((fond >> 8) & 255) / 255, (fond & 255) / 255, 1];
      const nappes = e.manim_suite_taille(3) / TOILE;
      if (nappes) {
        const { vue, avant } = profondeur(), p = ordre.beginRenderPass({ colorAttachments: [], depthStencilAttachment: { view: vue, depthClearValue: 0, depthLoadOp: 'clear', depthStoreOp: 'store' } });
        p.setPipeline(carte.creux);
        p.setBindGroup(0, avant);
        p.setVertexBuffer(0, tampons[3]);
        p.draw(4, nappes);
        p.end();
      }
      const passe = ordre.beginRenderPass({ colorAttachments: [{ view: ctx.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store', clearValue }] });
      // Traits et surfaces alternent, du plus loin au plus près : chaque ligne donne le genre, le début et la fin.
      const suite = new Uint32Array(e.memory.buffer, e.manim_suite(4), e.manim_suite_taille(4));
      for (let i = 0; i < suite.length; i += 3) {
        const [genre, debut, fin] = suite.subarray(i, i + 3);
        const plan = [dessin, carte.toiles, genre === 2 && carte.images, genre === 3 && carte.grains][genre];
        passe.setPipeline(plan);
        if (genre > 1) propres[genre] ??= appareil.createBindGroup({ layout: plan.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: taille } }] });
        passe.setBindGroup(0, genre > 1 ? propres[genre] : genre ? lien : liens);
        passe.setVertexBuffer(0, tampons[[0, 3, 5, 6][genre]]);
        if (genre !== 2) { passe.draw(4, fin - debut, 0, debut); continue; }
        // Chaque champ a ses propres points : un dessin par image.
        const nombres = new Float32Array(e.memory.buffer, e.manim_suite(5), e.manim_suite_taille(5));
        for (let k = debut; k < fin; k++) { passe.setBindGroup(1, texture(e, k, nombres.subarray(TABLEAU * k, TABLEAU * (k + 1)))); passe.draw(4, 1, 0, k); }
      }
      passe.end();
      file.submit([ordre.finish()]);
    },
    /** La carte est partie (mise en veille, pilote relancé) : on en demande une autre, deux fois au plus. */
    async reprend() {
      if (ferme) return;
      const autre = essais++ < 2 ? await ouvrirCarte() : null;
      if (ferme) return;
      if (autre) { carte = autre; regle(); }
      perdue?.(!!autre);
    },
    ferme() { ferme = true; carte.surfaces.delete(s); for (const t of [...tampons, taille, fosse?.image, ...textures.map((x) => x?.points)]) t?.destroy(); ctx.unconfigure(); },
  };
  regle();
  return s;
}
