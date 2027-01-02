//! Priorités, quantificateurs, puissances, produits et arguments.
use super::symboles::{lettre, relation};
use super::{Parole, Resultat, Signe, deux_points, mot, nombres, notions, simple};

pub(super) fn lire(v: &[Signe], d: usize) -> Resultat<Parole> {
    if d > 32 || v.is_empty() {
        return Err(());
    }
    if deux_points(v).is_some() {
        return notions::geometrie("longueur", v);
    }
    let debut = mot(v, 0);
    if matches!(debut, r"\forall" | "∀" | r"\exists" | "∃") {
        let universel = matches!(debut, r"\forall" | "∀");
        let mut p = lire(&v[1..], d + 1)?;
        let s = if universel {
            "Pour tout "
        } else {
            "Il existe "
        };
        p.lecture = s.to_string()
            + &p.lecture
                .replace(" est strictement supérieur à ", " strictement supérieur à ")
                .replace(" appartient à ", " appartenant à ");
        return Ok(p.explique(if universel {"pour tout"} else {"il existe"},if universel {"Il faut que la propriété soit vraie pour chaque valeur autorisée. Un seul contre-exemple suffit à la réfuter."}else{"Pour établir cette affirmation, il suffit de trouver une valeur qui convient."}));
    }
    // On conserve les relations en chaîne, sans supposer qu'une égalité est vraie.
    if v.iter().any(|t| relation(t.mot()).is_some()) {
        let mut p = Parole::dit("");
        let mut pos = 0;
        for (i, t) in v.iter().enumerate() {
            if let Some(r) = relation(t.mot()) {
                if pos < i {
                    p.joint(lire(&v[pos..i], d + 1)?, " ");
                } else if i != 0 {
                    return Err(());
                }
                p.joint(Parole::dit(r), " ");
                pos = i + 1;
            }
        }
        p.joint(lire(&v[pos..], d + 1)?, " ");
        if v.iter()
            .any(|a| matches!(a.mot(), r"\approx" | "≈" | r"\simeq"))
        {
            return Ok(p.explique("valeur approchée","Le signe indique une approximation. Pour la suite du calcul, gardez si possible la valeur exacte avant d’arrondir."));
        }
        if p.explication.is_empty() && v.iter().any(|a| a.mot() == "=") {
            p = p.explique(
                "égalité",
                "Le signe égal indique que les deux membres doivent avoir la même valeur.",
            );
        }
        return Ok(notions::precision(v, p));
    }
    if matches!(debut, r"\int" | "∫") {
        return notions::integrale(v, d);
    }
    if debut == r"\lim" && mot(v, 1) == "_" {
        let sub = v.get(2).ok_or(())?.contenu();
        if !sub
            .iter()
            .any(|t| matches!(t.mot(), r"\to" | r"\rightarrow" | "→"))
        {
            return Err(());
        }
        let mut p = Parole::dit("La limite");
        p.joint(lire(&v[3..], d + 1)?, " de ");
        p.joint(lire(sub, d + 1)?, ", lorsque ");
        return Ok(p.explique("limite","On observe le comportement des valeurs de la fonction quand la variable se rapproche de la valeur indiquée ou s’éloigne vers l’infini."));
    }
    if v.len() >= 3
        && v.iter()
            .all(|t| t.mot().len() == 1 && t.mot().as_bytes()[0].is_ascii_uppercase())
    {
        return Ok(Parole::dit(
            v.iter().map(Signe::mot).collect::<Vec<_>>().join(" "),
        ));
    }
    let mut p = Parole::dit("");
    let mut i = 0;
    if matches!(debut, "-" | "+") {
        p.lecture = if debut == "-" { "moins" } else { "plus" }.into();
        i += 1;
    }
    let mut lien = " ";
    let mut calcul = "";
    loop {
        let n = i;
        let terme = facteur(v, &mut i, d)?;
        if i <= n {
            return Err(());
        }
        p.joint(terme, lien);
        if i == v.len() {
            break;
        }
        let op = mot(v, i);
        lien = match op {
            "+" => " plus ",
            "-" => " moins ",
            r"\times" | r"\cdot" | "×" | "·" | "*" => " fois ",
            "/" | r"\div" | "÷" => " divisé par ",
            r"\cap" | "∩" => " intersection ",
            r"\cup" | "∪" => " union ",
            r"\pm" | "±" => " plus ou moins ",
            "," | ";" => ", ",
            _ => {
                lien = if mot(v, i - 1)
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_uppercase)
                    && op.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
                {
                    " "
                } else {
                    " fois "
                };
                if calcul.is_empty() {
                    calcul = "produit";
                }
                continue;
            }
        };
        calcul = match lien {
            " plus " => "somme",
            " moins " => "différence",
            " divisé par " => "quotient",
            " fois " => "produit",
            _ => "",
        };
        i += 1;
    }
    if p.explication.is_empty() && !calcul.is_empty() {
        p=p.explique(calcul, match calcul{
            "somme"=>"On additionne les termes. Effectuez d’abord les produits éventuels.",
            "différence"=>"L’ordre compte dans une soustraction. On retire le second terme du premier.",
            "quotient"=>"On divise le premier nombre par le second. Le diviseur doit être non nul.",
            _=>"Deux facteurs écrits côte à côte se multiplient. Calculez d’abord les puissances éventuelles."
        });
    }
    Ok(p)
}

fn argument<'a>(v: &'a [Signe], i: &mut usize) -> Resultat<&'a [Signe]> {
    let el = v.get(*i).ok_or(())?;
    *i += 1;
    Ok(el.contenu())
}
fn expose(v: &[Signe], i: usize) -> Option<&[Signe]> {
    if mot(v, i) == "^" {
        v.get(i + 1).map(Signe::contenu)
    } else {
        None
    }
}

// Les unités explicites LaTeX évitent de confondre par exemple 2m avec 2 fois la variable m.
fn avec_unite(v: &[Signe], i: &mut usize, n: &str) -> Option<String> {
    let mut k = *i;
    let symbole = match mot(v, k) {
        "^" if simple(expose(v, k)?, &[r"\circ"]) => {
            k += 2;
            "°".into()
        }
        "°" | "%" | r"\%" => {
            k += 1;
            mot(v, k - 1).to_owned()
        }
        r"\mathrm" | r"\text" | r"\textrm" => {
            k += 1;
            let groupe = argument(v, &mut k).ok()?;
            if groupe.iter().any(|a| a.mot().is_empty()) {
                return None;
            }
            groupe.iter().map(Signe::mot).collect::<String>()
        }
        _ => return None,
    };
    let puissance = if let Some([x]) = expose(v, k) {
        k += 2;
        x.mot().parse::<u8>().ok()?
    } else {
        1
    };
    let s = nombres::mesure(&symbole, n, puissance)?;
    *i = k;
    Some(s)
}

/// Une lettre suivie de (x) ou de (t) nomme une fonction, dans toute la formule : A(x+h)-A(x), u(x)v(x).
fn est_fonction(v: &[Signe], nom: &str) -> bool {
    v.windows(2).any(|w| {
        w[0].mot() == nom
            && w[1]
                .groupe('(')
                .is_some_and(|g| simple(g, &["x"]) || simple(g, &["t"]))
    })
}

fn facteur(v: &[Signe], i: &mut usize, d: usize) -> Resultat<Parole> {
    let t = v.get(*i).ok_or(())?;
    let m = t.mot();
    *i += 1;
    let mut p = if let Some(g) = t.groupe('(').or_else(|| t.groupe('[')) {
        if t.groupe('(').is_some()
            && mot(g, 0) == "O"
            && matches!(mot(g, 1), "x" | "y" | "z")
            && g.len() == 2
        {
            Parole::dit(format!("l’axe O {}", mot(g, 1)))
        } else if deux_points(g).is_some() {
            notions::geometrie(if t.groupe('[').is_some() { "[" } else { "(" }, g)?
        } else if t.groupe('[').is_some() {
            return Err(());
        } else {
            let mut a = lire(g, d + 1)?;
            if expose(v, *i).is_some() {
                a.lecture.push_str(", le tout");
            } else if g.len() > 1 && (v.len() > 1) {
                a.lecture = format!("entre parenthèses, {}, fin de parenthèse", a.lecture);
            }
            a
        }
    } else if let Some(g) = t.groupe('{') {
        lire(g, d + 1)?
    } else if let Some(n) = nombres::dire(m) {
        if let Some(s) = avec_unite(v, i, m) {
            notions::mesure(s)
        } else {
            Parole::dit(n)
        }
    } else {
        match m {
            r"\frac" | r"\dfrac" | r"\tfrac" => {
                let a = argument(v, i)?;
                let b = argument(v, i)?;
                let mut haut = lire(a, d + 1)?;
                let bas = lire(b, d + 1)?;
                let long = a.len() > 1 || b.len() > 1;
                if long {
                    haut.lecture.insert_str(0, "la fraction de ");
                }
                haut.joint(bas, if long { ", sur " } else { " sur " });
                if long && *i < v.len() {
                    haut.lecture.push_str(", fin de fraction");
                }
                haut.explique("fraction","Le numérateur est au-dessus de la barre. On le divise par le dénominateur, qui doit être non nul.")
            }
            r"\sqrt" | "√" => {
                let mut x = lire(argument(v, i)?, d + 1)?;
                x.lecture.insert_str(0, "la racine carrée de ");
                x.explique("racine carrée","Dans les réels, on cherche le nombre positif ou nul dont le carré donne la quantité sous la racine.")
            }
            r"\vec" | r"\overrightarrow" => {
                let a = argument(v, i)?;
                if let [x] = a {
                    Parole::dit(format!("le vecteur {}", lettre(x.mot()).ok_or(())?))
                        .explique("vecteur", "Un vecteur représente un déplacement.")
                } else {
                    notions::geometrie(m, a)?
                }
            }
            r"\mathbb" | "ℝ" | "ℚ" | "ℕ" | "ℤ" | "ℂ" => {
                let nom = if m == r"\mathbb" {
                    let [s] = argument(v, i)? else {
                        return Err(());
                    };
                    s.mot()
                } else {
                    m
                };
                let etoile =
                    expose(v, *i).is_some_and(|v| simple(v, &["*"]) || simple(v, &[r"\ast"]));
                if etoile {
                    *i += 2;
                }
                notions::ensemble(nom, etoile)?
            }
            r"\operatorname" | r"\Re" | r"\Im" => {
                let g = if m == r"\operatorname" {
                    argument(v, i)?
                } else {
                    &[]
                };
                let partie = if m == r"\Re" || simple(g, &["R", "e"]) {
                    "réelle"
                } else if m == r"\Im" || simple(g, &["I", "m"]) {
                    "imaginaire"
                } else {
                    return Err(());
                };
                let val = v.get(*i).and_then(|x| x.groupe('(')).ok_or(())?;
                *i += 1;
                let mut p = lire(val, d + 1)?;
                p.lecture.insert_str(0, &format!("la partie {partie} de "));
                p.explique("nombre complexe","Dans l’écriture x plus i fois y, la partie réelle est x et la partie imaginaire est y.")
            }
            r"\sin" | r"\cos" | r"\tan" | r"\ln" | r"\exp" | r"\log" => {
                let (nom, sens) = match m {
                    r"\sin" => (
                        "sinus",
                        "Dans le cercle trigonométrique, le sinus donne l’ordonnée du point.",
                    ),
                    r"\cos" => (
                        "cosinus",
                        "Dans le cercle trigonométrique, le cosinus donne l’abscisse du point.",
                    ),
                    r"\tan" => (
                        "tangente",
                        "On divise le sinus par le cosinus, à condition que le cosinus soit non nul.",
                    ),
                    r"\ln" => (
                        "logarithme népérien",
                        "Le logarithme népérien d’un nombre positif est l’exposant à donner à e pour obtenir ce nombre.",
                    ),
                    r"\exp" => (
                        "exponentielle",
                        "Une exponentielle de base e est toujours strictement positive sur les réels.",
                    ),
                    _ => (
                        "logarithme",
                        "La base d’un logarithme doit être précisée par le contexte.",
                    ),
                };
                let a = if let Some(g) = v.get(*i).and_then(|s| s.groupe('(')) {
                    *i += 1;
                    g
                } else {
                    argument(v, i)?
                };
                let mut p = lire(a, d + 1)?;
                p.lecture.insert_str(0, &format!("{nom} de "));
                p.explique(
                    if nom == "tangente" {
                        "tangente trigonométrique"
                    } else {
                        nom
                    },
                    sens,
                )
            }
            _ => {
                let nom = lettre(m).ok_or(())?;
                if m == "P"
                    && mot(v, *i) == "_"
                    && let Some(g) = v.get(*i + 2).and_then(|a| a.groupe('('))
                {
                    let condition = v[*i + 1].contenu();
                    *i += 3;
                    return notions::condition(g, condition, d);
                }
                let mut mode = "";
                let mut apres = *i;
                if matches!(mot(v, apres), "'" | r"\prime") {
                    mode = "prime";
                    apres += 1;
                    if matches!(mot(v, apres), "'" | r"\prime") {
                        mode = "seconde";
                        apres += 1;
                    }
                } else if let Some(puissance) = expose(v, apres) {
                    if simple(puissance, &["-", "1"]) {
                        mode = "inverse";
                        apres += 2;
                    }
                    if simple(puissance, &[r"\prime"]) {
                        mode = "prime";
                        apres += 2;
                    }
                }
                if let Some(g) = v.get(apres).and_then(|s| s.groupe('('))
                    && (matches!(m, "f" | "g" | "h" | "F" | "G" | "P")
                        || est_fonction(v, m)
                        || mode == "prime"
                        || mode == "seconde")
                {
                    *i = apres + 1;
                    notions::fonction(nom, mode, g, d)?
                } else {
                    Parole::dit(nom)
                }
            }
        }
    };
    while matches!(mot(v, *i), "^" | "_") {
        let indice = mot(v, *i) == "_";
        *i += 1;
        let a = argument(v, i)?;
        if indice {
            p.joint(lire(a, d + 1)?, " indice ");
            continue;
        }
        if simple(a, &["-", "1"]) {
            p.lecture = format!("l’inverse de {}", p.lecture);
            p=p.explique("inverse","On divise un par cette valeur, qui doit être non nulle. Le produit du nombre et de son inverse vaut un.");
            continue;
        }
        if simple(a, &["2"]) {
            p.lecture.push_str(" au carré");
        } else if simple(a, &["3"]) {
            p.lecture.push_str(" au cube");
        } else {
            p.joint(lire(a, d + 1)?, " puissance ");
        }
        let sens = if simple(a, &["2"]) {
            "Élever au carré, c’est multiplier la base par elle-même."
        } else {
            "L’exposant porte sur la base qui le précède. Pour un entier strictement positif, il indique combien de fois cette base apparaît comme facteur."
        };
        p = p.explique("puissance", sens);
    }
    Ok(p)
}
