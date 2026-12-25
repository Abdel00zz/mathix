//! `json_engine` — moteur JSON modulaire de mathPlus (Vhtml / Rust → WASM32).
//!
//! Architecture découpée :
//! - [`abi`]         : passerelle C WASM sans `static mut`.
//! - [`helpers`]     : validation de champs, comptage math, normalisation et `excerpt` UTF-8 sûr.
//! - [`schemas`]     : validation des 5 schémas (`manifest`, `class`, `exercise`, `quiz`, `revision`).
//! - [`index_stats`] : indexation structurelle et agrégation statistique.
//! - [`account`]     : comptes élèves (numéro, inscription, session, messages).
//! - [`catalogue`]   : listes d'une classe (manifestes, problèmes) reprises de ses fichiers.
//! - [`studio`]      : détection de type, audit qualité, diff structuré et formatage Studio Admin.

pub mod account;
pub mod catalogue;
pub mod domain;
pub mod exercise;
pub mod express;
pub mod express_edit;
pub mod express_types;
pub mod helpers;
pub mod index_stats;
pub mod nudge;
pub mod pedagogy;
pub mod portfolio;
pub mod retention;
pub mod routing;
pub mod schemas;
pub mod studio;

#[cfg(all(target_arch = "wasm32", feature = "wasm-entry"))]
pub use wasm_abi::{alloc, dealloc, out_free, out_len, out_ptr};

use serde_json::{json, Value};

pub const VERSION: &str = "json_engine 1.11.0 (rust backend crdt + studio + exercise-intelligence + routing + domain + pedagogy-brain + admin-portfolio + lexique-validation)";

#[cfg(all(target_arch = "wasm32", feature = "wasm-entry"))]
#[unsafe(no_mangle)]
/// # Safety
/// `ptr`/`len` décrivent le tampon d'entrée écrit par l'hôte après `alloc(len)`.
pub unsafe extern "C" fn process(ptr: *const u8, len: u32) {
    // SAFETY: contrat de l'ABI hôte (voir wasm_abi::input_bytes).
    let input = unsafe { wasm_abi::input_bytes(ptr, len) };
    let text = String::from_utf8_lossy(input);
    let out = dispatch(&text);
    wasm_abi::write_output(out.into_bytes());
}

/// Point d'entrée JSON unique (`{"op": ..., "json": ...}`).
pub fn dispatch(input: &str) -> String {
    let mut parsed: Value = match serde_json::from_str(input) {
        Ok(v) => v,
        Err(e) => return json!({ "ok": false, "error": format!("entrée JSON invalide : {e}") }).to_string(),
    };
    let op_owned = parsed.get("op").and_then(Value::as_str).unwrap_or("").to_owned();
    let op = op_owned.as_str();
    match op {
        "info" => return json!({ "ok": true, "engine": "json", "version": VERSION }).to_string(),
        "studio-slugify" => return studio::op_studio_slugify(&parsed).to_string(),
        "studio-next-number" => return studio::op_studio_next_number(&parsed).to_string(),
        "studio-parse-import" => return studio::op_studio_parse_import(&parsed).to_string(),
        "sanitize-title" => return exercise::op_sanitize_title(&parsed).to_string(),
        "merge-signals" => return json!({
            "ok": true,
            "engine": "json",
            "merged": pedagogy::merge_signals_value(parsed.get("local"), parsed.get("remote")),
        }).to_string(),
        _ if op.starts_with("account-") => return account::op_account(op, &parsed).to_string(),
        "merge-progress" => return exercise::op_merge_progress(&parsed).to_string(),
        "merge-overrides" => return exercise::op_merge_overrides(&parsed).to_string(),
        "summarize-student" => {
            let sid = parsed.get("studentId").and_then(Value::as_str).unwrap_or("");
            let rec = parsed.get("record").unwrap_or(&Value::Null);
            return json!({
                "ok": true,
                "engine": "json",
                "summary": exercise::summarize_student_record(sid, rec),
            })
            .to_string();
        }
        "chapter-mastery" => return exercise::op_chapter_mastery(&parsed).to_string(),
        "resolve-parent-route" => return routing::op_resolve_parent_route(&parsed).to_string(),
        "resolve-cold-start" => return routing::op_resolve_cold_start(&parsed).to_string(),
        "build-student-href" => return routing::op_build_student_href(&parsed).to_string(),
        "route-depth" => return routing::op_route_depth(&parsed).to_string(),
        "classify-transition" => return routing::op_classify_transition(&parsed).to_string(),
        "problem-strip-prefix" => return domain::op_problem_strip_prefix(&parsed).to_string(),
        "problem-meta" => return domain::op_problem_meta(&parsed).to_string(),
        "problem-themes" => return domain::op_problem_themes(&parsed).to_string(),
        "catalogue" => return catalogue::op_catalogue(&parsed).to_string(),
        "chapter-pct" => return domain::op_chapter_pct(&parsed).to_string(),
        "revision-brain" => return pedagogy::op_revision_brain(&parsed).to_string(),
        "inspect-image" => return domain::op_inspect_image(&parsed).to_string(),
        "student-portfolio" => return portfolio::op_student_portfolio(&parsed).to_string(),
        "class-pilotage-sensors" => return portfolio::op_class_pilotage_sensors(&parsed).to_string(),
        "unify-admin-users" => return portfolio::op_unify_admin_users(&parsed).to_string(),
        "retention-plan" => return retention::op_retention_plan(&parsed).to_string(),
        _ => {}
    }

    // Le document est sorti de la requête (aucune copie profonde) : seules les
    // opérations ci-dessous le lisent, et aucune ne relit `parsed["json"]`.
    let doc: Value = match parsed.get_mut("json").map(Value::take) {
        Some(Value::String(s)) => match serde_json::from_str(&s) {
            Ok(v) => v,
            Err(e) => return json!({ "ok": false, "error": format!("JSON du contenu invalide : {e}") }).to_string(),
        },
        Some(v @ Value::Object(_)) => v,
        _ => return json!({ "ok": false, "error": "champ « json » manquant" }).to_string(),
    };
    let name = parsed.get("name").and_then(Value::as_str).unwrap_or("(sans nom)");

    let res = match op {
        "validate-manifest" => schemas::v_manifest(&doc, name),
        "validate-class" => schemas::v_class(&doc, name),
        "validate-exercise" => schemas::v_exercise(&doc, name),
        "validate-quiz" => schemas::v_quiz(&doc, name),
        "validate-revision" => schemas::v_revision(&doc, name),
        "index" => index_stats::op_index(&doc, name),
        "stats" => index_stats::op_stats(&doc, name),
        "studio-detect" => studio::op_studio_detect(&doc, name),
        "studio-audit" => studio::op_studio_audit(&doc, name),
        "studio-diff" => studio::op_studio_diff(&parsed, &doc),
        "studio-format" => studio::op_studio_format(&doc),
        "studio-rename-doc" => studio::op_studio_rename_doc(&parsed, &doc),
        "exercise-outline" => exercise::op_exercise_outline(&doc, &parsed),
        _ => json!({ "ok": false, "error": format!("opération inconnue « {op} »") }),
    };
    res.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_and_norm_keep_one_char_per_char() {
        assert_eq!(helpers::norm_text("Équation DÉRIVÉE çà"), "equation derivee ca");
        assert_eq!(helpers::norm_text("Cœur"), "cour");
        assert_eq!(helpers::norm_text("plain ASCII"), "plain ascii");
        let s = "Ïlôt Ñandú œuvre";
        assert_eq!(helpers::norm_text(s).chars().count(), s.chars().count());
    }

    #[test]
    fn count_inline_ignores_escaped_dollars_and_display() {
        assert_eq!(helpers::count_inline(r"prix 5\$ et $x$ puis $$y$$ et $z$"), 2);
        assert_eq!(helpers::count_inline("$a$ $b$"), 2);
    }

    #[test]
    fn div_round_is_safe() {
        assert_eq!(helpers::div_round(7, 2), Some(4));
        assert_eq!(helpers::div_round(5, 0), None);
        assert_eq!(helpers::div_round(u64::MAX, 4), None);
    }

    #[test]
    fn strip_problem_prefix_variants() {
        for (inp, out) in [
            ("Problème n° 12 — Étude de f", "Étude de f"),
            ("Problèmes 1.2 : Suites", "Suites"),
            ("Problème no 3 - Limites", "Limites"),
            ("Problème nombre complexe", "Problème nombre complexe"),
            ("Étude simple", "Étude simple"),
        ] {
            assert_eq!(domain::strip_problem_prefix(inp), out, "{inp}");
        }
    }

    #[test]
    fn dispatch_accepts_object_and_string_documents() {
        let a = dispatch(r#"{"op":"studio-detect","json":{"exercises":[]}}"#);
        let b = dispatch(r#"{"op":"studio-detect","json":"{\"exercises\":[]}"}"#);
        assert_eq!(a, b);
        assert!(dispatch(r#"{"op":"studio-detect"}"#).contains("manquant"));
    }

    #[test]
    fn excerpt_is_utf8_safe_on_french_accents() {
        let content = "Étude de la dérivée d'une fonction numérique continue sur l'intervalle [a, b] — équation réduite.";
        let out = helpers::excerpt(content, "derivee", 12);
        assert!(out.contains("dérivée"));
    }

    #[test]
    fn revision_validates_cela_permet_de_and_media() {
        let doc = json!({
            "header": { "title": "Dérivation" },
            "sections": [{
                "title": "Introduction",
                "blocks": [{
                    "type": "cela_permet_de",
                    "content": ["Étudier les variations", "Calculer une tangente"],
                    "media": { "src": "/images/revision/tangente-parabole.svg", "position": "right" }
                }]
            }]
        });
        let res = schemas::v_revision(&doc, "test.json");
        assert_eq!(res["valid"], true);
        assert_eq!(res["stats"]["media"], 1);
    }

    #[test]
    fn studio_audit_and_diff_work_together() {
        let orig = json!({
            "header": { "title": "Suites" },
            "sections": [{ "title": "Définitions", "blocks": [{ "type": "definition", "content": "Soit $(u_n)$ une suite $\\blank{réelle}$." }] }]
        });
        let draft = json!({
            "header": { "title": "Suites numériques" },
            "sections": [{ "title": "Définitions", "blocks": [{ "type": "definition", "content": "Soit $(u_n)$ une suite $\\blank{réelle}$." }] }]
        });
        let audit = studio::op_studio_audit(&draft, "suites.json");
        assert_eq!(audit["valid"], true);
        assert_eq!(audit["metrics"]["blanks"], 1);

        let diff = studio::op_studio_diff(&json!({ "original": orig }), &draft);
        assert_eq!(diff["changed"], true);
        assert_eq!(diff["count"], 1);
    }

    #[test]
    fn revision_validates_lexique_entries() {
        let valid_doc = json!({
            "header": { "title": "Calcul intégral" },
            "sections": [{
                "title": "Définition",
                "blocks": [{ "type": "definition", "content": "L'intégrale d'une fonction continue." }]
            }],
            "lexique": [
                { "term": "intégrale", "ar": "تكامل", "variants": ["intégrales"] },
                { "term": "continue", "ar": "متصلة" }
            ]
        });
        let ok_res = schemas::v_revision(&valid_doc, "ok.json");
        assert_eq!(ok_res["valid"], true);

        let warn_doc = json!({
            "header": { "title": "Calcul intégral" },
            "sections": [{
                "title": "Définition",
                "blocks": [{ "type": "definition", "content": "Test" }]
            }],
            "lexique": [
                { "term": "intégrale", "ar": "" },
                { "term": "integrale", "ar": "تكامل" },
                { "term": "$x^2$", "ar": "مربع" }
            ]
        });
        let warn_res = schemas::v_revision(&warn_doc, "warn.json");
        assert_eq!(warn_res["valid"], true);
        let warns = warn_res["warnings"].as_array().unwrap();
        assert!(warns.len() >= 3, "expected lexique warnings, got: {:?}", warns);

        let err_doc = json!({
            "header": { "title": "Calcul intégral" },
            "sections": [{
                "title": "Définition",
                "blocks": [{ "type": "definition", "content": "Test" }]
            }],
            "lexique": [
                { "term": "", "ar": "تكامل" },
                { "term": "borne", "ar": "حد", "variants": [123] }
            ]
        });
        let err_res = schemas::v_revision(&err_doc, "err.json");
        assert_eq!(err_res["valid"], false);
        let errs = err_res["errors"].as_array().unwrap();
        assert_eq!(errs.len(), 2, "expected 2 lexique errors, got: {:?}", errs);
    }
}

#[test]
fn shared_sync_contract() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/sync.json"
    )).unwrap();
    assert!(cases.len() >= 20);
    for case in cases {
        let response: serde_json::Value =
            serde_json::from_str(&dispatch(&case["input"].to_string())).unwrap();
        assert_eq!(response["merged"], case["expected"], "{}", case["name"]);
    }
}
