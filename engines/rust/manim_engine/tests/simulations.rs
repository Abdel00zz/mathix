//! Les simulations vues depuis une scène : horloge, mesures, sauts dans le temps, fautes. Les lois physiques elles-mêmes
//! sont vérifiées dans la caisse `simulation`.
use manim_engine::{Film, couleurs::Theme, rendu::svg::svg};

fn scene(corps: &str) -> String { format!("from manim import *\nclass S(ThreeDScene):\n    def construct(self):\n{}", corps.lines().map(|l| format!("        {l}\n")).collect::<String>()) }
fn ouvre(corps: &str) -> Film { Film::ouvre(&scene(corps), Theme::Clair).unwrap_or_else(|e| panic!("{e}\n{corps}")) }
fn faute(corps: &str) -> String { match Film::ouvre(&scene(corps), Theme::Clair) { Err(e) => e.to_string(), Ok(_) => panic!("sans faute : {corps}") } }
/// Ce que « print » écrit.
fn dits(corps: &str) -> Vec<f64> { ouvre(corps).avis().iter().filter_map(|(_, m)| m.strip_prefix("print : ")?.trim().parse().ok()).collect() }

#[test]
fn une_scene_lit_les_grandeurs_de_la_simulation() {
    // Une planète sur un cercle de rayon 1 : période 2π, énergie -1/2, vitesse 1.
    let d = dits("p = NBody([[0, 0, 0], [1, 0, 0]], [[0, 0, 0], [0, 1, 0]], [1, 1e-9], softening=0)\nprint(p.measure('energy') * 1e9)\np.set_time(PI)\nprint(p.position_of(1)[0])\nprint(p.speed_of(1))\nprint(p.get_count())");
    assert!((d[0] + 0.5).abs() < 1e-6 && (d[1] + 1.0).abs() < 2e-3 && (d[2] - 1.0).abs() < 1e-3 && d[3] == 2.0, "{d:?}");
    // La chaleur s'étale sans se perdre ; la valeur au centre baisse.
    let d = dits("h = HeatField(lambda x, y: 1 if x**2 + y**2 < 1 else 0, width=6, height=6, resolution=60)\nprint(h.value_at(ORIGIN))\nh.set_time(1)\nprint(h.value_at(ORIGIN))\nh.shift(RIGHT * 2)\nprint(h.value_at(RIGHT * 2))");
    assert!(d[0] > 0.99 && d[1] < 0.8 && d[1] > 0.3 && (d[1] - d[2]).abs() < 1e-6, "{d:?}");
    // Un grain se suit là où l'objet a été déplacé et agrandi.
    let d = dits("p = NBody([[0, 0, 0], [1, 0, 0]], G=0, radius=0.1)\np.shift(UP).scale(2, about_point=UP)\nprint(p.position_of(1)[0])\nprint(p.position_of(1)[1])");
    assert!((d[0] - 2.0).abs() < 1e-6 && (d[1] - 1.0).abs() < 1e-6, "{d:?}");
}

#[test]
fn sauter_loin_se_fait_par_morceaux_et_donne_la_meme_image() {
    let s = "u = WaveField(width=6, height=4, resolution=120, sources=[ORIGIN], speed=2)\nself.add(u)\nu.start(1)\nself.wait(6)";
    let (mut a, mut b) = (ouvre(s), ouvre(s));
    assert!(a.simule());
    let mut n = 0;
    let mut avant = f64::INFINITY;
    loop {
        let r = a.approche(5.5, 3e6).unwrap();
        assert!(r <= avant, "{r} après {avant}");
        avant = r;
        n += 1;
        if r == 0.0 { break; }
        assert!(n < 5000);
    }
    assert!(n > 5, "{n} morceaux");
    let x = { let i = a.pose(5.5, 640.0).unwrap(); (i.flux.clone(), i.pixels.clone()) };
    for k in 0..=10 { b.pose(5.5 * f64::from(k) / 10.0, 640.0).unwrap(); }
    let i = b.pose(5.5, 640.0).unwrap();
    assert!(x.0 == i.flux && x.1 == i.pixels);
    // Une scène sans simulation est toujours prête.
    let mut c = ouvre("self.play(Create(Circle()))");
    assert!(!c.simule() && c.approche(0.5, 0.0).unwrap() == 0.0);
}

#[test]
fn une_forme_sert_de_mur_et_de_depart() {
    let d = dits("a = Annulus(inner_radius=0.5, outer_radius=1)\nh = HeatField(a, width=4, height=4, resolution=80)\nprint(h.value_at(RIGHT * 0.75))\nprint(h.value_at(ORIGIN))\nprint(h.value_at(RIGHT * 1.5))\ng = HeatField(VGroup(Square(1).shift(LEFT), Square(1).shift(RIGHT)), width=4, height=4, resolution=80)\nprint(g.value_at(RIGHT))\nprint(g.value_at(ORIGIN))");
    assert_eq!(d, [1.0, 0.0, 0.0, 1.0, 0.0]);
}

#[test]
fn les_fautes_disent_quoi_changer() {
    for (corps, mot) in [
        ("NBody('soleil')", "galaxy"),
        ("NBody([[0, 0, 0], [1, 0, 0]], [[0, 0, 0]])", "velocities"),
        ("NBody([[0, 0, 0]], masses=[-1])", "masse"),
        ("HardGas(5000, width=1, height=1, radius=0.1)", "ne tiennent pas"),
        ("WaveField(resolution=900)", "resolution"),
        ("WaveField(cmap='arcenciel')", "viridis"),
        ("WaveField(boundary='mur')", "absorb"),
        ("HeatField(width=-1)", "width"),
        ("FluidField(Circle(0.3), reynolds=100000)", "Reynolds"),
        ("QuantumField(center=[[0, 0, 0], [1, 0, 0]], momentum=[1, 0, 0])", "élans"),
        ("Cloth(pins='bas')", "corners"),
        ("NBody('galaxy', count=50).measure('bruit')", "energy"),
        ("NBody('galaxy', count=50).value_at(ORIGIN)", "champ"),
        ("NBody('galaxy', count=20000).set_time(100).measure('energy')", "trop de calculs"),
    ] {
        let f = faute(corps);
        assert!(f.contains(mot), "{corps} : {f}");
        assert!(f.contains("ligne 4"), "{f}");
    }
}

#[test]
fn le_svg_porte_l_image_et_les_grains() {
    let mut f = ouvre("self.add(HeatField(lambda x, y: x, width=4, height=2, resolution=16), NBody([[0, 0, 0], [1, 0, 0]], G=0, radius=0.1, shaded=False))\nself.wait(1)");
    let x = svg(f.pose(0.5, 640.0).unwrap());
    assert_eq!((x.matches("<image ").count(), x.matches("<g>").count()), (1, 1), "{x}");
    let png = x.split("base64,").nth(1).unwrap().split('"').next().unwrap();
    assert!(png.starts_with("iVBORw0KGgo"), "{png}");
}
