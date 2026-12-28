use super::*;
use crate::{Action, Construction, Mouvement};

const TIKZ: &str = r"%! point A2 = (1, 1) sur segment (-2,1) (4,1)
\draw [blue] (0,0) -- (A2);
\node [above] at (A2) {$A$};";

const MANIM: &str = "p = Dot([1,1,0])
self.add(p)
self.play(p.animate.move_to([3,1,0]),run_time=2,rate_func=linear)
self.wait(1.4)";

#[test]
fn tikz_resout_les_references_apres_lecture() {
    let code = r"% commentaire
       \draw [teal] (-2.25, 3e-2) -- (Sommet_2); % origine
       \node [left] at (Sommet_2) {$S$};
       %! point Sommet_2 = (0, .5) sur segment (0, 0) (0, 3) % échelle";
    assert_eq!(
        tikz(code).unwrap(),
        Construction {
            nom: "Sommet_2".into(),
            depart: [0.0, 0.5],
            segment: [[0.0, 0.0], [0.0, 3.0]],
            origine: [-2.25, 0.03],
            couleur: "teal".into(),
            etiquette: "S".into(),
            ancre: "left".into()
        }
    );
    assert_eq!(tikz(&TIKZ.replace("[blue]", "")).unwrap().couleur, "black");
}

#[test]
fn manim_enchaine_des_deplacements_et_des_pauses_en_millisecondes() {
    let code = "# trajectoire
       point_2 = Dot ( [ -1, +2, 0 ] )
       self.add ( point_2 )
       self.wait()
       self.play(point_2.animate.move_to([1.5, 3, 0]), rate_func=linear, run_time=.25)
       self.wait(0.1) # prévision
       self.play(point_2.animate.move_to([0, 1, 0]), rate_func=linear)";
    assert_eq!(
        manim(&code.replace('\n', "\r\n")).unwrap(),
        Mouvement {
            nom: "point_2".into(),
            depart: [-1.0, 2.0],
            actions: vec![
                Action::Attendre(1000.0),
                Action::Vers { cible: [1.5, 3.0], duree: 250.0 },
                Action::Attendre(100.0),
                Action::Vers { cible: [0.0, 1.0], duree: 1000.0 },
            ]
        }
    );
}

#[test]
fn tikz_signale_la_ligne_du_nom_inconnu_et_des_options_invalides() {
    for (avant, apres, ligne) in [
        ("(4,1)", "(-2,1)", 1),
        ("(1, 1)", "(∞, 1)", 1),
        ("sur segment", "sur droite", 1),
        ("(A2);", "(B);", 2),
        ("[blue]", "[blue, thick]", 2),
        ("[blue]", "[unknown]", 2),
        ("(0,0)", "(1e200,0)", 2),
        ("at (A2)", "at (X)", 3),
        ("[above]", "[unknown]", 3),
        ("{$A$}", "{$A}", 3),
        ("{$A$}", "{<img>}", 3),
    ] {
        let err = tikz(&TIKZ.replace(avant, apres)).unwrap_err();
        assert_eq!(err.source, "tikz");
        assert_eq!(err.ligne, ligne, "{apres}");
    }
}

#[test]
fn manim_refuse_les_appels_inconnus_et_donne_le_numero_de_ligne() {
    for (avant, apres, ligne) in [
        ("Dot", "Circle", 1),
        ("[1,1,0]", "[1,1,1]", 1),
        ("[1,1,0]", "[1,0]", 1),
        ("self.add(p)", "self.add(q)", 2),
        ("self.add(p)", "q = Dot([1,1,0])", 2),
        ("p.animate", "q.animate", 3),
        ("move_to", "rotate", 3),
        ("[3,1,0]", "[3,1,0.0001]", 3),
        ("run_time=2", "run_time=1,run_time=2", 3),
        ("run_time=2", "run_time=3/2", 3),
        ("run_time=2", "run_time=0", 3),
        ("run_time=2", "run_time=3600", 4),
        ("linear", "smooth", 3),
        (",rate_func=linear", "", 3),
        ("1.4", "-0.1", 4),
        ("1.4", "1e309", 4),
        ("1.4", "f()", 4),
    ] {
        let err = manim(&MANIM.replace(avant, apres)).unwrap_err();
        assert_eq!(err.source, "manim");
        assert_eq!(err.ligne, ligne, "{apres}");
    }
}

#[test]
fn aucun_prefixe_valide_ne_masque_du_code_en_plus() {
    for ajout in ["; pass", "\nimport os", "\nself.add(p)", "\nself.wait(1); x()", "\n🐍"] {
        assert!(manim(&format!("{MANIM}{ajout}")).is_err());
    }
    for ajout in [r"\draw (1,1) -- (A2);", "\n%! calcule t = 1", "\n\\fill (A2) circle (1);"] {
        assert!(tikz(&format!("{TIKZ}{ajout}")).is_err());
    }
}

#[test]
fn les_lecteurs_bornent_la_taille_les_lignes_et_le_nombre_d_actions() {
    assert!(tikz(&format!("{TIKZ}\n%{}", "a".repeat(65_536))).is_err());
    assert_eq!(manim(&format!("{MANIM}{}", "\n#".repeat(509))).unwrap_err().ligne, 513);
    assert!(manim(&format!("{MANIM}{}", "\nself.wait()".repeat(254))).is_ok());
    assert!(manim(&format!("{MANIM}{}", "\nself.wait()".repeat(255))).is_err());
}
