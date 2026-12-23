//! Studio : la liste des problèmes d'une classe (`problemes/index.json`).
//!
//! Ordre, thème, difficulté et suppression se règlent ici ; le contenu d'un problème s'ouvre dans
//! l'éditeur des fiches express. Le titre vient du problème : il ne s'écrit qu'à un endroit.

use json_engine::express_types::DIFFICULTES;
use serde_json::Value;

use super::dashboard::{render_problems_view, DashboardState};
use super::studio::{render_command_bar, StudioState};
use super::studio_express::{arr_attrs, input, list_acts, select, txt};
use crate::actions::{data_action, Action};
use crate::html::{esc, esc_attr, icon};
use crate::store::Store;

fn themes(doc: &Value) -> Vec<(&str, &str)> {
    doc["themes"].as_array().into_iter().flatten().map(|t| (txt(t, "id"), txt(t, "name"))).collect()
}

pub fn render_problemes_fields(doc: &Value, st: &StudioState) -> String {
    let probs = doc["problemes"].as_array().map(Vec::as_slice).unwrap_or_default();
    let th = themes(doc);
    let lignes: String = probs
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let ptr = |k: &str| format!("/problemes/{i}/{k}");
            format!(
                r#"<div class="st-pb"><div class="st-pb__hd"><b>{n}</b><button type="button" class="st-pb__t" {ouvre} data-path="{path}" title="Ouvrir le problème">{titre}</button>{acts}</div><div class="st-grid2">{theme}{diff}</div></div>"#,
                n = i + 1,
                ouvre = data_action(Action::StudioOpen),
                path = esc_attr(txt(p, "path")),
                titre = crate::math_html::render_inline_title(txt(p, "title")),
                acts = list_acts("/problemes", i, probs.len(), "le problème", true),
                theme = select("Thème", &ptr("theme"), txt(p, "theme"), "str", &th),
                diff = select("Difficulté", &ptr("difficulty"), txt(p, "difficulty"), "str", DIFFICULTES),
            )
        })
        .collect();
    let ts: String = th
        .iter()
        .enumerate()
        .map(|(i, (id, nom))| {
            let pris = probs.iter().filter(|p| txt(p, "theme") == *id).count();
            format!(
                r#"<div class="st-el-li"><div class="st-grid2">{}{}</div>{}</div>"#,
                input(&format!("Nom ({pris} problèmes)"), &format!("/themes/{i}/name"), nom, "str", false, "Suites"),
                if pris == 0 { input("Identifiant", &format!("/themes/{i}/id"), id, "str", false, "suites") } else { String::new() },
                list_acts("/themes", i, th.len(), "le thème", pris == 0)
            )
        })
        .collect();
    format!(
        r#"<div class="st-ed-body st-xp-ed">{cmd}
  <div class="st-card"><div class="st-card__hd"><span>Problèmes ({n})</span><button type="button" class="btn sm primary" {neuf}>{plus} Nouveau problème</button></div>
    <p class="st-xp-hint">Touchez un titre pour ouvrir le problème. La suppression retire le problème de la liste des élèves, après publication.</p>
    <div class="st-pbs">{lignes}</div></div>
  <div class="st-card"><div class="st-card__hd"><span>Thèmes</span><button type="button" class="btn sm" {at}>{plus} Thème</button></div>{ts}</div>
</div>"#,
        cmd = render_command_bar(st, "", &format!("{} problèmes · {} thèmes", probs.len(), th.len())),
        n = probs.len(),
        neuf = data_action(Action::StudioNewProbModal),
        plus = icon("plus", 13, ""),
        at = arr_attrs("/themes", "add", 0, "theme"),
    )
}

/// La liste telle que l'élève la voit ; `inert` : ses liens ne quittent pas le Studio.
pub fn render_problemes_preview(doc: &Value, class_id: &str, store: &Store) -> String {
    format!(r#"<div inert>{}</div>"#, render_problems_view(class_id, Some(doc), &DashboardState::default(), store))
}

pub fn render_new_problem_modal(index: Option<&Value>) -> String {
    let opts = |l: &[(&str, &str)]| l.iter().map(|(v, n)| format!(r#"<option value="{}">{}</option>"#, esc_attr(v), esc(n))).collect::<String>();
    format!(
        r##"<form {act} style="display:grid;gap:12px">
      <label class="fld">Titre, sous forme de question<input type="text" class="inp" name="title" required placeholder="Quelle boîte contient le plus ?" autofocus /></label>
      <div class="st-grid2"><label class="fld">Thème<select name="theme">{th}</select></label><label class="fld">Difficulté<select name="difficulty">{di}</select></label></div>
      <div style="display:flex;justify-content:flex-end;gap:8px"><button type="button" class="btn sm" {non}>Annuler</button><button type="submit" class="btn primary sm">Créer le problème</button></div>
    </form>"##,
        act = data_action(Action::StudioProbCreate),
        non = data_action(Action::ModalClose),
        th = opts(&index.map(themes).unwrap_or_default()),
        di = opts(DIFFICULTES),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn la_liste_ouvre_les_problemes_et_garde_les_themes_utilises() {
        let d = json!({ "themes": [{ "id": "suites", "name": "Suites" }, { "id": "vide", "name": "Vide" }], "problemes": [{ "id": "p", "title": "Quelle boîte ?", "theme": "suites", "difficulty": "facile", "path": "data/c/problemes/prob_p.json" }] });
        let h = render_problemes_fields(&d, &StudioState::default());
        for x in [r#"data-path="data/c/problemes/prob_p.json""#, r#"data-ptr="/problemes/0/theme""#, r#"data-ptr="/problemes/0/difficulty""#, r#"data-ptr="/themes/1/id""#] {
            assert!(h.contains(x), "absent : {x}");
        }
        assert!(!h.contains(r#"data-ptr="/themes/0/id""#), "l'identifiant d'un thème utilisé ne change pas");
        assert!(render_new_problem_modal(Some(&d)).contains(r#"<option value="suites">"#));
    }
}
