//! La grammaire de Rasm au format GBNF : un modèle d'IA qui la suit ne peut pas écrire une ligne mal formée.

use crate::catalogue;
use crate::syntaxe::{COULEURS, VERBES};

pub fn gbnf() -> String {
    let ou = |l: Vec<String>| l.iter().map(|m| format!("\"{m}\"")).collect::<Vec<_>>().join(" | ");
    let verbes = ou(VERBES.iter().map(|v| v.0).filter(|v| !matches!(*v, "transforme" | "bouge" | "affiche")).map(|v| if v == "ecris" { "écris".into() } else { v.into() }).collect());
    let couleurs = ou(COULEURS.iter().map(|c| c.0.into()).collect());
    let fonctions = ou(catalogue::noms().map(Into::into).collect());
    format!(
        r##"# Rasm {v} — grammaire GBNF
racine    ::= (ligne "\n")+
ligne     ::= entete | reglage | definition | gestes | etape | boucle | condition | outil | lecture | ""
entete    ::= "titre " texte | "vue " plage ", " plage | "repère " plage ", " plage (" sans grille" | " sans valeurs" | " pas " nombre)*
reglage   ::= "curseur " nom " = " calcul " de " calcul " à " calcul (" pas " calcul)? (" " texte)?
            | "choix " nom " = " calcul " " texte (", " texte)* | "bascule " nom " = " ("0" | "1") " " texte
            | "mobile " nom " = " point (" sur " calcul)? (" dans " plage ", " plage)? aspect*
definition::= nom ("[" calcul "]")? (", " nom)* " = " calcul aspect* | nom "(" nom (", " nom)* ") = " calcul
etape     ::= ("étape " | "bilan ") texte " :" ("\n    " gestes)*
gestes    ::= geste (" ; " geste)* rythme?
geste     ::= verbe " " calcul (", " calcul)* aspect* | "écris " texte " en " point aspect* | "écris " texte " " cote " de " nom aspect*
            | "transforme " calcul " en " calcul | "bouge " nom " vers " calcul | nom " vers " calcul
            | "avance " nom " à " nombre | "zoome sur " calcul " fois " nombre | "dézoome" | "attends " nombre " s"
verbe     ::= {verbes}
aspect    ::= " en " couleur (" clair" | " foncé" | " pâle")? | " épais" | " très épais" | " fin" | " pointillés" | " tirets" | " rempli" (" en " couleur)? | " fléché" | " double"
            | " nommé " texte | " sans nom" | " " cote
rythme    ::= " pendant " nombre " s" | " en cascade" | " en rebond" | " à vitesse constante"
cote      ::= "au-dessus" | "en dessous" | "à gauche" | "à droite" | "en haut à droite" | "en haut à gauche" | "en bas à droite" | "en bas à gauche"
couleur   ::= {couleurs}
boucle    ::= "pour " nom " de " calcul " à " calcul (" pas " calcul)? " :" ("\n    " ligne)+
condition ::= "si " calcul " :" ("\n    " ligne)+ ("\nsinon :" ("\n    " ligne)+)?
outil     ::= "outil " nom "(" nom (", " nom)* ") :" ("\n    " ligne)* "\n    donne " calcul
lecture   ::= "affiche " texte (" si " calcul)? | "mission " texte " : " calcul | "guide " nom " : " texte
plage     ::= calcul ".." calcul
point     ::= "(" calcul ", " calcul ")" | nom
calcul    ::= terme ((" + " | " - " | "*" | "/" | "^" | " < " | " > " | " <= " | " >= " | " == " | " et " | " ou ") terme)*
terme     ::= "-"? (nombre "°"? | texte | appel | "(" calcul ")" | "(" calcul ", " calcul ")" | "[" calcul (", " calcul)* "]" | "[" calcul " pour " nom " de " calcul " à " calcul "]" | nom ("[" calcul "]")?) (".x" | ".y")?
appel     ::= (fonction | nom) "(" (argument (", " argument)*)? ")"
argument  ::= (nom "=")? (calcul | plage)
fonction  ::= {fonctions}
nom       ::= [A-Za-zÀ-ÿ] [A-Za-zÀ-ÿ0-9_']*
nombre    ::= [0-9]+ ("." [0-9]+)?
texte     ::= "\"" [^"\n]* "\""
"##,
        v = crate::VERSION
    )
}
