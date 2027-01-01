var We=`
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
}`,Ve=`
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
}`,He=`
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
}`,Je=`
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
}`;var ze;async function Xe(){let t=await globalThis.navigator?.gpu?.requestAdapter();if(!t||t.info?.isFallbackAdapter||t.isFallbackAdapter)return null;let e=await t.requestDevice(),n=navigator.gpu.getPreferredCanvasFormat(),c=e.createShaderModule({code:We}),a={srcFactor:"one",dstFactor:"one-minus-src-alpha",operation:"add"},u=await e.createRenderPipelineAsync({layout:"auto",vertex:{module:c,entryPoint:"sommet",buffers:[{arrayStride:40,stepMode:"instance",attributes:[{shaderLocation:0,offset:0,format:"uint32x4"},{shaderLocation:1,offset:16,format:"uint32x4"},{shaderLocation:2,offset:32,format:"uint32x2"}]}]},fragment:{module:c,entryPoint:"couleur",targets:[{format:n,blend:{color:a,alpha:a}}]},primitive:{topology:"triangle-strip"}}),l=e.createShaderModule({code:Ve}),o=[{arrayStride:128,stepMode:"instance",attributes:Array.from({length:8},(g,b)=>({shaderLocation:b,offset:16*b,format:"float32x4"}))}],f=await e.createRenderPipelineAsync({layout:"auto",vertex:{module:l,entryPoint:"creuse",buffers:o},depthStencil:{format:"depth32float",depthWriteEnabled:!0,depthCompare:"greater"},primitive:{topology:"triangle-strip"}}),d=await e.createRenderPipelineAsync({layout:"auto",vertex:{module:l,entryPoint:"sommet",buffers:o},fragment:{module:l,entryPoint:"couleur",targets:[{format:n,blend:{color:a,alpha:a}}]},primitive:{topology:"triangle-strip"}}),w=(g,b)=>{let x=e.createShaderModule({code:g});return e.createRenderPipeline({layout:"auto",vertex:{module:x,entryPoint:"sommet",buffers:[{arrayStride:4*b,stepMode:"instance",attributes:Array.from({length:Math.min(5,b/4)},(i,v)=>({shaderLocation:v,offset:16*v,format:"float32x4"}))}]},fragment:{module:x,entryPoint:"couleur",targets:[{format:n,blend:{color:a,alpha:a}}]},primitive:{topology:"triangle-strip"}})},p,r,m,s={get images(){return p??(p=w(He,24))},get grains(){return r??(r=w(Je,12))},get filtre(){return m??(m=e.createSampler({magFilter:"linear",minFilter:"linear"}))},appareil:e,format:n,dessin:u,creux:f,toiles:d,perdue:!1,surfaces:new Set};return e.lost.then(()=>{s.perdue=!0,ze=null;for(let g of[...s.surfaces])g.reprend()}),s}function Q(){return ze??(ze=Xe().catch(()=>null))}var Se=new WeakMap;function K(t,e,n,c){let a=e.getContext("webgpu");if(!a)return null;let u=[],l=null,o=null,f=null,d=[],w=[],p=null,r=!1,m=0,s=()=>{a.configure({device:t.appareil,format:t.format,alphaMode:n?"premultiplied":"opaque"}),p=t.appareil.createBuffer({size:32,usage:GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST}),u=[],l=o=f=null,d=[],w=[],t.surfaces.add(x)},g=(i,v,y)=>{let{appareil:C}=t,[h,E,M,U,q]=y.subarray(17,22),P=`${U} ${q}`,T=w[v];if(!T||T.l!==h||T.h!==E){T?.points.destroy();let z=C.createTexture({size:[h,E],format:"rgba8unorm",usage:GPUTextureUsage.TEXTURE_BINDING|GPUTextureUsage.COPY_DST});T=w[v]={l:h,h:E,cle:"",points:z,lien:C.createBindGroup({layout:t.images.getBindGroupLayout(1),entries:[{binding:0,resource:z.createView()},{binding:1,resource:t.filtre}]})}}return T.cle!==P&&(C.queue.writeTexture({texture:T.points},i.memory.buffer,{offset:i.manim_pixels()+4*M,bytesPerRow:4*h},[h,E]),T.cle=P),T.lien},b=()=>{let{appareil:i}=t,v=e.width,y=e.height;if(f?.l!==v||f.h!==y){f?.image.destroy();let C=i.createTexture({size:[v,y],format:"depth32float",usage:GPUTextureUsage.RENDER_ATTACHMENT|GPUTextureUsage.TEXTURE_BINDING}),h=C.createView();f={l:v,h:y,image:C,vue:h,avant:i.createBindGroup({layout:t.creux.getBindGroupLayout(0),entries:[{binding:0,resource:{buffer:p}}]})},o=i.createBindGroup({layout:t.toiles.getBindGroupLayout(0),entries:[{binding:0,resource:{buffer:p}},{binding:1,resource:h}]})}return f},x={canvas:e,montre(i,v){if(t.perdue||r)return;let{appareil:y,dessin:C}=t,h=y.queue,E=Se.get(i)!==x;i.manim_prepare(),Se.set(i,x);for(let z of[0,1,2,3,5,6]){let S=4*i.manim_suite_taille(z),L=z===1||z===2;if(z>2&&!S)continue;let O=E?0:4*i.manim_suite_garde(z);(!u[z]||u[z].size<S)&&(u[z]?.destroy(),u[z]=y.createBuffer({size:Math.max(4096,2**Math.ceil(Math.log2(S||1))),usage:(L?GPUBufferUsage.STORAGE:GPUBufferUsage.VERTEX)|GPUBufferUsage.COPY_DST}),L&&(l=null),O=0),S>O&&h.writeBuffer(u[z],O,i.memory.buffer,i.manim_suite(z)+O,S-O)}h.writeBuffer(p,0,new Float32Array([2/e.width,2/e.height,0,0,i.manim_lampe(0),i.manim_lampe(1),i.manim_lampe(2),0])),l??(l=y.createBindGroup({layout:C.getBindGroupLayout(0),entries:[p,u[1],u[2]].map((z,S)=>({binding:S,resource:{buffer:z}}))}));let M=y.createCommandEncoder(),U=v<0?[0,0,0,0]:[(v>>16)/255,(v>>8&255)/255,(v&255)/255,1],q=i.manim_suite_taille(3)/32;if(q){let{vue:z,avant:S}=b(),L=M.beginRenderPass({colorAttachments:[],depthStencilAttachment:{view:z,depthClearValue:0,depthLoadOp:"clear",depthStoreOp:"store"}});L.setPipeline(t.creux),L.setBindGroup(0,S),L.setVertexBuffer(0,u[3]),L.draw(4,q),L.end()}let P=M.beginRenderPass({colorAttachments:[{view:a.getCurrentTexture().createView(),loadOp:"clear",storeOp:"store",clearValue:U}]}),T=new Uint32Array(i.memory.buffer,i.manim_suite(4),i.manim_suite_taille(4));for(let z=0;z<T.length;z+=3){let[S,L,O]=T.subarray(z,z+3),V=[C,t.toiles,S===2&&t.images,S===3&&t.grains][S];if(P.setPipeline(V),S>1&&(d[S]??(d[S]=y.createBindGroup({layout:V.getBindGroupLayout(0),entries:[{binding:0,resource:{buffer:p}}]}))),P.setBindGroup(0,S>1?d[S]:S?o:l),P.setVertexBuffer(0,u[[0,3,5,6][S]]),S!==2){P.draw(4,O-L,0,L);continue}let I=new Float32Array(i.memory.buffer,i.manim_suite(5),i.manim_suite_taille(5));for(let j=L;j<O;j++)P.setBindGroup(1,g(i,j,I.subarray(24*j,24*(j+1)))),P.draw(4,1,0,j)}P.end(),h.submit([M.finish()])},async reprend(){if(r)return;let i=m++<2?await Q():null;r||(i&&(t=i,s()),c?.(!!i))},ferme(){r=!0,t.surfaces.delete(x);for(let i of[...u,p,f?.image,...w.map(v=>v?.points)])i?.destroy();a.unconfigure()}};return s(),x}var ee;async function Ye(t){let e=await t;if(e instanceof WebAssembly.Module)return e;if((typeof e=="string"||e instanceof URL)&&(e=await fetch(e)),globalThis.Response&&e instanceof Response){let n=e;if(!n.ok)throw new Error(`Moteur Manim indisponible (HTTP ${n.status}).`);if(WebAssembly.compileStreaming&&/^application\/wasm\b/i.test(n.headers.get("content-type")||""))return WebAssembly.compileStreaming(n);e=await n.arrayBuffer()}return WebAssembly.compile(e)}function fe(t,e=!1){return e&&(ee=null),ee??(ee=Ye(t).catch(n=>{throw ee=null,n}))}var W=11,te=t=>`#${t.toString(16).padStart(6,"0")}`,F=(t,e,n,c)=>c>=.999?`rgb(${Math.round(t*255)} ${Math.round(e*255)} ${Math.round(n*255)})`:`rgb(${Math.round(t*255)} ${Math.round(e*255)} ${Math.round(n*255)} / ${c.toFixed(3)})`;function _e(t,e,n,c,a,u,l){if(!n)return F(e[c],e[c+1],e[c+2],a);let o=t.createLinearGradient(e[n+1],e[n+2],e[n+3],e[n+4]);o.addColorStop(0,F(e[c],e[c+1],e[c+2],a*e[n+l]));let f=n+15,d=e[f]===7?e[f+1]:0,w=u===5?0:3;for(let p=0;p<d;p++){let r=f+2+6*p+w,m=(p+1)/(d+1);o.addColorStop(m,F(e[r],e[r+1],e[r+2],a*(e[n+l]+(e[n+l+1]-e[n+l])*m)))}return o.addColorStop(1,F(e[n+u],e[n+u+1],e[n+u+2],a*e[n+l+1])),o}var ce=12;function Ze(t,e,n,c,a){t.strokeStyle=e,t.lineCap=t.lineJoin="round";for(let u=0;u<ce;u++)t.globalAlpha=.3*a*((u+1)/ce)**2,t.lineWidth=n+c*(1-u/ce),t.stroke();t.globalAlpha=1}function Qe(t,e,n){let c=n+W,a=[0,1,2,3].map(l=>[e[c+4*l],e[c+4*l+1]]),u=c+16;t.beginPath(),a.forEach((l,o)=>o?t.lineTo(...l):t.moveTo(...l)),t.closePath(),t.fillStyle=F(e[n+1],e[n+2],e[n+3],e[n+4]),t.fill(),e[n+4]>=.995&&(t.lineJoin="round",t.lineWidth=.6,t.strokeStyle=t.fillStyle,t.stroke()),t.strokeStyle=F(e[u+2],e[u+3],e[u+4],e[u+5]),t.lineCap="round";for(let[l,o]of[[4,e[u]],[0,e[n+9]]])for(let f=0;f<4;f++)!(o>0)||!(e[u+1]>>l+f&1)||(t.beginPath(),t.moveTo(...a[f]),t.lineTo(...a[(f+1)%4]),t.lineWidth=2*o,t.stroke())}var X;function Ke(t,e,n,c){let a=n+W,u=e[n+2],l=e[n+3],o=[0,1,2,3].map(r=>[e[a+3*r],e[a+3*r+1],e[a+3*r+2]]);X??(X=document.createElement("canvas").getContext("2d")),(X.canvas.width!==u||X.canvas.height!==l)&&Object.assign(X.canvas,{width:u,height:l}),X.putImageData(new ImageData(new Uint8ClampedArray(c.subarray(4*e[n+4],4*e[n+4]+4*u*l)),u,l),0,0),t.save(),t.globalAlpha=e[n+1],t.imageSmoothingEnabled=!0,t.imageSmoothingQuality="high";let f=o.some(r=>Math.abs(r[2]-o[0][2])>1e-4),d=f?16:1,p=f?(r=>(m,s)=>{let g=r[6]*m+r[7]*s+1;return[(r[0]*m+r[1]*s+r[2])/g,(r[3]*m+r[4]*s+r[5])/g]})(et(o)):(r,m)=>{let s=[(1-r)*(1-m),r*(1-m),r*m,(1-r)*m].map((b,x)=>b/o[x][2]),g=s[0]+s[1]+s[2]+s[3];return[0,1].map(b=>(s[0]*o[0][b]+s[1]*o[1][b]+s[2]*o[2][b]+s[3]*o[3][b])/g)};for(let r=0;r<d;r++)for(let m=0;m<d;m++){let s=p(r/d,m/d),g=p((r+1)/d,m/d),b=p(r/d,(m+1)/d),x=u/d,i=l/d,v=f?.6:0;t.setTransform((g[0]-s[0])/x,(g[1]-s[1])/x,(b[0]-s[0])/i,(b[1]-s[1])/i,s[0],s[1]),t.drawImage(X.canvas,r*x,m*i,x,i,0,0,x+v,i+v)}t.restore()}function et([t,e,n,c]){let a=t[0]-e[0]+n[0]-c[0],u=t[1]-e[1]+n[1]-c[1],[l,o,f,d]=[e[0]-n[0],e[1]-n[1],c[0]-n[0],c[1]-n[1]],w=l*d-f*o,p=(a*d-f*u)/w,r=(l*u-a*o)/w;return[e[0]-t[0]+p*e[0],c[0]-t[0]+r*c[0],t[0],e[1]-t[1]+p*e[1],c[1]-t[1]+r*c[1],t[1],p,r]}function tt(t,e,n,c){t.save();let a=e[n+2]>0,u=e[n+3],l=e[n+4],o=2*Math.PI;for(let f=n+W+4;f<c;){let d=e[f+3],w=e[f+4],p=f;for(t.beginPath();f<c&&e[f+3]===d&&e[f+4]===w&&(!a||f===p);f+=5)t.moveTo(e[f]+e[f+2],e[f+1]),t.arc(e[f],e[f+1],e[f+2],0,o);if(u>0&&(t.lineWidth=u,t.strokeStyle=te(d),t.globalAlpha=.3*l*w*e[n+1],t.stroke()),t.globalAlpha=w*e[n+1],a&&e[p+2]>1.5){let[r,m,s]=[e[p],e[p+1],e[p+2]],g=t.createRadialGradient(r-.35*s,m-.42*s,.05*s,r,m,1.05*s),b=(x,i)=>te([16,8,0].reduce((v,y)=>v<<8|Math.round((d>>y&255)*x+255*i),0));g.addColorStop(0,b(.6,.4)),g.addColorStop(.3,b(1,0)),g.addColorStop(1,b(.5,0)),t.fillStyle=g}else t.fillStyle=te(d);t.fill()}t.restore()}var Te=["butt","round","square"],nt=["round","miter","bevel"],A,rt=96;function at(t,e,n,c,a,u){let{width:l,height:o}=t.canvas,f=e[n],d=e[c+1],w=[],[p,r,m,s]=[1/0,1/0,-1/0,-1/0];for(let y=a;y<u;){let C=[1,2,2,6][e[y]%4]*(e[y]<4);w.push(y);for(let h=y+1;h<=y+C;h+=2)p=Math.min(p,e[h]),m=Math.max(m,e[h]),r=Math.min(r,e[h+1]),s=Math.max(s,e[h+1]);y+=1+C}let g=f+2;if([p,r]=[Math.max(0,Math.floor(p-g)),Math.max(0,Math.floor(r-g))],[m,s]=[Math.min(l,Math.ceil(m+g)),Math.min(o,Math.ceil(s+g))],!(m>p&&s>r))return;A??(A=document.createElement("canvas").getContext("2d")),(A.canvas.width!==l||A.canvas.height!==o)&&Object.assign(A.canvas,{width:l,height:o});let b=(y,C,h)=>{y.beginPath();for(let E=C;E<h;E++){let M=w[E],U=e[M];if(E===C&&U>1&&M>a){let q=w[E-1];y.moveTo(...e[q]===3?[e[q+5],e[q+6]]:[e[q+1],e[q+2]])}U===1?y.moveTo(e[M+1],e[M+2]):U===2?y.lineTo(e[M+1],e[M+2]):U===3?y.bezierCurveTo(e[M+1],e[M+2],e[M+3],e[M+4],e[M+5],e[M+6]):y.closePath()}},x=y=>{let C=y*(d-1),h=Math.min(Math.floor(C),d-2),E=c+2+4*h;return[0,1,2,3].map(M=>e[E+M]+(e[E+4+M]-e[E+M])*(C-h))},i=w.length,v=Math.max(1,Math.ceil(i/rt));A.save(),A.beginPath(),A.rect(p,r,m-p,s-r),A.clip(),A.clearRect(p,r,m-p,s-r),A.lineCap=A.lineJoin="round",A.lineWidth=f+1.5;for(let y=0;y<i;y+=v){let[C,h,E,M]=x(Math.min(1,(y+v/2)/i));b(A,y,Math.min(i,y+v)),A.globalCompositeOperation="destination-out",A.strokeStyle="#000",A.stroke(),A.globalCompositeOperation="lighter",A.strokeStyle=F(C,h,E,M*e[n+4]),A.stroke()}b(A,0,i),A.globalCompositeOperation="destination-in",A.lineWidth=f,A.lineCap=Te[e[n+9]&3],A.strokeStyle="#000",A.stroke(),A.restore(),t.drawImage(A.canvas,p,r,m-p,s-r,p,r,m-p,s-r)}function it(t,e,n,c){let{width:a,height:u}=t.canvas,l=Math.max(0,Math.floor(e[n+2])-1),o=Math.max(0,Math.floor(e[n+3])-1),f=Math.min(a,Math.ceil(e[n+4])+1)-l,d=Math.min(u,Math.ceil(e[n+5])+1)-o;f>0&&d>0&&(A??(A=document.createElement("canvas").getContext("2d")),(A.canvas.width!==a||A.canvas.height!==u)&&Object.assign(A.canvas,{width:a,height:u}),A.clearRect(l,o,f,d),A.globalCompositeOperation="lighter",ue(A,e,n+W,c-W),A.globalCompositeOperation="source-over",t.drawImage(A.canvas,l,o,f,d,l,o,f,d))}function ue(t,e,n,c,a){for(t.miterLimit=4;n<c;){let u=n+W+e[n+10],l=e[n];if(l===-2){t.restore(),n=u;continue}if(l===-3){Qe(t,e,n),n=u;continue}if(l===-4){Ke(t,e,n,a),n=u;continue}if(l===-5){tt(t,e,n,u),n=u;continue}if(l===-6){let s=n+e[n+1];it(t,e,n,s),n=s;continue}let o=n+W,f=0,d=0,w=0;e[o]===5&&(f=o,o+=15,e[o]===7&&(o+=2+6*e[o+1])),e[o]===8&&(w=o,o+=2+4*e[o+1]),e[o]===6&&(d=o,o+=3);let p=o;for(t.beginPath();o<u;)switch(e[o]){case 1:t.moveTo(e[o+1],e[o+2]),o+=3;break;case 2:t.lineTo(e[o+1],e[o+2]),o+=3;break;case 3:t.bezierCurveTo(e[o+1],e[o+2],e[o+3],e[o+4],e[o+5],e[o+6]),o+=7;break;default:t.closePath(),o+=1}if(l===-1){t.save(),t.clip(),n=u;continue}let r=l>0?_e(t,e,f,n+1,e[n+4],5,13):null,m=e[n+8]>0?_e(t,e,f,n+5,e[n+8],8,11):null;if(d&&Ze(t,r??m,l,e[d+1],e[d+2]),m&&(t.fillStyle=m,t.fill()),w&&r){at(t,e,n,w,p,u),n=u;continue}r&&(t.lineWidth=l,t.lineCap=Te[e[n+9]&3],t.lineJoin=nt[e[n+9]>>2],t.strokeStyle=r,t.stroke()),n=u}}var ot=900,st=3;async function pe(t,{sombre:e=!1,soin:n=!1,module:c=ee}={}){if(!c)throw new Error("Chargez d\u2019abord le moteur Manim.");return lt((await WebAssembly.instantiate(await c,{})).exports,t,{sombre:e,soin:n})}function lt(t,e,{sombre:n=!1,soin:c=!1}={}){let a=t;if(a.manim_version?.()!==8)throw new Error("Version du moteur Manim incompatible.");let u=()=>{let i=new TextDecoder().decode(new Uint8Array(a.memory.buffer,a.out_ptr(),a.out_len()));return a.out_free(),i},l=new TextEncoder().encode(e),o=i=>{let v=a.alloc(l.length);new Uint8Array(a.memory.buffer,v,l.length).set(l);let y=a.manim_ouvre(v,l.length,(i?1:0)+(c?2:0));a.dealloc(v,l.length);let C=JSON.parse(u());if(!y)throw Object.assign(new Error(C.message),{ligne:C.ligne});return C},f=o(n),d=()=>{let i=JSON.parse(u()||'{"message":"Image impossible."}');return Object.assign(new Error(i.message),{ligne:i.ligne})},w=!!a.manim_simule(),p=null,r=0,m=0,s=0,g=()=>{let i=a.manim_fige();return i<r&&(r=0),m=s++&&i?Math.min(m,i):i,i||(s=0),new Float32Array(a.memory.buffer,a.manim_flux(),a.manim_taille())};function b(i,v,y){let{width:C,height:h}=i.canvas,E=new Uint8Array(a.memory.buffer,a.manim_pixels(),a.manim_pixels_taille()),M=a.manim_fond(),U=y&&M===(n?0:16777215);if(i.montre){i.montre(a,U?-1:M);return}let q=P=>{U?P.clearRect(0,0,C,h):(P.fillStyle=te(M),P.fillRect(0,0,C,h))};s>st&&m>r+ot&&(p??(p=document.createElement("canvas").getContext("2d")),(p.canvas.width!==C||p.canvas.height!==h)&&Object.assign(p.canvas,{width:C,height:h}),q(p),ue(p,v,0,m,E),r=m),s>8&&(s=1,m=1/0),r?(i.globalCompositeOperation="copy",i.drawImage(p.canvas,0,0),i.globalCompositeOperation="source-over"):q(i),ue(i,v,r,v.length,E)}let x={...f,image(i,v){if(!a)throw new Error("Cette sc\xE8ne est ferm\xE9e.");if(!a.manim_pose(i,v))throw d();return g()},approche(i,v=12){if(!a)throw new Error("Cette sc\xE8ne est ferm\xE9e.");if(!w)return 0;let y=performance.now();for(let C=2e6;;C*=2){let h=a.manim_approche(i,C),E=performance.now()-y;if(h<0)throw d();if(!h||3*E>v)return h}},dessine(i,v,y=!1){b(i,x.image(v,i.canvas.width),y)},dessineReglee(i,v=!1){if(!a.manim_pose_reglee(i.canvas.width))throw d();b(i,g(),v)},regle(i,v,y,C=0,h=!1){if(!a.manim_regle(v,y,C,i.canvas.width))throw d();b(i,g(),h)},valeurs(){a.manim_valeurs();let i=JSON.parse(u());return f.reglages.map((v,y)=>[i[2*y],i[2*y+1]])},agrandi:i=>!!a?.manim_agrandi?.(i),repos:(i,v)=>!!a.manim_repos(i,v),svg(i,v=1280){return x.image(i,v),a.manim_svg(),u()},planche(i,v){if(!n)return x.svg(i,v);o(!1);try{return x.svg(i,v)}finally{o(!0)}},ferme(){a?.manim_ferme(),a=null}};return x}var de=/\\(textbf|rouge|bleu)\s*\{/g;function ne(t,e=!1,n=""){let c=[],a=l=>{for(let o of l.split(/(\$[^$]+\$)/))o&&c.push(o.length>2&&o[0]==="$"?{t:o.slice(1,-1),tex:!0,gras:e,ton:n}:{t:o,tex:!1,gras:e,ton:n})},u=0;de.lastIndex=0;for(let l;l=de.exec(t);){let o=l.index+l[0].length,f=o,d=1;for(;f<t.length&&d;f++)t[f]==="{"?d++:t[f]==="}"&&d--;if(d)break;a(t.slice(u,l.index)),c.push(...ne(t.slice(o,f-1),e||l[1]==="textbf",l[1]==="textbf"?n:l[1])),de.lastIndex=u=f}return a(t.slice(u)),c}var ge={definition:"D\xE9finition",propriete:"Propri\xE9t\xE9",application:"Application",attention:"Attention"},ct=new RegExp(`^\\s*\\\\(${Object.keys(ge).join("|")})\\s*\\{([\\s\\S]*)\\}\\s*$`),ve=t=>{let e=ct.exec(t);return e?[e[1],e[2]]:["",t]},me=(t,e)=>{for(let n=e,c=0;n<t.length;n++)if(t[n]==="\\")n++;else if(t[n]==="{")c++;else if(t[n]==="}"&&!--c)return n;return-1},ut=/^\s*(\\(?:iff|implies|Leftrightarrow|Rightarrow|Longleftrightarrow|Longrightarrow)(?![a-zA-Z]))\s*/,ft=/^\s*\\text\s*\{\s*(donc|soit|d[’']où)\s*\}\s*/,qe=/^(?:=|<|>|\\(?:approx|simeq|equiv|leqslant|geqslant|leq|geq|le|ge|neq|ne|in|subset|to)(?![a-zA-Z]))/;function Pe(t){let e=/^\s*\\(ligne|resultat)\s*(?:\[([^\]]*)\]\s*)?\{/.exec(t);if(!e)return null;let n=e[0].length-1,c=me(t,n);if(c<0)return null;let a=t.slice(n+1,c).trim(),u=t.slice(c+1).trim(),l=u[0]==="{"&&me(u,0)>0?u.slice(1,me(u,0)).trim():"",o=e[1]==="resultat",f=ft.exec(a),d=e[2]?.trim()||(f?f[1][0].toUpperCase()+f[1].slice(1):"");if(f&&(a=a.slice(f[0].length)),/(?<!\\)\$|^(?:\p{L}{2,} |\p{L}+[’'])\p{L}/u.test(a))return{lien:"",gauche:"",signe:"",droite:a,tex:a,voix:l,resultat:o,mot:d,phrase:a};let w=ut.exec(a),p=w?.[1]??"";w&&(a=a.slice(w[0].length));let r=a.search(/(?<!\\)&/),m="",s=0;if(r>=0)m=qe.exec(a.slice(r+1).trimStart())?.[0]??"",s=a.length-a.slice(r+1).trimStart().length+m.length;else for(let b=0,x=0;b<a.length;b++){/[{([]/.test(a[b])?x++:/[})\]]/.test(a[b])&&x--;let i=x?null:qe.exec(a.slice(b));if(i){r=b,m=i[0],s=b+m.length;break}a[b]==="\\"&&(b+=/^\\(?:[a-zA-Z]+|.)/.exec(a.slice(b))[0].length-1)}let g=a.replace(/(?<!\\)&/g,"");return{lien:p,gauche:r>=0?a.slice(0,r).trim():"",signe:m,droite:(r>=0?a.slice(s):a).trim(),tex:`${p} ${g}`.trim(),voix:l,resultat:o,...d&&{mot:d}}}var Le=t=>{let e=Pe(t);return e?`${e.mot?`${e.mot} `:""}${e.phrase??`$${e.tex}$`}`:t},Ue=t=>ne(ve(Le(t))[1]).map(e=>e.t).join("");function Oe(t,e,n=(c,a)=>{c.textContent=a}){let c=[],[a,u]=ve(Le(e));if(a){let o=document.createElement("b");o.className=`dit-genre ${a}`,o.textContent=`${ge[a]}. `,c.push(o)}let l=null;for(let o of ne(u)){let f=()=>{let p=document.createElement(o.gras?"b":"span");return o.ton&&(p.className=`dit-${o.ton}`),p};if(o.tex){l=f(),n(l,o.t);let p=o.t.length<5?c.at(-1):null,r=p&&p.nodeName==="SPAN"&&!p.firstElementChild?/\S+ $/.exec(p.textContent)?.[0]:null;if(r&&r.length<14){let m=document.createElement("span"),s=p.cloneNode();m.style.whiteSpace="nowrap",s.textContent=r,p.textContent=p.textContent.slice(0,-r.length),m.append(s,l),c.push(m)}else c.push(l);continue}let d=o.t.replace(/ (?=[:;?!»])/g,"\u202F").replace(/(?<=\p{L})-(?=(?:ce|ils?|elles?|on|t)(?!\p{L}))/gu,"\u2060-\u2060"),w=l&&/^(?: (?:[mcdk]?m|km|k?g|c?[lL]|min|°C|%)(?![\p{L}\d]))?[\u202f)]*[.,:;?!»…)]*/u.exec(d)?.[0];if(w){let p=f();if(p.textContent=w,d=d.slice(w.length),l.parentNode)l.parentNode.append(p);else{let r=document.createElement("span");r.style.whiteSpace="nowrap",c[c.length-1]=r,r.append(l,p)}}if(l=null,d){let p=f();p.textContent=d,c.push(p)}}t.replaceChildren(...c)}var yt=new TextEncoder,pt=(...t)=>{let e=new Uint8Array(4*t.length),n=new DataView(e.buffer);return t.forEach((c,a)=>n.setUint32(4*a,c)),e};var wt=pt(65536,0,0,0,65536,0,0,0,1073741824);var be=(t,e=!0)=>`<svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true" ${e?'fill="currentColor"':'fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"'}><path d="${t}"/></svg>`,zt=be("M7 4.5v15a1 1 0 0 0 1.5.86l12-7.5a1 1 0 0 0 0-1.72l-12-7.5A1 1 0 0 0 7 4.5z"),_t=be("M6 4h4v16H6zM14 4h4v16h-4z"),Tt=be("M4 4v6h6M4.5 14a8 8 0 1 0 1.4-7.3L4 10",!1);var Re=16e6,je=8192;async function dt(t,e,{sombre:n=!1,soin:c=!1,depart:a=0,nu:u=!1,carte:l=!0,densite:o=1,largeurMin:f=0,module:d,tenue:w,surSon:p,surEtat:r,surFin:m,surFaute:s}={}){let[g,b]=await Promise.all([pe(e,{sombre:n,soin:c,...d&&{module:d}}),l?Q():null]),x=document.createElement("canvas"),{duree:i,cadre:v,etapes:y}=g,C=g.type==="figure",h=C?i:Math.min(a,i),E=!1,M=!1,U=0,q=0,P=-1,T=!1,z=i,S=0,L=1,O=0,V=!1,I=1,j=(k=h)=>{let _=y.length;for(;_&&y[_-1].t>k+1e-6;)_--;return _-1},re=k=>y[k+1]?y[k+1].t-1e-4:i,ae=1,H=0,$e=0;function Ie(){let k=x.offsetWidth,_=k?Math.round(200*Math.max(.8,Math.min(1.5,x.getBoundingClientRect().width/k)))/200:ae;return _===ae?!1:g.agrandi(ae=_)}function xe(){H=requestAnimationFrame(xe),!M&&!T&&N()}let ye=k=>k.propertyName==="transform"&&k.target.contains?.(t),Be=k=>{!H&&ye(k)&&xe()},we=k=>{ye(k)&&(cancelAnimationFrame(H),H=0,T||N())},ke=k=>{for(let[_,R]of[["transitionrun",Be],["transitionend",we],["transitioncancel",we]])document[k](_,R)};ke("addEventListener");function N(k){if((!M||H||$e++%12===0)&&Ie()&&(k=!0),E){k&&g.dessineReglee(B,u);return}if(!k&&P>=0&&(P===h||g.repos(P,h))){P=h;return}try{g.dessine(B,h,u),P=h}catch(_){Z(),s?.(_)}}let Y=0;function ie(){try{return g.approche(h)===0}catch(k){return Z(),s?.(k),!0}}function Me(){if(Y=0,!(T||M||E)){if(ie()){x.removeAttribute("aria-busy"),N(!0);return}x.setAttribute("aria-busy","true"),Y=requestAnimationFrame(Me)}}function oe(k){if(q=0,T||!M)return;let _=Math.min(.1,(k-(U||k))/1e3),R=j();Ne(_),U=k,S+=_;let G=h;if(h=Math.min(z,h+_,w&&S<w(R)?Math.max(h,re(R)):i),!ie()){M&&(h=G,q=requestAnimationFrame(oe));return}if(p)for(let $ of g.sons??[])$.t>=G&&$.t<h&&p($.nom,$.force);j()!==R&&(S=0),h>=z&&(M=!1,Ce()),N(),r?.(),M?q=requestAnimationFrame(oe):h>=z&&m?.()}function Ge(k=-1){T||C||(Ae(),z=k<0?i:re(k),!M&&(h>=i?(h=0,S=0):h>=re(j())-1e-6&&(S=1/0),M=!0,U=0,O=0,V&&J(),r?.(),q=requestAnimationFrame(oe)))}function Ne(k){B.canvas.width<=f||(k>0&&(O+=(k-O)*.08),!(I>1?O<.021:O<.03||L<.5)&&(I>1?V=!0:L*=.75,O=0,J()))}function De(k){if(!T){if(!k){B.ferme();let _=document.createElement("canvas");_.setAttribute("aria-hidden","true"),x.after(_),B=_.getContext("2d",{alpha:u}),J()}N(!0)}}let B=b&&!(C&&!g.reglages.length)&&K(b,x,u,De)||x.getContext("2d",{alpha:u,willReadFrequently:!!C});function Ce(){L=1,T||J()}function Z(){M=!1,Ce(),cancelAnimationFrame(q),q=0,r?.()}function Ae(){E&&(E=!1,P=-1)}function Fe(k,_,R){if(T)return;M&&Z();let G=g.reglages[k];if(G?.lecture&&i>0){Ee(i*(_-G.min)/(G.max-G.min));return}h=i;let $=!E;E=!0;try{g.regle(B,k,_,R,u)}catch(D){s?.(D)}$&&r?.()}function Ee(k){Ae(),h=Math.max(0,Math.min(i,k)),U=0,S=0,ie()?N():Y||(Y=requestAnimationFrame(Me)),r?.()}let se=0;function J(){let k=devicePixelRatio||1,_=x.clientWidth*k,R=Math.abs(se-_)<3?se:_,G=v[1]/v[0];for(I=M&&V?1:Math.max(1,Math.ceil(o/k-.01));I>1&&((I*R)**2*G>Re||I*R>je);)I--;if(!R)return;let $=Math.round(Math.min(Math.max(Math.min(f,2*R),R*I*L),je,Math.sqrt(Re/G))),D=B.canvas;D!==x&&(D.style.cssText=`position:absolute;left:${x.offsetLeft}px;top:${x.offsetTop}px;width:${x.offsetWidth}px;height:${x.offsetHeight}px;pointer-events:none`),!(!$||D.width===$)&&(D.width=$,D.height=Math.round($*v[1]/v[0]),N(!0))}x.style.cssText=`display:block;width:100%;aspect-ratio:${v[0]}/${v[1]}`,t.append(x);let le=new ResizeObserver(([k])=>{se=k?.devicePixelContentBoxSize?.[0].inlineSize??0,J()});try{le.observe(x,{box:"device-pixel-content-box"})}catch{le.observe(x)}return J(),{film:g,toile:x,lis:Ge,pause:Z,va:Ee,rang:j,change:Fe,get temps(){return h},get joue(){return M},get ferme(){return T},repeins(){T||N(!0)},detruis(){T=!0,M=!1,cancelAnimationFrame(q),cancelAnimationFrame(Y),cancelAnimationFrame(H),ke("removeEventListener"),le.disconnect(),B.ferme?.(),B.canvas!==x&&B.canvas.remove(),g.ferme(),x.remove()}}}var he=t=>(Math.round(t*1e3)/1e3).toLocaleString("fr-FR");function mt(t,e){let{film:n,toile:c}=t,a=n.reglages.map((r,m)=>({...r,k:m})),u=a.filter(r=>r.genre==="point"),l=(r,m,s)=>{if(t.change(r,m,s),a[r].lecture&&n.duree>0){f();return}let g=n.valeurs();for(let b of a)b.champ?(b.champ.value=g[b.k][0],b.sortie.textContent=he(g[b.k][0])):[b.x,b.y]=g[b.k]};for(let r of a.filter(m=>m.genre==="curseur")){let m=document.createElement("label"),s=document.createElement("span");r.champ=Object.assign(document.createElement("input"),{type:"range",min:r.min,max:r.max,step:r.pas,value:r.valeur}),r.sortie=document.createElement("output"),s.textContent=r.texte,r.champ.oninput=()=>l(r.k,+r.champ.value),r.sortie.textContent=he(r.valeur),m.append(s,r.champ,r.sortie),e.append(m)}let o=a.filter(r=>r.lecture&&n.duree>0);function f(){for(let r of o){let m=r.min+t.temps/n.duree*(r.max-r.min),s=Math.min(r.max,r.min+Math.round((m-r.min)/r.pas)*r.pas);s!==r.affiche&&(r.affiche=s,r.champ.value=s,r.sortie.textContent=he(s))}}f();let d=null,w=!1;function p(r){let m={ArrowRight:[1,0],ArrowLeft:[-1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[r],[s]=u;if(!m||!s||t.joue||t.temps<n.duree)return!1;let g=Math.max(.02,(s.pas||0)/n.cadre[0]);return l(s.k,s.x+m[0]*g,s.y+m[1]*g*n.cadre[0]/n.cadre[1]),!0}if(u.length){let r=s=>{let g=c.getBoundingClientRect();return[(s.clientX-g.left)/g.width,(s.clientY-g.top)/g.height,g]},m=s=>{if(t.joue||t.temps<n.duree)return null;let[g,b,x]=r(s);return u.map(i=>[Math.hypot((i.x-g)*x.width,(i.y-b)*x.height),i]).filter(([i])=>i<28).sort((i,v)=>i[0]-v[0])[0]?.[1]??null};c.tabIndex=0,c.style.touchAction="pan-y pinch-zoom",c.addEventListener("pointerdown",s=>{d=m(s),w=!!d,d&&(c.setPointerCapture(s.pointerId),s.preventDefault())}),c.addEventListener("pointermove",s=>{if(d){let[g,b]=r(s);l(d.k,g,b)}else s.pointerType==="mouse"&&(c.style.cursor=m(s)?"grab":"")});for(let s of["pointerup","pointercancel"])c.addEventListener(s,()=>{d=null});c.addEventListener("touchstart",s=>{m(s.touches[0])&&s.preventDefault()},{passive:!1}),c.addEventListener("keydown",s=>{p(s.key)&&(s.preventDefault(),s.stopPropagation())})}return{actualise:f,change:l,deplace:p,tenu(){let r=w;return w=!1,r}}}async function gt(t){let e=await fe(t),{exports:n}=await WebAssembly.instantiate(e,{});if(typeof n.manim_parole!="function")throw Error("Ce module Manim ne contient pas la lecture des formules.");let c=new Map,a=new TextEncoder,u=new TextDecoder,l=Object.freeze({lecture:"",explication:"",concepts:Object.freeze([]),complet:!1});function o(f){if(typeof f!="string"||f.length>4096)return l;let d=f.trim();if(!d)return l;if(c.has(d))return c.get(d);let w=a.encode(d);if(w.length>4096)return l;let p=n.alloc(w.length);try{new Uint8Array(n.memory.buffer,p,w.length).set(w),n.manim_parole(p,w.length);let r=JSON.parse(u.decode(new Uint8Array(n.memory.buffer,n.out_ptr(),n.out_len())));return Object.freeze(r.concepts),c.size>=256&&c.delete(c.keys().next().value),c.set(d,Object.freeze(r)),r}finally{n.out_free(),n.dealloc(p,w.length)}}return{analyse:o}}export{ge as GENRES,fe as chargerManim,ne as decoupe,Oe as ecrisPhrase,ve as genre,Pe as ligne,dt as monterImage,mt as monterReglages,Ue as nue,gt as ouvreParole,Q as ouvrirCarte,pe as ouvrirManim,K as surfaceDeCarte};
