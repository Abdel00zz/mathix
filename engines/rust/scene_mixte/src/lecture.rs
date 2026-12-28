//! Grammaires du premier profil mixte. Une instruction par ligne, sans interpréteur
//! externe. Une instruction doit être reconnue jusqu'au dernier caractère.
use crate::Erreur;

mod manim;
mod tikz;

pub use manim::manim;
pub use tikz::tikz;

type Lecture<T> = Result<T, String>;

fn instructions(
    source: &str,
    langue: &str,
    mut lire: impl FnMut(usize, &mut Ligne<'_>) -> Lecture<()>,
) -> Result<(), Erreur> {
    if source.len() > 65_536 {
        return Err(Erreur::new(langue, 1, "La source dépasse 64 Kio."));
    }
    for (i, brut) in source.lines().enumerate() {
        let n = i + 1;
        if n > 512 {
            return Err(Erreur::new(langue, n, "La source dépasse 512 lignes."));
        }
        let brut = brut.trim_start();
        // Une directive %! est du code, un simple % ouvre un commentaire TikZ.
        let (prefixe, commentaire) = match langue {
            "tikz" if brut.starts_with("%!") => (2, '%'),
            "tikz" => (0, '%'),
            _ => (0, '#'),
        };
        let fin = brut[prefixe..].find(commentaire).map_or(brut.len(), |i| i + prefixe);
        let mut ligne = Ligne(brut[..fin].trim_end());
        if ligne.0.is_empty() {
            continue;
        }
        lire(n, &mut ligne).map_err(|message| Erreur::new(langue, n, message))?;
        if !ligne.0.is_empty() {
            return Err(Erreur::new(langue, n, "Contenu inattendu après l’instruction."));
        }
    }
    Ok(())
}

/// Curseur sur le suffixe de la ligne. Les seuls découpages par indice portent
/// sur des préfixes ASCII reconnus, même si la source contient de l'Unicode.
struct Ligne<'a>(&'a str);

impl<'a> Ligne<'a> {
    fn prend(&mut self, signe: &str) -> bool {
        if let Some(reste) = self.0.strip_prefix(signe) {
            self.0 = reste.trim_start();
            return true;
        }
        false
    }

    fn exige(&mut self, signe: &str) -> Lecture<()> {
        if !self.prend(signe) {
            return Err(format!("« {signe} » attendu."));
        }
        Ok(())
    }

    fn nom(&mut self) -> Lecture<&'a str> {
        let n = self.0.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count();
        if !(1..=64).contains(&n) || self.0.as_bytes()[0].is_ascii_digit() {
            return Err("Nom attendu (lettres latines, chiffres ou _, 64 caractères au plus).".into());
        }
        let (mot, suite) = self.0.split_at(n);
        self.0 = suite.trim_start();
        Ok(mot)
    }

    fn mot(&mut self, attendu: &str) -> Lecture<()> {
        if self.nom()? != attendu {
            return Err(format!("« {attendu} » attendu."));
        }
        Ok(())
    }

    fn nombre(&mut self) -> Lecture<f64> {
        let n = self.0.bytes().take_while(|c| matches!(c, b'0'..=b'9' | b'+' | b'-' | b'.' | b'e' | b'E')).count();
        let (texte, suite) = self.0.split_at(n);
        let valeur = texte.parse::<f64>().map_err(|_| "Nombre décimal attendu.")?;
        if !valeur.is_finite() || valeur.abs() > 1e6 {
            return Err("Nombre hors limites (valeur absolue maximale 1 000 000).".into());
        }
        self.0 = suite.trim_start();
        Ok(valeur)
    }
}

#[cfg(test)]
mod tests;
