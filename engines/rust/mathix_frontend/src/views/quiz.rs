//! Interactive Quiz & Concours Engine (#/eleve/:classId/quiz/... and #/eleve/:classId/concours/...).
//! Styles : assets/css/quiz.css (classes qz-*).

use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{dir_of_path, esc, esc_attr, fmt_pct, fmt_time, icon};
use crate::math_html::{render_math, render_math_inline, wrap_with_media};

pub const QUESTION_TIME_LIMIT: u64 = 45;

#[derive(Clone, Debug)]
pub struct QuizAnswerRecord {
    pub question_idx: usize,
    pub prompt: String,
    pub correct: bool,
    pub explanation: String,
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
        });
        if self.retry_mode {
            out["retry"] = json!(true);
        }
        out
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

    let ok_tag_txt = if is_ar { "إجابة صحيحة" } else { "Bonne réponse" };
    let bad_tag_txt = if is_ar { "اختيارك" } else { "Votre choix" };
    let ok_ico = icon("check", 11, "");
    let bad_ico = icon("xmark", 11, "");
    let dis = if st.submitted { " disabled" } else { "" };

    // Une carte de choix : lettre en haut à gauche, contenu, étiquette flottante après validation.
    let opt_card = |oi: usize, key: &str, body: &str, correct: Option<usize>| -> String {
        let picked = st.selected_choice == Some(oi);
        let (state, tag) = if !st.submitted {
            (if picked { " is-sel" } else { "" }, String::new())
        } else if Some(oi) == correct {
            (" is-ok", format!(r#"<em class="qz-opt__tag ar-auto">{ok_ico}<span>{ok_tag_txt}</span></em>"#))
        } else if picked {
            (" is-bad", format!(r#"<em class="qz-opt__tag ar-auto">{bad_ico}<span>{bad_tag_txt}</span></em>"#))
        } else {
            (" is-dim", String::new())
        };
        format!(
            r##"<button type="button" class="qz-opt{state}" role="radio" aria-checked="{checked}" {act} data-idx="{oi}"{dis}><b class="qz-opt__key">{key}</b><span class="qz-opt__tx">{body}</span>{tag}</button>"##,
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
            // Cartes en grille (2 × 2) pour des réponses courtes ; en liste dès qu'une réponse est longue.
            let layout = if texts.len() <= 4 && texts.iter().all(|t| t.chars().count() <= 48) { "grid" } else { "list" };
            // Réponses très brèves (ℝ, 3, 1/x) : deux colonnes même sur téléphone.
            let short = if layout == "grid" && texts.iter().all(|t| t.chars().count() <= 16) { " qz-opts--short" } else { "" };
            let btns: String = texts
                .iter()
                .enumerate()
                .map(|(oi, txt)| opt_card(oi, letters.get(oi).copied().unwrap_or("?"), &render_math_inline(txt), correct_idx))
                .collect();
            (format!(r##"<div class="qz-opts qz-opts--{layout}{short}" role="radiogroup" aria-label="{group_lbl}">{btns}</div>"##), layout)
        }
        "boolean" => {
            let expected = q["isTrue"]
                .as_bool()
                .or_else(|| q["correct"].as_bool())
                .or_else(|| q["answer"].as_bool())
                .or_else(|| q["correctAnswer"].as_bool())
                .unwrap_or(true);
            let labels = if is_ar { [("صحيح", "أ"), ("خطأ", "ب")] } else { [("Vrai", "A"), ("Faux", "B")] };
            let btns: String = labels
                .iter()
                .enumerate()
                .map(|(oi, (lbl, k))| opt_card(oi, k, lbl, Some(if expected { 0 } else { 1 })))
                .collect();
            (format!(r##"<div class="qz-opts qz-opts--tf" role="radiogroup" aria-label="{group_lbl}">{btns}</div>"##), "tf")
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

    let can_submit = match qtype {
        "input" => !st.input_value.trim().is_empty(),
        "order" => true,
        _ => st.selected_choice.is_some(),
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
            r##"<section class="qz-note qz-note--hint"><p class="qz-note__head ar-auto">{hint_lbl}</p><div class="qz-note__body">{}</div></section>"##,
            render_math(h)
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
        let correct_label = correct_idx.and_then(|i| {
            if is_ar && qtype == "boolean" {
                ["أ", "ب"].get(i).copied()
            } else {
                ["A", "B", "C", "D", "E", "F"].get(i).copied()
            }
        });
        let head = match (correct_label, st.last_correct, is_ar) {
            (Some(l), _, true) => format!("الإجابة الصحيحة هي الخيار {l}. الشرح:"),
            (Some(l), _, false) => format!("La réponse correcte est le choix {l}. Explication :"),
            (None, true, true) => "إجابة صحيحة. الشرح:".to_string(),
            (None, true, false) => "Bonne réponse. Explication :".to_string(),
            (None, false, true) => "تصحيح الإجابة. الشرح:".to_string(),
            (None, false, false) => "Correction. Explication :".to_string(),
        };
        // Temps écoulé : on le dit d'abord, pour que l'élève comprenne pourquoi la question est close.
        let head = if st.time_left == 0 {
            let out = if is_ar { "انتهى الوقت." } else { "Temps écoulé." };
            format!(r##"<span class="qz-timeout">{out}</span> {head}"##)
        } else {
            head
        };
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
        format!(
            r##"<section class="qz-note qz-note--{tone}" aria-live="polite"><p class="qz-note__head ar-auto">{head}</p>{diag_html}{exp_html}</section>"##,
            tone = if st.last_correct { "ok" } else { "ko" },
        )
    } else {
        String::new()
    };

    // Pied : [ ‹ Précédent ] ……… Passer [ Valider ] puis [ Suivant › ] (miroir en arabe).
    let prev_lbl = if is_ar { "السابق" } else { "Précédent" };
    let prev_ico = icon(if is_ar { "chevron-right" } else { "chevron-left" }, 15, "");
    let prev_dis = if idx == 0 { " disabled" } else { "" };
    let skip_btn_html = if st.submitted {
        String::new()
    } else {
        format!(
            r##"<button type="button" class="qz-btn qz-btn--ghost ar-auto" {}>{}</button>"##,
            data_action(Action::QuizSkip),
            if is_ar { "تخطي" } else { "Passer" },
        )
    };
    let cta_btn = if st.submitted {
        let last = idx + 1 >= total;
        let next_lbl = match (last, is_ar) {
            (true, true) => "عرض النتائج",
            (true, false) => "Voir les résultats",
            (false, true) => "التالي",
            (false, false) => "Suivant",
        };
        let next_ico = icon(if is_ar { "chevron-left" } else { "chevron-right" }, 15, "");
        format!(
            r##"<button type="button" class="qz-btn qz-btn--next ar-auto" {}><span>{next_lbl}</span>{next_ico}</button>"##,
            data_action(Action::QuizNext),
        )
    } else {
        format!(
            r##"<button type="button" class="qz-btn qz-btn--go ar-auto" {act_sub}{dis}><span>{val_lbl}</span></button>"##,
            act_sub = data_action(Action::QuizSubmit),
            val_lbl = if is_ar { "تأكيد" } else { "Valider" },
            dis = if can_submit { "" } else { " disabled" }
        )
    };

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
    format!(
        r##"<div class="rp qz-prog no-print" style="--qp:{ratio:.3}" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="{pct}" aria-label="{qnum_aria}"><i id="quiz-prog"></i></div>
        <main class="page-main page-main--quiz" id="quiz" data-q="{idx}" data-state="{state}" data-kind="{kind}">
          <header class="qz-bar no-print">
            <a class="qz-back" href="{back_href}" aria-label="{back_aria}" title="{back_aria}">{ico_back}</a>
            <div class="qz-bar__end">
              <span class="qz-count" dir="ltr" aria-label="{qnum_aria}" title="{qnum_aria}"><b>{cur:02}</b><i>/</i>{total:02}</span>
              <span class="qz-timer{timer_cls}" id="quiz-timer" role="timer" aria-label="{timer_aria}" title="{timer_aria}"><i class="qz-timer__dot" aria-hidden="true"></i><bdi id="quiz-timer-val" class="qz-timer__val" dir="ltr">{tm}</bdi></span>
            </div>
          </header>
          <div class="qz-stage">
            <section class="qz-q">{q_meta}{prompt_wrapped}</section>
            {body_html}
            {hint_box_html}
            {feedback_html}
          </div>
          <footer class="qz-foot no-print">
            <button type="button" class="qz-btn qz-btn--ghost qz-btn--prev ar-auto" {act_prev}{prev_dis}>{prev_ico}<span>{prev_lbl}</span></button>
            <div class="qz-foot__end">{skip_btn_html}{cta_btn}</div>
          </footer>
        </main>"##,
        cur = idx + 1,
        state = if st.submitted { "answered" } else { "open" },
        act_prev = data_action(Action::QuizPrev),
        ico_back = icon("arrow-left", 17, ""),
        tm = fmt_clock(st.time_left),
    )
}

/// Minuteur du quiz : toujours MM:SS (« 00:30 »), chiffres à chasse fixe.
pub fn fmt_clock(sec: u64) -> String {
    format!("{:02}:{:02}", sec / 60, sec % 60)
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

    let review: String = st
        .history
        .iter()
        .enumerate()
        .map(|(i, rec)| {
            format!(
                r##"<div class="qz-review__item {cls}"><span class="qz-review__ico">{ico}</span><div class="qz-review__body"><p class="qz-review__q"><span class="qz-review__n" dir="ltr">Q{}</span><span>{}</span></p>{exp}</div></div>"##,
                i + 1,
                render_math_inline(&rec.prompt),
                cls = if rec.correct { "is-good" } else { "is-bad" },
                ico = icon(if rec.correct { "circle-check" } else { "circle-xmark" }, 15, ""),
                exp = if rec.explanation.is_empty() {
                    String::new()
                } else {
                    format!(r##"<div class="qz-review__exp">{}</div>"##, render_math(&rec.explanation))
                }
            )
        })
        .collect();

    let wrong_count = st.history.iter().filter(|r| !r.correct).count();
    let retry_wrong_btn = if wrong_count > 0 {
        let lbl = if is_ar {
            format!("مراجعة أخطائي ({wrong_count})")
        } else {
            format!("Retravailler mes erreurs ({wrong_count})")
        };
        format!(
            r##"<button type="button" class="btn primary ar-auto" {}>{lbl}</button>"##,
            data_action(Action::QuizRetryWrong),
        )
    } else {
        String::new()
    };

    let ex_link = if !st.is_concours {
        if pct_f < 50.0 {
            let lbl = if is_ar { "مراجعة ملخص الدرس" } else { "Revoir la fiche de cours" };
            format!(
                r##"<a class="btn ar-auto" href="#/eleve/{}">{lbl}</a>"##,
                esc_attr(&st.class_id)
            )
        } else {
            let ex_cls = if wrong_count == 0 { "btn primary ar-auto" } else { "btn ar-auto" };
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
            <a class="qz-back" href="{back_href}" aria-label="{back_lbl}" title="{back_lbl}">{ico_back}</a>
          </header>
          <div class="qz-stage">
            <section class="qz-q qz-end">
              <div class="qz-end__ring" style="--p:{pct_num}"><b dir="ltr">{pct_str}</b></div>
              <h2 class="qz-end__title ar-auto">{headline}</h2>
              <div class="qz-end__stats">{score_pill}{time_pill}</div>
              <div class="qz-end__acts">
                {retry_wrong_btn}
                <button type="button" class="btn ar-auto" {act_retry}>{ico_re} {retry_lbl}</button>
                {ex_link}
              </div>
            </section>
            <div class="qz-review">{review}</div>
          </div>
        </main>"##,
        act_retry = data_action(Action::QuizRetry),
        pct_str = fmt_pct(pct_f),
        ico_re = icon("refresh", 14, ""),
        ico_back = icon("arrow-left", 17, ""),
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
        assert!(html.contains(&data_action(Action::QuizSubmit)));
        // Arabic mode translates quiz chrome cleanly with RTL-mirrored labels & directional chevrons
        let ar_html = render_quiz_view(&st, true, true, "");
        assert!(ar_html.contains("تأكيد"));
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
        assert!(html.contains(r#"class="qz-timer is-warn" id="quiz-timer""#));
        assert!(html.contains(r#"<bdi id="quiz-timer-val" class="qz-timer__val" dir="ltr">00:18</bdi>"#));
        assert!(html.contains(r#"data-q="0" data-state="open" data-kind="grid""#));
        // Deux réponses courtes : cartes en grille, lettre et contenu.
        assert!(html.contains(r#"class="qz-opts qz-opts--grid qz-opts--short" role="radiogroup""#));
        assert!(html.contains(r#"<b class="qz-opt__key">A</b>"#));
        st.time_left = 7;
        assert!(render_quiz_view(&st, false, false, "").contains(r#"class="qz-timer is-low""#));
        // Après validation : bonne réponse étiquetée, choix faux marqué, autres estompés.
        st.selected_choice = Some(1);
        st.evaluate_current();
        let done = render_quiz_view(&st, false, false, "");
        assert!(done.contains(r#"class="qz-opt is-ok""#));
        assert!(done.contains(r#"class="qz-opt is-bad""#));
        assert!(done.contains("Bonne réponse</span></em>"));
        assert!(done.contains("Votre choix</span></em>"));
        assert!(done.contains(r#"class="qz-note qz-note--ko""#));
        assert!(done.contains("La réponse correcte est le choix A. Explication :"));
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
        assert!(html.contains(r#"class="qz-timer is-out" id="quiz-timer""#));
        assert!(html.contains(r#"<span class="qz-timeout">Temps écoulé.</span>"#));
    }
}
