var Je=`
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
/// Part du pixel pos\xE9 en \xAB p \xBB qui est dans la surface : l'aire exacte, bord par bord.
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
/// Part du pixel du bon c\xF4t\xE9 d'une droite : l'aire exacte. \xAB d \xBB : distance du centre du pixel \xE0 la droite, \xAB n \xBB : sa normale.
fn demi(d: f32, n: vec2f) -> f32 {
  let a = max(abs(n.x), abs(n.y));
  let b = min(abs(n.x), abs(n.y));
  let s = abs(d);
  let reste = max(.5 * (a + b) - s, 0.);
  let u = select(1. - reste * reste / max(2. * a * b, 1e-9), .5 + s / a, s <= .5 * (a - b));
  return select(1. - u, u, d > 0.);
}
/// Part recouverte par une bande de demi-largeur \xAB h \xBB, \xE0 la distance \xAB r \xBB de son milieu.
fn bande(h: f32, r: f32, n: vec2f) -> f32 { return demi(h - r, n) - demi(-h - r, n); }
/// Ce qu'un plan de coupe laisse voir ; nul, il ne coupe rien.
fn garde(plan: vec4f, q: vec2f) -> f32 { return select(demi(dot(q - plan.xy, plan.zw), plan.zw), 1., all(plan.zw == vec2f())); }
fn teinte(e: u32, plein: bool, q: vec2f) -> vec4f {
  let c = encres[e + select(0u, 1u, plein)];
  // Z\xE9ro : une seule teinte. Sinon, un de plus que les deux parts d'opacit\xE9 du trait, sur 8 bits chacune.
  let parts = encres[e + 2u].w;
  if (parts <= 0.) { return c; }
  let d = encres[e + 3u];
  let v = d.zw - d.xy;
  let t = clamp(dot(q - d.xy, v) / max(dot(v, v), 1e-9), 0., 1.);
  let a = encres[e + 4u];
  let b = encres[e + 5u];
  // Teintes interm\xE9diaires, \xE0 intervalles \xE9gaux, rang\xE9es \xE0 la suite : celle du trait, puis celle du fond.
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
/// Teinte d'un trait qui la porte le long de son chemin, au rang \xAB t \xBB : ses arr\xEAts se suivent \xE0 intervalles \xE9gaux.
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
  // Formes coll\xE9es : leurs parts du pixel s'ajoutent, et le fond ne passe plus entre elles (rendu/mosaique.rs).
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
  // Deux passages du m\xEAme trait, de part et d'autre du centre du pixel, s'y ajoutent sans laisser de jour.
  var proche = 0.;
  var autre = 0.;
  var face = vec2f();
  // Un trait dont la teinte suit le chemin : ses passages viennent du plus r\xE9cent au plus ancien, chacun sous les autres.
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
    // Bout plat : ce qui d\xE9passe la fin du trait est coup\xE9.
    if (pas >= 3u) { part *= garde(traits[i + 1u], q) * garde(traits[i + 2u], q); }
    if (part <= 0.) { continue; }
    if (all(face == vec2f())) { face = n; }
    let contre = smoothstep(.3, .7, -dot(n, face));
    proche = max(proche, part * (1. - contre));
    autre = max(autre, part * contre);
  }
  trait_ = min(proche + autre, 1.);
  // Angles vifs, rang\xE9s apr\xE8s les traits : le point, la fin de la ligne qui arrive, le d\xE9but de celle qui repart.
  for (var i = fin; i < k.suites.z + k.suites.w; i += 2u) {
    let v = traits[i];
    let s = traits[i + 1u];
    let p = q - v.xy;
    let m = v.zw - s.xy;
    // Hors du quartier de l'angle, le trait lui-m\xEAme suffit.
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
    // Halo : douze traits superpos\xE9s, de plus en plus fins et pr\xE9sents. Une seule couleur : leurs voiles se multiplient.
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
}`,Xe=`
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
    // Chaque coin a sa teinte : l'opacit\xE9 a pris la place du contour.
    if (reglage.w == 2.) { teinte = nue(fond[coin]); }
  } else {
    // Ourlet : une bande \xE9troite vers le dehors, le long d'un bord libre.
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
/** Part visible d'un point : tout s'il est devant, rien s'il est cach\xE9, un pixel de passage l\xE0 o\xF9 deux surfaces se croisent. */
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
}`,Ye=`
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
}`,Ze=`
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
  // Un grain plus fin qu'un point de l'\xE9cran p\xE2lit au lieu de scintiller.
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
}`;var _e;async function Qe(){let t=await globalThis.navigator?.gpu?.requestAdapter();if(!t||t.info?.isFallbackAdapter||t.isFallbackAdapter)return null;let e=await t.requestDevice(),n=navigator.gpu.getPreferredCanvasFormat(),c=e.createShaderModule({code:Je}),u={srcFactor:"one",dstFactor:"one-minus-src-alpha",operation:"add"},r=await e.createRenderPipelineAsync({layout:"auto",vertex:{module:c,entryPoint:"sommet",buffers:[{arrayStride:40,stepMode:"instance",attributes:[{shaderLocation:0,offset:0,format:"uint32x4"},{shaderLocation:1,offset:16,format:"uint32x4"},{shaderLocation:2,offset:32,format:"uint32x2"}]}]},fragment:{module:c,entryPoint:"couleur",targets:[{format:n,blend:{color:u,alpha:u}}]},primitive:{topology:"triangle-strip"}}),s=e.createShaderModule({code:Xe}),a=[{arrayStride:128,stepMode:"instance",attributes:Array.from({length:8},(h,x)=>({shaderLocation:x,offset:16*x,format:"float32x4"}))}],f=await e.createRenderPipelineAsync({layout:"auto",vertex:{module:s,entryPoint:"creuse",buffers:a},depthStencil:{format:"depth32float",depthWriteEnabled:!0,depthCompare:"greater"},primitive:{topology:"triangle-strip"}}),p=await e.createRenderPipelineAsync({layout:"auto",vertex:{module:s,entryPoint:"sommet",buffers:a},fragment:{module:s,entryPoint:"couleur",targets:[{format:n,blend:{color:u,alpha:u}}]},primitive:{topology:"triangle-strip"}}),b=(h,x)=>{let k=e.createShaderModule({code:h});return e.createRenderPipeline({layout:"auto",vertex:{module:k,entryPoint:"sommet",buffers:[{arrayStride:4*x,stepMode:"instance",attributes:Array.from({length:Math.min(5,x/4)},(m,l)=>({shaderLocation:l,offset:16*l,format:"float32x4"}))}]},fragment:{module:k,entryPoint:"couleur",targets:[{format:n,blend:{color:u,alpha:u}}]},primitive:{topology:"triangle-strip"}})},g,o,i,d={get images(){return g??(g=b(Ye,24))},get grains(){return o??(o=b(Ze,12))},get filtre(){return i??(i=e.createSampler({magFilter:"linear",minFilter:"linear"}))},appareil:e,format:n,dessin:r,creux:f,toiles:p,perdue:!1,surfaces:new Set};return e.lost.then(()=>{d.perdue=!0,_e=null;for(let h of[...d.surfaces])h.reprend()}),d}function K(){return _e??(_e=Qe().catch(()=>null))}var ze=new WeakMap;function ee(t,e,n,c){let u=e.getContext("webgpu");if(!u)return null;let r=[],s=null,a=null,f=null,p=[],b=[],g=null,o=!1,i=0,d=()=>{u.configure({device:t.appareil,format:t.format,alphaMode:n?"premultiplied":"opaque"}),g=t.appareil.createBuffer({size:32,usage:GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST}),r=[],s=a=f=null,p=[],b=[],t.surfaces.add(k)},h=(m,l,v)=>{let{appareil:A}=t,[w,y,C,z,L]=v.subarray(17,22),q=`${z} ${L}`,P=b[l];if(!P||P.l!==w||P.h!==y){P?.points.destroy();let S=A.createTexture({size:[w,y],format:"rgba8unorm",usage:GPUTextureUsage.TEXTURE_BINDING|GPUTextureUsage.COPY_DST});P=b[l]={l:w,h:y,cle:"",points:S,lien:A.createBindGroup({layout:t.images.getBindGroupLayout(1),entries:[{binding:0,resource:S.createView()},{binding:1,resource:t.filtre}]})}}return P.cle!==q&&(A.queue.writeTexture({texture:P.points},m.memory.buffer,{offset:m.manim_pixels()+4*C,bytesPerRow:4*w},[w,y]),P.cle=q),P.lien},x=()=>{let{appareil:m}=t,l=e.width,v=e.height;if(f?.l!==l||f.h!==v){f?.image.destroy();let A=m.createTexture({size:[l,v],format:"depth32float",usage:GPUTextureUsage.RENDER_ATTACHMENT|GPUTextureUsage.TEXTURE_BINDING}),w=A.createView();f={l,h:v,image:A,vue:w,avant:m.createBindGroup({layout:t.creux.getBindGroupLayout(0),entries:[{binding:0,resource:{buffer:g}}]})},a=m.createBindGroup({layout:t.toiles.getBindGroupLayout(0),entries:[{binding:0,resource:{buffer:g}},{binding:1,resource:w}]})}return f},k={canvas:e,montre(m,l){if(t.perdue||o)return;let{appareil:v,dessin:A}=t,w=v.queue,y=ze.get(m)!==k;m.manim_prepare(),ze.set(m,k);for(let S of[0,1,2,3,5,6]){let _=4*m.manim_suite_taille(S),O=S===1||S===2;if(S>2&&!_)continue;let j=y?0:4*m.manim_suite_garde(S);(!r[S]||r[S].size<_)&&(r[S]?.destroy(),r[S]=v.createBuffer({size:Math.max(4096,2**Math.ceil(Math.log2(_||1))),usage:(O?GPUBufferUsage.STORAGE:GPUBufferUsage.VERTEX)|GPUBufferUsage.COPY_DST}),O&&(s=null),j=0),_>j&&w.writeBuffer(r[S],j,m.memory.buffer,m.manim_suite(S)+j,_-j)}w.writeBuffer(g,0,new Float32Array([2/e.width,2/e.height,0,0,m.manim_lampe(0),m.manim_lampe(1),m.manim_lampe(2),0])),s??(s=v.createBindGroup({layout:A.getBindGroupLayout(0),entries:[g,r[1],r[2]].map((S,_)=>({binding:_,resource:{buffer:S}}))}));let C=v.createCommandEncoder(),z=l<0?[0,0,0,0]:[(l>>16)/255,(l>>8&255)/255,(l&255)/255,1],L=m.manim_suite_taille(3)/32;if(L){let{vue:S,avant:_}=x(),O=C.beginRenderPass({colorAttachments:[],depthStencilAttachment:{view:S,depthClearValue:0,depthLoadOp:"clear",depthStoreOp:"store"}});O.setPipeline(t.creux),O.setBindGroup(0,_),O.setVertexBuffer(0,r[3]),O.draw(4,L),O.end()}let q=C.beginRenderPass({colorAttachments:[{view:u.getCurrentTexture().createView(),loadOp:"clear",storeOp:"store",clearValue:z}]}),P=new Uint32Array(m.memory.buffer,m.manim_suite(4),m.manim_suite_taille(4));for(let S=0;S<P.length;S+=3){let[_,O,j]=P.subarray(S,S+3),G=[A,t.toiles,_===2&&t.images,_===3&&t.grains][_];if(q.setPipeline(G),_>1&&(p[_]??(p[_]=v.createBindGroup({layout:G.getBindGroupLayout(0),entries:[{binding:0,resource:{buffer:g}}]}))),q.setBindGroup(0,_>1?p[_]:_?a:s),q.setVertexBuffer(0,r[[0,3,5,6][_]]),_!==2){q.draw(4,j-O,0,O);continue}let X=new Float32Array(m.memory.buffer,m.manim_suite(5),m.manim_suite_taille(5));for(let U=O;U<j;U++)q.setBindGroup(1,h(m,U,X.subarray(24*U,24*(U+1)))),q.draw(4,1,0,U)}q.end(),w.submit([C.finish()])},async reprend(){if(o)return;let m=i++<2?await K():null;o||(m&&(t=m,d()),c?.(!!m))},ferme(){o=!0,t.surfaces.delete(k);for(let m of[...r,g,f?.image,...b.map(l=>l?.points)])m?.destroy();u.unconfigure()}};return d(),k}var te;async function Ke(t){let e=await t;if(e instanceof WebAssembly.Module)return e;if((typeof e=="string"||e instanceof URL)&&(e=await fetch(e)),globalThis.Response&&e instanceof Response){let n=e;if(!n.ok)throw new Error(`Moteur Manim indisponible (HTTP ${n.status}).`);if(WebAssembly.compileStreaming&&/^application\/wasm\b/i.test(n.headers.get("content-type")||""))return WebAssembly.compileStreaming(n);e=await n.arrayBuffer()}return WebAssembly.compile(e)}function pe(t,e=!1){return e&&(te=null),te??(te=Ke(t).catch(n=>{throw te=null,n}))}var W=11,ne=t=>`#${t.toString(16).padStart(6,"0")}`,F=(t,e,n,c)=>c>=.999?`rgb(${Math.round(t*255)} ${Math.round(e*255)} ${Math.round(n*255)})`:`rgb(${Math.round(t*255)} ${Math.round(e*255)} ${Math.round(n*255)} / ${c.toFixed(3)})`;function Te(t,e,n,c,u,r,s){if(!n)return F(e[c],e[c+1],e[c+2],u);let a=t.createLinearGradient(e[n+1],e[n+2],e[n+3],e[n+4]);a.addColorStop(0,F(e[c],e[c+1],e[c+2],u*e[n+s]));let f=n+15,p=e[f]===7?e[f+1]:0,b=r===5?0:3;for(let g=0;g<p;g++){let o=f+2+6*g+b,i=(g+1)/(p+1);a.addColorStop(i,F(e[o],e[o+1],e[o+2],u*(e[n+s]+(e[n+s+1]-e[n+s])*i)))}return a.addColorStop(1,F(e[n+r],e[n+r+1],e[n+r+2],u*e[n+s+1])),a}var ue=12;function et(t,e,n,c,u){t.strokeStyle=e,t.lineCap=t.lineJoin="round";for(let r=0;r<ue;r++)t.globalAlpha=.3*u*((r+1)/ue)**2,t.lineWidth=n+c*(1-r/ue),t.stroke();t.globalAlpha=1}function tt(t,e,n){let c=n+W,u=[0,1,2,3].map(s=>[e[c+4*s],e[c+4*s+1]]),r=c+16;t.beginPath(),u.forEach((s,a)=>a?t.lineTo(...s):t.moveTo(...s)),t.closePath(),t.fillStyle=F(e[n+1],e[n+2],e[n+3],e[n+4]),t.fill(),e[n+4]>=.995&&(t.lineJoin="round",t.lineWidth=.6,t.strokeStyle=t.fillStyle,t.stroke()),t.strokeStyle=F(e[r+2],e[r+3],e[r+4],e[r+5]),t.lineCap="round";for(let[s,a]of[[4,e[r]],[0,e[n+9]]])for(let f=0;f<4;f++)!(a>0)||!(e[r+1]>>s+f&1)||(t.beginPath(),t.moveTo(...u[f]),t.lineTo(...u[(f+1)%4]),t.lineWidth=2*a,t.stroke())}var J;function nt(t,e,n,c){let u=n+W,r=e[n+2],s=e[n+3],a=[0,1,2,3].map(o=>[e[u+3*o],e[u+3*o+1],e[u+3*o+2]]);J??(J=document.createElement("canvas").getContext("2d")),(J.canvas.width!==r||J.canvas.height!==s)&&Object.assign(J.canvas,{width:r,height:s}),J.putImageData(new ImageData(new Uint8ClampedArray(c.subarray(4*e[n+4],4*e[n+4]+4*r*s)),r,s),0,0),t.save(),t.globalAlpha=e[n+1],t.imageSmoothingEnabled=!0,t.imageSmoothingQuality="high";let f=a.some(o=>Math.abs(o[2]-a[0][2])>1e-4),p=f?16:1,g=f?(o=>(i,d)=>{let h=o[6]*i+o[7]*d+1;return[(o[0]*i+o[1]*d+o[2])/h,(o[3]*i+o[4]*d+o[5])/h]})(rt(a)):(o,i)=>{let d=[(1-o)*(1-i),o*(1-i),o*i,(1-o)*i].map((x,k)=>x/a[k][2]),h=d[0]+d[1]+d[2]+d[3];return[0,1].map(x=>(d[0]*a[0][x]+d[1]*a[1][x]+d[2]*a[2][x]+d[3]*a[3][x])/h)};for(let o=0;o<p;o++)for(let i=0;i<p;i++){let d=g(o/p,i/p),h=g((o+1)/p,i/p),x=g(o/p,(i+1)/p),k=r/p,m=s/p,l=f?.6:0;t.setTransform((h[0]-d[0])/k,(h[1]-d[1])/k,(x[0]-d[0])/m,(x[1]-d[1])/m,d[0],d[1]),t.drawImage(J.canvas,o*k,i*m,k,m,0,0,k+l,m+l)}t.restore()}function rt([t,e,n,c]){let u=t[0]-e[0]+n[0]-c[0],r=t[1]-e[1]+n[1]-c[1],[s,a,f,p]=[e[0]-n[0],e[1]-n[1],c[0]-n[0],c[1]-n[1]],b=s*p-f*a,g=(u*p-f*r)/b,o=(s*r-u*a)/b;return[e[0]-t[0]+g*e[0],c[0]-t[0]+o*c[0],t[0],e[1]-t[1]+g*e[1],c[1]-t[1]+o*c[1],t[1],g,o]}function at(t,e,n,c){t.save();let u=e[n+2]>0,r=e[n+3],s=e[n+4],a=2*Math.PI;for(let f=n+W+4;f<c;){let p=e[f+3],b=e[f+4],g=f;for(t.beginPath();f<c&&e[f+3]===p&&e[f+4]===b&&(!u||f===g);f+=5)t.moveTo(e[f]+e[f+2],e[f+1]),t.arc(e[f],e[f+1],e[f+2],0,a);if(r>0&&(t.lineWidth=r,t.strokeStyle=ne(p),t.globalAlpha=.3*s*b*e[n+1],t.stroke()),t.globalAlpha=b*e[n+1],u&&e[g+2]>1.5){let[o,i,d]=[e[g],e[g+1],e[g+2]],h=t.createRadialGradient(o-.35*d,i-.42*d,.05*d,o,i,1.05*d),x=(k,m)=>ne([16,8,0].reduce((l,v)=>l<<8|Math.round((p>>v&255)*k+255*m),0));h.addColorStop(0,x(.6,.4)),h.addColorStop(.3,x(1,0)),h.addColorStop(1,x(.5,0)),t.fillStyle=h}else t.fillStyle=ne(p);t.fill()}t.restore()}var Pe=["butt","round","square"],it=["round","miter","bevel"],E,ot=96;function st(t,e,n,c,u,r){let{width:s,height:a}=t.canvas,f=e[n],p=e[c+1],b=[],[g,o,i,d]=[1/0,1/0,-1/0,-1/0];for(let v=u;v<r;){let A=[1,2,2,6][e[v]%4]*(e[v]<4);b.push(v);for(let w=v+1;w<=v+A;w+=2)g=Math.min(g,e[w]),i=Math.max(i,e[w]),o=Math.min(o,e[w+1]),d=Math.max(d,e[w+1]);v+=1+A}let h=f+2;if([g,o]=[Math.max(0,Math.floor(g-h)),Math.max(0,Math.floor(o-h))],[i,d]=[Math.min(s,Math.ceil(i+h)),Math.min(a,Math.ceil(d+h))],!(i>g&&d>o))return;E??(E=document.createElement("canvas").getContext("2d")),(E.canvas.width!==s||E.canvas.height!==a)&&Object.assign(E.canvas,{width:s,height:a});let x=(v,A,w)=>{v.beginPath();for(let y=A;y<w;y++){let C=b[y],z=e[C];if(y===A&&z>1&&C>u){let L=b[y-1];v.moveTo(...e[L]===3?[e[L+5],e[L+6]]:[e[L+1],e[L+2]])}z===1?v.moveTo(e[C+1],e[C+2]):z===2?v.lineTo(e[C+1],e[C+2]):z===3?v.bezierCurveTo(e[C+1],e[C+2],e[C+3],e[C+4],e[C+5],e[C+6]):v.closePath()}},k=v=>{let A=v*(p-1),w=Math.min(Math.floor(A),p-2),y=c+2+4*w;return[0,1,2,3].map(C=>e[y+C]+(e[y+4+C]-e[y+C])*(A-w))},m=b.length,l=Math.max(1,Math.ceil(m/ot));E.save(),E.beginPath(),E.rect(g,o,i-g,d-o),E.clip(),E.clearRect(g,o,i-g,d-o),E.lineCap=E.lineJoin="round",E.lineWidth=f+1.5;for(let v=0;v<m;v+=l){let[A,w,y,C]=k(Math.min(1,(v+l/2)/m));x(E,v,Math.min(m,v+l)),E.globalCompositeOperation="destination-out",E.strokeStyle="#000",E.stroke(),E.globalCompositeOperation="lighter",E.strokeStyle=F(A,w,y,C*e[n+4]),E.stroke()}x(E,0,m),E.globalCompositeOperation="destination-in",E.lineWidth=f,E.lineCap=Pe[e[n+9]&3],E.strokeStyle="#000",E.stroke(),E.restore(),t.drawImage(E.canvas,g,o,i-g,d-o,g,o,i-g,d-o)}function lt(t,e,n,c){let{width:u,height:r}=t.canvas,s=Math.max(0,Math.floor(e[n+2])-1),a=Math.max(0,Math.floor(e[n+3])-1),f=Math.min(u,Math.ceil(e[n+4])+1)-s,p=Math.min(r,Math.ceil(e[n+5])+1)-a;f>0&&p>0&&(E??(E=document.createElement("canvas").getContext("2d")),(E.canvas.width!==u||E.canvas.height!==r)&&Object.assign(E.canvas,{width:u,height:r}),E.clearRect(s,a,f,p),E.globalCompositeOperation="lighter",fe(E,e,n+W,c-W),E.globalCompositeOperation="source-over",t.drawImage(E.canvas,s,a,f,p,s,a,f,p))}function fe(t,e,n,c,u){for(t.miterLimit=4;n<c;){let r=n+W+e[n+10],s=e[n];if(s===-2){t.restore(),n=r;continue}if(s===-3){tt(t,e,n),n=r;continue}if(s===-4){nt(t,e,n,u),n=r;continue}if(s===-5){at(t,e,n,r),n=r;continue}if(s===-6){let d=n+e[n+1];lt(t,e,n,d),n=d;continue}let a=n+W,f=0,p=0,b=0;e[a]===5&&(f=a,a+=15,e[a]===7&&(a+=2+6*e[a+1])),e[a]===8&&(b=a,a+=2+4*e[a+1]),e[a]===6&&(p=a,a+=3);let g=a;for(t.beginPath();a<r;)switch(e[a]){case 1:t.moveTo(e[a+1],e[a+2]),a+=3;break;case 2:t.lineTo(e[a+1],e[a+2]),a+=3;break;case 3:t.bezierCurveTo(e[a+1],e[a+2],e[a+3],e[a+4],e[a+5],e[a+6]),a+=7;break;default:t.closePath(),a+=1}if(s===-1){t.save(),t.clip(),n=r;continue}let o=s>0?Te(t,e,f,n+1,e[n+4],5,13):null,i=e[n+8]>0?Te(t,e,f,n+5,e[n+8],8,11):null;if(p&&et(t,o??i,s,e[p+1],e[p+2]),i&&(t.fillStyle=i,t.fill()),b&&o){st(t,e,n,b,g,r),n=r;continue}o&&(t.lineWidth=s,t.lineCap=Pe[e[n+9]&3],t.lineJoin=it[e[n+9]>>2],t.strokeStyle=o,t.stroke()),n=r}}var ct=900,ut=3,Le=t=>[...new Set([...t.matchAll(/["']([\w./-]+\.(?:webp|png|jpe?g|avif))["']/gi)].map(e=>e[1]))],qe=new WeakMap;async function ft(t){if(typeof t!="string")return{...t,pixels:t.pixels??new Uint8Array(4*t.l*t.h).fill(128)};let e=new Image;e.crossOrigin="anonymous",e.src=t,await e.decode();let n=Object.assign(document.createElement("canvas"),{width:e.naturalWidth,height:e.naturalHeight}).getContext("2d",{willReadFrequently:!0});return n.drawImage(e,0,0),{l:n.canvas.width,h:n.canvas.height,pixels:n.getImageData(0,0,n.canvas.width,n.canvas.height).data}}async function de(t,{sombre:e=!1,soin:n=!1,photos:c,module:u=te}={}){if(!u)throw new Error("Chargez d\u2019abord le moteur Manim.");let r=c?Le(t).filter(p=>c[p]):[],s=r.length?qe.get(c)??qe.set(c,new Map).get(c):null;for(let p of r)if(!s.has(p)){let b=ft(c[p]);s.set(p,b),b.catch(()=>s.delete(p))}let[{exports:a},...f]=await Promise.all([WebAssembly.instantiate(await u,{}),...r.map(p=>s.get(p).catch(()=>{throw new Error(`La photo \xAB ${p} \xBB ne se charge pas.`)}))]);return pt(a,t,{sombre:e,soin:n,photos:Object.fromEntries(r.map((p,b)=>[p,f[b]]))})}function pt(t,e,{sombre:n=!1,soin:c=!1,photos:u={}}={}){let r=t;if(r.manim_version?.()!==8)throw new Error("Version du moteur Manim incompatible.");let s=()=>{let l=new TextDecoder().decode(new Uint8Array(r.memory.buffer,r.out_ptr(),r.out_len()));return r.out_free(),l},a=new TextEncoder().encode(e);for(let[l,{l:v,h:A,pixels:w}]of Object.entries(u)){let y=new TextEncoder().encode(l),C=y.length+w.length,z=r.alloc(C),L=new Uint8Array(r.memory.buffer,z,C);L.set(y),L.set(w,y.length);let q=r.manim_photo(z,C,y.length,v,A);if(r.dealloc(z,C),!q)throw new Error(`La photo \xAB ${l} \xBB est trop grande, ou incompl\xE8te.`)}let f=l=>{let v=r.alloc(a.length);new Uint8Array(r.memory.buffer,v,a.length).set(a);let A=r.manim_ouvre(v,a.length,(l?1:0)+(c?2:0));r.dealloc(v,a.length);let w=JSON.parse(s());if(!A)throw Object.assign(new Error(w.message),{ligne:w.ligne});return w},p=f(n),b=()=>{let l=JSON.parse(s()||'{"message":"Image impossible."}');return Object.assign(new Error(l.message),{ligne:l.ligne})},g=!!r.manim_simule(),o=null,i=0,d=0,h=0,x=()=>{let l=r.manim_fige();return l<i&&(i=0),d=h++&&l?Math.min(d,l):l,l||(h=0),new Float32Array(r.memory.buffer,r.manim_flux(),r.manim_taille())};function k(l,v,A){let{width:w,height:y}=l.canvas,C=new Uint8Array(r.memory.buffer,r.manim_pixels(),r.manim_pixels_taille()),z=r.manim_fond(),L=A&&z===(n?0:16777215);if(l.montre){l.montre(r,L?-1:z);return}let q=P=>{L?P.clearRect(0,0,w,y):(P.fillStyle=ne(z),P.fillRect(0,0,w,y))};h>ut&&d>i+ct&&(o??(o=document.createElement("canvas").getContext("2d")),(o.canvas.width!==w||o.canvas.height!==y)&&Object.assign(o.canvas,{width:w,height:y}),q(o),fe(o,v,0,d,C),i=d),h>8&&(h=1,d=1/0),i?(l.globalCompositeOperation="copy",l.drawImage(o.canvas,0,0),l.globalCompositeOperation="source-over"):q(l),fe(l,v,i,v.length,C)}let m={...p,image(l,v){if(!r)throw new Error("Cette sc\xE8ne est ferm\xE9e.");if(!r.manim_pose(l,v))throw b();return x()},approche(l,v=12){if(!r)throw new Error("Cette sc\xE8ne est ferm\xE9e.");if(!g)return 0;let A=performance.now();for(let w=2e6;;w*=2){let y=r.manim_approche(l,w),C=performance.now()-A;if(y<0)throw b();if(!y||3*C>v)return y}},dessine(l,v,A=!1){k(l,m.image(v,l.canvas.width),A)},dessineReglee(l,v=!1){if(!r.manim_pose_reglee(l.canvas.width))throw b();k(l,x(),v)},regle(l,v,A,w=0,y=!1){if(!r.manim_regle(v,A,w,l.canvas.width))throw b();k(l,x(),y)},valeurs(){r.manim_valeurs();let l=JSON.parse(s());return p.reglages.map((v,A)=>[l[2*A],l[2*A+1]])},agrandi:l=>!!r?.manim_agrandi?.(l),repos:(l,v)=>!!r.manim_repos(l,v),svg(l,v=1280){return m.image(l,v),r.manim_svg(),s()},planche(l,v){if(!n)return m.svg(l,v);f(!1);try{return m.svg(l,v)}finally{f(!0)}},ferme(){r?.manim_ferme(),r=null}};return m}var me=/\\(textbf|rouge|bleu)\s*\{/g;function re(t,e=!1,n=""){let c=[],u=s=>{for(let a of s.split(/(\$[^$]+\$)/))a&&c.push(a.length>2&&a[0]==="$"?{t:a.slice(1,-1),tex:!0,gras:e,ton:n}:{t:a,tex:!1,gras:e,ton:n})},r=0;me.lastIndex=0;for(let s;s=me.exec(t);){let a=s.index+s[0].length,f=a,p=1;for(;f<t.length&&p;f++)t[f]==="{"?p++:t[f]==="}"&&p--;if(p)break;u(t.slice(r,s.index)),c.push(...re(t.slice(a,f-1),e||s[1]==="textbf",s[1]==="textbf"?n:s[1])),me.lastIndex=r=f}return u(t.slice(r)),c}var he={definition:"D\xE9finition",propriete:"Propri\xE9t\xE9",application:"Application",attention:"Attention"},dt=new RegExp(`^\\s*\\\\(${Object.keys(he).join("|")})\\s*\\{([\\s\\S]*)\\}\\s*$`),ve=t=>{let e=dt.exec(t);return e?[e[1],e[2]]:["",t]},ge=(t,e)=>{for(let n=e,c=0;n<t.length;n++)if(t[n]==="\\")n++;else if(t[n]==="{")c++;else if(t[n]==="}"&&!--c)return n;return-1},mt=/^\s*(\\(?:iff|implies|Leftrightarrow|Rightarrow|Longleftrightarrow|Longrightarrow)(?![a-zA-Z]))\s*/,gt=/^\s*\\text\s*\{\s*(donc|soit|d[’']où)\s*\}\s*/,Oe=/^(?:=|<|>|\\(?:approx|simeq|equiv|leqslant|geqslant|leq|geq|le|ge|neq|ne|in|subset|to)(?![a-zA-Z]))/;function Ue(t){let e=/^\s*\\(ligne|resultat)\s*(?:\[([^\]]*)\]\s*)?\{/.exec(t);if(!e)return null;let n=e[0].length-1,c=ge(t,n);if(c<0)return null;let u=t.slice(n+1,c).trim(),r=t.slice(c+1).trim(),s=r[0]==="{"&&ge(r,0)>0?r.slice(1,ge(r,0)).trim():"",a=e[1]==="resultat",f=gt.exec(u),p=e[2]?.trim()||(f?f[1][0].toUpperCase()+f[1].slice(1):"");if(f&&(u=u.slice(f[0].length)),/(?<!\\)\$|^(?:\p{L}{2,} |\p{L}+[’'])\p{L}/u.test(u))return{lien:"",gauche:"",signe:"",droite:u,tex:u,voix:s,resultat:a,mot:p,phrase:u};let b=mt.exec(u),g=b?.[1]??"";b&&(u=u.slice(b[0].length));let o=u.search(/(?<!\\)&/),i="",d=0;if(o>=0)i=Oe.exec(u.slice(o+1).trimStart())?.[0]??"",d=u.length-u.slice(o+1).trimStart().length+i.length;else for(let x=0,k=0;x<u.length;x++){/[{([]/.test(u[x])?k++:/[})\]]/.test(u[x])&&k--;let m=k?null:Oe.exec(u.slice(x));if(m){o=x,i=m[0],d=x+i.length;break}u[x]==="\\"&&(x+=/^\\(?:[a-zA-Z]+|.)/.exec(u.slice(x))[0].length-1)}let h=u.replace(/(?<!\\)&/g,"");return{lien:g,gauche:o>=0?u.slice(0,o).trim():"",signe:i,droite:(o>=0?u.slice(d):u).trim(),tex:`${g} ${h}`.trim(),voix:s,resultat:a,...p&&{mot:p}}}var je=t=>{let e=Ue(t);return e?`${e.mot?`${e.mot} `:""}${e.phrase??`$${e.tex}$`}`:t},Re=t=>re(ve(je(t))[1]).map(e=>e.t).join("");function $e(t,e,n=(c,u)=>{c.textContent=u}){let c=[],[u,r]=ve(je(e));if(u){let a=document.createElement("b");a.className=`dit-genre ${u}`,a.textContent=`${he[u]}. `,c.push(a)}let s=null;for(let a of re(r)){let f=()=>{let g=document.createElement(a.gras?"b":"span");return a.ton&&(g.className=`dit-${a.ton}`),g};if(a.tex){s=f(),n(s,a.t);let g=a.t.length<5?c.at(-1):null,o=g&&g.nodeName==="SPAN"&&!g.firstElementChild?/\S+ $/.exec(g.textContent)?.[0]:null;if(o&&o.length<14){let i=document.createElement("span"),d=g.cloneNode();i.style.whiteSpace="nowrap",d.textContent=o,g.textContent=g.textContent.slice(0,-o.length),i.append(d,s),c.push(i)}else c.push(s);continue}let p=a.t.replace(/ (?=[:;?!»])/g,"\u202F").replace(/(?<=\p{L})-(?=(?:ce|ils?|elles?|on|t)(?!\p{L}))/gu,"\u2060-\u2060"),b=s&&/^(?: (?:[mcdk]?m|km|k?g|c?[lL]|min|°C|%)(?![\p{L}\d]))?[\u202f)]*[.,:;?!»…)]*/u.exec(p)?.[0];if(b){let g=f();if(g.textContent=b,p=p.slice(b.length),s.parentNode)s.parentNode.append(g);else{let o=document.createElement("span");o.style.whiteSpace="nowrap",c[c.length-1]=o,o.append(s,g)}}if(s=null,p){let g=f();g.textContent=p,c.push(g)}}t.replaceChildren(...c)}var Ct=new TextEncoder,ht=(...t)=>{let e=new Uint8Array(4*t.length),n=new DataView(e.buffer);return t.forEach((c,u)=>n.setUint32(4*u,c)),e};var At=ht(65536,0,0,0,65536,0,0,0,1073741824);var be=(t,e=!0)=>`<svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true" ${e?'fill="currentColor"':'fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"'}><path d="${t}"/></svg>`,Pt=be("M7 4.5v15a1 1 0 0 0 1.5.86l12-7.5a1 1 0 0 0 0-1.72l-12-7.5A1 1 0 0 0 7 4.5z"),Lt=be("M6 4h4v16H6zM14 4h4v16h-4z"),Ot=be("M4 4v6h6M4.5 14a8 8 0 1 0 1.4-7.3L4 10",!1);var Ie=16e6,Be=8192;async function vt(t,e,{sombre:n=!1,soin:c=!1,depart:u=0,nu:r=!1,carte:s=!0,densite:a=1,largeurMin:f=0,module:p,photos:b,tenue:g,surSon:o,surEtat:i,surFin:d,surFaute:h}={}){let[x,k]=await Promise.all([de(e,{sombre:n,soin:c,photos:b,...p&&{module:p}}),s?K():null]),m=document.createElement("canvas"),{duree:l,cadre:v,etapes:A}=x,w=x.type==="figure",y=w?l:Math.min(u,l),C=!1,z=!1,L=0,q=0,P=-1,S=!1,_=l,O=0,j=1,G=0,X=!1,U=1,Z=(M=y)=>{let T=A.length;for(;T&&A[T-1].t>M+1e-6;)T--;return T-1},ae=M=>A[M+1]?A[M+1].t-1e-4:l,ie=1,V=0,Ge=0;function Ne(){let M=m.offsetWidth,T=M?Math.round(200*Math.max(.8,Math.min(1.5,m.getBoundingClientRect().width/M)))/200:ie;return T===ie?!1:x.agrandi(ie=T)}function ye(){V=requestAnimationFrame(ye),!z&&!S&&N()}let we=M=>M.propertyName==="transform"&&M.target.contains?.(t),De=M=>{!V&&we(M)&&ye()},ke=M=>{we(M)&&(cancelAnimationFrame(V),V=0,S||N())},Me=M=>{for(let[T,R]of[["transitionrun",De],["transitionend",ke],["transitioncancel",ke]])document[M](T,R)};Me("addEventListener");function N(M){if((!z||V||Ge++%12===0)&&Ne()&&(M=!0),C){M&&x.dessineReglee(I,r);return}if(!M&&P>=0&&(P===y||x.repos(P,y))){P=y;return}try{x.dessine(I,y,r),P=y}catch(T){Q(),h?.(T)}}let Y=0;function oe(){try{return x.approche(y)===0}catch(M){return Q(),h?.(M),!0}}function Ce(){if(Y=0,!(S||z||C)){if(oe()){m.removeAttribute("aria-busy"),N(!0);return}m.setAttribute("aria-busy","true"),Y=requestAnimationFrame(Ce)}}function se(M){if(q=0,S||!z)return;let T=Math.min(.1,(M-(L||M))/1e3),R=Z();We(T),L=M,O+=T;let B=y;if(y=Math.min(_,y+T,g&&O<g(R)?Math.max(y,ae(R)):l),!oe()){z&&(y=B,q=requestAnimationFrame(se));return}if(o)for(let $ of x.sons??[])$.t>=B&&$.t<y&&o($.nom,$.force);Z()!==R&&(O=0),y>=_&&(z=!1,Ae()),N(),i?.(),z?q=requestAnimationFrame(se):y>=_&&d?.()}function Fe(M=-1){S||w||(Ee(),_=M<0?l:ae(M),!z&&(y>=l?(y=0,O=0):y>=ae(Z())-1e-6&&(O=1/0),z=!0,L=0,G=0,X&&H(),i?.(),q=requestAnimationFrame(se)))}function We(M){I.canvas.width<=f||(M>0&&(G+=(M-G)*.08),!(U>1?G<.021:G<.03||j<.5)&&(U>1?X=!0:j*=.75,G=0,H()))}function Ve(M){if(!S){if(!M){I.ferme();let T=document.createElement("canvas");T.setAttribute("aria-hidden","true"),m.after(T),I=T.getContext("2d",{alpha:r}),H()}N(!0)}}let I=k&&!(w&&!x.reglages.length)&&ee(k,m,r,Ve)||m.getContext("2d",{alpha:r,willReadFrequently:!!w});function Ae(){j=1,S||H()}function Q(){z=!1,Ae(),cancelAnimationFrame(q),q=0,i?.()}function Ee(){C&&(C=!1,P=-1)}function He(M,T,R){if(S)return;z&&Q();let B=x.reglages[M];if(B?.lecture&&l>0){Se(l*(T-B.min)/(B.max-B.min));return}y=l;let $=!C;C=!0;try{x.regle(I,M,T,R,r)}catch(D){h?.(D)}$&&i?.()}function Se(M){Ee(),y=Math.max(0,Math.min(l,M)),L=0,O=0,oe()?N():Y||(Y=requestAnimationFrame(Ce)),i?.()}let le=0;function H(){let M=devicePixelRatio||1,T=m.clientWidth*M,R=Math.abs(le-T)<3?le:T,B=v[1]/v[0];for(U=z&&X?1:Math.max(1,Math.ceil(a/M-.01));U>1&&((U*R)**2*B>Ie||U*R>Be);)U--;if(!R)return;let $=Math.round(Math.min(Math.max(Math.min(f,2*R),R*U*j),Be,Math.sqrt(Ie/B))),D=I.canvas;D!==m&&(D.style.cssText=`position:absolute;left:${m.offsetLeft}px;top:${m.offsetTop}px;width:${m.offsetWidth}px;height:${m.offsetHeight}px;pointer-events:none`),!(!$||D.width===$)&&(D.width=$,D.height=Math.round($*v[1]/v[0]),N(!0))}m.style.cssText=`display:block;width:100%;aspect-ratio:${v[0]}/${v[1]}`,t.append(m);let ce=new ResizeObserver(([M])=>{le=M?.devicePixelContentBoxSize?.[0].inlineSize??0,H()});try{ce.observe(m,{box:"device-pixel-content-box"})}catch{ce.observe(m)}return H(),{film:x,toile:m,lis:Fe,pause:Q,va:Se,rang:Z,change:He,get temps(){return y},get joue(){return z},get ferme(){return S},repeins(){S||N(!0)},detruis(){S=!0,z=!1,cancelAnimationFrame(q),cancelAnimationFrame(Y),cancelAnimationFrame(V),Me("removeEventListener"),ce.disconnect(),I.ferme?.(),I.canvas!==m&&I.canvas.remove(),x.ferme(),m.remove()}}}var xe=t=>(Math.round(t*1e3)/1e3).toLocaleString("fr-FR");function xt(t,e){let{film:n,toile:c}=t,u=n.reglages.map((i,d)=>({...i,k:d})),r=u.filter(i=>i.genre==="point"),s=(i,d,h)=>{if(t.change(i,d,h),u[i].lecture&&n.duree>0){f();return}let x=n.valeurs();for(let k of u)k.champ?(k.champ.value=x[k.k][0],k.sortie.textContent=xe(x[k.k][0])):[k.x,k.y]=x[k.k]};for(let i of u.filter(d=>d.genre==="curseur")){let d=document.createElement("label"),h=document.createElement("span");i.champ=Object.assign(document.createElement("input"),{type:"range",min:i.min,max:i.max,step:i.pas,value:i.valeur}),i.sortie=document.createElement("output"),h.textContent=i.texte,i.champ.oninput=()=>s(i.k,+i.champ.value),i.sortie.textContent=xe(i.valeur),d.append(h,i.champ,i.sortie),e.append(d)}let a=u.filter(i=>i.lecture&&n.duree>0);function f(){for(let i of a){let d=i.min+t.temps/n.duree*(i.max-i.min),h=Math.min(i.max,i.min+Math.round((d-i.min)/i.pas)*i.pas);h!==i.affiche&&(i.affiche=h,i.champ.value=h,i.sortie.textContent=xe(h))}}f();let p=null,b=!1,g=()=>!t.joue&&(t.libre===!0||t.temps>=n.duree-1e-6);function o(i){let d={ArrowRight:[1,0],ArrowLeft:[-1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[i],[h]=r;if(!d||!h||!g())return!1;let x=Math.max(.02,(h.pas||0)/n.cadre[0]);return s(h.k,h.x+d[0]*x,h.y+d[1]*x*n.cadre[0]/n.cadre[1]),!0}if(r.length){let i=h=>{let x=c.getBoundingClientRect();return[(h.clientX-x.left)/x.width,(h.clientY-x.top)/x.height,x]},d=h=>{if(!g())return null;let[x,k,m]=i(h);return r.map(l=>[Math.hypot((l.x-x)*m.width,(l.y-k)*m.height),l]).filter(([l])=>l<28).sort((l,v)=>l[0]-v[0])[0]?.[1]??null};c.tabIndex=0,c.style.touchAction="pan-y pinch-zoom",c.addEventListener("pointerdown",h=>{p=d(h),b=!!p,p&&(c.setPointerCapture(h.pointerId),h.preventDefault())}),c.addEventListener("pointermove",h=>{if(p){let[x,k]=i(h);s(p.k,x,k)}else h.pointerType==="mouse"&&(c.style.cursor=d(h)?"grab":"")});for(let h of["pointerup","pointercancel"])c.addEventListener(h,()=>{p=null});c.addEventListener("touchstart",h=>{d(h.touches[0])&&h.preventDefault()},{passive:!1}),c.addEventListener("keydown",h=>{o(h.key)&&(h.preventDefault(),h.stopPropagation())})}return{actualise:f,change:s,deplace:o,tenu(){let i=b;return b=!1,i}}}async function bt(t){let e=await pe(t),{exports:n}=await WebAssembly.instantiate(e,{});if(typeof n.manim_parole!="function")throw Error("Ce module Manim ne contient pas la lecture des formules.");let c=new Map,u=new TextEncoder,r=new TextDecoder,s=Object.freeze({lecture:"",explication:"",concepts:Object.freeze([]),complet:!1});function a(f){if(typeof f!="string"||f.length>4096)return s;let p=f.trim();if(!p)return s;if(c.has(p))return c.get(p);let b=u.encode(p);if(b.length>4096)return s;let g=n.alloc(b.length);try{new Uint8Array(n.memory.buffer,g,b.length).set(b),n.manim_parole(g,b.length);let o=JSON.parse(r.decode(new Uint8Array(n.memory.buffer,n.out_ptr(),n.out_len())));return Object.freeze(o.concepts),c.size>=256&&c.delete(c.keys().next().value),c.set(p,Object.freeze(o)),o}finally{n.out_free(),n.dealloc(g,b.length)}}return{analyse:a}}export{he as GENRES,pe as chargerManim,re as decoupe,$e as ecrisPhrase,ve as genre,Ue as ligne,vt as monterImage,xt as monterReglages,Re as nue,bt as ouvreParole,K as ouvrirCarte,de as ouvrirManim,Le as photosDe,ee as surfaceDeCarte};
