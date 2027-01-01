//! Le catalogue d'une classe, repris du contenu : ce qui se lit dans un fichier ne se recopie plus à
//! la main dans les listes. Les titres des problèmes, les figures déclarées et les nombres de
//! questions et d'exercices suivent les fichiers ; un fichier oublié ou une entrée sans fichier est
//! dit clairement. L'ordre, le thème et la difficulté restent des choix : ils s'écrivent dans la liste.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

use crate::express_types::DIFFICULTES;
use crate::routing::index_des_problemes;

type Docs = Map<String, Value>;

fn txt<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

/// Change `k` seulement si sa valeur diffère : un fichier juste n'est pas réécrit.
fn pose(o: &mut Value, k: &str, v: Value) {
    if o.get(k) != Some(&v) {
        o[k] = v;
    }
}

/// Fichier d'une figure selon sa sorte : un dessin TikZ ou une scène Manim.
const SORTES: [(&str, &str); 2] = [("tikz", ".tikz"), ("manim", ".py")];

/// Figures citées par un document, dans l'ordre : nom du fichier → légende.
fn cite(v: &Value, out: &mut Vec<(String, String)>) {
    match v {
        Value::Array(l) => l.iter().for_each(|x| cite(x, out)),
        Value::Object(o) => {
            if let Some((_, ext)) = SORTES.iter().find(|(k, _)| txt(v, "kind") == *k && !txt(v, "ref").is_empty()) {
                let nom = format!("{}{ext}", txt(v, "ref"));
                if !out.iter().any(|(r, _)| *r == nom) {
                    out.push((nom, txt(v, "legend").into()));
                }
            }
            o.values().for_each(|x| cite(x, out));
        }
        _ => {}
    }
}

/// Liste `figures` d'un manifeste : les entrées dont le fichier existe, puis les fichiers nouveaux,
/// titrés par leur légende.
fn figures(actuelles: &Value, dossier: &str, fichiers: &BTreeSet<&str>, docs: &[&Value]) -> Vec<Value> {
    let mut l: Vec<Value> = actuelles.as_array().into_iter().flatten().filter(|f| fichiers.contains(txt(f, "path"))).cloned().collect();
    let mut citees = Vec::new();
    docs.iter().for_each(|d| cite(d, &mut citees));
    let debut = format!("{dossier}/figures/");
    let seules = fichiers.iter().filter_map(|p| p.strip_prefix(debut.as_str())).map(|n| (n.to_string(), String::new()));
    for (nom, legende) in citees.into_iter().chain(seules) {
        let Some(id) = SORTES.iter().find_map(|(_, ext)| nom.strip_suffix(ext)) else { continue };
        let p = format!("{debut}{nom}");
        if fichiers.contains(p.as_str()) && !l.iter().any(|f| txt(f, "path") == p) {
            l.push(json!({ "id": id, "path": p, "title": if legende.is_empty() { id } else { &legende } }));
        }
    }
    l
}

fn problemes(index_path: &str, docs: &Docs, fichiers: &BTreeSet<&str>, erreurs: &mut Vec<String>) -> Option<Value> {
    let mut index = docs.get(index_path)?.clone();
    let dossier = index_path.trim_end_matches("/index.json");
    let themes: BTreeSet<String> = index["themes"].as_array().into_iter().flatten().map(|t| txt(t, "id").to_string()).collect();
    let mut listes = BTreeSet::new();
    let mut contenus = Vec::new();
    for p in index.get_mut("problemes").and_then(Value::as_array_mut).into_iter().flatten() {
        let path = txt(p, "path").to_string();
        let Some(d) = docs.get(&path) else {
            erreurs.push(format!("{index_path} : « {} » n'a pas de fichier ({path})", txt(p, "title")));
            continue;
        };
        if !themes.contains(txt(p, "theme")) {
            erreurs.push(format!("{path} : thème inconnu « {} »", txt(p, "theme")));
        }
        if !DIFFICULTES.iter().any(|(v, _)| *v == txt(p, "difficulty")) {
            erreurs.push(format!("{path} : difficulté inconnue « {} »", txt(p, "difficulty")));
        }
        match txt(&d["header"], "title") {
            "" => {}
            t => pose(p, "title", json!(t)),
        }
        contenus.push(d);
        listes.insert(path);
    }
    for p in fichiers.iter().filter(|p| p.strip_prefix(dossier).is_some_and(|r| r.ends_with(".json") && r[1..].find('/').is_none())) {
        if *p != index_path && !listes.contains(*p) {
            erreurs.push(format!("{p} : absent de {index_path}"));
        }
    }
    let f = figures(&index["figures"], dossier, fichiers, &contenus);
    if !f.is_empty() || index.get("figures").is_some() {
        pose(&mut index, "figures", json!(f));
    }
    Some(index)
}

/// Le cours d'un chapitre : ses fiches de révision ; s'il n'en a pas, sa première leçon animée en tient lieu.
pub fn cours(ch: &Value) -> &[Value] {
    let liste = |k: &str| ch.get(k).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    match liste("revisions") {
        [] => liste("animations").get(..1).unwrap_or_default(),
        fiches => fiches,
    }
}

/// La leçon animée qui tient lieu de cours au chapitre ; `None` s'il a une fiche.
pub fn lecon_animee(ch: &Value) -> Option<&Value> {
    let sans_fiche = ch.get("revisions").and_then(Value::as_array).is_none_or(Vec::is_empty);
    sans_fiche.then(|| cours(ch).first()).flatten()
}

fn chapitre(ch: &mut Value, docs: &Docs, fichiers: &BTreeSet<&str>, erreurs: &mut Vec<String>) -> Option<(String, Value)> {
    let path = txt(ch, "manifestPath").to_string();
    let Some(mut m) = docs.get(&path).cloned() else {
        erreurs.push(format!("chapitre « {} » : manifeste absent ({path})", txt(ch, "id")));
        return None;
    };
    let dossier = path.trim_end_matches("/manifest.json").to_string();
    let mut contenus = Vec::new();
    for famille in ["revisions", "quizzes", "exercises"] {
        for e in m[famille].as_array().into_iter().flatten() {
            match docs.get(txt(e, "path")) {
                Some(d) => contenus.push(d),
                None => erreurs.push(format!("{path} : fichier absent ({})", txt(e, "path"))),
            }
        }
        // La classe reprend les mêmes entrées ; elle peut en dire moins, jamais autre chose.
        let voie = |v: &Value| v.as_array().into_iter().flatten().map(|e| txt(e, "path").to_string()).collect::<Vec<_>>();
        if m.get(famille).is_some() && ch.get(famille).is_some() && voie(&m[famille]) != voie(&ch[famille]) {
            let neuf = m[famille].clone();
            pose(ch, famille, neuf);
        }
    }
    // Une animation : le chapitre la cite, la classe la montre ; son titre et sa durée viennent de son fichier.
    if let Some(l) = m.get("animations").and_then(Value::as_array).cloned() {
        let l: Vec<Value> = l.into_iter().filter_map(|a| {
            let Some(d) = docs.get(txt(&a, "path")) else {
                erreurs.push(format!("{path} : animation absente ({})", txt(&a, "path")));
                return None;
            };
            Some(json!({ "id": a["id"], "title": d["titre"], "path": a["path"], "duree": d["duree"], "questionsCount": d["questionsCount"] }))
        }).collect();
        pose(ch, "animations", json!(l));
    } else if let Some(o) = ch.as_object_mut() {
        o.remove("animations");
    }
    let questions = |e: &Value| docs.get(txt(e, "path")).and_then(|d| d["questions"].as_array()).map(Vec::len);
    for o in [&mut m, &mut *ch] {
        for q in o.get_mut("quizzes").and_then(Value::as_array_mut).into_iter().flatten() {
            if let Some(n) = questions(q).filter(|_| q.get("questionsCount").is_some()) {
                pose(q, "questionsCount", json!(n));
            }
        }
    }
    let premier = m["quizzes"].as_array().and_then(|l| l.first()).map_or(Some(0), questions);
    for o in [&mut m, &mut *ch] {
        if let Some(n) = premier.filter(|_| o.get("quizCount").is_some()) {
            pose(o, "quizCount", json!(n));
        }
    }
    // Sans liste d'exercices, le nombre annoncé reste celui de la classe.
    if let Some(n) = m.get("exercises").and_then(Value::as_array).map(Vec::len) {
        for (k, v) in [("exerciseCount", json!(n)), ("hasExercises", json!(n > 0))] {
            if ch.get(k).is_some() {
                pose(ch, k, v);
            }
        }
    }
    let f = figures(&m["figures"], &dossier, fichiers, &contenus);
    if !f.is_empty() || m.get("figures").is_some() {
        pose(&mut m, "figures", json!(f));
    }
    Some((path, m))
}

/// `{ classId, classe: chemin, docs: {chemin: document}, fichiers: [chemins] }` → les listes à
/// réécrire (`docs`, seulement celles qui changent) et les défauts qu'un calcul ne peut pas réparer.
pub fn op_catalogue(req: &Value) -> Value {
    let vide = Map::new();
    let docs = req["docs"].as_object().unwrap_or(&vide);
    let fichiers: BTreeSet<&str> = req["fichiers"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut erreurs = Vec::new();
    let mut neufs: BTreeMap<String, Value> = BTreeMap::new();
    let classe = txt(req, "classe");
    if let Some(mut c) = docs.get(classe).cloned() {
        for ch in c.get_mut("chapters").and_then(Value::as_array_mut).into_iter().flatten() {
            neufs.extend(chapitre(ch, docs, &fichiers, &mut erreurs));
        }
        neufs.insert(classe.into(), c);
    }
    let index = index_des_problemes(txt(req, "classId"));
    if let Some(i) = problemes(&index, docs, &fichiers, &mut erreurs) {
        neufs.insert(index, i);
    }
    neufs.retain(|p, d| docs.get(p) != Some(d));
    json!({ "ok": true, "docs": neufs, "erreurs": erreurs })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demande() -> Value {
        json!({
            "classId": "c", "classe": "data/classes/c.json",
            "docs": {
                "data/classes/c.json": { "id": "c", "chapters": [{ "id": "s", "manifestPath": "data/c/s/manifest.json", "exerciseCount": 9, "hasExercises": false, "quizCount": 1, "quizzes": [{ "id": "q", "path": "data/c/s/quiz/q.json", "questionsCount": 7 }] }] },
                "data/c/s/manifest.json": { "id": "s", "exercises": [{ "path": "data/c/s/exercises/e.json" }], "quizzes": [{ "id": "q", "path": "data/c/s/quiz/q.json" }], "figures": [{ "id": "partie", "path": "data/c/s/figures/partie.tikz", "title": "Partie" }] },
                "data/c/s/exercises/e.json": { "blocks": [{ "kind": "tikz", "ref": "neuve", "legend": "Une figure neuve" }, { "kind": "manim", "ref": "film", "legend": "Un film" }] },
                "data/c/s/quiz/q.json": { "questions": [1, 2, 3] },
                "data/c/problemes/index.json": { "themes": [{ "id": "t", "name": "T" }], "problemes": [
                    { "id": "p", "title": "Ancien titre", "theme": "t", "difficulty": "facile", "path": "data/c/problemes/p.json" },
                    { "id": "x", "title": "Perdu", "theme": "t", "difficulty": "facile", "path": "data/c/problemes/x.json" }] },
                "data/c/problemes/p.json": { "header": { "title": "Titre du problème" } }
            },
            "fichiers": ["data/c/s/figures/neuve.tikz", "data/c/s/figures/film.py", "data/c/problemes/index.json", "data/c/problemes/p.json", "data/c/problemes/oublie.json"]
        })
    }

    #[test]
    fn les_listes_suivent_les_fichiers() {
        let r = op_catalogue(&demande());
        let ch = &r["docs"]["data/classes/c.json"]["chapters"][0];
        assert_eq!((&ch["exerciseCount"], &ch["hasExercises"], &ch["quizCount"]), (&json!(1), &json!(true), &json!(3)));
        assert_eq!(ch["quizzes"][0]["questionsCount"], 3);
        let f = r["docs"]["data/c/s/manifest.json"]["figures"].as_array().unwrap();
        assert_eq!((f.len(), &f[0]["title"]), (2, &json!("Une figure neuve")), "la figure sans fichier part, la neuve entre");
        assert_eq!(f[1], json!({ "id": "film", "path": "data/c/s/figures/film.py", "title": "Un film" }));
        let i = &r["docs"]["data/c/problemes/index.json"];
        assert_eq!(i["problemes"][0]["title"], "Titre du problème");
        assert!(i.get("figures").is_none());
        let e = r["erreurs"].to_string();
        assert!(e.contains("x.json") && e.contains("oublie.json"), "{e}");
    }

    #[test]
    fn la_classe_montre_les_animations_de_ses_chapitres() {
        let mut d = demande();
        let p = "data/c/s/animations/a.json";
        d["docs"]["data/c/s/manifest.json"]["animations"] = json!([{ "id": "a", "path": p }, { "id": "b", "path": "data/c/s/animations/b.json" }]);
        d["docs"][p] = json!({ "id": "a", "titre": "Une animation", "duree": 148, "questionsCount": 9, "chapitres": [] });
        let r = op_catalogue(&d);
        let ch = &r["docs"]["data/classes/c.json"]["chapters"][0];
        assert_eq!(ch["animations"], json!([{ "id": "a", "title": "Une animation", "path": p, "duree": 148, "questionsCount": 9 }]));
        assert!(r["erreurs"].to_string().contains("animations/b.json"), "un fichier absent se dit");
        d["docs"]["data/classes/c.json"] = r["docs"]["data/classes/c.json"].clone();
        d["docs"]["data/c/s/manifest.json"].as_object_mut().unwrap().remove("animations");
        assert!(op_catalogue(&d)["docs"]["data/classes/c.json"]["chapters"][0].get("animations").is_none(), "retirée du chapitre, elle l'est de la classe");
    }

    #[test]
    fn un_catalogue_juste_ne_change_pas() {
        let mut d = demande();
        d["docs"]["data/classes/c.json"]["chapters"].as_array_mut().unwrap().push(json!({ "id": "nu", "manifestPath": "data/c/nu/manifest.json" }));
        d["docs"]["data/c/nu/manifest.json"] = json!({ "id": "nu" });
        let r = op_catalogue(&d);
        assert!(r["docs"].get("data/c/nu/manifest.json").is_none(), "rien n'est ajouté à un manifeste nu");
        for (p, v) in r["docs"].as_object().unwrap() {
            d["docs"][p] = v.clone();
        }
        assert_eq!(op_catalogue(&d)["docs"], json!({}));
    }
}
