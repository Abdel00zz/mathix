use super::{Lecture, Ligne, instructions};
use crate::{Construction, Erreur, Point};

fn coordonnees(ligne: &mut Ligne<'_>) -> Lecture<Point> {
    ligne.exige("(")?;
    let x = ligne.nombre()?;
    ligne.exige(",")?;
    let y = ligne.nombre()?;
    ligne.exige(")")?;
    Ok([x, y])
}

fn reference(ligne: &mut Ligne<'_>) -> Lecture<String> {
    ligne.exige("(")?;
    let nom = ligne.nom()?.to_owned();
    ligne.exige(")")?;
    Ok(nom)
}

fn etiquette(ligne: &mut Ligne<'_>) -> Lecture<String> {
    ligne.exige("{")?;
    let maths = ligne.prend("$");
    let texte = ligne.nom()?.to_owned();
    if texte.len() > 16 {
        return Err("Étiquette limitée à 16 caractères.".into());
    }
    if maths {
        ligne.exige("$")?;
    }
    ligne.exige("}")?;
    Ok(texte)
}

/// Le point peut être déclaré après ses usages. Résoudre les références à la fin
/// pour indiquer la vraie ligne du tracé ou du nœud en cas de faute de nom.
pub fn tikz(source: &str) -> Result<Construction, Erreur> {
    let mut point = None;
    let mut trace = None;
    let mut noeud = None;
    instructions(source, "tikz", |n, ligne| {
        if ligne.prend("%!") {
            ligne.mot("point")?;
            if point.is_some() {
                return Err("Un seul point peut être déclaré dans cette scène.".into());
            }
            let nom = ligne.nom()?.to_owned();
            ligne.exige("=")?;
            let depart = coordonnees(ligne)?;
            ligne.mot("sur")?;
            ligne.mot("segment")?;
            let segment = [coordonnees(ligne)?, coordonnees(ligne)?];
            if segment[0] == segment[1] {
                return Err("Les extrémités du segment doivent être distinctes.".into());
            }
            point = Some((nom, depart, segment));
            return Ok(());
        }

        ligne.exige("\\")?;
        match ligne.nom()? {
            "draw" => {
                if trace.is_some() {
                    return Err("Un seul tracé est admis dans cette scène.".into());
                }
                let couleur = if ligne.prend("[") {
                    let couleur = ligne.nom()?;
                    if !matches!(couleur, "blue" | "teal" | "red" | "green" | "purple" | "orange"
                        | "black" | "gray" | "violet" | "cyan" | "pink" | "brown") {
                        return Err(format!("Couleur « {couleur} » non prise en charge."));
                    }
                    ligne.exige("]")?;
                    couleur
                } else {
                    "black"
                };
                let origine = coordonnees(ligne)?;
                ligne.exige("--")?;
                trace = Some((n, reference(ligne)?, origine, couleur.to_owned()));
            }
            "node" => {
                if noeud.is_some() {
                    return Err("Un seul nœud est admis dans cette scène.".into());
                }
                ligne.exige("[")?;
                let ancre = ligne.nom()?;
                if !matches!(ancre, "above" | "below" | "left" | "right") {
                    return Err("Ancre attendue parmi above, below, left et right.".into());
                }
                ligne.exige("]")?;
                ligne.mot("at")?;
                noeud = Some((n, reference(ligne)?, ancre.to_owned(), etiquette(ligne)?));
            }
            commande => return Err(format!("Commande TikZ « \\{commande} » non prise en charge.")),
        }
        ligne.exige(";")
    })?;
    let (nom, depart, segment) = point.ok_or_else(|| Erreur::new("tikz", 1, "Directive « %! point » manquante."))?;
    let (i, cible, origine, couleur) = trace.ok_or_else(|| Erreur::new("tikz", 1, "Tracé « \\draw » manquant."))?;
    let (j, ancre_sur, ancre, etiquette) = noeud.ok_or_else(|| Erreur::new("tikz", 1, "Nœud « \\node » manquant."))?;
    for (n, reference) in [(i, cible), (j, ancre_sur)] {
        if reference != nom {
            return Err(Erreur::new("tikz", n, format!("Point « {reference} » inconnu. Point déclaré « {nom} ».")));
        }
    }
    Ok(Construction { nom, depart, segment, origine, couleur, etiquette, ancre })
}
