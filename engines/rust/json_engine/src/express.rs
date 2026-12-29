//! `json_engine::express` — structure des fiches « Révision express » (`"format": "express"`).
//!
//! Partagé par le rendu (`mathix_frontend::views::express`), le calcul de progression
//! (`pedagogy`) et le Studio : lecture des trous `\blank[id]{…}`, identifiants stables,
//! contrôle de cohérence d'une fiche. Spécification : `doc/guides/FORMAT_EXPRESS.md`.

use crate::express_types;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

/// Vrai si le document suit le format express.
pub fn is_express(doc: &Value) -> bool {
    doc.get("format").and_then(Value::as_str) == Some("express")
}

/// Un trou repéré dans un texte balisé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlankRef {
    /// Octet de début de `\blank`.
    pub start: usize,
    /// Octet qui suit l'accolade fermante.
    pub end: usize,
    /// Identifiant écrit entre crochets, s'il existe.
    pub id: Option<String>,
    /// Réponse (contenu des accolades).
    pub answer: String,
}

/// Lit le groupe `{…}` qui commence à `open` (accolades équilibrées, `\{` ignoré).
/// Renvoie (contenu, octet qui suit l'accolade fermante).
pub fn read_group(s: &str, open: usize) -> Option<(String, usize)> {
    let b = s.as_bytes();
    if b.get(open) != Some(&b'{') {
        return None;
    }
    let mut depth = 0i32;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'\\' => {
                i += 2;
                continue;
            }
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((s[open + 1..i].to_string(), i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Tous les trous `\blank[id]{réponse}` / `\blank{réponse}` d'un texte, dans l'ordre.
pub fn scan_blanks(s: &str) -> Vec<BlankRef> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = s[from..].find("\\blank") {
        let start = from + p;
        let mut i = start + 6;
        // `\blanks…` ou `\blankx` : autre commande.
        if s.as_bytes().get(i).is_some_and(u8::is_ascii_alphabetic) {
            from = i;
            continue;
        }
        let mut id = None;
        if s.as_bytes().get(i) == Some(&b'[') {
            if let Some(close) = s[i..].find(']') {
                let raw = s[i + 1..i + close].trim();
                if !raw.is_empty() {
                    id = Some(raw.to_string());
                }
                i += close + 1;
            }
        }
        match read_group(s, i) {
            Some((answer, end)) => {
                out.push(BlankRef { start, end, id, answer });
                from = end;
            }
            None => from = i,
        }
    }
    out
}

/// Champs texte d'un bloc, dans l'ordre de lecture. `in_solution` marque la correction
/// d'une application (ses trous ne comptent pas dans la progression du cours).
pub fn block_texts(block: &Value) -> Vec<(&str, bool)> {
    let mut out = Vec::new();
    for key in ["title", "titleAr"] {
        if let Some(s) = block.get(key).and_then(Value::as_str) {
            out.push((s, false));
        }
    }
    for key in ["body", "enonce"] {
        if let Some(v) = block.get(key) {
            collect_texts(v, false, &mut out);
        }
    }
    if let Some(s) = block.get("but").and_then(Value::as_str) {
        out.push((s, false));
    }
    if let Some(p) = block.get("prelim") {
        collect_texts(p, false, &mut out);
    }
    if let Some(steps) = block.get("etapes").and_then(Value::as_array) {
        for st in steps {
            if let Some(t) = st.get("titre").and_then(Value::as_str) {
                out.push((t, true));
            }
            if let Some(b) = st.get("body") {
                collect_texts(b, true, &mut out);
            }
        }
    }
    out
}

fn collect_texts<'a>(v: &'a Value, sol: bool, out: &mut Vec<(&'a str, bool)>) {
    match v {
        Value::String(s) => out.push((s, sol)),
        Value::Array(a) => a.iter().for_each(|x| collect_texts(x, sol, out)),
        Value::Object(o) => {
            // Ordre de lecture des éléments, pas l'ordre alphabétique des clés.
            for key in ["label", "head", "text", "indice", "items", "rows", "parts", "caption", "title"] {
                if let Some(x) = o.get(key) {
                    collect_texts(x, sol, out);
                }
            }
        }
        _ => {}
    }
}

/// Identifiant donné à un trou sans nom : section, bloc, rang dans le bloc.
fn auto_id(sec: usize, blk: usize, k: usize) -> String {
    format!("{}{}.{}", section_letter(sec).to_ascii_lowercase(), blk + 1, k + 1)
}

/// Lettre d'une section (A, B, … Z, puis AA…).
pub fn section_letter(idx: usize) -> String {
    let mut n = idx;
    let mut s = String::new();
    loop {
        s.insert(0, (b'A' + (n % 26) as u8) as char);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    s
}

/// Donne un nom à chaque trou qui n'en a pas. Sans trou anonyme, le document est
/// renvoyé tel quel (aucune copie).
pub fn assign_blank_ids(doc: &Value) -> Cow<'_, Value> {
    let needs = doc["sections"].as_array().is_some_and(|secs| {
        secs.iter().any(|s| {
            s["blocks"].as_array().is_some_and(|bs| {
                bs.iter().any(|b| block_texts(b).iter().any(|(t, _)| scan_blanks(t).iter().any(|r| r.id.is_none())))
            })
        })
    });
    if !needs {
        return Cow::Borrowed(doc);
    }
    let mut out = doc.clone();
    if let Some(secs) = out.get_mut("sections").and_then(Value::as_array_mut) {
        for (si, sec) in secs.iter_mut().enumerate() {
            if let Some(blocks) = sec.get_mut("blocks").and_then(Value::as_array_mut) {
                for (bi, blk) in blocks.iter_mut().enumerate() {
                    let mut k = 0usize;
                    name_blanks_in(blk, &mut |_| {
                        let id = auto_id(si, bi, k);
                        k += 1;
                        id
                    });
                }
            }
        }
    }
    Cow::Owned(out)
}

/// Réécrit les trous anonymes d'un bloc en parcourant ses champs dans l'ordre de `block_texts`.
fn name_blanks_in(block: &mut Value, next: &mut dyn FnMut(&str) -> String) {
    fn fix(s: &mut String, next: &mut dyn FnMut(&str) -> String) {
        let refs = scan_blanks(s);
        if refs.iter().all(|r| r.id.is_some()) {
            return;
        }
        let mut out = String::with_capacity(s.len() + 16);
        let mut last = 0;
        for r in refs {
            out.push_str(&s[last..r.start]);
            match &r.id {
                Some(_) => out.push_str(&s[r.start..r.end]),
                None => {
                    let id = next(&r.answer);
                    out.push_str(&format!("\\blank[{id}]{{{}}}", r.answer));
                }
            }
            last = r.end;
        }
        out.push_str(&s[last..]);
        *s = out;
    }
    fn walk(v: &mut Value, next: &mut dyn FnMut(&str) -> String) {
        match v {
            Value::String(s) => fix(s, next),
            Value::Array(a) => a.iter_mut().for_each(|x| walk(x, next)),
            Value::Object(o) => {
                for key in ["label", "head", "text", "indice", "items", "rows", "parts", "caption", "title"] {
                    if let Some(x) = o.get_mut(key) {
                        walk(x, next);
                    }
                }
            }
            _ => {}
        }
    }
    let Some(obj) = block.as_object_mut() else { return };
    for key in ["title", "titleAr"] {
        if let Some(Value::String(s)) = obj.get_mut(key) {
            fix(s, next);
        }
    }
    for key in ["body", "enonce"] {
        if let Some(v) = obj.get_mut(key) {
            walk(v, next);
        }
    }
    if let Some(Value::String(s)) = obj.get_mut("but") {
        fix(s, next);
    }
    if let Some(p) = obj.get_mut("prelim") {
        walk(p, next);
    }
    if let Some(Value::Array(steps)) = obj.get_mut("etapes") {
        for st in steps {
            if let Some(b) = st.get_mut("body") {
                walk(b, next);
            }
        }
    }
}

/// Un trou du cours (hors corrections), pour la progression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CourseBlank {
    pub sec_idx: usize,
    /// Rang global du bloc dans la fiche, à partir de 1.
    pub blk_idx: usize,
    pub id: String,
    pub in_solution: bool,
}

/// Tous les trous d'une fiche express (identifiants déjà attribués), dans l'ordre.
pub fn all_blanks(doc: &Value) -> Vec<CourseBlank> {
    let doc = assign_blank_ids(doc);
    let mut out = Vec::new();
    let mut g = 0usize;
    for (si, sec) in doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
        for blk in sec["blocks"].as_array().map(Vec::as_slice).unwrap_or_default() {
            g += 1;
            for (text, sol) in block_texts(blk) {
                for r in scan_blanks(text) {
                    out.push(CourseBlank { sec_idx: si, blk_idx: rang(blk, g), id: r.id.unwrap_or_default(), in_solution: sol });
                }
            }
        }
    }
    out
}

/// Rang d'un bloc dans les identifiants de progression : celui écrit dans `rang`, sinon sa place
/// dans la fiche. Un bloc qu'on déplace garde son `rang`, et l'élève garde ses réponses.
pub fn rang(blk: &Value, place: usize) -> usize {
    blk.get("rang").and_then(Value::as_u64).map_or(place, |r| r as usize)
}

/// Clés `\mot{…}` et `\terme{…}` employées dans un texte.
pub fn macro_keys(s: &str, cmd: &str) -> Vec<String> {
    let pat = format!("\\{cmd}{{");
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = s[from..].find(&pat) {
        let open = from + p + pat.len() - 1;
        match read_group(s, open) {
            Some((k, end)) => {
                out.push(k.trim().to_string());
                from = end;
            }
            None => break,
        }
    }
    out
}

/// Sépare une ligne d'auto-évaluation « Je sais … \voir{c} » en sa phrase et l'identifiant du
/// paragraphe qui l'enseigne. Sans `\voir`, la ligne est rendue telle quelle.
pub fn bilan_lien(ligne: &str) -> (&str, Option<&str>) {
    let l = ligne.trim_end();
    if let Some(i) = l.rfind("\\voir{") {
        if let Some(id) = l[i + "\\voir{".len()..].strip_suffix('}') {
            return (l[..i].trim_end(), Some(id.trim()));
        }
    }
    (l, None)
}

/// Contrôle de cohérence d'une fiche express : trous en double, métadonnées orphelines,
/// mots de consigne et termes sans définition, figures sans référence. Chaque message
/// est autonome (lisible tel quel dans le Studio ou la console d'audit).
pub fn lint(doc: &Value, shared_consignes: Option<&Value>) -> Vec<String> {
    let mut msgs = Vec::new();
    if !is_express(doc) {
        return msgs;
    }
    if doc["header"]["title"].as_str().is_none_or(|t| t.trim().is_empty()) {
        msgs.push("En-tête : titre manquant.".into());
    }
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let lex: BTreeSet<String> = doc["lexique"]
        .as_array()
        .map(|a| a.iter().filter_map(|e| e["key"].as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    let has_consigne = |k: &str| {
        doc["consignes"].get(k).is_some() || shared_consignes.is_some_and(|c| c.get(k).is_some())
    };
    let sections = doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
    if sections.is_empty() {
        msgs.push("La fiche n’a aucune section.".into());
    }
    let mut sec_ids = BTreeSet::new();
    for (si, sec) in sections.iter().enumerate() {
        let letter = section_letter(si);
        let sid = sec["id"].as_str().unwrap_or("").to_string();
        if !sid.is_empty() && !sec_ids.insert(sid.clone()) {
            msgs.push(format!("Section {letter} : identifiant « {sid} » déjà employé."));
        }
        if sec["title"].as_str().is_none_or(|t| t.trim().is_empty()) {
            msgs.push(format!("Section {letter} : titre manquant."));
        }
        for (bi, blk) in sec["blocks"].as_array().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
            let at = format!("Section {letter}, bloc {}", bi + 1);
            let ty = blk["type"].as_str().unwrap_or("");
            if express_types::bloc(ty).is_none() {
                let connus: Vec<&str> = express_types::BLOCS.iter().map(|s| s.id).collect();
                msgs.push(format!("{at} : type « {ty} » inconnu ({}).", connus.join(", ")));
            }
            let mut ids_here = BTreeSet::new();
            for (text, _) in block_texts(blk) {
                for r in scan_blanks(text) {
                    if r.answer.trim().is_empty() {
                        msgs.push(format!("{at} : trou sans réponse."));
                    }
                    if let Some(id) = r.id {
                        *seen.entry(id.clone()).or_default() += 1;
                        ids_here.insert(id);
                    }
                }
                for k in macro_keys(text, "mot") {
                    if !has_consigne(&k) {
                        msgs.push(format!("{at} : mot de consigne « {k} » sans traduction."));
                    }
                }
                for k in macro_keys(text, "terme") {
                    if !lex.contains(&k) {
                        msgs.push(format!("{at} : terme « {k} » absent du lexique."));
                    }
                }
            }
            if let Some(tr) = blk["trous"].as_object() {
                for (k, meta) in tr {
                    if !ids_here.contains(k) {
                        msgs.push(format!("{at} : réglage du trou « {k} » sans trou correspondant."));
                    }
                    if let Some(errs) = meta["erreurs"].as_object() {
                        let choix: BTreeSet<&str> = meta["choix"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
                        for e in errs.keys() {
                            if !choix.contains(e.as_str()) {
                                msgs.push(format!("{at} : explication pour « {e} », qui n’est pas un leurre du trou « {k} »."));
                            }
                        }
                    }
                }
            }
            if express_types::a_solution(ty) && blk["etapes"].as_array().is_none_or(Vec::is_empty) {
                msgs.push(format!("{at} : {ty} sans correction."));
            }
            if ty == "questions" && blk["enonce"].as_array().is_none_or(Vec::is_empty) {
                msgs.push(format!("{at} : questions sans énoncé."));
            }
            check_figures(blk, &at, &mut msgs);
        }
    }
    for (si, sec) in sections.iter().enumerate() {
        for l in sec["bilan"].as_array().map(Vec::as_slice).unwrap_or_default() {
            let Some(l) = l.as_str() else {
                msgs.push(format!("Section {}, auto-évaluation : chaque ligne est un texte.", section_letter(si)));
                continue;
            };
            if let (_, Some(id)) = bilan_lien(l) {
                if !sec_ids.contains(id) {
                    msgs.push(format!("Section {}, auto-évaluation : « \\voir{{{id}}} » ne mène à aucun paragraphe.", section_letter(si)));
                }
            }
        }
    }
    for (id, n) in seen {
        if n > 1 {
            msgs.push(format!("Trou « {id} » employé {n} fois : chaque trou doit avoir un nom unique."));
        }
    }
    msgs
}

/// Sorte d'une figure : `tikz` (dessinée par le moteur), `manim` (scène Python jouée par `manim_engine`)
/// ou `media` (image). Une autre figure qui donne une référence ou du code est en TikZ, quel que soit
/// le nom écrit dans `kind`. Un média dont le fichier est un `.tikz` ou un `.py` est un dessin, pas une image.
pub fn figure_kind(f: &Value) -> &str {
    match f["kind"].as_str() {
        Some("tikz") => "tikz",
        Some("manim") => "manim",
        Some("media") => match f["src"].as_str().map(str::trim) {
            Some(s) if s.ends_with(".tikz") => "tikz",
            Some(s) if s.ends_with(".py") => "manim",
            None | Some("") if f["code"].as_str().is_some_and(|c| !c.trim().is_empty()) => "tikz",
            _ => "media",
        },
        _ if ["ref", "code"].iter().any(|k| f[*k].as_str().is_some_and(|s| !s.is_empty())) => "tikz",
        Some(k) => k,
        None => "media",
    }
}

fn check_figures(v: &Value, at: &str, msgs: &mut Vec<String>) {
    match v {
        Value::Array(a) => a.iter().for_each(|x| check_figures(x, at, msgs)),
        Value::Object(o) => {
            if o.get("t").and_then(Value::as_str) == Some("figure") {
                let items: Vec<&Value> = match o.get("items").and_then(Value::as_array) {
                    Some(a) => a.iter().filter(|x| x.is_object()).collect(),
                    None => vec![v],
                };
                let vide = |f: &Value, k: &str| f[k].as_str().is_none_or(|s| s.trim().is_empty());
                let sans_dessin = |f: &Value| ["ref", "code", "src"].iter().all(|k| vide(f, k));
                for f in items {
                    match figure_kind(f) {
                        "tikz" if sans_dessin(f) => {
                            msgs.push(format!("{at} : figure TikZ sans référence (ref) ni code."));
                        }
                        "manim" if sans_dessin(f) => {
                            msgs.push(format!("{at} : scène Manim sans référence (ref) ni code."));
                        }
                        "media" if vide(f, "src") => {
                            msgs.push(format!("{at} : figure sans image (src)."));
                        }
                        _ => {}
                    }
                }
            }
            for (k, x) in o {
                if k != "items" || o.get("t").and_then(Value::as_str) != Some("figure") {
                    check_figures(x, at, msgs);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_drawn_file_declared_as_media_is_a_drawing() {
        let k = |v: Value| figure_kind(&v).to_string();
        assert_eq!(k(json!({ "kind": "media", "src": "figures/a.tikz" })), "tikz");
        assert_eq!(k(json!({ "kind": "media", "src": "figures/a.py" })), "manim");
        assert_eq!(k(json!({ "kind": "media", "code": "\\draw (0,0) -- (1,1);" })), "tikz");
        assert_eq!(k(json!({ "kind": "media", "src": "figures/a.png", "code": "" })), "media");
        assert_eq!(k(json!({ "src": "figures/a.gif" })), "media");
        let mut msgs = Vec::new();
        check_figures(&json!([{ "t": "figure", "kind": "media", "src": "figures/a.tikz" }]), "A", &mut msgs);
        assert!(msgs.is_empty(), "{msgs:?}");
        check_figures(&json!([{ "t": "figure", "kind": "tikz" }]), "A", &mut msgs);
        assert_eq!(msgs.len(), 1);
    }

    #[test]
    fn scans_named_and_anonymous_blanks_with_nested_braces() {
        let r = scan_blanks(r"a \blank[c1]{\dfrac{1}{2}} b \blank{x} \blanks{no}");
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].id.as_deref(), Some("c1"));
        assert_eq!(r[0].answer, r"\dfrac{1}{2}");
        assert_eq!(r[1].id, None);
        assert_eq!(r[1].answer, "x");
    }

    #[test]
    fn assigns_stable_ids_only_when_needed() {
        let named = json!({ "format": "express", "sections": [{ "blocks": [{ "type": "idee", "body": ["\\blank[k]{1}"] }] }] });
        assert!(matches!(assign_blank_ids(&named), Cow::Borrowed(_)));
        let anon = json!({ "format": "express", "sections": [{ "blocks": [
            { "type": "idee", "body": ["\\blank{1}"] },
            { "type": "application", "enonce": ["x"], "etapes": [{ "q": 1, "body": [{ "t": "calc", "rows": [["", "x", "=", "\\blank{2}"]] }] }] }
        ] }] });
        let ids: Vec<(String, bool)> = all_blanks(&anon).into_iter().map(|b| (b.id, b.in_solution)).collect();
        assert_eq!(ids, vec![("a1.1".to_string(), false), ("a2.1".to_string(), true)]);
    }

    #[test]
    fn lint_reports_duplicates_orphans_and_missing_definitions() {
        let doc = json!({ "format": "express", "header": { "title": "T" }, "sections": [{ "title": "Q ?", "blocks": [
            { "type": "idee", "body": ["\\blank[a]{1} \\mot{voir}{Voir} \\terme{x}{x}", "\\blank[a]{2}"], "trous": { "z": { "choix": ["0"] } } }
        ] }] });
        let m = lint(&doc, Some(&json!({})));
        assert!(m.iter().any(|s| s.contains("« a » employé 2 fois")));
        assert!(m.iter().any(|s| s.contains("« z » sans trou")));
        assert!(m.iter().any(|s| s.contains("« voir » sans traduction")));
        assert!(m.iter().any(|s| s.contains("« x » absent du lexique")));
        let m2 = lint(&doc, Some(&json!({ "voir": {} })));
        assert!(m2.iter().all(|s| !s.contains("« voir »")), "{m2:?}");
    }

    #[test]
    fn bilan_links_to_an_existing_section() {
        assert_eq!(bilan_lien("Je sais dériver $e^{u}$. \\voir{c}"), ("Je sais dériver $e^{u}$.", Some("c")));
        assert_eq!(bilan_lien("Je sais dériver $e^{u}$"), ("Je sais dériver $e^{u}$", None));
        let doc = |lien: &str| {
            json!({ "format": "express", "header": { "title": "T" }, "sections": [
                { "id": "a", "title": "Suites", "blocks": [], "bilan": [format!("Je sais calculer. \\voir{{{lien}}}")] }
            ] })
        };
        assert!(lint(&doc("a"), None).is_empty());
        assert!(lint(&doc("z"), None).iter().any(|s| s.contains("\\voir{z}")));
    }
}

#[cfg(test)]
mod topology_tests {
    use serde_json::json;

    #[test]
    fn express_topology_counts_course_blanks_only() {
        let doc = json!({ "format": "express", "sections": [
            { "blocks": [{ "type": "idee", "body": ["\\blank[k]{1} et \\blank{2}"] }] },
            { "blocks": [{ "type": "application", "enonce": ["\\blank[e]{3}"], "etapes": [{ "q": 1, "body": ["\\blank[s]{4}"] }] }] }
        ] });
        let t = crate::pedagogy::extract_sheet_topology(&doc, "data/x/y/revisions/f.json", None);
        let bids: Vec<&str> = t.blanks.iter().map(|b| b.bid.as_str()).collect();
        let sh = &t.sheet_hash;
        assert_eq!(bids, vec![format!("b:{sh}:1:k"), format!("b:{sh}:1:a1.1"), format!("b:{sh}:2:e")]);
        assert_eq!(t.interactive_blocks.len(), 1);
        assert_eq!(t.blank_sections, 2);
    }
}
