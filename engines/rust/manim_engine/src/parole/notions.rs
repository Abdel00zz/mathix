//! Règles qui dépendent de la place des symboles dans l'expression.
use super::expression::lire;
use super::{Parole, Resultat, Signe, deux_points, mot, simple};

pub(super) fn condition(a: &[Signe], b: &[Signe], profondeur: usize) -> Resultat<Parole> {
    let mut a = lire(a, profondeur + 1)?;
    let b = lire(b, profondeur + 1)?;
    let exp = format!(
        "On sait que {} est réalisé. Si sa probabilité est positive, on se limite aux cas où {} se produit. Parmi eux, quelle part réalise aussi {} ?",
        b.lecture, b.lecture, a.lecture
    );
    a.lecture.insert_str(0, "La probabilité de ");
    a.joint(b, " sachant ");
    Ok(a.explique("probabilité conditionnelle", exp))
}

pub(super) fn fonction(f: &str, mode: &str, args: &[Signe], profondeur: usize) -> Resultat<Parole> {
    if matches!(f, "P" | "Pr") && mode.is_empty() {
        if let Some(i) = args
            .iter()
            .position(|a| matches!(a.mot(), "|" | r"\mid" | r"\vert" | r"\middlevert"))
        {
            return condition(&args[..i], &args[i + 1..], profondeur);
        }
        let mut p = lire(args, profondeur + 1)?;
        p.lecture.insert_str(0, "La probabilité de ");
        if args.iter().any(|t| matches!(t.mot(), r"\cap" | "∩")) {
            return Ok(p.explique("intersection","On cherche la probabilité que les deux événements se réalisent ensemble. On conserve les issues communes aux deux événements."));
        }
        if args.iter().any(|t| matches!(t.mot(), r"\cup" | "∪")) {
            return Ok(p.explique("réunion","On retient les issues qui réalisent au moins un des événements. Une issue commune ne compte qu’une fois."));
        }
        return Ok(p.explique("probabilité","On mesure la chance que cet événement se réalise. Le résultat est compris entre zéro et un."));
    }
    let mut x = lire(args, profondeur + 1)?;
    let point = x.lecture.clone();
    let (texte, concept, sens) = match mode {
        "prime" => (
            format!("La dérivée de {f} en {point}"),
            "dérivée",
            "Imaginez la tangente à la courbe en ce point. Sa pente donne la dérivée. Si la tangente est horizontale, cette pente est nulle.",
        ),
        "seconde" => (
            format!("La dérivée seconde de {f} en {point}"),
            "dérivée seconde",
            "On dérive deux fois. La dérivée seconde renseigne sur la variation de la pente.",
        ),
        "inverse" => (
            format!("La fonction réciproque de {f}, appliquée à {point}"),
            "fonction réciproque",
            "On connaît le résultat, et on cherche le nombre de départ. Si la fonction double un nombre, sa réciproque le divise par deux.",
        ),
        _ if x.concepts.first() == Some(&"fonction") => (
            format!("{f} de {point}"),
            "fonction composée",
            "Commencez par la fonction à l’intérieur des parenthèses. Son résultat devient l’entrée de la fonction extérieure.",
        ),
        _ => (
            format!("{f} de {point}"),
            "fonction",
            "Pour calculer cette image, remplacez la variable de la fonction par la valeur entre parenthèses.",
        ),
    };
    x.lecture = texte;
    Ok(x.explique(concept, sens))
}

pub(super) fn geometrie(cmd: &str, args: &[Signe]) -> Resultat<Parole> {
    let points = deux_points(args).ok_or(())?;
    if mot(args, 0) == mot(args, 1) {
        if cmd == "(" {
            return Err(());
        }
        if matches!(cmd, r"\overrightarrow" | r"\vec") {
            return Ok(Parole::dit(format!("Le vecteur {points}")).explique(
                "vecteur",
                "Le départ et l’arrivée coïncident. Le déplacement est nul.",
            ));
        }
    }
    Ok(match cmd {
        "["=>Parole::dit(format!("Le segment {points}")).explique("segment","On prend les deux extrémités et tous les points situés entre elles."),
        "("=>Parole::dit(format!("La droite passant par {} et {}",mot(args,0),mot(args,1))).explique("droite","Imaginez que l’on prolonge le segment indéfiniment dans les deux sens."),
        r"\overrightarrow"|r"\vec"=>Parole::dit(format!("Le vecteur {points}")).explique("vecteur",format!("Imaginez une flèche qui part de {} et arrive en {}. Si vous échangez les deux points, la longueur reste la même, mais le sens s’inverse.",mot(args,0),mot(args,1))),
        _=>Parole::dit(format!("La longueur {points}")).explique("longueur","On mesure la distance entre les deux points. Le résultat est positif ou nul.")
    })
}

pub(super) fn ensemble(nom: &str, etoile: bool) -> Resultat<Parole> {
    let (nom, concept) = match nom {
        "R" | "ℝ" => ("réels", "nombre réel"),
        "N" | "ℕ" => ("entiers naturels", "entier naturel"),
        "Z" | "ℤ" => ("entiers relatifs", "entier relatif"),
        "Q" | "ℚ" => ("rationnels", "nombre rationnel"),
        "C" | "ℂ" => ("complexes", "nombre complexe"),
        _ => return Err(()),
    };
    let mut p = Parole::dit(format!(
        "l’ensemble des {}{nom}",
        if nom.starts_with("entiers") {
            ""
        } else {
            "nombres "
        }
    ));
    if etoile {
        p.lecture.push_str(" non nuls");
    }
    Ok(p.explique(
        concept,
        if etoile {
            "L’étoile indique ici que zéro est retiré de l’ensemble."
        } else {
            "Cette notation désigne un ensemble de nombres."
        },
    ))
}

// La variable du différentiel détermine ce qui est intégré.
pub(super) fn integrale(v: &[Signe], d: usize) -> Resultat<Parole> {
    if v.len() < 8
        || !matches!((mot(v, 1), mot(v, 3)), ("_", "^") | ("^", "_"))
        || mot(v, v.len() - 2) != "d"
    {
        return Err(());
    }
    let (i, j) = if mot(v, 1) == "_" { (2, 4) } else { (4, 2) };
    let bas = lire(v[i].contenu(), d + 1)?;
    let haut = lire(v[j].contenu(), d + 1)?;
    let corps = lire(&v[5..v.len() - 2], d + 1)?;
    let x = super::symboles::lettre(mot(v, v.len() - 1)).ok_or(())?;
    let carre =
        bas.lecture == "zéro" && haut.lecture == "un" && corps.lecture == format!("{x} au carré");
    let mut p = Parole::dit("L’intégrale");
    p.joint(bas, " de ");
    p.joint(haut, " à ");
    p.joint(corps, " de ");
    p.lecture.push_str(&format!(", par rapport à {x}"));
    Ok(p.explique("intégrale",if carre {
        "Sur cet intervalle, la courbe reste au-dessus de l’axe horizontal ou le touche. L’intégrale mesure donc l’aire sous la courbe."
    }else{
        "Lorsque les bornes sont dans l’ordre croissant, les surfaces au-dessus de l’axe comptent positivement et celles en dessous négativement."
    }))
}

pub(super) fn precision(v: &[Signe], p: Parole) -> Parole {
    if v.len() == 6
        && mot(v, 0) == "i"
        && mot(v, 1) == "^"
        && simple(v[2].contenu(), &["2"])
        && simple(&v[3..], &["=", "-", "1"])
    {
        return p.explique("nombre imaginaire","Dans le plan complexe, multiplier par i fait tourner d’un quart de tour. En partant de un, deux quarts de tour nous amènent à moins un.");
    }
    if simple(v, &["P", "=", r"\pi", "a"]) || simple(v, &["P", "=", "π", "a"]) {
        return p.explique("largeur constante","Pour une figure convexe de largeur constante a, multipliez cette largeur par pi pour obtenir le périmètre. À largeur égale, le disque et le triangle de Reuleaux ont donc le même périmètre.");
    }
    if v.len() == 6
        && mot(v, 0) == "x"
        && mot(v, 1) == "^"
        && simple(v[2].contenu(), &["2"])
        && simple(&v[3..], &["=", "-", "1"])
    {
        return p.explique("nombre réel","Un carré réel est toujours positif ou nul. Cette équation n’a donc aucune solution réelle.");
    }
    p
}

/// Le nom et les accords ont déjà été établis par le module des nombres.
pub(super) fn mesure(s: String) -> Parole {
    let explication = if s.ends_with(" degrés") || s.ends_with(" degré") {
        Some((
            "angle",
            "Un tour complet mesure trois cent soixante degrés. Divisez l’angle par trois cent soixante pour trouver la fraction de tour.",
        ))
    } else if s.ends_with("mètres carrés") || s.ends_with("mètre carré") {
        Some((
            "aire",
            "Une unité carrée correspond à l’aire d’un carré dont le côté mesure une unité de longueur.",
        ))
    } else if s.ends_with("mètres cubes") || s.ends_with("mètre cube") {
        Some((
            "volume",
            "Une unité cube correspond au volume d’un cube dont l’arête mesure une unité de longueur.",
        ))
    } else if s.ends_with("mètres") || s.ends_with("mètre") {
        Some((
            "longueur",
            "Pour comparer deux longueurs, exprimez-les d’abord dans la même unité.",
        ))
    } else {
        None
    };
    let p = Parole::dit(s);
    if let Some((nom, sens)) = explication {
        p.explique(nom, sens)
    } else {
        p
    }
}
