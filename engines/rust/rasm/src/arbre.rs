//! Le programme lu : expressions, instructions, gestes.

use crate::avis::Lieu;

/// Une expression et sa place dans le texte.
#[derive(Debug, Clone, PartialEq)]
pub struct Exp {
    pub e: E,
    pub lieu: Lieu,
}

#[derive(Debug, Clone, PartialEq)]
pub enum E {
    Nb(f64),
    Nom(String),
    Txt(String),
    Moins(Box<Exp>),
    /// `+ - * / ^`, puis `< > <= >= == !=`, `et`, `ou`.
    Bin(&'static str, Box<Exp>, Box<Exp>),
    /// Un angle en degrés : `60°`.
    Degre(Box<Exp>),
    Appel(String, Vec<Exp>, Vec<(String, Exp)>),
    /// `P[k]`
    Indice(String, Box<Exp>),
    /// `A.x`
    Champ(Box<Exp>, String),
    /// `(x, y)`
    Couple(Box<Exp>, Box<Exp>),
    Liste(Vec<Exp>),
    /// `[expression pour k de a à b]`
    Chaque(Box<Exp>, Box<Tour>),
    /// `a..b`
    Plage(Box<Exp>, Box<Exp>),
    /// `(AB)`
    Droite(String),
    /// `[AB)`
    Demi(String),
}

/// `pour k de a à b pas p`
#[derive(Debug, Clone, PartialEq)]
pub struct Tour {
    pub v: String,
    pub de: Exp,
    pub a: Exp,
    pub pas: Option<Exp>,
}

/// L'aspect d'un objet. Ce qui n'est pas dit garde sa valeur.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Aspect {
    pub couleur: Option<String>,
    pub trait_: Option<&'static str>,
    pub tirets: Option<&'static str>,
    pub rempli: Option<Option<String>>,
    pub fleche: Option<&'static str>,
    pub nom: Option<(String, Lieu)>,
    pub sans_nom: bool,
    pub position: Option<&'static str>,
}

/// Le temps d'un geste.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rythme {
    pub duree: Option<f64>,
    pub allure: Option<&'static str>,
    pub cascade: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Geste {
    /// `trace montre place ecris pousse cache souligne entoure signale colore`
    Sur(&'static str, Vec<Exp>, Aspect),
    Transforme(Exp, Exp),
    Bouge(Exp, Exp),
    Vers(String, Lieu, Exp),
    Zoome(Option<(Exp, Exp)>),
    Avance(Exp, Exp),
    Attends(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cible {
    pub nom: String,
    pub indice: Option<Exp>,
    pub lieu: Lieu,
}

#[derive(Debug, Clone, PartialEq)]
pub enum I {
    Titre(String),
    Vue(Exp, Exp),
    Repere { x: Exp, y: Exp, grille: bool, valeurs: bool, pas: Option<Exp>, noms: Vec<String> },
    Curseur { nom: Cible, v: Exp, de: Exp, a: Exp, pas: Option<Exp>, texte: Option<String> },
    Choix { nom: Cible, v: Exp, noms: Vec<String> },
    Bascule { nom: Cible, v: Exp, texte: String },
    Mobile { nom: Cible, v: Exp, sur: Option<Exp>, dans: Option<(Exp, Exp)>, pas: Option<Exp>, aspect: Aspect },
    /// `montre` : « trace d = … » définit et trace d'un coup.
    Def { cibles: Vec<Cible>, v: Exp, aspect: Aspect, montre: Option<(&'static str, Rythme)> },
    Fonction { nom: String, params: Vec<String>, corps: Exp },
    /// Des gestes simultanés, et leur rythme.
    Gestes(Vec<Geste>, Rythme),
    Style(Vec<Exp>, Aspect),
    Etape { texte: String, bilan: bool, corps: Vec<Instr> },
    Affiche(String, Option<Exp>),
    Mission(String, Exp),
    Guide(Vec<String>, String),
    Pour(Tour, Vec<Instr>),
    Si(Exp, Vec<Instr>, Vec<Instr>),
    Outil { nom: String, params: Vec<String>, corps: Vec<Instr> },
    Donne(Exp),
    Tikz(Vec<(u32, String)>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Instr {
    pub i: I,
    pub lieu: Lieu,
}
