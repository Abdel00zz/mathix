//! Exercise Detail & Exam/Olympiad Detail views (Cahier Seyès & Floating Switcher).

use std::cell::Cell;
use std::collections::BTreeSet;
use maud::{html, PreEscaped};
use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{dir_of_path, esc, esc_attr, fmt_time, icon, render_difficulty_stars, url_encode};
use crate::math_html::{
    render_inline_title, render_math, wrap_with_media,
};
use crate::store::Store;

#[derive(Clone, Debug)]
pub struct ExerciseState {
    pub elapsed_sec: u64,
    pub timer_paused: bool,
    pub open_hints: BTreeSet<String>,
    pub active_exam_idx: usize,
    pub pending_eval_idx: usize,
    pub switcher_open: bool,
    pub grid_paper: bool,
    /// Barème affiché (préférence mémorisée dans le profil).
    pub show_pts: bool,
    pub zoom: i32,
    pub all_hints: bool,
    /// Indices réellement ouverts depuis l'ouverture de la feuille (même refermés) :
    /// remontés avec l'auto-évaluation pour le suivi admin (autonomie).
    pub hints_seen: BTreeSet<String>,
    /// « Afficher tous les indices » a été activé pendant la séance.
    pub hints_all_used: bool,
    /// Dernière position rendue du sélecteur ‹ n/N › : (empreinte de la série, %).
    /// Sert de point de départ à la jauge pour une transition continue.
    pub nav_last: Cell<Option<(u64, u32)>>,
    /// Dernier exercice affiché dans le navigateur à pastilles : (empreinte de la série, index).
    pub series_last: Cell<Option<(u64, usize)>>,
}

impl ExerciseState {
    /// Nombre d'indices consultés pour l'exercice dont les identifiants
    /// commencent par `prefix` (« ex0-p », « exam-2-p »…).
    pub fn hints_used_for(&self, prefix: &str) -> usize {
        self.hints_seen.iter().filter(|h| h.starts_with(prefix)).count()
    }

    /// Remise à zéro à chaque nouvelle feuille.
    pub fn reset_hint_tracking(&mut self) {
        self.hints_seen.clear();
        self.hints_all_used = false;
    }
}

impl Default for ExerciseState {
    fn default() -> Self {
        Self {
            elapsed_sec: 0,
            timer_paused: false,
            open_hints: BTreeSet::new(),
            active_exam_idx: 0,
            pending_eval_idx: 0,
            switcher_open: false,
            grid_paper: false,
            show_pts: true,
            zoom: 100,
            all_hints: false,
            hints_seen: BTreeSet::new(),
            hints_all_used: false,
            nav_last: Cell::new(None),
            series_last: Cell::new(None),
        }
    }
}

fn eval_label(code: &str) -> (&'static str, &'static str) {
    match code {
        "easy" => ("Facile", "ok"),
        "hard" => ("Difficile", "err"),
        _ => ("Correct", "am"),
    }
}

fn validate_label(evaluated: Option<&str>, is_ar: bool) -> String {
    match evaluated {
        Some(code) => {
            let ico = icon("check", 15, "");
            let lbl = if is_ar {
                match code {
                    "easy" => "سهل",
                    "hard" => "صعب",
                    _ => "متوسط",
                }
            } else {
                match code {
                    "easy" => "Facile",
                    "hard" => "Difficile",
                    _ => "Correct",
                }
            };
            html! {
                (PreEscaped(ico))
                span { (lbl) }
            }
            .into_string()
        }
        None if is_ar => "تأكيد التمرين".into(),
        None => "Valider l’exercice".into(),
    }
}

fn roman_part(n: usize) -> String {
    match n {
        1 => "I".into(),
        2 => "II".into(),
        3 => "III".into(),
        4 => "IV".into(),
        5 => "V".into(),
        _ => n.to_string(),
    }
}

/// Picks the best exercise to open directly when entering a chapter's exercises:
/// first unvalidated exercise -> first marked "hard" -> index 0.
pub fn pick_smart_exercise_path(
    manifest: &Value,
    class_id: &str,
    chapter_id: &str,
    store: &Store,
) -> Option<String> {
    let exercises = manifest["exercises"].as_array()?;
    if exercises.is_empty() {
        return None;
    }
    let mut first_hard: Option<usize> = None;
    for (i, ex) in exercises.iter().enumerate() {
        let ex_id = ex["id"].as_str().unwrap_or("");
        let ev_code = store
            .get_exercise(class_id, chapter_id, ex_id)
            .and_then(|s| s["evaluated"].as_str());
        if ev_code.is_none() {
            return ex["path"]
                .as_str()
                .map(|s| s.to_string())
                .filter(|s| !s.is_empty());
        }
        if ev_code == Some("hard") && first_hard.is_none() {
            first_hard = Some(i);
        }
    }
    let idx = first_hard.unwrap_or(0);
    exercises
        .get(idx)
        .and_then(|ex| ex["path"].as_str())
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
}

fn render_subquestion_row(
    sq: &Value,
    q_id: &str,
    done: bool,
    base_dir: &str,
    root_prefix: &str,
    st: &ExerciseState,
    prefix_num: Option<usize>,
    is_solo: bool,
) -> String {
    let hint_id = format!("{q_id}-hint");

    let content = sq
        .get("content")
        .or_else(|| sq.get("question"))
        .or_else(|| sq.get("statement"))
        .or_else(|| sq.get("prompt"))
        .and_then(Value::as_str)
        .unwrap_or("");

    let pts = sq.get("points").or_else(|| sq.get("bareme")).and_then(|v| {
        v.as_f64()
            .filter(|&f| f > 0.0)
            .map(|f| {
                crate::views::print::fmt_points(f)
            })
            .or_else(|| v.as_str().map(|s| s.to_string()).filter(|s| !s.trim().is_empty()))
    });

    let hint = sq
        .get("hint")
        .or_else(|| sq.get("indication"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty());

    let media = &sq["media"];
    let mut q_body = wrap_with_media(
        media,
        &render_math(content),
        "default",
        "exercise",
        base_dir,
        root_prefix,
    );
    // Sur petit écran, le barème suit le texte (la marge ne garde que l'indice).
    if let Some(p) = pts.as_deref() {
        q_body.push_str(&format!(r##"<span class="exo-q-pts exo-q-pts--inline" aria-hidden="true">{}</span>"##, esc(p)));
    }
    // Barème : petite étiquette placée dans la zone d'actions, juste avant le bouton « ? ».
    let pts_badge = pts
        .map(|p| format!(r##"<span class="exo-q-pts" title="Barème">{}</span>"##, esc(&p)))
        .unwrap_or_default();

    let hint_open = st.all_hints ^ st.open_hints.contains(&hint_id);
    let _ = done;

    let mut acts = String::new();
    acts.push_str(&pts_badge);
    if hint.is_some() {
        let act_hint = data_action(Action::ExoToggleHint);
        let h_lbl = if hint_open {
            "Masquer l’indice"
        } else {
            "Afficher l’indice"
        };
        acts.push_str(&format!(
            r##"<button type="button" class="exo-idx" {act_hint} data-target="{hint_id}" aria-expanded="{hint_open}" aria-controls="{hint_id}" title="{h_lbl}" aria-label="{h_lbl}">?</button>"##
        ));
    }

    let has_acts = !acts.is_empty();
    let acts_html = if has_acts {
        // Pas de « no-print » : le barème reste imprimé, les boutons sont masqués par la feuille d'impression.
        format!(r##"<div class="exo-q-actions">{acts}</div>"##)
    } else {
        String::new()
    };

    let hint_html = match hint {
        Some(h) => format!(
            r##"<div class="exo-hint" id="{hint_id}"{}>{}</div>"##,
            if hint_open { "" } else { " hidden" },
            if hint_open { render_math(h) } else { String::new() }
        ),
        None => String::new(),
    };

    let num_slot = match prefix_num {
        Some(n) => format!(r##"<span class="exo-q-num" aria-hidden="true">{n}.</span>"##),
        None => String::new(),
    };

    let mut q_cls = String::from("exo-q");
    if is_solo {
        q_cls.push_str(" is-direct");
    }
    if !has_acts {
        q_cls.push_str(" no-actions");
    }

    format!(
        r##"<li class="{q_cls}">
          {num_slot}
          <div class="exo-qt">{q_body}</div>
          {acts_html}
          {hint_html}
        </li>"##
    )
}

fn should_reset_qnum_for_part(questions: &[Value], part_list_idx: usize) -> bool {
    for next in questions.iter().skip(part_list_idx + 1) {
        let t = next.get("type").and_then(Value::as_str).unwrap_or("");
        if matches!(t, "header" | "partie" | "text") {
            continue;
        }
        let id = next.get("id").and_then(Value::as_str).unwrap_or("").to_lowercase();
        if matches!(id.as_str(), "r1" | "qa1" | "qb1" | "qc1" | "qd1") {
            return true;
        }
        return false;
    }
    false
}

fn render_exercise_parts(
    questions: &[Value],
    done: bool,
    uid_prefix: &str,
    base_dir: &str,
    root_prefix: &str,
    st: &ExerciseState,
) -> String {
    let mut parts_html = String::new();
    let partie_total = questions
        .iter()
        .filter(|q| matches!(q.get("type").and_then(Value::as_str), Some("header" | "partie")))
        .count();

    let mut q_num = 0usize;
    let mut part_idx = 0usize;

    for (idx, p) in questions.iter().enumerate() {
        let item_type = p.get("type").and_then(Value::as_str).unwrap_or("");

        if matches!(item_type, "header" | "partie") {
            part_idx += 1;
            let raw_title = p
                .get("title")
                .or_else(|| p.get("part"))
                .or_else(|| p.get("label"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let raw_content = p
                .get("content")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());

            if partie_total > 1 || raw_title.is_some() || raw_content.is_some() {
                let pill_label = match raw_title {
                    Some(t) => render_inline_title(t),
                    None => format!("Partie {}", roman_part(part_idx)),
                };
                let lead_html = match raw_content {
                    Some(c) => format!(
                        r##"<div class="exo-part-lead">{}</div>"##,
                        wrap_with_media(&p["media"], &render_math(c), "default", "exercise", base_dir, root_prefix)
                    ),
                    None => String::new(),
                };
                parts_html.push_str(&format!(
                    r##"<li class="exo-part-node" id="{uid_prefix}-part{part_idx}"><div class="exo-part-divider"><span class="exo-part-pill">{pill_label}</span></div>{lead_html}</li>"##
                ));
            }
            if part_idx > 1 && should_reset_qnum_for_part(questions, idx) {
                q_num = 0;
            }
            continue;
        }

        if item_type == "text" {
            let text_raw = p
                .get("content")
                .or_else(|| p.get("text"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let media = &p["media"];
            if !text_raw.trim().is_empty() || !media.is_null() {
                let inner = if !text_raw.trim().is_empty() {
                    render_math(text_raw)
                } else {
                    String::new()
                };
                parts_html.push_str(&format!(
                    r##"<li class="exo-text-node">{}</li>"##,
                    wrap_with_media(media, &inner, "default", "exercise", base_dir, root_prefix)
                ));
            }
            continue;
        }

        q_num = p
            .get("number")
            .and_then(Value::as_u64)
            .map(|n| n as usize)
            .unwrap_or(q_num + 1);

        let sub = p
            .get("subQuestions")
            .or_else(|| p.get("questions"))
            .and_then(Value::as_array);

        if let Some(sub_qs) = sub.filter(|arr| !arr.is_empty()) {
            let heading = p
                .get("title")
                .or_else(|| p.get("part"))
                .or_else(|| p.get("label"))
                .or_else(|| p.get("content"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());

            let parent_hint = p
                .get("hint")
                .or_else(|| p.get("indication"))
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty());
            let parent_media = &p["media"];

            let mut sub_html = String::new();
            for (qi, sq) in sub_qs.iter().enumerate() {
                let q_id = format!("{uid_prefix}-p{idx}-q{qi}");
                sub_html.push_str(&render_subquestion_row(
                    sq,
                    &q_id,
                    done,
                    base_dir,
                    root_prefix,
                    st,
                    None,
                    false,
                ));
            }

            if heading.is_some() || !parent_media.is_null() || parent_hint.is_some() {
                let head_text = heading.map(render_math).unwrap_or_default();
                let head_body = wrap_with_media(
                    parent_media,
                    &head_text,
                    "default",
                    "exercise",
                    base_dir,
                    root_prefix,
                );
                let head_uid = format!("{uid_prefix}-p{idx}-head");
                let h_id = format!("{head_uid}-hint");
                let h_open = st.all_hints ^ st.open_hints.contains(&h_id);
                let mut h_acts = String::new();
                if parent_hint.is_some() {
                    let act_hint = data_action(Action::ExoToggleHint);
                    let h_lbl = if h_open { "Masquer l’indice" } else { "Afficher l’indice" };
                    h_acts.push_str(&format!(
                        r##"<button type="button" class="exo-idx" {act_hint} data-target="{h_id}" aria-expanded="{h_open}" aria-controls="{h_id}" title="{h_lbl}" aria-label="{h_lbl}">?</button>"##
                    ));
                }
                let h_acts_html = if h_acts.is_empty() {
                    String::new()
                } else {
                    format!(r##"<div class="exo-q-actions no-print">{h_acts}</div>"##)
                };
                let h_hint_html = match parent_hint {
                    Some(h) => format!(
                        r##"<div class="exo-hint" id="{h_id}"{}>{}</div>"##,
                        if h_open { "" } else { " hidden" },
                        if h_open { render_math(h) } else { String::new() }
                    ),
                    None => String::new(),
                };
                parts_html.push_str(&format!(
                    r##"<li class="exo-part is-q" data-qnum="{q_num}">
                      <div class="exo-q-head">
                        <span class="exo-q-num" aria-hidden="true">{q_num}.</span>
                        <div class="exo-pre">{head_body}</div>
                        {h_acts_html}
                        {h_hint_html}
                      </div>
                      <ol class="exo-qs">{sub_html}</ol>
                    </li>"##
                ));
            } else {
                parts_html.push_str(&format!(
                    r##"<li class="exo-part is-q is-headless" data-qnum="{q_num}">
                      <span class="exo-q-num exo-q-num--float" aria-hidden="true">{q_num}.</span>
                      <ol class="exo-qs">{sub_html}</ol>
                    </li>"##
                ));
            }
        } else {
            let q_id = format!("{uid_prefix}-p{idx}-q0");
            let row_html = render_subquestion_row(
                p,
                &q_id,
                done,
                base_dir,
                root_prefix,
                st,
                Some(q_num),
                true,
            );
            parts_html.push_str(&format!(
                r##"<li class="exo-part is-q is-direct" data-qnum="{q_num}">
                  <ol class="exo-qs solo">{row_html}</ol>
                </li>"##
            ));
        }
    }

    parts_html
}

/// Contexte du mode thème : les exercices d'un thème, enchaînés à travers les sujets.
#[derive(Debug, Clone, Default)]
pub struct ExamThemeNav {
    pub theme_id: String,
    pub theme_name: String,
    pub items: Vec<crate::views::dashboard::ThemeExercise>,
}

/// Indices révélateurs d'un thème dans un texte d'énoncé (LaTeX brut).
fn theme_signal(theme_id: &str, text: &str) -> usize {
    let pats: &[&str] = match theme_id {
        "suites-numeriques" => &["_n)", "_{n+1}", "_{n + 1}", "_n =", "suite", "(u_n", "(v_n", "(s_n", "(i_n", "n \\\\to +\\\\infty"],
        "calcul-integral" => &["\\int", "intégrale", "primitive", "aire"],
        "nombres-complexes" => &["\\mathbb{C}", "complexe", "affixe"],
        "arithmetique" => &["\\equiv", "premier", "divis", "congru"],
        "probabilites" => &["probabilit", "urne", "tirage", "aléatoire"],
        "analyse" => &["f(x)", "fonction", "\\lim", "dérivable"],
        _ => &[],
    };
    let low = text.to_lowercase();
    pats.iter().map(|p| low.matches(&p.to_lowercase()).count()).sum()
}

/// Partie (1, 2, …) d'un problème qui porte le thème, quand le thème n'y est qu'une partie.
pub fn theme_focus_part(ex: &Value, theme_id: &str) -> Option<usize> {
    if ex.get("theme").and_then(Value::as_str) == Some(theme_id) {
        return None;
    }
    let qs = ex.get("questions").and_then(Value::as_array)?;
    let mut scores: Vec<usize> = Vec::new();
    for q in qs {
        if matches!(q.get("type").and_then(Value::as_str), Some("header" | "partie")) {
            scores.push(0);
        }
        if let Some(last) = scores.last_mut() {
            *last += theme_signal(theme_id, &q.to_string());
        }
    }
    if scores.len() < 2 {
        return None;
    }
    // La partie la plus chargée en indices ; à égalité, la première.
    let best = scores.iter().copied().max().filter(|&m| m > 0)?;
    scores.iter().position(|&v| v == best).map(|i| i + 1)
}

fn path_eq(a: &str, b: &str) -> bool {
    let norm = |p: &str| {
        let p = p.trim().trim_start_matches('/');
        p.strip_prefix("public/").unwrap_or(p).to_string()
    };
    norm(a) == norm(b)
}

fn capitalize_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub(crate) fn humanize_theme(id: &str) -> String {
    let known = match id {
        "analyse" => "Analyse",
        "suites-numeriques" => "Suites numériques",
        "calcul-integral" => "Calcul intégral",
        "algebre" => "Algèbre",
        "arithmetique" => "Arithmétique",
        "nombres-complexes" => "Nombres complexes",
        "probabilites" => "Probabilités",
        "geometrie-espace" => "Géométrie dans l’espace",
        "equations-differentielles" => "Équations différentielles",
        _ => "",
    };
    if !known.is_empty() {
        return known.to_string();
    }
    let t = id.replace('-', " ");
    let mut c = t.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn render_exo_progress_bar(pct: u64, label: &str) -> String {
    let stage = if pct >= 100 {
        "maitrise"
    } else if pct >= 50 {
        "consolide"
    } else if pct > 0 {
        "pratique"
    } else {
        "decouverte"
    };
    let style_val = format!("--rev-pct:{pct}");
    html! {
        div class="rp no-print"
            data-brain="1"
            data-stage=(stage)
            style=(style_val)
            role="progressbar"
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow=(pct)
            aria-label=(label) {
            i id="exo-prog" {}
        }
    }
    .into_string()
}

/// Position (en %) dans la série pour la jauge du sélecteur ‹ n/N ›.
fn nav_pct(cur: usize, total: usize) -> u32 {
    let total = total.max(1);
    ((cur.clamp(1, total) * 100 + total / 2) / total) as u32
}

/// Empreinte FNV-1a d'une série (chapitre, épreuve ou thème).
fn nav_key(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

/// Attributs du sélecteur : position cible (`--nav-p`), position d'origine
/// (`--nav-from`, la dernière rendue dans la même série) et sens (`data-dir`),
/// pour une jauge et un numéro qui glissent depuis l'exercice précédent au lieu
/// de réapparaître. Hors série ou à la première ouverture : aucun mouvement.
fn nav_progress_attr(st: &ExerciseState, series: &str, cur: usize, total: usize) -> String {
    let key = nav_key(series);
    let to = nav_pct(cur, total);
    let from = match st.nav_last.get() {
        Some((k, p)) if k == key => p,
        _ => to,
    };
    st.nav_last.set(Some((key, to)));
    let dir = match from.cmp(&to) {
        std::cmp::Ordering::Less => "next",
        std::cmp::Ordering::Greater => "prev",
        std::cmp::Ordering::Equal => "none",
    };
    format!(r#"style="--nav-p:{to}%;--nav-from:{from}%" data-dir="{dir}""#)
}

/// Navigateur de série minimaliste placé sous la feuille d'exercice : une pastille par
/// exercice (lien direct) suivie du compteur n/N. Ni cadre, ni flèche, ni libellé, ni liste. « Intelligent » : une fois l'exercice validé (ou en fin de série), la
/// pastille du prochain exercice non validé est signalée par un anneau (`is-next`).
/// Exercice précédemment affiché dans la même série (pour le relais animé des pastilles),
/// puis mémorise l'exercice courant. `None` à la première ouverture ou dans une autre série.
fn series_nav_prev(st: &ExerciseState, series: &str, cur_idx: usize) -> Option<usize> {
    let key = nav_key(series);
    let prev = match st.series_last.get() {
        Some((k, i)) if k == key && i != cur_idx => Some(i),
        _ => None,
    };
    st.series_last.set(Some((key, cur_idx)));
    prev
}

#[allow(clippy::too_many_arguments)]
fn render_series_bottom_nav(
    class_id: &str,
    chapter_id: &str,
    all_ex: &[Value],
    cur_idx: usize,
    done_flags: &[bool],
    nums: &[u64],
    is_ar: bool,
    prev_idx: Option<usize>,
) -> String {
    let n = all_ex.len();
    if n == 0 {
        return String::new();
    }
    let is_done = |k: usize| done_flags.get(k).copied().unwrap_or(false);
    let ex_word = if is_ar { "تمرين" } else { "Exercice" };

    // Prochain exercice non validé, en partant du suivant et en revenant au début si besoin.
    let next_todo = (1..n).map(|d| (cur_idx + d) % n).find(|&k| !is_done(k));
    let hint = if is_done(cur_idx) || cur_idx + 1 >= n { next_todo } else { None };

    let mut dots = String::new();
    if n > 1 && n <= 24 {
        for (k, item) in all_ex.iter().enumerate() {
            let is_cur = k == cur_idx;
            let mut cls = String::from("exo-bnav__dot");
            if is_cur {
                cls.push_str(" is-cur");
            }
            if is_done(k) {
                cls.push_str(" is-done");
            }
            if hint == Some(k) {
                cls.push_str(" is-next");
            }
            if prev_idx == Some(k) {
                cls.push_str(" is-prev");
            }
            let state = match (is_done(k), is_cur, hint == Some(k)) {
                (true, _, _) => if is_ar { " · منجز" } else { " · validé" },
                (false, true, _) => if is_ar { " · الحالي" } else { " · en cours" },
                (false, false, true) => if is_ar { " · التالي للإنجاز" } else { " · à faire ensuite" },
                _ => "",
            };
            dots.push_str(&format!(
                r##"<a class="{cls}" href="#/eleve/{cid}/exercices/{chid}?ex={p}" aria-label="{ex_word} {num:02}{state}"{cur}></a>"##,
                cid = esc_attr(class_id),
                chid = esc_attr(chapter_id),
                p = url_encode(item["path"].as_str().unwrap_or("")),
                num = nums.get(k).copied().unwrap_or((k + 1) as u64),
                cur = if is_cur { r#" aria-current="page""# } else { "" },
            ));
        }
        dots = format!(r##"<span class="exo-bnav__dots">{dots}</span>"##);
    }

    // Flèches précédent / suivant : cibles tactiles (mobile, tablette) ; masquées au
    // pointeur fin, où les pastilles suffisent. Aussi cible du balayage horizontal.
    let step = |k: Option<usize>, dir: &str, lbl: &str| -> String {
        match k.and_then(|k| all_ex.get(k).map(|it| (k, it))) {
            Some((k, item)) => format!(
                r##"<a class="exo-bnav__step exo-bnav__step--{dir}" href="#/eleve/{cid}/exercices/{chid}?ex={p}" aria-label="{lbl} · {ex_word} {num:02}" data-swipe="{dir}"></a>"##,
                cid = esc_attr(class_id),
                chid = esc_attr(chapter_id),
                p = url_encode(item["path"].as_str().unwrap_or("")),
                num = nums.get(k).copied().unwrap_or((k + 1) as u64),
            ),
            None => format!(r##"<span class="exo-bnav__step exo-bnav__step--{dir}" aria-hidden="true"></span>"##),
        }
    };
    let (lbl_prev, lbl_next) = if is_ar { ("السابق", "التالي") } else { ("Précédent", "Suivant") };
    let prev_html = if n > 1 { step(cur_idx.checked_sub(1), "prev", lbl_prev) } else { String::new() };
    let next_html = if n > 1 { step(Some(cur_idx + 1).filter(|&k| k < n), "next", lbl_next) } else { String::new() };

    let pos_cls = if is_done(cur_idx) { "exo-bnav__pos is-done" } else { "exo-bnav__pos" };
    let nav_lbl = if is_ar { "التنقل في السلسلة" } else { "Navigation dans la série" };
    // Sens du relais : la pastille courante grandit pendant que la précédente se résorbe.
    let dir = match prev_idx {
        Some(p) if p < cur_idx => "next",
        Some(_) => "prev",
        None => "none",
    };
    format!(
        r##"<nav class="exo-bnav exo-bnav--top no-print" aria-label="{nav_lbl}" data-dir="{dir}">{prev_html}{dots}<span class="{pos_cls}"><span class="exo-bnav__idx">{cur}</span><span class="exo-bnav__tot">/{n}</span></span>{next_html}</nav>"##,
        cur = cur_idx + 1,
    )
}

fn render_exo_options_menu(
    st: &ExerciseState,
    store: &Store,
    _is_dark: bool,
    show_content_actions: bool,
) -> String {
    let is_ar = store.is_ar();
    let disp_lbl = if is_ar { "العرض" } else { "Affichage" };
    let paper_lbl = if is_ar { "ورق مربعات" } else { "Papier quadrillé" };
    let paper_hint = if is_ar { "شبكة دفتر التمارين" } else { "Quadrillage cahier" };
    let zoom_lbl = if is_ar { "حجم النص" } else { "Taille du texte" };
    let pts_lbl = if is_ar { "سلم التنقيط" } else { "Barème" };
    let pts_hint = if is_ar { "إظهار النقاط بجانب كل سؤال" } else { "Points à côté de chaque question" };

    let hints_lbl = if st.all_hints {
        if is_ar { "إخفاء جميع التلميحات" } else { "Masquer les indices" }
    } else if is_ar {
        "إظهار جميع التلميحات"
    } else {
        "Afficher les indices"
    };
    let print_lbl = if is_ar { "طباعة / PDF" } else { "Imprimer / PDF" };

    let ico_grid = icon("grid", 15, "");
    let ico_sp = icon("sparkles", 15, "");
    let ico_pr = icon("print", 15, "");

    html! {
        div id="exo-menu" popover {
            p class="ctx ar-auto" { (disp_lbl) }
            div class="les-menu__row" {
                span class="les-menu__row-meta" {
                    (PreEscaped(ico_grid))
                    span class="les-menu__row-txt" {
                        span class="les-menu__lbl ar-auto" { (paper_lbl) }
                        span class="les-menu__hint ar-auto" { (paper_hint) }
                    }
                }
                button type="button" class="les-switch" role="switch" data-action=(Action::ExoPaper.as_str()) aria-checked=(st.grid_paper) aria-label=(paper_lbl) {}
            }
            div class="les-menu__row" {
                span class="les-menu__row-meta" {
                    (PreEscaped(icon("target", 15, "")))
                    span class="les-menu__row-txt" {
                        span class="les-menu__lbl ar-auto" { (pts_lbl) }
                        span class="les-menu__hint ar-auto" { (pts_hint) }
                    }
                }
                button type="button" class="les-switch" role="switch" data-action=(Action::ExoPoints.as_str()) aria-checked=(st.show_pts) aria-label=(pts_lbl) {}
            }
            div class="les-menu__zoom" {
                span class="les-menu__lbl ar-auto" { (zoom_lbl) }
                div class="les-menu__stepper" {
                    button type="button" id="exo-zoom-out" data-action=(Action::ExoZoom.as_str()) data-delta="-10" aria-label="A-" { "A-" }
                    span id="exo-zoom-val" { (st.zoom) "%" }
                    button type="button" id="exo-zoom-in" data-action=(Action::ExoZoom.as_str()) data-delta="10" aria-label="A+" { "A+" }
                }
            }
            @if show_content_actions {
                hr class="les-menu__sep";
                button type="button" class="les-menu__item ar-auto" data-action=(Action::ExoToggleAllHints.as_str()) {
                    (PreEscaped(ico_sp))
                    span { (hints_lbl) }
                }
                button type="button" class="les-menu__item ar-auto" data-action=(Action::ExoPrint.as_str()) {
                    (PreEscaped(ico_pr))
                    span { (print_lbl) }
                }
            }
        }
    }
    .into_string()
}

/// Fallback view when a chapter manifest truly has 0 exercises or is unavailable.
pub fn render_exercise_list(
    class_id: &str,
    _chapter_id: &str,
    chapter_title: &str,
    manifest: &Value,
    store: &Store,
    is_dark: bool,
) -> String {
    let exercises = manifest["exercises"].as_array().cloned().unwrap_or_default();
    if !exercises.is_empty() {
        return html! {
            main class="page-main page-main--exo" id="exo" {
                div class="exo-sheets" {
                    section class="exo-sheet" {
                        p class="exo-stmt" { "Ouverture de l’exercice…" }
                    }
                }
            }
        }
        .into_string();
    }

    let clean_ch = math_engine::analyze::plain_title(chapter_title);
    let back_href = format!("#/eleve/{class_id}");
    let is_ar = store.is_ar();
    let back_aria = if is_ar { "العودة إلى البرنامج" } else { "Retour au programme" };
    let opts_tip = if is_ar { "خيارات العرض" } else { "Options d’affichage" };
    let empty_msg = if is_ar {
        "لا يوجد أي تمرين منشور لهذا الدرس."
    } else {
        "Aucun exercice publié pour ce chapitre."
    };
    let ico_back = icon("chevron-left", 18, "");
    let ico_more = icon("more-vertical", 17, "");
    let ico_calc = icon("calculator", 26, "");
    let title_html = render_inline_title(chapter_title);
    let menu_html = render_exo_options_menu(&ExerciseState::default(), store, is_dark, false);

    html! {
        main class="page-main page-main--exo" id="exo" data-paper="seyes" {
            header class="top no-print" {
                a class="ib" href=(back_href) aria-label=(back_aria) title=(back_aria) { (PreEscaped(ico_back)) }
                span class="top-meta" { (PreEscaped(&title_html)) }
                span class="cnt" {
                    button type="button" class="ib" id="exo-menu-btn" popovertarget="exo-menu" aria-label=(opts_tip) title=(opts_tip) {
                        (PreEscaped(ico_more))
                    }
                }
            }
            (PreEscaped(menu_html))
            div class="exo-sheets" {
                section class="exo-sheet" {
                    h1 class="exo-title--list" data-plain-title=(clean_ch) { (PreEscaped(&title_html)) }
                    div class="empty" {
                        (PreEscaped(ico_calc))
                        div class="ar-auto" { (empty_msg) }
                        a class="btn sm ar-auto" href=(back_href) { (back_aria) }
                    }
                }
            }
        }
    }
    .into_string()
}

#[allow(clippy::too_many_arguments)]
pub fn render_exercise_detail(
    class_id: &str,
    chapter_id: &str,
    ex_path: &str,
    exercise: &Value,
    manifest: &Value,
    st: &ExerciseState,
    store: &Store,
    is_dark: bool,
    root_prefix: &str,
) -> String {
    let all_ex = manifest["exercises"].as_array().cloned().unwrap_or_default();
    let total = all_ex.len().max(1);
    let cur_idx = all_ex.iter().position(|it| it["path"].as_str() == Some(ex_path)).unwrap_or(0);
    let cur_num = cur_idx + 1;

    let ex_id = exercise["id"].as_str().unwrap_or(ex_path);
    let ex_num = exercise["number"].as_u64().unwrap_or(cur_num as u64);
    let saved = store.get_exercise(class_id, chapter_id, ex_id);
    let ev_code = saved.and_then(|s| s["evaluated"].as_str());
    let done = ev_code.is_some();
    let saved_dur = saved.and_then(|s| s["durationSec"].as_u64()).unwrap_or(0);

    let mut done_count = 0usize;
    // État de chaque exercice de la série, pour le navigateur bas (pastilles, « à faire ensuite »).
    let mut done_flags: Vec<bool> = Vec::with_capacity(all_ex.len());
    let mut item_nums: Vec<u64> = Vec::with_capacity(all_ex.len());
    for (k, item) in all_ex.iter().enumerate() {
        let iid = item["id"].as_str().unwrap_or("");
        let item_saved = store.get_exercise(class_id, chapter_id, iid);
        let item_ev = item_saved.and_then(|s| s["evaluated"].as_str());
        let item_done = item_ev.is_some();
        if item_done {
            done_count += 1;
        }
        let is_cur = k == cur_idx;
        let rich_item = if is_cur { exercise } else { item };
        let item_num = rich_item["number"].as_u64().or_else(|| item["number"].as_u64()).unwrap_or((k + 1) as u64);
        done_flags.push(if is_cur { done } else { item_done });
        item_nums.push(item_num);
    }

    let ratio = if total > 0 {
        done_count as f64 / total as f64
    } else {
        0.0
    };
    let pct = (ratio * 100.0).round() as u64;
    let series_title = manifest["title"]
        .as_str()
        .map(render_inline_title)
        .unwrap_or_else(|| render_inline_title(chapter_id));

    let is_ar = store.is_ar();
    let prev_idx = series_nav_prev(st, &format!("{class_id}/{chapter_id}"), cur_idx);
    let bnav_html = render_series_bottom_nav(class_id, chapter_id, &all_ex, cur_idx, &done_flags, &item_nums, is_ar, prev_idx);

    let outline = json_engine::exercise::op_exercise_outline(exercise, &json!({ "path": ex_path }));
    let diff_html = render_difficulty_stars(
        exercise["difficulty"].as_str(),
        outline["difficultyStars"].as_u64(),
        outline["difficultyLabel"].as_str(),
    );
    let base_dir = dir_of_path(ex_path);

    let ctx_raw = exercise["context"].as_str().unwrap_or("");
    let ctx_media = &exercise["media"];
    let ctx_html = if !ctx_raw.trim().is_empty() || !ctx_media.is_null() {
        let inner = if !ctx_raw.trim().is_empty() {
            render_math(ctx_raw)
        } else {
            String::new()
        };
        format!(
            r##"<div class="exo-stmt" id="ex-context">{}</div>"##,
            wrap_with_media(ctx_media, &inner, "default", "exercise", &base_dir, root_prefix)
        )
    } else {
        String::new()
    };

    let qs = exercise["questions"].as_array().cloned().unwrap_or_default();
    let parts_html = render_exercise_parts(&qs, done, "ex0", &base_dir, root_prefix, st);

    let foot_status = if let Some(code) = ev_code {
        let lbl = if is_ar {
            match code {
                "easy" => "سهل",
                "hard" => "صعب",
                _ => "متوسط",
            }
        } else {
            eval_label(code).0
        };
        if saved_dur > 0 {
            if is_ar {
                format!("تم التحقق ({lbl}) في {}.", fmt_time(saved_dur))
            } else {
                format!("Validé ({lbl}) en {}.", fmt_time(saved_dur))
            }
        } else if is_ar {
            format!("تم التحقق ({lbl}).")
        } else {
            format!("Validé ({lbl}).")
        }
    } else if is_ar {
        "قم بالتحقق لحفظ تقدمك.".into()
    } else {
        "Validez pour enregistrer votre progression.".into()
    };

    let pts_html = match exercise["points"].as_f64() {
        Some(p) if p > 0.0 => format!(r##"<span class="exo-pts-tag">{} pts</span>"##, p.to_string().replace('.', ",")),
        _ => String::new(),
    };

    let back_aria = if is_ar { "العودة إلى البرنامج" } else { "Retour au programme" };
    let opts_tip = if is_ar { "خيارات العرض" } else { "Options d’affichage" };
    let badge_exo = if is_ar { "تمرين" } else { "Exercice" };
    // `.ar-auto` annule capitales et espacement : à réserver à l'arabe.
    let badge_cls = if is_ar { "exo-badge-label ar-auto" } else { "exo-badge-label" };
    let prog_lbl = if is_ar {
        format!("تقدم السلسلة : {done_count}/{total}")
    } else {
        format!("Progression de la série : {done_count}/{total} ({pct}%)")
    };
    let rp_html = render_exo_progress_bar(pct, &prog_lbl);
    let menu_html = render_exo_options_menu(st, store, is_dark, true);
    let paper_attr = if st.grid_paper { "seyes" } else { "plain" };

    format!(
        r##"{rp_html}
        <main class="page-main page-main--exo" id="exo" data-paper="{paper_attr}" data-pts="{pts_attr}" style="--exo-zoom:{zoom_f}">
          <header class="top no-print">
            <div class="exo-top-l">
              <a class="ib" href="#/eleve/{cid}" aria-label="{back_aria}" title="{back_aria}">{ico_back}</a>
              <span class="top-meta">{series_title}</span>
            </div>
            {bnav_html}
            <span class="cnt">
              <button type="button" class="ib" id="exo-menu-btn" popovertarget="exo-menu" aria-label="{opts_tip}" title="{opts_tip}">{ico_more}</button>
            </span>
          </header>
          {menu_html}

          <div class="exo-sheets">
            <section class="exo-sheet{sheet_done}" id="exo-sheet-0" data-i="0">
              <header class="exo-sheet-head">
                <div class="exo-sheet-head__l">
                  <h1 class="exo-title-badge" tabindex="-1">
                    <span class="{badge_cls}">{badge_exo}</span>
                    <span class="exo-badge-num">{ex_num:02}</span>
                  </h1>
                  <div class="exo-sheet-meta">
                    {pts_html}
                  </div>
                </div>
                <div class="exo-sheet-head__r">{diff_html}</div>
              </header>
              {ctx_html}
              <ol class="exo-parts" id="ex-questions">{parts_html}</ol>
            </section>
            <footer class="exo-foot no-print">
              <span class="exo-foot-status ar-auto">{foot_status}</span>
              <div class="exo-foot-acts">
                <button type="button" class="exo-val" id="ex-validate" {act_eval} data-eval-idx="0" aria-pressed="{done}">{val_lbl}</button>
              </div>
            </footer>
          </div>
        </main>"##,
        zoom_f = format!("{:.2}", st.zoom as f64 / 100.0),
        pts_attr = if st.show_pts { "on" } else { "off" },
        act_eval = data_action(Action::ExoOpenEval),
        cid = esc_attr(class_id),
        ico_back = icon("chevron-left", 18, ""),
        ico_more = icon("more-vertical", 17, ""),
        sheet_done = if done { " done" } else { "" },
        val_lbl = validate_label(ev_code, is_ar),
    )
}

/// Titre du sujet en tête de document : « Examen National 2025 » puis, en
/// sous-titre, la session (« Normale », « Rattrapage »…) et sa nature.
fn exam_doc_title(exam: &Value, clean_title: &str, is_ar: bool) -> (String, Option<(String, &'static str)>) {
    let year = exam["year"].as_u64();
    let session = exam["session"].as_str().map(str::trim).filter(|s| !s.is_empty());
    let national = exam["type"].as_str().map_or(true, |t| t == "national");
    match (year, session) {
        (Some(y), Some(sess)) if national && !is_ar => {
            let sess = sess.strip_prefix("session ").or_else(|| sess.strip_prefix("Session ")).unwrap_or(sess);
            let kind = if sess.to_lowercase().starts_with("rattrapage") { "rattrapage" } else { "normale" };
            let sess = sess.split_whitespace().map(capitalize_first).collect::<Vec<_>>().join(" ");
            (format!("Examen National {y}"), Some((sess, kind)))
        }
        _ => (clean_title.to_string(), None),
    }
}

pub fn render_exam_detail(
    class_id: &str,
    path: &str,
    exam: &Value,
    st: &ExerciseState,
    store: &Store,
    is_dark: bool,
    root_prefix: &str,
    theme: Option<&ExamThemeNav>,
) -> String {
    let is_ar = store.is_ar();
    let exercises = exam["exercises"].as_array().cloned().unwrap_or_default();
    if exercises.is_empty() {
        return format!(
            r##"<main class="page-main"><div class="empty">{}<div>Sujet indisponible.</div><a class="btn sm" href="#/eleve/{}">Retour</a></div></main>"##,
            icon("file", 24, ""),
            esc_attr(class_id)
        );
    }

    let is_olympiad = path.contains("olympiad") || exam["id"].as_str().unwrap_or("").contains("olympiad");
    let exam_id = exam["id"].as_str().unwrap_or("exam");
    let exam_chapter = format!("exam-{exam_id}");
    let clean_title = math_engine::analyze::plain_title(
        exam["title"].as_str().unwrap_or(if is_olympiad { "Olympiades" } else { "Examen national" }),
    );
    let dur_h = exam["duration"]
        .as_u64()
        .filter(|&d| d > 0)
        .map(|d| format!(r##"<span class="exo-chrono__dur">{} h</span> "##, (d + 30) / 60))
        .unwrap_or_default();
    let base_dir = dir_of_path(path);

    let total = exercises.len();
    let mut cur_idx = st.active_exam_idx.min(total - 1);
    // Mode thème : seul l'exercice du thème est affiché (jamais un exercice hors thème).
    let theme = theme.filter(|t| {
        !t.theme_id.is_empty()
            && exercises
                .iter()
                .any(|e| crate::views::dashboard::exercise_matches_theme(e, &t.theme_id))
    });
    if let Some(t) = theme {
        if !crate::views::dashboard::exercise_matches_theme(&exercises[cur_idx], &t.theme_id) {
            cur_idx = exercises
                .iter()
                .position(|e| crate::views::dashboard::exercise_matches_theme(e, &t.theme_id))
                .unwrap_or(cur_idx);
        }
    }
    let cur_id = exercises[cur_idx]["id"].as_str().unwrap_or("");
    // Rang de l'exercice courant dans la liste du thème (tous sujets confondus).
    let theme_pos = theme.and_then(|t| t.items.iter().position(|it| path_eq(&it.path, path) && it.ex_id == cur_id));
    let mut done_count = 0usize;
    let mut pop_items = String::new();

    for (k, item) in exercises.iter().enumerate() {
        let iid = item["id"].as_str().unwrap_or("");
        let item_ev = store.get_exercise(class_id, &exam_chapter, iid).and_then(|s| s["evaluated"].as_str());
        let item_done = item_ev.is_some();
        if item_done {
            done_count += 1;
        }
        let is_cur = k == cur_idx;
        let num = item["number"].as_u64().unwrap_or((k + 1) as u64);
        let pts_tag = "";
        let (sub_lbl, sub_muted) = match item["theme"].as_str().filter(|s| !s.is_empty()) {
            Some(tid) => (esc(&humanize_theme(tid)), false),
            None => (format!("Exercice {num:02}"), true),
        };
        let sub_cls = if sub_muted { "exo-pop-sub is-muted" } else { "exo-pop-sub" };
        let st_html = if let Some(code) = item_ev {
            let (lbl, cls) = eval_label(code);
            format!(r##"<span class="exo-pop-st is-{cls}" title="Validé · {lbl}" aria-label="Validé ({lbl})">✓</span>"##)
        } else if is_cur {
            r##"<span class="exo-pop-st is-cur" title="En cours" aria-label="En cours"><i></i></span>"##.into()
        } else {
            r##"<span class="exo-pop-st is-idle" aria-hidden="true"></span>"##.into()
        };

        pop_items.push_str(&format!(
            r##"<button type="button" class="exo-pop-item{cur_cls}{done_cls}" role="listitem" {act_tab} data-ex-i="{k}"{aria}>
              <span class="exo-pop-num">{num:02}</span>
              <span class="exo-pop-main"><span class="{sub_cls}">{sub_lbl}</span>{pts_tag}</span>
              {st_html}
            </button>"##,
            act_tab = data_action(Action::ExamTab),
            cur_cls = if is_cur { " is-active" } else { "" },
            done_cls = if item_done { " is-done" } else { "" },
            aria = if is_cur { r##" aria-current="true""## } else { "" },
        ));
    }

    let ratio = if total > 0 { done_count as f64 / total as f64 } else { 0.0 };
    let pct = (ratio * 100.0).round() as u64;

    let mut sheets_html = String::new();
    let mut eval_chips = String::new();
    for (i, ex) in exercises.iter().enumerate() {
        if theme.is_some() && i != cur_idx {
            continue;
        }
        let eid = ex["id"].as_str().unwrap_or("");
        let saved = store.get_exercise(class_id, &exam_chapter, eid);
        let ev_code = saved.and_then(|s| s["evaluated"].as_str());
        let done = ev_code.is_some();
        let ex_num = ex["number"].as_u64().unwrap_or((i + 1) as u64);
        let diff_html = render_difficulty_stars(ex["difficulty"].as_str(), None, None);
        let pts_html = ex["points"].as_f64().filter(|&p| p > 0.0).map(|p| format!(r##"<span class="exo-pts-tag">{} pts</span>"##, p.to_string().replace('.', ","))).unwrap_or_default();

        let ctx_raw = ex["context"].as_str().unwrap_or("");
        let ctx_media = &ex["media"];
        let ctx_html = if !ctx_raw.trim().is_empty() || !ctx_media.is_null() {
            let inner = if !ctx_raw.trim().is_empty() { render_math(ctx_raw) } else { String::new() };
            format!(
                r##"<div class="exo-stmt">{}</div>"##,
                wrap_with_media(ctx_media, &inner, "default", "exercise", &base_dir, root_prefix)
            )
        } else {
            String::new()
        };

        let qs = ex["questions"].as_array().cloned().unwrap_or_default();
        let mut parts_html = render_exercise_parts(&qs, done, &format!("exam-{i}"), &base_dir, root_prefix, st);
        // Problème dont le thème n'est qu'une partie : la partie concernée est signalée.
        if let Some(t) = theme {
            if let Some(n) = theme_focus_part(ex, &t.theme_id) {
                let anchor = format!(r##"<li class="exo-part-node" id="exam-{i}-part{n}"><div class="exo-part-divider"><span class="exo-part-pill">"##);
                if let Some(at) = parts_html.find(&anchor) {
                    let tagged = format!(r##"<li class="exo-part-node is-theme-focus" id="exam-{i}-part{n}"><div class="exo-part-divider"><span class="exo-part-pill">"##);
                    parts_html.replace_range(at..at + anchor.len(), &tagged);
                    if let Some(end) = parts_html[at..].find("</span>").map(|e| at + e + "</span>".len()) {
                        parts_html.insert_str(end, &format!(r##"<span class="exo-part-theme">{}</span>"##, esc(&t.theme_name)));
                    }
                }
            }
        }

        let foot_status = if let Some(code) = ev_code {
            format!("Validé ({}).", eval_label(code).0)
        } else {
            "Validez pour enregistrer votre progression.".into()
        };

        let sheet_html = format!(
            r##"<section class="exo-sheet{done_cls}" id="exo-sheet-{i}" data-i="{i}">
              <header class="exo-sheet-head">
                <div class="exo-sheet-head__l">
                  <h2 class="exo-title-badge"{ti}>
                    <span class="exo-badge-label">Exercice</span>
                    <span class="exo-badge-num">{ex_num:02}</span>
                  </h2>
                  <div class="exo-sheet-meta">
                    {pts_html}
                  </div>
                </div>
                <div class="exo-sheet-head__r">{diff_html}</div>
              </header>
              {ctx_html}
              <ol class="exo-parts">{parts_html}</ol>
            </section>"##,
            done_cls = if done { " done" } else { "" },
            ti = if theme.is_some() { r##" tabindex="-1""## } else { "" },
        );

        // Épreuve complète : un seul document continu ; l'auto-évaluation est
        // regroupée en fin de sujet (voir plus bas), sans pied entre les exercices.
        if theme.is_none() {
            sheets_html.push_str(&sheet_html);
            let (st_lbl, st_cls) = match ev_code {
                Some(code) => {
                    let (l, c) = eval_label(code);
                    (format!("✓ {l}"), format!(" is-done is-{c}"))
                }
                None => (if is_ar { "للتقييم".to_string() } else { "À évaluer".to_string() }, String::new()),
            };
            eval_chips.push_str(&format!(
                r##"<button type="button" class="exam-eval-chip{st_cls}" {act} data-eval-idx="{i}" aria-pressed="{done}">
                  <span class="exam-eval-chip__n">{lbl} {ex_num}</span><span class="exam-eval-chip__s">{st_lbl}</span>
                </button>"##,
                act = data_action(Action::ExoOpenEval),
                lbl = if is_ar { "تمرين" } else { "Exercice" },
            ));
            continue;
        }

        sheets_html.push_str(&sheet_html);
        sheets_html.push_str(&format!(
            r##"
            <footer class="exo-foot no-print">
              <span class="exo-foot-status">{foot_status}</span>
              <div class="exo-foot-acts">
                <button type="button" class="exo-val" {act_eval} data-eval-idx="{i}" aria-pressed="{done}">{val_lbl}</button>
              </div>
            </footer>"##,
            act_eval = data_action(Action::ExoOpenEval),
            val_lbl = validate_label(ev_code, is_ar),
        ));
    }
    if theme.is_none() {
        let (doc_title, doc_sess) = exam_doc_title(exam, &clean_title, is_ar);
        let sess_html = doc_sess
            .map(|(word, kind)| {
                format!(r##"<p class="exam-doc-sess" data-sess="{kind}">Session <span class="exam-doc-sess__w">{}</span></p>"##, esc(&word))
            })
            .unwrap_or_default();
        let (foot_t, foot_s) = if is_ar {
            ("التقييم الذاتي", format!("{done_count}/{total} تمارين مقيّمة"))
        } else {
            ("Auto-évaluation", {
                let pl = if total > 1 { "s" } else { "" };
                format!("{done_count}/{total} exercice{pl} évalué{pl}")
            })
        };
        sheets_html = format!(
            r##"<article class="exam-paper" aria-labelledby="exam-doc-title">
              <header class="exam-doc-head">
                <h2 class="exam-doc-title" id="exam-doc-title" tabindex="-1">{title}</h2>
                {sess_html}
              </header>
              {sheets_html}
            </article>
            <footer class="exam-eval no-print" aria-label="{foot_t}">
              <div class="exam-eval__hd"><strong>{foot_t}</strong><span>{foot_s}</span></div>
              <div class="exam-eval__chips">{eval_chips}</div>
            </footer>"##,
            title = esc(&doc_title),
        );
    }

    let back_tab = if is_olympiad { "olympiades" } else { "examens" };
    let backdrop = if st.switcher_open {
        format!(r##"<div class="exo-pop-backdrop no-print" {} aria-hidden="true"></div>"##, data_action(Action::ExoSwitcherClose))
    } else {
        String::new()
    };

    let act_sw_tog = data_action(Action::ExoSwitcherToggle);
    let act_sw_close = data_action(Action::ExoSwitcherClose);
    let back_aria = if is_ar { "العودة إلى الامتحانات" } else { "Retour aux examens" };
    let list_tip = if is_ar { "تمارين الموضوع" } else { "Exercices du sujet" };
    let opts_tip = if is_ar { "خيارات العرض" } else { "Options d’affichage" };
    let close_tip = if is_ar { "إغلاق" } else { "Fermer" };
    let prog_lbl = if is_ar {
        format!("تقدم الامتحان : {done_count}/{total}")
    } else {
        format!("Progression de l’épreuve : {done_count}/{total} ({pct}%)")
    };
    let menu_html = render_exo_options_menu(st, store, is_dark, true);
    let paper_attr = if st.grid_paper { "seyes" } else { "plain" };

    let ico_prev = icon("chevron-left", 15, "");
    let ico_next = icon("chevron-right", 15, "");
    let sw_open = st.switcher_open;
    let (top_title, chrono_html, nav_html, pop_title, pop_stat, pop_list, rp_html) = if let Some(t) = theme {
        // Mode thème : pas de chrono (entraînement), navigation dans la liste du thème.
        let year = exam["year"].as_u64().map(|y| y.to_string()).unwrap_or_default();
        let sess = crate::views::dashboard::exam_session_label(exam);
        let top = [t.theme_name.clone(), year, sess].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        let n_items = t.items.len().max(1);
        let pos = theme_pos.unwrap_or(0);
        let link = |it: &crate::views::dashboard::ThemeExercise| {
            crate::views::dashboard::exam_theme_href(class_id, &it.path, &t.theme_id, &it.ex_id)
        };
        let arrow = |target: Option<&crate::views::dashboard::ThemeExercise>, ico: &str, lbl: &str| match target {
            Some(it) => format!(r##"<a class="ib exo-top-arrow" href="{}" aria-label="{lbl}">{ico}</a>"##, link(it)),
            None => format!(r##"<button type="button" class="ib exo-top-arrow" aria-label="{lbl}" disabled>{ico}</button>"##),
        };
        let prev_it = theme_pos.and_then(|p| p.checked_sub(1)).and_then(|p| t.items.get(p));
        let next_it = theme_pos.and_then(|p| t.items.get(p + 1));
        let nav = format!(
            r##"<nav class="exo-top-nav" aria-label="Exercices du thème" {nav_p}>
                {prev}
                <button type="button" class="exo-top-pos" id="exo-switcher-btn" {act_sw_tog} aria-expanded="{sw_open}" aria-controls="exo-switcher-pop" title="Exercices du thème">
                  <span class="exo-top-idx">{cur}</span><span class="exo-top-tot">/{tot}</span>
                </button>
                {next}
              </nav>"##,
            prev = arrow(prev_it, &ico_prev, "Exercice précédent du thème"),
            next = arrow(next_it, &ico_next, "Exercice suivant du thème"),
            cur = if theme_pos.is_some() { pos + 1 } else { 1 },
            tot = if theme_pos.is_some() { n_items } else { 1 },
            nav_p = nav_progress_attr(
                st,
                &format!("theme/{}", t.theme_id),
                if theme_pos.is_some() { pos + 1 } else { 1 },
                if theme_pos.is_some() { n_items } else { 1 },
            ),
        );
        let mut done_theme = 0usize;
        let mut items_html = String::new();
        for (k, it) in t.items.iter().enumerate() {
            let is_cur = Some(k) == theme_pos;
            let ev = store
                .get_exercise(class_id, &format!("exam-{}", it.exam_id), &it.ex_id)
                .and_then(|s| s["evaluated"].as_str());
            if ev.is_some() {
                done_theme += 1;
            }
            let st_html = if let Some(code) = ev {
                let (lbl, cls) = eval_label(code);
                format!(r##"<span class="exo-pop-st is-{cls}" title="Validé · {lbl}" aria-label="Validé ({lbl})">✓</span>"##)
            } else if is_cur {
                r##"<span class="exo-pop-st is-cur" title="En cours" aria-label="En cours"><i></i></span>"##.into()
            } else {
                r##"<span class="exo-pop-st is-idle" aria-hidden="true"></span>"##.into()
            };
            let short_sess = it.session.trim_start_matches("Session ").to_string();
            items_html.push_str(&format!(
                r##"<a class="exo-pop-item{cur_cls}{done_cls}" role="listitem" href="{href}"{aria}>
                  <span class="exo-pop-num">{num:02}</span>
                  <span class="exo-pop-main"><span class="exo-pop-sub">{yr} · {ss} · Ex. {exn}</span></span>
                  {st_html}
                </a>"##,
                href = link(it),
                cur_cls = if is_cur { " is-active" } else { "" },
                done_cls = if ev.is_some() { " is-done" } else { "" },
                aria = if is_cur { r##" aria-current="true""## } else { "" },
                num = k + 1,
                yr = esc(&it.year),
                ss = esc(&capitalize_first(&short_sess)),
                exn = it.number,
            ));
        }
        let tpct = if t.items.is_empty() { 0 } else { (done_theme as f64 / t.items.len() as f64 * 100.0).round() as u64 };
        let prog = format!("Progression du thème : {done_theme}/{} ({tpct}%)", t.items.len());
        (
            top,
            String::new(),
            nav,
            esc(&t.theme_name),
            format!("{done_theme}/{}", t.items.len()),
            if items_html.is_empty() { pop_items.clone() } else { items_html },
            render_exo_progress_bar(tpct, &prog),
        )
    } else {
        // Épreuve complète : document continu, ni titre ni navigation dans la barre
        // (le titre est en tête de la feuille, la liste sert de sommaire).
        (
            String::new(),
            format!(r##"<span class="exo-top-chrono" aria-live="off">{dur_h}<span id="tm">{}</span></span>"##, fmt_time(st.elapsed_sec)),
            String::new(),
            esc(&clean_title),
            format!("{done_count}/{total}"),
            pop_items.clone(),
            render_exo_progress_bar(pct, &prog_lbl),
        )
    };

    format!(
        r##"{rp_html}
        <main class="page-main page-main--exo" id="exo" data-paper="{paper_attr}" data-pts="{pts_attr}" style="--exo-zoom:{zoom_f}">
          <h1 class="sr-only" data-plain-title="{t_attr}">{t_esc}</h1>
          {backdrop}
          <header class="top no-print">
            <div class="exo-top-l">
              <a class="ib" href="#/eleve/{cid}?tab={back_tab}" aria-label="{back_aria}" title="{back_aria}">{ico_back}</a>
              {top_meta}
            </div>
            {nav_html}
            <span class="cnt">
              {chrono_html}
              <button type="button" class="ib{sw_active_cls}" id="exo-list-btn" {act_sw_tog} aria-expanded="{sw_open}" aria-controls="exo-switcher-pop" aria-label="{list_tip}" title="{list_tip}">{ico_list}</button>
              <button type="button" class="ib" id="exo-menu-btn" popovertarget="exo-menu" aria-label="{opts_tip}" title="{opts_tip}">{ico_more}</button>
            </span>

            <div class="exo-switcher-pop{pop_open_cls}" id="exo-switcher-pop" role="region" aria-label="{list_tip}"{pop_hidden}>
              <div class="exo-pop-head">
                <strong class="exo-pop-title">{pop_title}</strong>
                <span class="exo-pop-stat">{pop_stat}</span>
                <button type="button" class="ib exo-pop-close" {act_sw_close} aria-label="{close_tip}" title="{close_tip}">{ico_x}</button>
              </div>
              <div class="exo-pop-bar" aria-hidden="true"><i style="width:{pct}%"></i></div>
              <div class="exo-pop-list" role="list">{pop_list}</div>
            </div>
          </header>
          {menu_html}
          <div class="exo-sheets" id="exam-sheets">{sheets_html}</div>
        </main>"##,
        zoom_f = format!("{:.2}", st.zoom as f64 / 100.0),
        pts_attr = if st.show_pts { "on" } else { "off" },
        t_attr = esc_attr(&clean_title),
        t_esc = esc(&clean_title),
        cid = esc_attr(class_id),
        ico_back = icon("chevron-left", 18, ""),
        top_meta = if top_title.is_empty() { String::new() } else { format!(r##"<span class="top-meta">{}</span>"##, esc(&top_title)) },
        ico_list = icon("list", 17, ""),
        ico_more = icon("more-vertical", 17, ""),
        ico_x = icon("xmark", 15, ""),
        sw_active_cls = if st.switcher_open { " is-active" } else { "" },
        pop_open_cls = if st.switcher_open { " is-open" } else { "" },
        pop_hidden = if st.switcher_open { "" } else { " hidden" },
    )
}

#[cfg(test)]
mod nav_tests {
    #[test]
    fn nav_progress_is_rounded_and_bounded() {
        assert_eq!(super::nav_pct(1, 12), 8);
        assert_eq!(super::nav_pct(12, 12), 100);
        assert_eq!(super::nav_pct(0, 0), 100);
        assert_eq!(super::nav_pct(3, 4), 75);
    }

    #[test]
    fn nav_glides_from_the_previous_exercise_of_the_same_series_only() {
        let st = super::ExerciseState::default();
        // Première ouverture : pas de mouvement.
        assert_eq!(super::nav_progress_attr(&st, "c/log", 2, 4), r#"style="--nav-p:50%;--nav-from:50%" data-dir="none""#);
        // Suivant : la jauge part de 50 %.
        assert_eq!(super::nav_progress_attr(&st, "c/log", 3, 4), r#"style="--nav-p:75%;--nav-from:50%" data-dir="next""#);
        // Précédent.
        assert_eq!(super::nav_progress_attr(&st, "c/log", 1, 4), r#"style="--nav-p:25%;--nav-from:75%" data-dir="prev""#);
        // Autre série : on repart à l'arrêt.
        assert_eq!(super::nav_progress_attr(&st, "c/exp", 4, 4), r#"style="--nav-p:100%;--nav-from:100%" data-dir="none""#);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_parent_question_heading_and_blue_subquestion_letter() {
        let ex = json!({
            "id": "ex-test",
            "number": 3,
            "context": "Soit $f(x) = x^2$.",
            "questions": [
                {
                    "id": "q1",
                    "content": "Limites aux bornes",
                    "subQuestions": [
                        {
                            "id": "sq1",
                            "content": "Calculer les limites de $f$.",
                            "hint": "Utiliser la définition."
                        }
                    ]
                },
                {
                    "id": "q2",
                    "content": "Tracer la courbe.",
                    "hint": "Symétrie."
                }
            ]
        });
        let man = json!({
            "title": "Limites",
            "exercises": [
                { "id": "ex-1", "path": "data/c/ch/ex1.json" },
                { "id": "ex-2", "path": "data/c/ch/ex2.json" },
                { "id": "ex-test", "path": "data/c/ch/ex3.json" }
            ]
        });
        let html = render_exercise_detail(
            "2eme-bac-sc-math",
            "limites",
            "data/c/ch/ex3.json",
            &ex,
            &man,
            &ExerciseState::default(),
            &Store::new(),
            false,
            "",
        );
        assert!(html.contains("Limites aux bornes"), "missing parent heading: {html}");
        assert!(html.contains(r#"<span class="exo-q-num" aria-hidden="true">1.</span>"#), "expected dotted 1.");
        assert!(html.contains(r#"<span class="exo-q-num" aria-hidden="true">2.</span>"#), "expected dotted 2.");
        assert!(html.contains(r#"<ol class="exo-qs">"#), "single subquestion under heading should still show letter 'a'");
        assert!(html.contains("Tracer la courbe."));
        assert!(html.contains(r#"class="exo-idx""#));
        assert!(html.contains("Valider l’exercice"));
        assert!(html.contains(r#"<header class="top no-print">"#), "expected unified .top navbar");
        // Le navigateur à pastilles est gravé au centre de la barre du haut.
        assert!(!html.contains(r#"class="exo-top-nav""#), "the arrow selector is replaced by the dots");
        let (l, bnav, cnt, sheet) = (
            html.find(r#"class="exo-top-l""#).expect("left zone"),
            html.find(r#"<nav class="exo-bnav exo-bnav--top no-print""#).expect("series navigator"),
            html.find(r#"<span class="cnt">"#).expect("actions"),
            html.find(r#"class="exo-sheet"#).expect("sheet"),
        );
        assert!(l < bnav && bnav < cnt && cnt < sheet, "navigator sits in the top bar, between title and actions");
        assert!(html.contains(r##"<a class="ib" href="#/eleve/2eme-bac-sc-math""##), "expected unified .ib back button");
        assert!(html.contains(r#"<span class="exo-bnav__idx">3</span><span class="exo-bnav__tot">/3</span>"#));
        // Dernier exercice, rien de validé : la pastille du premier non validé est signalée.
        assert!(html.contains(r##"<a class="exo-bnav__dot is-next" href="#/eleve/2eme-bac-sc-math/exercices/limites?ex=data%2Fc%2Fch%2Fex1.json""##), "{html}");
        assert!(html.contains(r#"<a class="exo-bnav__dot is-cur""#));
        assert!(!html.contains(r#"id="exo-list-btn""#) && !html.contains("exo-switcher-pop"), "no list box in a series");
        assert!(html.contains(r#"id="exo-menu-btn""#), "expected options menu button");
        assert!(html.contains(r#"id="exo-menu""#), "expected unified options popover");
        assert!(!html.contains("Programme"), "back button should only keep chevron arrow");
        assert!(!html.contains("ex-chrono"), "top chrono should be purged in exercise view");
        assert!(!html.contains("min<"), "duration approximation should be purged");
    }

    #[test]
    fn smart_exercise_picker_resumes_first_pending_or_hard() {
        let man = json!({
            "exercises": [
                { "id": "e1", "path": "p1.json" },
                { "id": "e2", "path": "p2.json" },
                { "id": "e3", "path": "p3.json" }
            ]
        });
        let mut store = Store::new();
        let _ = store.set_student_user(Some(json!({ "uid": "st-1", "provider": "phone" })));
        assert_eq!(pick_smart_exercise_path(&man, "c", "ch", &store).as_deref(), Some("p1.json"));

        let mut p1 = serde_json::Map::new();
        p1.insert("evaluated".into(), json!("easy"));
        let _ = store.set_exercise("c", "ch", "e1", p1, 100);
        assert_eq!(pick_smart_exercise_path(&man, "c", "ch", &store).as_deref(), Some("p2.json"));

        let mut p2 = serde_json::Map::new();
        p2.insert("evaluated".into(), json!("hard"));
        let _ = store.set_exercise("c", "ch", "e2", p2, 200);
        let mut p3 = serde_json::Map::new();
        p3.insert("evaluated".into(), json!("medium"));
        let _ = store.set_exercise("c", "ch", "e3", p3, 300);
        assert_eq!(pick_smart_exercise_path(&man, "c", "ch", &store).as_deref(), Some("p2.json"));
    }

    #[test]
    fn guest_exercise_picker_and_detail_allow_full_series_in_claimed_chapter() {
        let man = json!({
            "title": "Limites",
            "exercises": [
                { "id": "e1", "number": 1, "path": "p1.json" },
                { "id": "e2", "number": 2, "path": "p2.json" }
            ]
        });
        let mut guest_store = Store::new();
        let mut p1 = serde_json::Map::new();
        p1.insert("evaluated".into(), json!("easy"));
        let _ = guest_store.set_exercise("c", "ch", "e1", p1, 100);
        // Dans le chapitre offert (max 1 chapitre/classe), toute la série d'exercices est accessible
        assert_eq!(pick_smart_exercise_path(&man, "c", "ch", &guest_store).as_deref(), Some("p2.json"));

        let ex1 = json!({ "id": "e1", "number": 1, "questions": [{ "content": "Calculer $1+1$." }] });
        let html = render_exercise_detail(
            "c",
            "ch",
            "p1.json",
            &ex1,
            &man,
            &ExerciseState::default(),
            &guest_store,
            false,
            "",
        );
        assert!(!html.contains("exo-pop-item is-locked"));
        // L'exercice 1 est validé : la pastille du prochain non validé est signalée.
        assert!(html.contains(r##"<a class="exo-bnav__dot is-next" href="#/eleve/c/exercices/ch?ex=p2.json" aria-label="Exercice 02 · à faire ensuite">"##), "{html}");
    }

    #[test]
    fn series_bottom_nav_is_minimal_and_hints_next_unfinished() {
        let ex = |p: &str| json!({ "path": p });
        let all = vec![ex("p1.json"), ex("p2.json"), ex("p3.json")];
        let nums = [1u64, 2, 3];

        // Exercice 1 validé, 2 déjà validé, 3 à faire : la pastille 3 est signalée.
        let html = render_series_bottom_nav("c", "ch", &all, 0, &[true, true, false], &nums, false, None);
        assert!(html.contains(r##"<a class="exo-bnav__dot is-cur is-done" href="#/eleve/c/exercices/ch?ex=p1.json" aria-label="Exercice 01 · validé" aria-current="page">"##), "{html}");
        assert!(html.contains(r##"<a class="exo-bnav__dot is-next" href="#/eleve/c/exercices/ch?ex=p3.json""##), "{html}");
        assert!(html.contains(r#"<span class="exo-bnav__idx">1</span><span class="exo-bnav__tot">/3</span>"#));
        // Minimaliste : aucune icône vectorielle ; flèches tactiles en glyphes CSS.
        assert!(!html.contains("<svg"));
        assert!(html.contains(r#"<span class="exo-bnav__step exo-bnav__step--prev" aria-hidden="true"></span>"#), "first exercise: inert prev step: {html}");
        assert!(html.contains(r##"<a class="exo-bnav__step exo-bnav__step--next" href="#/eleve/c/exercices/ch?ex=p2.json" aria-label="Suivant · Exercice 02" data-swipe="next"></a>"##), "{html}");
        let (dots_at, next_at) = (html.find("exo-bnav__dots").unwrap(), html.find("exo-bnav__step--next").unwrap());
        assert!(html.find("exo-bnav__step--prev").unwrap() < dots_at && dots_at < next_at, "‹ pastilles n/N ›");

        // Non validé, avec un suivant : aucune suggestion.
        let html = render_series_bottom_nav("c", "ch", &all, 1, &[false, false, false], &nums, false, None);
        assert!(!html.contains("is-next"), "{html}");

        // Tout validé : aucune suggestion ; libellés arabes.
        let html = render_series_bottom_nav("c", "ch", &all, 2, &[true, true, true], &nums, true, None);
        assert!(!html.contains("is-next") && html.contains("منجز"));
        assert!(html.contains(r#"data-swipe="prev""#) && !html.contains(r#"data-swipe="next""#), "last exercise: only a way back");

        // Série vide : rien.
        assert!(render_series_bottom_nav("c", "ch", &[], 0, &[], &[], false, None).is_empty());

        // Relais animé : la pastille quittée est marquée, le sens est donné.
        let html = render_series_bottom_nav("c", "ch", &all, 2, &[false; 3], &nums, false, Some(0));
        assert!(html.contains(r#"data-dir="next""#) && html.contains(r#" is-prev""#), "{html}");
        let st = ExerciseState::default();
        assert_eq!(series_nav_prev(&st, "c/ch", 0), None, "first opening: still");
        assert_eq!(series_nav_prev(&st, "c/ch", 2), Some(0));
        assert_eq!(series_nav_prev(&st, "c/ch", 2), None, "same exercise re-rendered: still");
        assert_eq!(series_nav_prev(&st, "c/other", 1), None, "other series: still");
    }

    #[test]
    fn renders_exam_bareme_without_corrections() {
        let exam = json!({
            "id": "nat-2008-n",
            "title": "Examen National 2008 — Session Normale",
            "duration": 180,
            "exercises": [
                {
                    "id": "nat2008n-ex1",
                    "number": 1,
                    "theme": "geometrie-espace",
                    "points": 3,
                    "topic": "Sphère et plan",
                    "questions": [
                        {
                            "id": "q1",
                            "content": "Montrer le centre.",
                            "bareme": 1.25,
                            "hint": "Complétez les carrés.",
                            "correction": "\\method Forme canonique."
                        },
                        {
                            "id": "q2",
                            "content": "Distance.",
                            "bareme": 0.5,
                            "hint": "Formule distance."
                        }
                    ]
                }
            ]
        });
        let html = render_exam_detail(
            "2eme-bac-sc-ex",
            "data/2eme-bac-sc-ex/examen/nat_2008_normale.json",
            &exam,
            &ExerciseState::default(),
            &Store::new(),
            false,
            "",
            None,
        );
        assert!(html.contains("3 pts"), "expected exercise total points");
        assert!(html.contains(r#"<span class="exo-q-pts" title="Barème">1,25 pt</span>"#), "expected bareme 1,25 pt: {html}");
        assert!(html.contains(r#"<span class="exo-q-pts" title="Barème">0,5 pt</span>"#), "expected bareme 0,5 pt: {html}");
        // Le barème est dans la zone d'actions, juste avant le bouton « ? » (et non dans l'énoncé).
        assert!(
            html.contains(r#"<span class="exo-q-pts" title="Barème">0,5 pt</span><button type="button" class="exo-idx""#),
            "barème must sit right before the hint button: {html}"
        );
        assert!(!html.contains(r#"Distance.<span class="exo-q-pts""#));
        assert!(!html.contains("Corrigé"), "exams never show corrections, even if the JSON still had one");
        assert!(!html.contains("exo-done-chip"), "top Valide badge should not be rendered");
        assert!(!html.contains("exo-sheet-print"), "print lives in the options menu only");
        assert!(html.contains(r#"class="exo-sheet-head__r">"#), "right-hand header slot holds the difficulty");
        // Épreuve complète : un seul document, titre en tête, ni navigation ni pied entre exercices.
        assert!(html.contains(r#"<article class="exam-paper""#), "the whole exam is one document");
        assert!(!html.contains("exo-top-nav"), "no exercise-to-exercise navigation in the bar");
        assert!(!html.contains(r#"<footer class="exo-foot"#), "no validation footer between exercises");
        assert!(!html.contains(r#"class="top-meta""#), "the title is not in the bar");
        let paper_end = html.find("</article>").expect("paper end");
        let eval = html.find(r#"<footer class="exam-eval"#).expect("grouped self-evaluation");
        assert!(paper_end < eval, "self-evaluation sits after the document");
    }

    #[test]
    fn exam_document_title_names_year_and_session() {
        let mk = |session: &str| json!({ "type": "national", "year": 2025, "session": session, "title": "x" });
        let t = |s: &str| super::exam_doc_title(&mk(s), "x", false);
        assert_eq!(t("normale"), ("Examen National 2025".into(), Some(("Normale".into(), "normale"))));
        assert_eq!(t("rattrapage"), ("Examen National 2025".into(), Some(("Rattrapage".into(), "rattrapage"))));
        assert_eq!(t("normale 1"), ("Examen National 2025".into(), Some(("Normale 1".into(), "normale"))));
        let olymp = json!({ "type": "olympiade", "year": 2024, "session": "finale" });
        assert_eq!(super::exam_doc_title(&olymp, "Olympiades 2024", false), ("Olympiades 2024".into(), None));
        let exam = json!({
            "id": "nat-2025-r", "type": "national", "year": 2025, "session": "rattrapage",
            "title": "Examen National 2025 — Session Rattrapage",
            "exercises": [{ "id": "e1", "number": 1, "points": 3.5, "questions": [{ "id": "q", "content": "Calculer.", "points": 0.5 }] }]
        });
        let html = super::render_exam_detail("2bac", "data/2bac/examen/x.json", &exam, &ExerciseState::default(), &Store::new(), false, "", None);
        assert!(html.contains(r#"id="exam-doc-title" tabindex="-1">Examen National 2025</h2>"#), "{html}");
        assert!(html.contains(r#"<p class="exam-doc-sess" data-sess="rattrapage">Session <span class="exam-doc-sess__w">Rattrapage</span></p>"#), "{html}");
        let paper = &html[html.find(r#"<article class="exam-paper""#).expect("paper")..];
        assert!(!paper.contains("Examen National 2025 —"), "no dash between title and session on the sheet");
        assert!(html.contains("3,5 pts"), "French decimal comma in the exercise total");
    }

    fn theme_exam_fixture() -> (Value, Vec<crate::views::dashboard::ThemeExercise>) {
        let exam = json!({
            "id": "nat-2020-n",
            "title": "Examen National 2020 — Session Normale",
            "year": 2020,
            "session": "normale",
            "exercises": [
                { "id": "e1", "number": 1, "theme": "nombres-complexes", "points": 3, "topic": "Complexes",
                  "questions": [{ "id": "q", "content": "Calculer $z^2$." }] },
                { "id": "e2", "number": 2, "theme": "analyse", "subThemes": ["suites-numeriques"], "points": 10, "topic": "Problème",
                  "questions": [
                    { "id": "p1", "type": "partie", "title": "Partie I" },
                    { "id": "q1", "content": "Étudier la fonction $f(x) = x e^x$." },
                    { "id": "p2", "type": "partie", "title": "Partie II" },
                    { "id": "q2", "content": "Montrer que la suite $(u_n)$ est croissante." },
                    { "id": "q3", "content": "En déduire que $(u_n)$ converge." }
                  ] }
            ]
        });
        let item = |path: &str, ex: &str, n: u64| crate::views::dashboard::ThemeExercise {
            path: path.into(),
            exam_id: "x".into(),
            year: "2020".into(),
            session: "Session normale".into(),
            ex_id: ex.into(),
            number: n,
            primary: false,
        };
        let items = vec![
            item("data/c/examen/nat_2021_normale.json", "a3", 3),
            item("data/c/examen/nat_2020_normale.json", "e2", 2),
            item("data/c/examen/nat_2019_normale.json", "b4", 4),
        ];
        (exam, items)
    }

    #[test]
    fn theme_focus_part_points_to_the_suites_part_of_a_problem() {
        let (exam, _) = theme_exam_fixture();
        assert_eq!(theme_focus_part(&exam["exercises"][1], "suites-numeriques"), Some(2));
        // Thème principal : pas de partie ciblée.
        assert_eq!(theme_focus_part(&exam["exercises"][1], "analyse"), None);
    }

    #[test]
    fn exam_theme_mode_shows_only_the_theme_exercise_and_chains_the_theme_list() {
        let (exam, items) = theme_exam_fixture();
        let nav = ExamThemeNav { theme_id: "suites-numeriques".into(), theme_name: "Suites Numériques".into(), items };
        let st = ExerciseState { active_exam_idx: 0, ..ExerciseState::default() };
        let html = render_exam_detail("c", "data/c/examen/nat_2020_normale.json", &exam, &st, &Store::new(), false, "", Some(&nav));
        assert!(!html.contains("Calculer $z^2$") && !html.contains("Calculer"), "off-theme exercise must not render");
        assert!(html.contains(r#"id="exo-sheet-1""#), "theme exercise keeps its exam index");
        assert!(!html.contains(r#"id="exo-sheet-0""#));
        assert!(!html.contains(r#"id="tm""#), "no exam chrono in theme practice");
        assert!(html.contains(r#"<span class="exo-top-idx">2</span><span class="exo-top-tot">/3</span>"#), "position in the theme list: {html}");
        assert!(html.contains("examen/data/c/examen/nat_2021_normale.json?theme=suites-numeriques&ex=a3"), "previous theme exercise link");
        assert!(html.contains("examen/data/c/examen/nat_2019_normale.json?theme=suites-numeriques&ex=b4"), "next theme exercise link (top arrow)");
        assert!(!html.contains(">Exercice suivant<"), "no footer next button in theme mode");
        assert!(html.contains("exo-part-node is-theme-focus"), "the suites part is flagged");
        assert!(html.contains(r#"<span class="exo-part-theme">Suites Numériques</span>"#));
        assert!(html.contains("Suites Numériques · 2020 · Session normale"));
    }

    #[test]
    fn exam_switcher_list_shows_no_title_nor_points() {
        let (exam, _) = theme_exam_fixture();
        let html = render_exam_detail("c", "data/c/examen/nat_2020_normale.json", &exam, &ExerciseState::default(), &Store::new(), false, "", None);
        let pop = &html[html.find(r#"class="exo-pop-list""#).unwrap()..];
        let pop = &pop[..pop.find("</div>").unwrap()];
        assert!(pop.contains("Nombres complexes") && pop.contains("Analyse"), "theme labels: {pop}");
        assert_eq!(humanize_theme("arithmetique"), "Arithmétique");
        assert!(!pop.contains("pt") && !pop.contains("Problème"), "no points nor title: {pop}");
    }

    #[test]
    fn exercise_series_never_render_corrections() {
        let man = json!({ "title": "Suites", "exercises": [{ "id": "e1", "number": 1, "path": "p1.json" }] });
        let ex1 = json!({
            "id": "e1",
            "number": 1,
            "questions": [{
                "content": "Calculer $1+1$.",
                "hint": "Additionner.",
                "correction": "\\method Somme.",
                "subQuestions": [{ "id": "a", "content": "Puis $2+2$.", "correction": "4" }]
            }]
        });
        let html = render_exercise_detail("c", "ch", "p1.json", &ex1, &man, &ExerciseState::default(), &Store::new(), false, "");
        assert!(!html.contains("exo-sol-btn"), "no Corrigé button in exercise series: {html}");
        assert!(!html.contains("exo-sol-panel"), "no correction panel in exercise series");
        assert!(!html.contains("Afficher les corrigés"), "no « show all corrections » menu item");
        assert!(html.contains("exo-idx"), "hint button stays");
    }

    #[test]
    fn print_button_uses_project_phosphor_icon_and_validates_without_double_check() {
        let man = json!({
            "title": "Suites",
            "exercises": [{ "id": "e1", "number": 1, "path": "p1.json" }]
        });
        let ex1 = json!({ "id": "e1", "number": 1, "questions": [{ "content": "Calculer $1+1$." }] });
        let mut store = Store::new();
        let mut p1 = serde_json::Map::new();
        p1.insert("evaluated".into(), json!("easy"));
        let _ = store.set_exercise("c", "ch", "e1", p1, 100);

        let html = render_exercise_detail(
            "c",
            "ch",
            "p1.json",
            &ex1,
            &man,
            &ExerciseState::default(),
            &store,
            false,
            "",
        );
        assert!(!html.contains("exo-sheet-print"), "no duplicate print button on the sheet");
        assert!(html.contains(&data_action(Action::ExoPrint)), "print stays reachable from the menu");
        assert!(html.contains(r#"class="exo-sheet-head__r">"#), "difficulty slot sits on the right");
        assert!(
            html.find("</section>").unwrap() < html.find(r#"id="ex-validate""#).unwrap(),
            "the Valider button lives under the sheet frame"
        );
        let stars = crate::html::render_difficulty_stars(Some("moyen"), None, None);
        assert_eq!(stars.matches(r#"<svg class="exo-star is-on""#).count(), 2, "two filled vector stars: {stars}");
        assert_eq!(stars.matches(r#"<svg class="exo-star""#).count(), 1, "one outlined star");
        assert!(stars.contains(r#"title="Difficulté : Moyen""#));
        assert!(!html.contains("data-theme-toggle"), "dark mode button must not be shown on Exercise page");
        assert!(!html.contains("les-theme-seg"), "theme selector must not be shown in Exercise options menu");
        assert!(!html.contains("exo-done-chip"), "top Valide badge must remain absent");
        assert!(!html.contains("✓ FACILE"), "validate button must use Phosphor check icon without text checkmark");
        assert!(html.contains("<span>Facile</span>"));

        let xss_list = render_exercise_list(
            "c\" onclick=\"alert(1)",
            "ch",
            "<script>alert(1)</script>",
            &json!({ "exercises": [] }),
            &store,
            false,
        );
        assert!(!xss_list.contains("<script>"));
        assert!(!xss_list.contains("\" onclick=\""));
    }
}
