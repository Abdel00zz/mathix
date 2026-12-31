//! Chaque scène d'exemple et d'essai s'ouvre, se joue jusqu'au bout, et donne la même image quel que soit
//! l'ordre dans lequel on la regarde.
use manim_engine::{Film, couleurs::Theme, rendu::svg::svg};
use manim_engine::reglages::Type;

fn toutes() -> Vec<(String, String)> {
    let mut l: Vec<_> = ["../../tikz/scenes", "essais"].iter().flat_map(|d| std::fs::read_dir(format!("{}/{d}", env!("CARGO_MANIFEST_DIR"))).unwrap()).map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "py")).map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).unwrap())).collect();
    l.sort();
    l
}
fn ouvre(nom: &str, s: &str, t: Theme) -> Film { Film::ouvre(s, t).unwrap_or_else(|e| panic!("{nom}, {e}")) }

#[test]
fn les_scenes_se_jouent_et_remontent_le_temps() {
    let l = toutes();
    assert!(l.len() >= 15, "{} scènes", l.len());
    std::thread::scope(|p| for (nom, s) in &l {
        p.spawn(move || {
            let (mut a, mut b) = (ouvre(nom, s, Theme::Clair), ouvre(nom, s, Theme::Clair));
            assert!(a.duree > 1.0, "{nom}");
            let n = (a.duree * 5.0) as usize;
            let duree = a.duree;
            let t = |i: usize| a_l_instant(i, n, duree);
            let suite: Vec<Vec<f32>> = (0..=n).map(|i| a.pose(t(i), 640.0).unwrap_or_else(|e| panic!("{nom} à {:.2} s, {e}", t(i))).flux.clone()).collect();
            for (i, x) in suite.iter().enumerate() { assert!(x.iter().all(|v| v.is_finite()), "{nom}, image {i}"); }
            assert!(suite.iter().filter(|x| !x.is_empty()).count() > n / 2, "{nom} est presque vide");
            // Un autre film, regardé dans le désordre, donne exactement les mêmes nombres.
            for k in 0..=n.min(30) { let i = (k * 37 + 11) % (n + 1); assert_eq!(b.pose(t(i), 640.0).unwrap().flux, suite[i], "{nom}, instant {:.2}", t(i)); }
        });
    });
}
fn a_l_instant(i: usize, n: usize, duree: f64) -> f64 { duree * i as f64 / n as f64 }

#[test]
fn les_exemples_du_studio_sont_sans_avis() {
    for (nom, s) in toutes() {
        let f = ouvre(&nom, &s, Theme::Sombre);
        if ["paires", "sphere", "gardien", "tangente", "riemann"].contains(&&*nom) { assert!(f.avis().is_empty(), "{nom} : {:?}", f.avis()); assert!(f.etapes().len() >= 4, "{nom}"); }
    }
}

#[test]
fn l_affiche_svg_est_bien_formee() {
    for (nom, s) in toutes() {
        let mut f = ouvre(&nom, &s, Theme::Clair);
        let x = svg(f.pose(f.duree / 2.0, 640.0).unwrap());
        assert!(x.starts_with("<svg ") && x.ends_with("</svg>") && !x.contains("NaN") && !x.contains("inf"), "{nom}");
        assert_eq!(x.matches("/>").count(), 1 + x.matches("<path").count() + x.matches("<stop").count(), "{nom}");
        assert_eq!(x.matches("<linearGradient").count(), x.matches("</linearGradient>").count(), "{nom}");
    }
}

/// Les exemples du guide se jouent tels quels, sans avis.
#[test]
fn les_exemples_du_guide_se_jouent() {
    let guide = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../doc/guides/MANIM.md")).unwrap();
    let blocs: Vec<&str> = guide.split("```python\n").skip(1).map(|b| b.split("```").next().unwrap()).collect();
    assert!(blocs.len() >= 2);
    for b in blocs {
        let source = if b.contains("class ") { b.to_string() } else { format!("from manim import *\nclass Extrait(Scene):\n    def construct(self):\n{}", b.lines().map(|l| format!("        {l}\n")).collect::<String>()) };
        let mut f = Film::ouvre(&source, Theme::Clair).unwrap_or_else(|e| panic!("{e}\n{source}"));
        assert!(f.avis().is_empty(), "{:?}", f.avis());
        let fin = f.duree;
        // Un extrait qui ne règle que le cadre ne dessine rien.
        let dessine = !f.pose(fin, 780.0).unwrap().flux.is_empty();
        assert!(dessine || !b.contains("self."), "{source}");
    }
}

/// Dégradé, halo et liseré : présents dans la suite, animés sans saut, et retirés quand l'auteur les retire.
#[test]
fn un_objet_porte_un_degrade_un_halo_et_un_lisere() {
    let s = |corps: &str| format!("from manim import *\nclass S(Scene):\n    def construct(self):\n{corps}");
    let suite = |corps: &str, part: f64| { let mut f = Film::ouvre(&s(corps), Theme::Sombre).unwrap(); assert!(f.avis().is_empty(), "{:?}", f.avis()); let t = f.duree * part; svg(f.pose(t, 800.0).unwrap()) };
    let x = suite("        self.add(Square(color=[RED, BLUE], fill_opacity=[0.1, 0.8]).set_glow(0.4, 0.5))\n", 1.0);
    assert_eq!((x.matches("<linearGradient").count(), x.matches("<path").count()), (2, 13), "{x}");
    assert!(x.contains("stop-opacity=\"0.13\""), "{x}");
    // Une couleur seule efface le dégradé visible ; un halo nul ne coûte rien.
    let x = suite("        c = Square(color=[RED, BLUE]).set_glow(0.4, 0.5)\n        self.play(c.animate.set_color(GREEN).set_glow(0, 0))\n", 1.0);
    assert_eq!(x.matches("<path").count(), 1);
    assert_eq!(x.matches("#83c167").count(), 2, "{x}");
    // Les lisérés d'un mot sont tous peints avant ses lettres.
    let x = suite("        self.add(MathTex('abc').set_background_stroke(color=RED, width=6))\n", 1.0);
    let l: Vec<bool> = x.split("<path").skip(1).map(|p| p.contains("fill=\"none\"")).collect();
    assert_eq!(l, [true, true, true, false, false, false]);
}

const REGLAGES: &str = include_str!("../essais/reglages.py");
#[test]
fn l_eleve_regle_un_nombre_et_tire_un_point() {
    let mut f = Film::ouvre(REGLAGES, Theme::Clair).unwrap();
    assert_eq!(f.genre, Type::Dynamique);
    assert!(f.avis().is_empty(), "{:?}", f.avis());
    // Le réglage part de la fin du film.
    assert!((f.valeurs()[0][0] - 3.0).abs() < 1e-9);
    // Le pas et les bornes tiennent, quel que soit le geste.
    f.regle(0, [2.2, 0.0]).unwrap();
    assert!((f.valeurs()[0][0] - 2.0).abs() < 1e-9);
    f.regle(0, [90.0, 0.0]).unwrap();
    assert!((f.valeurs()[0][0] - 4.0).abs() < 1e-9);
    let [l, h] = f.cadre();
    let place = |v: [f64; 2]| [(v[0] - 0.5) * l, (0.5 - v[1]) * h];
    f.regle(1, [0.5 + 1.7 / l, 0.5]).unwrap();
    let m = place(f.valeurs()[1]);
    assert!((m[0] - 1.5).abs() < 1e-4 && m[1].abs() < 1e-4, "{m:?}");
    // Un point tiré loin du cercle y reste.
    f.regle(2, [0.99, 0.5]).unwrap();
    let p = place(f.valeurs()[2]);
    assert!((p[0] - 4.5).abs() < 1e-2 && p[1].abs() < 0.05, "{p:?}");
    // Le film, lui, ne garde rien des réglages.
    let avant = f.pose(0.5, 640.0).unwrap().flux.clone();
    f.regle(0, [0.5, 0.0]).unwrap();
    f.pose_reglee(640.0);
    assert_eq!(avant, f.pose(0.5, 640.0).unwrap().flux);
}
#[test]
fn chaque_scene_a_un_type() {
    let joue = |entete: &str, corps: &str| Film::ouvre(&format!("from manim import *\n{entete}\nclass A(Scene):\n    def construct(self):\n        c = Circle()\n        a = ValueTracker(1)\n        self.add(c)\n{corps}"), Theme::Clair);
    let fixe = joue("", "        self.wait(1)\n").unwrap();
    assert_eq!(fixe.genre, Type::Figure);
    let bouge = "        self.play(c.animate.shift(UP))\n";
    assert_eq!(joue("", bouge).unwrap().genre, Type::Animation);
    assert_eq!(joue("#! type animation", bouge).unwrap().avis().len(), 0);
    // Un type écrit qui ne correspond pas se voit, à sa ligne.
    let faux = joue("#! type figure", bouge).unwrap();
    assert_eq!(faux.avis()[0].0, 2);
    assert!(faux.avis()[0].1.contains("« animation »"));
    for (entete, mot) in [("#! type film", "inconnu"), ("#! curseur b [0:1]", "« b »"), ("#! curseur c [0:1]", "ValueTracker"), ("#! curseur a [1:0]", "[min:max:pas]"), ("#! curseur a = 2 [0:1]", "ses bornes"), ("#! point c vers 2", "« vers »"), ("#! bouton x", "inconnue")] {
        let e = joue(entete, bouge).err().unwrap_or_else(|| panic!("« {entete} » est accepté"));
        assert!(e.ligne == 2 && e.message.contains(mot), "{entete} : {e}");
    }
}

#[test]
fn une_cible_n_est_lue_qu_une_fois() {
    // « l[f()] += 1 » appelle f une seule fois, et avant le membre de droite.
    let corps = "        l, vus = [0, 0, 0], []\n        def rang(k):\n            vus.append(k)\n            return k\n        l[rang(1)] += rang(2)\n        print(l, vus)\n        self.wait(1)\n";
    let f = Film::ouvre(&format!("from manim import *\nclass A(Scene):\n    def construct(self):\n{corps}"), Theme::Clair).unwrap();
    assert_eq!(f.avis()[0].1, "print : [0, 2, 0] [1, 2]");
}
#[test]
fn un_aller_retour_revient_a_son_depart() {
    let film = |fin: &str| {
        let mut f = Film::ouvre(&format!("from manim import *\nclass A(Scene):\n    def construct(self):\n        c = Circle(fill_opacity=1)\n        self.add(c)\n{fin}        self.wait(1)\n"), Theme::Clair).unwrap();
        let t = f.duree;
        f.pose(t, 640.0).unwrap().flux.clone()
    };
    let seul = film("");
    assert_eq!(film("        self.play(c.animate(rate_func=there_and_back).scale(2))\n"), seul);
    assert_eq!(film("        self.play(LaggedStart(c.animate(rate_func=there_and_back).shift(UP), c.animate.shift(0 * UP)))\n"), seul);
    assert_ne!(film("        self.play(c.animate.scale(2))\n"), seul);
}

/// L'écran d'une loupe redessine la scène, découpée à ses bords ; chaque découpe ouverte est refermée.
#[test]
fn la_loupe_agrandit_la_scene_sans_deborder() {
    let mut f = Film::ouvre(include_str!("../essais/loupe.py"), Theme::Clair).unwrap();
    assert!(f.avis().is_empty(), "{:?}", f.avis());
    let bornes = |l: &[f32]| { let (mut i, mut ouvertes, mut n) = (0, 0i32, 0); while i < l.len() { if l[i] == -1.0 { ouvertes += 1; n += 1; } if l[i] == -2.0 { ouvertes -= 1; } assert!((0..=1).contains(&ouvertes)); i += 11 + l[i + 10] as usize; } (ouvertes, n) };
    assert_eq!(bornes(&f.pose(0.5, 800.0).unwrap().flux), (0, 0));
    let l = f.pose(3.0, 800.0).unwrap();
    assert_eq!(bornes(&l.flux), (0, 1));
    // Le décor recopié d'une image à l'autre s'arrête toujours avant une découpe.
    f.pose(3.0, 800.0).unwrap();
    assert!(f.image.fige < f.image.flux.len() && f.image.flux[f.image.fige] == -1.0);
    let x = svg(&f.image);
    assert_eq!((x.matches("<clipPath").count(), x.matches("<g ").count(), x.matches("</g>").count()), (1, 1, 1), "{x}");
}

/// Un point suit la rotation d'un champ : sa distance au centre ne change pas, et l'angle est celui du temps passé.
#[test]
fn un_objet_suit_exactement_le_champ() {
    let s = "from manim import *\nclass S(Scene):\n    def construct(self):\n        p = Dot(2 * RIGHT, radius=0.01)\n        self.play(PhaseFlow(lambda q: np.array([-q[1], q[0], 0]), p, virtual_time=PI / 2), run_time=1)\n        x = p.get_center()\n        print(f'{x[0]:.4f} {x[1]:.4f}')\n        champ = VectorField(lambda q: np.array([-q[1], q[0], 0]))\n        p.move_to(2 * RIGHT)\n        champ.nudge(p, dt=PI, substeps=40)\n        x = p.get_center()\n        print(f'{x[0]:.4f} {x[1]:.4f}')\n";
    let f = Film::ouvre(s, Theme::Clair).unwrap();
    let l: Vec<&str> = f.avis().iter().map(|x| x.1.as_str()).collect();
    assert!(l.len() == 2 && ["print : 0.0000 2.0000", "print : -0.0000 2.0000"].contains(&l[0]) && ["print : -2.0000 0.0000", "print : -2.0000 -0.0000"].contains(&l[1]), "{l:?}");
}

/// Axe logarithmique : la valeur lue et la place se répondent.
#[test]
fn un_axe_logarithmique_place_les_puissances_a_egale_distance() {
    let s = "from manim import *\nclass S(Scene):\n    def construct(self):\n        ax = Axes(x_range=[0, 4], y_range=[-2, 6], y_axis_config={'scaling': LogBase(10)})\n        l = [ax.c2p(1, 10**k)[1] for k in range(-2, 7)]\n        d = [l[i + 1] - l[i] for i in range(8)]\n        x = ax.p2c(ax.c2p(3, 250))\n        print(f'{max(d) - min(d):.6f} {x[0]:.4f} {x[1]:.3f}')\n        self.add(ax)\n        self.wait()\n";
    let f = Film::ouvre(s, Theme::Clair).unwrap();
    assert_eq!(f.avis()[0].1, "print : 0.000000 3.0000 250.000");
}

/// Ce que le moteur ne lit pas est dit en clair, jamais dessiné de travers.
#[test]
fn les_fichiers_sont_refuses_avec_une_phrase_utile() {
    for (c, mot) in [("SVGMobject('logo.svg')", "aucun fichier"), ("ImageMobject('photo.png')", "aucun fichier"), ("Code(file_name='a.py')", "texte du programme"), ("StreamLines(lambda p: 0 * p)", "nul partout"), ("ChangeSpeed(Create(Dot()), {2: 1})", "entre 0 et 1")] {
        let e = Film::ouvre(&format!("from manim import *\nclass S(Scene):\n    def construct(self):\n        {c}\n"), Theme::Clair).err().unwrap_or_else(|| panic!("{c} accepté"));
        assert!(e.ligne == 4 && e.message.contains(mot), "{c} : {e}");
    }
}

/// Ce que montre une scène faite d'un seul trait horizontal : sa longueur à ces instants, et les avis.
fn bout(corps: &str, instants: &[f64]) -> (Vec<f32>, Vec<(usize, String)>) {
    let mut f = Film::ouvre(&format!("from manim import *\nclass A(Scene):\n    def construct(self):\n{corps}"), Theme::Clair).unwrap();
    let l = instants.iter().map(|t| longueur(&f.pose(*t, 1422.0).unwrap().flux)).collect();
    (l, f.avis().to_vec())
}
/// Le trait est le seul dessin : son début est en 12 et 13, son bout en 15 et 16, à cent pixels par unité.
fn longueur(x: &[f32]) -> f32 { (x[15] - x[12]) / 100.0 }
fn proches(a: &[f32], b: &[f32]) { assert!(a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.02), "{a:?} au lieu de {b:?}"); }

#[test]
fn un_suiveur_voit_ceux_qui_le_suivent_dans_la_scene() {
    let mene = "        p, d, e = ValueTracker(1), ValueTracker(0), ValueTracker(0)\n        r = always_redraw(lambda: Line([0, 0, 0], [e.get_value(), 0, 0]))\n        d.add_updater(lambda m: m.set_value(p.get_value() / 2))\n        e.add_updater(lambda m: m.set_value(4 * d.get_value()))\n";
    let joue = "        self.play(p.animate(rate_func=linear).set_value(2), run_time=1)\n        self.play(p.animate(rate_func=linear).set_value(1), run_time=1)\n        self.wait(1)\n";
    // Le trait suit e, qui suit d, qui suit p : quel que soit l'ordre d'entrée, l'image est la même.
    for ordre in ["d, e, r", "r, d, e", "r, e, d", "e, r, d"] {
        let (vu, avis) = bout(&format!("{mene}        self.add({ordre})\n{joue}"), &[0.0, 0.5, 1.0, 1.25, 2.0, 2.5]);
        proches(&vu, &[2.0, 3.0, 4.0, 3.5, 2.0, 2.0]);
        assert!(avis.is_empty(), "{ordre} : {avis:?}");
    }
}
#[test]
fn un_aller_retour_accorde_aussi_les_suiveurs() {
    // Au début et à la fin tout est à sa place : l'écart ne se voit qu'en chemin.
    let (vu, avis) = bout("        p, d = ValueTracker(1), ValueTracker(1)\n        d.add_updater(lambda m: m.set_value(p.get_value()))\n        self.add(always_redraw(lambda: Line([0, 0, 0], [d.get_value(), 0, 0])), d)\n        self.play(p.animate.set_value(3), rate_func=there_and_back, run_time=2)\n", &[0.0, 1.0, 2.0]);
    proches(&vu, &[1.0, 3.0, 1.0]);
    assert!(avis.is_empty(), "{avis:?}");
}
#[test]
fn une_teinte_et_un_groupe_suivent_aussi() {
    // Rien ne bouge que la couleur, ou le nombre de traits : le retard se verrait pareillement.
    for (dessin, traits) in [("Line([0, 0, 0], [2, 0, 0], color=RED if d.get_value() > 1.5 else BLUE)", 1), ("VGroup(*[Line([0, k, 0], [1, k, 0]) for k in range(int(d.get_value() + 0.5))])", 2)] {
        let film = |ordre: &str| {
            let mut f = Film::ouvre(&format!("from manim import *\nclass A(Scene):\n    def construct(self):\n        p, d = ValueTracker(1), ValueTracker(1)\n        d.add_updater(lambda m: m.set_value(p.get_value()))\n        r = always_redraw(lambda: {dessin})\n        self.add({ordre})\n        self.play(p.animate.set_value(3), run_time=2)\n"), Theme::Clair).unwrap();
            [0.0, 1.0, 2.0].map(|t| svg(f.pose(t, 960.0).unwrap()))
        };
        let (bon, inverse) = (film("d, r"), film("r, d"));
        assert_eq!(bon, inverse, "{dessin}");
        assert!(bon[0] != bon[1] && bon[1].matches("<path").count() == traits, "{dessin} : {}", bon[1]);
    }
}
#[test]
fn un_reglage_accorde_toute_la_chaine() {
    let mut f = Film::ouvre("from manim import *\n#! curseur p [0:4]\nclass A(Scene):\n    def construct(self):\n        p, d, e = ValueTracker(1), ValueTracker(1), ValueTracker(1)\n        d.add_updater(lambda m: m.set_value(p.get_value()))\n        e.add_updater(lambda m: m.set_value(d.get_value()))\n        self.add(always_redraw(lambda: Line([0, 0, 0], [e.get_value(), 0, 0])), e, d)\n", Theme::Clair).unwrap();
    for v in [3.0, 2.0] { f.regle(0, [v, 0.0]).unwrap(); proches(&[longueur(&f.pose_reglee(1422.0).flux)], &[v as f32]); }
}
#[test]
fn un_suiveur_qui_avance_a_chaque_image_reste_joue_pas_a_pas() {
    let (vu, avis) = bout("        r = Line([0, 0, 0], [1, 0, 0])\n        r.add_updater(lambda m: m.put_start_and_end_on([0, 0, 0], [m.get_end()[0] + 0.01, 0, 0]))\n        self.add(r)\n        self.wait(2)\n", &[1.0, 2.0]);
    assert!((vu[1] - vu[0] - 0.6).abs() < 0.02, "{vu:?}");
    assert!(avis.iter().any(|a| a.1.contains("60 images par seconde")), "{avis:?}");
}
