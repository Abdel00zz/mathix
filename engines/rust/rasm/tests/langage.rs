//! Le langage, vu de l'extérieur : ce qu'il accepte, ce qu'il refuse et comment il le dit.
use rasm::{catalogue, compile, exemple, grammaire, vocabulaire};

fn juste(p: &str) -> String {
    let s = compile(p);
    assert!(s.juste(), "{p}\n{:?}", s.avis);
    s.tikz
}
fn faux(p: &str) -> rasm::Avis {
    let s = compile(p);
    assert!(!s.juste(), "accepté à tort :\n{p}\n{}", s.tikz);
    assert!(s.tikz.is_empty());
    s.avis[0].clone()
}
fn contient(p: &str, l: &[&str]) {
    let t = juste(p);
    for x in l { assert!(t.contains(x), "« {x} » manque :\n{t}"); }
}

#[test]
fn chaque_exemple_du_catalogue_compile() {
    for (n, e) in catalogue::FONCTIONS.iter().map(|f| (f.nom, f.exemple)).chain(catalogue::SCHEMAS.iter().map(|f| (f.nom, f.exemple))) {
        let s = compile(&exemple(e));
        assert!(s.juste(), "{n} : {:?}", s.avis);
        assert!(!s.tikz.is_empty(), "{n}");
    }
}

#[test]
fn les_calculs_connus_sont_faits_a_la_compilation() {
    contient("A = (0, 0)\nB = (4, 2)\nM = milieu(A, B)\nplace M", &["at (2,1)"]);
    contient("f(x) = x^3 - 2x\nm = f'(2)\nécris \"{=m}\" en (0, 0)", &["10"]);
    contient("écris \"{=intégrale(x^2, 0..3)}\" en (0, 0)", &["{$9$}"]);
    contient("écris \"{=1/3:4}\" en (0, 0)", &["0{,}3333"]);
    contient("écris \"{=sin(30°)}\" en (0, 0)", &["0{,}5"]);
    contient("écris \"{=racine(cos(x) - x, 0..1):4}\" en (0, 0)", &["0{,}7391"]);
}

#[test]
fn les_droites_remarquables_sont_exactes() {
    /* triangle 3-4-5 : hypoténuse 5, cercle inscrit de rayon 1, orthocentre au sommet droit */
    let t = "A = (0, 0)\nB = (4, 0)\nC = (0, 3)\n";
    contient(&format!("{t}trace inscrit(A, B, C)"), &["(1,1) circle (1)"]);
    contient(&format!("{t}trace circonscrit(A, B, C)"), &["(2,1.5) circle (2.5)"]);
    contient(&format!("{t}H = orthocentre(A, B, C)\nplace H"), &["at (0,0)"]);
    contient(&format!("{t}écris \"{{=distance(A, (BC))}}\" en (0, 0)"), &["2{,}4"]);
    contient(&format!("{t}écris \"{{=aire(A, B, C)}}\" en (0, 0)"), &["{$6$}"]);
}

#[test]
fn un_reglage_garde_les_calculs_vivants() {
    contient("vue 0..5, 0..5\nmobile A = (1, 1)\nB = (4, 2)\nM = milieu(A, B)\nplace M", &["%! point A = (1,1)", "\\Mx}{0.5*(\\Ax+4)}", "\\coordinate (M) at (\\Mx,\\My)"]);
    contient("vue 0..5, 0..5\ncurseur r = 1 de 0.5 à 2\ntrace cercle((2, 2), r)", &["%! curseur r = 1 [0.5:2", "circle ({\\r})"]);
}

#[test]
fn les_points_impossibles_ne_se_dessinent_pas() {
    let a = faux("trace intersection(cercle((0, 0), 1), droite((0, 3), (1, 3)))");
    assert!(a.texte.contains("ne se coupent pas"), "{}", a.texte);
    contient("vue -4..4, -4..4\ncurseur d = 1 de 0 à 4\nI, J = intersection(cercle((0, 0), 2), droite((0, d), (1, d)))\nplace I, J", &["\\pgfmathtruncatemacro{\\si", "\\ifnum\\si", "\\fi"]);
}

#[test]
fn les_etapes_deviennent_un_scenario() {
    let t = juste("titre \"t\"\nA = (0, 0)\nB = (3, 0)\nétape \"un\" :\n    place A, B en cascade\nétape \"deux\" :\n    trace [AB] pendant 2 s\nbilan \"trois\" :\n    signale [AB]");
    assert_eq!(t.lines().filter(|l| l.starts_with("% etape")).count(), 2, "{t}");
    for x in ["~cascade", "2s", "% bilan {trois}", "trace=\\an", "flash=\\an"] { assert!(t.contains(x), "{x}\n{t}"); }
}

#[test]
fn une_courbe_s_arrete_au_cadre() {
    let t = juste("repère -4..4, -4..4\ntrace courbe(1/x)");
    assert_eq!(t.matches("plot[").count(), 2, "les deux branches, sans trait entre elles :\n{t}");
    assert_eq!(juste("repère -4..4, -4..4\ntrace courbe(x^2/4 - 1)").matches("plot[").count(), 1);
}

#[test]
fn les_fautes_sont_situees_et_expliquees() {
    for (p, ligne, code, mots) in [
        ("A = (0, 0)\nplace B", 2, "R01", "B"),
        ("trace cerlce((0, 0), 1)", 1, "R01", "cerlce"),
        ("A = (0, 0)\nB = (1, 1)\nC = A + ", 3, "R02", ""),
        ("trace cercle((0, 0))", 1, "R04", "cercle"),
        ("trace cercle((0, 0), -1)", 1, "R05", "positif"),
        ("A = (0, 0)\nB = A(2)", 2, "R03", "fonction"),
        ("pour k de 0 à 100000 :\n    place (k, 0)", 1, "R06", "tours"),
        ("trace circonscrit((0, 0), (1, 1), (2, 2))", 1, "R05", "alignés"),
        ("m = racine(-1)", 1, "R05", "calcul"),
        ("étape \"un\" :\n    étape \"deux\" :\n        place (0, 0)", 2, "R02", "étape"),
    ] {
        let a = faux(p);
        assert_eq!((a.ligne as usize, a.code), (ligne, code), "{p}\n{a:?}");
        assert!(a.texte.contains(mots), "{p}\n{a:?}");
        assert!(a.fin > a.col, "{a:?}");
    }
    assert!(faux("trace cerlce((0, 0), 1)").aide.contains("cercle"));
    assert!(faux("trace cercle((0, 0), 1) en blue").aide.contains("en bleu"));
    assert!(faux("trace cercle((0, 0), 1) en mauve").aide.contains("violet"));
}

#[test]
fn les_conseils_ne_bloquent_pas() {
    let s = compile("titre \"t\"\nc = cercle((0, 0), 1)\nplace polaire(1, 60)");
    assert!(s.juste());
    let codes: Vec<_> = s.avis.iter().map(|a| a.code).collect();
    assert!(codes.contains(&"R10") && codes.contains(&"R11"), "{codes:?}");
}

#[test]
fn un_nombre_colle_multiplie_aussi_dans_un_texte() {
    let p = |e: &str| compile(&format!("titre \"t\"\nvue 0..4, 0..4\ncurseur n = 6 de 3 à 20 pas 1 \"c\"\ntrace segment((0, 0), (n/9, 2))\naffiche \"${{={e}}}$\""));
    assert!(p("2n*sin(pi/n)").avis.is_empty());
    assert_eq!(p("2n*sin(pi/n)").tikz, p("2*n*sin(pi/n)").tikz);
    assert!(!p("2 n").avis.is_empty());
}

#[test]
fn trace_ne_dessine_pas_de_points() {
    let codes = |p: &str| compile(&format!("titre \"t\"\nvue 0..4, 0..4\nA = (1, 1)\nB = (3, 2)\n{p}")).avis.iter().map(|a| a.code).collect::<Vec<_>>();
    assert_eq!(codes("trace A"), ["R02"]);
    assert_eq!(codes("trace [A, B, (0, 3)]"), ["R02"]);
    assert_eq!(codes("trace [A, B]"), [""; 0]);
    assert!(compile("titre \"t\"\nvue 0..4, 0..4\ntrace [(1, 1), (3, 2)]").tikz.contains("(1,1) -- (3,2)"));
    assert_eq!(codes("trace [AB]"), [""; 0]);
    assert_eq!(codes("place [A, B]"), [""; 0]);
}

#[test]
fn le_nom_d_une_courbe_evite_les_axes() {
    let t = compile("titre \"t\"\nrepère -4..4, -4..4\ntrace courbe(1/x) nommé \"$C$\"").tikz;
    assert!(t.contains("above right"), "{t}");
}

#[test]
fn le_cadre_et_les_textes_sont_controles() {
    let codes = |p: &str| compile(p).avis.iter().map(|a| (a.code, a.ligne)).collect::<Vec<_>>();
    assert_eq!(codes("titre \"t\"\nvue 0..4, 0..4\ntrace cercle((2, 2), 3)"), [("R13", 3)]);
    assert_eq!(codes("titre \"t\"\nvue 0..9, 0..9\ncurseur r = 1 de 1 à 7\ntrace cercle((4, 4), r)"), [("R13", 4)]);
    assert_eq!(codes("titre \"t\"\nvue 0..9, 0..4\nécris \"bonjour\" en (2, 2)\nécris \"bonsoir\" en (2.3, 2.1)"), [("R14", 4)]);
    /* l'un part avant que l'autre n'arrive */
    assert_eq!(codes("titre \"t\"\nvue 0..9, 0..4\na = texte(\"bonjour\", (2, 2))\nétape \"un\" :\n    écris a\nétape \"deux\" :\n    cache a\n    écris \"bonsoir\" en (2, 2)"), []);
}

#[test]
fn une_boucle_nomme_des_objets_qui_durent() {
    contient("pour k de 0 à 5 :\n    P[k] = polaire(2, k*60°)\ntrace polygone([P[k] pour k de 0 à 5])\nplace P[3] nommé \"$Q$\"", &["cycle", "\\coordinate (PdV) at (-2,0)", "at (PdV) {$Q$}"]);
}

#[test]
fn un_outil_rend_une_valeur_sans_toucher_au_reste() {
    contient("k = 5\noutil double(P) :\n    k = 2\n    donne (k*P.x, k*P.y)\nQ = double((1, 3))\nplace Q\nécris \"{=k}\" en (0, 0)", &["at (2,6)", "{$5$}"]);
    assert_eq!(faux("outil f(x) :\n    donne f(x)\nm = f(1)").code, "R06");
}

/// Une suite de nombres qui se répète d'un essai à l'autre.
struct Des(u64);
impl Des {
    fn n(&mut self, m: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % m as u64) as usize
    }
}

#[test]
fn aucun_texte_ne_fait_tomber_le_compilateur() {
    let base: Vec<String> = catalogue::FONCTIONS.iter().map(|f| exemple(f.exemple)).chain(catalogue::SCHEMAS.iter().map(|f| exemple(f.exemple)))
        .chain(["titre \"t\"\nvue -3..3, -3..3\nmobile A = (0, 0) sur cercle((0, 0), 2)\ncurseur n = 4 de 1 à 9 pas 1 \"n\"\nétape \"e\" :\n    trace [A (1, 1)] ; attends 1 s\nbilan \"b\" :\n    zoome sur A fois 2".to_string()]).collect();
    let bouts = ["(", ")", "[", "]", "..", "°", "\"", "$", "{=", "}", "\n", "    ", ":", ",", " en ", " vers ", "pour k de 0 à 9 :", "étape", "1e999", "-", "/0", "^", "'", "é", "\u{1F600}", "tikz :", "\\", "#", "si x :", "x", "A", "0", ";"];
    let mut d = Des(0x2545_F491_4F6C_DD1D);
    for i in 0..6000 {
        let mut s: Vec<char> = base[d.n(base.len())].chars().collect();
        for _ in 0..1 + d.n(5) {
            let p = d.n(s.len() + 1);
            match d.n(4) {
                0 if !s.is_empty() => { let q = (p + 1 + d.n(6)).min(s.len()); if p < q { s.drain(p..q); } }
                1 => { let b: Vec<char> = base[d.n(base.len())].chars().collect(); let x = d.n(b.len()); s.splice(p..p, b[x..(x + 12).min(b.len())].iter().copied()); }
                _ => { s.splice(p..p, bouts[d.n(bouts.len())].chars()); }
            }
        }
        let t: String = s.into_iter().collect();
        let r = compile(&t);
        assert!(r.juste() || r.avis.iter().any(|a| a.grave && !a.texte.is_empty()), "essai {i} : {t}");
        assert!(!r.tikz.contains("NaN") && !r.tikz.contains("inf,"), "essai {i} :\n{t}\n{}", r.tikz);
    }
}

#[test]
fn le_vocabulaire_et_la_grammaire_couvrent_tout() {
    let (v, g) = (vocabulaire(), grammaire::gbnf());
    for n in catalogue::noms() { assert!(v.contains(&format!("\"nom\":\"{n}\"")) && g.contains(&format!("\"{n}\"")), "{n}"); }
}

#[test]
fn compiler_est_instantane() {
    let mut p = String::from("titre \"t\"\nvue -5..5, -5..5\ncurseur r = 1 de 0 à 3\n");
    for i in 1..=150 { p.push_str(&format!("A{i} = (r*{i}/50, {i}/40)\nB{i} = rotation(A{i}, (0, 0), {i}°)\ntrace [A{i} B{i}]\n")); }
    let t = std::time::Instant::now();
    let s = compile(&p);
    let ms = t.elapsed().as_millis();
    assert!(s.juste(), "{:?}", s.avis.first());
    println!("{ms} ms"); assert!(ms < if cfg!(debug_assertions) { 4000 } else { 250 }, "{ms} ms pour 450 lignes");
}

#[test]
fn une_condition_ne_se_perd_pas_sur_un_objet_deja_trace() {
    let r = compile("titre \"t\"\nvue 0..4, 0..4\nbascule p = 1 \"a\"\nbascule q = 0 \"b\"\ntrace cercle((1, 1), 0.4)\nsi p + q == 2 :\n    trace cercle((1, 1), 0.4) rempli en orange\n");
    assert!(r.juste(), "{:?}", r.avis);
    let l: Vec<&str> = r.tikz.lines().filter(|l| !l.starts_with('%') && l.contains("circle")).collect();
    assert!(l.len() == 2 && l[0].starts_with("\\ifnum") && l[0].contains("fill=orange") && !l[1].contains("fill"), "{l:?}");
}
