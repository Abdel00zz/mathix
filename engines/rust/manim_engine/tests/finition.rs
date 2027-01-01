//! Finition du dessin : ce que l'œil remarque d'abord. Chaque règle est lue dans la liste d'affichage.
use manim_engine::{Film, couleurs::Theme, rendu::liste::TETE};

/// Un tracé : épaisseur, teinte du trait, opacité du fond, puis ses points à l'écran.
struct Trace { epais: f32, trait_: [f32; 3], opacite: f32, fond: f32, points: Vec<[f32; 2]> }
impl Trace {
    fn bord(&self, k: usize) -> (f32, f32) { self.points.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k]))) }
    fn large(&self, k: usize) -> f32 { let (a, b) = self.bord(k); b - a }
}
fn traces(corps: &str, classe: &str) -> Vec<Trace> {
    let s = format!("from manim import *\nclass S({classe}):\n    def construct(self):\n{}\n        self.wait()\n", corps.lines().map(|l| format!("        {l}")).collect::<Vec<_>>().join("\n"));
    let mut f = Film::ouvre(&s, Theme::Clair).unwrap_or_else(|e| panic!("{e}"));
    let flux = f.pose(0.5, 1420.0).unwrap().flux.clone();
    let (mut r, mut i) = (Vec::new(), 0);
    while i < flux.len() {
        let t = &flux[i..i + TETE];
        let fin = i + TETE + t[TETE - 1] as usize;
        let (mut points, mut j) = (Vec::new(), i + TETE);
        while j < fin { let n = match flux[j] as i32 { 1 | 2 => 2, 3 => 6, 4 => 0, 5 => 12, _ => 2 }; if flux[j] < 3.5 { points.extend(flux[j + 1..=j + n].chunks(2).map(|c| [c[0], c[1]])); } j += n + 1; }
        r.push(Trace { epais: t[0], trait_: [t[1], t[2], t[3]], opacite: t[4], fond: t[8], points });
        i = fin;
    }
    r
}

#[test]
fn un_nombre_d_axe_passe_devant_les_deux_axes_avec_son_lisere() {
    let l = traces("a = Axes(x_range=[0, 4, 1], y_range=[-2, 2, 1], x_axis_config={'numbers_to_include': [0, 1, 2]})\nself.add(a)", "Scene");
    let dernier_axe = l.iter().rposition(|t| t.fond == 0.0 && t.epais > 0.0 && t.points.len() == 2).unwrap();
    let liseres: Vec<usize> = (0..l.len()).filter(|i| l[*i].epais > 5.0 && l[*i].trait_ == [1.0; 3] && l[*i].opacite > 0.99).collect();
    assert_eq!(liseres.len(), 3, "un liseré par nombre");
    assert!(liseres.iter().all(|i| *i > dernier_axe), "les nombres se dessinent après l'axe vertical");
    assert!(l.iter().skip(dernier_axe).filter(|t| t.fond > 0.99).count() >= 3, "les chiffres suivent leur liseré");
}

#[test]
fn les_crochets_d_une_matrice_gardent_un_trait_egal() {
    for lignes in ["[[1], [2]]", "[[1], [2], [3], [4], [5], [6]]"] {
        let l = traces(&format!("m = Matrix({lignes})\nself.add(m.get_brackets()[0])"), "Scene");
        let c = &l[0];
        // La tige et le retour du crochet : même épaisseur, à un pixel près.
        let (gauche, haut) = (c.bord(0).0, c.bord(1).0);
        let tige = c.points.iter().filter(|p| p[0] > gauche + 0.5).map(|p| p[0] - gauche).fold(f32::INFINITY, f32::min);
        let retour = c.points.iter().filter(|p| p[1] > haut + 0.5).map(|p| p[1] - haut).fold(f32::INFINITY, f32::min);
        assert!((tige - retour).abs() < 1.5, "{lignes} : tige {tige}, retour {retour}");
        assert!(c.large(1) > 100.0);
    }
}

#[test]
fn dans_l_espace_une_pointe_montre_sa_face() {
    for theta in [-60, 10, 45, 130] {
        let l = traces(&format!("self.set_camera_orientation(phi=70*DEGREES, theta={theta}*DEGREES)\nself.add(ThreeDAxes(axis_config={{'include_ticks': False}}).z_axis)"), "ThreeDScene");
        let pointe = l.iter().find(|t| t.fond > 0.99).expect("une pointe pleine");
        // L'axe des z monte tout droit : la pointe est aussi large, vue de partout.
        assert!(pointe.large(0) > 15.0 && pointe.large(0) < 40.0, "caméra {theta} : largeur {}", pointe.large(0));
        let axe = l.iter().find(|t| t.fond == 0.0 && t.epais > 0.0).unwrap();
        let (a, b) = (pointe.bord(0), axe.bord(0));
        assert!(((a.0 + a.1) - (b.0 + b.1)).abs() < 2.0, "la pointe est centrée sur son axe");
    }
}

/// Genre de chaque tracé, dixième nombre de sa tête : ses bouts, et quatre fois la forme de ses angles.
fn genres(corps: &str) -> Vec<f32> {
    let s = format!("from manim import *\nclass S(Scene):\n    def construct(self):\n{}\n        self.wait()\n", corps.lines().map(|l| format!("        {l}")).collect::<Vec<_>>().join("\n"));
    let mut f = Film::ouvre(&s, Theme::Clair).unwrap_or_else(|e| panic!("{e}"));
    let flux = f.pose(0.5, 1420.0).unwrap().flux.clone();
    let (mut r, mut i) = (Vec::new(), 0);
    while i < flux.len() { r.push(flux[i + 9]); i += TETE + flux[i + TETE - 1] as usize; }
    r
}
#[test]
fn les_angles_et_les_bouts_suivent_l_auteur() {
    // Bouts plats et angles vifs, comme Manim ; une lettre garde des angles doux.
    assert_eq!(genres("self.add(Square())"), [4.0]);
    assert!(genres("self.add(MathTex('x'))").iter().all(|g| *g == 0.0));
    let l = "[LEFT, UP, RIGHT]";
    assert_eq!(genres(&format!("self.add(VMobject(joint_type=LineJointType.BEVEL, cap_style=CapStyleType.ROUND).set_points_as_corners({l}))")), [9.0]);
    assert_eq!(genres(&format!("self.add(VMobject(joint_type=LineJointType['ROUND']).set_points_as_corners({l}).set_cap_style(CapStyleType.SQUARE))")), [2.0]);
}

#[test]
fn une_trainee_porte_ses_teintes_le_long_de_son_chemin() {
    // Le suiveur du point entre après la trace : elle part quand même de sa première place et finit sur la dernière.
    let s = "from manim import *\nclass S(Scene):\n    def construct(self):\n        v = ValueTracker(0)\n        p = Dot().add_updater(lambda m: m.move_to([v.get_value(), 0, 0]))\n        t = TracedPath(p.get_center, stroke_opacity=[0, 1], stroke_width=4, stroke_color=[RED, BLUE, GREEN])\n        self.add(t, p)\n        self.play(v.animate.set_value(3), run_time=1, rate_func=linear)\n";
    let mut f = Film::ouvre(s, Theme::Sombre).unwrap();
    let flux = f.pose(0.75, 1422.0).unwrap().flux.clone();
    // Un seul trait : trois arrêts, de plus en plus présents.
    assert_eq!(flux[TETE..TETE + 2], [8.0, 3.0]);
    let arrets: Vec<&[f32]> = flux[TETE + 2..TETE + 14].chunks_exact(4).collect();
    assert_eq!(arrets.iter().map(|c| c[3]).collect::<Vec<_>>(), [0.0, 0.5, 1.0]);
    assert!(arrets[0][0] > 0.9 && arrets[1][2] > 0.7 && arrets[2][1] > 0.7, "{arrets:?}");
    let points = &flux[TETE + 14..TETE + flux[TETE - 1] as usize];
    let (x0, x1) = (points[1], points[points.len() - 2]);
    assert!((x0 - 711.0).abs() < 0.5 && (x1 - (711.0 + 2.25 * 100.0)).abs() < 1.0, "de {x0} à {x1}");
}
#[test]
fn un_degrade_suit_son_objet() {
    let suite = |corps: &str| {
        let s = format!("from manim import *\nclass S(Scene):\n    def construct(self):\n        {corps}\n        self.wait()\n");
        Film::ouvre(&s, Theme::Sombre).unwrap().pose(0.5, 1422.0).unwrap().flux.clone()
    };
    // Des teintes données avant les points attendent les points.
    let f = suite("self.add(VMobject(stroke_color=[RED, YELLOW, BLUE]).set_points_as_corners([LEFT, UP, RIGHT]))");
    assert_eq!((f[TETE], f[TETE + 15], f[TETE + 16]), (5.0, 7.0, 1.0));
    // Un quart de tour emmène le dégradé : sa droite, d'abord de bas en haut, devient couchée.
    let droite = |f: &[f32]| [f[TETE + 3] - f[TETE + 1], f[TETE + 4] - f[TETE + 2]];
    let debout = droite(&suite("self.add(Square(color=[RED, BLUE], sheen_direction=UP))"));
    let couche = droite(&suite("self.add(Square(color=[RED, BLUE], sheen_direction=UP).rotate(PI / 2))"));
    assert!(debout[0].abs() < 0.01 && debout[1] < -100.0, "{debout:?}");
    assert!(couche[1].abs() < 0.01 && couche[0] < -100.0, "{couche:?}");
}
#[test]
fn une_photo_confiee_se_montre_sous_son_nom() {
    use manim_engine::objets::photos;
    let s = "from manim import *\nclass S(Scene):\n    def construct(self):\n        a = ImageMobject('euler.webp')\n        a.height = 4\n        self.add(a)\n        self.wait()\n";
    photos::oublie();
    let e = Film::ouvre(s, Theme::Sombre).err().unwrap();
    assert!(e.ligne == 4 && e.message.contains("euler.webp"), "{e}");
    // Une taille qui ne va pas avec les pixels est refusée.
    assert!(!photos::confie("euler.webp", 3, 4, vec![255; 4]));
    assert!(photos::confie("euler.webp", 3, 4, [200, 100, 50, 255].repeat(12)));
    let mut f = Film::ouvre(s, Theme::Sombre).unwrap();
    let l = f.pose(0.5, 1422.0).unwrap();
    // Une seule image de trois points sur quatre, haute de quatre unités, large de trois : jamais découpée en carrés.
    assert_eq!((l.flux[0], l.flux[2], l.flux[3], l.pixels.len()), (-4.0, 3.0, 4.0, 48));
    let (x0, x1) = (l.flux[TETE], l.flux[TETE + 3]);
    assert!((x1 - x0 - 300.0).abs() < 1.0, "{x0} {x1}");
    photos::oublie();
}
