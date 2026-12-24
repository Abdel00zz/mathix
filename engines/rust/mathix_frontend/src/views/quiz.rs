//! Interactive Quiz & Concours Engine (#/eleve/:classId/quiz/... and #/eleve/:classId/concours/...).
//! Styles : assets/css/quiz.css (classes qz-*).

use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{dir_of_path, esc, esc_attr, fmt_pct, fmt_time, icon, render_timer_pill};
pub use crate::html::fmt_clock;
use crate::math_html::{render_math, render_math_inline, wrap_with_media};

pub const QUESTION_TIME_LIMIT: u64 = 45;

/// Certitude donnée par l'élève au moment de valider, avant de voir la correction.
/// `None` : le temps s'est écoulé, il ne s'est pas prononcé.
pub const AU_HASARD: u8 = 0;
pub const EN_HESITANT: u8 = 1;
pub const SANS_HESITER: u8 = 2;

fn certitude_label(c: u8, is_ar: bool) -> &'static str {
    match (c, is_ar) {
        (AU_HASARD, false) => "Au hasard",
        (EN_HESITANT, false) => "En hésitant",
        (_, false) => "Sans hésiter",
        (AU_HASARD, true) => "تخميناً",
        (EN_HESITANT, true) => "بتردّد",
        (_, true) => "دون تردّد",
    }
}

#[derive(Clone, Debug)]
pub struct QuizAnswerRecord {
    pub question_idx: usize,
    pub prompt: String,
    pub correct: bool,
    pub explanation: String,
    pub certitude: Option<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct QuizQuestionSlot {
    pub selected_choice: Option<usize>,
    pub input_value: String,
    pub order_items: Vec<usize>,
    pub submitted: bool,
    pub skipped: bool,
    pub correct: bool,
    pub feedback_hint: Option<String>,
    pub hint_revealed: bool,
    pub time_left: u64,
    pub certitude: Option<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct QuizState {
    pub class_id: String,
    pub chapter_id: String,
    pub title: String,
    pub is_concours: bool,
    pub school_id: String,
    pub mode: String,
    pub all_questions: Vec<Value>,
    pub questions: Vec<Value>,
    pub slots: Vec<QuizQuestionSlot>,
    pub current_idx: usize,
    pub selected_choice: Option<usize>,
    pub input_value: String,
    pub order_items: Vec<usize>,
    pub submitted: bool,
    pub last_correct: bool,
    pub last_feedback_hint: Option<String>,
    pub hint_revealed: bool,
    /// Certitude de la question en cours, choisie en validant.
    pub certitude: Option<u8>,
    pub finished: bool,
    pub score: usize,
    pub time_left: u64,
    pub time_limit: u64,
    pub total_elapsed: u64,
    pub history: Vec<QuizAnswerRecord>,
    pub base_dir: String,
    /// Clé du fichier de quiz (nom sans extension) : les réussites sont mémorisées par
    /// fichier, un chapitre pouvant en avoir plusieurs (diagnostic, quiz principal).
    pub source_stem: String,
    /// Essai « refaire mes erreurs » : seules les questions manquées sont reposées.
    pub retry_mode: bool,
}

impl QuizState {
    pub fn set_source_path(&mut self, path: &str) {
        self.base_dir = dir_of_path(path);
        let file = path.rsplit('/').next().unwrap_or(path);
        self.source_stem = file.strip_suffix(".json").unwrap_or(file).to_string();
    }

    /// Identifiant stable d'une question : son `id`, sinon sa position dans le fichier.
    fn question_key(&self, q: &Value) -> String {
        if let Some(id) = q.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) {
            return id.to_string();
        }
        let pos = self.all_questions.iter().position(|x| x == q).unwrap_or(0);
        format!("#{pos}")
    }

    /// Bilan de l'essai terminé, pour le barème de récompense : questions réussies et
    /// manquées (les questions passées ne comptent ni pour l'une ni pour l'autre),
    /// réussites par difficulté `[réussies, posées]`, indices ouverts.
    pub fn outcome(&self) -> Value {
        let mut ok = Vec::new();
        let mut ko = Vec::new();
        let mut by: [[u64; 2]; 3] = [[0; 2]; 3];
        let mut hints = 0u64;
        for (i, q) in self.questions.iter().enumerate() {
            let Some(slot) = self.slots.get(i) else { continue };
            let lvl = match q.get("difficulty").and_then(Value::as_str).unwrap_or("") {
                "facile" | "easy" => 0,
                "difficile" | "hard" => 2,
                _ => 1,
            };
            by[lvl][1] += 1;
            if slot.hint_revealed {
                hints += 1;
            }
            if slot.submitted && slot.correct {
                by[lvl][0] += 1;
                ok.push(self.question_key(q));
            } else if slot.submitted {
                ko.push(self.question_key(q));
            }
        }
        let mut out = json!({
            "quiz": self.source_stem,
            "ok": ok,
            "ko": ko,
            "byDiff": { "f": by[0], "m": by[1], "d": by[2] },
            "hints": hints,
            "cal": self.certitudes(),
        });
        if self.retry_mode {
            out["retry"] = json!(true);
        }
        out
    }

    /// Réponses par certitude, `[justes, posées]` : au hasard, en hésitant, sans hésiter.
    pub fn certitudes(&self) -> [[u64; 2]; 3] {
        let mut cal = [[0u64; 2]; 3];
        for s in self.slots.iter().filter(|s| s.submitted) {
            if let Some(c) = s.certitude {
                let n = &mut cal[c.min(SANS_HESITER) as usize];
                n[0] += s.correct as u64;
                n[1] += 1;
            }
        }
        cal
    }

    /// Une réponse est prête à être validée.
    pub fn peut_valider(&self) -> bool {
        !self.submitted
            && self.current_q().is_some_and(|q| match Self::question_type(q) {
                "input" => !self.input_value.trim().is_empty(),
                "order" => true,
                _ => self.selected_choice.is_some(),
            })
    }

    pub fn init_from_doc(
        &mut self,
        class_id: &str,
        chapter_id: &str,
        doc: &Value,
        is_concours: bool,
        school_id: &str,
        mode: &str,
    ) {
        self.init_from_doc_with_opts(
            class_id,
            chapter_id,
            doc,
            is_concours,
            school_id,
            mode,
            None,
            None,
            true,
        );
    }

    pub fn init_from_doc_with_opts(
        &mut self,
        class_id: &str,
        chapter_id: &str,
        doc: &Value,
        is_concours: bool,
        school_id: &str,
        mode: &str,
        fallback_title: Option<&str>,
        time_per_question: Option<u64>,
        cap_concours_bank: bool,
    ) {
        self.class_id = class_id.to_string();
        self.chapter_id = chapter_id.to_string();
        self.is_concours = is_concours;
        self.school_id = school_id.to_string();
        self.mode = mode.to_string();
        self.time_limit = time_per_question.filter(|&t| t > 0).unwrap_or(QUESTION_TIME_LIMIT);
        self.title = doc["title"]
            .as_str()
            .or_else(|| doc["header"]["title"].as_str())
            .filter(|s| !s.trim().is_empty())
            .or(fallback_title)
            .unwrap_or("Quiz interactif")
            .to_string();
        let qs = doc["questions"].as_array().cloned().unwrap_or_default();
        self.questions = if is_concours && cap_concours_bank {
            let cap = if mode == "simulation" { 20 } else { 10 };
            qs.into_iter().take(cap).collect()
        } else {
            qs
        };
        self.all_questions = self.questions.clone();
        self.retry_mode = false;
        self.current_idx = 0;
        self.score = 0;
        self.finished = false;
        self.total_elapsed = 0;
        self.history.clear();
        self.init_slots();
        self.load_current_slot();
    }

    fn default_order_for(q: &Value) -> Vec<usize> {
        let mut order = Vec::new();
        if let Some(items) = q.get("items").or_else(|| q.get("steps")).and_then(Value::as_array) {
            order = (0..items.len()).collect();
            if order.len() > 1 {
                order.rotate_left(1);
            }
        }
        order
    }

    fn fresh_slot(&self, q: &Value) -> QuizQuestionSlot {
        QuizQuestionSlot {
            selected_choice: None,
            input_value: String::new(),
            order_items: Self::default_order_for(q),
            submitted: false,
            skipped: false,
            correct: false,
            feedback_hint: None,
            hint_revealed: false,
            time_left: if self.time_limit > 0 { self.time_limit } else { QUESTION_TIME_LIMIT },
            certitude: None,
        }
    }

    fn init_slots(&mut self) {
        let tl = if self.time_limit > 0 { self.time_limit } else { QUESTION_TIME_LIMIT };
        self.slots = self
            .questions
            .iter()
            .map(|q| QuizQuestionSlot {
                selected_choice: None,
                input_value: String::new(),
                order_items: Self::default_order_for(q),
                submitted: false,
                skipped: false,
                correct: false,
                feedback_hint: None,
                hint_revealed: false,
                time_left: tl,
                certitude: None,
            })
            .collect();
    }

    fn ensure_slots(&mut self) {
        if self.slots.len() != self.questions.len() {
            self.init_slots();
        }
    }

    fn save_current_slot(&mut self) {
        self.ensure_slots();
        if let Some(slot) = self.slots.get_mut(self.current_idx) {
            slot.selected_choice = self.selected_choice;
            slot.input_value = self.input_value.clone();
            slot.order_items = self.order_items.clone();
            slot.submitted = self.submitted;
            slot.correct = self.last_correct;
            slot.feedback_hint = self.last_feedback_hint.clone();
            slot.hint_revealed = self.hint_revealed;
            slot.time_left = self.time_left;
            slot.certitude = self.certitude;
        }
    }

    fn load_current_slot(&mut self) {
        self.ensure_slots();
        if let Some(slot) = self.slots.get(self.current_idx).cloned() {
            self.selected_choice = slot.selected_choice;
            self.input_value = slot.input_value;
            self.order_items = slot.order_items;
            self.submitted = slot.submitted;
            self.last_correct = slot.correct;
            self.last_feedback_hint = slot.feedback_hint;
            self.hint_revealed = slot.hint_revealed;
            self.certitude = slot.certitude;
            self.time_left = if slot.time_left > 0 {
                slot.time_left
            } else if self.time_limit > 0 {
                self.time_limit
            } else {
                QUESTION_TIME_LIMIT
            };
        } else {
            self.prepare_current_question();
        }
    }

    /// Empreinte stable de la liste de questions (type + énoncé) : une tentative sauvegardée
    /// n'est reprise que si le quiz n'a pas changé entre-temps (publication Studio, etc.).
    pub fn signature(&self) -> String {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for q in &self.questions {
            let prompt = q["prompt"].as_str().or_else(|| q["question"].as_str()).or_else(|| q["statement"].as_str()).unwrap_or("");
            for b in Self::question_type(q).bytes().chain([0u8]).chain(prompt.bytes()).chain([1u8]) {
                h ^= b as u64;
                h = h.wrapping_mul(0x0100_0000_01b3);
            }
        }
        format!("{:x}-{}", h, self.questions.len())
    }

    /// Nombre de questions déjà traitées (validées) dans la tentative en cours.
    pub fn answered_count(&self) -> usize {
        self.slots.iter().filter(|s| s.submitted).count()
    }

    /// Instantané compact de la tentative en cours (seulement les questions touchées),
    /// pour la reprendre après un rechargement ou sur un autre appareil.
    /// `None` hors quiz de chapitre complet (concours, « refaire les erreurs »).
    pub fn attempt_snapshot(&self, now: u64) -> Option<Value> {
        if self.is_concours || self.finished || self.questions.is_empty() || self.questions.len() != self.all_questions.len() {
            return None;
        }
        let mut slots = Vec::new();
        for (i, sl) in self.slots.iter().enumerate() {
            if !(sl.submitted || sl.skipped) {
                continue;
            }
            slots.push(serde_json::json!({
                "i": i,
                "c": sl.selected_choice,
                "v": sl.input_value,
                "o": sl.order_items,
                "s": sl.submitted,
                "k": sl.skipped && !sl.submitted,
                "ok": sl.correct,
                "h": sl.hint_revealed,
                "u": sl.certitude,
            }));
        }
        Some(serde_json::json!({
            "sig": self.signature(),
            "n": self.questions.len(),
            "answered": self.answered_count(),
            "idx": self.current_idx,
            "el": self.total_elapsed,
            "at": now,
            "slots": slots,
        }))
    }

    /// Restaure une tentative sauvegardée ; renvoie vrai si au moins une réponse a été reprise.
    /// Reprend sur la première question non traitée.
    pub fn restore_attempt(&mut self, snap: &Value) -> bool {
        if self.is_concours || snap["sig"].as_str() != Some(self.signature().as_str()) {
            return false;
        }
        let Some(arr) = snap["slots"].as_array() else { return false };
        self.init_slots();
        self.history.clear();
        for it in arr {
            let Some(i) = it["i"].as_u64().map(|n| n as usize) else { continue };
            let Some(dst) = self.slots.get_mut(i) else { continue };
            dst.selected_choice = it["c"].as_u64().map(|n| n as usize);
            dst.input_value = it["v"].as_str().unwrap_or("").to_string();
            if let Some(o) = it["o"].as_array() {
                let order: Vec<usize> = o.iter().filter_map(|v| v.as_u64().map(|n| n as usize)).collect();
                if order.len() == dst.order_items.len() {
                    dst.order_items = order;
                }
            }
            dst.submitted = it["s"].as_bool().unwrap_or(false);
            dst.skipped = it["k"].as_bool().unwrap_or(false);
            dst.correct = dst.submitted && it["ok"].as_bool().unwrap_or(false);
            dst.hint_revealed = it["h"].as_bool().unwrap_or(false);
            dst.certitude = it["u"].as_u64().map(|c| c.min(SANS_HESITER as u64) as u8);
        }
        let answered: Vec<(usize, bool)> = self
            .slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.submitted)
            .map(|(i, s)| (i, s.correct))
            .collect();
        if answered.is_empty() {
            self.init_slots();
            self.load_current_slot();
            return false;
        }
        for (i, ok) in answered {
            self.upsert_history_record(i, ok);
        }
        self.score = self.slots.iter().filter(|s| s.submitted && s.correct).count();
        self.total_elapsed = snap["el"].as_u64().unwrap_or(0);
        self.finished = false;
        self.current_idx = self
            .slots
            .iter()
            .position(|s| !s.submitted && !s.skipped)
            .or_else(|| self.slots.iter().position(|s| !s.submitted))
            .unwrap_or(self.questions.len().saturating_sub(1));
        self.load_current_slot();
        true
    }

    pub fn is_current_skipped(&self) -> bool {
        self.slots
            .get(self.current_idx)
            .map(|s| s.skipped && !s.submitted)
            .unwrap_or(false)
    }

    pub fn restart_full(&mut self) {
        if !self.all_questions.is_empty() {
            self.questions = self.all_questions.clone();
        }
        self.retry_mode = false;
        self.current_idx = 0;
        self.score = 0;
        self.finished = false;
        self.total_elapsed = 0;
        self.history.clear();
        self.init_slots();
        self.load_current_slot();
    }

    pub fn retry_wrong_only(&mut self) -> usize {
        self.finalize_history();
        let missed: Vec<Value> = self
            .history
            .iter()
            .filter(|rec| !rec.correct)
            .filter_map(|rec| self.questions.get(rec.question_idx).cloned())
            .collect();
        let count = missed.len();
        if count == 0 {
            return 0;
        }
        self.questions = missed;
        self.retry_mode = true;
        self.current_idx = 0;
        self.score = 0;
        self.finished = false;
        self.total_elapsed = 0;
        self.history.clear();
        self.init_slots();
        self.load_current_slot();
        count
    }

    pub fn prepare_current_question(&mut self) {
        self.selected_choice = None;
        self.input_value.clear();
        self.submitted = false;
        self.last_correct = false;
        self.last_feedback_hint = None;
        self.hint_revealed = false;
        self.certitude = None;
        self.time_left = if self.time_limit > 0 { self.time_limit } else { QUESTION_TIME_LIMIT };
        self.order_items.clear();
        if let Some(q) = self.questions.get(self.current_idx).cloned() {
            let slot = self.fresh_slot(&q);
            self.order_items = slot.order_items.clone();
            self.ensure_slots();
            if let Some(dst) = self.slots.get_mut(self.current_idx) {
                *dst = slot;
            }
        }
    }

    pub fn resolve_mcq_correct_idx(q: &Value) -> Option<usize> {
        if let Some(ci) = q["correctIndex"]
            .as_u64()
            .or_else(|| q["answerIndex"].as_u64())
            .or_else(|| q["correct"].as_u64())
            .or_else(|| q["answer"].as_u64())
            .map(|n| n as usize)
        {
            return Some(ci);
        }
        let opts = q["options"]
            .as_array()
            .or_else(|| q["choices"].as_array())
            .or_else(|| q["lines"].as_array())?;
        if let Some(idx) = opts.iter().position(|o| {
            o["isCorrect"].as_bool() == Some(true) || o["correct"].as_bool() == Some(true)
        }) {
            return Some(idx);
        }
        if let Some(ans_str) = q["answer"].as_str().or_else(|| q["correctAnswer"].as_str()) {
            let ans_norm = math_engine::answer::norm_answer(ans_str);
            return opts.iter().position(|o| {
                let txt = o.as_str().or_else(|| o["text"].as_str()).unwrap_or("");
                let oid = o["id"].as_str().unwrap_or("");
                (!txt.is_empty() && math_engine::answer::norm_answer(txt) == ans_norm)
                    || (!oid.is_empty() && oid.eq_ignore_ascii_case(ans_str.trim()))
            });
        }
        None
    }

    pub fn current_q(&self) -> Option<&Value> {
        self.questions.get(self.current_idx)
    }

    pub fn question_type(q: &Value) -> &str {
        if let Some(t) = q["type"].as_str() {
            return match t {
                "bool" | "boolean" | "true_false" | "true-false" | "vrai_faux" | "vrai-faux" => "boolean",
                "order" | "ordering" | "sort" => "order",
                "error" | "spot_error" | "spot-error" => "error",
                "input" | "text" | "short" | "open" => "input",
                _ => "mcq",
            };
        }
        if q["options"].is_array() || q["choices"].is_array() {
            "mcq"
        } else if q["items"].is_array() || q["steps"].is_array() {
            "order"
        } else if q["answer"].is_boolean() || q["correctAnswer"].is_boolean() {
            "boolean"
        } else {
            "input"
        }
    }

    fn upsert_history_record(&mut self, question_idx: usize, correct: bool) {
        let Some(q) = self.questions.get(question_idx) else {
            return;
        };
        let prompt = q["prompt"]
            .as_str()
            .or_else(|| q["question"].as_str())
            .or_else(|| q["statement"].as_str())
            .unwrap_or("")
            .to_string();
        let explanation = q["explanation"]
            .as_str()
            .or_else(|| q["correction"].as_str())
            .unwrap_or("")
            .to_string();
        let rec = QuizAnswerRecord {
            question_idx,
            prompt,
            correct,
            explanation,
            certitude: self.slots.get(question_idx).filter(|s| s.submitted).and_then(|s| s.certitude),
        };
        if let Some(existing) = self.history.iter_mut().find(|r| r.question_idx == question_idx) {
            *existing = rec;
        } else {
            self.history.push(rec);
            self.history.sort_by_key(|r| r.question_idx);
        }
    }

    fn finalize_history(&mut self) {
        self.ensure_slots();
        for idx in 0..self.questions.len() {
            let correct = self
                .slots
                .get(idx)
                .map(|s| s.submitted && s.correct)
                .unwrap_or(false);
            if !self.history.iter().any(|r| r.question_idx == idx) {
                self.upsert_history_record(idx, correct);
            }
        }
        self.score = self.slots.iter().filter(|s| s.submitted && s.correct).count();
    }

    pub fn evaluate_current(&mut self) -> bool {
        if self.submitted {
            return self.last_correct;
        }
        let Some(q) = self.questions.get(self.current_idx).cloned() else {
            return false;
        };
        let qtype = Self::question_type(&q);
        let is_correct = match qtype {
            "mcq" | "error" => {
                if let Some(ci) = Self::resolve_mcq_correct_idx(&q) {
                    self.selected_choice == Some(ci)
                } else {
                    false
                }
            }
            "boolean" => {
                let expected = q["isTrue"]
                    .as_bool()
                    .or_else(|| q["correct"].as_bool())
                    .or_else(|| q["answer"].as_bool())
                    .or_else(|| q["correctAnswer"].as_bool())
                    .unwrap_or(true);
                let expected_idx = if expected { 0 } else { 1 };
                self.selected_choice == Some(expected_idx)
            }
            "order" => {
                let items_len = q["items"]
                    .as_array()
                    .or_else(|| q["steps"].as_array())
                    .map(|a| a.len())
                    .unwrap_or(0);
                let expected: Vec<usize> = q["correctOrder"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|v| v.as_u64().map(|n| n as usize)).collect())
                    .unwrap_or_else(|| (0..items_len).collect());
                self.order_items == expected
            }
            "input" => {
                let trimmed = self.input_value.trim();
                if trimmed.is_empty() {
                    false
                } else {
                    let mut candidates: Vec<&str> = Vec::new();
                    if let Some(s) = q["answer"].as_str().or_else(|| q["correctAnswer"].as_str()) {
                        candidates.push(s);
                    }
                    if let Some(arr) = q
                        .get("acceptedAnswers")
                        .or_else(|| q.get("answers"))
                        .or_else(|| q.get("correctAnswers"))
                        .and_then(Value::as_array)
                    {
                        for v in arr {
                            if let Some(s) = v.as_str() {
                                candidates.push(s);
                            }
                        }
                    }
                    let mut exact = false;
                    let mut sign_err = false;
                    let mut near_num = false;
                    for cand in candidates {
                        match math_engine::answer::check_math_answer(trimmed, cand) {
                            math_engine::answer::AnswerMatch::Exact => {
                                exact = true;
                                break;
                            }
                            math_engine::answer::AnswerMatch::SignError => {
                                sign_err = true;
                            }
                            math_engine::answer::AnswerMatch::NearNumeric => {
                                near_num = true;
                            }
                            math_engine::answer::AnswerMatch::Mismatch => {}
                        }
                    }
                    if !exact {
                        if sign_err {
                            self.last_feedback_hint = Some("Attention au signe !".into());
                        } else if near_num {
                            self.last_feedback_hint = Some("Presque ! Vérifiez l’arrondi ou la fraction exacte.".into());
                        }
                    }
                    exact
                }
            }
            _ => false,
        };

        self.submitted = true;
        self.last_correct = is_correct;
        self.save_current_slot();
        if let Some(slot) = self.slots.get_mut(self.current_idx) {
            slot.skipped = false;
        }
        self.score = self.slots.iter().filter(|s| s.submitted && s.correct).count();
        let idx = self.current_idx;
        self.upsert_history_record(idx, is_correct);
        is_correct
    }

    pub fn go_prev(&mut self) -> bool {
        if self.finished || self.current_idx == 0 {
            return false;
        }
        self.save_current_slot();
        self.current_idx -= 1;
        self.load_current_slot();
        true
    }

    pub fn skip_current(&mut self) -> bool {
        if self.finished || self.questions.is_empty() {
            return false;
        }
        self.save_current_slot();
        if let Some(slot) = self.slots.get_mut(self.current_idx)
            && !slot.submitted {
                slot.skipped = true;
            }
        if self.current_idx + 1 >= self.questions.len() {
            self.finalize_history();
            self.finished = true;
            true
        } else {
            self.current_idx += 1;
            self.load_current_slot();
            false
        }
    }

    pub fn advance(&mut self) -> bool {
        self.save_current_slot();
        if self.current_idx + 1 >= self.questions.len() {
            self.finalize_history();
            self.finished = true;
            true
        } else {
            self.current_idx += 1;
            self.load_current_slot();
            false
        }
    }
}

fn localize_diag_hint(raw: &str, is_ar: bool) -> &str {
    if !is_ar {
        return raw;
    }
    if raw.contains("signe") {
        "انتبه إلى الإشارة!"
    } else if raw.contains("arrondi") || raw.contains("fraction") {
        "قريب جداً! تحقق من التقريب أو الكسر المضبوط."
    } else {
        raw
    }
}

pub fn render_quiz_view(st: &QuizState, _is_dark: bool, is_ar: bool, root_prefix: &str) -> String {
    let back_href = if st.is_concours {
        format!("#/eleve/{}?tab=concours", esc_attr(&st.class_id))
    } else {
        format!("#/eleve/{}", esc_attr(&st.class_id))
    };

    if st.questions.is_empty() {
        let empty_lbl = if is_ar { "لا توجد أسئلة في هذا الاختبار." } else { "Aucune question dans ce quiz." };
        let back_lbl = if is_ar { "عودة" } else { "Retour" };
        return format!(
            r##"<main class="page-main page-main--quiz" id="quiz"><div class="empty">{}<div class="ar-auto">{empty_lbl}</div><a class="btn sm ar-auto" href="{back_href}">{back_lbl}</a></div></main>"##,
            icon("square-root", 26, "")
        );
    }

    if st.finished {
        return render_quiz_results(st, &back_href, is_ar);
    }

    let q = &st.questions[st.current_idx];
    let qtype = QuizState::question_type(q);
    let total = st.questions.len();
    let idx = st.current_idx;
    let answered_cnt = st.slots.iter().filter(|s| s.submitted).count();
    let progress_num = answered_cnt.max(idx + if st.submitted { 1 } else { 0 }).min(total);
    let ratio = (progress_num as f64) / (total as f64);

    let prompt = q["prompt"]
        .as_str()
        .or_else(|| q["question"].as_str())
        .or_else(|| q["statement"].as_str())
        .unwrap_or("");
    let explanation = q["explanation"]
        .as_str()
        .or_else(|| q["correction"].as_str())
        .unwrap_or("");

    let stroke_ok = r##"<svg class="qz-stroke qz-stroke--ok" viewBox="0 0 24 24" aria-hidden="true"><path class="qz-ico-mark" d="M4.5 12.6l5 5.1L19.5 6.8"/><g class="qz-ico-sparks"><line x1="12" y1="0.8" x2="12" y2="2.6"/><line x1="21.5" y1="5.8" x2="19.9" y2="6.9"/><line x1="21.5" y1="18.2" x2="19.9" y2="17.1"/><line x1="2.5" y1="5.8" x2="4.1" y2="6.9"/></g></svg>"##;
    let stroke_bad = r##"<svg class="qz-stroke qz-stroke--bad" viewBox="0 0 24 24" aria-hidden="true"><path class="qz-ico-x1" d="M6 6l12 12"/><path class="qz-ico-x2" d="M18 6L6 18"/></svg>"##;
    let dis = if st.submitted { " disabled" } else { "" };

    // Une carte de choix : badge squircle optionnel (omis pour Vrai/Faux), icône tracée au trait après validation.
    let opt_card = |oi: usize, key: Option<&str>, body: &str, correct: Option<usize>| -> String {
        let picked = st.selected_choice == Some(oi);
        let (state, badge_inner) = if !st.submitted {
            (if picked { " is-sel" } else { "" }, None)
        } else if Some(oi) == correct {
            (" is-ok", Some(stroke_ok))
        } else if picked {
            (" is-bad", Some(stroke_bad))
        } else {
            (" is-dim", None)
        };
        let (nokey_cls, key_html) = match key {
            Some(k) => ("", format!(r#"<b class="qz-opt__key">{}</b>"#, badge_inner.unwrap_or(k))),
            None => (
                " qz-opt--nokey",
                badge_inner
                    .map(|svg| format!(r#"<span class="qz-opt__ico" aria-hidden="true">{svg}</span>"#))
                    .unwrap_or_default(),
            ),
        };
        format!(
            r##"<button type="button" class="qz-opt{nokey_cls}{state}" role="radio" aria-checked="{checked}" {act} data-idx="{oi}"{dis}>{key_html}<span class="qz-opt__tx">{body}</span></button>"##,
            checked = if picked { "true" } else { "false" },
            act = data_action(Action::QuizPick),
        )
    };
    let group_lbl = if is_ar { "اختيارات الإجابة" } else { "Choix de réponse" };

    let (body_html, kind) = match qtype {
        "mcq" | "error" => {
            let opts = q["options"]
                .as_array()
                .or_else(|| q["choices"].as_array())
                .or_else(|| q["lines"].as_array())
                .map(Vec::as_slice)
                .unwrap_or_default();
            let correct_idx = QuizState::resolve_mcq_correct_idx(q);
            let letters = ["A", "B", "C", "D", "E", "F"];
            let texts: Vec<&str> = opts.iter().map(|o| o.as_str().or_else(|| o["text"].as_str()).unwrap_or("")).collect();
            let n = texts.len();
            if is_binary_polar_options(&texts) {
                let btns: String = texts
                    .iter()
                    .enumerate()
                    .map(|(oi, txt)| opt_card(oi, None, &render_math_inline(txt), correct_idx))
                    .collect();
                (format!(r##"<div class="qz-opts qz-opts--tf" data-n="{n}" role="radiogroup" aria-label="{group_lbl}">{btns}</div>"##), "tf")
            } else {
                let max_vis = texts.iter().map(|t| visible_option_len(t)).max().unwrap_or(0);
                // Layout adaptatif : réponses très courtes en grille serrée (2/3/4), moyennes paires en 2×2, longues ou impaires moyennes en liste compacte.
                let is_short = n <= 4 && max_vis <= 18;
                let layout = if is_short || ((n == 2 || n == 4) && max_vis <= 44) { "grid" } else { "list" };
                let short = if is_short { " qz-opts--short" } else { "" };
                let btns: String = texts
                    .iter()
                    .enumerate()
                    .map(|(oi, txt)| opt_card(oi, Some(letters.get(oi).copied().unwrap_or("?")), &render_math_inline(txt), correct_idx))
                    .collect();
                (format!(r##"<div class="qz-opts qz-opts--{layout}{short}" data-n="{n}" role="radiogroup" aria-label="{group_lbl}">{btns}</div>"##), layout)
            }
        }
        "boolean" => {
            let expected = q["isTrue"]
                .as_bool()
                .or_else(|| q["correct"].as_bool())
                .or_else(|| q["answer"].as_bool())
                .or_else(|| q["correctAnswer"].as_bool())
                .unwrap_or(true);
            let labels = if is_ar { ["صحيح", "خطأ"] } else { ["Vrai", "Faux"] };
            let btns: String = labels
                .iter()
                .enumerate()
                .map(|(oi, lbl)| opt_card(oi, None, lbl, Some(if expected { 0 } else { 1 })))
                .collect();
            (format!(r##"<div class="qz-opts qz-opts--tf" data-n="2" role="radiogroup" aria-label="{group_lbl}">{btns}</div>"##), "tf")
        }
        "order" => {
            let items = q["items"]
                .as_array()
                .or_else(|| q["steps"].as_array())
                .map(Vec::as_slice)
                .unwrap_or_default();
            let up_aria = if is_ar { "أعلى" } else { "Monter" };
            let dn_aria = if is_ar { "أسفل" } else { "Descendre" };
            let rows: String = st
                .order_items
                .iter()
                .enumerate()
                .map(|(pos, &orig_idx)| {
                    let txt = items
                        .get(orig_idx)
                        .and_then(|v| v.as_str().or_else(|| v["text"].as_str()))
                        .unwrap_or("");
                    format!(
                        r##"<div class="qz-opt qz-opt--row"><b class="qz-opt__key">{}</b><span class="qz-opt__tx">{}</span><span class="qz-order"><button type="button" class="qz-order__btn" {act_mv} data-pos="{pos}" data-dir="-1"{up_dis} aria-label="{up_aria}">{ico_u}</button><button type="button" class="qz-order__btn" {act_mv} data-pos="{pos}" data-dir="1"{dn_dis} aria-label="{dn_aria}">{ico_d}</button></span></div>"##,
                        pos + 1,
                        render_math_inline(txt),
                        act_mv = data_action(Action::QuizMove),
                        up_dis = if st.submitted || pos == 0 { " disabled" } else { "" },
                        dn_dis = if st.submitted || pos + 1 >= st.order_items.len() { " disabled" } else { "" },
                        ico_u = icon("chevron-up", 14, ""),
                        ico_d = icon("chevron-down", 14, ""),
                    )
                })
                .collect();
            (format!(r##"<div class="qz-opts qz-opts--list">{rows}</div>"##), "list")
        }
        _ => {
            let inp_lbl = if is_ar { "إجابتك" } else { "Votre réponse" };
            let inp_ph = if is_ar { "أدخل إجابتك…" } else { "Saisissez votre réponse…" };
            let state = if !st.submitted { "" } else if st.last_correct { " is-ok" } else { " is-bad" };
            (
                format!(
                    r##"<label class="qz-field{state}"><span class="qz-field__lbl ar-auto">{inp_lbl}</span><input type="text" id="quiz-input" dir="ltr" {act_inp} value="{val}" placeholder="{inp_ph}" autocomplete="off" spellcheck="false"{dis} /></label>"##,
                    act_inp = data_action(Action::QuizInput),
                    val = esc_attr(&st.input_value),
                ),
                "input",
            )
        }
    };

    let q_hint = q["hint"]
        .as_str()
        .or_else(|| q["tip"].as_str())
        .or_else(|| q["indication"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let hint_lbl = if is_ar { "تلميح" } else { "Indice" };
    let hint_box_html = match q_hint {
        Some(h) if !st.submitted && st.hint_revealed => format!(
            r##"<section class="qz-note qz-note--hint"><div class="qz-note__bar"><span class="qz-note__ico" aria-hidden="true">{ico}</span><p class="qz-note__head ar-auto">{hint_lbl}</p></div><div class="qz-note__body">{}</div></section>"##,
            render_math(h),
            ico = icon("question-circle", 16, ""),
        ),
        _ => String::new(),
    };
    let hint_btn_html = if !st.submitted && !st.hint_revealed && q_hint.is_some() {
        format!(
            r##"<button type="button" class="qz-hint ar-auto" {}>{ico}<span>{hint_lbl}</span></button>"##,
            data_action(Action::QuizHint),
            ico = icon("question-circle", 13, ""),
        )
    } else {
        String::new()
    };

    let feedback_html = if st.submitted {
        let correct_idx = match qtype {
            "mcq" | "error" => QuizState::resolve_mcq_correct_idx(q),
            "boolean" => {
                let expected = q["isTrue"]
                    .as_bool()
                    .or_else(|| q["correct"].as_bool())
                    .or_else(|| q["answer"].as_bool())
                    .or_else(|| q["correctAnswer"].as_bool())
                    .unwrap_or(true);
                Some(if expected { 0 } else { 1 })
            }
            _ => None,
        };
        let val_lbl = if qtype == "boolean" {
            match (correct_idx, is_ar) {
                (Some(0), true) => "صحيح",
                (Some(1), true) => "خطأ",
                (Some(0), false) => "Vrai",
                (Some(1), false) => "Faux",
                _ => "",
            }
        } else {
            ""
        };
        let correct_label = if qtype == "boolean" {
            None
        } else {
            correct_idx.and_then(|i| ["A", "B", "C", "D", "E", "F"].get(i).copied())
        };
        let head = feedback_heading(
            st.last_correct,
            st.time_left == 0,
            qtype,
            correct_label,
            val_lbl,
            idx,
            is_ar,
        );
        let pista_lbl = if is_ar { "ملاحظة :" } else { "Piste :" };
        let diag_html = match st.last_feedback_hint.as_deref() {
            Some(h) if !h.is_empty() => format!(
                r##"<p class="qz-note__diag ar-auto"><strong>{pista_lbl}</strong> {}</p>"##,
                esc(localize_diag_hint(h, is_ar))
            ),
            _ => String::new(),
        };
        let exp_html = if explanation.is_empty() {
            String::new()
        } else {
            format!(r##"<div class="qz-note__body">{}</div>"##, render_math(explanation))
        };
        let certitude_html = certitude_retour(st.last_correct, st.certitude, is_ar)
            .map(|t| format!(r##"<p class="qz-note__sur ar-auto">{t}</p>"##))
            .unwrap_or_default();
        let note_ico = if st.last_correct { stroke_ok } else { stroke_bad };
        format!(
            r##"<section class="qz-note qz-note--{tone}" aria-live="polite"><div class="qz-note__bar"><span class="qz-note__ico" aria-hidden="true">{note_ico}</span><p class="qz-note__head ar-auto">{head}</p></div>{certitude_html}{diag_html}{exp_html}</section>"##,
            tone = if st.last_correct { "ok" } else { "ko" },
        )
    } else {
        String::new()
    };

    // Pied : [ ‹ Précédent ] … [ Passer ], puis, dès qu'une réponse est choisie, les trois
    // façons de valider, enfin [ Suivant › ] (miroir en arabe). Aucune n'est mise en avant :
    // un bouton principal pousserait à se dire sûr.
    let prev_lbl = if is_ar { "السابق" } else { "Précédent" };
    let prev_ico = icon(if is_ar { "chevron-right" } else { "chevron-left" }, 15, "");
    let prev_dis = if idx == 0 { " disabled" } else { "" };
    // Réponse à taper ou à ordonner : la validation reste affichée à côté de « Passer ».
    let libre = matches!(qtype, "input" | "order");
    let pret = st.peut_valider();
    let mut foot_end = String::new();
    if st.submitted {
        let last = idx + 1 >= total;
        let next_lbl = match (last, is_ar) {
            (true, true) => "عرض النتائج",
            (true, false) => "Voir les résultats",
            (false, true) => "التالي",
            (false, false) => "Suivant",
        };
        let next_ico = icon(if is_ar { "chevron-left" } else { "chevron-right" }, 15, "");
        foot_end = format!(
            r##"<button type="button" class="qz-btn qz-btn--next ar-auto" {}><span>{next_lbl}</span>{next_ico}</button>"##,
            data_action(Action::QuizNext),
        );
    } else {
        if libre || !pret {
            foot_end = format!(
                r##"<button type="button" class="qz-btn qz-btn--ghost ar-auto" {}>{}</button>"##,
                data_action(Action::QuizSkip),
                if is_ar { "تخطي" } else { "Passer" },
            );
        }
        if libre || pret {
            foot_end.push_str(&certitude_boutons(pret, is_ar));
        }
    }

    let prompt_h2 = format!(r##"<h2 class="qz-q__txt">{}</h2>"##, render_math(prompt));
    let prompt_wrapped = wrap_with_media(&q["media"], &prompt_h2, "quiz", "default", &st.base_dir, root_prefix);

    let back_aria = if st.is_concours {
        if is_ar { "العودة إلى المباريات" } else { "Retour aux concours" }
    } else if is_ar {
        "العودة إلى البرنامج"
    } else {
        "Retour au programme"
    };
    let timer_aria = if is_ar { "الوقت المتبقي" } else { "Temps restant" };
    let qnum_aria = if is_ar { format!("السؤال {} من {}", idx + 1, total) } else { format!("Question {} sur {}", idx + 1, total) };
    let pct = ((ratio * 100.0).round() as u32).min(100);
    let timer_cls = timer_state_class(st.time_left, st.submitted);
    let skipped_tag = if st.is_current_skipped() {
        format!(r##"<span class="qz-tag ar-auto">{}</span>"##, if is_ar { "تم التخطي" } else { "Passée" })
    } else {
        String::new()
    };
    let q_meta = if skipped_tag.is_empty() && hint_btn_html.is_empty() {
        String::new()
    } else {
        format!(r##"<div class="qz-q__meta">{skipped_tag}{hint_btn_html}</div>"##)
    };
    let timer_html = render_timer_pill(
        "quiz-timer",
        "quiz-timer-val",
        &fmt_clock(st.time_left),
        "",
        timer_cls,
        timer_aria,
        "qz-timer",
    );
    format!(
        r##"<div class="rp qz-prog no-print" style="--qp:{ratio:.3}" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="{pct}" aria-label="{qnum_aria}"><i id="quiz-prog"></i></div>
        <main class="page-main page-main--quiz" id="quiz" data-q="{idx}" data-state="{state}" data-kind="{kind}">
          <header class="qz-bar no-print">
            <a class="ib qz-back" href="{back_href}" aria-label="{back_aria}" title="{back_aria}">{ico_back}</a>
            <div class="qz-epi">
              <span class="qz-epi__rule" aria-hidden="true"></span>
              <span class="qz-count" dir="ltr" aria-label="{qnum_aria}" title="{qnum_aria}"><b>{cur:02}</b><i>/</i>{total:02}</span>
              <span class="qz-epi__rule is-right" aria-hidden="true"></span>
            </div>
            <div class="qz-bar__end">{timer_html}</div>
          </header>
          <div class="qz-stage">
            <section class="qz-q">{q_meta}{prompt_wrapped}</section>
            {body_html}
            {hint_box_html}
            {feedback_html}
          </div>
          <footer class="qz-foot no-print">
            <button type="button" class="qz-btn qz-btn--ghost qz-btn--prev ar-auto" {act_prev}{prev_dis}>{prev_ico}<span>{prev_lbl}</span></button>
            <div class="qz-foot__end">{foot_end}</div>
          </footer>
        </main>"##,
        cur = idx + 1,
        state = if st.submitted { "answered" } else { "open" },
        act_prev = data_action(Action::QuizPrev),
        ico_back = icon("arrow-left", 17, "ico-back"),
    )
}

/// Les trois façons de valider. Le groupe entier s'active quand une réponse est prête.
fn certitude_boutons(pret: bool, is_ar: bool) -> String {
    let boutons: String = [AU_HASARD, EN_HESITANT, SANS_HESITER]
        .iter()
        .map(|&c| {
            format!(
                r##"<button type="button" class="qz-sur__btn" {act} data-conf="{c}"><i aria-hidden="true"><b></b><b></b><b></b></i><span class="ar-auto">{lbl}</span></button>"##,
                act = data_action(Action::QuizSubmit),
                lbl = certitude_label(c, is_ar),
            )
        })
        .collect();
    format!(
        r##"<fieldset class="qz-sur" id="quiz-sur"{dis}><legend class="ar-auto">{lbl}</legend>{boutons}</fieldset>"##,
        dis = if pret { "" } else { " disabled" },
        lbl = if is_ar { "أؤكّد إجابتي" } else { "Je valide ma réponse" },
    )
}

/// Ce que la réponse et la certitude disent ensemble. Juste et sans hésiter : rien à ajouter.
fn certitude_retour(juste: bool, certitude: Option<u8>, is_ar: bool) -> Option<&'static str> {
    Some(match (juste, certitude?, is_ar) {
        (true, SANS_HESITER, _) => return None,
        (false, SANS_HESITER, false) => "Vous avez répondu sans hésiter : cette idée est à corriger.",
        (false, SANS_HESITER, true) => "أجبت دون تردّد: هذه الفكرة تحتاج إلى تصحيح.",
        (false, EN_HESITANT, false) => "Votre hésitation était justifiée : voici le point à revoir.",
        (false, EN_HESITANT, true) => "كان تردّدك في محلّه: هذه هي النقطة التي يجب مراجعتها.",
        (false, _, false) => "Vous le sentiez : ce point reste à apprendre.",
        (false, _, true) => "كنت تشعر بذلك: هذه النقطة ما زالت تحتاج إلى تعلّم.",
        (true, EN_HESITANT, false) => "Juste malgré le doute : l’explication vous évitera d’hésiter la prochaine fois.",
        (true, EN_HESITANT, true) => "إجابة صحيحة رغم التردّد: الشرح يساعدك على عدم التردّد في المرة القادمة.",
        (true, _, false) => "Juste, mais au hasard : ce point n’est pas encore acquis.",
        (true, _, true) => "صحيح، لكن بالتخمين: هذه النقطة لم تُكتسب بعد.",
    })
}

/// Bilan de certitude : ce qui est vraiment acquis, puis la réussite de chaque niveau.
/// Vide si l'élève ne s'est prononcé sur aucune question.
fn certitude_bilan(st: &QuizState, is_ar: bool) -> String {
    let cal = st.certitudes();
    if cal.iter().all(|n| n[1] == 0) {
        return String::new();
    }
    let total = st.questions.len();
    let [_, doute, sur] = cal;
    let fausses = sur[1] - sur[0];
    let lignes: String = [SANS_HESITER, EN_HESITANT, AU_HASARD]
        .iter()
        .map(|&c| (c, cal[c as usize]))
        .filter(|(_, n)| n[1] > 0)
        .map(|(c, [ok, n])| {
            let compte = match (is_ar, ok) {
                (true, _) => format!(r#"<bdi dir="ltr">{ok} / {n}</bdi> صحيحة"#),
                (false, 0 | 1) => format!("{ok} juste sur {n}"),
                (false, _) => format!("{ok} justes sur {n}"),
            };
            format!(
                r##"<li data-conf="{c}"><span class="ar-auto">{lbl}</span><i aria-hidden="true" style="--v:{v}%"></i><span class="ar-auto">{compte}</span></li>"##,
                lbl = certitude_label(c, is_ar),
                v = ok * 100 / n,
            )
        })
        .collect();
    let conclusion = match (is_ar, fausses) {
        (false, 1) => "Une réponse donnée sans hésiter était fausse. Commencez par elle : c’est une idée à corriger.".to_string(),
        (true, 1) => "إجابة واحدة قدّمتها دون تردّد كانت خاطئة. ابدأ بها: إنها فكرة تحتاج إلى تصحيح.".to_string(),
        (false, n) if n > 1 => format!("{n} réponses données sans hésiter étaient fausses. Commencez par elles : ce sont des idées à corriger."),
        (true, n) if n > 1 => format!("{n} إجابات قدّمتها دون تردّد كانت خاطئة. ابدأ بها: إنها أفكار تحتاج إلى تصحيح."),
        (false, _) if doute[1] >= 3 && doute[0] * 5 >= doute[1] * 4 => "Vous en savez plus que vous ne le pensez : vos réponses hésitantes sont presque toutes justes.".into(),
        (true, _) if doute[1] >= 3 && doute[0] * 5 >= doute[1] * 4 => "معرفتك أفضل مما تظن: إجاباتك المتردّدة صحيحة كلها تقريباً.".into(),
        (false, _) if sur[0] > 0 => "Votre jugement est fiable : tout ce que vous avez validé sans hésiter est juste.".into(),
        (true, _) if sur[0] > 0 => "حكمك موثوق: كل ما أكّدته دون تردّد صحيح.".into(),
        (false, _) => "Rien n’a été validé sans hésiter : révisez ces points, puis recommencez.".into(),
        (true, _) => "لم تؤكّد أي إجابة دون تردّد: راجع هذه النقاط ثم أعد المحاولة.".into(),
    };
    let (titre, sous) = if is_ar {
        ("المكتسب فعلاً", "إجابات صحيحة دون تردّد")
    } else {
        ("Vraiment acquis", "réponses justes, données sans hésiter")
    };
    format!(
        r##"<section class="qz-acquis" aria-labelledby="qz-acquis-t">
          <h3 id="qz-acquis-t" class="ar-auto">{titre}</h3>
          <p class="qz-acquis__n"><b dir="ltr">{acquis} / {total}</b> <span class="ar-auto">{sous}</span></p>
          <ul>{lignes}</ul>
          <p class="qz-acquis__mot ar-auto">{conclusion}</p>
        </section>"##,
        acquis = sur[0],
    )
}

/// Longueur visuelle approximative d'un choix (sans sur-compter la syntaxe LaTeX).
fn visible_option_len(raw: &str) -> usize {
    let mut len = 0usize;
    let mut chars = raw.trim().chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '$' | '{' | '}' => {}
            '\\' => {
                let mut cmd = String::new();
                while let Some(&nc) = chars.peek() {
                    if nc.is_ascii_alphabetic() {
                        cmd.push(nc);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if matches!(cmd.as_str(), "infty" | "pi" | "le" | "ge" | "neq" | "to" | "pm" | "times" | "cdot" | "in" | "notin") {
                    len += 1;
                } else if matches!(cmd.as_str(), "lim" | "sin" | "cos" | "tan" | "ln" | "exp") {
                    len += cmd.len();
                }
            }
            _ => len += 1,
        }
    }
    len
}

/// Détecte un choix binaire évident (Vrai/Faux, Oui/Non, صحيح/خطأ) pour omettre les lettres A/B.
fn is_binary_polar_options(texts: &[&str]) -> bool {
    if texts.len() != 2 {
        return false;
    }
    let norm = |s: &str| s.trim().trim_end_matches('.').to_lowercase();
    let a = norm(texts[0]);
    let b = norm(texts[1]);
    matches!(
        (a.as_str(), b.as_str()),
        ("vrai", "faux") | ("faux", "vrai")
        | ("oui", "non") | ("non", "oui")
        | ("صحيح", "خطأ") | ("خطأ", "صحيح")
        | ("نعم", "لا") | ("لا", "نعم")
    )
}

/// Formule un en-tête de correction professionnel, humain, ciblé et varié (sans tirets).
fn feedback_heading(
    last_correct: bool,
    timed_out: bool,
    qtype: &str,
    correct_label: Option<&str>,
    val_lbl: &str,
    idx: usize,
    is_ar: bool,
) -> String {
    if timed_out {
        if is_ar {
            let out = r#"<span class="qz-timeout">انتهى الوقت.</span>"#;
            return if qtype == "boolean" && !val_lbl.is_empty() {
                format!("{out} الإجابة الصحيحة هي « {val_lbl} ».")
            } else if let Some(l) = correct_label {
                format!("{out} كان الخيار الصحيح هو {l}.")
            } else {
                format!("{out} إليك الفكرة الأساسية للحل.")
            };
        }
        let out = r#"<span class="qz-timeout">Temps écoulé.</span>"#;
        return if qtype == "boolean" && !val_lbl.is_empty() {
            format!("{out} L’affirmation était « {val_lbl} ».")
        } else if let Some(l) = correct_label {
            format!("{out} La réponse attendue était le choix {l}.")
        } else {
            format!("{out} Voici l’essentiel à retenir.")
        };
    }

    if last_correct {
        if is_ar {
            if qtype == "boolean" && !val_lbl.is_empty() {
                return match idx % 4 {
                    0 => format!("أحسنت، العبارة فعلاً « {val_lbl} »."),
                    1 => format!("إجابة دقيقة، الجواب هو « {val_lbl} »."),
                    2 => format!("ممتاز، « {val_lbl} » هو الاختيار الصحيح."),
                    _ => format!("صحيح تماماً، الإجابة هي « {val_lbl} »."),
                };
            }
            if let Some(l) = correct_label {
                return match idx % 4 {
                    0 => format!("أحسنت، الخيار {l} هو الصحيح."),
                    1 => format!("ممتاز، تفكير سليم على الخيار {l}."),
                    2 => format!("إجابة موفّقة، الخيار {l} دقيق تماماً."),
                    _ => format!("عمل رائع، الخيار {l} يطابق المطلوب."),
                };
            }
            return match idx % 4 {
                0 => "أحسنت، إجابتك صحيحة تماماً.".into(),
                1 => "ممتاز، نتيجة دقيقة ومنهجية سليمة.".into(),
                2 => "إجابة موفّقة، واصل بهذا الإيقاع.".into(),
                _ => "صحيح تماماً، عمل متقن.".into(),
            };
        }
        if qtype == "boolean" && !val_lbl.is_empty() {
            return match idx % 4 {
                0 => format!("Exact, la proposition est bien « {val_lbl} »."),
                1 => format!("Bien vu, il s’agit effectivement de « {val_lbl} »."),
                2 => format!("Parfait, la réponse « {val_lbl} » est juste."),
                _ => format!("Juste, vous avez bien identifié « {val_lbl} »."),
            };
        }
        if let Some(l) = correct_label {
            return match idx % 5 {
                0 => format!("Exact, le choix {l} est la bonne réponse."),
                1 => format!("Bien joué, c’est effectivement le choix {l}."),
                2 => format!("Parfait, le choix {l} répond avec précision."),
                3 => format!("Juste, beau raisonnement sur le choix {l}."),
                _ => format!("Excellente réponse, le choix {l} est exact."),
            };
        }
        return match idx % 4 {
            0 => "Exact, votre réponse est juste.".into(),
            1 => "Bien joué, raisonnement parfaitement maîtrisé.".into(),
            2 => "Parfait, le résultat est tout à fait juste.".into(),
            _ => "Excellente précision dans votre réponse.".into(),
        };
    }

    if is_ar {
        if qtype == "boolean" && !val_lbl.is_empty() {
            return match idx % 4 {
                0 => format!("الإجابة الصحيحة هي « {val_lbl} »."),
                1 => format!("الصواب في هذه العبارة هو « {val_lbl} »."),
                2 => format!("العبارة في الواقع « {val_lbl} »."),
                _ => format!("الإجابة المنتظرة هنا هي « {val_lbl} »."),
            };
        }
        if let Some(l) = correct_label {
            return match idx % 4 {
                0 => format!("الخيار الصحيح هو {l}."),
                1 => format!("الجواب الأدق هنا هو الخيار {l}."),
                2 => format!("كان ينبغي اختيار الإجابة {l}."),
                _ => format!("الخيار {l} هو الذي يحقق المطلوب."),
            };
        }
        return match idx % 3 {
            0 => "لنراجع معاً خطوات الحل الصحيحة.".into(),
            1 => "إليك النقطة الأساسية لحل هذا السؤال.".into(),
            _ => "لنتأمل الطريقة الدقيقة بهدوء.".into(),
        };
    }

    if qtype == "boolean" && !val_lbl.is_empty() {
        return match idx % 4 {
            0 => format!("La proposition est en réalité « {val_lbl} »."),
            1 => format!("Il fallait ici répondre « {val_lbl} »."),
            2 => format!("La réponse attendue était « {val_lbl} »."),
            _ => format!("En réalité, l’affirmation est « {val_lbl} »."),
        };
    }
    if let Some(l) = correct_label {
        return match idx % 5 {
            0 => format!("La bonne réponse est le choix {l}."),
            1 => format!("Il fallait ici retenir le choix {l}."),
            2 => format!("C’est le choix {l} qui répond à la question."),
            3 => format!("La réponse attendue était le choix {l}."),
            _ => format!("Sur cette question, l’option correcte est le choix {l}."),
        };
    }
    match idx % 3 {
        0 => "Reprenons ensemble la méthode attendue.".into(),
        1 => "Voici le point clé pour réussir cette question.".into(),
        _ => "Observons ensemble la démarche exacte.".into(),
    }
}

/// État du minuteur : « is-warn » sous 20 s, « is-low » sous 10 s, « is-out » à zéro.
pub fn timer_state_class(time_left: u64, submitted: bool) -> &'static str {
    if submitted {
        if time_left == 0 { " is-out" } else { "" }
    } else if time_left <= 10 {
        " is-low"
    } else if time_left <= 20 {
        " is-warn"
    } else {
        ""
    }
}

fn render_quiz_results(st: &QuizState, back_href: &str, is_ar: bool) -> String {
    let total = st.questions.len().max(1);
    let pct_num = ((st.score * 100) / total) as u64;
    let pct_f = (st.score as f64 * 100.0) / (total as f64);
    let headline = if pct_f >= 80.0 {
        if is_ar { "عمل ممتاز!" } else { "Excellent travail !" }
    } else if pct_f >= 50.0 {
        if is_ar { "نتيجة جيدة، واصل!" } else { "Bon résultat, continuez !" }
    } else if is_ar {
        "راجع ملخص الدرس وحاول مجدداً"
    } else {
        "À retravailler avec la fiche"
    };

    // Les réponses fausses données sans hésiter passent en tête : ce sont les plus tenaces.
    let mut ordre: Vec<&QuizAnswerRecord> = st.history.iter().collect();
    ordre.sort_by_key(|r| r.correct || r.certitude != Some(SANS_HESITER));
    let review: String = ordre
        .iter()
        .map(|rec| {
            let certitude = rec
                .certitude
                .map(|c| format!(r#"<span class="qz-review__sur ar-auto">{} {}</span>"#, if is_ar { "أجبت" } else { "Répondu" }, certitude_label(c, is_ar).to_lowercase()))
                .unwrap_or_default();
            format!(
                r##"<div class="qz-review__item {cls}"><span class="qz-review__ico">{ico}</span><div class="qz-review__body"><p class="qz-review__q"><span class="qz-review__n" dir="ltr">Q{}</span><span class="qz-review__tx" dir="auto">{}</span></p>{certitude}{exp}</div></div>"##,
                rec.question_idx + 1,
                render_math_inline(&rec.prompt),
                cls = if rec.correct { "is-good" } else { "is-bad" },
                ico = icon(if rec.correct { "circle-check" } else { "circle-xmark" }, 15, ""),
                exp = if rec.explanation.is_empty() {
                    String::new()
                } else {
                    format!(r##"<div class="qz-review__exp" dir="auto">{}</div>"##, render_math(&rec.explanation))
                }
            )
        })
        .collect();

    let tier = if pct_f >= 80.0 {
        "hi"
    } else if pct_f >= 50.0 {
        "mid"
    } else {
        "low"
    };
    let wrong_count = st.history.iter().filter(|r| !r.correct).count();
    let retry_wrong_btn = if wrong_count > 0 {
        let lbl = if is_ar {
            format!("مراجعة أخطائي ({wrong_count})")
        } else {
            format!("Retravailler mes erreurs ({wrong_count})")
        };
        format!(
            r##"<button type="button" class="qz-btn qz-btn--go ar-auto" {}>{lbl}</button>"##,
            data_action(Action::QuizRetryWrong),
        )
    } else {
        String::new()
    };

    let ex_link = if !st.is_concours {
        if pct_f < 50.0 {
            let lbl = if is_ar { "مراجعة ملخص الدرس" } else { "Revoir la fiche de cours" };
            format!(
                r##"<a class="qz-btn qz-btn--soft ar-auto" href="#/eleve/{}">{lbl}</a>"##,
                esc_attr(&st.class_id)
            )
        } else {
            let ex_cls = if wrong_count == 0 { "qz-btn qz-btn--go ar-auto" } else { "qz-btn qz-btn--soft ar-auto" };
            let lbl = if is_ar { "الانتقال إلى التمارين ←" } else { "Passer aux exercices →" };
            format!(
                r##"<a class="{ex_cls}" href="#/eleve/{}/exercices/{}">{lbl}</a>"##,
                esc_attr(&st.class_id),
                esc_attr(&st.chapter_id)
            )
        }
    } else {
        String::new()
    };

    let score_pill = if is_ar {
        format!(r#"<span class="ar-auto"><b dir="ltr">{score} / {total}</b> إجابات صحيحة</span>"#, score = st.score)
    } else {
        format!(r#"<span><b>{score} / {total}</b> bonnes réponses</span>"#, score = st.score)
    };
    let time_pill = if is_ar {
        format!(r#"<span class="ar-auto">المدة <b dir="ltr">{dur}</b></span>"#, dur = fmt_time(st.total_elapsed))
    } else {
        format!(r#"<span>Temps <b>{dur}</b></span>"#, dur = fmt_time(st.total_elapsed))
    };
    let retry_lbl = if is_ar { "إعادة المحاولة" } else { "Recommencer" };
    let bilan_lbl = if is_ar { "النتيجة" } else { "Bilan" };
    let back_lbl = if st.is_concours {
        if is_ar { "العودة إلى المباريات" } else { "Retour aux concours" }
    } else if is_ar {
        "العودة إلى البرنامج"
    } else {
        "Retour au programme"
    };

    format!(
        r##"<main class="page-main page-main--quiz" id="quiz" data-state="done">
          <header class="qz-bar no-print">
            <a class="ib qz-back" href="{back_href}" aria-label="{back_lbl}" title="{back_lbl}">{ico_back}</a>
            <div class="qz-epi">
              <span class="qz-epi__rule" aria-hidden="true"></span>
              <span class="qz-epi__lbl ar-auto">{bilan_lbl}</span>
              <span class="qz-epi__rule is-right" aria-hidden="true"></span>
            </div>
            <div class="qz-bar__end"></div>
          </header>
          <div class="qz-stage">
            <section class="qz-q qz-end" data-tier="{tier}">
              <div class="qz-end__ring" style="--p:{pct_num}"><b dir="ltr">{pct_str}</b></div>
              <h2 class="qz-end__title ar-auto">{headline}</h2>
              <div class="qz-end__stats">{score_pill}{time_pill}</div>
              <div class="qz-end__acts">
                {retry_wrong_btn}
                <button type="button" class="qz-btn qz-btn--soft ar-auto" {act_retry}>{ico_re}<span>{retry_lbl}</span></button>
                {ex_link}
              </div>
            </section>
            {acquis}
            <div class="qz-review">{review}</div>
          </div>
        </main>"##,
        acquis = certitude_bilan(st, is_ar),
        act_retry = data_action(Action::QuizRetry),
        pct_str = fmt_pct(pct_f),
        ico_re = icon("refresh", 14, ""),
        ico_back = icon("arrow-left", 17, "ico-back"),
    )
}

#[cfg(test)]
mod quiz_media_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn renders_question_media_with_style_and_width() {
        let doc = json!({
            "title": "Mise à niveau",
            "questions": [{
                "type": "mcq",
                "prompt": "À la lecture de la courbe $C_f$...",
                "media": {
                    "src": "/data/2eme-bac-sc-math/mise-a-niveau/quiz/figures/qcm_lecture_graphique_limites_variations.svg",
                    "position": "bottom",
                    "width": "62%",
                    "alt": "Courbe Cf",
                    "caption": "Courbe représentative de $f$",
                    "style": { "border": true, "shadow": true, "rounded": true }
                },
                "options": ["A", "B"],
                "correctIndex": 0
            }]
        });
        let mut st = QuizState::default();
        st.init_from_doc("2eme-bac-sc-math", "mise-a-niveau", &doc, false, "", "");
        st.set_source_path("data/2eme-bac-sc-math/mise-a-niveau/quiz/mise-a-niveau_quiz.json");
        let html = render_quiz_view(&st, false, false, "");
        assert!(html.contains(r#"class="media-fig media-fig--quiz""#));
        assert!(html.contains("public/data/2eme-bac-sc-math/mise-a-niveau/quiz/figures/qcm_lecture_graphique_limites_variations.svg"));
        assert!(html.contains(r#"style="max-width:62%""#));
        assert!(html.contains("has-border"));
        assert!(html.contains("shadow-md"));
        assert!(html.contains("is-round"));
        assert!(html.contains("is-svg"));
        assert!(!html.contains("data-theme-toggle"));
        assert!(!html.contains(r#"data-theme-icon="1""#));
        assert!(!html.contains(&data_action(Action::SetLang)));
        assert!(!html.contains(&data_action(Action::ToggleLang)));
        // No redundant Question X/Y badge or dot inside quiz card; counter lives in top bar
        assert!(!html.contains("exo-badge-dot"));
        assert!(!html.contains("quiz-kicker"));
        assert!(html.contains(&format!("{} disabled", data_action(Action::QuizPrev))));
        assert!(html.contains(&format!("{}>Passer</button>", data_action(Action::QuizSkip))));
        assert!(!html.contains(&data_action(Action::QuizSubmit)), "rien à valider avant d'avoir choisi");
        // Arabic mode translates quiz chrome cleanly with RTL-mirrored labels & directional chevrons
        let ar_html = render_quiz_view(&st, true, true, "");
        assert!(ar_html.contains("تخطي"));
        assert!(ar_html.contains("السابق"));
        assert!(!ar_html.contains("quiz-kicker"));
        assert!(!ar_html.contains("quiz-type-tag"));
        assert!(!ar_html.contains("اختيار من متعدد"));
        assert!(!ar_html.contains("exo-badge-dot"));
        assert!(!ar_html.contains("data-theme-toggle"));
    }

    #[test]
    fn quiz_prev_and_skip_preserve_state_and_support_rtl_boolean() {
        let doc = json!({
            "title": "Logarithmes",
            "questions": [
                { "type": "boolean", "prompt": "$\\ln(1)=0$", "isTrue": true },
                { "type": "mcq", "prompt": "$\\ln(e)=$", "options": ["0", "1"], "correctIndex": 1 }
            ]
        });
        let mut st = QuizState::default();
        st.init_from_doc("2eme-bac-sc-math", "fonctions-logarithmes", &doc, false, "", "");
        let ar_bool = render_quiz_view(&st, false, true, "");
        assert!(ar_bool.contains("qz-opts--tf"));
        assert!(ar_bool.contains(r#"data-kind="tf""#));
        assert!(ar_bool.contains("صحيح"));
        assert!(ar_bool.contains("خطأ"));
        assert!(!ar_bool.contains("qz-opt__key"), "boolean Vrai/Faux options must omit A/B numbering");
        assert!(ar_bool.contains("qz-opt--nokey"));

        // Skip Q1 -> moves to Q2 with Précédent enabled
        assert!(!st.skip_current());
        assert_eq!(st.current_idx, 1);
        let q2_html = render_quiz_view(&st, false, false, "");
        assert!(q2_html.contains(&format!("{}>", data_action(Action::QuizPrev))));

        // Answer Q2 correctly
        st.selected_choice = Some(1);
        assert!(st.evaluate_current());
        assert_eq!(st.score, 1);

        // Go back to skipped Q1 -> displays Passée tag and allows answering now
        assert!(st.go_prev());
        assert_eq!(st.current_idx, 0);
        assert!(st.is_current_skipped());
        let q1_back = render_quiz_view(&st, false, false, "");
        assert!(q1_back.contains("Passée"));
        st.selected_choice = Some(0);
        assert!(st.evaluate_current());
        assert_eq!(st.score, 2);
        assert!(!st.is_current_skipped());

        // Advance back to already-submitted Q2 -> shows Suivant/Voir les résultats without Passer
        assert!(!st.advance());
        assert_eq!(st.current_idx, 1);
        assert!(st.submitted);
        let q2_done = render_quiz_view(&st, false, false, "");
        assert!(!q2_done.contains(&data_action(Action::QuizSkip)));
        assert!(q2_done.contains("Voir les résultats"));

        // Finish cleanly without duplicating score
        assert!(st.advance());
        assert!(st.finished);
        assert_eq!(st.score, 2);
        assert_eq!(st.history.len(), 2);
    }

    #[test]
    fn grades_math_equivalence_detects_sign_error_and_retries_wrong_only() {
        let doc = json!({
            "title": "Analyse",
            "questions": [
                { "type": "input", "prompt": "Calculer $\\frac{1}{2}$", "answer": "\\frac{1}{2}", "hint": "Divisez 1 par 2." },
                { "type": "input", "prompt": "Calculer $3-5$", "answer": "-2" }
            ]
        });
        let mut st = QuizState::default();
        st.init_from_doc("2eme-bac-sc-math", "limites", &doc, false, "", "");
        // Question 1: French decimal 0,5 matches \frac{1}{2}
        st.input_value = "0,5".into();
        assert!(st.evaluate_current());
        assert!(st.last_feedback_hint.is_none());
        assert!(!st.advance());
        // Question 2: Opposite sign triggers pedagogical hint
        st.input_value = "2".into();
        assert!(!st.evaluate_current());
        assert_eq!(st.last_feedback_hint.as_deref(), Some("Attention au signe !"));
        assert!(st.advance());
        assert!(st.finished);
        // Results screen proposes targeted retry
        let res_html = render_quiz_view(&st, false, false, "");
        assert!(res_html.contains("Retravailler mes erreurs (1)"));
        // Retry wrong only keeps only Q2
        assert_eq!(st.retry_wrong_only(), 1);
        assert_eq!(st.questions.len(), 1);
        assert_eq!(st.questions[0]["answer"], json!("-2"));
        // Restart full restores both questions
        st.restart_full();
        assert_eq!(st.questions.len(), 2);
    }

    #[test]
    fn renders_unified_top_navbar_with_number_and_timer() {
        let doc = json!({
            "title": "Suites numériques",
            "questions": [
                { "type": "mcq", "prompt": "Q1 ?", "options": ["A", "B"], "correctIndex": 0 },
                { "type": "mcq", "prompt": "Q2 ?", "options": ["C", "D"], "correctIndex": 1 }
            ]
        });
        let mut st = QuizState::default();
        st.init_from_doc("2eme-bac-sc-math", "suites-numeriques", &doc, false, "", "");
        st.time_left = 18;
        let html = render_quiz_view(&st, false, false, "");
        assert!(html.contains(r#"<header class="qz-bar no-print">"#));
        assert!(html.contains(r#"<span class="qz-count" dir="ltr" aria-label="Question 1 sur 2" title="Question 1 sur 2"><b>01</b><i>/</i>02</span>"#));
        assert!(html.contains(r#"class="mx-timer qz-timer is-warn" id="quiz-timer""#));
        assert!(html.contains(r#"<bdi id="quiz-timer-val" class="mx-timer__val" dir="ltr">00:18</bdi>"#));
        assert!(html.contains(r#"data-q="0" data-state="open" data-kind="grid""#));
        // Deux réponses courtes : cartes en grille, lettre et contenu.
        assert!(html.contains(r#"class="qz-opts qz-opts--grid qz-opts--short" data-n="2" role="radiogroup""#));
        assert!(html.contains(r#"<b class="qz-opt__key">A</b>"#));
        st.time_left = 7;
        assert!(render_quiz_view(&st, false, false, "").contains(r#"class="mx-timer qz-timer is-low""#));
        // Après validation : bonne réponse et choix erroné signalés par état/icône (sans badges flottants redondants).
        st.selected_choice = Some(1);
        st.evaluate_current();
        let done = render_quiz_view(&st, false, false, "");
        assert!(done.contains(r#"class="qz-opt is-ok""#));
        assert!(done.contains(r#"class="qz-opt is-bad""#));
        assert!(!done.contains("qz-opt__tag"), "floating redundant choice tags must be omitted");
        assert!(done.contains(r#"class="qz-stroke qz-stroke--ok""#));
        assert!(done.contains(r#"class="qz-stroke qz-stroke--bad""#));
        assert!(done.contains(r#"class="qz-note qz-note--ko""#));
        assert!(done.contains("La bonne réponse est le choix A."));
        assert!(!done.contains("—"), "explanation header must not contain dashes");
        assert!(!done.contains("qz-note__kicker"), "explication badge must be omitted");
        assert!(done.contains(r#"data-state="answered""#));
        assert!(!html.contains("data-theme-toggle"), "dark mode button must not be displayed on Quiz page");
    }

    #[test]
    fn long_answers_switch_to_list_and_clock_is_padded() {
        let long = "Une réponse rédigée en toutes lettres, bien plus longue qu'une formule";
        let doc = json!({ "questions": [ { "type": "mcq", "prompt": "Q ?", "options": [long, "B"], "correctIndex": 0 } ] });
        let mut st = QuizState::default();
        st.init_from_doc("c", "t", &doc, false, "", "");
        assert!(render_quiz_view(&st, false, false, "").contains("qz-opts--list"));
        assert_eq!(fmt_clock(45), "00:45");
        assert_eq!(fmt_clock(125), "02:05");
        assert_eq!(timer_state_class(0, true), " is-out");
        assert_eq!(timer_state_class(15, false), " is-warn");
        assert_eq!(timer_state_class(30, true), "");
    }

    fn quiz_de(n: usize) -> QuizState {
        let qs: Vec<Value> = (0..n)
            .map(|i| json!({ "id": format!("q{i}"), "type": "mcq", "prompt": format!("Q{i} ?"), "options": ["A", "B"], "correctIndex": 0 }))
            .collect();
        let mut st = QuizState::default();
        st.init_from_doc("c", "t", &json!({ "questions": qs }), false, "", "");
        st
    }

    fn repond(st: &mut QuizState, choix: usize, certitude: Option<u8>) {
        st.selected_choice = Some(choix);
        st.certitude = certitude;
        st.evaluate_current();
    }

    #[test]
    fn la_reponse_se_valide_avec_sa_certitude() {
        let mut st = quiz_de(2);
        let submit = data_action(Action::QuizSubmit);
        assert_eq!(render_quiz_view(&st, false, false, "").matches(&submit).count(), 0);
        st.selected_choice = Some(1);
        let html = render_quiz_view(&st, false, false, "");
        assert_eq!(html.matches(&submit).count(), 3);
        for t in ["Je valide ma réponse", "Au hasard", "En hésitant", "Sans hésiter", r#"data-conf="2""#] {
            assert!(html.contains(t), "{t}");
        }
        assert!(!html.contains(&data_action(Action::QuizSkip)), "une réponse choisie se valide");
        let ar = render_quiz_view(&st, false, true, "");
        assert!(ar.contains("أؤكّد إجابتي") && ar.contains("دون تردّد"));

        // Faux sans hésiter : l'idée est à corriger. Juste sans hésiter : aucun commentaire.
        repond(&mut st, 1, Some(SANS_HESITER));
        assert!(render_quiz_view(&st, false, false, "").contains("cette idée est à corriger"));
        st.advance();
        repond(&mut st, 0, Some(SANS_HESITER));
        assert!(!render_quiz_view(&st, false, false, "").contains("qz-note__sur"));
    }

    #[test]
    fn le_bilan_separe_le_score_de_ce_qui_est_acquis() {
        let mut st = quiz_de(5);
        for (choix, c) in [(0, Some(2)), (0, Some(1)), (0, Some(0)), (1, Some(2)), (1, None)] {
            repond(&mut st, choix, c);
            st.advance();
        }
        assert!(st.finished);
        assert_eq!(st.score, 3);
        assert_eq!(st.certitudes(), [[1, 1], [1, 1], [1, 2]]);
        assert_eq!(st.outcome()["cal"], json!([[1, 1], [1, 1], [1, 2]]));
        let html = render_quiz_view(&st, false, false, "");
        assert!(html.contains(r#"<b dir="ltr">1 / 5</b>"#));
        assert!(html.contains("Une réponse donnée sans hésiter était fausse."));
        assert!(html.contains("1 juste sur 2"));
        // La fausse certitude ouvre la liste, avec son vrai numéro.
        let liste = html.split_once(r#"<div class="qz-review">"#).unwrap().1;
        assert!(liste.find(">Q4<").unwrap() < liste.find(">Q1<").unwrap());
    }

    #[test]
    fn le_bilan_se_tait_sans_certitude_et_rassure_qui_doute_a_tort() {
        let mut st = quiz_de(3);
        for _ in 0..3 {
            repond(&mut st, 0, None);
            st.advance();
        }
        assert!(!render_quiz_view(&st, false, false, "").contains("qz-acquis"));
        let mut st = quiz_de(3);
        for _ in 0..3 {
            repond(&mut st, 0, Some(EN_HESITANT));
            st.advance();
        }
        assert!(render_quiz_view(&st, false, false, "").contains("Vous en savez plus que vous ne le pensez"));
        assert!(render_quiz_view(&st, false, true, "").contains("معرفتك أفضل مما تظن"));
    }

    #[test]
    fn la_certitude_survit_a_un_rechargement() {
        let mut st = quiz_de(3);
        repond(&mut st, 1, Some(EN_HESITANT));
        st.advance();
        assert_eq!(st.certitude, None, "la question suivante repart sans certitude");
        let snap = st.attempt_snapshot(10).unwrap();
        let mut st2 = quiz_de(3);
        assert!(st2.restore_attempt(&snap));
        assert_eq!(st2.certitudes(), [[0, 0], [0, 1], [0, 0]]);
        assert_eq!(st2.history[0].certitude, Some(EN_HESITANT));
    }

    #[test]
    fn timeout_keeps_red_timer_and_says_why() {
        let doc = json!({
            "title": "T",
            "questions": [ { "type": "mcq", "prompt": "Q1 ?", "options": ["A", "B"], "correctIndex": 0 } ]
        });
        let mut st = QuizState::default();
        st.init_from_doc("c", "t", &doc, false, "", "");
        st.time_left = 0;
        st.evaluate_current();
        let html = render_quiz_view(&st, false, false, "");
        assert!(html.contains(r#"class="mx-timer qz-timer is-out" id="quiz-timer""#));
        assert!(html.contains(r#"<span class="qz-timeout">Temps écoulé.</span>"#));
    }
}
