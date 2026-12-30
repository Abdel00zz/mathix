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
