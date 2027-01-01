//! Adresses courtes de l'espace élève : `#/<classe>/<chapitre>/<contenu>`.
//!
//! À l'intérieur, une page est désignée par son fichier (`#/eleve/c/revision/ch/data/…/f.json`).
//! L'élève, lui, lit et partage `#/c/ch/fiche`. La traduction se fait ici, aux deux portes de
//! l'application : l'adresse reçue (`App::destination`) et tout ce qui sort vers la page
//! (`App::adresses_courtes`). Les vues n'ont rien à savoir.
//!
//! | Page | Adresse |
//! |---|---|
//! | classe, rubrique | `#/c`, `#/c/examens` |
//! | cours | `#/c/ch/fiche`, `#/c/ch/fiche-2`, `#/c/ch/lecon` |
//! | quiz, exercices | `#/c/ch/quiz`, `#/c/ch/exercices/3` |
//! | sujet, problème | `#/c/examens/2023-normale`, `#/c/problemes/boite` |
//! | concours | `#/c/concours/ensa/simulation/2024` |
//!
//! Une adresse courte ne remplace la longue que si elle ramène exactement à la même page. Les
//! anciennes adresses restent lues ; une fiche retirée du chapitre mène au cours du chapitre.

use std::cell::RefCell;
use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::router::{parse_route, Route};
use crate::App;

const LONGUE: &str = "#/eleve";
/// Premiers mots qui ne sont pas une classe.
const RESERVES: &[&str] = &["eleve", "connexion", "login", "inscription", "register"];
const RUBRIQUES: &[&str] = &["examens", "problemes", "olympiades", "concours"];

/// Ce que dit une adresse courte.
#[derive(Debug, PartialEq)]
pub(crate) enum Lecture {
    Page(Route),
    /// La page dépend d'une liste qui n'est pas encore chargée.
    Attend { class_id: String, doc: String },
}

/// Où mène une adresse reçue, courte ou ancienne.
pub(crate) enum Destination {
    /// `approchee` : la page demandée n'est pas dans la liste connue, celle-ci la remplace.
    Page { hash: String, approchee: bool },
    Attend { class_id: String, doc: String },
}

/// Listes de classe et manifestes lus pendant une traduction, une seule fois chacun.
pub(crate) struct Listes<'a> {
    lire: Box<dyn Fn(&str) -> Option<Value> + 'a>,
    vues: RefCell<BTreeMap<String, Option<Value>>>,
}

impl<'a> Listes<'a> {
    pub(crate) fn new(lire: impl Fn(&str) -> Option<Value> + 'a) -> Self {
        Self { lire: Box::new(lire), vues: RefCell::default() }
    }

    fn avec<T>(&self, doc: &str, f: impl FnOnce(&Value) -> T) -> Option<T> {
        let mut vues = self.vues.borrow_mut();
        vues.entry(doc.to_string()).or_insert_with(|| (self.lire)(doc)).as_ref().map(f)
    }

    /// Chemins d'une famille du chapitre, dans l'ordre affiché. `None` : liste pas encore là.
    fn chemins(&self, class_doc: &str, ch: &str, famille: &str) -> Option<Vec<String>> {
        self.avec(class_doc, |d| {
            let chap = d["chapters"].as_array().and_then(|a| a.iter().find(|c| c["id"] == ch));
            chap.map(|c| chemins(&c[famille])).unwrap_or_default()
        })
    }
}

fn chemins(liste: &Value) -> Vec<String> {
    liste.as_array().into_iter().flatten().filter_map(|e| e["path"].as_str().map(App::canonical_path)).collect()
}

fn manifeste(c: &str, ch: &str) -> String {
    format!("data/{c}/{ch}/manifest.json")
}

/// `fiche` pour le premier, `fiche-2` ensuite.
fn rang(mot: &str, i: usize) -> String {
    if i == 0 { mot.into() } else { format!("{mot}-{}", i + 1) }
}

fn lire_rang(seg: &str) -> (&str, usize) {
    match seg.rsplit_once('-').and_then(|(m, n)| Some((m, n.parse::<usize>().ok()?))) {
        Some((m, n)) => (m, n.saturating_sub(1)),
        None => (seg, 0),
    }
}

fn annee(s: &str) -> bool {
    s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit())
}

fn nom(path: &str, dossier: &str) -> Option<String> {
    path.strip_prefix(dossier)?.strip_suffix(".json").filter(|s| !s.is_empty() && !s.contains('/')).map(str::to_string)
}

/// `nat_2023_normale` ↔ `2023-normale`.
fn sujet_court(n: &str) -> String {
    n.strip_prefix("nat_").map_or_else(|| n.to_string(), |r| r.replace('_', "-"))
}

fn sujet_long(s: &str) -> String {
    if s.split('-').next().is_some_and(annee) { format!("nat_{}", s.replace('-', "_")) } else { s.to_string() }
}

/// `prob_base_douze` ↔ `base-douze`.
fn probleme_court(n: &str) -> String {
    n.strip_prefix("prob_").map_or_else(|| n.to_string(), |r| r.replace('_', "-"))
}

fn probleme_long(s: &str) -> String {
    if s.contains('_') { s.to_string() } else { format!("prob_{}", s.replace('-', "_")) }
}

/// Requête de l'adresse longue, gardée telle quelle pour les thèmes d'examen et de concours.
fn requete(paires: &[(&str, Option<&str>)]) -> String {
    let mots: Vec<String> = paires
        .iter()
        .filter_map(|(k, v)| v.filter(|s| !s.is_empty()).map(|s| format!("{k}={}", crate::html::url_encode(s))))
        .collect();
    if mots.is_empty() { String::new() } else { format!("?{}", mots.join("&")) }
}

fn non_vide(v: Option<String>) -> Option<String> {
    v.filter(|s| !s.is_empty())
}

/// Adresse courte d'une page, sans vérifier qu'elle y ramène.
fn composer(route: &Route, class_doc: &str, l: &Listes) -> Option<String> {
    let place = |ch: &str, famille: &str, path: &str| l.chemins(class_doc, ch, famille)?.iter().position(|p| *p == App::canonical_path(path));
    Some(match route {
        Route::RolePicker => "#/classes".into(),
        Route::Dashboard { class_id: c, tab } if tab == "cours" || tab.is_empty() => format!("#/{c}"),
        Route::Dashboard { class_id: c, tab } if RUBRIQUES.contains(&tab.as_str()) => format!("#/{c}/{tab}"),
        Route::Cadre { class_id: c } => format!("#/{c}/cadre"),
        Route::Revision { class_id: c, chapter_id, path } if chapter_id == "problemes" => {
            format!("#/{c}/problemes/{}", probleme_court(&nom(path, &format!("data/{c}/problemes/"))?))
        }
        Route::Revision { class_id: c, chapter_id: ch, path } => format!("#/{c}/{ch}/{}", rang("fiche", place(ch, "revisions", path)?)),
        Route::Animation { class_id: c, chapter_id: ch, path } => {
            let mot = if l.chemins(class_doc, ch, "revisions")?.is_empty() { "lecon" } else { "animation" };
            format!("#/{c}/{ch}/{}", rang(mot, place(ch, "animations", path)?))
        }
        Route::Quiz { class_id: c, chapter_id: ch, path } => format!("#/{c}/{ch}/{}", rang("quiz", place(ch, "quizzes", path)?)),
        Route::ExerciseList { class_id: c, chapter_id: ch } => format!("#/{c}/{ch}/exercices"),
        Route::ExerciseDetail { class_id: c, chapter_id: ch, ex_path } => {
            let p = App::canonical_path(ex_path);
            let i = l.avec(&manifeste(c, ch), |m| chemins(&m["exercises"]).iter().position(|x| *x == p))??;
            format!("#/{c}/{ch}/exercices/{}", i + 1)
        }
        Route::ExamDetail { class_id: c, path, theme, ex } => {
            let base = nom(path, &format!("data/{c}/examen/"))
                .map(|n| format!("#/{c}/examens/{}", sujet_court(&n)))
                .or_else(|| nom(path, &format!("data/{c}/olympiad/")).map(|n| format!("#/{c}/olympiades/{n}")))?;
            base + &requete(&[("theme", theme.as_deref()), ("ex", ex.as_deref())])
        }
        Route::Concours { class_id: c, school_id: s, mode, path, theme } => {
            let mode = match mode.as_str() {
                "training" => "entrainement",
                "simulation" => "simulation",
                _ => return None,
            };
            let sujet = match path.as_deref() {
                None => String::new(),
                Some(p) => {
                    let n = nom(p, &format!("data/concours/{s}/"))
                        .and_then(|n| n.strip_prefix(&format!("{s}_")).map(str::to_string))
                        .or_else(|| nom(p, &format!("data/concours/{s}/quiz/")).and_then(|n| Some(n.strip_prefix(&format!("{s}_"))?.strip_suffix("_quiz")?.to_string())))?;
                    format!("/{n}")
                }
            };
            format!("#/{c}/concours/{s}/{mode}{sujet}") + &requete(&[("theme", theme.as_deref())])
        }
        _ => return None,
    })
}

/// Page désignée par une adresse courte. `None` : ce n'en est pas une.
fn comprendre(adresse: &str, class_doc: &dyn Fn(&str) -> String, l: &Listes) -> Option<Lecture> {
    let (chemin, qs) = adresse.strip_prefix("#/")?.split_once('?').unwrap_or((adresse.strip_prefix("#/")?, ""));
    let segs: Vec<String> = chemin.split('/').filter(|s| !s.is_empty()).map(crate::html::url_decode).collect();
    let segs: Vec<&str> = segs.iter().map(String::as_str).collect();
    let c = *segs.first()?;
    if RESERVES.contains(&c) {
        return None;
    }
    let q = crate::router::parse_query(qs);
    let param = |k: &str| non_vide(q.get(k).map(|s| s.trim().to_string()));
    let cid = c.to_string();
    let page = |r: Route| Some(Lecture::Page(r));
    let classe = |tab: &str| Route::Dashboard { class_id: cid.clone(), tab: tab.into() };
    let examen = |path: String| Route::ExamDetail { class_id: cid.clone(), path, theme: param("theme"), ex: param("ex") };
    match segs[1..] {
        [] if c == "classes" => page(Route::RolePicker),
        [] => page(classe(&param("tab").unwrap_or_else(|| "cours".into()))),
        ["cadre"] => page(Route::Cadre { class_id: cid }),
        [t] if RUBRIQUES.contains(&t) => page(classe(t)),
        ["examens", s] => page(examen(format!("data/{c}/examen/{}.json", sujet_long(s)))),
        ["olympiades", s] => page(examen(format!("data/{c}/olympiad/{s}.json"))),
        ["problemes", s] => page(Route::Revision {
            class_id: cid,
            chapter_id: "problemes".into(),
            path: format!("data/{c}/problemes/{}.json", probleme_long(s)),
        }),
        ["concours", s, ref reste @ ..] => {
            let path = reste.get(1).map(|n| {
                if annee(n) { format!("data/concours/{s}/{s}_{n}.json") } else { format!("data/concours/{s}/quiz/{s}_{n}_quiz.json") }
            });
            let mode = if reste.first() == Some(&"simulation") { "simulation" } else { "training" };
            page(Route::Concours { class_id: cid, school_id: s.into(), mode: mode.into(), path, theme: param("theme") })
        }
        [ch, "exercices"] => page(Route::ExerciseList { class_id: cid, chapter_id: ch.into() }),
        [ch, "exercices", n] => {
            let doc = manifeste(c, ch);
            let Some(tous) = l.avec(&doc, |m| chemins(&m["exercises"])) else {
                return Some(Lecture::Attend { class_id: cid, doc });
            };
            let choisi = n.parse::<usize>().ok().and_then(|n| tous.into_iter().nth(n.checked_sub(1)?));
            page(match choisi {
                Some(ex_path) => Route::ExerciseDetail { class_id: cid, chapter_id: ch.into(), ex_path },
                None => Route::ExerciseList { class_id: cid, chapter_id: ch.into() },
            })
        }
        [ch, contenu] => {
            let (mot, i) = lire_rang(contenu);
            let doc = class_doc(c);
            let (Some(fiches), Some(films), Some(quiz)) =
                (l.chemins(&doc, ch, "revisions"), l.chemins(&doc, ch, "animations"), l.chemins(&doc, ch, "quizzes"))
            else {
                return Some(Lecture::Attend { class_id: cid, doc });
            };
            let (class_id, chapter_id) = (cid.clone(), ch.to_string());
            let prendre = |v: &[String]| v.get(i).or(v.first()).cloned();
            page(match mot {
                "quiz" => prendre(&quiz).map(|path| Route::Quiz { class_id, chapter_id, path }),
                "animation" if !films.is_empty() => prendre(&films).map(|path| Route::Animation { class_id, chapter_id, path }),
                "fiche" | "lecon" | "animation" => cours(&class_id, &chapter_id, prendre(&fiches), films),
                _ => None,
            }
            .unwrap_or_else(|| classe("cours")))
        }
        _ => page(classe("cours")),
    }
}

/// Le cours du chapitre : sa fiche, ou la leçon animée qui en tient lieu.
fn cours(c: &str, ch: &str, fiche: Option<String>, films: Vec<String>) -> Option<Route> {
    let (class_id, chapter_id) = (c.to_string(), ch.to_string());
    match fiche {
        Some(path) => Some(Route::Revision { class_id, chapter_id, path }),
        None => films.into_iter().next().map(|path| Route::Animation { class_id, chapter_id, path }),
    }
}

impl App {
    fn listes(&self) -> Listes<'_> {
        Listes::new(|p| self.get_doc(p))
    }

    /// Adresse courte d'une page, si elle y ramène exactement.
    pub(crate) fn adresse_courte(&self, route: &Route, l: &Listes) -> Option<String> {
        let doc = |c: &str| Self::canonical_path(&self.class_manifest_path(c));
        let classe = match route {
            Route::Revision { class_id, .. } | Route::Animation { class_id, .. } | Route::Quiz { class_id, .. } => doc(class_id),
            _ => String::new(),
        };
        let courte = composer(route, &classe, l)?;
        let Some(Lecture::Page(retour)) = comprendre(&courte, &doc, l) else { return None };
        (retour.canonical_hash() == route.canonical_hash()).then_some(courte)
    }

    /// Adresse courte reçue : sa page, ou `None` si elle est déjà dans l'ancienne forme.
    pub(crate) fn lire_adresse(&self, adresse: &str) -> Option<Lecture> {
        if self.is_admin {
            return None;
        }
        comprendre(adresse, &|c| Self::canonical_path(&self.class_manifest_path(c)), &self.listes())
    }

    /// Ce qu'il faut ouvrir pour une adresse, courte ou ancienne.
    pub(crate) fn destination(&self, adresse: &str) -> Destination {
        match self.lire_adresse(adresse) {
            Some(Lecture::Page(r)) => Destination::Page {
                approchee: self.adresse_courte(&r, &self.listes()).as_deref() != Some(adresse),
                hash: r.canonical_hash(),
            },
            Some(Lecture::Attend { class_id, doc }) => Destination::Attend { class_id, doc },
            None => {
                let cours = self.cours_a_la_place(adresse);
                Destination::Page { approchee: cours.is_some(), hash: cours.unwrap_or_else(|| adresse.to_string()) }
            }
        }
    }

    /// Met la barre d'adresse à la forme courte de la page ouverte.
    pub(crate) fn poser_adresse(&self, recue: &str, effs: &mut Vec<Value>) {
        if self.is_admin {
            return;
        }
        if let Some(courte) = self.adresse_courte(&self.current_route, &self.listes()).filter(|a| a != recue) {
            effs.push(json!({ "type": "set-hash", "hash": courte, "silent": true }));
        }
    }

    /// Une liste vient d'arriver ou d'être republiée : ouvre la page qui l'attendait. Une page
    /// déjà ouverte ne bouge que si elle n'est plus dans la liste, ou si elle remplaçait celle
    /// que l'adresse demandait. `true` si la page a changé.
    pub(crate) fn suivre_la_liste(&mut self, effs: &mut Vec<Value>) -> bool {
        let bouge = match &self.current_route {
            Route::EnAttente { doc, .. } => self.get_doc(doc).is_some(),
            r @ (Route::Revision { .. } | Route::Animation { .. } | Route::Quiz { .. }) => {
                (self.adresse_approchee || self.adresse_courte(r, &self.listes()).is_none())
                    && matches!(self.destination(&self.adresse), Destination::Page { hash, .. } if hash != self.current_hash)
            }
            _ => false,
        };
        if bouge {
            let adresse = self.adresse.clone();
            self.navigate_to(&adresse, effs, false);
        }
        bouge
    }

    /// Ancienne adresse d'une fiche ou d'une leçon retirée de son chapitre : le cours du chapitre.
    fn cours_a_la_place(&self, adresse: &str) -> Option<String> {
        if self.is_admin {
            return None;
        }
        let (Route::Revision { class_id, chapter_id, path } | Route::Animation { class_id, chapter_id, path }) = parse_route(adresse, false, None, false) else {
            return None;
        };
        let ici = Self::canonical_path(&path);
        // Le fichier d'un autre chapitre n'est pas une fiche retirée : la règle d'accès s'applique.
        if chapter_id == "problemes" || !ici.starts_with(&format!("data/{class_id}/{chapter_id}/")) {
            return None;
        }
        let l = self.listes();
        let doc = Self::canonical_path(&self.class_manifest_path(&class_id));
        let (fiches, films) = (l.chemins(&doc, &chapter_id, "revisions")?, l.chemins(&doc, &chapter_id, "animations")?);
        if fiches.contains(&ici) || films.contains(&ici) {
            return None;
        }
        cours(&class_id, &chapter_id, fiches.into_iter().next(), films).map(|r| r.canonical_hash())
    }

    /// Dernière étape avant la page : chaque lien interne prend sa forme courte. Ce qui est
    /// rangé ou envoyé au serveur n'est pas touché.
    pub(crate) fn adresses_courtes(&self, reponse: &mut Value) {
        self.traduire(reponse, &self.listes());
    }

    fn traduire(&self, v: &mut Value, l: &Listes) {
        match v {
            Value::String(s) if s.contains(LONGUE) => *s = self.traduire_texte(s, l),
            Value::Array(a) => a.iter_mut().for_each(|x| self.traduire(x, l)),
            Value::Object(m) => {
                let t = m.get("type").and_then(Value::as_str).unwrap_or("");
                if !["storage-", "cloud-", "account-", "fetch", "download"].iter().any(|p| t.starts_with(p)) {
                    m.values_mut().for_each(|x| self.traduire(x, l));
                }
            }
            _ => {}
        }
    }

    fn traduire_texte(&self, texte: &str, l: &Listes) -> String {
        let mut sortie = String::with_capacity(texte.len());
        let mut reste = texte;
        while let Some(i) = reste.find(LONGUE) {
            let (avant, suite) = reste.split_at(i);
            let fin = suite.find(|ch: char| ch.is_whitespace() || matches!(ch, '"' | '\'' | '<' | '>' | '\\')).unwrap_or(suite.len());
            let (lien, apres) = suite.split_at(fin);
            let brut = lien.replace("&amp;", "&");
            sortie.push_str(avant);
            match self.adresse_courte(&parse_route(&brut, false, None, false), l) {
                Some(courte) if brut != lien => sortie.push_str(&courte.replace('&', "&amp;")),
                Some(courte) => sortie.push_str(&courte),
                None => sortie.push_str(lien),
            }
            reste = apres;
        }
        sortie + reste
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut a = App::new();
        a.data_cache.insert("data/classes/c.json".into(), json!({ "id": "c", "chapters": [
            { "id": "s", "revisions": [{ "path": "data/c/s/revisions/a.json" }, { "path": "public/data/c/s/revisions/b.json" }],
              "quizzes": [{ "path": "data/c/s/quiz/q.json" }], "animations": [{ "path": "data/c/s/animations/f.json" }] },
            { "id": "z", "revisions": [], "animations": [{ "path": "data/c/z/animations/l.json" }] },
        ] }));
        a.data_cache.insert("data/c/s/manifest.json".into(), json!({ "exercises": [{ "path": "data/c/s/exercises/x.json" }, { "path": "data/c/s/exercises/y.json" }] }));
        a
    }

    const PAIRES: &[(&str, &str)] = &[
        ("#/eleve", "#/classes"),
        ("#/eleve/c", "#/c"),
        ("#/eleve/c?tab=examens", "#/c/examens"),
        ("#/eleve/c/cadre", "#/c/cadre"),
        ("#/eleve/c/revision/s/data/c/s/revisions/a.json", "#/c/s/fiche"),
        ("#/eleve/c/animation/s/data/c/s/animations/f.json", "#/c/s/animation"),
        ("#/eleve/c/animation/z/data/c/z/animations/l.json", "#/c/z/lecon"),
        ("#/eleve/c/quiz/s/data/c/s/quiz/q.json", "#/c/s/quiz"),
        ("#/eleve/c/exercices/s", "#/c/s/exercices"),
        ("#/eleve/c/exercices/s?ex=data%2Fc%2Fs%2Fexercises%2Fy.json", "#/c/s/exercices/2"),
        ("#/eleve/c/examen/data/c/examen/nat_2023_normale.json", "#/c/examens/2023-normale"),
        ("#/eleve/c/examen/data/c/examen/nat_2023_normale.json?theme=suites&ex=e2", "#/c/examens/2023-normale?theme=suites&ex=e2"),
        ("#/eleve/c/examen/data/c/examen/sim-2-3.json", "#/c/examens/sim-2-3"),
        ("#/eleve/c/examen/data/c/olympiad/2024.json", "#/c/olympiades/2024"),
        ("#/eleve/c/revision/problemes/data/c/problemes/prob_base_douze.json", "#/c/problemes/base-douze"),
        ("#/eleve/c/concours/ensa?mode=simulation&path=data%2Fconcours%2Fensa%2Fensa_2024.json", "#/c/concours/ensa/simulation/2024"),
        ("#/eleve/c/concours/ensa?mode=training&path=data%2Fconcours%2Fensa%2Fquiz%2Fensa_algebre_quiz.json", "#/c/concours/ensa/entrainement/algebre"),
        ("#/eleve/c/concours/ensa?mode=training&theme=analyse", "#/c/concours/ensa/entrainement?theme=analyse"),
    ];

    #[test]
    fn chaque_page_a_une_adresse_courte_qui_y_ramene() {
        let a = app();
        for (longue, courte) in PAIRES {
            let r = parse_route(longue, false, None, false);
            assert_eq!(a.adresse_courte(&r, &a.listes()).as_deref(), Some(*courte), "{longue}");
            let Some(Lecture::Page(retour)) = a.lire_adresse(courte) else { panic!("{courte}") };
            assert_eq!(retour.canonical_hash(), r.canonical_hash(), "{courte}");
        }
    }

    #[test]
    fn une_page_sans_adresse_courte_garde_la_longue() {
        let a = app();
        for h in ["#/eleve/c/revision/s/data/c/s/revisions/perdue.json", "#/eleve/c/examen/data/autre/x.json", "#/eleve/c/concours/ensa?mode=annales", "#/eleve/x/quiz/s/data/x/s/quiz/q.json"] {
            assert_eq!(a.adresse_courte(&parse_route(h, false, None, false), &a.listes()), None, "{h}");
            assert_eq!(a.traduire_texte(h, &a.listes()), h);
        }
        for h in ["", "#", "#/", "#/connexion", "#/eleve/c", "#main"] {
            assert_eq!(a.lire_adresse(h), None, "{h}");
        }
    }

    #[test]
    fn une_adresse_lue_avant_sa_liste_attend_puis_mene_au_cours() {
        let vide = App::new();
        assert_eq!(vide.lire_adresse("#/c/s/fiche"), Some(Lecture::Attend { class_id: "c".into(), doc: "data/classes/c.json".into() }));
        assert_eq!(vide.lire_adresse("#/c/s/exercices/2"), Some(Lecture::Attend { class_id: "c".into(), doc: "data/c/s/manifest.json".into() }));
        let a = app();
        let va = |h: &str| match a.lire_adresse(h) {
            Some(Lecture::Page(r)) => r.canonical_hash(),
            autre => panic!("{autre:?}"),
        };
        // La fiche du chapitre est devenue une leçon ; un rang trop grand ; un chapitre inconnu.
        assert_eq!(va("#/c/z/fiche"), "#/eleve/c/animation/z/data/c/z/animations/l.json");
        assert_eq!(va("#/c/s/lecon"), "#/eleve/c/revision/s/data/c/s/revisions/a.json");
        assert_eq!(va("#/c/s/fiche-9"), "#/eleve/c/revision/s/data/c/s/revisions/a.json");
        assert_eq!(va("#/c/s/exercices/99"), "#/eleve/c/exercices/s");
        assert_eq!(va("#/c/inconnu/fiche"), "#/eleve/c");
    }

    /// Chaque contenu publié du site a son adresse courte, et aucune ne sert deux fois.
    #[test]
    fn tous_les_contenus_du_site_ont_une_adresse_courte() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../public");
        let lire = |p: &str| -> Option<Value> { serde_json::from_str(&std::fs::read_to_string(data.join(p)).ok()?).ok() };
        let fichiers = |d: String| -> Vec<String> {
            let liste = std::fs::read_dir(data.join(&d)).into_iter().flatten().flatten();
            liste.filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".json")).map(|n| format!("{d}/{n}")).collect()
        };
        let mut a = App::new();
        let mut routes = Vec::new();
        for f in fichiers("data/classes".into()) {
            let doc = lire(&f).unwrap();
            let c = f.trim_start_matches("data/classes/").trim_end_matches(".json").to_string();
            assert!(!RESERVES.contains(&c.as_str()) && c != "classes", "classe {c}");
            for ch in doc["chapters"].as_array().into_iter().flatten() {
                let id = ch["id"].as_str().unwrap().to_string();
                assert!(id != "cadre" && !RUBRIQUES.contains(&id.as_str()), "chapitre {id}");
                let r = |p: String, k: &str| match k {
                    "revisions" => Route::Revision { class_id: c.clone(), chapter_id: id.clone(), path: p },
                    "quizzes" => Route::Quiz { class_id: c.clone(), chapter_id: id.clone(), path: p },
                    _ => Route::Animation { class_id: c.clone(), chapter_id: id.clone(), path: p },
                };
                for k in ["revisions", "quizzes", "animations"] {
                    routes.extend(chemins(&ch[k]).into_iter().map(|p| r(p, k)));
                }
                if let Some(m) = lire(&manifeste(&c, &id)) {
                    routes.extend(chemins(&m["exercises"]).into_iter().map(|ex_path| Route::ExerciseDetail { class_id: c.clone(), chapter_id: id.clone(), ex_path }));
                    a.data_cache.insert(manifeste(&c, &id), m);
                }
            }
            for path in fichiers(format!("data/{c}/examen")).into_iter().chain(fichiers(format!("data/{c}/olympiad"))) {
                if !["index.json", "manifest.json", "cadre_referentiel.json"].iter().any(|n| path.ends_with(n)) {
                    routes.push(Route::ExamDetail { class_id: c.clone(), path, theme: None, ex: None });
                }
            }
            for path in fichiers(format!("data/{c}/problemes")).into_iter().filter(|p| !p.ends_with("index.json")) {
                routes.push(Route::Revision { class_id: c.clone(), chapter_id: "problemes".into(), path });
            }
            a.data_cache.insert(f, doc);
        }
        assert!(routes.len() > 1000, "{}", routes.len());
        let l = a.listes();
        let mut vues = std::collections::BTreeSet::new();
        for r in &routes {
            let courte = a.adresse_courte(r, &l).unwrap_or_else(|| panic!("sans adresse courte : {}", r.canonical_hash()));
            assert!(!courte.contains(".json") && !courte.contains("data/"), "{courte}");
            assert!(vues.insert(courte.clone()), "deux pages pour {courte}");
        }
    }

    #[test]
    fn les_liens_de_la_page_sont_traduits_et_ce_qui_est_range_ne_l_est_pas() {
        let a = app();
        let mut r = json!({ "effects": [
            { "type": "mount", "html": r##"<a href="#/eleve/c/quiz/s/data/c/s/quiz/q.json">Quiz</a><a href='#/eleve/c/examen/data/c/examen/nat_2023_normale.json?theme=t&amp;ex=e2'>n</a><a href="#/eleve/c?tab=concours">"## },
            { "type": "storage-set", "value": "#/eleve/c" },
        ] });
        a.adresses_courtes(&mut r);
        assert_eq!(r["effects"][0]["html"], r##"<a href="#/c/s/quiz">Quiz</a><a href='#/c/examens/2023-normale?theme=t&amp;ex=e2'>n</a><a href="#/c/concours">"##);
        assert_eq!(r["effects"][1]["value"], "#/eleve/c");
    }
}
