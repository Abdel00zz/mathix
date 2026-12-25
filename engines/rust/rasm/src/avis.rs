//! Ce que le compilateur dit à l'auteur : où, quoi, et comment corriger.

/// Une erreur (`grave`) ou un conseil. Colonnes et lignes partent de 1 ; `fin` est exclue.
#[derive(Debug, Clone, PartialEq)]
pub struct Avis {
    /// Numéro stable, pour les outils et les modèles d'IA : `R01`, `R02`…
    pub code: &'static str,
    pub grave: bool,
    pub ligne: u32,
    pub col: u32,
    pub fin: u32,
    pub texte: String,
    /// Une correction possible, ou une chaîne vide.
    pub aide: String,
}

/// Un endroit du programme.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lieu {
    pub ligne: u32,
    pub col: u32,
    pub fin: u32,
}

pub const NOM_INCONNU: &str = "R01";
pub const ECRITURE: &str = "R02";
pub const NATURE: &str = "R03";
pub const ARGUMENTS: &str = "R04";
pub const VALEUR: &str = "R05";
pub const LIMITE: &str = "R06";
pub const JAMAIS_MONTRE: &str = "R10";
pub const DEGRES: &str = "R11";
pub const DIDACTIQUE: &str = "R12";
pub const HORS_CADRE: &str = "R13";
pub const CHEVAUCHE: &str = "R14";

/// Sans accents ni majuscules : « Étape » et « etape » sont le même mot.
pub fn cle(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Nombre de fautes de frappe entre deux mots (lettre ajoutée, ôtée, changée ou échangée).
fn ecart(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, l) in d.iter_mut().enumerate() {
        l[0] = i;
    }
    for (j, x) in d[0].iter_mut().enumerate() {
        *x = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let c = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + c);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

/// Le mot connu le plus proche, s'il l'est assez pour être celui que l'auteur voulait écrire.
pub fn proche<'a>(mot: &str, connus: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let m = cle(mot);
    let n = m.chars().count();
    if n < 2 {
        return None;
    }
    let seuil = if n <= 4 { 1 } else { 2 };
    connus.map(|c| (ecart(&m, &cle(c)), c)).filter(|(e, _)| *e <= seuil).min_by_key(|(e, _)| *e).map(|(_, c)| c)
}

/// « Vouliez-vous écrire … ? », ou rien.
pub fn suggestion<'a>(mot: &str, connus: impl Iterator<Item = &'a str>) -> String {
    proche(mot, connus).map(|c| format!("Vouliez-vous écrire « {c} » ?")).unwrap_or_default()
}
