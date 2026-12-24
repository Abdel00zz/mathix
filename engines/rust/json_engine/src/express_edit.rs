//! Édition Studio des fiches « Révision express », par pointeurs JSON (RFC 6901).
//!
//! Deux opérations suffisent à tout l'éditeur : [`set`] écrit un champ (avec un format qui
//! dit comment lire la saisie) et [`arr`] agit sur une liste (ajouter, insérer, monter,
//! descendre, supprimer). Les modèles ([`template`]) donnent la forme de départ d'une
//! section, d'un bloc, d'une étape ou d'une figure. Tout est pur et testé ici ; le Studio
//! ne fait que relayer les saisies.

use crate::express_types;
use serde_json::{json, Map, Value};

/// Décode un segment de pointeur (`~1` → `/`, `~0` → `~`).
fn unescape(seg: &str) -> String {
    seg.replace("~1", "/").replace("~0", "~")
}

/// Échappe une clé pour l'écrire dans un pointeur.
pub fn esc_key(k: &str) -> String {
    k.replace('~', "~0").replace('/', "~1")
}

/// Sépare un pointeur en (parent, dernier segment décodé).
fn split(ptr: &str) -> Result<(&str, String), String> {
    if !ptr.starts_with('/') || ptr.len() < 2 {
        return Err(format!("pointeur invalide « {ptr} »"));
    }
    let cut = ptr.rfind('/').unwrap_or(0);
    Ok((&ptr[..cut], unescape(&ptr[cut + 1..])))
}

/// Parent mutable d'un pointeur ; crée les objets intermédiaires manquants (jamais de tableau).
fn parent_mut<'a>(doc: &'a mut Value, parent: &str) -> Result<&'a mut Value, String> {
    let mut cur = doc;
    if parent.is_empty() {
        return Ok(cur);
    }
    for raw in parent[1..].split('/') {
        let seg = unescape(raw);
        cur = match cur {
            Value::Object(o) => o.entry(seg).or_insert_with(|| Value::Object(Map::new())),
            Value::Array(a) => {
                let i: usize = seg.parse().map_err(|_| format!("indice « {seg} » invalide"))?;
                a.get_mut(i).ok_or_else(|| format!("indice {i} hors liste"))?
            }
            _ => return Err(format!("« {seg} » n'est pas dans un objet")),
        };
        if cur.is_null() {
            *cur = Value::Object(Map::new());
        }
    }
    Ok(cur)
}

/// Lit une largeur : nombre (px), `"80%"`, `"320px"` ; `None` si vide.
fn read_len(s: &str) -> Result<Option<Value>, String> {
    let t = s.trim();
    if t.is_empty() {
        return Ok(None);
    }
    if let Ok(n) = t.parse::<f64>() {
        if !(40.0..=2000.0).contains(&n) {
            return Err("largeur entre 40 et 2000 px".into());
        }
        return Ok(Some(json!(n.round() as i64)));
    }
    for unit in ["%", "px", "rem", "em", "ch"] {
        if let Some(num) = t.strip_suffix(unit) {
            if let Ok(n) = num.trim().parse::<f64>() {
                if n > 0.0 && (unit != "%" || n <= 100.0) {
                    return Ok(Some(json!(format!("{}{unit}", trim_num(n)))));
                }
            }
        }
    }
    Err(format!("largeur « {t} » : un nombre (px) ou un pourcentage"))
}

/// Lit un rapport largeur/hauteur : `1.5`, `4/3`, `16:9` ou `auto`.
fn read_aspect(s: &str) -> Result<Option<Value>, String> {
    let t = s.trim();
    if t.is_empty() {
        return Ok(None);
    }
    if t == "auto" {
        return Ok(Some(json!("auto")));
    }
    let n = if let Some((a, b)) = t.split_once(['/', ':']) {
        let (a, b) = (a.trim().parse::<f64>(), b.trim().parse::<f64>());
        match (a, b) {
            (Ok(a), Ok(b)) if b > 0.0 => a / b,
            _ => f64::NAN,
        }
    } else {
        t.parse::<f64>().unwrap_or(f64::NAN)
    };
    if !(0.2..=5.0).contains(&n) {
        return Err(format!("rapport « {t} » : par exemple 1, 1.5, 4/3 ou auto"));
    }
    Ok(Some(json!((n * 1e4).round() / 1e4)))
}

fn trim_num(n: f64) -> String {
    let s = format!("{n:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Fond l'objet JSON `raw` dans `target` ; une valeur `null` retire le champ.
fn merge(target: &mut Value, raw: &str) -> Result<(), String> {
    let v: Value = serde_json::from_str(raw).map_err(|e| format!("JSON : {e}"))?;
    let Value::Object(patch) = v else { return Err("un objet { … } est attendu".into()) };
    if target.is_null() {
        *target = json!({});
    }
    let o = target.as_object_mut().ok_or("la cible n'est pas un objet")?;
    for (k, x) in patch {
        if x.is_null() {
            o.remove(&k);
        } else {
            o.insert(k, x);
        }
    }
    Ok(())
}

/// Donne à un bloc le type `ty` ; son texte passe dans le champ que ce type utilise.
fn change_type(blk: &mut Value, ty: &str) -> Result<bool, String> {
    let sorte = express_types::bloc(ty).ok_or_else(|| format!("type « {ty} » inconnu"))?;
    let o = blk.as_object_mut().ok_or("la cible n'est pas un bloc")?;
    if o.get("type").and_then(Value::as_str) == Some(ty) {
        return Ok(false);
    }
    let cle = sorte.champs[0].cle;
    let autre = if cle == "body" { "enonce" } else { "body" };
    if !o.contains_key(cle) && let Some(v) = o.remove(autre) {
        o.insert(cle.into(), v);
    }
    o.insert("type".into(), json!(ty));
    if express_types::a_solution(ty) {
        o.entry("etapes").or_insert_with(|| json!([]));
    }
    Ok(true)
}

/// Donne un indice à une ligne de liste, ou le retire s'il est vide. Une ligne sans indice reste un
/// simple texte.
fn change_indice(ligne: &mut Value, aide: &str) -> Result<bool, String> {
    let texte = ligne.as_str().or_else(|| ligne["text"].as_str()).ok_or("la ligne n'a pas de texte")?;
    let neuf = if aide.trim().is_empty() { json!(texte) } else { json!({ "text": texte, "indice": aide }) };
    let change = *ligne != neuf;
    *ligne = neuf;
    Ok(change)
}

/// Écrit `raw` au pointeur `ptr`, lu selon `fmt` :
///
/// | fmt | effet |
/// |---|---|
/// | `str` | texte tel quel |
/// | `opt` | texte ; champ retiré s'il est vide |
/// | `lines` | une ligne non vide = un élément ; retiré si vide |
/// | `len` | largeur (px ou %) ; retirée si vide |
/// | `aspect` | rapport largeur/hauteur ; retiré si vide |
/// | `tri` | `true` / `false` ; retiré si vide (valeur par défaut) |
/// | `type` | change le type d'un bloc en gardant son contenu (`body` ↔ `enonce`) |
/// | `indice` | indice d'une ligne de liste (`"texte"` ↔ `{ text, indice }`) |
/// | `num` | nombre entier ; retiré si vide |
/// | `json` | valeur JSON quelconque |
/// | `body` | objet JSON qui remplace un bloc en gardant `type`, `title`, `titleAr` |
/// | `merge` | objet JSON fondu dans l'objet visé (créé s'il manque) ; `null` retire le champ |
/// | `tpl` | modèle nommé ([`template`]) |
/// | `del` | retire le champ |
///
/// Renvoie `Ok(true)` si le document a changé.
pub fn set(doc: &mut Value, ptr: &str, raw: &str, fmt: &str) -> Result<bool, String> {
    let (parent, key) = split(ptr)?;
    if fmt == "indice" {
        return change_indice(doc.pointer_mut(ptr).ok_or("ligne introuvable")?, raw);
    }
    if fmt == "type" {
        return change_type(parent_mut(doc, parent)?, raw);
    }
    let val: Option<Value> = match fmt {
        "str" => Some(json!(raw)),
        "opt" => (!raw.trim().is_empty()).then(|| json!(raw)),
        "lines" => {
            let items: Vec<Value> = raw.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| json!(l)).collect();
            (!items.is_empty()).then_some(Value::Array(items))
        }
        "len" => read_len(raw)?,
        "aspect" => read_aspect(raw)?,
        "tri" => match raw.trim() {
            "" => None,
            "true" | "1" | "oui" => Some(json!(true)),
            "false" | "0" | "non" => Some(json!(false)),
            o => return Err(format!("valeur « {o} » : oui ou non")),
        },
        "num" => match raw.trim() {
            "" => None,
            t => Some(json!(t.parse::<u64>().map_err(|_| format!("« {t} » : un nombre entier"))?)),
        },
        "json" => Some(serde_json::from_str(raw).map_err(|e| format!("JSON : {e}"))?),
        "body" => {
            let v: Value = serde_json::from_str(raw).map_err(|e| format!("JSON : {e}"))?;
            let Value::Object(mut fresh) = v else { return Err("le contenu doit être un objet { … }".into()) };
            let target = parent_mut(doc, parent)?;
            let cur = match &*target {
                Value::Array(a) => key.parse::<usize>().ok().and_then(|i| a.get(i)),
                o => o.get(&key),
            }
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
            for k in ["type", "title", "titleAr"] {
                fresh.remove(k);
                if let Some(x) = cur.get(k) {
                    fresh.insert(k.into(), x.clone());
                }
            }
            Some(Value::Object(fresh))
        }
        "merge" => {
            let mut cur = doc.pointer(ptr).cloned().unwrap_or(Value::Null);
            merge(&mut cur, raw)?;
            Some(cur)
        }
        "tpl" => Some(template(raw, doc).ok_or_else(|| format!("modèle « {raw} » inconnu"))?),
        "del" => None,
        o => return Err(format!("format « {o} » inconnu")),
    };
    let target = parent_mut(doc, parent)?;
    match target {
        Value::Object(o) => Ok(match val {
            Some(v) => o.insert(key, v.clone()).as_ref() != Some(&v),
            None => o.remove(&key).is_some(),
        }),
        Value::Array(a) => {
            let i: usize = key.parse().map_err(|_| format!("indice « {key} » invalide"))?;
            let slot = a.get_mut(i).ok_or_else(|| format!("indice {i} hors liste"))?;
            let v = val.unwrap_or_else(|| json!(""));
            Ok(std::mem::replace(slot, v.clone()) != v)
        }
        _ => Err("cible ni objet ni liste".into()),
    }
}

/// Agit sur la liste au pointeur `ptr` : `add` (en fin), `ins` (après `idx`), `del`, `up`,
/// `down`. `tpl` nomme le modèle des éléments ajoutés. Renvoie l'indice de l'élément
/// concerné après l'opération (pour y ramener l'éditeur).
pub fn arr(doc: &mut Value, ptr: &str, op: &str, idx: usize, tpl: &str) -> Result<usize, String> {
    arr_with(doc, ptr, op, idx, tpl, "")
}

/// Comme [`arr`] ; `val`, s'il n'est pas vide, est un objet JSON fondu dans le modèle ajouté.
pub fn arr_with(doc: &mut Value, ptr: &str, op: &str, idx: usize, tpl: &str, val: &str) -> Result<usize, String> {
    let fresh = if matches!(op, "add" | "ins") {
        let mut item = template(tpl, doc).ok_or_else(|| format!("modèle « {tpl} » inconnu"))?;
        if !val.is_empty() {
            merge(&mut item, val)?;
        }
        Some(item)
    } else {
        None
    };
    let (parent, key) = split(ptr)?;
    let holder = parent_mut(doc, parent)?;
    let slot = match holder {
        Value::Object(o) => o.entry(key).or_insert_with(|| json!([])),
        Value::Array(a) => {
            let i: usize = key.parse().map_err(|_| format!("indice « {key} » invalide"))?;
            a.get_mut(i).ok_or_else(|| format!("indice {i} hors liste"))?
        }
        _ => return Err("cible ni objet ni liste".into()),
    };
    if slot.is_null() {
        *slot = json!([]);
    }
    let list = slot.as_array_mut().ok_or("la cible n'est pas une liste")?;
    let n = list.len();
    match op {
        "add" => {
            list.push(fresh.unwrap_or(Value::Null));
            Ok(n)
        }
        "ins" => {
            let at = (idx + 1).min(n);
            list.insert(at, fresh.unwrap_or(Value::Null));
            Ok(at)
        }
        "del" if idx < n => {
            list.remove(idx);
            Ok(idx.min(n.saturating_sub(2)))
        }
        "up" if idx > 0 && idx < n => {
            list.swap(idx, idx - 1);
            Ok(idx - 1)
        }
        "down" if idx + 1 < n => {
            list.swap(idx, idx + 1);
            Ok(idx + 1)
        }
        "del" | "up" | "down" => Err(format!("indice {idx} hors limites")),
        o => Err(format!("opération « {o} » inconnue")),
    }
}

/// Premier identifiant de section libre : `a`, `b`, … puis `s27`, `s28`…
fn free_section_id(doc: &Value) -> String {
    let used: Vec<&str> = doc["sections"].as_array().map(|a| a.iter().filter_map(|s| s["id"].as_str()).collect()).unwrap_or_default();
    (b'a'..=b'z')
        .map(|c| (c as char).to_string())
        .chain((27..).map(|n| format!("s{n}")))
        .find(|id| !used.contains(&id.as_str()))
        .unwrap_or_default()
}

/// Modèles de départ. `doc` sert aux identifiants uniques.
pub fn template(name: &str, doc: &Value) -> Option<Value> {
    Some(match name {
        "section" => json!({
            "id": free_section_id(doc),
            "court": "Nouvelle section",
            "title": "Quelle question cette section résout-elle ?",
            "titleAr": "",
            "blocks": [template("idee", doc)?],
            "bilan": ["Je sais …"]
        }),
        "idee" => json!({ "type": "idee", "title": "Une idée", "body": ["Énoncé de l’idée, avec un trou \\blank{réponse}."] }),
        "cadre" => json!({ "type": "cadre", "title": "Cela permet de", "body": [{ "t": "ul", "items": ["…"] }] }),
        "application" => json!({
            "type": "application",
            "enonce": ["Énoncé de l’application."],
            "but": "",
            "etapes": [template("etape", doc)?]
        }),
        "questions" => json!({
            "type": "questions",
            "enonce": [{ "t": "ol", "items": ["Première question."] }],
            "etapes": [{ "q": 1, "titre": "Calculer", "body": ["Le raisonnement, avec \\blank{la réponse}."] }]
        }),
        "el-p" => json!(""),
        "el-ul" | "el-ol" => json!({ "t": &name[3..], "items": [""] }),
        "el-eq" => json!({ "t": "eq", "text": "$ $" }),
        "el-lignes" => json!({ "t": "lignes", "items": [template("formule", doc)?] }),
        "formule" => json!({ "label": "", "text": "$ $" }),
        "el-calc" => json!({ "t": "calc", "rows": [["", "A", "=", "B", ""]] }),
        "el-resultat" => json!({ "t": "resultat", "parts": ["$ $"] }),
        "el-reflexe" => json!({ "t": "reflexe", "text": "" }),
        "el-table" => json!({ "t": "table", "head": ["$x$", "$y$"], "rows": [["0", "1"]] }),
        "el-tkz" => json!({ "t": "tkz", "src": "" }),
        "el-lot" => json!({ "t": "lot", "items": [{ "text": "", "label": "" }] }),
        "el-triangle" => json!({ "t": "triangle", "rows": [["1"], ["1", "1"]] }),
        "theme" => json!({ "id": "", "name": "" }),
        // Un problème neuf : une situation, ses données, une question, ce qu'on retient.
        "probleme" => json!({
            "format": "express",
            "version": 1,
            "header": { "title": "Quelle question pose ce problème ?", "titleAr": "", "subtitle": "", "subtitleAr": "" },
            "accueil": { "intro": ["Une situation concrète, puis ce que l’on cherche."] },
            "sections": [{
                "id": "a",
                "court": "La situation",
                "title": "Que cherche-t-on ?",
                "titleAr": "",
                "blocks": [
                    { "type": "idee", "title": "", "body": ["Les données utiles."] },
                    template("questions", doc)?,
                    { "type": "cadre", "title": "À retenir", "body": [{ "t": "ul", "items": ["…"] }] }
                ]
            }]
        }),
        "etape" => json!({ "q": 0, "titre": "Calculer", "body": ["Le raisonnement, avec \\blank{la réponse}."] }),
        "figure-tikz" => json!({ "t": "figure", "kind": "tikz", "ref": "", "alt": "" }),
        "figure-media" => json!({ "t": "figure", "kind": "media", "src": "", "alt": "" }),
        "accueil-tikz" => json!({ "kind": "tikz", "ref": "", "alt": "" }),
        "accueil-media" => json!({ "kind": "media", "src": "", "alt": "" }),
        "portrait" => json!({ "photo": true, "name": "", "dates": "", "src": "", "alt": "", "quote": "" }),
        "paragraphe" | "ligne" => json!(""),
        "lexique" => json!({ "key": "", "term": "", "arabic": "", "definition": "", "definitionAr": "" }),
        "fiche" => json!({
            "format": "express",
            "version": 1,
            "header": { "title": "Titre du chapitre", "titleAr": "", "subtitle": "Révision express", "subtitleAr": "مراجعة سريعة" },
            "accueil": { "intro": ["Pourquoi ce chapitre compte, en deux phrases."] },
            "lexique": [],
            "consignes": {},
            "sections": [template("section", &json!({}))?]
        }),
        _ => return None,
    })
}

/// Une figure trouvée dans la fiche : où elle est, et ce qu'elle est.
#[derive(Debug, Clone, PartialEq)]
pub struct FigureSite {
    /// Pointeur vers l'objet figure (ou vers l'élément d'une rangée `items[]`).
    pub ptr: String,
    /// Section (indice) et bloc (indice) ; `None` pour la figure d'accueil.
    pub at: Option<(usize, usize)>,
    pub kind: String,
    /// `ref` (TikZ) ou `src` (média).
    pub target: String,
}

fn walk_figures(v: &Value, ptr: &str, at: Option<(usize, usize)>, out: &mut Vec<FigureSite>) {
    match v {
        Value::Array(a) => a.iter().enumerate().for_each(|(i, x)| walk_figures(x, &format!("{ptr}/{i}"), at, out)),
        Value::Object(o) => {
            if o.get("t").and_then(Value::as_str) == Some("figure") {
                let items: Vec<(String, &Value)> = match o.get("items").and_then(Value::as_array) {
                    Some(a) => a.iter().enumerate().map(|(i, x)| (format!("{ptr}/items/{i}"), x)).collect(),
                    None => vec![(ptr.to_string(), v)],
                };
                for (p, f) in items {
                    out.push(site(p, at, f));
                }
                return;
            }
            for (k, x) in o {
                walk_figures(x, &format!("{ptr}/{}", esc_key(k)), at, out);
            }
        }
        _ => {}
    }
}

fn site(ptr: String, at: Option<(usize, usize)>, f: &Value) -> FigureSite {
    let kind = crate::express::figure_kind(f).to_string();
    let target = f[if kind == "tikz" { "ref" } else { "src" }].as_str().unwrap_or("").to_string();
    FigureSite { ptr, at, kind, target }
}

/// Toutes les figures de la fiche, dans l'ordre de lecture.
pub fn figures(doc: &Value) -> Vec<FigureSite> {
    let mut out = Vec::new();
    if doc["accueil"]["figure"].is_object() {
        out.push(site("/accueil/figure".into(), None, &doc["accueil"]["figure"]));
    }
    for (si, sec) in doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
        for (bi, blk) in sec["blocks"].as_array().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
            walk_figures(blk, &format!("/sections/{si}/blocks/{bi}"), Some((si, bi)), &mut out);
        }
    }
    out
}

/// Le bloc sans `type`, `title`, `titleAr` : ce que montre la zone JSON d'un bloc.
pub fn block_body(blk: &Value) -> Value {
    let mut o = blk.as_object().cloned().unwrap_or_default();
    for k in ["type", "title", "titleAr"] {
        o.remove(k);
    }
    Value::Object(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> Value {
        json!({
            "format": "express",
            "header": { "title": "T" },
            "accueil": { "figure": { "kind": "tikz", "ref": "hero" } },
            "sections": [{
                "id": "a", "title": "Q ?",
                "blocks": [
                    { "type": "idee", "title": "I", "body": ["x", { "t": "figure", "kind": "media", "src": "p.png" }] },
                    { "type": "application", "enonce": [{ "t": "figure", "items": [{ "ref": "u" }, { "src": "v.png" }] }], "etapes": [] }
                ]
            }]
        })
    }

    #[test]
    fn set_formats() {
        let mut d = doc();
        assert!(set(&mut d, "/header/titleAr", "ع", "opt").unwrap());
        assert_eq!(d["header"]["titleAr"], "ع");
        assert!(set(&mut d, "/header/titleAr", "  ", "opt").unwrap());
        assert!(d["header"].get("titleAr").is_none());
        set(&mut d, "/sections/0/bilan", "un\n\n deux ", "lines").unwrap();
        assert_eq!(d["sections"][0]["bilan"], json!(["un", "deux"]));
        set(&mut d, "/accueil/figure/width", "huit", "len").unwrap_err();
        set(&mut d, "/accueil/figure/width", "80%", "len").unwrap();
        assert_eq!(d["accueil"]["figure"]["width"], "80%");
        set(&mut d, "/accueil/figure/width", "420", "len").unwrap();
        assert_eq!(d["accueil"]["figure"]["width"], 420);
        set(&mut d, "/accueil/figure/aspect", "4/3", "aspect").unwrap();
        assert_eq!(d["accueil"]["figure"]["aspect"], 1.3333);
        assert!(set(&mut d, "/accueil/figure/aspect", "9", "aspect").is_err());
        set(&mut d, "/accueil/figure/frame", "false", "tri").unwrap();
        assert_eq!(d["accueil"]["figure"]["frame"], false);
        set(&mut d, "/accueil/figure/frame", "", "tri").unwrap();
        assert!(d["accueil"]["figure"].get("frame").is_none());
        // objets intermédiaires créés à la demande
        set(&mut d, "/accueil/portrait/name", "Gauss", "str").unwrap();
        assert_eq!(d["accueil"]["portrait"]["name"], "Gauss");
        assert!(set(&mut d, "", "x", "str").is_err());
        assert!(set(&mut d, "/sections/9/title", "x", "str").is_err());
        assert!(!set(&mut d, "/header/title", "T", "str").unwrap(), "même valeur : pas de changement");
    }

    #[test]
    fn body_keeps_type_and_titles() {
        let mut d = doc();
        set(&mut d, "/sections/0/blocks/0", r#"{"type":"cadre","title":"X","body":["y"]}"#, "body").unwrap();
        let b = &d["sections"][0]["blocks"][0];
        assert_eq!(b["type"], "idee");
        assert_eq!(b["title"], "I");
        assert_eq!(b["body"], json!(["y"]));
        assert!(set(&mut d, "/sections/0/blocks/0", "[1]", "body").is_err());
        assert!(set(&mut d, "/sections/0/blocks/0", "{", "body").is_err());
        assert_eq!(block_body(&d["sections"][0]["blocks"][0]), json!({ "body": ["y"] }));
    }

    #[test]
    fn arrays_and_templates() {
        let mut d = doc();
        assert_eq!(arr(&mut d, "/sections", "add", 0, "section").unwrap(), 1);
        assert_eq!(d["sections"][1]["id"], "b", "identifiant libre suivant");
        assert_eq!(arr(&mut d, "/sections/0/blocks", "ins", 0, "cadre").unwrap(), 1);
        assert_eq!(d["sections"][0]["blocks"][1]["type"], "cadre");
        assert_eq!(arr(&mut d, "/sections/0/blocks", "up", 1, "").unwrap(), 0);
        assert_eq!(d["sections"][0]["blocks"][0]["type"], "cadre");
        assert!(arr(&mut d, "/sections/0/blocks", "up", 0, "").is_err());
        assert_eq!(arr(&mut d, "/sections/0/blocks", "del", 0, "").unwrap(), 0);
        assert_eq!(d["sections"][0]["blocks"].as_array().unwrap().len(), 2);
        // liste créée si absente
        arr(&mut d, "/sections/1/blocks/0/trous_test", "add", 0, "ligne").unwrap();
        assert_eq!(d["sections"][1]["blocks"][0]["trous_test"], json!([""]));
        assert!(arr(&mut d, "/sections", "add", 0, "inconnu").is_err());
        set(&mut d, "/accueil/figure", "accueil-media", "tpl").unwrap();
        assert_eq!(d["accueil"]["figure"]["kind"], "media");
        set(&mut d, "/accueil/figure", "", "del").unwrap();
        assert!(d["accueil"].get("figure").is_none());
        let pb = template("probleme", &json!({})).unwrap();
        assert!(crate::express::lint(&pb, None).is_empty(), "{:?}", crate::express::lint(&pb, None));
        set(&mut d, "/sections/0/blocks/0/niveau", "3", "num").unwrap();
        assert_eq!(d["sections"][0]["blocks"][0]["niveau"], 3);
        assert!(set(&mut d, "/sections/0/blocks/0/niveau", "x", "num").is_err());
        let f = template("fiche", &json!({})).unwrap();
        assert!(crate::express::is_express(&f));
        assert!(crate::express::lint(&f, None).is_empty(), "{:?}", crate::express::lint(&f, None));
    }

    #[test]
    fn merge_edits_a_figure_in_one_go() {
        let mut d = doc();
        d["accueil"]["figure"]["width"] = json!(420);
        assert!(set(&mut d, "/accueil/figure", r#"{"kind":"tikz","ref":"hero","code":"\\draw (0,0);\n% é","alt":"A"}"#, "merge").unwrap());
        assert_eq!(d["accueil"]["figure"], json!({ "kind": "tikz", "ref": "hero", "code": "\\draw (0,0);\n% é", "alt": "A", "width": 420 }), "les autres réglages restent");
        set(&mut d, "/accueil/figure", r#"{"code":null}"#, "merge").unwrap();
        assert!(d["accueil"]["figure"].get("code").is_none());
        assert!(!set(&mut d, "/accueil/figure", r#"{"code":null}"#, "merge").unwrap(), "rien n'a changé");
        // figure absente : créée
        set(&mut d, "/accueil/figure", "", "del").unwrap();
        set(&mut d, "/accueil/figure", r#"{"kind":"tikz","ref":null,"code":"x","alt":""}"#, "merge").unwrap();
        assert_eq!(d["accueil"]["figure"], json!({ "kind": "tikz", "code": "x", "alt": "" }));
        // élément d'une rangée
        set(&mut d, "/sections/0/blocks/1/enonce/0/items/0", r#"{"code":"y"}"#, "merge").unwrap();
        assert_eq!(d["sections"][0]["blocks"][1]["enonce"][0]["items"][0], json!({ "ref": "u", "code": "y" }));
        let avant = d.clone();
        assert!(set(&mut d, "/header/title", r#"{"a":1}"#, "merge").is_err(), "un texte n'est pas un objet");
        assert!(set(&mut d, "/accueil/figure", "[1]", "merge").is_err());
        assert_eq!(d, avant);
    }

    #[test]
    fn add_merges_a_value_onto_the_template() {
        let mut d = doc();
        let at = arr_with(&mut d, "/sections/0/blocks/0/body", "add", 0, "figure-tikz", r#"{"kind":"tikz","ref":null,"code":"z","alt":"B"}"#).unwrap();
        assert_eq!(d["sections"][0]["blocks"][0]["body"][at], json!({ "t": "figure", "kind": "tikz", "code": "z", "alt": "B" }));
        let avant = d.clone();
        assert!(arr_with(&mut d, "/sections/0/blocks/0/body", "add", 0, "figure-tikz", "{").is_err());
        assert_eq!(d, avant, "une valeur illisible n'ajoute rien");
    }

    #[test]
    fn une_ligne_prend_et_perd_son_indice() {
        let mut d = json!({ "items": ["Calculer."] });
        assert!(set(&mut d, "/items/0", "Une piste.", "indice").unwrap());
        assert_eq!(d["items"][0], json!({ "text": "Calculer.", "indice": "Une piste." }));
        assert!(!set(&mut d, "/items/0", "Une piste.", "indice").unwrap());
        set(&mut d, "/items/0", " ", "indice").unwrap();
        assert_eq!(d["items"][0], "Calculer.");
        assert!(set(&mut d, "/items/9", "x", "indice").is_err());
    }

    #[test]
    fn changer_de_type_garde_le_texte() {
        let mut d = doc();
        let p = "/sections/0/blocks/0";
        assert!(set(&mut d, &format!("{p}/type"), "questions", "type").unwrap());
        let b = d.pointer(p).unwrap();
        assert_eq!((&b["type"], &b["enonce"][0], &b["etapes"]), (&json!("questions"), &json!("x"), &json!([])));
        assert!(b.get("body").is_none());
        set(&mut d, &format!("{p}/type"), "cadre", "type").unwrap();
        assert_eq!(d.pointer(p).unwrap()["body"][0], "x");
        assert!(!set(&mut d, &format!("{p}/type"), "cadre", "type").unwrap());
        assert!(set(&mut d, &format!("{p}/type"), "autre", "type").is_err());
    }

    #[test]
    fn figure_inventory() {
        let f = figures(&doc());
        let got: Vec<(&str, &str, &str)> = f.iter().map(|s| (s.ptr.as_str(), s.kind.as_str(), s.target.as_str())).collect();
        assert_eq!(got, vec![
            ("/accueil/figure", "tikz", "hero"),
            ("/sections/0/blocks/0/body/1", "media", "p.png"),
            ("/sections/0/blocks/1/enonce/0/items/0", "tikz", "u"),
            ("/sections/0/blocks/1/enonce/0/items/1", "media", "v.png"),
        ]);
        assert_eq!(f[2].at, Some((0, 1)));
    }
}
