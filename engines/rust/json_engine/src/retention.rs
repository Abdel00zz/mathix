//! Modèle de rétention mémorielle (courbe d'oubli + répétition espacée) par chapitre.
//!
//! Les indicateurs historiques de Mathix sont *monotones* (meilleur score, pourcentage max) :
//! un chapitre réussi en septembre reste « maîtrisé » en mai. Ce module estime au contraire
//! ce que l'élève **retient aujourd'hui** et **quand réviser**, à partir des traces déjà
//! collectées (aucune donnée nouvelle n'est nécessaire) :
//!
//! - essais de quiz (`progress-quiz[...].history[] = { at, pct }`) → rappel mesuré ;
//! - auto-évaluations d'exercices (`easy / medium / hard` + `lastActiveAt`) → rappel déclaré ;
//! - lecture active de la fiche (`progress-revision[...].lastActiveAt` + %) → exposition.
//!
//! Modèle (inspiré de SM-2 / FSRS, volontairement simple et explicable) :
//! - rétention `R(t) = exp(-Δt / S)` où `S` est la stabilité en jours ;
//! - un rappel réussi (score ≥ 0,6) **augmente** `S`, d'autant plus que le rappel a eu lieu
//!   tard (effet d'espacement : réussir après oubli partiel consolide davantage) ;
//! - un échec divise `S` (réapprentissage) ;
//! - une simple lecture ne compte que pour moitié (effet de test > relecture).
//!
//! La révision est due lorsque `R` passe sous `TARGET_RETENTION` (0,80).

use serde_json::{Value, json};

const DAY_MS: f64 = 86_400_000.0;
pub const TARGET_RETENTION: f64 = 0.80;
const INITIAL_STABILITY_DAYS: f64 = 1.5;
const MIN_STABILITY_DAYS: f64 = 0.5;
const MAX_STABILITY_DAYS: f64 = 180.0;
const PASS_SCORE: f64 = 0.6;

/// Une trace d'apprentissage horodatée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Review {
    pub at_ms: u64,
    /// Qualité du rappel 0..1.
    pub score: f64,
    /// Poids de la trace : 1.0 pour un test (quiz/exercice), 0.5 pour une relecture.
    pub weight: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RetentionEstimate {
    pub reviews: usize,
    pub stability_days: f64,
    pub retention_pct: u64,
    pub mastery_pct: u64,
    pub last_at: u64,
    pub due_at: u64,
    pub status: &'static str,
}

impl RetentionEstimate {
    pub fn to_value(&self, now_ms: u64) -> Value {
        let overdue_days = if self.due_at > 0 && now_ms > self.due_at {
            ((now_ms - self.due_at) as f64 / DAY_MS).floor() as u64
        } else {
            0
        };
        json!({
            "reviews": self.reviews,
            "stabilityDays": (self.stability_days * 10.0).round() / 10.0,
            "retentionPct": self.retention_pct,
            "masteryPct": self.mastery_pct,
            "lastAt": self.last_at,
            "dueAt": self.due_at,
            "overdueDays": overdue_days,
            "status": self.status,
            "label": status_label_fr(self.status),
        })
    }
}

pub fn status_label_fr(status: &str) -> &'static str {
    match status {
        "solide" => "Solide",
        "a-consolider" => "À consolider",
        "a-revoir" => "À revoir maintenant",
        "fragile" => "Fragile (échecs récents)",
        _ => "Pas encore travaillé",
    }
}

/// Estime la rétention actuelle d'un chapitre à partir de ses traces (ordre quelconque).
pub fn estimate(reviews: &[Review], now_ms: u64) -> RetentionEstimate {
    let mut rs: Vec<Review> = reviews
        .iter()
        .copied()
        .filter(|r| r.at_ms > 0 && r.weight > 0.0)
        .collect();
    if rs.is_empty() {
        return RetentionEstimate {
            reviews: 0,
            stability_days: 0.0,
            retention_pct: 0,
            mastery_pct: 0,
            last_at: 0,
            due_at: 0,
            status: "nouveau",
        };
    }
    rs.sort_by_key(|r| r.at_ms);

    let mut stability = INITIAL_STABILITY_DAYS;
    let mut mastery = 0.0f64;
    let mut mastery_w = 0.0f64;
    let mut last_at: Option<u64> = None;
    let mut recent_fails = 0usize;

    for r in &rs {
        let score = r.score.clamp(0.0, 1.0);
        if let Some(prev) = last_at {
            let dt_days = (r.at_ms.saturating_sub(prev)) as f64 / DAY_MS;
            let retr = (-dt_days / stability).exp();
            if score >= PASS_SCORE {
                // Gain d'autant plus fort que l'oubli était avancé (1 - R) et le rappel net.
                let gain = 1.0 + r.weight * (0.4 + 2.2 * score * (1.0 - retr));
                stability *= gain;
            } else {
                stability *= 1.0 - 0.5 * r.weight;
            }
        } else if score >= PASS_SCORE {
            stability = INITIAL_STABILITY_DAYS * (1.0 + r.weight * score);
        } else {
            stability = INITIAL_STABILITY_DAYS * 0.6;
        }
        stability = stability.clamp(MIN_STABILITY_DAYS, MAX_STABILITY_DAYS);

        // Maîtrise : moyenne mobile exponentielle des scores (les essais récents pèsent plus).
        mastery = mastery * 0.6 + score * r.weight;
        mastery_w = mastery_w * 0.6 + r.weight;
        if score < PASS_SCORE && r.weight >= 1.0 {
            recent_fails += 1;
        } else if score >= PASS_SCORE && r.weight >= 1.0 {
            recent_fails = 0;
        }
        last_at = Some(r.at_ms);
    }

    let last = last_at.unwrap_or(0);
    let elapsed_days = now_ms.saturating_sub(last) as f64 / DAY_MS;
    let retention = (-elapsed_days / stability).exp();
    let interval_days = stability * (1.0 / TARGET_RETENTION).ln();
    let due_at = last + (interval_days * DAY_MS) as u64;
    let mastery_pct = if mastery_w > 0.0 { (100.0 * mastery / mastery_w).round() as u64 } else { 0 };

    let status = if recent_fails >= 2 {
        "fragile"
    } else if retention < TARGET_RETENTION {
        "a-revoir"
    } else if mastery_pct >= 75 && stability >= 7.0 {
        "solide"
    } else {
        "a-consolider"
    };

    RetentionEstimate {
        reviews: rs.len(),
        stability_days: stability,
        retention_pct: (retention * 100.0).round().clamp(0.0, 100.0) as u64,
        mastery_pct: mastery_pct.min(100),
        last_at: last,
        due_at,
        status,
    }
}

/// Convertit une auto-évaluation d'exercice en score de rappel.
pub fn exercise_eval_score(code: &str) -> Option<f64> {
    match code.trim() {
        "easy" | "facile" | "mastered" => Some(1.0),
        "medium" | "moyen" | "correct" | "partial" => Some(0.7),
        "hard" | "difficile" | "review" => Some(0.35),
        _ => None,
    }
}

/// Extrait les traces d'un chapitre depuis les trois espaces de progression.
pub fn reviews_for_chapter(rev_rec: Option<&Value>, quiz_rec: Option<&Value>, ex_rec: Option<&Value>) -> Vec<Review> {
    let mut out = Vec::new();
    if let Some(hist) = quiz_rec.and_then(|q| q.get("history")).and_then(Value::as_array) {
        for h in hist {
            let at = h.get("at").and_then(Value::as_u64).unwrap_or(0);
            let pct = h.get("pct").and_then(Value::as_u64).unwrap_or(0).min(100);
            out.push(Review { at_ms: at, score: pct as f64 / 100.0, weight: 1.0 });
        }
    }
    if let Some(exs) = ex_rec.and_then(|e| e.get("exercises")).and_then(Value::as_object) {
        for ex in exs.values() {
            let code = ex.get("evaluated").and_then(Value::as_str).unwrap_or("");
            if let Some(score) = exercise_eval_score(code) {
                let at = ex.get("lastActiveAt").and_then(Value::as_u64).unwrap_or(0);
                // Auto-évaluation : légèrement moins fiable qu'un quiz corrigé.
                out.push(Review { at_ms: at, score, weight: 0.85 });
            }
        }
    }
    if let Some(rev) = rev_rec {
        let at = rev.get("lastActiveAt").and_then(Value::as_u64).unwrap_or(0);
        let best = rev
            .get("sheets")
            .and_then(Value::as_object)
            .map(|m| m.values().filter_map(Value::as_u64).max().unwrap_or(0))
            .unwrap_or(0)
            .min(100);
        if at > 0 && best >= 30 {
            out.push(Review { at_ms: at, score: best as f64 / 100.0, weight: 0.5 });
        }
    }
    out
}

/// Opération `retention-plan` : estime la rétention de chaque chapitre et renvoie la file
/// de révision triée par urgence (chapitres en retard d'abord, puis les plus fragiles).
///
/// Entrée : `{ revision, quiz, exercises, nowMs, classId? }` (espaces de progression bruts).
pub fn op_retention_plan(req: &Value) -> Value {
    let now = req.get("nowMs").and_then(Value::as_u64).unwrap_or(0);
    let class_filter = req.get("classId").and_then(Value::as_str).filter(|s| !s.is_empty());
    let empty = serde_json::Map::new();
    let rev = req.get("revision").and_then(Value::as_object).unwrap_or(&empty);
    let quiz = req.get("quiz").and_then(Value::as_object).unwrap_or(&empty);
    let ex = req.get("exercises").and_then(Value::as_object).unwrap_or(&empty);

    let mut keys: Vec<&String> = rev.keys().chain(quiz.keys()).chain(ex.keys()).collect();
    keys.sort();
    keys.dedup();

    let mut rows: Vec<(f64, Value)> = Vec::new();
    for key in keys {
        if let Some(cid) = class_filter {
            if !key.starts_with(&format!("{cid}::")) {
                continue;
            }
        }
        let reviews = reviews_for_chapter(rev.get(key), quiz.get(key), ex.get(key));
        let est = estimate(&reviews, now);
        if est.reviews == 0 {
            continue;
        }
        // Urgence : retard relatif à l'intervalle + faiblesse de la maîtrise.
        let urgency = (1.0 - est.retention_pct as f64 / 100.0) + (1.0 - est.mastery_pct as f64 / 100.0) * 0.5
            + if est.status == "fragile" { 0.6 } else { 0.0 };
        let mut v = est.to_value(now);
        v["key"] = json!(key);
        rows.push((urgency, v));
    }
    rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let due: Vec<Value> = rows
        .iter()
        .filter(|(_, v)| matches!(v["status"].as_str(), Some("a-revoir") | Some("fragile")))
        .map(|(_, v)| v.clone())
        .collect();
    json!({
        "ok": true,
        "targetRetention": TARGET_RETENTION,
        "dueCount": due.len(),
        "due": due,
        "chapters": rows.into_iter().map(|(_, v)| v).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: u64 = 86_400_000;

    #[test]
    fn no_reviews_is_new() {
        let e = estimate(&[], 10 * D);
        assert_eq!(e.status, "nouveau");
        assert_eq!(e.reviews, 0);
    }

    #[test]
    fn retention_decays_with_time_and_monotonic_best_score_does_not_hide_it() {
        let reviews = [Review { at_ms: D, score: 1.0, weight: 1.0 }];
        let fresh = estimate(&reviews, D + D / 4);
        let later = estimate(&reviews, D + 60 * D);
        assert!(fresh.retention_pct > later.retention_pct);
        assert!(later.retention_pct < 10);
        assert_eq!(later.status, "a-revoir");
    }

    #[test]
    fn spaced_successes_grow_stability_more_than_massed_ones() {
        let massed = [
            Review { at_ms: D, score: 1.0, weight: 1.0 },
            Review { at_ms: D + 60_000, score: 1.0, weight: 1.0 },
            Review { at_ms: D + 120_000, score: 1.0, weight: 1.0 },
        ];
        let spaced = [
            Review { at_ms: D, score: 1.0, weight: 1.0 },
            Review { at_ms: 3 * D, score: 1.0, weight: 1.0 },
            Review { at_ms: 9 * D, score: 1.0, weight: 1.0 },
        ];
        let now = 10 * D;
        assert!(estimate(&spaced, now).stability_days > 2.0 * estimate(&massed, now).stability_days);
    }

    #[test]
    fn repeated_failures_are_flagged_fragile() {
        let reviews = [
            Review { at_ms: D, score: 0.3, weight: 1.0 },
            Review { at_ms: 2 * D, score: 0.4, weight: 1.0 },
        ];
        assert_eq!(estimate(&reviews, 2 * D + 1000).status, "fragile");
    }

    #[test]
    fn plan_orders_overdue_chapters_first_and_filters_class() {
        let now = 40 * D;
        let req = json!({
            "nowMs": now,
            "classId": "c1",
            "quiz": {
                "c1::old": { "history": [ { "at": D, "pct": 90 } ] },
                "c1::recent": { "history": [ { "at": now - D / 2, "pct": 95 } ] },
                "c2::other": { "history": [ { "at": D, "pct": 10 } ] }
            },
            "exercises": {
                "c1::recent": { "exercises": { "e1": { "evaluated": "easy", "lastActiveAt": now - D / 3 } } }
            },
            "revision": {}
        });
        let out = op_retention_plan(&req);
        let chapters = out["chapters"].as_array().unwrap();
        assert_eq!(chapters.len(), 2);
        assert_eq!(chapters[0]["key"], "c1::old");
        assert_eq!(out["dueCount"], 1);
        assert_eq!(out["due"][0]["key"], "c1::old");
    }

    #[test]
    fn exercise_and_revision_traces_are_extracted() {
        let rev = json!({ "lastActiveAt": 5 * D, "sheets": { "a": 80, "b": 20 } });
        let ex = json!({ "exercises": { "x": { "evaluated": "hard", "lastActiveAt": 6 * D }, "y": { "evaluated": "" } } });
        let r = reviews_for_chapter(Some(&rev), None, Some(&ex));
        assert_eq!(r.len(), 2);
        assert!(r.iter().any(|x| (x.score - 0.35).abs() < 1e-9));
        assert!(r.iter().any(|x| (x.weight - 0.5).abs() < 1e-9 && (x.score - 0.8).abs() < 1e-9));
    }
}
