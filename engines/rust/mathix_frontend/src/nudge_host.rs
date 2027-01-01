//! Rappels d'étude : rassemble l'état des chapitres de la classe courante et le confie au
//! planificateur pur `json_engine::nudge`. Le résultat est écrit par la page dans le cache
//! que lit le Service Worker (voir `assets/js/wasm-host.js` et `sw.js`).

use serde_json::{json, Value};

use crate::store::Store;
use crate::App;

/// Fin d'année du baccalauréat : de mi-avril à mi-juin, on propose aussi les annales.
fn is_exam_season(class_id: &str, month: u64, day: u64) -> bool {
    class_id.starts_with("2eme-bac") && (month == 5 || (month == 4 && day >= 15) || (month == 6 && day <= 12))
}

fn last_active(rec: Option<&Value>) -> u64 {
    rec.and_then(|r| r.get("lastActiveAt")).and_then(Value::as_u64).unwrap_or(0)
}

impl App {
    pub(crate) fn op_nudge_plan(&self, req: &Value) -> Value {
        if self.is_admin {
            return json!({ "ok": true, "plan": null });
        }
        let Some(class_id) = self.store.class_id().map(str::to_string) else {
            return json!({ "ok": true, "plan": null });
        };
        let mp = self.class_manifest_path(&class_id);
        let Some(class_doc) = self.get_doc(&Self::canonical_path(&mp)) else {
            // Programme pas encore chargé : la page garde le plan précédent.
            return json!({ "ok": true, "plan": null });
        };
        let chapters = class_doc.get("chapters").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        let mut rows = Vec::with_capacity(chapters.len());
        for ch in chapters {
            let id = ch.get("id").and_then(Value::as_str).unwrap_or("");
            if id.is_empty() {
                continue;
            }
            let title = ch.get("title").and_then(Value::as_str).unwrap_or(id);
            let first_path = |key: &str| {
                ch.get(key)
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(|r| r.get("path"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string()
            };
            let rev_path = json_engine::catalogue::cours(ch).first().and_then(|r| r.get("path")).and_then(Value::as_str).unwrap_or("").to_string();
            let quiz_path = first_path("quizzes");
            let allowed = self.store.is_guest_chapter_allowed(&class_id, Some(&class_doc), id)
                && (rev_path.is_empty() || self.store.is_authenticated() || self.store.is_guest_allowed_course(&class_id, &class_doc, id, &rev_path));
            let rev_pct = self.store.revision_pct(&class_id, id, None);
            let quiz_best = self.store.quiz_best_pct(&class_id, id);
            let ex_done = self.store.count_exercises_done(&class_id, id) as u64;
            let has_ex = ch.get("hasExercises").and_then(Value::as_bool).unwrap_or(true);
            let ex_total = if has_ex {
                ch.get("exerciseCount").and_then(Value::as_u64).unwrap_or(ex_done.max(4))
            } else {
                0
            };
            let (quiz_open, ex_open) = self.store.unlock_state(&class_id, id, title);
            let key = Store::chap_key(&class_id, id);
            let last_at = last_active(self.store.revision.get(&key))
                .max(last_active(self.store.quiz.get(&key)))
                .max(last_active(self.store.exercises.get(&key)));
            let ret = self.store.chapter_retention(&class_id, id);
            rows.push(json!({
                "id": id,
                "title": title,
                "revPath": rev_path,
                "quizPath": quiz_path,
                "revPct": rev_pct,
                "quizBest": quiz_best,
                "exDone": ex_done,
                "exTotal": ex_total,
                "quizOpen": quiz_open,
                "exOpen": ex_open,
                "allowed": allowed,
                "status": ret.as_ref().map(|r| r.status).unwrap_or("nouveau"),
                "dueAt": ret.as_ref().map(|r| r.due_at).unwrap_or(0),
                "lastAt": last_at,
            }));
        }
        let month = req["month"].as_u64().unwrap_or(0);
        let day = req["day"].as_u64().unwrap_or(0);
        let plan = json_engine::nudge::plan(&json!({
            "lang": self.store.lang(),
            "now": self.now_ms,
            "classId": class_id,
            "examSeason": Self::has_examens(&class_id) && is_exam_season(&class_id, month, day),
            "chapters": rows,
        }));
        json!({ "ok": true, "plan": plan })
    }
}

#[cfg(test)]
mod tests {
    use super::is_exam_season;

    #[test]
    fn exam_season_only_for_final_year_in_spring() {
        assert!(is_exam_season("2eme-bac-sc-ex", 5, 3));
        assert!(is_exam_season("2eme-bac-sc-math", 4, 20));
        assert!(!is_exam_season("2eme-bac-sc-math", 4, 2));
        assert!(!is_exam_season("1ere-bac-sc-math", 5, 3));
        assert!(!is_exam_season("2eme-bac-sc-ex", 11, 3));
    }
}
