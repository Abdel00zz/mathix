use super::{Lecture, Ligne, instructions};
use crate::{Action, Erreur, Mouvement, Point};

fn vecteur(ligne: &mut Ligne<'_>) -> Lecture<Point> {
    ligne.exige("[")?;
    let x = ligne.nombre()?;
    ligne.exige(",")?;
    let y = ligne.nombre()?;
    ligne.exige(",")?;
    if ligne.nombre()? != 0.0 {
        return Err("La coordonnée z doit être nulle dans cette scène plane.".into());
    }
    ligne.prend(",");
    ligne.exige("]")?;
    Ok([x, y])
}

fn millisecondes(ligne: &mut Ligne<'_>) -> Lecture<f64> {
    let secondes = ligne.nombre()?;
    if !(0.001..=3600.0).contains(&secondes) {
        return Err("Durée attendue entre 0,001 et 3 600 secondes.".into());
    }
    Ok(secondes * 1000.0)
}

fn joue(ligne: &mut Ligne<'_>, nom: &str) -> Lecture<Action> {
    ligne.mot(nom)?;
    ligne.exige(".")?;
    ligne.mot("animate")?;
    ligne.exige(".")?;
    ligne.mot("move_to")?;
    ligne.exige("(")?;
    let cible = vecteur(ligne)?;
    ligne.exige(")")?;
    let mut duree = None;
    let mut lineaire = false;
    while ligne.prend(",") && !ligne.0.starts_with(')') {
        let cle = ligne.nom()?;
        ligne.exige("=")?;
        match cle {
            "run_time" if duree.is_none() => duree = Some(millisecondes(ligne)?),
            "rate_func" if !lineaire => {
                ligne.mot("linear")?;
                lineaire = true;
            }
            "run_time" | "rate_func" => return Err(format!("Paramètre « {cle} » répété.")),
            _ => return Err(format!("Paramètre de self.play inconnu « {cle} ».")),
        }
    }
    ligne.exige(")")?;
    if !lineaire {
        // Le mouvement par défaut de Manim n'est pas linéaire. Éviter de le
        // remplacer silencieusement par l'unique courbe disponible en 3.8.
        return Err("Précisez « rate_func=linear » pour cette scène.".into());
    }
    Ok(Action::Vers { cible, duree: duree.unwrap_or(1000.0) })
}

fn action(ligne: &mut Ligne<'_>, nom: &str) -> Lecture<Action> {
    ligne.mot("self")?;
    ligne.exige(".")?;
    let appel = ligne.nom()?;
    ligne.exige("(")?;
    match appel {
        "play" => joue(ligne, nom),
        "wait" => {
            if ligne.prend(")") {
                return Ok(Action::Attendre(1000.0));
            }
            let duree = millisecondes(ligne)?;
            ligne.exige(")")?;
            Ok(Action::Attendre(duree))
        }
        "add" => Err("Ce point a déjà été ajouté à la scène.".into()),
        _ => Err(format!("Appel « self.{appel} » non pris en charge.")),
    }
}

fn declaration(ligne: &mut Ligne<'_>) -> Lecture<Mouvement> {
    let nom = ligne.nom()?;
    if matches!(nom, "self" | "Dot" | "linear" | "False" | "None" | "True" | "and" | "as"
        | "assert" | "async" | "await" | "break" | "class" | "continue" | "def" | "del"
        | "elif" | "else" | "except" | "finally" | "for" | "from" | "global" | "if"
        | "import" | "in" | "is" | "lambda" | "nonlocal" | "not" | "or" | "pass" | "raise"
        | "return" | "try" | "while" | "with" | "yield") {
        return Err("Déclarez un point avec un nom libre, par exemple p = Dot([1, 1, 0]).".into());
    }
    ligne.exige("=")?;
    ligne.mot("Dot")?;
    ligne.exige("(")?;
    let depart = vecteur(ligne)?;
    ligne.exige(")")?;
    Ok(Mouvement { nom: nom.into(), depart, actions: Vec::new() })
}

/// Un fragment de construct. Les appels sont vérifiés dans l'ordre, sans évaluer
/// les noms, accéder aux attributs Python ni exécuter d'expressions.
pub fn manim(source: &str) -> Result<Mouvement, Erreur> {
    let mut mouvement = None;
    let mut ajoute = false;
    let mut total = 0.0;
    let mut joue = false;
    instructions(source, "manim", |_, ligne| {
        let Some(ref mut m) = mouvement else {
            mouvement = Some(declaration(ligne)?);
            return Ok(());
        };
        if !ajoute {
            ligne.mot("self")?;
            ligne.exige(".")?;
            ligne.mot("add")?;
            ligne.exige("(")?;
            ligne.mot(&m.nom)?;
            ligne.exige(")")?;
            ajoute = true;
            return Ok(());
        }
        let a = action(ligne, &m.nom)?;
        total += match a {
            Action::Vers { duree, .. } => {
                joue = true;
                duree
            }
            Action::Attendre(duree) => duree,
        };
        if total > 3_600_000.0 || m.actions.len() == 256 {
            return Err("Maximum de 256 actions et de 3 600 secondes par scène.".into());
        }
        m.actions.push(a);
        Ok(())
    })?;
    let m = mouvement.ok_or_else(|| Erreur::new("manim", 1, "Déclaration Dot manquante."))?;
    let fin = source.lines().count();
    if !ajoute {
        return Err(Erreur::new("manim", fin, "Ajoutez le point avec self.add."));
    }
    if !joue {
        return Err(Erreur::new("manim", fin, "Déplacement self.play manquant."));
    }
    Ok(m)
}
