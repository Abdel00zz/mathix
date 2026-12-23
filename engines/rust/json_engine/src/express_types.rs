//! Types de contenu d'une fiche express, déclarés une seule fois.
//!
//! Chaque type dit son nom et ses champs. Le Studio en tire les formulaires, le contrôle
//! ([`crate::express::lint`]) les types connus, et l'éditeur ([`crate::express_edit`]) les
//! modèles de départ. Ajouter un type au Studio, c'est ajouter une ligne ici.

/// Comment un champ se saisit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saisie {
    /// Une ligne de texte.
    Court,
    /// Un paragraphe.
    Texte,
    /// Une suite d'éléments ([`ELEMENTS`]).
    Contenu,
    /// Les étapes d'une correction.
    Etapes,
    /// Une liste de textes, avec un indice facultatif pour chacun.
    Liste,
    /// Une liste de formules nommées, à encadrer ou non.
    Formules,
    /// Oui ou non ; absent = non.
    Bascule,
    /// Une valeur JSON (tableaux, calculs alignés).
    Json,
}

/// Un champ : clé JSON, nom montré dans le Studio, saisie, exemple.
#[derive(Clone, Copy, Debug)]
pub struct Champ {
    pub cle: &'static str,
    pub nom: &'static str,
    pub saisie: Saisie,
    pub exemple: &'static str,
}

/// Un type de contenu : `id` est la valeur de `type` (bloc) ou de `t` (élément).
#[derive(Clone, Copy, Debug)]
pub struct Sorte {
    pub id: &'static str,
    pub nom: &'static str,
    pub champs: &'static [Champ],
}

const fn champ(cle: &'static str, nom: &'static str, saisie: Saisie, exemple: &'static str) -> Champ {
    Champ { cle, nom, saisie, exemple }
}

/// Blocs d'une section.
pub const BLOCS: &[Sorte] = &[
    Sorte { id: "idee", nom: "Idée (cours, données)", champs: &[champ("body", "Contenu", Saisie::Contenu, "")] },
    Sorte { id: "cadre", nom: "Cadre (méthode, à retenir)", champs: &[champ("body", "Contenu", Saisie::Contenu, "")] },
    Sorte {
        id: "question",
        nom: "Question",
        champs: &[
            champ("enonce", "Énoncé", Saisie::Contenu, ""),
            champ("indice", "Indice", Saisie::Texte, "Une piste, jamais la réponse"),
            champ("etapes", "Solution", Saisie::Etapes, ""),
        ],
    },
    Sorte {
        id: "application",
        nom: "Application corrigée",
        champs: &[
            champ("enonce", "Énoncé", Saisie::Contenu, ""),
            champ("but", "But en arabe", Saisie::Court, "احسب …"),
            champ("etapes", "Solution", Saisie::Etapes, ""),
        ],
    },
];

/// Éléments d'un contenu. Un texte seul est un paragraphe.
pub const ELEMENTS: &[Sorte] = &[
    Sorte { id: "p", nom: "Paragraphe", champs: &[champ("text", "Texte", Saisie::Texte, "")] },
    Sorte { id: "ul", nom: "Liste à puces", champs: &[champ("items", "Lignes", Saisie::Liste, "")] },
    Sorte { id: "ol", nom: "Liste numérotée", champs: &[champ("items", "Lignes", Saisie::Liste, "")] },
    Sorte {
        id: "eq",
        nom: "Formule",
        champs: &[
            champ("label", "Nom (facultatif)", Saisie::Court, "Énergie"),
            champ("text", "Formule", Saisie::Texte, "$a^2+b^2=c^2$"),
            champ("encadre", "Encadrée", Saisie::Bascule, ""),
        ],
    },
    Sorte { id: "lignes", nom: "Suite de formules", champs: &[champ("items", "Formules", Saisie::Formules, "")] },
    Sorte { id: "calc", nom: "Calcul aligné", champs: &[champ("rows", "Lignes [liaison, gauche, signe, droite, raison]", Saisie::Json, "")] },
    Sorte { id: "resultat", nom: "Résultat", champs: &[champ("parts", "Résultats", Saisie::Liste, "")] },
    Sorte {
        id: "reflexe",
        nom: "Réflexe",
        champs: &[champ("title", "Mot du badge", Saisie::Court, "À retenir"), champ("text", "Texte", Saisie::Texte, "")],
    },
    Sorte { id: "table", nom: "Tableau", champs: &[champ("head", "En-têtes", Saisie::Json, ""), champ("rows", "Lignes", Saisie::Json, "")] },
    Sorte { id: "tkz", nom: "Tableau de variations", champs: &[champ("src", "Code tkz-tab", Saisie::Texte, "")] },
    Sorte { id: "lot", nom: "Rangée de cartes", champs: &[champ("items", "Cartes (text, label)", Saisie::Json, "")] },
    Sorte { id: "triangle", nom: "Triangle de nombres", champs: &[champ("rows", "Rangées", Saisie::Json, "")] },
    Sorte { id: "figure", nom: "Figure", champs: &[] },
];

/// Difficultés d'un problème : valeur, nom.
pub const DIFFICULTES: &[(&str, &str)] = &[("facile", "★ Facile"), ("moyen", "★★ Moyen"), ("difficile", "★★★ Difficile")];

/// Le type de bloc `id`.
pub fn bloc(id: &str) -> Option<&'static Sorte> {
    BLOCS.iter().find(|s| s.id == id)
}

/// Le type d'élément `id`.
pub fn element(id: &str) -> Option<&'static Sorte> {
    ELEMENTS.iter().find(|s| s.id == id)
}

/// Un bloc qui se travaille : un énoncé, puis une solution à ouvrir.
pub fn a_solution(id: &str) -> bool {
    matches!(id, "application" | "question")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::express_edit::template;
    use serde_json::{json, Value};

    #[test]
    fn chaque_type_a_un_modele_qui_porte_ses_champs() {
        for s in BLOCS {
            let t = template(s.id, &json!({})).unwrap_or_else(|| panic!("modèle du bloc {}", s.id));
            assert_eq!(t["type"], s.id);
            assert!(t.get(s.champs[0].cle).is_some(), "{} : {}", s.id, s.champs[0].cle);
        }
        for s in ELEMENTS.iter().filter(|s| s.id != "figure") {
            let t = template(&format!("el-{}", s.id), &json!({})).unwrap_or_else(|| panic!("modèle de l’élément {}", s.id));
            assert!(t == Value::String(String::new()) || t["t"] == s.id, "{}", s.id);
        }
    }
}
