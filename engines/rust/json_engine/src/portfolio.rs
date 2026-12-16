//! Moteur analytique avancé de Portfolio Élève, Progression Détaillée,
//! Comparaison de Classe, Diagnostic Pédagogique et Capteurs de Pilotage
//! (`json_engine::portfolio`).
//!
//! 100 % pur Rust (zéro dépendance externe, déterministe, compilable natif + WASM32).
//! Conçu pour alimenter la console d'administration Mathix avec des métriques
//! pédagogiques riches, des classements de cohorte et des relevés exportables.

use serde_json::{json, Value};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use crate::exercise::op_chapter_mastery;
use crate::helpers::{div_round, norm_text};

const DAY_MS: u64 = 86_400_000;

/// Nettoie une chaîne pour l'affichage (supprime les délimiteurs LaTeX `$...$` basiques
/// dans les relevés texte brut).
fn strip_math_delims(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch != '$' {
            out.push(ch);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Normalise un numéro de téléphone en chiffres bruts pour le rapprochement inter-sources.
fn phone_digits(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if let Some(rest) = digits.strip_prefix("2120") {
        format!("212{rest}")
    } else if digits.starts_with('0') && digits.len() == 10 {
        format!("212{}", &digits[1..])
    } else {
        digits
    }
}

/// Extrait le meilleur pourcentage d'un tableau d'essais quiz.
fn quiz_history_stats(history: &[Value]) -> (Option<u64>, Option<u64>, u64, u64) {
    if history.is_empty() {
        return (None, None, 0, 0);
    }
    let mut best: u64 = 0;
    let mut last: u64 = 0;
    let mut total_dur: u64 = 0;
    let mut dur_count: u64 = 0;
    for item in history {
        let pct = item.get("pct").and_then(Value::as_u64).unwrap_or(0).min(100);
        best = best.max(pct);
        last = pct;
        if let Some(d) = item.get("durationSec").and_then(Value::as_u64)
            && d > 0 {
                total_dur += d;
                dur_count += 1;
            }
    }
    let avg_dur = total_dur.checked_div(dur_count).unwrap_or(0);
    (Some(best), Some(last), total_dur, avg_dur)
}

/// Pourcentage de complétion composite d'un chapitre (moyenne pondérée des volets actifs :
/// révision, quiz, exercices).
pub fn chapter_completion_pct(
    rev_pct: u64,
    has_rev: bool,
    quiz_pct: u64,
    has_quiz: bool,
    ex_done: usize,
    ex_total: usize,
    has_ex: bool,
) -> u64 {
    let mut sum: u64 = 0;
    let mut parts: u64 = 0;
    if has_rev {
        sum += rev_pct.min(100);
        parts += 1;
    }
    if has_quiz {
        sum += quiz_pct.min(100);
        parts += 1;
    }
    if has_ex {
        let ex_pct = if let Some(p) = (ex_done.min(ex_total) * 100).checked_div(ex_total) {
            p as u64
        } else if ex_done > 0 {
            100
        } else {
            0
        };
        sum += ex_pct.min(100);
        parts += 1;
    }
    if parts == 0 {
        0
    } else {
        div_round(sum, parts).unwrap_or(0)
    }
}

/// Volets réellement présents dans un chapitre du programme et nombre d'exercices
/// qui sert de dénominateur. Règle unique pour le portfolio, la liste des comptes
/// et le classement de cohorte : un volet absent du chapitre ne compte pas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChapterScope {
    pub has_rev: bool,
    pub has_quiz: bool,
    pub has_ex: bool,
    pub ex_total: usize,
    /// Le nombre d'exercices vient du catalogue (et non d'une estimation).
    pub ex_total_known: bool,
}

/// Nombre d'exercices du catalogue d'un chapitre (`exercises` ou `exerciseCount`).
pub fn catalog_exercise_count(meta: Option<&Value>) -> Option<usize> {
    let m = meta?;
    m.get("exercises")
        .and_then(Value::as_array)
        .map(Vec::len)
        .or_else(|| m.get("exerciseCount").and_then(Value::as_u64).map(|n| n as usize))
}

pub fn chapter_scope(meta: Option<&Value>, sheet_activity: bool, quiz_activity: bool, ex_done: usize) -> ChapterScope {
    let non_empty = |k: &str| {
        meta.and_then(|m| m.get(k))
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty())
    };
    let has_rev = non_empty("revisions") || sheet_activity;
    let has_quiz = match meta {
        Some(m) => non_empty("quizzes") || m.get("quizCount").and_then(Value::as_u64).unwrap_or(0) > 0,
        None => true,
    } || quiz_activity;
    let known = catalog_exercise_count(meta);
    let (has_ex, ex_total, ex_total_known) = match known {
        Some(n) => (n > 0 || ex_done > 0, n.max(ex_done), true),
        None => {
            // Catalogue inconnu (chapitre hors manifeste) : estimation prudente.
            let has = meta
                .and_then(|m| m.get("hasExercises"))
                .and_then(Value::as_bool)
                .unwrap_or(true)
                || ex_done > 0;
            (has, if has { ex_done.max(4) } else { 0 }, false)
        }
    };
    ChapterScope { has_rev, has_quiz, has_ex, ex_total, ex_total_known }
}

/// Calcule le temps relatif lisible en français (ex. `à l'instant`, `il y a 2 h`, `il y a 4 j`).
pub fn format_relative_fr(ts_ms: u64, now_ms: u64) -> String {
    if ts_ms == 0 {
        return "Jamais".into();
    }
    if now_ms <= ts_ms {
        return "À l’instant".into();
    }
    let diff_sec = (now_ms - ts_ms) / 1000;
    if diff_sec < 60 {
        return "À l’instant".into();
    }
    let diff_min = diff_sec / 60;
    if diff_min < 60 {
        return format!("Il y a {diff_min} min");
    }
    let diff_h = diff_min / 60;
    if diff_h < 24 {
        return format!("Il y a {diff_h} h");
    }
    let diff_d = diff_h / 24;
    if diff_d == 1 {
        return "Hier".into();
    }
    if diff_d < 30 {
        return format!("Il y a {diff_d} j");
    }
    let diff_m = diff_d / 30;
    format!("Il y a {diff_m} mois")
}

/// Formate une durée en secondes en libellé compact (`45 s`, `12 min`, `1 h 25`).
pub fn format_duration_sec(sec: u64) -> String {
    if sec == 0 {
        return "—".into();
    }
    if sec < 60 {
        return format!("{sec} s");
    }
    let mins = (sec + 30) / 60;
    if mins < 60 {
        return format!("{mins} min");
    }
    let h = mins / 60;
    let rem = mins % 60;
    if rem == 0 {
        format!("{h} h")
    } else {
        format!("{h} h {rem:02}")
    }
}

/// Libellé admin de l'usage des indices pour un exercice.
fn hints_label_fr(used: Option<u64>, all: bool) -> &'static str {
    match (used, all) {
        (_, true) => "Tous les indices affichés",
        (Some(0), false) => "Sans indice",
        (Some(1), false) => "1 indice",
        (Some(_), false) => "Plusieurs indices",
        (None, false) => "",
    }
}

/// « exam-nat_2023_normale » → « Examen national 2023 — normale ».
fn exam_title_fr(ch_id: &str) -> String {
    let raw = ch_id.trim_start_matches("exam-");
    let mut words: Vec<String> = Vec::new();
    for w in raw.split(['_', '-']).filter(|w| !w.is_empty()) {
        words.push(match w {
            "nat" | "national" => "national".into(),
            "reg" | "regional" => "régional".into(),
            "normale" | "rattrapage" => format!("— {w}"),
            "sim" => "simulation".into(),
            _ => w.to_string(),
        });
    }
    if words.is_empty() {
        "Examen".into()
    } else {
        format!("Examen {}", words.join(" "))
    }
}

/// Libellé humain d'une évaluation d'exercice.
fn eval_label_fr(code: &str) -> &'static str {
    match code {
        "easy" | "facile" | "mastered" => "Maîtrisé",
        "medium" | "moyen" | "correct" | "partial" => "Moyen",
        "hard" | "difficile" | "review" => "À revoir",
        "skipped" => "Passé",
        _ => "Non traité",
    }
}

fn difficulty_label_fr(code: &str) -> &'static str {
    match code.trim().to_lowercase().as_str() {
        "facile" | "easy" | "simple" | "debutant" | "base" | "abordable" | "accessible" | "1" => "Facile",
        "moyen" | "moyenne" | "medium" | "intermediaire" | "standard" | "correct" | "2" => "Moyen",
        "difficile" | "hard" | "expert" | "soutenu" | "avance" | "exigeant" | "concours" | "olympiade" | "3" | "4" | "5" => "Difficile",
        _ => "",
    }
}

/// Plus longue série et série en cours de jours consécutifs (jours locaux triés).
fn streaks(days: &BTreeSet<u64>, today: u64) -> (u64, u64) {
    let mut best = 0u64;
    let mut run = 0u64;
    let mut prev: Option<u64> = None;
    for &d in days {
        run = if prev.is_some_and(|p| p + 1 == d) { run + 1 } else { 1 };
        best = best.max(run);
        prev = Some(d);
    }
    // Série en cours : se termine aujourd'hui ou hier.
    let mut cur = 0u64;
    let mut d = if days.contains(&today) { Some(today) } else { today.checked_sub(1).filter(|y| days.contains(y)) };
    while let Some(x) = d {
        if !days.contains(&x) {
            break;
        }
        cur += 1;
        d = x.checked_sub(1);
    }
    (cur, best)
}

/// Calcule le rang d'une valeur dans une liste décroissante (rang 1 = meilleur).
fn compute_rank(value: u64, cohort_values: &[u64]) -> usize {
    1 + cohort_values.iter().filter(|&&v| v > value).count()
}

/// Calcule moyenne (arrondie) et max d'une liste non vide.
fn avg_and_max(vals: &[u64]) -> (u64, u64) {
    if vals.is_empty() {
        return (0, 0);
    }
    let sum: u64 = vals.iter().copied().sum();
    let max = vals.iter().copied().max().unwrap_or(0);
    let avg = (sum + (vals.len() as u64) / 2) / (vals.len() as u64);
    (avg, max)
}

/// Opération `student-portfolio` :
/// Synthèse complète du portfolio d'un élève :
/// - Progression chapitre par chapitre (fiches, blancs, quiz + historique, exercices + durées, maîtrise cognitive)
/// - KPIs globaux & estimation du temps de travail
/// - Comparaison et rang dans la classe (en ignorant les comptes vides / inactifs)
/// - Diagnostic pédagogique automatique (points forts, chapitres à consolider, recommandation prioritaire)
/// - Concours & Cadre Référentiel
/// - Relevé texte prêt à copier dans le presse-papiers
/// Prochaine étape pédagogique, cohérente avec les rappels envoyés à l'élève :
/// d'abord ce qui s'oublie, puis le chapitre en cours (fiche → quiz → exercices),
/// enfin le premier chapitre non commencé.
fn next_step_for(chapters: &[Value], review_queue: &[Value]) -> Value {
    let find = |id: &str| chapters.iter().find(|c| c["chapterId"].as_str() == Some(id));
    if let Some(r) = review_queue.first() {
        let id = r["chapterId"].as_str().unwrap_or("");
        let pct = r["retentionPct"].as_u64().unwrap_or(0);
        return json!({
            "kind": "review",
            "key": find(id).and_then(|c| c["key"].as_str()).unwrap_or(""),
            "title": r["title"],
            "action": format!("Réviser : rétention estimée à {pct} %"),
        });
    }
    let programme = || {
        chapters
            .iter()
            .filter(|c| c["isExam"].as_bool() != Some(true) && c["isPrimaryClass"].as_bool() != Some(false))
    };
    for c in programme().filter(|c| c["state"].as_str() == Some("active")) {
        let rev = c["revisionPct"].as_u64().unwrap_or(0);
        let best = c["quizBestPct"].as_u64();
        let done = c["exercisesDone"].as_u64().unwrap_or(0);
        let total = c["exercisesTotal"].as_u64().unwrap_or(0);
        let known = c["exercisesTotalKnown"].as_bool().unwrap_or(false);
        let action = if c["hasRevision"].as_bool() == Some(true) && rev < 80 {
            format!("Terminer la fiche ({rev} % lue)")
        } else if c["hasQuiz"].as_bool() == Some(true) && best.is_none() {
            "Passer le quiz du chapitre".to_string()
        } else if let Some(b) = best.filter(|b| *b < 60) {
            format!("Refaire le quiz (meilleur score {b} %)")
        } else if done == 0 {
            "Commencer les exercices d’application".to_string()
        } else if known && done < total {
            format!("Poursuivre les exercices ({done}/{total})")
        } else {
            continue;
        };
        return json!({ "kind": "continue", "key": c["key"], "title": c["title"], "action": action });
    }
    if let Some(c) = programme().find(|c| c["state"].as_str() == Some("todo")) {
        return json!({ "kind": "start", "key": c["key"], "title": c["title"], "action": "Commencer le chapitre" });
    }
    if programme().next().is_some() {
        return json!({ "kind": "done", "key": "", "title": "", "action": "Programme validé : s’entraîner sur les examens" });
    }
    Value::Null
}

pub fn op_student_portfolio(req: &Value) -> Value {
    let student = req.get("student").cloned().unwrap_or_else(|| json!({}));
    let record = req.get("record").cloned().unwrap_or_else(|| json!({}));
    let class_doc = req.get("classDoc");
    let classmates = req
        .get("classmates")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let unlocked_cfg = req.get("unlockedChapters").and_then(Value::as_object);
    let now_ms = req.get("nowMs").and_then(Value::as_u64).unwrap_or(0);
    // Métadonnées des exercices chargées par l'admin (difficulté, énoncé) : id → objet.
    let ex_meta = req.get("exerciseMeta").and_then(Value::as_object);
    // Décalage horaire local (minutes à l'est d'UTC) pour les jours et heures d'étude.
    let tz_ms: i64 = req.get("tzOffsetMin").and_then(Value::as_i64).unwrap_or(60).clamp(-840, 840) * 60_000;
    let local = |at: u64| -> u64 { (at as i64 + tz_ms).max(0) as u64 };

    let profile = record
        .get("profile")
        .filter(|v| v.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}));
    let rev_map = record
        .get("progress-revision")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let quiz_map = record
        .get("progress-quiz")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let ex_map = record
        .get("progress-exercises")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let core_obj = record
        .get("progress-core")
        .filter(|v| v.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}));

    let student_id = student
        .get("id")
        .or_else(|| student.get("studentId"))
        .or_else(|| record.get("uid"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let class_id = profile
        .get("classId")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            student
                .get("classId")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
        })
        .unwrap_or("")
        .to_string();

    let first_name = profile
        .get("firstName")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let last_name = profile
        .get("lastName")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let full_from_prof = format!("{first_name} {last_name}").trim().to_string();
    let student_name = if !full_from_prof.is_empty() {
        full_from_prof
    } else {
        student
            .get("name")
            .or_else(|| record.get("displayName"))
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Élève")
            .trim()
            .to_string()
    };

    let phone = record
        .get("phone")
        .or_else(|| profile.get("phone"))
        .or_else(|| student.get("phone"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let email = record
        .get("email")
        .or_else(|| profile.get("email"))
        .or_else(|| student.get("email"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let school = profile
        .get("school")
        .or_else(|| student.get("school"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let auth_provider = record
        .get("authProvider")
        .or_else(|| student.get("authProvider"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(if !phone.is_empty() {
            "phone"
        } else if !email.is_empty() {
            "google"
        } else {
            "local"
        })
        .to_string();

    // 1. Collecte des chapitres ordonnés (manifeste de classe + chapitres hors manifeste)
    let mut chapter_order: Vec<(String, String, Option<Value>)> = Vec::new();
    let mut seen_keys: BTreeSet<String> = BTreeSet::new();

    if let Some(chs) = class_doc
        .and_then(|d| d.get("chapters"))
        .and_then(Value::as_array)
    {
        for ch in chs {
            let ch_id = ch.get("id").and_then(Value::as_str).unwrap_or("");
            if ch_id.is_empty() {
                continue;
            }
            let key = format!("{class_id}::{ch_id}");
            if seen_keys.insert(key.clone()) {
                chapter_order.push((class_id.clone(), ch_id.to_string(), Some(ch.clone())));
            }
        }
    }

    // Ajoute tous les chapitres présents dans la progression de l'élève (même d'autres classes)
    let mut extra_keys: BTreeSet<String> = BTreeSet::new();
    for map in [&rev_map, &quiz_map, &ex_map] {
        for k in map.keys() {
            if k.contains("::") && !seen_keys.contains(k) {
                extra_keys.insert(k.clone());
            }
        }
    }
    for k in extra_keys {
        if let Some((cid, chid)) = k.split_once("::") {
            seen_keys.insert(k.clone());
            chapter_order.push((cid.to_string(), chid.to_string(), None));
        }
    }

    let has_class_programme = chapter_order.iter().any(|(_, _, m)| m.is_some());

    // 2. Analyse chapitre par chapitre
    let mut chapters_out: Vec<Value> = Vec::new();
    let mut review_queue: Vec<(u64, Value)> = Vec::new();
    let mut global_completion_sum: u64 = 0;
    let mut global_completion_count: u64 = 0;
    let mut chapters_started: usize = 0;
    let mut chapters_validated: usize = 0;
    let mut rev_sum_started: u64 = 0;
    let mut rev_count_started: u64 = 0;
    let mut quiz_best_sum: u64 = 0;
    let mut quiz_best_count: u64 = 0;
    let mut total_quiz_attempts: usize = 0;
    let mut total_ex_done: usize = 0;
    let mut total_blanks_revealed: usize = 0;
    let mut total_study_sec: u64 = 0;
    // Dernière étude réelle (fiche, quiz, exercice) ≠ dernière synchronisation du compte.
    let mut last_active_at: u64 = 0;
    let last_seen_at: u64 = record.get("updatedAt").and_then(Value::as_u64).unwrap_or(0);
    let created_at: u64 = student
        .get("createdAt")
        .or_else(|| record.get("createdAt"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let mut study_days: BTreeSet<u64> = BTreeSet::new();
    let mut timeline: Vec<(u64, Value)> = Vec::new();
    let mut exams_count: usize = 0;

    let mut strengths: Vec<Value> = Vec::new();
    let mut weak_points: Vec<Value> = Vec::new();

    for (cid, ch_id, ch_meta_opt) in &chapter_order {
        let key = format!("{cid}::{ch_id}");
        let is_primary_class = class_id.is_empty() || cid == &class_id;

        // Les épreuves sont stockées sous « exam-<id> » : libellé lisible pour l'admin.
        let is_exam = ch_meta_opt.is_none() && ch_id.starts_with("exam-");
        let ch_title = ch_meta_opt
            .as_ref()
            .and_then(|m| m.get("title"))
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| if is_exam { exam_title_fr(ch_id) } else { ch_id.to_string() });

        // Revision
        let r_rec = rev_map.get(&key);
        let sheets_map = r_rec
            .and_then(|r| r.get("sheets"))
            .and_then(Value::as_object);
        let signals_map = r_rec
            .and_then(|r| r.get("signals"))
            .and_then(Value::as_object);
        let blanks_map = r_rec
            .and_then(|r| r.get("blanks"))
            .and_then(Value::as_object);

        let manifest_revs = ch_meta_opt
            .as_ref()
            .and_then(|m| m.get("revisions"))
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or_default();

        let mut sheet_rows: Vec<Value> = Vec::new();
        let mut seen_sheet_paths: BTreeSet<String> = BTreeSet::new();
        let mut max_rev_pct: u64 = 0;
        let mut blanks_worked_total: usize = 0;
        let mut blanks_total_sum: usize = 0;

        for (idx, mr) in manifest_revs.iter().enumerate() {
            let sp = mr.get("path").and_then(Value::as_str).unwrap_or("");
            if sp.is_empty() {
                continue;
            }
            seen_sheet_paths.insert(sp.to_string());
            let stitle = mr
                .get("title")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Fiche {}", idx + 1));
            let pct = sheets_map
                .and_then(|m| m.get(sp))
                .and_then(Value::as_u64)
                .unwrap_or(0)
                .min(100);
            max_rev_pct = max_rev_pct.max(pct);
            let sig = signals_map.and_then(|s| s.get(sp));
            let bt = sig
                .and_then(|s| s.get("blanksTotal"))
                .and_then(Value::as_u64)
                .unwrap_or(0) as usize;
            let bw = sig
                .and_then(|s| s.get("blankQuality"))
                .and_then(Value::as_object)
                .map(|m| m.len())
                .unwrap_or(0)
                .min(bt);
            blanks_worked_total += bw;
            blanks_total_sum += bt;
            // Estimation temps lecture (environ 6 min pour une fiche à 100 %)
            total_study_sec += (pct * 360) / 100;
            sheet_rows.push(json!({
                "path": sp,
                "title": stitle,
                "pct": pct,
                "blanksWorked": bw,
                "blanksTotal": bt,
            }));
        }

        if let Some(sm) = sheets_map {
            for (sp, v) in sm {
                if seen_sheet_paths.contains(sp) {
                    continue;
                }
                let pct = v.as_u64().unwrap_or(0).min(100);
                max_rev_pct = max_rev_pct.max(pct);
                total_study_sec += (pct * 360) / 100;
                let base = sp.rsplit('/').next().unwrap_or(sp);
                sheet_rows.push(json!({
                    "path": sp.as_str(),
                    "title": base.trim_end_matches(".json"),
                    "pct": pct,
                    "blanksWorked": 0,
                    "blanksTotal": 0,
                }));
            }
        }

        let blanks_revealed = blanks_map
            .map(|m| m.values().filter(|v| v.as_bool() != Some(false)).count())
            .unwrap_or(0);
        total_blanks_revealed += blanks_revealed;
        let rev_last_at = r_rec
            .and_then(|r| r.get("lastActiveAt"))
            .and_then(Value::as_u64)
            .unwrap_or(0);

        // Quiz
        let q_rec = quiz_map.get(&key);
        let q_history = q_rec
            .and_then(|q| q.get("history"))
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let q_answered_pct = q_rec
            .and_then(|q| q.get("answeredPct"))
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(100);
        let (q_best, q_last, q_tot_dur, q_avg_dur) = quiz_history_stats(&q_history);
        let q_attempts = q_history.len();
        let q_submitted = q_best.is_some();
        let q_effective_pct = q_best.unwrap_or(q_answered_pct);
        let q_last_at = q_rec
            .and_then(|q| q.get("lastActiveAt"))
            .and_then(Value::as_u64)
            .unwrap_or(0);
        total_quiz_attempts += q_attempts;
        total_study_sec += if q_tot_dur > 0 {
            q_tot_dur
        } else {
            (q_attempts as u64) * 180
        };

        let q_hist_strip: Vec<Value> = q_history
            .iter()
            .rev()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|h| {
                let pct = h.get("pct").and_then(Value::as_u64).unwrap_or(0).min(100);
                json!({
                    "at": h.get("at").and_then(Value::as_u64).unwrap_or(0),
                    "score": h.get("score").and_then(Value::as_u64).unwrap_or(0),
                    "total": h.get("total").and_then(Value::as_u64).unwrap_or(0),
                    "pct": pct,
                    "durationSec": h.get("durationSec").and_then(Value::as_u64).unwrap_or(0),
                    "passed": pct >= 60,
                })
            })
            .collect();

        // Exercises
        let e_rec = ex_map.get(&key);
        let ex_obj = e_rec
            .and_then(|e| e.get("exercises"))
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let ex_last_at = e_rec
            .and_then(|e| e.get("lastActiveAt"))
            .and_then(Value::as_u64)
            .unwrap_or(0);


        let mut ex_easy = 0usize;
        let mut ex_medium = 0usize;
        let mut ex_hard = 0usize;
        let mut ex_done = 0usize;
        let mut ex_autonomous = 0usize;
        let mut ex_hints_total = 0u64;
        let mut ex_items: Vec<Value> = Vec::new();

        for (ex_id, ex_v) in &ex_obj {
            let eval_code = ex_v
                .get("evaluated")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let dur = ex_v
                .get("durationSec")
                .or_else(|| ex_v.get("elapsedSec"))
                .or_else(|| ex_v.get("timeSpent"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let at = ex_v
                .get("lastActiveAt")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            // Indices : absents des anciens enregistrements → inconnu (null), pas « zéro ».
            let hints_used = ex_v.get("hintsUsed").and_then(Value::as_u64);
            let hints_all = ex_v.get("hintsAll").and_then(Value::as_bool).unwrap_or(false);
            if !eval_code.is_empty() {
                ex_done += 1;
                ex_hints_total += hints_used.unwrap_or(0);
                if hints_used == Some(0) && !hints_all {
                    ex_autonomous += 1;
                }
                match eval_code {
                    "easy" | "facile" | "mastered" => ex_easy += 1,
                    "medium" | "moyen" | "correct" | "partial" => ex_medium += 1,
                    "hard" | "difficile" | "review" => ex_hard += 1,
                    _ => {}
                }
            }
            total_study_sec += if dur > 0 {
                dur
            } else if !eval_code.is_empty() {
                300
            } else {
                0
            };
            ex_items.push(json!({
                "id": ex_id.as_str(),
                "evaluated": eval_code,
                "label": eval_label_fr(eval_code),
                "durationSec": dur,
                "durationLabel": format_duration_sec(dur),
                "lastActiveAt": at,
                "hintsUsed": hints_used,
                "hintsAll": hints_all,
                "hintsLabel": hints_label_fr(hints_used, hints_all),
            }));
        }
        ex_items.sort_by(|a, b| {
            a["id"]
                .as_str()
                .unwrap_or("")
                .cmp(b["id"].as_str().unwrap_or(""))
        });
        total_ex_done += ex_done;

        // Catalogue du chapitre : chaque exercice prévu, traité ou non, dans l'ordre du manifeste,
        // puis les exercices faits hors catalogue (anciens identifiants).
        let catalog_ids: Vec<&str> = ch_meta_opt
            .as_ref()
            .and_then(|m| m.get("exercises"))
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|e| e.get("id").and_then(Value::as_str)).collect())
            .unwrap_or_default();
        let item_by_id: BTreeMap<&str, &Value> =
            ex_items.iter().filter_map(|e| e["id"].as_str().map(|id| (id, e))).collect();
        let catalog_row = |n: Option<usize>, id: &str, item: Option<&&Value>| -> Value {
            let meta = ex_meta.and_then(|m| m.get(id));
            let diff = meta.and_then(|m| m.get("difficulty")).and_then(Value::as_str).unwrap_or("");
            let eval = item.and_then(|i| i["evaluated"].as_str()).unwrap_or("");
            let status = match (item, eval.is_empty()) {
                (None, _) => "todo",
                (Some(_), true) => "started",
                (Some(_), false) => "done",
            };
            let at = item.and_then(|i| i["lastActiveAt"].as_u64()).unwrap_or(0);
            json!({
                "id": id,
                "n": n,
                "title": n.map(|k| format!("Exercice {k}")).unwrap_or_else(|| id.to_string()),
                "summary": meta.and_then(|m| m.get("summary")).and_then(Value::as_str).unwrap_or(""),
                "difficulty": diff,
                "difficultyLabel": difficulty_label_fr(diff),
                "status": status,
                "evaluated": eval,
                "label": if status == "todo" { "Non commencé" } else if status == "started" { "Ouvert, non évalué" } else { eval_label_fr(eval) },
                "durationLabel": item.and_then(|i| i["durationLabel"].as_str()).unwrap_or(""),
                "hintsLabel": item.and_then(|i| i["hintsLabel"].as_str()).unwrap_or(""),
                "lastActiveAt": at,
                "lastActiveLabel": if at > 0 { format_relative_fr(at, now_ms) } else { String::new() },
                "inCatalog": n.is_some(),
            })
        };
        let mut ex_catalog: Vec<Value> = catalog_ids
            .iter()
            .enumerate()
            .map(|(i, id)| catalog_row(Some(i + 1), id, item_by_id.get(id)))
            .collect();
        for it in &ex_items {
            let id = it["id"].as_str().unwrap_or("");
            if !id.is_empty() && !catalog_ids.contains(&id) {
                ex_catalog.push(catalog_row(None, id, Some(&it)));
            }
        }
        let ex_started_only = ex_catalog.iter().filter(|e| e["status"] == "started").count();

        let scope = chapter_scope(
            ch_meta_opt.as_ref(),
            !sheet_rows.is_empty(),
            q_attempts > 0 || q_answered_pct > 0,
            ex_done,
        );
        let ChapterScope { has_rev, has_quiz, has_ex, ex_total, ex_total_known } = scope;

        let completion = chapter_completion_pct(
            max_rev_pct,
            has_rev,
            q_effective_pct,
            has_quiz,
            ex_done,
            ex_total,
            has_ex,
        );

        let mastery = op_chapter_mastery(&json!({
            "hasRevision": has_rev,
            "hasQuiz": has_quiz,
            "exerciseTotal": ex_total,
            "revPct": max_rev_pct,
            "quizBestPct": q_best.unwrap_or(0),
            "quizAnsweredPct": q_answered_pct,
            "quizSubmitted": q_submitted,
            "exercises": Value::Object(ex_obj.clone()),
        }));
        let mastery_score = mastery
            .get("masteryScore")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let mastery_level = mastery
            .get("level")
            .and_then(Value::as_str)
            .unwrap_or("debutant");
        let recommendation = mastery
            .get("recommendation")
            .and_then(Value::as_str)
            .unwrap_or("");

        // Les traces fines (essai de quiz, exercice évalué) datent aussi le chapitre,
        // même quand l'enregistrement parent n'a pas de « lastActiveAt ».
        let hist_last_at = q_history
            .iter()
            .filter_map(|h| h.get("at").and_then(Value::as_u64))
            .max()
            .unwrap_or(0);
        let item_last_at = ex_items
            .iter()
            .filter_map(|e| e["lastActiveAt"].as_u64())
            .max()
            .unwrap_or(0);
        let ch_last_at = rev_last_at.max(q_last_at).max(ex_last_at).max(hist_last_at).max(item_last_at);
        last_active_at = last_active_at.max(ch_last_at);

        let worked = max_rev_pct > 0
            || blanks_revealed > 0
            || q_attempts > 0
            || q_answered_pct > 0
            || ex_done > 0;

        let state = if completion >= 80 || (q_best.unwrap_or(0) >= 80 && max_rev_pct >= 60) {
            "done"
        } else if worked {
            "active"
        } else {
            "todo"
        };

        // Les épreuves d'examen ont leur propre onglet : elles ne gonflent pas le programme.
        // Un chapitre hors manifeste (ancien identifiant) ne compte que si le programme est inconnu,
        // comme dans `summary_programme` : liste des comptes et portfolio donnent le même %.
        let in_programme = is_primary_class && !is_exam && (ch_meta_opt.is_some() || !has_class_programme);
        if is_exam {
            exams_count += 1;
        }
        if in_programme {
            global_completion_sum += completion;
            global_completion_count += 1;
        }
        // Jours d'étude et chronologie : horodatages réels des traces.
        for h in q_history {
            let at = h.get("at").and_then(Value::as_u64).unwrap_or(0);
            if at > 0 {
                study_days.insert(local(at) / DAY_MS);
                let pct = h.get("pct").and_then(Value::as_u64).unwrap_or(0).min(100);
                timeline.push((at, json!({
                    "at": at, "kind": "quiz", "key": key.as_str(), "title": ch_title.as_str(),
                    "isExam": is_exam, "pct": pct, "ok": pct >= 60,
                    "label": format!("Quiz · {pct} %"),
                })));
            }
        }
        for it in &ex_items {
            let at = it["lastActiveAt"].as_u64().unwrap_or(0);
            let ev = it["evaluated"].as_str().unwrap_or("");
            if at > 0 {
                study_days.insert(local(at) / DAY_MS);
                if !ev.is_empty() {
                    timeline.push((at, json!({
                        "at": at, "kind": "exercise", "key": key.as_str(), "title": ch_title.as_str(),
                        "isExam": is_exam, "evaluated": ev,
                        "label": format!("Exercice · {}", it["label"].as_str().unwrap_or("")),
                    })));
                } else {
                    // Exercice ouvert sans auto-évaluation : une vraie séance, visible au journal.
                    timeline.push((at, json!({
                        "at": at, "kind": "exercise-open", "key": key.as_str(), "title": ch_title.as_str(),
                        "isExam": is_exam,
                        "label": "Exercice · ouvert",
                    })));
                }
            }
        }
        if rev_last_at > 0 {
            study_days.insert(local(rev_last_at) / DAY_MS);
            if max_rev_pct > 0 {
                timeline.push((rev_last_at, json!({
                    "at": rev_last_at, "kind": "sheet", "key": key.as_str(), "title": ch_title.as_str(),
                    "isExam": is_exam, "pct": max_rev_pct,
                    "label": format!("Fiche · {max_rev_pct} %"),
                })));
            }
        }
        // Mêmes chapitres que la progression : le programme de la classe.
        if worked && in_programme {
            chapters_started += 1;
            rev_sum_started += max_rev_pct;
            rev_count_started += 1;
        }
        if state == "done" && in_programme {
            chapters_validated += 1;
        }
        if let Some(b) = q_best {
            quiz_best_sum += b;
            quiz_best_count += 1;
        }

        // Diagnostic pédagogique par chapitre
        if is_exam {
            // Les épreuves sont suivies dans l'onglet Examens.
        } else if state == "done" || mastery_score >= 75 || q_best.unwrap_or(0) >= 80 {
            strengths.push(json!({
                "chapterId": ch_id.as_str(),
                "title": ch_title.as_str(),
                "completionPct": completion,
                "masteryScore": mastery_score,
                "quizBestPct": q_best,
            }));
        } else if worked {
            let mut reasons: Vec<&str> = Vec::new();
            if let Some(b) = q_best {
                if b < 60 {
                    reasons.push("Score quiz insuffisant (< 60 %)");
                }
            } else if max_rev_pct >= 40 && has_quiz {
                reasons.push("Cours entamé sans validation quiz");
            }
            if ex_hard >= 2 || (ex_hard >= 1 && ex_easy == 0) {
                reasons.push("Exercices signalés difficiles");
            }
            if !reasons.is_empty() {
                weak_points.push(json!({
                    "chapterId": ch_id.as_str(),
                    "title": ch_title.as_str(),
                    "completionPct": completion,
                    "masteryScore": mastery_score,
                    "quizBestPct": q_best,
                    "hardCount": ex_hard,
                    "reasons": reasons,
                }));
            }
        }

        let sticky_ch = core_obj.get("sticky").and_then(|s| s.get(&key));
        let sticky_quiz = sticky_ch
            .and_then(|c| c.get("quiz"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let sticky_ex = sticky_ch
            .and_then(|c| c.get("exercises"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let unlocked_by_admin = unlocked_cfg
            .and_then(|u| u.get(&key))
            .and_then(Value::as_bool)
            .unwrap_or(false);

        // Rétention actuelle (courbe d'oubli) : complète les indicateurs monotones (meilleur score).
        let retention = crate::retention::estimate(
            &crate::retention::reviews_for_chapter(r_rec, q_rec, e_rec),
            now_ms,
        );
        // « À revoir » suppose un apprentissage réel (fiche lue, quiz ou exercice) :
        // une fiche à moitié lue se termine, elle ne se révise pas (même règle que les rappels).
        let learned = max_rev_pct >= 80 || q_best.is_some() || ex_done > 0;
        let needs_review = !is_exam && learned && matches!(retention.status, "a-revoir" | "fragile");
        if needs_review {
            review_queue.push((retention.retention_pct, json!({
                "chapterId": ch_id.as_str(),
                "title": ch_title.as_str(),
                "retentionPct": retention.retention_pct,
                "status": retention.status,
                "label": crate::retention::status_label_fr(retention.status),
            })));
        }

        let mut ch_v = json!({
            "retention": retention.to_value(now_ms),
            "key": key,
            "classId": cid.as_str(),
            "chapterId": ch_id.as_str(),
            "title": ch_title,
            "isPrimaryClass": is_primary_class,
            "state": state,
            "worked": worked,
            "completionPct": completion,
            "masteryScore": mastery_score,
            "masteryLevel": mastery_level,
            "recommendation": recommendation,
            "revisionPct": max_rev_pct,
            "sheets": sheet_rows,
            "blanksRevealed": blanks_revealed,
            "blanksWorked": blanks_worked_total,
            "blanksTotal": blanks_total_sum,
            "quizSubmitted": q_submitted,
            "quizBestPct": q_best,
            "quizLastPct": q_last,
            "quizAttempts": q_attempts,
            "quizAnsweredPct": q_answered_pct,
            "quizAvgDurationSec": q_avg_dur,
            "quizAvgDurationLabel": format_duration_sec(q_avg_dur),
            "quizHistory": q_hist_strip,
            "exercisesTotal": ex_total,
            "exercisesDone": ex_done,
            "exercisesEasy": ex_easy,
            "exercisesMedium": ex_medium,
            "exercisesHard": ex_hard,
            "exercisesAutonomous": ex_autonomous,
            "exercisesHintsUsed": ex_hints_total,
            "isExam": is_exam,
            "exercises": ex_items,
            "stickyQuiz": sticky_quiz || unlocked_by_admin,
            "stickyExercises": sticky_ex || unlocked_by_admin,
            "unlockedByAdmin": unlocked_by_admin,
            "lastActiveAt": ch_last_at,
            "lastActiveLabel": format_relative_fr(ch_last_at, now_ms),
        });
        ch_v["exercisesTotalKnown"] = json!(ex_total_known);
        ch_v["hasQuiz"] = json!(has_quiz);
        ch_v["hasRevision"] = json!(has_rev);
        ch_v["needsReview"] = json!(needs_review);
        ch_v["exerciseCatalog"] = json!(ex_catalog);
        ch_v["exercisesStartedOnly"] = json!(ex_started_only);
        ch_v["inProgramme"] = json!(in_programme);
        chapters_out.push(ch_v);
    }

    // 3. Cadre Référentiel & Concours
    let mut cadre_total = 0usize;
    let mut cadre_by_class: Vec<Value> = Vec::new();
    if let Some(ms) = core_obj.get("masteredSkills").and_then(Value::as_object) {
        for (cid, arr) in ms {
            let n = arr.as_array().map(|a| a.len()).unwrap_or(0);
            if n > 0 {
                cadre_total += n;
                cadre_by_class.push(json!({ "classId": cid.as_str(), "count": n }));
            }
        }
    }

    let mut concours_schools: Vec<Value> = Vec::new();
    let mut concours_total_attempts: u64 = 0;
    let mut concours_last_at: u64 = 0;
    if let Some(conc) = core_obj.get("concours").and_then(Value::as_object) {
        for (school_id, modes) in conc {
            if let Some(m_obj) = modes.as_object() {
                let mut best_pct: u64 = 0;
                let mut attempts: u64 = 0;
                let mut last_at: u64 = 0;
                for m_rec in m_obj.values() {
                    best_pct = best_pct.max(m_rec.get("bestPct").and_then(Value::as_u64).unwrap_or(0));
                    attempts += m_rec.get("attempts").and_then(Value::as_u64).unwrap_or(0);
                    last_at = last_at.max(m_rec.get("lastAt").and_then(Value::as_u64).unwrap_or(0));
                }
                if attempts > 0 || best_pct > 0 {
                    concours_total_attempts += attempts;
                    concours_last_at = concours_last_at.max(last_at);
                    concours_schools.push(json!({
                        "school": school_id.as_str(),
                        "bestPct": best_pct.min(100),
                        "attempts": attempts,
                        "lastAt": last_at,
                        "lastLabel": format_relative_fr(last_at, now_ms),
                    }));
                }
            }
        }
    }
    concours_schools.sort_by(|a, b| {
        b["bestPct"]
            .as_u64()
            .unwrap_or(0)
            .cmp(&a["bestPct"].as_u64().unwrap_or(0))
    });

    // 4. KPIs globaux
    let global_completion_pct = div_round(global_completion_sum, global_completion_count).unwrap_or(0);
    let avg_rev_pct = div_round(rev_sum_started, rev_count_started).unwrap_or(0);
    let avg_quiz_pct = div_round(quiz_best_sum, quiz_best_count);
    let inactive_days = if last_active_at > 0 && now_ms > last_active_at {
        (now_ms - last_active_at) / DAY_MS
    } else {
        0
    };

    // 5. Comparaison et classement dans la classe (en ignorant les comptes vides)
    let mut cohort_comp: Vec<u64> = Vec::new();
    let mut cohort_ch: Vec<u64> = Vec::new();
    let mut cohort_qz: Vec<u64> = Vec::new();
    let mut cohort_ex: Vec<u64> = Vec::new();
    let mut cohort_cadre: Vec<u64> = Vec::new();

    for mate in classmates {
        let m_cid = mate.get("classId").and_then(Value::as_str).unwrap_or("");
        if !class_id.is_empty() && m_cid != class_id {
            continue;
        }
        let m_id = mate
            .get("studentId")
            .or_else(|| mate.get("id"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if !student_id.is_empty() && m_id == student_id {
            continue;
        }
        let m_ch = mate.get("chaptersCount").and_then(Value::as_u64).unwrap_or(0);
        let m_qz = mate.get("quizAttempts").and_then(Value::as_u64).unwrap_or(0);
        let m_ex = mate.get("exercisesDone").and_then(Value::as_u64).unwrap_or(0);
        let m_ca = mate.get("cadreMastered").and_then(Value::as_u64).unwrap_or(0);
        if m_ch == 0 && m_qz == 0 && m_ex == 0 && m_ca == 0 {
            continue; // Ignore les comptes vides / inactifs pour ne pas écraser la moyenne
        }
        let m_score = summary_programme(mate, class_doc).pct;
        cohort_comp.push(m_score);
        cohort_ch.push(m_ch);
        cohort_qz.push(m_qz);
        cohort_ex.push(m_ex);
        cohort_cadre.push(m_ca);
    }

    // Inclut l'élève courant dans la cohorte s'il a une activité ou si la cohorte est non vide
    let student_worked = chapters_started > 0 || total_quiz_attempts > 0 || total_ex_done > 0 || cadre_total > 0;
    if student_worked {
        cohort_comp.push(global_completion_pct);
        cohort_ch.push(chapters_started as u64);
        cohort_qz.push(total_quiz_attempts as u64);
        cohort_ex.push(total_ex_done as u64);
        cohort_cadre.push(cadre_total as u64);
    }

    let cohort_size = cohort_comp.len();
    let (avg_comp, max_comp) = avg_and_max(&cohort_comp);
    let (avg_ch, max_ch) = avg_and_max(&cohort_ch);
    let (avg_qz, max_qz) = avg_and_max(&cohort_qz);
    let (avg_ex, max_ex) = avg_and_max(&cohort_ex);
    let (avg_ca, max_ca) = avg_and_max(&cohort_cadre);

    let student_rank = if cohort_size > 0 && student_worked {
        Some(compute_rank(global_completion_pct, &cohort_comp))
    } else {
        None
    };

    let comparison_metrics = vec![
        json!({
            "key": "completion",
            "label": "Progression globale",
            "unit": "%",
            "student": global_completion_pct,
            "average": avg_comp,
            "max": max_comp.max(1),
            "rank": if student_worked { compute_rank(global_completion_pct, &cohort_comp) } else { cohort_size.max(1) },
            "total": cohort_size,
        }),
        json!({
            "key": "chapters",
            "label": "Chapitres travaillés",
            "unit": "",
            "student": chapters_started,
            "average": avg_ch,
            "max": max_ch.max(1),
            "rank": if student_worked { compute_rank(chapters_started as u64, &cohort_ch) } else { cohort_size.max(1) },
            "total": cohort_size,
        }),
        json!({
            "key": "quiz",
            "label": "Essais quiz",
            "unit": "",
            "student": total_quiz_attempts,
            "average": avg_qz,
            "max": max_qz.max(1),
            "rank": if student_worked { compute_rank(total_quiz_attempts as u64, &cohort_qz) } else { cohort_size.max(1) },
            "total": cohort_size,
        }),
        json!({
            "key": "exercises",
            "label": "Exercices évalués",
            "unit": "",
            "student": total_ex_done,
            "average": avg_ex,
            "max": max_ex.max(1),
            "rank": if student_worked { compute_rank(total_ex_done as u64, &cohort_ex) } else { cohort_size.max(1) },
            "total": cohort_size,
        }),
        json!({
            "key": "cadre",
            "label": "Compétences Cadre",
            "unit": "",
            "student": cadre_total,
            "average": avg_ca,
            "max": max_ca.max(1),
            "rank": if student_worked { compute_rank(cadre_total as u64, &cohort_cadre) } else { cohort_size.max(1) },
            "total": cohort_size,
        }),
    ];

    // 6. Diagnostic pédagogique synthétique
    let (engagement_code, engagement_label, priority_action) = if !student_worked {
        (
            "nouveau",
            "Nouveau / Aucune activité",
            "Envoyer un message de bienvenue et prescrire la première fiche de cours.",
        )
    } else if inactive_days >= 7 {
        (
            "inactif",
            "Inactif (> 7 jours)",
            "Relancer l’élève par notification pour reprendre le chapitre en cours.",
        )
    } else if !weak_points.is_empty() {
        (
            "a_surveiller",
            "Points à consolider",
            "Proposer une remédiation ciblée sur les chapitres signalés ci-dessous.",
        )
    } else {
        (
            "actif",
            "Progression régulière",
            "Encourager l’élève à enchaîner sur les exercices d’application et le chapitre suivant.",
        )
    };

    // 7. Génération du relevé texte prêt à copier (parents / enseignants)
    let mut report = String::new();
    report.push_str(&format!("RELEVÉ DE PROGRESSION MATHIX — {student_name}\n"));
    if !class_id.is_empty() {
        report.push_str(&format!("Classe : {class_id}\n"));
    }
    if !phone.is_empty() {
        report.push_str(&format!("Téléphone : {phone}\n"));
    } else if !email.is_empty() {
        report.push_str(&format!("Email : {email}\n"));
    }
    if !school.is_empty() {
        report.push_str(&format!("Établissement : {school}\n"));
    }
    report.push_str(&format!(
        "Progression globale : {global_completion_pct}% ({chapters_started}/{} chapitres travaillés, {chapters_validated} validés)\n",
        global_completion_count
    ));
    if let Some(rank) = student_rank {
        report.push_str(&format!(
            "Classement classe : #{rank} / {cohort_size} (moyenne classe : {avg_comp}%)\n"
        ));
    }
    report.push_str(&format!(
        "Activité : révision moy. {avg_rev_pct}% · {total_quiz_attempts} essai(s) quiz{} · {total_ex_done} exercice(s) évalué(s) · {cadre_total} compétence(s) Cadre\n",
        avg_quiz_pct.map(|q| format!(" (moy. {q}%)")).unwrap_or_default()
    ));
    report.push_str(&format!(
        "Temps estimé : {} · Dernière activité : {}\n",
        format_duration_sec(total_study_sec),
        format_relative_fr(last_active_at, now_ms)
    ));
    report.push_str(&format!("Diagnostic : {engagement_label} — {priority_action}\n"));

    let worked_chs: Vec<&Value> = chapters_out
        .iter()
        .filter(|c| c["worked"].as_bool() == Some(true))
        .collect();
    if !worked_chs.is_empty() {
        report.push_str("\nDétail des chapitres travaillés :\n");
        for ch in worked_chs {
            let t = strip_math_delims(ch["title"].as_str().unwrap_or(""));
            let cp = ch["completionPct"].as_u64().unwrap_or(0);
            let rp = ch["revisionPct"].as_u64().unwrap_or(0);
            let qb = ch["quizBestPct"]
                .as_u64()
                .map(|v| format!("{v}%"))
                .unwrap_or_else(|| "—".into());
            let ed = ch["exercisesDone"].as_u64().unwrap_or(0);
            let et = ch["exercisesTotal"].as_u64().unwrap_or(0);
            report.push_str(&format!(
                "• {t} : {cp}% (Cours {rp}% · Quiz {qb} · Exercices {ed}/{et})\n"
            ));
        }
    }

    // 8. Activité : jours locaux, séries, moments de la journée, tendance sur 7 jours.
    let today_local = local(now_ms) / DAY_MS;
    let mut local_days: BTreeSet<u64> = BTreeSet::new();
    let mut per_day: BTreeMap<u64, u64> = BTreeMap::new();
    let mut hours = [0u64; 4]; // matin, après-midi, soir, nuit
    let mut kinds: BTreeMap<&str, u64> = BTreeMap::new();
    let (mut last7, mut prev7) = (0u64, 0u64);
    for (at, ev) in &timeline {
        let la = local(*at);
        let day = la / DAY_MS;
        local_days.insert(day);
        *per_day.entry(day).or_insert(0) += 1;
        let h = (la % DAY_MS) / 3_600_000;
        let slot = match h {
            6..=11 => 0,
            12..=17 => 1,
            18..=22 => 2,
            _ => 3,
        };
        hours[slot] += 1;
        *kinds.entry(ev["kind"].as_str().unwrap_or("autre")).or_insert(0) += 1;
        let age = today_local.saturating_sub(day);
        if age < 7 {
            last7 += 1;
        } else if age < 14 {
            prev7 += 1;
        }
    }
    let (streak_cur, streak_best) = streaks(&local_days, today_local);
    let days28: Vec<Value> = (0..28u64)
        .map(|i| {
            let day = today_local.saturating_sub(27 - i);
            json!({ "offset": 27 - i, "count": per_day.get(&day).copied().unwrap_or(0) })
        })
        .collect();
    let total_events: u64 = per_day.values().sum();
    let slot_labels = ["Matin", "Après-midi", "Soir", "Nuit"];
    let peak_slot = hours
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .max_by_key(|(_, n)| **n)
        .map(|(i, _)| slot_labels[i]);
    let trend = if last7 == 0 && prev7 == 0 {
        "flat"
    } else if last7 * 10 >= prev7 * 13 {
        "up"
    } else if last7 * 10 <= prev7 * 7 {
        "down"
    } else {
        "flat"
    };
    let activity = json!({
        "days28": days28,
        "activeDays28": per_day.keys().filter(|d| today_local.saturating_sub(**d) < 28).count(),
        "streakCurrent": streak_cur,
        "streakBest": streak_best,
        "totalEvents": total_events,
        "eventsPerActiveDay": if local_days.is_empty() { 0.0 } else { ((total_events as f64 / local_days.len() as f64) * 10.0).round() / 10.0 },
        "hours": slot_labels.iter().zip(hours.iter()).map(|(l, n)| json!({ "label": l, "count": n })).collect::<Vec<_>>(),
        "peakSlot": peak_slot,
        "kinds": {
            "sheet": kinds.get("sheet").copied().unwrap_or(0),
            "quiz": kinds.get("quiz").copied().unwrap_or(0),
            "exercise": kinds.get("exercise").copied().unwrap_or(0),
        },
        "last7": last7,
        "prev7": prev7,
        "trend": trend,
    });

    // 9. Exercices : couverture du catalogue, autonomie, temps, exercices à reprendre.
    let mut ex_catalog_total = 0u64;
    let mut ex_cov_done = 0u64;
    let mut ex_started = 0u64;
    let (mut x_easy, mut x_med, mut x_hard, mut x_auto, mut x_hints) = (0u64, 0u64, 0u64, 0u64, 0u64);
    let (mut dur_sum, mut dur_n) = (0u64, 0u64);
    let mut to_retry: Vec<(u64, Value)> = Vec::new();
    let mut by_chapter: Vec<Value> = Vec::new();
    for ch in chapters_out.iter().filter(|c| c["inProgramme"].as_bool() == Some(true)) {
        let total = ch["exercisesTotal"].as_u64().unwrap_or(0);
        let done = ch["exercisesDone"].as_u64().unwrap_or(0);
        if ch["exercisesTotalKnown"].as_bool() == Some(true) {
            ex_catalog_total += total;
            ex_cov_done += done.min(total);
        }
        ex_started += ch["exercisesStartedOnly"].as_u64().unwrap_or(0);
        x_easy += ch["exercisesEasy"].as_u64().unwrap_or(0);
        x_med += ch["exercisesMedium"].as_u64().unwrap_or(0);
        x_hard += ch["exercisesHard"].as_u64().unwrap_or(0);
        x_auto += ch["exercisesAutonomous"].as_u64().unwrap_or(0);
        x_hints += ch["exercisesHintsUsed"].as_u64().unwrap_or(0);
        for it in ch["exercises"].as_array().map(Vec::as_slice).unwrap_or_default() {
            let d = it["durationSec"].as_u64().unwrap_or(0);
            if d > 0 && !it["evaluated"].as_str().unwrap_or("").is_empty() {
                dur_sum += d;
                dur_n += 1;
            }
        }
        for row in ch["exerciseCatalog"].as_array().map(Vec::as_slice).unwrap_or_default() {
            if matches!(row["evaluated"].as_str().unwrap_or(""), "hard" | "difficile" | "review") {
                to_retry.push((row["lastActiveAt"].as_u64().unwrap_or(0), json!({
                    "key": ch["key"].clone(),
                    "chapterTitle": ch["title"].clone(),
                    "id": row["id"].clone(),
                    "title": row["title"].clone(),
                    "difficultyLabel": row["difficultyLabel"].clone(),
                    "lastActiveLabel": row["lastActiveLabel"].clone(),
                })));
            }
        }
        if total > 0 || done > 0 {
            by_chapter.push(json!({
                "key": ch["key"].clone(),
                "title": ch["title"].clone(),
                "done": done,
                "total": total,
                "hard": ch["exercisesHard"].clone(),
                "known": ch["exercisesTotalKnown"].clone(),
            }));
        }
    }
    to_retry.sort_by(|a, b| b.0.cmp(&a.0));
    let ex_eval_total = x_easy + x_med + x_hard;
    let exercises_overview = json!({
        "catalogTotal": ex_catalog_total,
        "done": total_ex_done,
        "coveragePct": div_round(ex_cov_done * 100, ex_catalog_total).unwrap_or(0),
        "startedNotEvaluated": ex_started,
        "easy": x_easy,
        "medium": x_med,
        "hard": x_hard,
        "autonomous": x_auto,
        "autonomyPct": div_round(x_auto * 100, ex_eval_total).unwrap_or(0),
        "hintsUsed": x_hints,
        "avgDurationSec": div_round(dur_sum, dur_n).unwrap_or(0),
        "avgDurationLabel": format_duration_sec(div_round(dur_sum, dur_n).unwrap_or(0)),
        "toRetry": to_retry.into_iter().take(8).map(|(_, v)| v).collect::<Vec<_>>(),
        "byChapter": by_chapter,
    });

    review_queue.sort_by_key(|(pct, _)| *pct);
    let review_queue_out: Vec<Value> = review_queue.into_iter().map(|(_, v)| v).collect();
    let next_step = next_step_for(&chapters_out, &review_queue_out);

    timeline.sort_by(|a, b| b.0.cmp(&a.0));
    let journal_out: Vec<Value> = timeline
        .into_iter()
        .take(40)
        .map(|(at, mut v)| {
            v["when"] = Value::String(format_relative_fr(at, now_ms));
            v
        })
        .collect();
    let timeline_out: Vec<Value> = journal_out.iter().take(8).cloned().collect();
    let day_now = local(now_ms) / DAY_MS;
    let active_days_in = |span: u64| study_days.iter().filter(|d| day_now.saturating_sub(**d) < span).count();

    json!({
        "ok": true,
        "engine": "json",
        "student": {
            "id": student_id,
            "name": student_name,
            "classId": class_id,
            "phone": phone,
            "email": email,
            "school": school,
            "authProvider": auth_provider,
            "role": student.get("role").and_then(Value::as_str).unwrap_or("student"),
            "status": student.get("status").and_then(Value::as_str).unwrap_or("approved"),
            "profId": student.get("profId").and_then(Value::as_str).unwrap_or(""),
        },
        "overview": {
            "globalCompletionPct": global_completion_pct,
            "chaptersTotal": global_completion_count,
            "chaptersStarted": chapters_started,
            "chaptersValidated": chapters_validated,
            "avgRevisionPct": avg_rev_pct,
            "avgQuizPct": avg_quiz_pct,
            "totalQuizAttempts": total_quiz_attempts,
            "totalExercisesDone": total_ex_done,
            "totalBlanksRevealed": total_blanks_revealed,
            "cadreMastered": cadre_total,
            "estimatedStudySec": total_study_sec,
            "estimatedStudyLabel": format_duration_sec(total_study_sec),
            "lastActiveAt": last_active_at,
            "lastActiveLabel": format_relative_fr(last_active_at, now_ms),
            "lastSeenAt": last_seen_at,
            "lastSeenLabel": format_relative_fr(last_seen_at, now_ms),
            "createdAt": created_at,
            "createdLabel": format_relative_fr(created_at, now_ms),
            "activeDays": study_days.len(),
            "activeDays7": active_days_in(7),
            "activeDays30": active_days_in(30),
            "examsCount": exams_count,
            "inactiveDays": inactive_days,
        },
        "nextStep": next_step,
        "timeline": timeline_out,
        "journal": journal_out,
        "activity": activity,
        "exercisesOverview": exercises_overview,
        "chapters": chapters_out,
        "reviewQueue": review_queue_out,
        "comparison": {
            "cohortSize": cohort_size,
            "studentRank": student_rank,
            "classAvgCompletionPct": avg_comp,
            "metrics": comparison_metrics,
        },
        "diagnostic": {
            "code": engagement_code,
            "label": engagement_label,
            "priorityAction": priority_action,
            "strengths": strengths,
            "weakPoints": weak_points,
        },
        "cadre": {
            "total": cadre_total,
            "byClass": cadre_by_class,
        },
        "concours": {
            "totalAttempts": concours_total_attempts,
            "schoolsCount": concours_schools.len(),
            "lastAt": concours_last_at,
            "lastLabel": format_relative_fr(concours_last_at, now_ms),
            "schools": concours_schools,
        },
        "reportText": report,
    })
}

/// Avancement d'un élève sur le programme de sa classe, depuis son résumé compact.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProgrammeProgress {
    /// Moyenne de l'avancement de **tous** les chapitres du programme (0 pour un chapitre non commencé).
    pub pct: u64,
    pub chapters_total: u64,
    pub chapters_started: u64,
    /// `false` : programme de la classe inconnu, moyenne sur les seuls chapitres travaillés.
    pub exact: bool,
}

/// Même règle que `op_student_portfolio` (`globalCompletionPct`) : chaque chapitre du
/// programme vaut la moyenne de ses volets présents (fiche lue, meilleur quiz, part des
/// exercices du catalogue évalués) ; les épreuves d'examen et les autres classes sont exclues.
pub fn summary_programme(summary: &Value, class_doc: Option<&Value>) -> ProgrammeProgress {
    let class_id = summary.get("classId").and_then(Value::as_str).unwrap_or("");
    let rows = summary
        .get("chapters")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let row_for = |chid: &str| {
        rows.iter().find(|c| {
            c.get("chapterId").and_then(Value::as_str) == Some(chid)
                && (class_id.is_empty() || c.get("classId").and_then(Value::as_str).unwrap_or(class_id) == class_id)
        })
    };
    let completion = |row: Option<&Value>, meta: Option<&Value>| -> (u64, bool) {
        let rev = row.and_then(|c| c.get("revPct")).and_then(Value::as_u64).unwrap_or(0).min(100);
        let q_best = row.and_then(|c| c.get("quizBest")).and_then(Value::as_u64);
        let q_ans = row.and_then(|c| c.get("quizAnsweredPct")).and_then(Value::as_u64).unwrap_or(0);
        let q_att = row.and_then(|c| c.get("quizAttempts")).and_then(Value::as_u64).unwrap_or(0);
        let ex_d = row.and_then(|c| c.get("exercisesDone")).and_then(Value::as_u64).unwrap_or(0) as usize;
        let sc = chapter_scope(meta, rev > 0, q_att > 0 || q_ans > 0, ex_d);
        let qz = q_best.unwrap_or(q_ans).min(100);
        let worked = rev > 0 || q_att > 0 || q_ans > 0 || ex_d > 0;
        (chapter_completion_pct(rev, sc.has_rev, qz, sc.has_quiz, ex_d, sc.ex_total, sc.has_ex), worked)
    };

    let programme: Vec<&Value> = class_doc
        .and_then(|d| d.get("chapters"))
        .and_then(Value::as_array)
        .map(|a| a.iter().filter(|c| c.get("id").and_then(Value::as_str).is_some_and(|s| !s.is_empty())).collect())
        .unwrap_or_default();

    if !programme.is_empty() {
        let mut sum = 0u64;
        let mut started = 0u64;
        for meta in &programme {
            let chid = meta.get("id").and_then(Value::as_str).unwrap_or("");
            let (pct, worked) = completion(row_for(chid), Some(meta));
            sum += pct;
            started += u64::from(worked);
        }
        let n = programme.len() as u64;
        return ProgrammeProgress { pct: div_round(sum, n).unwrap_or(0).min(100), chapters_total: n, chapters_started: started, exact: true };
    }

    // Programme inconnu : moyenne sur les chapitres travaillés de la classe (hors examens).
    let mut sum = 0u64;
    let mut n = 0u64;
    for c in rows {
        let chid = c.get("chapterId").and_then(Value::as_str).unwrap_or("");
        let cid = c.get("classId").and_then(Value::as_str).unwrap_or("");
        if chid.is_empty() || chid.starts_with("exam-") || (!class_id.is_empty() && !cid.is_empty() && cid != class_id) {
            continue;
        }
        let (pct, worked) = completion(Some(c), None);
        if worked {
            sum += pct;
            n += 1;
        }
    }
    ProgrammeProgress { pct: div_round(sum, n).unwrap_or(0).min(100), chapters_total: 0, chapters_started: n, exact: false }
}

/// Opération `class-pilotage-sensors` :
/// Calcule les capteurs temps réel des élèves d'une classe sur le chapitre piloté
/// (révision %, meilleur quiz, statut de chaque exercice prescrit, statut global).
pub fn op_class_pilotage_sensors(req: &Value) -> Value {
    let class_id = req.get("classId").and_then(Value::as_str).unwrap_or("");
    let chapter_id = req.get("chapterId").and_then(Value::as_str).unwrap_or("");
    let prescribed = req
        .get("prescribedExercises")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let records = req
        .get("records")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let now_ms = req.get("nowMs").and_then(Value::as_u64).unwrap_or(0);

    let prescribed_ids: Vec<String> = prescribed
        .iter()
        .filter_map(|p| {
            p.as_str()
                .or_else(|| p.get("id").and_then(Value::as_str))
                .map(|s| s.trim().to_string())
        })
        .filter(|s| !s.is_empty())
        .collect();
    // L'appelant connaît le contenu du chapitre. Les volets absents ne doivent
    // pas être comptés comme des activités à 0 % dans la moyenne.
    let has_revision = req.get("hasRevision").and_then(Value::as_bool).unwrap_or(true);
    let has_quiz = req.get("hasQuiz").and_then(Value::as_bool).unwrap_or(true);
    let has_exercises = req.get("hasExercises").and_then(Value::as_bool).unwrap_or(true);
    let exercise_total = req.get("exerciseTotal").and_then(Value::as_u64).unwrap_or(0) as usize;

    let mut rows: Vec<Value> = Vec::new();
    let mut validated_count = 0usize;
    let mut in_progress_count = 0usize;
    let mut not_started_count = 0usize;
    let mut rev_sum: u64 = 0;
    let mut quiz_sum: u64 = 0;
    let mut quiz_cnt: u64 = 0;

    for rec in records {
        let sid = rec
            .get("studentId")
            .or_else(|| rec.get("uid"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let name = rec
            .get("name")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Élève");
        let contact = rec
            .get("phone")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| rec.get("email").and_then(Value::as_str).filter(|s| !s.is_empty()))
            .unwrap_or("");
        let auth_provider = rec
            .get("authProvider")
            .and_then(Value::as_str)
            .unwrap_or("local");

        let rev_pct = rec.get("revPct").and_then(Value::as_u64).unwrap_or(0).min(100);
        let quiz_best = rec.get("quizBest").and_then(Value::as_u64).map(|v| v.min(100));
        let quiz_attempts = rec.get("quizAttempts").and_then(Value::as_u64).unwrap_or(0);
        let quiz_ans = rec.get("quizAnsweredPct").and_then(Value::as_u64).unwrap_or(0).min(100);
        let ex_map = rec.get("exercises").and_then(Value::as_object);
        let ex_done = rec
            .get("exercisesDone")
            .and_then(Value::as_u64)
            .map(|n| n as usize)
            .unwrap_or_else(|| {
                ex_map
                    .map(|m| {
                        m.values()
                            .filter(|v| v.get("evaluated").and_then(Value::as_str).is_some())
                            .count()
                    })
                    .unwrap_or(0)
            });
        let exercises_need_review = ex_map
            .map(|m| m.values().any(|exercise| {
                matches!(
                    exercise.get("evaluated").and_then(Value::as_str).unwrap_or(""),
                    "hard" | "difficile" | "review"
                )
            }))
            .unwrap_or(false);
        let last_at = rec.get("lastActiveAt").and_then(Value::as_u64).unwrap_or(0);

        let mut prescribed_results: Vec<Value> = Vec::new();
        let mut prescribed_done = 0usize;
        let mut prescribed_review = 0usize;
        for pid in &prescribed_ids {
            let eval_str = ex_map
                .and_then(|m| m.get(pid))
                .and_then(|e| e.get("evaluated"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let code = match eval_str {
                "easy" | "facile" | "mastered" => {
                    prescribed_done += 1;
                    "ok"
                }
                "medium" | "moyen" | "correct" | "partial" => {
                    prescribed_done += 1;
                    "mid"
                }
                "hard" | "difficile" | "review" => {
                    prescribed_done += 1;
                    prescribed_review += 1;
                    "hard"
                }
                _ => "todo",
            };
            prescribed_results.push(json!({
                "id": pid.as_str(),
                "status": code,
                "label": eval_label_fr(eval_str),
            }));
        }

        let ex_target = if !prescribed_ids.is_empty() {
            prescribed_ids.len()
        } else if exercise_total > 0 {
            exercise_total
        } else {
            ex_done.max(4)
        };
        let ex_counted = if !prescribed_ids.is_empty() {
            prescribed_done
        } else {
            ex_done
        };
        let completion = chapter_completion_pct(
            rev_pct,
            has_revision,
            quiz_best.unwrap_or(quiz_ans),
            has_quiz,
            ex_counted,
            ex_target,
            has_exercises || !prescribed_ids.is_empty(),
        );

        let prescribed_valid = if prescribed_ids.is_empty() {
            !exercises_need_review
        } else {
            prescribed_done == prescribed_ids.len() && prescribed_review == 0
        };
        let status = if (completion >= 80 && prescribed_valid)
            || (has_quiz
                && has_revision
                && quiz_best.unwrap_or(0) >= 70
                && rev_pct >= 60
                && prescribed_valid)
        {
            validated_count += 1;
            "valide"
        } else if rev_pct > 0 || quiz_attempts > 0 || quiz_ans > 0 || ex_done > 0 {
            in_progress_count += 1;
            "en_cours"
        } else {
            not_started_count += 1;
            "non_commence"
        };

        rev_sum += rev_pct;
        if has_quiz
            && let Some(q_score) = quiz_best.or_else(|| (quiz_ans > 0).then_some(quiz_ans)) {
                quiz_sum += q_score;
                quiz_cnt += 1;
            }

        rows.push(json!({
            "studentId": sid,
            "name": name,
            "contact": contact,
            "authProvider": auth_provider,
            "revPct": rev_pct,
            "quizBestPct": quiz_best,
            "quizAttempts": quiz_attempts,
            "quizAnsweredPct": quiz_ans,
            "exercisesDone": ex_done,
            "prescribedDone": prescribed_done,
            "prescribedTotal": prescribed_ids.len(),
            "prescribedResults": prescribed_results,
            "completionPct": completion,
            "status": status,
            "lastActiveAt": last_at,
            "lastActiveLabel": format_relative_fr(last_at, now_ms),
        }));
    }

    rows.sort_by(|a, b| {
        let cmp = b["completionPct"]
            .as_u64()
            .unwrap_or(0)
            .cmp(&a["completionPct"].as_u64().unwrap_or(0));
        if cmp != Ordering::Equal {
            cmp
        } else {
            a["name"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .cmp(&b["name"].as_str().unwrap_or("").to_lowercase())
        }
    });

    let total = rows.len();
    let total_u = total as u64;
    let avg_rev = div_round(rev_sum, total_u).unwrap_or(0);
    let avg_quiz = div_round(quiz_sum, quiz_cnt);
    let validated_pct = div_round(validated_count as u64 * 100, total_u).unwrap_or(0);

    json!({
        "ok": true,
        "engine": "json",
        "classId": class_id,
        "chapterId": chapter_id,
        "summary": {
            "totalStudents": total,
            "validatedCount": validated_count,
            "inProgressCount": in_progress_count,
            "notStartedCount": not_started_count,
            "validatedPct": validated_pct,
            "avgRevPct": if has_revision { json!(avg_rev) } else { Value::Null },
            "avgQuizPct": avg_quiz,
            "quizParticipants": quiz_cnt,
        },
        "rows": rows,
    })
}

/// Opération `unify-admin-users` :
/// Fusionne l'annuaire (`store.users`) et les résumés cloud temps réel (`store.students_summary`),
/// déduplique par identifiant / téléphone / email, calcule les compteurs globaux et applique
/// recherche multi-champs + filtres (rôle, classe) + tri déterministe.
pub fn op_unify_admin_users(req: &Value) -> Value {
    let users = req
        .get("users")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let summaries = req
        .get("studentsSummary")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let query = req.get("query").and_then(Value::as_str).unwrap_or("").trim();
    let role_filter = req
        .get("roleFilter")
        .and_then(Value::as_str)
        .unwrap_or("all")
        .trim();
    let class_filter = req
        .get("classFilter")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let sort_key = req
        .get("sortKey")
        .and_then(Value::as_str)
        .unwrap_or("lastActive")
        .trim();
    let sort_asc = req
        .get("sortDir")
        .and_then(Value::as_str)
        .map(|s| s == "asc")
        .unwrap_or(false);
    let now_ms = req.get("nowMs").and_then(Value::as_u64).unwrap_or(0);
    let class_docs = req.get("classDocs").and_then(Value::as_object);
    let programme_of = |cloud: &Value, class_id: &str| -> ProgrammeProgress {
        let cid = if class_id.is_empty() { cloud.get("classId").and_then(Value::as_str).unwrap_or("") } else { class_id };
        let mut c = cloud.clone();
        if !cid.is_empty() {
            c["classId"] = json!(cid);
        }
        summary_programme(&c, class_docs.and_then(|m| m.get(cid)))
    };

    // Index des résumés cloud par id, téléphone normalisé, et email
    let mut sum_by_id: BTreeMap<String, Value> = BTreeMap::new();
    let mut sum_by_phone: BTreeMap<String, String> = BTreeMap::new();
    let mut sum_by_email: BTreeMap<String, String> = BTreeMap::new();

    for s in summaries {
        let sid = s.get("studentId").and_then(Value::as_str).unwrap_or("").trim();
        if sid.is_empty() {
            continue;
        }
        sum_by_id.insert(sid.to_string(), s.clone());
        let ph = phone_digits(s.get("phone").and_then(Value::as_str).unwrap_or(""));
        if ph.len() >= 8 {
            sum_by_phone.insert(ph, sid.to_string());
        }
        let em = s
            .get("email")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_lowercase();
        if !em.is_empty() {
            sum_by_email.insert(em, sid.to_string());
        }
    }

    let mut unified: Vec<Value> = Vec::new();
    let mut matched_summary_ids: BTreeSet<String> = BTreeSet::new();

    for u in users {
        let uid = u.get("id").and_then(Value::as_str).unwrap_or("").trim();
        if uid.is_empty() {
            continue;
        }
        let u_phone_raw = u.get("phone").and_then(Value::as_str).unwrap_or("").trim();
        let u_phone_clean = if u_phone_raw == "—" { "" } else { u_phone_raw };
        let u_email = u.get("email").and_then(Value::as_str).unwrap_or("").trim();

        let matched_sid = if sum_by_id.contains_key(uid) {
            Some(uid.to_string())
        } else {
            let ph_d = phone_digits(u_phone_clean);
            if ph_d.len() >= 8 {
                sum_by_phone.get(&ph_d).cloned()
            } else if !u_email.is_empty() {
                sum_by_email.get(&u_email.to_lowercase()).cloned()
            } else {
                None
            }
        };

        let cloud = matched_sid.as_ref().and_then(|sid| {
            matched_summary_ids.insert(sid.clone());
            sum_by_id.get(sid)
        });

        let name = u
            .get("name")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| cloud.and_then(|c| c.get("name").and_then(Value::as_str)))
            .unwrap_or("Compte")
            .trim();
        let class_id = u
            .get("classId")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| cloud.and_then(|c| c.get("classId").and_then(Value::as_str)))
            .unwrap_or("");
        let phone = if !u_phone_clean.is_empty() {
            u_phone_clean
        } else {
            cloud.and_then(|c| c.get("phone").and_then(Value::as_str)).unwrap_or("")
        };
        let email = if !u_email.is_empty() {
            u_email
        } else {
            cloud.and_then(|c| c.get("email").and_then(Value::as_str)).unwrap_or("")
        };
        let role = u.get("role").and_then(Value::as_str).unwrap_or("student");
        let status = u.get("status").and_then(Value::as_str).unwrap_or("approved");
        let prof_id = u.get("profId").and_then(Value::as_str).unwrap_or("");
        let created_at = u.get("createdAt").and_then(Value::as_u64).unwrap_or(0);
        let auth_provider = u
            .get("authProvider")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| cloud.and_then(|c| c.get("authProvider").and_then(Value::as_str)))
            .unwrap_or(if !phone.is_empty() {
                "phone"
            } else if !email.is_empty() {
                "google"
            } else {
                "local"
            });

        let last_active_at = cloud
            .and_then(|c| c.get("lastActiveAt").and_then(Value::as_u64))
            .unwrap_or(created_at);
        let chapters_count = cloud
            .and_then(|c| c.get("chaptersCount").and_then(Value::as_u64))
            .unwrap_or(0);
        let quiz_attempts = cloud
            .and_then(|c| c.get("quizAttempts").and_then(Value::as_u64))
            .unwrap_or(0);
        let exercises_done = cloud
            .and_then(|c| c.get("exercisesDone").and_then(Value::as_u64))
            .unwrap_or(0);
        let blanks_count = cloud
            .and_then(|c| c.get("blanksCount").and_then(Value::as_u64))
            .unwrap_or(0);
        let cadre_mastered = cloud
            .and_then(|c| c.get("cadreMastered").and_then(Value::as_u64))
            .unwrap_or(0);
        let prog = cloud.map(|c| programme_of(c, class_id)).unwrap_or_else(|| ProgrammeProgress {
            chapters_total: class_docs
                .and_then(|m| m.get(class_id))
                .and_then(|d| d.get("chapters"))
                .and_then(Value::as_array)
                .map(|a| a.len() as u64)
                .unwrap_or(0),
            exact: class_docs.is_some_and(|m| m.contains_key(class_id)),
            ..ProgrammeProgress::default()
        });

        unified.push(json!({
            "id": uid,
            "studentId": matched_sid.unwrap_or_else(|| uid.to_string()),
            "name": name,
            "phone": phone,
            "email": email,
            "classId": class_id,
            "school": cloud.and_then(|c| c.get("school").and_then(Value::as_str)).unwrap_or(""),
            "role": role,
            "status": status,
            "profId": prof_id,
            "authProvider": auth_provider,
            "hasCloud": cloud.is_some(),
            "inDirectory": true,
            "createdAt": created_at,
            "lastActiveAt": last_active_at,
            "lastActiveLabel": format_relative_fr(last_active_at, now_ms),
            "chaptersCount": chapters_count,
            "quizAttempts": quiz_attempts,
            "exercisesDone": exercises_done,
            "blanksCount": blanks_count,
            "cadreMastered": cadre_mastered,
            "progressPct": prog.pct,
            "programmeChapters": prog.chapters_total,
            "programmeStarted": prog.chapters_started,
            "progressExact": prog.exact,
        }));
    }

    // Ajoute les élèves synchronisés Cloud (ex. Google Sign-In) absents de `store.users`
    for (sid, cloud) in &sum_by_id {
        if matched_summary_ids.contains(sid) {
            continue;
        }
        let name = cloud.get("name").and_then(Value::as_str).unwrap_or("Élève");
        let phone = cloud.get("phone").and_then(Value::as_str).unwrap_or("");
        let email = cloud.get("email").and_then(Value::as_str).unwrap_or("");
        let class_id = cloud.get("classId").and_then(Value::as_str).unwrap_or("");
        let auth_provider = cloud
            .get("authProvider")
            .and_then(Value::as_str)
            .unwrap_or(if !phone.is_empty() {
                "phone"
            } else if !email.is_empty() {
                "google"
            } else {
                "local"
            });
        let last_active_at = cloud.get("lastActiveAt").and_then(Value::as_u64).unwrap_or(0);
        let prog = programme_of(cloud, class_id);

        unified.push(json!({
            "id": sid.as_str(),
            "studentId": sid.as_str(),
            "name": name,
            "phone": phone,
            "email": email,
            "classId": class_id,
            "school": cloud.get("school").and_then(Value::as_str).unwrap_or(""),
            "role": "student",
            "status": "approved",
            "profId": "",
            "authProvider": auth_provider,
            "hasCloud": true,
            "inDirectory": false,
            "createdAt": 0,
            "lastActiveAt": last_active_at,
            "lastActiveLabel": format_relative_fr(last_active_at, now_ms),
            "chaptersCount": cloud.get("chaptersCount").and_then(Value::as_u64).unwrap_or(0),
            "quizAttempts": cloud.get("quizAttempts").and_then(Value::as_u64).unwrap_or(0),
            "exercisesDone": cloud.get("exercisesDone").and_then(Value::as_u64).unwrap_or(0),
            "blanksCount": cloud.get("blanksCount").and_then(Value::as_u64).unwrap_or(0),
            "cadreMastered": cloud.get("cadreMastered").and_then(Value::as_u64).unwrap_or(0),
            "progressPct": prog.pct,
            "programmeChapters": prog.chapters_total,
            "programmeStarted": prog.chapters_started,
            "progressExact": prog.exact,
        }));
    }

    // Compteurs globaux (avant filtres)
    let mut count_profs = 0usize;
    let mut count_students = 0usize;
    let mut count_pending = 0usize;
    let mut count_active_7d = 0usize;
    let mut count_cloud = 0usize;
    for row in &unified {
        let role = row["role"].as_str().unwrap_or("student");
        let status = row["status"].as_str().unwrap_or("approved");
        if status == "pending" {
            count_pending += 1;
        } else if role == "prof" {
            count_profs += 1;
        } else {
            count_students += 1;
        }
        if row["hasCloud"].as_bool() == Some(true) {
            count_cloud += 1;
        }
        let last_at = row["lastActiveAt"].as_u64().unwrap_or(0);
        if last_at > 0 && now_ms >= last_at && now_ms - last_at <= 7 * DAY_MS {
            count_active_7d += 1;
        }
    }

    // Filtrage multi-facettes
    let q_norm = norm_text(query);
    let mut filtered: Vec<Value> = unified
        .into_iter()
        .filter(|row| {
            let role = row["role"].as_str().unwrap_or("student");
            let status = row["status"].as_str().unwrap_or("approved");
            let role_ok = match role_filter {
                "prof" => role == "prof" && status != "pending",
                "student" => role != "prof" && status != "pending",
                "pending" => status == "pending",
                _ => true,
            };
            if !role_ok {
                return false;
            }
            if !class_filter.is_empty() && row["classId"].as_str().unwrap_or("") != class_filter {
                return false;
            }
            if !q_norm.is_empty() {
                let hay = format!(
                    "{} {} {} {} {} {}",
                    row["name"].as_str().unwrap_or(""),
                    row["phone"].as_str().unwrap_or(""),
                    row["email"].as_str().unwrap_or(""),
                    row["classId"].as_str().unwrap_or(""),
                    row["school"].as_str().unwrap_or(""),
                    row["id"].as_str().unwrap_or(""),
                );
                if !norm_text(&hay).contains(&q_norm) {
                    return false;
                }
            }
            true
        })
        .collect();

    // Tri déterministe
    filtered.sort_by(|a, b| {
        let ord = match sort_key {
            "name" => a["name"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .cmp(&b["name"].as_str().unwrap_or("").to_lowercase()),
            "progress" => a["progressPct"]
                .as_u64()
                .unwrap_or(0)
                .cmp(&b["progressPct"].as_u64().unwrap_or(0)),
            "registered" => a["createdAt"]
                .as_u64()
                .unwrap_or(0)
                .cmp(&b["createdAt"].as_u64().unwrap_or(0)),
            _ => a["lastActiveAt"]
                .as_u64()
                .unwrap_or(0)
                .cmp(&b["lastActiveAt"].as_u64().unwrap_or(0)),
        };
        let directed = if sort_asc { ord } else { ord.reverse() };
        if directed != Ordering::Equal {
            directed
        } else {
            a["name"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .cmp(&b["name"].as_str().unwrap_or("").to_lowercase())
        }
    });

    json!({
        "ok": true,
        "engine": "json",
        "counts": {
            "total": count_profs + count_students + count_pending,
            "profs": count_profs,
            "students": count_students,
            "pending": count_pending,
            "active7d": count_active_7d,
            "cloud": count_cloud,
            "filtered": filtered.len(),
        },
        "rows": filtered,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La « Progression globale » de la liste des comptes (résumé compact) et celle du
    /// portfolio (dossier complet) sont la même moyenne sur tout le programme.
    #[test]
    fn list_and_portfolio_share_programme_progress() {
        let now = 1_750_000_000_000u64;
        let class_doc = json!({ "id": "c1", "chapters": [
            { "id": "a", "title": "A", "revisions": [{ "path": "data/c1/a/r.json" }], "quizzes": [{ "id": "q" }], "exerciseCount": 3,
              "exercises": [{ "id": "a1" }, { "id": "a2" }, { "id": "a3" }] },
            { "id": "b", "title": "B", "revisions": [{ "path": "data/c1/b/r.json" }], "quizzes": [{ "id": "q" }], "exerciseCount": 10 },
            { "id": "c", "title": "C", "revisions": [{ "path": "data/c1/c/r.json" }], "quizzes": [], "exerciseCount": 0 },
            { "id": "d", "title": "D", "revisions": [], "quizzes": [{ "id": "q" }], "exerciseCount": 2 }
        ]});
        let record = json!({
            "uid": "s1",
            "profile": { "classId": "c1" },
            "progress-revision": {
                "c1::a": { "sheets": { "data/c1/a/r.json": 100 }, "lastActiveAt": now - 1000 },
                "c1::c": { "sheets": { "data/c1/c/r.json": 50 }, "lastActiveAt": now - 2000 }
            },
            "progress-quiz": { "c1::a": { "answeredPct": 100, "history": [{ "at": now - 900, "pct": 80, "score": 8, "total": 10 }] } },
            "progress-exercises": {
                "c1::a": { "exercises": { "a1": { "evaluated": "easy", "lastActiveAt": now - 800 }, "a2": { "evaluated": "hard", "lastActiveAt": now - 700 } } },
                "c1::exam-2024-n": { "exercises": { "e1": { "evaluated": "easy" } } }
            }
        });
        let pf = op_student_portfolio(&json!({ "nowMs": now, "student": { "id": "s1" }, "record": record, "classDoc": class_doc }));
        // A : (100 + 80 + 2/3) / 3 = 82 ; C : fiche seule à 50 ; B, D : 0 → (82 + 50) / 4 = 33.
        assert_eq!(pf["overview"]["globalCompletionPct"], 33);
        assert_eq!(pf["overview"]["chaptersTotal"], 4);

        // Résumé tel que produit par `summarizeStudent` (api/_crdt.js).
        let summary = json!({ "studentId": "s1", "classId": "c1", "chapters": [
            { "classId": "c1", "chapterId": "a", "revPct": 100, "quizBest": 80, "quizAttempts": 1, "quizAnsweredPct": 100, "exercisesDone": 2 },
            { "classId": "c1", "chapterId": "c", "revPct": 50, "quizBest": null, "quizAttempts": 0, "quizAnsweredPct": 0, "exercisesDone": 0 },
            { "classId": "c1", "chapterId": "exam-2024-n", "revPct": 0, "quizBest": null, "quizAttempts": 0, "quizAnsweredPct": 0, "exercisesDone": 1 }
        ]});
        let p = summary_programme(&summary, Some(&class_doc));
        assert_eq!((p.pct, p.chapters_total, p.chapters_started, p.exact), (33, 4, 2, true));
        let users = op_unify_admin_users(&json!({
            "users": [], "studentsSummary": [summary], "classDocs": { "c1": class_doc }, "nowMs": now
        }));
        assert_eq!(users["rows"][0]["progressPct"], 33);
        assert_eq!(users["rows"][0]["programmeChapters"], 4);

        // Catalogue : les exercices non commencés sont listés ; activité et synthèse exercices.
        let a = pf["chapters"].as_array().unwrap().iter().find(|c| c["chapterId"] == "a").unwrap().clone();
        let cat = a["exerciseCatalog"].as_array().unwrap();
        assert_eq!(cat.len(), 3);
        assert_eq!(cat[2]["status"], "todo");
        assert_eq!(cat[1]["label"], "À revoir");
        assert_eq!(pf["exercisesOverview"]["catalogTotal"], 15);
        assert_eq!(pf["exercisesOverview"]["toRetry"].as_array().unwrap().len(), 1);
        assert!(pf["activity"]["totalEvents"].as_u64().unwrap() >= 4);
        assert_eq!(pf["activity"]["streakCurrent"], 1);
    }

    #[test]
    fn streaks_count_consecutive_local_days() {
        let days: BTreeSet<u64> = [10, 11, 12, 15, 16].into_iter().collect();
        assert_eq!(streaks(&days, 16), (2, 3));
        assert_eq!(streaks(&days, 17), (2, 3));
        assert_eq!(streaks(&days, 18), (0, 3));
    }

    #[test]
    fn portfolio_computes_chapters_comparison_diagnostic_and_report() {
        let now = 1_750_000_000_000u64;
        let req = json!({
            "nowMs": now,
            "student": { "id": "st-1", "name": "Yasmine Idrissi", "classId": "2eme-bac-sc-math", "phone": "+212612345678" },
            "record": {
                "uid": "st-1",
                "phone": "+212612345678",
                "updatedAt": now - 3_600_000,
                "profile": { "firstName": "Yasmine", "lastName": "Idrissi", "classId": "2eme-bac-sc-math", "school": "Lycée Mohammed V" },
                "progress-revision": {
                    "2eme-bac-sc-math::limites-continuite": {
                        "sheets": { "data/2eme-bac-sc-math/limites-continuite/rev.json": 90 },
                        "blanks": { "b1": true, "b2": true },
                        "lastActiveAt": now - 7_200_000
                    },
                    "2eme-bac-sc-math::derivation": {
                        "sheets": { "data/2eme-bac-sc-math/derivation/rev.json": 65 },
                        "blanks": { "b3": true },
                        "lastActiveAt": now - 3_600_000
                    }
                },
                "progress-quiz": {
                    "2eme-bac-sc-math::limites-continuite": {
                        "answeredPct": 100,
                        "history": [{ "at": now - 5_000_000, "score": 9, "total": 10, "pct": 90, "durationSec": 240 }],
                        "lastActiveAt": now - 5_000_000
                    },
                    "2eme-bac-sc-math::derivation": {
                        "answeredPct": 100,
                        "history": [{ "at": now - 3_000_000, "score": 4, "total": 10, "pct": 40, "durationSec": 300 }],
                        "lastActiveAt": now - 3_000_000
                    }
                },
                "progress-exercises": {
                    "2eme-bac-sc-math::limites-continuite": {
                        "exercises": {
                            "ex-1": { "evaluated": "easy", "durationSec": 420 },
                            "ex-2": { "evaluated": "medium", "durationSec": 600 },
                            "ex-3": { "evaluated": "easy", "durationSec": 300 },
                            "ex-4": { "evaluated": "easy", "durationSec": 280 }
                        }
                    },
                    "2eme-bac-sc-math::derivation": {
                        "exercises": {
                            "ex-1": { "evaluated": "hard", "durationSec": 900 }
                        }
                    }
                },
                "progress-core": {
                    "masteredSkills": { "2eme-bac-sc-math": ["sk-1", "sk-2", "sk-3"] },
                    "concours": { "ENSA": { "simulation": { "attempts": 2, "bestPct": 85, "lastAt": now - 86_400_000 } } }
                }
            },
            "classDoc": {
                "id": "2eme-bac-sc-math",
                "chapters": [
                    { "id": "limites-continuite", "title": "Limites et continuité", "revisions": [{ "path": "data/2eme-bac-sc-math/limites-continuite/rev.json", "title": "Cours" }] },
                    { "id": "derivation", "title": "Dérivation", "revisions": [{ "path": "data/2eme-bac-sc-math/derivation/rev.json", "title": "Cours" }] },
                    { "id": "suites", "title": "Suites numériques", "revisions": [{ "path": "data/2eme-bac-sc-math/suites/rev.json", "title": "Cours" }] }
                ]
            },
            "classmates": [
                { "studentId": "st-empty", "classId": "2eme-bac-sc-math", "chaptersCount": 0, "quizAttempts": 0, "exercisesDone": 0, "cadreMastered": 0 },
                { "studentId": "st-2", "classId": "2eme-bac-sc-math", "chaptersCount": 1, "quizAttempts": 1, "exercisesDone": 2, "cadreMastered": 1,
                  "chapters": [{ "revPct": 40, "quizBest": 50, "exercisesDone": 2 }] }
            ]
        });

        let out = op_student_portfolio(&req);
        assert_eq!(out["ok"], true);
        assert_eq!(out["overview"]["chaptersTotal"], 3);
        assert_eq!(out["overview"]["chaptersStarted"], 2);
        assert_eq!(out["overview"]["chaptersValidated"], 1);
        assert_eq!(out["overview"]["totalExercisesDone"], 5);
        assert_eq!(out["overview"]["cadreMastered"], 3);
        // st-empty doit être ignoré : cohorte = 2 (st-1 + st-2)
        assert_eq!(out["comparison"]["cohortSize"], 2);
        assert_eq!(out["comparison"]["studentRank"], 1);
        // Diagnostic détecte Limites en point fort et Dérivation en point à consolider
        assert_eq!(out["diagnostic"]["strengths"].as_array().unwrap().len(), 1);
        assert_eq!(out["diagnostic"]["weakPoints"].as_array().unwrap().len(), 1);
        assert_eq!(out["concours"]["schoolsCount"], 1);
        assert!(out["reportText"].as_str().unwrap().contains("Yasmine Idrissi"));
        assert!(out["reportText"].as_str().unwrap().contains("#1 / 2"));
    }

    #[test]
    fn portfolio_reports_hint_autonomy_and_readable_exam_titles() {
        let now = 1_750_000_000_000u64;
        let req = json!({
            "nowMs": now,
            "student": { "id": "st-h", "name": "Test", "classId": "2eme-bac-sc-ex" },
            "record": {
                "uid": "st-h",
                "progress-exercises": {
                    "2eme-bac-sc-ex::logarithmes": { "exercises": {
                        "a": { "evaluated": "easy", "durationSec": 300, "hintsUsed": 0, "hintsAll": false },
                        "b": { "evaluated": "medium", "durationSec": 300, "hintsUsed": 2, "hintsAll": false },
                        "c": { "evaluated": "hard", "durationSec": 300, "hintsUsed": 0, "hintsAll": true },
                        "d": { "evaluated": "easy", "durationSec": 300 }
                    }},
                    "2eme-bac-sc-ex::exam-nat_2023_normale": { "exercises": {
                        "ex1": { "evaluated": "medium", "durationSec": 900, "hintsUsed": 1, "hintsAll": false }
                    }}
                }
            },
            "classDoc": { "id": "2eme-bac-sc-ex", "chapters": [{ "id": "logarithmes", "title": "Logarithmes" }] }
        });
        let out = op_student_portfolio(&req);
        let chs = out["chapters"].as_array().expect("chapters");
        let log = chs.iter().find(|c| c["chapterId"] == "logarithmes").expect("log chapter");
        assert_eq!(log["exercisesAutonomous"], 1, "only « a » is autonomous: {log}");
        assert_eq!(log["exercisesHintsUsed"], 2);
        assert_eq!(log["isExam"], false);
        let items = log["exercises"].as_array().unwrap();
        let label = |id: &str| items.iter().find(|e| e["id"] == id).unwrap()["hintsLabel"].clone();
        assert_eq!(label("a"), "Sans indice");
        assert_eq!(label("b"), "Plusieurs indices");
        assert_eq!(label("c"), "Tous les indices affichés");
        assert_eq!(label("d"), "", "older records stay unknown, not « sans indice »");
        let exam = chs.iter().find(|c| c["chapterId"] == "exam-nat_2023_normale").expect("exam chapter");
        assert_eq!(exam["isExam"], true);
        assert_eq!(exam["title"], "Examen national 2023 — normale");
    }

    #[test]
    fn portfolio_separates_study_from_sync_and_exams_from_programme() {
        let day = 86_400_000u64;
        let now = 1_750_000_000_000u64;
        // Compte synchronisé il y a 1 h mais jamais étudié : pas d'« activité » fictive.
        let fresh = op_student_portfolio(&json!({
            "nowMs": now,
            "student": { "id": "n", "classId": "c", "createdAt": now - 3 * day },
            "record": { "uid": "n", "updatedAt": now - 3_600_000 },
            "classDoc": { "chapters": [{ "id": "a", "title": "A" }, { "id": "b", "title": "B" }] }
        }));
        assert_eq!(fresh["overview"]["lastActiveAt"], 0);
        assert_eq!(fresh["overview"]["lastActiveLabel"], "Jamais");
        assert_eq!(fresh["overview"]["lastSeenLabel"], "Il y a 1 h");
        assert_eq!(fresh["overview"]["createdLabel"], "Il y a 3 j");
        assert_eq!(fresh["overview"]["activeDays"], 0);
        assert_eq!(fresh["nextStep"]["kind"], "start");
        assert_eq!(fresh["nextStep"]["title"], "A");

        let out = op_student_portfolio(&json!({
            "nowMs": now,
            "student": { "id": "s", "classId": "c" },
            "record": {
                "uid": "s",
                "updatedAt": now,
                "progress-revision": { "c::a": { "sheets": { "a.json": 100 }, "lastActiveAt": now - 2 * day } },
                "progress-quiz": { "c::a": { "history": [
                    { "at": now - 2 * day, "pct": 40, "score": 4, "total": 10 },
                    { "at": now - day, "pct": 50, "score": 5, "total": 10 }
                ], "lastActiveAt": now - day } },
                "progress-exercises": { "c::exam-nat_2023_normale": { "exercises": {
                    "ex1": { "evaluated": "medium", "lastActiveAt": now - 40 * day }
                }}}
            },
            "classDoc": { "chapters": [
                { "id": "a", "title": "A", "revisions": [{ "path": "a.json", "title": "Cours" }] },
                { "id": "b", "title": "B" }
            ] }
        }));
        let ov = &out["overview"];
        assert_eq!(ov["chaptersTotal"], 2, "exam sessions stay out of the programme: {ov}");
        assert_eq!(ov["chaptersStarted"], 1);
        assert_eq!(ov["examsCount"], 1);
        assert_eq!(ov["activeDays"], 3);
        assert_eq!(ov["activeDays30"], 2);
        assert_eq!(ov["lastActiveLabel"], "Hier");
        // Deux échecs récents : le chapitre est fragile, la révision passe avant tout.
        assert_eq!(out["nextStep"]["kind"], "review");
        assert_eq!(out["nextStep"]["key"], "c::a");
        let tl = out["timeline"].as_array().unwrap();
        assert_eq!(tl[0]["kind"], "quiz");
        assert_eq!(tl[0]["pct"], 50);
        assert_eq!(tl.last().unwrap()["isExam"], true);
    }

    #[test]
    fn pilotage_sensors_aggregates_prescribed_exercises_and_statuses() {
        let req = json!({
            "classId": "2eme-bac-sc-math",
            "chapterId": "suites",
            "prescribedExercises": [{ "id": "ex-1", "minutes": 15 }, { "id": "ex-2", "minutes": 20 }],
            "nowMs": 1_750_000_000_000u64,
            "records": [
                {
                    "studentId": "s1", "name": "Amine", "revPct": 90, "quizBest": 85, "quizAttempts": 2,
                    "exercises": { "ex-1": { "evaluated": "easy" }, "ex-2": { "evaluated": "medium" } }
                },
                {
                    "studentId": "s2", "name": "Salma", "revPct": 45, "quizBest": null, "quizAttempts": 0, "quizAnsweredPct": 30,
                    "exercises": { "ex-1": { "evaluated": "hard" } }
                },
                {
                    "studentId": "s3", "name": "Omar", "revPct": 0, "quizBest": null, "quizAttempts": 0, "exercises": {}
                }
            ]
        });
        let out = op_class_pilotage_sensors(&req);
        assert_eq!(out["summary"]["totalStudents"], 3);
        assert_eq!(out["summary"]["validatedCount"], 1);
        assert_eq!(out["summary"]["inProgressCount"], 1);
        assert_eq!(out["summary"]["notStartedCount"], 1);
        assert_eq!(out["rows"][0]["name"], "Amine");
        assert_eq!(out["rows"][0]["status"], "valide");
        assert_eq!(out["rows"][1]["status"], "en_cours");
        assert_eq!(out["rows"][2]["status"], "non_commence");
    }

    #[test]
    fn unify_users_merges_directory_and_cloud_without_duplicates() {
        let now = 1_750_000_000_000u64;
        let req = json!({
            "nowMs": now,
            "users": [
                { "id": "u-prof", "name": "Prof Karim", "role": "prof", "status": "approved", "classId": "2eme-bac-sc-math" },
                { "id": "st-p-1", "name": "Nadia B", "phone": "+212611223344", "role": "student", "status": "approved", "classId": "2eme-bac-sc-math" },
                { "id": "u-wait", "name": "Sami Attente", "role": "student", "status": "pending", "classId": "1ere-bac-sc-math" }
            ],
            "studentsSummary": [
                { "studentId": "st-p-1", "name": "Nadia B", "phone": "+212611223344", "classId": "2eme-bac-sc-math", "chaptersCount": 3, "quizAttempts": 4, "exercisesDone": 6, "lastActiveAt": now - 1000 },
                { "studentId": "g-uid-9", "name": "Google Student", "email": "g@example.com", "classId": "2eme-bac-sc-math", "chaptersCount": 2, "quizAttempts": 2, "exercisesDone": 3, "lastActiveAt": now - 2000 }
            ],
            "query": "",
            "roleFilter": "all",
            "classFilter": "",
            "sortKey": "lastActive",
            "sortDir": "desc"
        });
        let out = op_unify_admin_users(&req);
        assert_eq!(out["counts"]["total"], 4);
        assert_eq!(out["counts"]["profs"], 1);
        assert_eq!(out["counts"]["students"], 2);
        assert_eq!(out["counts"]["pending"], 1);
        assert_eq!(out["counts"]["cloud"], 2);
        assert_eq!(out["rows"].as_array().unwrap().len(), 4);
        // Nadia (la plus récente) est triée en premier
        assert_eq!(out["rows"][0]["id"], "st-p-1");
        assert_eq!(out["rows"][0]["hasCloud"], true);
    }
}
