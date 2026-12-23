//! Studio : formulaires du contenu d'une fiche express.
//!
//! Les champs viennent des types déclarés dans `json_engine::express_types` : un paragraphe, une
//! liste, une formule, un indice ou une étape s'écrit dans sa case, sans passer par le JSON. Tout
//! repose sur les deux actions de l'éditeur (`StudioXpSet`, `StudioXpArr`) et leurs pointeurs.

use std::fmt::Write;

use json_engine::express::scan_blanks;
use json_engine::express_edit::esc_key;
use json_engine::express_types::{element, Champ, Saisie, Sorte, ELEMENTS};
use serde_json::Value;

use super::studio_express::{
    area, arr_attrs, atelier_attrs, err_slot, figure_card, input, json_field, len_str, lines_field, list_acts, select, txt, Place,
};
use crate::html::{esc, icon};

/// Une ligne de 70 caractères environ, huit au plus : la case a la taille de son texte.
fn lignes(s: &str) -> usize {
    s.lines().map(|l| l.chars().count() / 70 + 1).sum::<usize>().clamp(1, 8)
}

fn texte(nom: &str, ptr: &str, v: &str, fmt: &str, exemple: &str) -> String {
    area(nom, ptr, v, fmt, lignes(v), exemple)
}

fn bouton(attrs: &str, nom: &str) -> String {
    format!(r#"<button type="button" class="btn sm" {attrs}>{} {}</button>"#, icon("plus", 13, ""), esc(nom))
}

/// Les champs d'un type, dans l'ordre de sa déclaration.
pub(super) fn champs(sorte: &Sorte, v: &Value, ptr: &str, p: &Place) -> String {
    sorte.champs.iter().map(|c| champ(sorte, c, &v[c.cle], &format!("{ptr}/{}", c.cle), p)).collect()
}

fn champ(sorte: &Sorte, c: &Champ, v: &Value, ptr: &str, p: &Place) -> String {
    let s = v.as_str().unwrap_or("");
    match c.saisie {
        Saisie::Court => input(c.nom, ptr, s, "opt", c.cle == "but", c.exemple),
        Saisie::Texte => texte(c.nom, ptr, s, if c.cle == "indice" { "opt" } else { "str" }, c.exemple),
        Saisie::Contenu => format!(r#"<div class="st-el-zone"><p class="st-el-zone__t">{}</p>{}</div>"#, esc(c.nom), contenu(v, ptr, p)),
        Saisie::Etapes => format!(r#"<div class="st-el-zone"><p class="st-el-zone__t">{}</p>{}</div>"#, esc(c.nom), etapes(v, ptr, sorte.id == "application", p)),
        Saisie::Liste => liste(c.nom, v, ptr),
        Saisie::Formules => formules(v, ptr),
        Saisie::Bascule => select(c.nom, ptr, if v.as_bool() == Some(true) { "true" } else { "" }, "tri", &[("", "Non"), ("true", "Oui")]),
        Saisie::Json => json_field(c.nom, ptr, v, "json", 14),
    }
}

/// Une suite d'éléments, chacun avec ses champs, puis le menu « Ajouter ».
pub(super) fn contenu(v: &Value, ptr: &str, p: &Place) -> String {
    let els = v.as_array().map(Vec::as_slice).unwrap_or_default();
    let mut out = String::new();
    for (i, e) in els.iter().enumerate() {
        let ep = format!("{ptr}/{i}");
        let sorte = if e.is_string() { element("p") } else { element(e["t"].as_str().unwrap_or("p")) };
        let corps = match (e, sorte) {
            (Value::String(s), _) => texte("", &ep, s, "str", "Texte, avec $formules$ et \\blank{trous}"),
            (_, Some(s)) if s.id == "figure" => figure_card(&ep, p),
            (_, Some(s)) => champs(s, e, &ep, p),
            _ => json_field("Élément", &ep, e, "json", 14),
        };
        let _ = write!(
            out,
            r#"<div class="st-el" data-t="{}"><div class="st-el__hd"><span>{}</span>{}</div>{corps}</div>"#,
            sorte.map_or("", |s| s.id),
            esc(sorte.map_or("Élément inconnu", |s| s.nom)),
            list_acts(ptr, i, els.len(), "l’élément", true)
        );
    }
    let menu: String = ELEMENTS.iter().filter(|s| s.id != "figure").map(|s| bouton(&arr_attrs(ptr, "add", 0, &format!("el-{}", s.id)), s.nom)).collect();
    let _ = write!(
        out,
        r#"<details class="st-el-add"><summary>{} Ajouter</summary><div>{menu}{}{}</div></details>"#,
        icon("plus", 13, ""),
        bouton(&atelier_attrs(ptr, "figure-tikz"), "Figure TikZ"),
        bouton(&arr_attrs(ptr, "add", 0, "figure-media"), "Image")
    );
    out
}

/// Les étapes d'une solution. Une application répond à plusieurs questions : chaque étape dit laquelle.
fn etapes(v: &Value, ptr: &str, numero: bool, p: &Place) -> String {
    let elems = v.as_array().map(Vec::as_slice).unwrap_or_default();
    let mut out = String::new();
    for (i, e) in elems.iter().enumerate() {
        let ep = format!("{ptr}/{i}");
        let q = if numero { input("Question n°", &format!("{ep}/q"), &len_str(&e["q"]), "num", false, "0") + &err_slot(&format!("{ep}/q")) } else { String::new() };
        let _ = write!(
            out,
            r#"<div class="st-el st-el--etape"><div class="st-el__hd"><span>Étape {}</span>{}</div><div class="st-grid2">{}{q}</div>{}</div>"#,
            i + 1,
            list_acts(ptr, i, elems.len(), "l’étape", true),
            input("Ce que l’on fait", &format!("{ep}/titre"), txt(e, "titre"), "opt", false, "Développer, dériver, conclure…"),
            contenu(&e["body"], &format!("{ep}/body"), p)
        );
    }
    out + &bouton(&arr_attrs(ptr, "add", 0, if numero { "etape" } else { "etape-question" }), "Étape")
}

/// Une liste de textes : une case par ligne, avec l'indice de celles qui en ont un.
fn liste(nom: &str, v: &Value, ptr: &str) -> String {
    let elems = v.as_array().map(Vec::as_slice).unwrap_or_default();
    let mut out = format!(r#"<p class="st-el-zone__t">{}</p>"#, esc(nom));
    for (i, x) in elems.iter().enumerate() {
        let ip = format!("{ptr}/{i}");
        let corps = match x {
            Value::String(s) => texte("", &ip, s, "str", ""),
            Value::Object(o) if o.contains_key("text") => {
                texte("", &format!("{ip}/text"), txt(x, "text"), "str", "")
                    + &if o.contains_key("indice") { texte("Indice", &format!("{ip}/indice"), txt(x, "indice"), "opt", "") } else { String::new() }
            }
            _ => json_field("", &ip, x, "json", 10),
        };
        let _ = write!(out, r#"<div class="st-el-li"><div>{corps}</div>{}</div>"#, list_acts(ptr, i, elems.len(), "la ligne", true));
    }
    out + &bouton(&arr_attrs(ptr, "add", 0, "ligne"), "Ligne")
}

fn formules(v: &Value, ptr: &str) -> String {
    let elems = v.as_array().map(Vec::as_slice).unwrap_or_default();
    let sorte = element("eq");
    let mut out = String::new();
    for (i, x) in elems.iter().enumerate() {
        let ip = format!("{ptr}/{i}");
        let corps = match (x, sorte) {
            (Value::String(s), _) => texte("Formule", &ip, s, "str", ""),
            (_, Some(s)) => s.champs.iter().map(|c| match c.saisie {
                Saisie::Court => input(c.nom, &format!("{ip}/{}", c.cle), txt(x, c.cle), "opt", false, c.exemple),
                Saisie::Bascule => select(c.nom, &format!("{ip}/{}", c.cle), if x[c.cle].as_bool() == Some(true) { "true" } else { "" }, "tri", &[("", "Non"), ("true", "Oui")]),
                _ => texte(c.nom, &format!("{ip}/{}", c.cle), txt(x, c.cle), "str", c.exemple),
            }).collect(),
            _ => String::new(),
        };
        let _ = write!(out, r#"<div class="st-el-li"><div>{corps}</div>{}</div>"#, list_acts(ptr, i, elems.len(), "la formule", true));
    }
    out + &bouton(&arr_attrs(ptr, "add", 0, "formule"), "Formule")
}

/// Choix proposés aux trous nommés d'un bloc : une réponse fausse par ligne.
pub(super) fn choix_des_trous(blk: &Value, ptr: &str) -> String {
    let mut rows = String::new();
    for (t, _) in json_engine::express::block_texts(blk) {
        for b in scan_blanks(t) {
            let Some(id) = b.id else { continue };
            let nom = format!("{id} : {}", b.answer.chars().take(40).collect::<String>());
            rows.push_str(&lines_field(&nom, &format!("{ptr}/trous/{}/choix", esc_key(&id)), &blk["trous"][&id]["choix"], 2, "Une proposition par ligne"));
        }
    }
    if rows.is_empty() {
        return rows;
    }
    format!(r#"<details class="st-xp-more"><summary>Choix proposés aux trous</summary><div class="st-grid2">{rows}</div></details>"#)
}
