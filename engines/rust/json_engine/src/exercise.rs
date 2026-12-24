//! Intelligence structurelle des exercices, nettoyage des titres techniques,
//! fusion CRDT de progression et calcul de maîtrise (`json_engine::exercise`).

use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

use crate::helpers::norm_text;

const ROMAN_PARTS: &[&str] = &["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];

const TECH_PREFIXES: &[&str] = &[
    "ex-", "ex_", "exo-", "exo_", "exercice-", "exercice_", "exercise-", "exercise_",
    "fiche-", "fiche_", "rev-", "rev_", "quiz-", "quiz_", "prob-", "prob_",
    "exam-", "exam_", "ch-", "ch_", "chap-", "chap_", "q-", "q_", "sq-", "sq_",
    "doc-", "doc_", "file-", "file_", "item-", "item_",
];

pub const OVERRIDE_TOMBSTONE_TTL_MS: u64 = 30 * 24 * 3600 * 1000;

#[inline]
pub fn is_forbidden_key(k: &str) -> bool {
    matches!(k, "__proto__" | "constructor" | "prototype")
}

pub fn sanitize_str(raw: &str, max_chars: usize) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|&c| (c as u32) >= 0x20 && c != '\u{007f}')
        .collect();
    cleaned.trim().chars().take(max_chars).collect()
}

fn sanitize_by_diff(v: Option<&Value>) -> Option<Value> {
    let obj = v?.as_object()?;
    let mut out = Map::new();
    for k in ["f", "m", "d"] {
        let Some(arr) = obj.get(k).and_then(Value::as_array) else { continue };
        if arr.len() != 2 {
            continue;
        }
        let total = val_u64(arr.get(1)).min(1000);
        let ok = val_u64(arr.get(0)).min(total);
        out.insert(k.to_string(), json!([ok, total]));
    }
    if out.is_empty() { None } else { Some(Value::Object(out)) }
}

/// Réponses par certitude : `[[justes, posées] × 3]` (au hasard, en hésitant, sans hésiter).
fn sanitize_certitudes(v: Option<&Value>) -> Option<Value> {
    let arr = v?.as_array().filter(|a| a.len() == 3)?;
    let net: Vec<[u64; 2]> = arr
        .iter()
        .map(|n| {
            let total = val_u64(n.get(1)).min(1000);
            [val_u64(n.get(0)).min(total), total]
        })
        .collect();
    net.iter().any(|n| n[1] > 0).then(|| json!(net))
}

fn sanitize_quiz_history_entry(item: &Value) -> Option<Value> {
    let h = item.as_object()?;
    let mut entry = Map::new();
    entry.insert("at".into(), json!(val_u64(h.get("at"))));
    entry.insert("score".into(), json!(val_u64(h.get("score"))));
    entry.insert("total".into(), json!(val_u64(h.get("total"))));
    entry.insert("pct".into(), json!(val_u64(h.get("pct")).min(100)));
    entry.insert("durationSec".into(), json!(val_u64(h.get("durationSec"))));
    if let Some(q) = h.get("quiz").and_then(Value::as_str) {
        let s = sanitize_str(q, 120);
        if !s.is_empty() {
            entry.insert("quiz".into(), json!(s));
        }
    }
    if let Some(qid) = h.get("quizId").and_then(Value::as_str) {
        let s = sanitize_str(qid, 120);
        if !s.is_empty() {
            entry.insert("quizId".into(), json!(s));
        }
    }
    if let Some(bd) = sanitize_by_diff(h.get("byDiff")) {
        entry.insert("byDiff".into(), bd);
    }
    if let Some(cal) = sanitize_certitudes(h.get("cal")) {
        entry.insert("cal".into(), cal);
    }
    let hints = val_u64(h.get("hints"));
    if hints > 0 {
        entry.insert("hints".into(), json!(hints.min(500)));
    }
    if h.get("retry").and_then(Value::as_bool) == Some(true) {
        entry.insert("retry".into(), json!(true));
    }
    Some(Value::Object(entry))
}

/// Détecte si une chaîne ressemble à un identifiant technique, un slug de fichier
/// JSON (`ex-func-rat-001`, `ex-cont-02`, `ex_01.json`) ou un libellé générique
/// redondant (`Exercice 1`).
pub fn is_technical_or_generic_title(raw: &str, id_hint: &str, path_hint: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return true;
    }

    let lower = trimmed.to_lowercase();

    // Extensions de fichiers ou chemins
    if lower.ends_with(".json")
        || lower.ends_with(".tex")
        || lower.ends_with(".md")
        || lower.ends_with(".html")
        || trimmed.contains('/')
        || trimmed.contains('\\')
    {
        return true;
    }

    // Identique à l'id technique ou au stem du fichier JSON
    let id_clean = id_hint.trim().to_lowercase();
    if !id_clean.is_empty() && lower == id_clean {
        return true;
    }
    if !path_hint.trim().is_empty() {
        let base = path_hint
            .trim()
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_lowercase();
        let stem = base.strip_suffix(".json").unwrap_or(&base);
        if !base.is_empty() && (lower == base || lower == stem) {
            return true;
        }
    }

    // Générique redondant : "Exercice 1", "Ex 2", "Ex. 03"
    if is_generic_exercise_label(&lower) {
        return true;
    }

    // Si la chaîne contient un espace, des maths ($ / \) ou des accents français,
    // il s'agit quasiment toujours d'un vrai titre humain.
    if trimmed.contains(' ') || trimmed.contains('$') || trimmed.contains('\\') {
        return false;
    }

    // Jeton unique sans espace : détecter les slugs / identifiants techniques
    if TECH_PREFIXES.iter().any(|p| lower.starts_with(p)) {
        return true;
    }

    let has_non_ascii = !trimmed.is_ascii();
    if has_non_ascii {
        return false;
    }

    let has_sep = trimmed.contains('-') || trimmed.contains('_');
    let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
    let all_slug_chars = trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.');

    // ex-func-rat-001, cont_02, func-rat-01, s1_q3
    if all_slug_chars && has_sep && (has_digit || trimmed.contains('_')) {
        return true;
    }

    // Slug entièrement minuscule composé de 3+ segments séparés par '-' (ex: "func-rat-lim")
    if all_slug_chars && trimmed == lower && trimmed.matches('-').count() >= 2 {
        return true;
    }

    // Code court alphanumérique avec chiffres uniquement (ex: "ex01", "q12", "s2b3")
    if all_slug_chars && has_digit && trimmed.len() <= 10 && trimmed == lower {
        return true;
    }

    false
}

fn is_generic_exercise_label(lower: &str) -> bool {
    let rest = if let Some(r) = lower.strip_prefix("exercice") {
        r
    } else if let Some(r) = lower.strip_prefix("exercise") {
        r
    } else if let Some(r) = lower.strip_prefix("exo") {
        r
    } else if let Some(r) = lower.strip_prefix("ex.") {
        r
    } else if let Some(r) = lower.strip_prefix("ex ") {
        r
    } else {
        return false;
    };
    let tail = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '.' || c == '-' || c == '_' || c == '#' || c == '°' || c == 'n');
    !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit())
}

/// Nettoie et valide un titre d'affichage humain ; renvoie `None` s'il s'agit
/// d'un identifiant technique, d'un nom de fichier JSON ou d'un libellé redondant.
pub fn sanitize_display_title(raw: &str, id_hint: &str, path_hint: &str) -> Option<String> {
    let trimmed = raw.trim();
    if is_technical_or_generic_title(trimmed, id_hint, path_hint) {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Normalise une difficulté (nombre 1..5 ou libellé FR/EN) en `(étoiles, libellé FR)`
/// strictement dans `{Facile, Moyen, Difficile}`.
pub fn parse_difficulty(val: Option<&Value>) -> (u32, &'static str) {
    let Some(v) = val else {
        return (0, "");
    };
    if let Some(n) = v.as_f64()
        && n.is_finite() && n > 0.0 {
            let stars = (n.round() as i64).clamp(1, 5) as u32;
            let label = match stars {
                1 | 2 => "Facile",
                3 => "Moyen",
                _ => "Difficile",
            };
            return (stars, label);
        }
    if let Some(s) = v.as_str() {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return (0, "");
        }
        if let Ok(n) = trimmed.parse::<f64>()
            && n.is_finite() && n > 0.0 {
                let stars = (n.round() as i64).clamp(1, 5) as u32;
                let label = match stars {
                    1 | 2 => "Facile",
                    3 => "Moyen",
                    _ => "Difficile",
                };
                return (stars, label);
            }
        let norm = norm_text(trimmed);
        return match norm.as_str() {
            "facile" | "easy" | "simple" | "debutant" | "base" | "abordable" => (1, "Facile"),
            "assez facile" | "accessible" => (2, "Facile"),
            "moyen" | "moyenne" | "medium" | "intermediaire" | "standard" | "correct" => (3, "Moyen"),
            "assez difficile" | "soutenu" | "avance" | "exigeant" => (4, "Difficile"),
            "difficile" | "hard" | "expert" | "concours" | "olympiade" | "olympiades" => (5, "Difficile"),
            _ => (0, ""),
        };
    }
    (0, "")
}

/// Formate un libellé de partie (`Partie I`, `Partie II` ou `Partie A`, `Partie B`).
fn format_part_label(part_num: usize, node_id: &str) -> String {
    let id_trim = node_id.trim();
    let stripped = id_trim
        .strip_prefix('p')
        .or_else(|| id_trim.strip_prefix('P'))
        .unwrap_or(id_trim);
    let is_roman = ROMAN_PARTS
        .iter()
        .any(|r| r.eq_ignore_ascii_case(stripped));
    if is_roman && part_num >= 1 && part_num <= ROMAN_PARTS.len() {
        return format!("Partie {}", ROMAN_PARTS[part_num - 1]);
    }
    let mut rest = part_num;
    let mut letters = String::new();
    while rest > 0 {
        let rem = (rest - 1) % 26;
        letters.insert(0, (b'A' + rem as u8) as char);
        rest = (rest - 1) / 26;
    }
    if letters.is_empty() {
        format!("Partie {part_num}")
    } else {
        format!("Partie {letters}")
    }
}

/// Opération `sanitize-title` : vérifie et nettoie un titre d'affichage côté Rust.
pub fn op_sanitize_title(req: &Value) -> Value {
    let title = req.get("title").and_then(Value::as_str).unwrap_or("");
    let id_hint = req.get("id").and_then(Value::as_str).unwrap_or("");
    let path_hint = req.get("path").and_then(Value::as_str).unwrap_or("");
    let sanitized = sanitize_display_title(title, id_hint, path_hint);
    let is_technical = sanitized.is_none() && !title.trim().is_empty();
    json!({
        "ok": true,
        "engine": "json",
        "title": sanitized.unwrap_or_default(),
        "isTechnical": is_technical,
    })
}

/// Opération `exercise-outline` : numérotation canonique, métadonnées sûres
/// (sans jamais fuiter d'identifiant technique JSON) et estimation cognitive.
pub fn op_exercise_outline(doc: &Value, req: &Value) -> Value {
    let id = doc.get("id").and_then(Value::as_str).unwrap_or("");
    let path_hint = req.get("path").and_then(Value::as_str).unwrap_or("");
    let raw_topic = doc.get("topic").and_then(Value::as_str).unwrap_or("");
    let display_topic = sanitize_display_title(raw_topic, id, path_hint);
    let is_technical_topic = display_topic.is_none() && !raw_topic.trim().is_empty();

    let (diff_stars, diff_label) = parse_difficulty(doc.get("difficulty"));

    let mut nodes_out: Vec<Value> = Vec::new();
    let mut part = 0usize;
    let mut question_num = 0usize;
    let mut sub_question_total = 0usize;
    let mut hint_count = 0usize;
    let mut correction_count = 0usize;

    if let Some(questions) = doc.get("questions").and_then(Value::as_array) {
        for (index, node) in questions.iter().enumerate() {
            let raw_type = node
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_lowercase();

            if raw_type == "partie" || raw_type == "header" {
                part += 1;
                let node_id = node.get("id").and_then(Value::as_str).unwrap_or("");
                let label = format_part_label(part, node_id);
                nodes_out.push(json!({
                    "index": index,
                    "kind": "part",
                    "part": part,
                    "partLabel": label,
                    "question": 0,
                    "subCount": 0,
                }));
                continue;
            }

            if raw_type == "text" {
                nodes_out.push(json!({
                    "index": index,
                    "kind": "text",
                    "part": part,
                    "partLabel": "",
                    "question": 0,
                    "subCount": 0,
                }));
                continue;
            }

            let subs = node.get("subQuestions").and_then(Value::as_array);
            let sub_len = subs.map(|a| a.len()).unwrap_or(0);
            let has_text = node
                .get("content")
                .and_then(Value::as_str)
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false);
            let has_media = node.get("media").map(|m| !m.is_null()).unwrap_or(false);

            if sub_len == 0 && !has_text && !has_media {
                nodes_out.push(json!({
                    "index": index,
                    "kind": "empty",
                    "part": part,
                    "partLabel": "",
                    "question": 0,
                    "subCount": 0,
                }));
                continue;
            }

            question_num += 1;
            let mut q_hints = 0usize;
            let mut q_corrs = 0usize;
            if let Some(sub_arr) = subs {
                if !sub_arr.is_empty() {
                    sub_question_total += sub_arr.len();
                    for sq in sub_arr {
                        if sq.get("hint").and_then(Value::as_str).map(|s| !s.trim().is_empty()).unwrap_or(false) {
                            q_hints += 1;
                        }
                        if sq.get("correction").and_then(Value::as_str).map(|s| !s.trim().is_empty()).unwrap_or(false) {
                            q_corrs += 1;
                        }
                    }
                } else {
                    sub_question_total += 1;
                }
            } else {
                sub_question_total += 1;
                if node.get("hint").and_then(Value::as_str).map(|s| !s.trim().is_empty()).unwrap_or(false) {
                    q_hints += 1;
                }
                if node.get("correction").and_then(Value::as_str).map(|s| !s.trim().is_empty()).unwrap_or(false) {
                    q_corrs += 1;
                }
            }

            hint_count += q_hints;
            correction_count += q_corrs;

            nodes_out.push(json!({
                "index": index,
                "kind": "question",
                "part": part,
                "partLabel": "",
                "question": question_num,
                "subCount": sub_len.max(1),
                "hasHint": q_hints > 0,
                "hasCorrection": q_corrs > 0,
            }));
        }
    }

    let has_context = doc
        .get("context")
        .and_then(Value::as_str)
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let has_media = doc.get("media").map(|m| !m.is_null()).unwrap_or(false);
    let requires_redaction = doc
        .get("requiresRedaction")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    // Estimation cognitive de durée (minutes)
    let diff_factor: f64 = match diff_stars {
        1 => 0.85,
        2 => 1.0,
        3 => 1.2,
        4 => 1.45,
        5 => 1.75,
        _ => 1.1,
    };
    let base_min = (sub_question_total.max(question_num).max(1) as f64) * 3.0
        + if has_context { 2.0 } else { 0.0 }
        + if requires_redaction { 2.0 } else { 0.0 };
    let estimated_minutes = (base_min * diff_factor).round().max(3.0) as u32;

    json!({
        "ok": true,
        "engine": "json",
        "displayTopic": display_topic.unwrap_or_default(),
        "isTechnicalTopic": is_technical_topic,
        "difficultyStars": diff_stars,
        "difficultyLabel": diff_label,
        "partCount": part,
        "questionCount": question_num,
        "subQuestionCount": sub_question_total,
        "hintCount": hint_count,
        "correctionCount": correction_count,
        "hasContext": has_context,
        "hasMedia": has_media,
        "estimatedMinutes": estimated_minutes,
        "nodes": nodes_out,
    })
}

/* ── Fusion CRDT déterministe sans perte pour les 4 namespaces de progression ─ */

fn val_f64(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(0.0)
}

fn val_u64(v: Option<&Value>) -> u64 {
    v.and_then(Value::as_u64).unwrap_or(0)
}

fn val_bool(v: Option<&Value>) -> bool {
    v.and_then(Value::as_bool).unwrap_or(false)
}

fn merge_string_sets(a: Option<&Value>, b: Option<&Value>) -> Value {
    let mut set: BTreeSet<String> = BTreeSet::new();
    for src in [a, b].into_iter().flatten() {
        if let Some(arr) = src.as_array() {
            for item in arr {
                if let Some(s) = item.as_str() {
                    set.insert(s.to_string());
                } else if let Some(n) = item.as_i64() {
                    set.insert(n.to_string());
                }
            }
        }
    }
    Value::Array(set.into_iter().map(Value::String).collect())
}

/// Union par clé de deux tables d'ensembles `{ clé: [ids] }` (questions réussies
/// ou manquées par fichier de quiz) : monotone, commutative, idempotente.
fn merge_id_set_maps(a: Option<&Value>, b: Option<&Value>) -> Option<Value> {
    let (am, bm) = (a.and_then(Value::as_object), b.and_then(Value::as_object));
    if am.is_none() && bm.is_none() {
        return None;
    }
    let mut out = Map::new();
    for m in [am, bm].into_iter().flatten() {
        for (k, v) in m {
            let key = sanitize_str(k, 120);
            if is_forbidden_key(k) || key.is_empty() || !v.is_array() {
                continue;
            }
            let merged = merge_string_sets(out.get(&key), Some(v));
            out.insert(key, merged);
        }
    }
    if out.is_empty() { None } else { Some(Value::Object(out)) }
}

/// Union de deux listes d'entrées datées, dédupliquées par `key` et triées par
/// `key`, bornée aux `cap` plus récentes. Pour une même clé, `pick` choisit l'entrée.
fn merge_dated_lists(
    a: Option<&Value>,
    b: Option<&Value>,
    key: &str,
    cap: usize,
    pick: fn(&Value, &Value) -> Value,
) -> Option<Value> {
    let (aa, ba) = (a.and_then(Value::as_array), b.and_then(Value::as_array));
    if aa.is_none() && ba.is_none() {
        return None;
    }
    let mut by: BTreeMap<u64, Value> = BTreeMap::new();
    for arr in [aa, ba].into_iter().flatten() {
        for it in arr.iter().filter(|v| v.is_object()) {
            let k = val_u64(it.get(key));
            let next = match by.get(&k) {
                Some(prev) => pick(prev, it),
                // Normalisée même seule : la fusion reste idempotente.
                None => pick(it, it),
            };
            by.insert(k, next);
        }
    }
    let mut list: Vec<Value> = by.into_values().collect();
    if list.len() > cap {
        list.drain(0..list.len() - cap);
    }
    Some(Value::Array(list))
}

/// Même auto-évaluation vue de deux appareils : la plus complète l'emporte.
fn pick_eval_entry(a: &Value, b: &Value) -> Value {
    if canonical_len(b) > canonical_len(a) { b.clone() } else { a.clone() }
}

fn canonical_len(v: &Value) -> usize {
    v.as_object().map(|m| m.len()).unwrap_or(0)
}

/// Même séance d'épreuve vue de deux appareils : union des exercices évalués,
/// bornes et indices maximaux.
fn pick_session(a: &Value, b: &Value) -> Value {
    let mut out = a.clone();
    let evals = merge_string_sets(a.get("evals"), b.get("evals"));
    out["evals"] = evals;
    for f in ["end", "sec", "hints"] {
        out[f] = json!(val_u64(a.get(f)).max(val_u64(b.get(f))));
    }
    for f in ["all", "theme"] {
        if val_bool(a.get(f)) || val_bool(b.get(f)) {
            out[f] = json!(true);
        }
    }
    out
}

fn merge_revision(local: &Map<String, Value>, remote: &Map<String, Value>) -> Value {
    let mut out = Map::new();
    for (k, v) in local {
        if !is_forbidden_key(k) && v.is_object() {
            out.insert(k.clone(), v.clone());
        }
    }
    for (ch_key, r_val) in remote {
        if is_forbidden_key(ch_key) {
            continue;
        }
        let Some(r_obj) = r_val.as_object() else { continue };
        let empty_obj = Map::new();
        let l_obj = out.get(ch_key).and_then(Value::as_object).unwrap_or(&empty_obj);

        let mut merged = l_obj.clone();
        for (k, v) in r_obj {
            if !is_forbidden_key(k) {
                merged.insert(k.clone(), v.clone());
            }
        }

        // Max monotone des pourcentages par fiche (borné à 100)
        let mut sheets = Map::new();
        for src in [l_obj.get("sheets"), r_obj.get("sheets")].into_iter().flatten() {
            if let Some(s_obj) = src.as_object() {
                for (sid, r_pct) in s_obj {
                    if is_forbidden_key(sid) {
                        continue;
                    }
                    let prev = val_f64(sheets.get(sid));
                    let next = val_f64(Some(r_pct));
                    let clamped = (prev.max(next).round().clamp(0.0, 100.0)) as u64;
                    sheets.insert(sid.clone(), json!(clamped));
                }
            }
        }
        merged.insert("sheets".to_string(), Value::Object(sheets));

        // Union ensembliste des blancs révélés (supporte format bool-map {id: true} ET tableau [id])
        let mut blanks = Map::new();
        if let Some(lb) = l_obj.get("blanks").and_then(Value::as_object) {
            for (k, v) in lb {
                if !is_forbidden_key(k) {
                    blanks.insert(k.clone(), v.clone());
                }
            }
        }
        if let Some(r_blanks) = r_obj.get("blanks").and_then(Value::as_object) {
            for (sid, r_val) in r_blanks {
                if is_forbidden_key(sid) {
                    continue;
                }
                if r_val.is_array() || blanks.get(sid).map(Value::is_array).unwrap_or(false) {
                    let union = merge_string_sets(blanks.get(sid), Some(r_val));
                    blanks.insert(sid.clone(), union);
                } else if r_val.as_bool() == Some(true) {
                    blanks.insert(sid.clone(), json!(true));
                }
            }
        }
        if !blanks.is_empty() || l_obj.contains_key("blanks") || r_obj.contains_key("blanks") {
            merged.insert("blanks".to_string(), Value::Object(blanks));
        }

        // Fusion CRDT monotone des signaux pédagogiques par fiche
        let mut signals = l_obj
            .get("signals")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if let Some(r_signals) = r_obj.get("signals").and_then(Value::as_object) {
            for (sid, r_sig) in r_signals {
                if is_forbidden_key(sid) {
                    continue;
                }
                let merged_sig = crate::pedagogy::merge_signals_value(signals.get(sid), Some(r_sig));
                signals.insert(sid.clone(), merged_sig);
            }
        }
        if !signals.is_empty() {
            merged.insert("signals".to_string(), Value::Object(signals));
        }

        let last_at = val_u64(l_obj.get("lastActiveAt")).max(val_u64(r_obj.get("lastActiveAt")));
        merged.insert("lastActiveAt".to_string(), json!(last_at));

        out.insert(ch_key.clone(), Value::Object(merged));
    }
    Value::Object(out)
}

fn merge_quiz_chapter(l_obj: &Map<String, Value>, r_obj: &Map<String, Value>) -> Value {
    let mut merged = l_obj.clone();
    for (k, v) in r_obj {
        if !is_forbidden_key(k) {
            merged.insert(k.clone(), v.clone());
        }
    }

    // Union dédupliquée & triée chronologiquement de l'historique des tentatives (cap 20)
    let mut seen = BTreeSet::new();
    let mut history: Vec<Value> = Vec::new();
    for src in [l_obj.get("history"), r_obj.get("history")].into_iter().flatten() {
        if let Some(arr) = src.as_array() {
            for item in arr {
                let Some(clean) = sanitize_quiz_history_entry(item) else { continue };
                let qid = clean
                    .get("quizId")
                    .or_else(|| clean.get("quiz"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let at = val_u64(clean.get("at"));
                let score = val_u64(clean.get("score"));
                let total = val_u64(clean.get("total"));
                let pct = val_u64(clean.get("pct"));
                let key = format!("{qid}:{at}:{score}:{total}:{pct}");
                if seen.insert(key) {
                    history.push(clean);
                }
            }
        }
    }
    history.sort_by_key(|h| val_u64(h.get("at")));
    if history.len() > 20 {
        history.drain(0..history.len() - 20);
    }

    let answered_pct = val_u64(l_obj.get("answeredPct"))
        .max(val_u64(r_obj.get("answeredPct")))
        .min(100);
    let is_submitted = val_bool(l_obj.get("isSubmitted"))
        || val_bool(r_obj.get("isSubmitted"))
        || !history.is_empty();
    let last_at = val_u64(l_obj.get("lastActiveAt")).max(val_u64(r_obj.get("lastActiveAt")));

    // Tentative en cours (reprise) : la plus récente l'emporte, et elle disparaît dès
    // qu'une tentative terminée (historique) lui est postérieure.
    let last_hist_at = history.iter().map(|h| val_u64(h.get("at"))).max().unwrap_or(0);
    let attempt = [l_obj.get("attempt"), r_obj.get("attempt")]
        .into_iter()
        .flatten()
        .filter(|a| a.is_object())
        .max_by_key(|a| val_u64(a.get("at")))
        .filter(|a| val_u64(a.get("at")) > last_hist_at)
        .cloned();
    match attempt {
        Some(a) => {
            merged.insert("attempt".to_string(), a);
        }
        None => {
            merged.remove("attempt");
        }
    }

    merged.insert("history".to_string(), Value::Array(history));
    for field in ["okIds", "koIds"] {
        match merge_id_set_maps(l_obj.get(field), r_obj.get(field)) {
            Some(v) => {
                merged.insert(field.to_string(), v);
            }
            None => {
                merged.remove(field);
            }
        }
    }
    merged.insert("answeredPct".to_string(), json!(answered_pct));
    merged.insert("isSubmitted".to_string(), json!(is_submitted));
    merged.insert("lastActiveAt".to_string(), json!(last_at));
    Value::Object(merged)
}

fn merge_quiz(local: &Map<String, Value>, remote: &Map<String, Value>) -> Value {
    let mut out = Map::new();
    let empty = Map::new();
    let mut keys: BTreeSet<&String> = BTreeSet::new();
    for k in local.keys() {
        if !is_forbidden_key(k) {
            keys.insert(k);
        }
    }
    for k in remote.keys() {
        if !is_forbidden_key(k) {
            keys.insert(k);
        }
    }
    for ch_key in keys {
        let l_obj = local.get(ch_key).and_then(Value::as_object);
        let r_obj = remote.get(ch_key).and_then(Value::as_object);
        match (l_obj, r_obj) {
            (Some(l), Some(r)) => {
                out.insert(ch_key.clone(), merge_quiz_chapter(l, r));
            }
            (Some(l), None) => {
                out.insert(ch_key.clone(), merge_quiz_chapter(l, &empty));
            }
            (None, Some(r)) => {
                out.insert(ch_key.clone(), merge_quiz_chapter(&empty, r));
            }
            (None, None) => {}
        }
    }
    Value::Object(out)
}

fn merge_exercises(local: &Map<String, Value>, remote: &Map<String, Value>) -> Value {
    let mut out = Map::new();
    let empty = Map::new();
    // Une seule copie doit avoir la même forme après une seconde fusion.
    for ch_key in local.keys().chain(remote.keys()).collect::<BTreeSet<_>>() {
        if is_forbidden_key(ch_key) { continue; }
        let left = local.get(ch_key).and_then(Value::as_object);
        let right = remote.get(ch_key).and_then(Value::as_object);
        if left.is_none() && right.is_none() { continue; }
        let l_obj = left.unwrap_or(&empty);
        let r_obj = right.unwrap_or(&empty);
        let mut merged = l_obj.clone();
        for (k, v) in r_obj {
            merged.insert(k.clone(), v.clone());
        }

        let mut ex_map = Map::new();
        let le = l_obj.get("exercises").and_then(Value::as_object).unwrap_or(&empty);
        let re = r_obj.get("exercises").and_then(Value::as_object).unwrap_or(&empty);
        for ex_id in le.keys().chain(re.keys()).collect::<BTreeSet<_>>() {
            if is_forbidden_key(ex_id) { continue; }
            let left = le.get(ex_id).and_then(Value::as_object);
            let right = re.get(ex_id).and_then(Value::as_object);
            if left.is_none() && right.is_none() { continue; }
            let l_ex_obj = left.unwrap_or(&empty);
            let r_ex_obj = right.unwrap_or(&empty);
            let l_at = val_u64(l_ex_obj.get("lastActiveAt"));
            let r_at = val_u64(r_ex_obj.get("lastActiveAt"));
            let (older, newer) = if r_at >= l_at {
                (l_ex_obj, r_ex_obj)
            } else {
                (r_ex_obj, l_ex_obj)
            };

            let mut ex_merged = older.clone();
            for (k, v) in newer {
                ex_merged.insert(k.clone(), v.clone());
            }
            // Préserve une évaluation si la version plus récente n'a fait qu'ouvrir le corrigé
            if ex_merged.get("evaluated").map(Value::is_null).unwrap_or(true)
                && let Some(ev) = older.get("evaluated")
                    && !ev.is_null() {
                        ex_merged.insert("evaluated".to_string(), ev.clone());
                    }
            let corr_viewed = val_bool(l_ex_obj.get("correctionsViewed"))
                || val_bool(r_ex_obj.get("correctionsViewed"));
            ex_merged.insert("correctionsViewed".to_string(), json!(corr_viewed));
            if let Some(h) = merge_dated_lists(l_ex_obj.get("history"), r_ex_obj.get("history"), "at", 12, pick_eval_entry) {
                ex_merged.insert("history".to_string(), h);
            }
            ex_merged.insert("lastActiveAt".to_string(), json!(l_at.max(r_at)));
            ex_map.insert(ex_id.clone(), Value::Object(ex_merged));
        }
        merged.insert("exercises".to_string(), Value::Object(ex_map));
        if let Some(ss) = merge_dated_lists(l_obj.get("sessions"), r_obj.get("sessions"), "start", 10, pick_session) {
            merged.insert("sessions".to_string(), ss);
        }
        let last_at = val_u64(l_obj.get("lastActiveAt")).max(val_u64(r_obj.get("lastActiveAt")));
        merged.insert("lastActiveAt".to_string(), json!(last_at));

        out.insert(ch_key.clone(), Value::Object(merged));
    }
    Value::Object(out)
}

fn merge_core(local: &Map<String, Value>, remote: &Map<String, Value>) -> Value {
    let mut out = local.clone();
    for (k, v) in remote {
        out.insert(k.clone(), v.clone());
    }

    // Sticky unlocks (OR logique monotone)
    let mut sticky = local
        .get("sticky")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if let Some(r_sticky) = remote.get("sticky").and_then(Value::as_object) {
        for (k, r_st) in r_sticky {
            let l_st = sticky.get(k);
            let q = val_bool(l_st.and_then(|v| v.get("quiz"))) || val_bool(r_st.get("quiz"));
            let e = val_bool(l_st.and_then(|v| v.get("exercises")))
                || val_bool(r_st.get("exercises"));
            sticky.insert(k.clone(), json!({ "quiz": q, "exercises": e }));
        }
    }
    out.insert("sticky".to_string(), Value::Object(sticky));

    // Cadre référentiel : union ensembliste par classe (masteredSkills + cadre hérité)
    for field in ["masteredSkills", "cadre"] {
        let mut skills = local
            .get(field)
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if let Some(r_skills) = remote.get(field).and_then(Value::as_object) {
            for (cls_id, r_arr) in r_skills {
                let union = merge_string_sets(skills.get(cls_id), Some(r_arr));
                skills.insert(cls_id.clone(), union);
            }
        }
        if !skills.is_empty() {
            out.insert(field.to_string(), Value::Object(skills));
        }
    }

    // Concours (max monotone par école & session)
    let mut concours = local
        .get("concours")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if let Some(r_concours) = remote.get("concours").and_then(Value::as_object) {
        for (sch_id, r_sch) in r_concours {
            let Some(r_sch_obj) = r_sch.as_object() else { continue };
            let mut l_sch_obj = concours
                .get(sch_id)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            for (k, r_rec) in r_sch_obj {
                if let Some(l_rec) = l_sch_obj.get(k) {
                    let best = val_u64(l_rec.get("bestPct")).max(val_u64(r_rec.get("bestPct")));
                    let attempts = val_u64(l_rec.get("attempts")).max(val_u64(r_rec.get("attempts")));
                    let last_at = val_u64(l_rec.get("lastAt")).max(val_u64(r_rec.get("lastAt")));
                    l_sch_obj.insert(
                        k.clone(),
                        json!({ "bestPct": best, "attempts": attempts, "lastAt": last_at }),
                    );
                } else {
                    l_sch_obj.insert(k.clone(), r_rec.clone());
                }
            }
            concours.insert(sch_id.clone(), Value::Object(l_sch_obj));
        }
    }
    out.insert("concours".to_string(), Value::Object(concours));

    Value::Object(out)
}

fn merge_profile(local: &Map<String, Value>, remote: &Map<String, Value>) -> Value {
    let mut out = Map::new();
    for (k, v) in local {
        if !is_forbidden_key(k) {
            out.insert(k.clone(), v.clone());
        }
    }
    for (k, v) in remote {
        if !is_forbidden_key(k) {
            out.insert(k.clone(), v.clone());
        }
    }
    for (field, max_len) in [
        ("firstName", 60usize),
        ("lastName", 60),
        ("school", 100),
        ("phone", 40),
        ("authProvider", 20),
        ("classId", 60),
    ] {
        let r_str = remote.get(field).and_then(Value::as_str).map(|s| sanitize_str(s, max_len));
        let l_str = local.get(field).and_then(Value::as_str).map(|s| sanitize_str(s, max_len));
        let chosen = match (r_str, l_str) {
            (Some(r), Some(l)) => {
                if !r.is_empty() {
                    Some(r)
                } else {
                    Some(l)
                }
            }
            (Some(r), None) => Some(r),
            (None, Some(l)) => Some(l),
            (None, None) => None,
        };
        if let Some(val) = chosen {
            if field != "classId" || !val.is_empty() {
                out.insert(field.to_string(), json!(val));
            }
        }
    }
    Value::Object(out)
}

pub fn is_override_tombstone(v: &Value) -> bool {
    v.get("deleted").and_then(Value::as_bool) == Some(true)
}

pub fn merge_overrides_with_ttl(
    local: &Value,
    remote: &Value,
    now_ms: u64,
    prune_tombstones: bool,
) -> Value {
    let mut out = Map::new();
    if let Some(l) = local.as_object() {
        for (k, v) in l {
            if !is_forbidden_key(k) && v.is_object() {
                out.insert(k.clone(), v.clone());
            }
        }
    }
    if let Some(r) = remote.as_object() {
        for (k, rv) in r {
            if is_forbidden_key(k) || !rv.is_object() {
                continue;
            }
            let take_remote = match out.get(k) {
                None => true,
                Some(lv) => {
                    let ls = val_u64(lv.get("publishedAt"));
                    let rs = val_u64(rv.get("publishedAt"));
                    if rs != ls {
                        rs > ls
                    } else if is_override_tombstone(rv) != is_override_tombstone(lv) {
                        is_override_tombstone(rv)
                    } else {
                        rv.to_string() > lv.to_string()
                    }
                }
            };
            if take_remote {
                out.insert(k.clone(), rv.clone());
            }
        }
    }
    if prune_tombstones {
        out.retain(|_, v| {
            if !is_override_tombstone(v) {
                return true;
            }
            let stamp = val_u64(v.get("publishedAt"));
            now_ms.saturating_sub(stamp) <= OVERRIDE_TOMBSTONE_TTL_MS
        });
    }
    Value::Object(out)
}

/// Opération `merge-overrides` : fusion CRDT par chemin + tombstones 30j des publications Studio.
pub fn op_merge_overrides(req: &Value) -> Value {
    let local = req.get("local").unwrap_or(&Value::Null);
    let remote = req.get("remote").unwrap_or(&Value::Null);
    let now_ms = val_u64(req.get("now"));
    let prune = req
        .get("pruneTombstones")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let merged = merge_overrides_with_ttl(local, remote, now_ms, prune);
    json!({
        "ok": true,
        "engine": "json",
        "merged": merged,
    })
}

/// Construit le résumé compact d'un élève pour le tableau de bord Admin (100 % Rust).
pub fn summarize_student_record(student_id: &str, record: &Value) -> Value {
    let profile = record.get("profile").and_then(Value::as_object);
    let rev = record.get("progress-revision").and_then(Value::as_object);
    let quiz = record.get("progress-quiz").and_then(Value::as_object);
    let exos = record.get("progress-exercises").and_then(Value::as_object);
    let core = record.get("progress-core").and_then(Value::as_object);

    let mut chap_keys: BTreeSet<&String> = BTreeSet::new();
    for m in [rev, quiz, exos].into_iter().flatten() {
        for k in m.keys() {
            if !is_forbidden_key(k) {
                chap_keys.insert(k);
            }
        }
    }

    let mut blanks_count: u64 = 0;
    let mut quiz_attempts: u64 = 0;
    let mut exercises_done: u64 = 0;
    let mut last_active_at: u64 = val_u64(record.get("updatedAt"));
    let mut chapters: Vec<Value> = Vec::new();

    for k in chap_keys {
        let Some((class_id, chapter_id)) = k.split_once("::") else { continue };
        let r = rev.and_then(|m| m.get(k)).and_then(Value::as_object);
        let q = quiz.and_then(|m| m.get(k)).and_then(Value::as_object);
        let e = exos.and_then(|m| m.get(k)).and_then(Value::as_object);

        let rev_pct = r
            .and_then(|m| m.get("sheets"))
            .and_then(Value::as_object)
            .and_then(|s| s.values().map(|n| val_u64(Some(n)).min(100)).max())
            .unwrap_or(0);
        let blanks = r
            .and_then(|m| m.get("blanks"))
            .and_then(Value::as_object)
            .map(|b| b.len() as u64)
            .unwrap_or(0);
        let hist = q
            .and_then(|m| m.get("history"))
            .and_then(Value::as_array);
        let hist_len = hist.map(|a| a.len() as u64).unwrap_or(0);
        let q_best = hist.and_then(|a| {
            if a.is_empty() {
                None
            } else {
                a.iter().map(|h| val_u64(h.get("pct")).min(100)).max()
            }
        });
        let q_ans = q.map(|m| val_u64(m.get("answeredPct")).min(100)).unwrap_or(0);
        let ex_done = e
            .and_then(|m| m.get("exercises"))
            .and_then(Value::as_object)
            .map(|m| {
                m.values()
                    .filter(|v| v.get("evaluated").and_then(Value::as_str).is_some())
                    .count() as u64
            })
            .unwrap_or(0);

        blanks_count += blanks;
        quiz_attempts += hist_len;
        exercises_done += ex_done;
        let r_at = r.map(|m| val_u64(m.get("lastActiveAt"))).unwrap_or(0);
        let q_at = q.map(|m| val_u64(m.get("lastActiveAt"))).unwrap_or(0);
        let e_at = e.map(|m| val_u64(m.get("lastActiveAt"))).unwrap_or(0);
        last_active_at = last_active_at.max(r_at).max(q_at).max(e_at);

        let sticky = core
            .and_then(|c| c.get("sticky"))
            .and_then(|s| s.get(k))
            .and_then(Value::as_object);
        let sticky_quiz = sticky.map(|s| val_bool(s.get("quiz"))).unwrap_or(false);
        let sticky_ex = sticky.map(|s| val_bool(s.get("exercises"))).unwrap_or(false);

        chapters.push(json!({
            "key": k,
            "classId": class_id,
            "chapterId": chapter_id,
            "revPct": rev_pct,
            "blanks": blanks,
            "quizBest": q_best,
            "quizAttempts": hist_len,
            "quizAnsweredPct": q_ans,
            "exercisesDone": ex_done,
            "stickyQuiz": sticky_quiz,
            "stickyExercises": sticky_ex,
        }));
    }
    let chapters_count = chapters.len();
    chapters.truncate(40);

    let cadre_mastered: u64 = core
        .and_then(|c| c.get("masteredSkills"))
        .and_then(Value::as_object)
        .map(|m| {
            m.values()
                .filter_map(Value::as_array)
                .map(|a| a.len() as u64)
                .sum()
        })
        .unwrap_or(0);

    let fn_s = profile
        .and_then(|p| p.get("firstName"))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 60))
        .unwrap_or_default();
    let ln_s = profile
        .and_then(|p| p.get("lastName"))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 60))
        .unwrap_or_default();
    let mut full_name = format!("{fn_s} {ln_s}").trim().to_string();
    if full_name.is_empty() {
        full_name = record
            .get("displayName")
            .filter(|v| v.as_str().is_some_and(|s| !s.is_empty()))
            .or_else(|| profile.and_then(|p| p.get("displayName")))
            .and_then(Value::as_str)
            .map(|s| sanitize_str(s, 100))
            .unwrap_or_default();
    }
    let email = record
        .get("email")
        .filter(|v| v.as_str().is_some_and(|s| !s.is_empty()))
        .or_else(|| profile.and_then(|p| p.get("email")))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 160))
        .unwrap_or_default();
    let phone = record
        .get("phone")
        .filter(|v| v.as_str().is_some_and(|s| !s.is_empty()))
        .or_else(|| profile.and_then(|p| p.get("phone")))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 40))
        .unwrap_or_default();
    let photo_url = record
        .get("photoURL")
        .filter(|v| v.as_str().is_some_and(|s| !s.is_empty()))
        .or_else(|| profile.and_then(|p| p.get("photoURL")))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 512))
        .unwrap_or_default();
    let auth_provider = if !phone.is_empty() {
        "phone"
    } else if !email.is_empty() {
        "google"
    } else {
        "local"
    };
    let name = if !full_name.is_empty() {
        full_name
    } else if !phone.is_empty() {
        phone.clone()
    } else if !email.is_empty() {
        email.split('@').next().unwrap_or("Élève").to_string()
    } else {
        let tail: String = student_id
            .chars()
            .rev()
            .take(5)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("Élève {tail}")
    };
    let class_id = profile
        .and_then(|p| p.get("classId"))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 60))
        .unwrap_or_default();
    let school = profile
        .and_then(|p| p.get("school"))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 100))
        .unwrap_or_default();

    json!({
        "studentId": student_id,
        "name": name,
        "email": email,
        "phone": phone,
        "photoURL": photo_url,
        "authProvider": auth_provider,
        "classId": class_id,
        "school": school,
        "chaptersCount": chapters_count,
        "blanksCount": blanks_count,
        "quizAttempts": quiz_attempts,
        "exercisesDone": exercises_done,
        "cadreMastered": cadre_mastered,
        "lastActiveAt": last_active_at,
        "chapters": chapters,
    })
}

/// Extrait le capteur temps réel d'un élève sur un chapitre piloté (100 % Rust).
pub fn extract_chapter_sensor_slice(
    student_id: &str,
    rec: &Value,
    class_id: &str,
    chapter_id: &str,
) -> Value {
    let key = format!("{class_id}::{chapter_id}");
    let profile = rec.get("profile").and_then(Value::as_object);
    let r = rec
        .get("progress-revision")
        .and_then(|m| m.get(&key))
        .and_then(Value::as_object);
    let q = rec
        .get("progress-quiz")
        .and_then(|m| m.get(&key))
        .and_then(Value::as_object);
    let e = rec
        .get("progress-exercises")
        .and_then(|m| m.get(&key))
        .and_then(Value::as_object);

    let rev_pct = r
        .and_then(|m| m.get("sheets"))
        .and_then(Value::as_object)
        .and_then(|s| s.values().map(|n| val_u64(Some(n)).min(100)).max())
        .unwrap_or(0);
    let hist = q.and_then(|m| m.get("history")).and_then(Value::as_array);
    let quiz_attempts = hist.map(|a| a.len() as u64).unwrap_or(0);
    let quiz_best = hist.and_then(|a| {
        if a.is_empty() {
            None
        } else {
            a.iter().map(|h| val_u64(h.get("pct")).min(100)).max()
        }
    });
    let quiz_answered_pct = q.map(|m| val_u64(m.get("answeredPct")).min(100)).unwrap_or(0);
    let ex_obj = e
        .and_then(|m| m.get("exercises"))
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let exercises_done = ex_obj
        .values()
        .filter(|v| v.get("evaluated").and_then(Value::as_str).is_some())
        .count() as u64;

    let r_at = r.map(|m| val_u64(m.get("lastActiveAt"))).unwrap_or(0);
    let q_at = q.map(|m| val_u64(m.get("lastActiveAt"))).unwrap_or(0);
    let e_at = e.map(|m| val_u64(m.get("lastActiveAt"))).unwrap_or(0);
    let chapter_last_active = r_at.max(q_at).max(e_at);
    let has_chapter_progress = r.is_some() || q.is_some() || e.is_some();
    let last_active_at = if chapter_last_active > 0 {
        chapter_last_active
    } else if has_chapter_progress {
        val_u64(rec.get("updatedAt"))
    } else {
        0
    };

    let fn_s = profile
        .and_then(|p| p.get("firstName"))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 60))
        .unwrap_or_default();
    let ln_s = profile
        .and_then(|p| p.get("lastName"))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 60))
        .unwrap_or_default();
    let mut full_name = format!("{fn_s} {ln_s}").trim().to_string();
    if full_name.is_empty() {
        full_name = rec
            .get("displayName")
            .and_then(Value::as_str)
            .map(|s| sanitize_str(s, 100))
            .unwrap_or_default();
    }
    let phone = rec
        .get("phone")
        .or_else(|| profile.and_then(|p| p.get("phone")))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 40))
        .unwrap_or_default();
    let email = rec
        .get("email")
        .or_else(|| profile.and_then(|p| p.get("email")))
        .and_then(Value::as_str)
        .map(|s| sanitize_str(s, 160))
        .unwrap_or_default();
    if full_name.is_empty() {
        full_name = if !phone.is_empty() {
            phone.clone()
        } else if !email.is_empty() {
            email.clone()
        } else {
            sanitize_str(student_id, 80)
        };
    }
    let auth_provider = rec
        .get("authProvider")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if !phone.is_empty() {
                "phone"
            } else if !email.is_empty() {
                "google"
            } else {
                "local"
            }
        });

    json!({
        "studentId": student_id,
        "name": full_name,
        "phone": phone,
        "email": email,
        "authProvider": auth_provider,
        "revPct": rev_pct,
        "quizBest": quiz_best,
        "quizAttempts": quiz_attempts,
        "quizAnsweredPct": quiz_answered_pct,
        "exercises": Value::Object(ex_obj),
        "exercisesDone": exercises_done,
        "lastActiveAt": last_active_at,
    })
}

/// Opération `merge-progress` : fusion CRDT sans perte d'un namespace élève.
pub fn op_merge_progress(req: &Value) -> Value {
    let ns = req.get("namespace").and_then(Value::as_str).unwrap_or("");
    let empty = Map::new();
    let map = |key: &str| req.get(key).and_then(Value::as_object).unwrap_or(&empty);
    match merge_progress(ns, map("local"), map("remote")) {
        Some(merged) => json!({
            "ok": true,
            "engine": "json",
            "namespace": ns,
            "merged": merged,
        }),
        None => json!({
            "ok": false,
            "error": format!("namespace de progression inconnu « {ns} »")
        }),
    }
}

/// Fusion CRDT directe d'un namespace élève, sans copier les deux états (`None` : inconnu).
pub fn merge_progress(ns: &str, local: &Map<String, Value>, remote: &Map<String, Value>) -> Option<Value> {
    let merged = match ns {
        "progress-revision" => merge_revision(local, remote),
        "progress-quiz" => merge_quiz(local, remote),
        "progress-exercises" => merge_exercises(local, remote),
        "progress-core" => merge_core(local, remote),
        "profile" => merge_profile(local, remote),
        _ => return None,
    };
    Some(json!(merged))
}

/// Opération `chapter-mastery` : calcul pondéré de maîtrise & recommandation adaptative.
pub fn op_chapter_mastery(req: &Value) -> Value {
    let has_rev = val_bool(req.get("hasRevision"));
    let has_quiz = val_bool(req.get("hasQuiz"));
    let ex_total = val_u64(req.get("exerciseTotal"));

    let rev_pct = val_f64(req.get("revPct")).clamp(0.0, 100.0);
    let quiz_best = val_f64(req.get("quizBestPct")).clamp(0.0, 100.0);
    let quiz_answered = val_f64(req.get("quizAnsweredPct")).clamp(0.0, 100.0);
    let quiz_submitted = val_bool(req.get("quizSubmitted"));

    let mut ex_done = 0u64;
    let mut ex_hard = 0u64;
    let mut ex_quality_sum = 0.0f64;

    if let Some(ex_map) = req.get("exercises").and_then(Value::as_object) {
        for rec in ex_map.values() {
            if let Some(ev) = rec.get("evaluated").and_then(Value::as_str) {
                ex_done += 1;
                match ev {
                    "easy" => ex_quality_sum += 100.0,
                    "medium" => ex_quality_sum += 82.0,
                    "hard" => {
                        ex_quality_sum += 55.0;
                        ex_hard += 1;
                    }
                    _ => ex_quality_sum += 75.0,
                }
            }
        }
    }

    let mut weight_sum = 0.0;
    let mut score_sum = 0.0;
    if has_rev {
        weight_sum += 0.30;
        score_sum += 0.30 * rev_pct;
    }
    if has_quiz {
        weight_sum += 0.30;
        let q_eff = if quiz_submitted {
            quiz_best
        } else {
            quiz_answered * 0.6
        };
        score_sum += 0.30 * q_eff;
    }
    if ex_total > 0 {
        weight_sum += 0.40;
        let completion = ((ex_done as f64) / (ex_total as f64)).min(1.0);
        let quality = if ex_done > 0 {
            ex_quality_sum / (ex_done as f64)
        } else {
            0.0
        };
        score_sum += 0.40 * (completion * quality);
    }

    let mastery = if weight_sum > 0.0 {
        (score_sum / weight_sum).round().clamp(0.0, 100.0) as u32
    } else {
        0
    };

    let level = match mastery {
        0..=24 => "debutant",
        25..=59 => "en_cours",
        60..=84 => "solide",
        _ => "maitrise",
    };

    let is_ar = req.get("lang").and_then(Value::as_str) == Some("ar");
    let blanks_worked = val_u64(req.get("blanksWorked"));
    let blanks_total = val_u64(req.get("blanksTotal"));
    let days_idle = val_f64(req.get("daysSinceLastActive")).max(0.0);

    // Modèle de rétention d'Ebbinghaus (demi-vie adaptée au niveau de maîtrise)
    let half_life_days = match mastery {
        0..=39 => 4.0,
        40..=69 => 9.0,
        70..=89 => 18.0,
        _ => 35.0,
    };
    let retention_score = if mastery == 0 {
        0u32
    } else {
        let decay = (-days_idle / half_life_days).exp();
        ((mastery as f64) * decay).round().clamp(0.0, 100.0) as u32
    };
    let retention_risk = if mastery >= 50 && days_idle >= 7.0 && retention_score + 18 < mastery {
        "high"
    } else if mastery >= 35 && days_idle >= 4.0 && retention_score + 8 < mastery {
        "medium"
    } else {
        "low"
    };
    let priority_score = ((100.0 - retention_score as f64) * 0.65
        + (ex_hard as f64 * 12.0).min(30.0)
        + if retention_risk == "high" { 18.0 } else if retention_risk == "medium" { 8.0 } else { 0.0 })
        .round()
        .clamp(0.0, 100.0) as u32;

    let (next_action, recommendation): (&str, String) = if retention_risk == "high" && has_quiz {
        (
            "spaced_review",
            if is_ar {
                "مراجعة سريعة لتثبيت الذاكرة بعد فترة انقطاع".to_string()
            } else {
                "Révision éclair recommandée pour consolider la mémorisation".to_string()
            },
        )
    } else if has_rev && rev_pct < 60.0 {
        if blanks_total > 0 && blanks_worked < blanks_total {
            (
                "revision",
                if is_ar {
                    format!("إتمام خانات الاسترجاع في الملخص ({blanks_worked}/{blanks_total})")
                } else {
                    format!("Travailler les blancs de la fiche ({blanks_worked}/{blanks_total})")
                },
            )
        } else {
            (
                "revision",
                if is_ar { "مواصلة قراءة ملخص الدرس".to_string() } else { "Poursuivre la fiche de révision".to_string() },
            )
        }
    } else if has_quiz && val_u64(req.get("quizAttemptDone")) > 0 && val_u64(req.get("quizAttemptDone")) < val_u64(req.get("quizAttemptTotal")) {
        let (d, t) = (val_u64(req.get("quizAttemptDone")), val_u64(req.get("quizAttemptTotal")));
        (
            "quiz",
            if is_ar { format!("استئناف الاختبار من حيث توقفت ({d}/{t})") } else { format!("Reprendre le quiz là où tu t’es arrêté ({d}/{t})") },
        )
    } else if has_quiz && (!quiz_submitted || quiz_best < 70.0) {
        (
            "quiz",
            if is_ar { "تثبيت المكتسبات عبر الاختبار التفاعلي".to_string() } else { "Consolider les acquis avec le quiz".to_string() },
        )
    } else if ex_total > 0 && ex_done < ex_total {
        (
            "exercises",
            if is_ar { "مواصلة سلسلة التمارين".to_string() } else { "Continuer la série d'exercices".to_string() },
        )
    } else if ex_hard > 0 {
        (
            "review_hard",
            if is_ar { "إعادة التمارين المصنفة صعبة".to_string() } else { "Retravailler les exercices jugés difficiles".to_string() },
        )
    } else if has_rev && blanks_total > 0 && blanks_worked * 5 < blanks_total * 4 {
        (
            "revision",
            if is_ar {
                format!("ترسيخ الدرس بإتمام خانات الاسترجاع ({blanks_worked}/{blanks_total})")
            } else {
                format!("Ancrer le cours en complétant les blancs ({blanks_worked}/{blanks_total})")
            },
        )
    } else {
        (
            "complete",
            if is_ar {
                "فصل متقن — جاهز للامتحانات الوطنية".to_string()
            } else {
                "Chapitre maîtrisé — prêt pour les annales".to_string()
            },
        )
    };

    json!({
        "ok": true,
        "engine": "json",
        "masteryScore": mastery,
        "retentionScore": retention_score,
        "retentionRisk": retention_risk,
        "priorityScore": priority_score,
        "level": level,
        "exercisesDone": ex_done,
        "exercisesHard": ex_hard,
        "nextAction": next_action,
        "recommendation": recommendation,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn merge(ns: &str, a: &Value, b: &Value) -> Value {
        op_merge_progress(&json!({ "namespace": ns, "local": a, "remote": b }))["merged"].clone()
    }

    #[test]
    fn reward_data_merges_are_unions_and_commutative() {
        let a = json!({ "c::a": { "answeredPct": 100, "okIds": { "quiz": ["q1", "q2"] },
            "history": [{ "at": 10, "score": 2, "total": 3, "pct": 66, "quiz": "quiz", "byDiff": { "f": [1, 1] }, "hints": 1 }] } });
        let b = json!({ "c::a": { "answeredPct": 100, "okIds": { "quiz": ["q3"], "diag": ["q1"] },
            "history": [{ "at": 20, "score": 1, "total": 1, "pct": 100, "retry": true }] } });
        let ab = merge("progress-quiz", &a, &b);
        assert_eq!(ab["c::a"]["okIds"], merge("progress-quiz", &b, &a)["c::a"]["okIds"]);
        assert_eq!(ab["c::a"]["okIds"]["quiz"], json!(["q1", "q2", "q3"]));
        assert_eq!(ab["c::a"]["okIds"]["diag"], json!(["q1"]));
        assert_eq!(merge("progress-quiz", &ab, &ab)["c::a"]["okIds"], ab["c::a"]["okIds"]);
        let h = ab["c::a"]["history"].as_array().unwrap();
        assert_eq!(h[0]["byDiff"], json!({ "f": [1, 1] }));
        assert_eq!(h[1]["retry"], true);

        let ea = json!({ "c::x": { "exercises": { "e1": { "evaluated": "hard", "lastActiveAt": 100, "history": [{ "at": 100, "ev": "hard" }] } },
            "sessions": [{ "start": 5, "end": 50, "sec": 40, "evals": ["e1"], "hints": 0 }] } });
        let eb = json!({ "c::x": { "exercises": { "e1": { "evaluated": "easy", "lastActiveAt": 900, "history": [{ "at": 900, "ev": "easy" }] } },
            "sessions": [{ "start": 5, "end": 90, "sec": 80, "evals": ["e2"], "hints": 2 }, { "start": 200, "end": 260, "sec": 50, "evals": [] }] } });
        let m1 = merge("progress-exercises", &ea, &eb);
        let m2 = merge("progress-exercises", &eb, &ea);
        assert_eq!(m1["c::x"]["exercises"]["e1"]["history"], m2["c::x"]["exercises"]["e1"]["history"]);
        assert_eq!(m1["c::x"]["exercises"]["e1"]["history"].as_array().unwrap().len(), 2);
        assert_eq!(m1["c::x"]["exercises"]["e1"]["evaluated"], "easy");
        let s = m1["c::x"]["sessions"].as_array().unwrap();
        assert_eq!(s.len(), 2, "{s:?}");
        assert_eq!(m1["c::x"]["sessions"], m2["c::x"]["sessions"]);
        assert_eq!(merge("progress-exercises", &m1, &m1)["c::x"]["sessions"], m1["c::x"]["sessions"]);
    }

    #[test]
    fn quiz_merge_keeps_latest_attempt_until_a_finished_one_follows() {
        let local = json!({ "c::a": { "answeredPct": 30, "attempt": { "at": 100, "answered": 3, "n": 10 } } });
        let remote = json!({ "c::a": { "answeredPct": 50, "attempt": { "at": 200, "answered": 5, "n": 10 } } });
        let m = op_merge_progress(&json!({ "namespace": "progress-quiz", "local": local, "remote": remote }));
        assert_eq!(m["merged"]["c::a"]["attempt"]["answered"], 5);
        let m2 = op_merge_progress(&json!({ "namespace": "progress-quiz", "local": remote, "remote": local }));
        assert_eq!(m2["merged"]["c::a"]["attempt"]["answered"], 5);
        // Une tentative terminée plus récente efface la reprise.
        let done = json!({ "c::a": { "answeredPct": 100, "history": [{ "at": 300, "score": 8, "total": 10, "pct": 80 }] } });
        let m3 = op_merge_progress(&json!({ "namespace": "progress-quiz", "local": remote, "remote": done }));
        assert!(m3["merged"]["c::a"].get("attempt").is_none());
    }

    #[test]
    fn rejects_raw_json_ids_and_preserves_human_topics() {
        assert_eq!(sanitize_display_title("ex-func-rat-001", "ex-func-rat-001", ""), None);
        assert_eq!(sanitize_display_title("ex-cont-02", "", ""), None);
        assert_eq!(sanitize_display_title("ex_cont_03.json", "", ""), None);
        assert_eq!(sanitize_display_title("Exercice 2", "", ""), None);
        assert_eq!(sanitize_display_title("func-rat-lim", "", ""), None);
        assert_eq!(
            sanitize_display_title("Analyse - Fonctions", "ex-func-rat-001", "data/c/ch/exercises/ex_cont_01.json"),
            Some("Analyse - Fonctions".to_string())
        );
        assert_eq!(
            sanitize_display_title("Analyse", "ex-cont-02", ""),
            Some("Analyse".to_string())
        );
        assert_eq!(
            sanitize_display_title("Étude de $f(x) = e^x - x$", "ex_01", ""),
            Some("Étude de $f(x) = e^x - x$".to_string())
        );
    }

    #[test]
    fn builds_complete_exercise_outline_with_roman_and_alpha_parts() {
        let doc = json!({
            "id": "ex-exp-01",
            "topic": "Fonction auxiliaire et asymptotes",
            "difficulty": "difficile",
            "context": "Soit $g$ définie sur $\\mathbb{R}$.",
            "questions": [
                { "id": "pI", "type": "header", "content": "Étude de $g$" },
                { "id": "q1", "content": "Calculer $g(0)$.", "hint": "Remplacer $x$ par $0$." },
                { "id": "empty", "content": "   " },
                { "id": "note", "type": "text", "content": "On admet la suite." },
                { "id": "pII", "type": "partie", "content": "Étude de $f$" },
                { "id": "q2", "content": "Limites", "subQuestions": [
                    { "id": "a", "content": "En $+\\infty$", "correction": "$+\\infty$" },
                    { "id": "b", "content": "En $-\\infty$", "hint": "Factoriser", "correction": "$0$" }
                ]}
            ]
        });
        let out = op_exercise_outline(&doc, &json!({}));
        assert_eq!(out["ok"], true);
        assert_eq!(out["displayTopic"], "Fonction auxiliaire et asymptotes");
        assert_eq!(out["difficultyStars"], 5);
        assert_eq!(out["difficultyLabel"], "Difficile");
        assert_eq!(out["partCount"], 2);
        assert_eq!(out["questionCount"], 2);
        assert_eq!(out["subQuestionCount"], 3);
        assert_eq!(out["hintCount"], 2);
        assert_eq!(out["correctionCount"], 2);
        assert_eq!(out["nodes"][0]["partLabel"], "Partie I");
        assert_eq!(out["nodes"][4]["partLabel"], "Partie II");
        assert_eq!(out["nodes"][5]["question"], 2);
    }

    #[test]
    fn merges_progress_losslessly_across_devices() {
        let local = json!({
            "2bac::cont": {
                "sheets": { "f1": 40, "f2": 80 },
                "blanks": { "f1": ["b1", "b2"] },
                "lastActiveAt": 100
            }
        });
        let remote = json!({
            "2bac::cont": {
                "sheets": { "f1": 90, "f2": 30 },
                "blanks": { "f1": ["b2", "b3"] },
                "lastActiveAt": 250
            }
        });
        let res = op_merge_progress(&json!({
            "namespace": "progress-revision",
            "local": local,
            "remote": remote
        }));
        assert_eq!(res["ok"], true);
        assert_eq!(res["merged"]["2bac::cont"]["sheets"]["f1"], 90);
        assert_eq!(res["merged"]["2bac::cont"]["sheets"]["f2"], 80);
        assert_eq!(res["merged"]["2bac::cont"]["blanks"]["f1"].as_array().unwrap().len(), 3);
        assert_eq!(res["merged"]["2bac::cont"]["lastActiveAt"], 250);

        // Boolean-map blanks (format natif du store élève) sont fusionnés sans perte
        let rev_map_merge = op_merge_progress(&json!({
            "namespace": "progress-revision",
            "local": { "2bac::lim": { "sheets": { "f1": 50 }, "blanks": { "b1": true }, "lastActiveAt": 10 } },
            "remote": { "2bac::lim": { "sheets": { "f1": 70 }, "blanks": { "b2": true }, "lastActiveAt": 20 } }
        }));
        assert_eq!(rev_map_merge["merged"]["2bac::lim"]["blanks"]["b1"], true);
        assert_eq!(rev_map_merge["merged"]["2bac::lim"]["blanks"]["b2"], true);

        // Fusion CRDT idempotente des signaux pédagogiques (préserve blanksTotal sans faux diff)
        let sig_state = json!({
            "2bac::lim": {
                "sheets": { "f1": 18 },
                "signals": {
                    "f1": {
                        "scrollPct": 25,
                        "activeSec": 10,
                        "openedBlocks": [3],
                        "focusBlocks": [],
                        "visitedSections": [0],
                        "blankQuality": {},
                        "manualDone": false,
                        "blanksTotal": 14
                    }
                },
                "lastActiveAt": 1000
            }
        });
        let sig_merge = op_merge_progress(&json!({
            "namespace": "progress-revision",
            "local": sig_state,
            "remote": sig_state
        }));
        assert_eq!(sig_merge["merged"], sig_state, "merging identical revision signals must be idempotent");

        // masteredSkills (Cadre référentiel) fusionné par union ensembliste sans écrasement
        let core_merge = op_merge_progress(&json!({
            "namespace": "progress-core",
            "local": { "masteredSkills": { "2eme-bac-sc-math": ["sk-1", "sk-2"] } },
            "remote": { "masteredSkills": { "2eme-bac-sc-math": ["sk-2", "sk-3"] } }
        }));
        let ms = core_merge["merged"]["masteredSkills"]["2eme-bac-sc-math"].as_array().unwrap();
        assert_eq!(ms.len(), 3);
    }

    #[test]
    fn computes_weighted_chapter_mastery_and_recommendation() {
        let res = op_chapter_mastery(&json!({
            "hasRevision": true,
            "hasQuiz": true,
            "exerciseTotal": 4,
            "revPct": 100,
            "quizSubmitted": true,
            "quizBestPct": 85,
            "exercises": {
                "e1": { "evaluated": "easy" },
                "e2": { "evaluated": "hard" }
            }
        }));
        assert_eq!(res["ok"], true);
        assert_eq!(res["exercisesDone"], 2);
        assert_eq!(res["exercisesHard"], 1);
        assert_eq!(res["nextAction"], "exercises");
        assert!(res["masteryScore"].as_u64().unwrap() >= 65);
        assert_eq!(res["retentionRisk"], "low");

        // Rétention d'Ebbinghaus + recommandation bilingue arabe après 15 jours d'inactivité
        let decayed = op_chapter_mastery(&json!({
            "lang": "ar",
            "hasRevision": true,
            "hasQuiz": true,
            "exerciseTotal": 2,
            "revPct": 90,
            "quizSubmitted": true,
            "quizBestPct": 75,
            "daysSinceLastActive": 15,
            "exercises": {
                "e1": { "evaluated": "medium" },
                "e2": { "evaluated": "medium" }
            }
        }));
        assert_eq!(decayed["retentionRisk"], "high");
        assert_eq!(decayed["nextAction"], "spaced_review");
        assert!(decayed["recommendation"].as_str().unwrap().contains("مراجعة"));
        assert!(decayed["priorityScore"].as_u64().unwrap() >= 50);
    }
}
