//! Indice d'une question : le bouton « ? » et sa carte, communs aux exercices et aux problèmes.
//!
//! Les deux partagent l'action `exo-toggle-hint`, l'état `ExerciseState::open_hints` et le style
//! (`.exo-idx`, `.exo-hint`, exercise.css). La carte est écrite avec la page, cachée : l'ouvrir ne
//! change que deux attributs, sans redessiner la page ni relancer ses figures.

use serde_json::{json, Value};

use crate::actions::{data_action, Action};

/// Bouton « ? », à droite de la question. `id` : celui de la carte.
pub fn bouton(id: &str, ouvert: bool) -> String {
    format!(
        r##"<button type="button" class="exo-idx" {act} data-target="{id}" aria-expanded="{ouvert}" aria-controls="{id}" title="Indice" aria-label="Indice">?</button>"##,
        act = data_action(Action::ExoToggleHint)
    )
}

/// Carte « Indice », sous la question ; `corps` est déjà du HTML.
pub fn carte(id: &str, ouvert: bool, corps: &str) -> String {
    format!(r##"<div class="exo-hint" id="{id}"{}>{corps}</div>"##, if ouvert { "" } else { " hidden" })
}

/// Effets qui montrent ou cachent la carte `id` dans la page affichée.
pub fn bascule(id: &str, ouvert: bool) -> [Value; 2] {
    let hidden = if ouvert { Value::Null } else { json!("") };
    [
        json!({ "type": "set-attr", "selector": format!(r#"[id="{id}"]"#), "attr": "hidden", "value": hidden }),
        json!({ "type": "set-attr", "selector": format!(r#".exo-idx[data-target="{id}"]"#), "attr": "aria-expanded", "value": ouvert.to_string() }),
    ]
}
