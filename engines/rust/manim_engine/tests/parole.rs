use manim_engine::parole::analyse;

#[test]
fn sens_de_la_notation() {
    for (tex, dit, concept) in [
        (
            "f^{-1}(x)",
            "La fonction réciproque de f, appliquée à x",
            "fonction réciproque",
        ),
        ("f(x)^{-1}", "l’inverse de f de x", "inverse"),
        ("g'(t)", "La dérivée de g en t", "dérivée"),
        ("g^{\\prime}(t)", "La dérivée de g en t", "dérivée"),
        ("[BC]", "Le segment B C", "segment"),
        ("(BC)", "La droite passant par B et C", "droite"),
        ("BC", "La longueur B C", "longueur"),
        (r"\overrightarrow{BC}", "Le vecteur B C", "vecteur"),
        (
            "i^{2}=-1",
            "i au carré est égal à moins un",
            "nombre imaginaire",
        ),
        (
            r"x\in\mathbb{R}^{*}",
            "x appartient à l’ensemble des nombres réels non nuls",
            "nombre réel",
        ),
        (
            r"\forall\varepsilon>0",
            "Pour tout epsilon strictement supérieur à zéro",
            "pour tout",
        ),
        (
            r"a\approx 27{,}3\,\mathrm{mm}",
            "a vaut environ vingt-sept virgule trois millimètres",
            "valeur approchée",
        ),
        (
            r"\int_a^b f(t)\,\mathrm{d}t",
            "L’intégrale de a à b de f de t, par rapport à t",
            "intégrale",
        ),
    ] {
        let p = analyse(tex);
        assert_eq!(p.lecture, dit, "{tex}");
        assert_eq!(p.concepts[0], concept, "{tex}");
        assert!(p.complet && !p.explication.is_empty(), "{tex}");
    }
}

#[test]
fn condition_et_ordre() {
    for tex in [
        r"P(A\mid B)",
        "P(A|B)",
        "P_B(A)",
        r"\mathbb{P}\left(A\mid B\right)",
    ] {
        let p = analyse(tex);
        assert_eq!(p.lecture, "La probabilité de A sachant B", "{tex}");
        assert!(p.explication.contains("B est réalisé"));
    }
    assert!(analyse("P_{A}(B)").explication.contains("A est réalisé"));
    assert_eq!(analyse(r"P(A\cap B)").concepts[0], "intersection");
}

#[test]
fn structure_et_mesures() {
    assert_eq!(analyse("(x+2)^2").lecture, "x plus deux, le tout au carré");
    assert_eq!(analyse(r"\frac{P}{\pi}").lecture, "P sur pi");
    assert_eq!(
        analyse(r"\sqrt{\frac{x}{2}}").lecture,
        "la racine carrée de x sur deux"
    );
    assert_eq!(analyse(r"60^\circ").lecture, "soixante degrés");
    assert_eq!(
        analyse(r"1\,810\,\text{cm}^2").lecture,
        "mille huit cent dix centimètres carrés"
    );
    assert_eq!(analyse("2m").lecture, "deux fois m");
    assert!(analyse(r"\overrightarrow{AA}").explication.contains("nul"));
    assert!(
        analyse("x^{2}=-1")
            .explication
            .contains("aucune solution réelle")
    );
}

#[test]
fn entree_inconnue_ou_trop_profonde() {
    for mauvais in [
        "",
        "x+",
        r"\frac{x}",
        "(AB]",
        r"\inconnue{x}",
        r"\sqrt{}",
        r"\int_a^b f(x)",
        &"(".repeat(80),
        &"a".repeat(5000),
        &format!("{}x", r"\sqrt".repeat(150)),
    ] {
        let p = analyse(mauvais);
        assert!(
            !p.complet && p.explication.is_empty() && p.lecture.is_empty(),
            "{mauvais}"
        );
    }
    assert!(analyse("x+1").complet);
}

/// Dans un cours, A(x) et u(x) sont des images ; a(b+c) reste un produit, et (Ox) un axe.
#[test]
fn fonctions_et_axes() {
    for (tex, dit) in [
        ("A(x)", "A de x"),
        ("u(x)=x^2+1", "u de x est égal à x au carré plus un"),
        ("A(x+h)-A(x)", "A de x plus h moins A de x"),
        ("u(x)v'(x)", "u de x fois La dérivée de v en x"),
        (
            "a(b+c)",
            "a fois entre parenthèses, b plus c, fin de parenthèse",
        ),
        ("(Ox)", "l’axe O x"),
    ] {
        assert_eq!(analyse(tex).lecture, dit, "{tex}");
    }
}
