//! Joints du dessin : des formes collées ne laissent passer aucun fil du fond, et de deux surfaces confondues la dernière
//! dessinée l'emporte, d'où qu'on regarde.
use manim_engine::{Film, couleurs::Theme, rendu::{liste::TETE, mosaique::{FIN, MOSAIQUE}, toiles::CARRE}};

fn film(corps: &str, classe: &str) -> Film {
    let s = format!("from manim import *\nclass S({classe}):\n    def construct(self):\n{}\n        self.wait()\n", corps.lines().map(|l| format!("        {l}")).collect::<Vec<_>>().join("\n"));
    Film::ouvre(&s, Theme::Clair).unwrap_or_else(|e| panic!("{e}"))
}
fn flux(corps: &str, classe: &str) -> Vec<f32> { film(corps, classe).pose(0.5, 1420.0).unwrap().flux.clone() }
fn tetes(f: &[f32]) -> Vec<&[f32]> {
    let (mut r, mut i) = (Vec::new(), 0);
    while i < f.len() { let fin = i + TETE + f[i + TETE - 1] as usize; if f[i] == MOSAIQUE || f[i] == FIN { r.push(&f[i..i + TETE]); i += TETE; } else { r.push(&f[i..fin]); i = fin; } }
    r
}
/// Sous-chemins d'un tracé de lignes droites, et leur aire signée.
fn aires(t: &[f32]) -> Vec<f32> {
    let (mut k, mut l): (usize, Vec<Vec<[f32; 2]>>) = (TETE, Vec::new());
    while k < t.len() { match t[k] as u8 { 1 => { l.push(vec![[t[k + 1], t[k + 2]]]); k += 3; } 2 => { l.last_mut().unwrap().push([t[k + 1], t[k + 2]]); k += 3; } 3 => { l.last_mut().unwrap().push([t[k + 5], t[k + 6]]); k += 7; } _ => k += 1 } }
    l.iter().map(|p| (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a[0] * b[1] - a[1] * b[0] }).sum::<f32>() / 2.0).collect()
}
const CARRE2: &str = "def c(x, y, couleur, op=1, l=1, h=1):\n    return Polygon([x, y, 0], [x + l, y, 0], [x + l, y + h, 0], [x, y + h, 0], stroke_width=0, fill_color=couleur, fill_opacity=op)\n";
fn formes(corps: &str) -> Vec<f32> { flux(&format!("{CARRE2}{corps}"), "Scene") }

#[test]
fn deux_formes_collees_de_meme_teinte_ne_font_qu_un_trace() {
    for op in [1.0, 0.4] {
        let f = formes(&format!("self.add(c(-1, 0, BLUE, {op}), c(0, 0, BLUE, {op}))"));
        let l = tetes(&f);
        assert_eq!(l.len(), 1, "opacité {op}");
        let a = aires(l[0]);
        assert_eq!(a.len(), 2, "chaque forme garde son tour");
        assert!((a[0] - a[1]).abs() < 1.0 && a[0].abs() > 100.0, "{a:?}");
    }
}

#[test]
fn deux_tours_opposes_s_accordent_au_lieu_de_s_annuler() {
    let f = formes("d = Polygon([0, 0, 0], [0, 1, 0], [1, 1, 0], [1, 0, 0], stroke_width=0, fill_color=BLUE, fill_opacity=1)\nself.add(c(-1, 0, BLUE), d)");
    let l = tetes(&f);
    assert_eq!(l.len(), 1);
    let a = aires(l[0]);
    assert!(a[0] * a[1] > 0.0, "les deux tours vont dans le même sens : {a:?}");
}

#[test]
fn des_teintes_differentes_forment_une_mosaique() {
    let f = formes("self.add(c(-1, 0, BLUE), c(0, 0, RED), c(0, 1, GREEN))");
    let l = tetes(&f);
    assert_eq!(l.iter().map(|t| t[0]).collect::<Vec<_>>(), [MOSAIQUE, 0.0, 0.0, 0.0, FIN]);
    assert_eq!(l[0][1] as usize, f.len(), "la tête dit où la mosaïque finit");
    for t in &l[1..4] { for k in (TETE..t.len()).filter(|k| t[*k] <= 2.0 && *k + 2 < t.len()).take(1) { assert!(t[k + 1] >= l[0][2] && t[k + 1] <= l[0][4]); } }
}

#[test]
fn ce_qui_ne_se_touche_pas_ou_se_recouvre_reste_comme_avant() {
    for (quoi, corps) in [
        ("écartées", "self.add(c(-1, 0, BLUE), c(0.02, 0, BLUE))"),
        ("recouvertes", "self.add(c(-1, 0, BLUE), c(-0.5, 0, RED))"),
        ("par un coin", "self.add(c(-1, 0, BLUE), c(0, 1, RED))"),
        ("avec un trait", "a = c(-1, 0, BLUE).set_stroke(WHITE, 2)\nself.add(a, c(0, 0, RED).set_stroke(WHITE, 2))"),
    ] {
        let f = formes(corps);
        let l = tetes(&f);
        assert!(l.len() >= 2 && l.iter().all(|t| t[0] >= 0.0), "{quoi} : {:?}", l.iter().map(|t| t[0]).collect::<Vec<_>>());
    }
}

#[test]
fn une_forme_ne_passe_pas_devant_ce_qui_la_recouvre() {
    // Le disque est dessiné après le premier carré et avant le second, qui le couvre à moitié : l'ordre doit rester.
    let f = formes("self.add(c(-1, 0, BLUE), Circle(0.3, color=WHITE, fill_opacity=1, stroke_width=0).move_to([0, 0.5, 0]), c(0, 0, BLUE))");
    assert_eq!(tetes(&f).len(), 3);
    // Ailleurs, il ne gêne pas.
    let f = formes("self.add(c(-1, 0, BLUE), Circle(0.3, color=WHITE, fill_opacity=1, stroke_width=0).move_to([3, 2, 0]), c(0, 0, BLUE))");
    assert_eq!(tetes(&f).len(), 2);
}

#[test]
fn les_rectangles_de_riemann_et_les_secteurs_se_tiennent() {
    let f = flux("a = Axes(x_range=[0, 4], y_range=[0, 4])\ng = a.plot(lambda x: 0.2 * x * x + 0.5)\nself.add(a.get_riemann_rectangles(g, x_range=[0, 4], dx=0.25, stroke_width=0, color=BLUE, fill_opacity=0.5))", "Scene");
    assert_eq!(tetes(&f).len(), 1, "seize rectangles, un seul tracé");
    let f = flux("self.add(*[Sector(radius=2, angle=TAU / 7, start_angle=k * TAU / 7, color=[RED, BLUE, GREEN][k % 3], fill_opacity=0.6, stroke_width=0) for k in range(7)])", "Scene");
    let l = tetes(&f);
    assert_eq!(l.iter().filter(|t| t[0] == MOSAIQUE).count(), 1);
    assert!(l.iter().all(|t| t[0] <= 0.0 && t[0] != CARRE) && l[0][0] == MOSAIQUE && l.last().unwrap()[0] == FIN, "tous les secteurs sont dans la mosaïque");
}

#[test]
fn une_image_de_formes_collees_ne_depend_que_de_l_instant() {
    let s = format!("{CARRE2}g = VGroup(c(-1, 0, BLUE), c(0, 0, BLUE), c(0, 1, RED))\nself.add(g)\nself.play(g[0].animate.shift(LEFT), Rotate(g[1], PI), run_time=2)\nself.play(g[0].animate.shift(RIGHT), run_time=1)");
    let (mut f, t) = (film(&s, "Scene"), [0.0, 0.01, 0.7, 1.0, 1.99, 2.0, 2.5, 2.995, 3.0, 3.4]);
    let aller: Vec<Vec<f32>> = t.iter().map(|t| f.pose(*t, 1420.0).unwrap().flux.clone()).collect();
    for k in [9, 3, 0, 7, 1, 8, 5, 2, 6, 4] { assert!(f.pose(t[k], 1420.0).unwrap().flux == aller[k], "à {} s", t[k]); }
    assert!(aller[0].iter().any(|x| *x == MOSAIQUE) && !tetes(&aller[2]).iter().any(|t| t[0] == MOSAIQUE), "collées au départ, séparées en route");
}

/// Un carré de surface : teinte du fond, coins, profondeurs, rang dans la liste, et s'il partage son plan.
struct Carre { fond: [f32; 3], coins: [[f32; 2]; 4], prof: [f32; 4], plan: bool }
fn carres(f: &[f32]) -> Vec<Carre> {
    tetes(f).into_iter().filter(|t| t[0] == CARRE).map(|t| Carre { fond: [t[5], t[6], t[7]], coins: [0, 1, 2, 3].map(|k| [t[TETE + 4 * k], t[TETE + 4 * k + 1]]), prof: [0, 1, 2, 3].map(|k| t[TETE + 22 + k]), plan: t[TETE + 17] as u32 & 256 != 0 }).collect()
}
impl Carre {
    /// Profondeur sous le point `p`, s'il est dans le carré.
    fn sous(&self, p: [f32; 2]) -> Option<f64> {
        for (a, b, c) in [(0, 1, 2), (0, 2, 3)] {
            let d = |k: usize| [0, 1].map(|i| f64::from(self.coins[k][i] - self.coins[a][i]));
            let (u, v, w) = (d(b), d(c), [0, 1].map(|i| f64::from(p[i] - self.coins[a][i])));
            let n = u[0] * v[1] - u[1] * v[0];
            if n.abs() < 1e-3 { continue; }
            let (x, y) = ((w[0] * v[1] - w[1] * v[0]) / n, (u[0] * w[1] - u[1] * w[0]) / n);
            if x >= 0.0 && y >= 0.0 && x + y <= 1.0 { let z = |k: usize| f64::from(self.prof[k]); return Some(z(a) + x * (z(b) - z(a)) + y * (z(c) - z(a))); }
        }
        None
    }
}
const PLAN: &str = "def plan(x, l, n, couleur, a=0, op=1):\n    return Surface(lambda u, v: np.array([x + l * u, l * v * np.cos(a), l * v * np.sin(a)]), u_range=[-1, 1], v_range=[-1, 1], lisse=True, resolution=n, fill_color=couleur, fill_opacity=op, stroke_opacity=0)\n";
fn vue(phi: f64, theta: f64, corps: &str) -> Vec<Carre> { carres(&flux(&format!("{PLAN}self.set_camera_orientation(phi={phi}*DEGREES, theta={theta}*DEGREES)\n{corps}"), "ThreeDScene")) }
/// Des points où les deux teintes se superposent : laquelle se voit, d'après l'ordre du dessin puis d'après la profondeur.
fn dernieres(l: &[Carre], n: usize) -> (usize, usize, usize) {
    let (dessus, mut points, mut ordre, mut devant) = (l.last().unwrap().fond, 0, 0, 0);
    for i in 0..n { for j in 0..n {
        let p = [1420.0 * (i as f32 + 0.37) / n as f32, 800.0 * (j as f32 + 0.61) / n as f32];
        let ici: Vec<(usize, f64, bool)> = l.iter().enumerate().filter_map(|(k, c)| c.sous(p).map(|z| (k, z, c.fond == dessus))).collect();
        type L = Vec<(usize, f64, bool)>;
        let (a, b): (L, L) = ici.iter().copied().partition(|x| x.2);
        if a.is_empty() || b.is_empty() { continue; }
        points += 1;
        ordre += usize::from(a.iter().all(|x| b.iter().all(|y| x.0 > y.0)));
        devant += usize::from(a.iter().all(|x| b.iter().all(|y| x.1 > y.1)));
    } }
    (points, ordre, devant)
}

#[test]
fn de_deux_surfaces_confondues_la_derniere_l_emporte_de_partout() {
    for op in [1.0, 0.5] { for phi in [10, 50, 80, 130] { for theta in [-90, -37, 12, 75, 160] {
        let l = vue(phi as f64, theta as f64, &format!("self.add(plan(0, 2, (1, 1), BLUE), plan(0.5, 1, (9, 7), RED, 0, {op}))"));
        let (n, ordre, devant) = dernieres(&l, 120);
        assert!(n > 20, "{n} points communs, phi {phi} theta {theta}");
        assert_eq!((ordre, devant), (n, n), "opacité {op}, phi {phi}, theta {theta}");
    } } }
}

#[test]
fn trois_surfaces_confondues_gardent_leur_ordre() {
    let l = vue(60.0, -40.0, "self.add(plan(0, 2, (4, 4), BLUE), plan(0, 1, (3, 5), RED), plan(0, 0.5, (6, 4), GREEN))");
    let teintes: Vec<[f32; 3]> = l.iter().fold(Vec::new(), |mut r, c| { if !r.contains(&c.fond) { r.push(c.fond); } r });
    assert_eq!(teintes.len(), 3);
    let centre = l.iter().filter(|c| c.fond == *teintes.last().unwrap()).flat_map(|c| c.coins).fold([0.0, 0.0, 0.0], |s: [f32; 3], p| [s[0] + p[0], s[1] + p[1], s[2] + 1.0]);
    let p = [centre[0] / centre[2] + 0.3, centre[1] / centre[2] + 0.2];
    let z: Vec<f64> = teintes.iter().map(|t| l.iter().filter(|c| c.fond == *t).filter_map(|c| c.sous(p)).fold(f64::NEG_INFINITY, f64::max)).collect();
    assert!(z[0] < z[1] && z[1] < z[2], "{z:?}");
}

#[test]
fn des_surfaces_qui_se_traversent_ou_s_assemblent_ne_bougent_pas() {
    for (quoi, corps) in [
        ("se traversent", "self.add(plan(0, 2, (1, 1), BLUE), plan(0, 2, (3, 3), RED, 0.6))"),
        ("bord à bord", "self.add(plan(-1, 1, (2, 2), BLUE), plan(1, 1, (3, 3), RED))"),
        ("décalées", "self.add(plan(0, 2, (1, 1), BLUE), plan(0, 1, (3, 3), RED).shift(0.01 * OUT))"),
        ("seule", "self.add(plan(0, 2, (5, 5), BLUE))"),
    ] { assert!(vue(60.0, -40.0, corps).iter().all(|c| !c.plan), "{quoi}"); }
}
