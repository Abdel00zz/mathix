//! Exercise Detail & Exam/Olympiad Detail views (Cahier Seyès & Floating Switcher).

use std::collections::BTreeSet;
use maud::{html, PreEscaped};
use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{dir_of_path, esc, esc_attr, fmt_time, icon, render_difficulty_stars, url_encode};
use crate::math_html::{
    render_inline_title, render_math, render_structured_solution, wrap_with_media,
};
use crate::store::Store;

#[derive(Clone, Debug)]
pub struct ExerciseState {
    pub elapsed_sec: u64,
    pub timer_paused: bool,
    pub open_hints: BTreeSet<String>,
    pub open_sols: BTreeSet<String>,
    pub active_exam_idx: usize,
    pub pending_eval_idx: usize,
    pub switcher_open: bool,
    pub grid_paper: bool,
    pub zoom: i32,
    pub all_sols: bool,
    pub all_hints: bool,
}

impl Default for ExerciseState {
    fn default() -> Self {
        Self {
            elapsed_sec: 0,
            timer_paused: false,
            open_hints: BTreeSet::new(),
            open_sols: BTreeSet::new(),
            active_exam_idx: 0,
            pending_eval_idx: 0,
            switcher_open: false,
            grid_paper: true,
            zoom: 100,
            all_sols: false,
            all_hints: false,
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
    with_corrections: bool,
) -> String {
    let hint_id = format!("{q_id}-hint");
    let sol_id = format!("{q_id}-sol");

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
                if f.fract() == 0.0 {
                    format!("{} pt{}", f as i64, if f > 1.0 { "s" } else { "" })
                } else if f <= 1.0 {
                    format!("{f} pt")
                } else {
                    format!("{f} pts")
                }
            })
            .or_else(|| v.as_str().map(|s| s.to_string()).filter(|s| !s.trim().is_empty()))
    });

    let hint = sq
        .get("hint")
        .or_else(|| sq.get("indication"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty());
    // Corrigés : examens uniquement (les séries d'exercices n'en proposent pas).
    let corr = sq
        .get("correction")
        .or_else(|| sq.get("solution"))
        .and_then(Value::as_str)
        .filter(|s| with_corrections && !s.trim().is_empty());

    let media = &sq["media"];
    let q_body = wrap_with_media(
        media,
        &render_math(content),
        "default",
        "exercise",
        base_dir,
        root_prefix,
    );
    // Barème : petite étiquette placée dans la zone d'actions, juste avant le bouton « ? ».
    let pts_badge = pts
        .map(|p| format!(r##"<span class="exo-q-pts" title="Barème">{}</span>"##, esc(&p)))
        .unwrap_or_default();

    let hint_open = st.all_hints ^ st.open_hints.contains(&hint_id);
    let sol_open = done || (st.all_sols ^ st.open_sols.contains(&sol_id));

    let mut acts = String::new();
    if corr.is_some() {
        let act_sol = data_action(Action::ExoToggleSol);
        acts.push_str(&format!(
            r##"<button type="button" class="exo-sol-btn" {act_sol} data-target="{sol_id}" aria-expanded="{sol_open}" aria-controls="{sol_id}">Corrigé</button>"##
        ));
    }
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

    let sol_html = match corr {
        Some(c) => format!(
            r##"<div class="exo-sol-panel" id="{sol_id}"{}><div class="sol-slot app-steps-list">{}</div></div>"##,
            if sol_open { "" } else { " hidden" },
            if sol_open {
                render_structured_solution(c)
            } else {
                String::new()
            }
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
          {sol_html}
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
    with_corrections: bool,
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
                    r##"<li class="exo-part-node"><div class="exo-part-divider"><span class="exo-part-pill">{pill_label}</span></div>{lead_html}</li>"##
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
            let parent_corr = p
                .get("correction")
                .or_else(|| p.get("solution"))
                .and_then(Value::as_str)
                .filter(|s| with_corrections && !s.trim().is_empty());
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
                    with_corrections,
                ));
            }

            if heading.is_some() || !parent_media.is_null() || parent_hint.is_some() || parent_corr.is_some() {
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
                let s_id = format!("{head_uid}-sol");
                let h_open = st.all_hints ^ st.open_hints.contains(&h_id);
                let s_open = done || (st.all_sols ^ st.open_sols.contains(&s_id));
                let mut h_acts = String::new();
                if parent_corr.is_some() {
                    let act_sol = data_action(Action::ExoToggleSol);
                    h_acts.push_str(&format!(
                        r##"<button type="button" class="exo-sol-btn" {act_sol} data-target="{s_id}" aria-expanded="{s_open}" aria-controls="{s_id}">Corrigé</button>"##
                    ));
                }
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
                let h_sol_html = match parent_corr {
                    Some(c) => format!(
                        r##"<div class="exo-sol-panel" id="{s_id}"{}><div class="sol-slot app-steps-list">{}</div></div>"##,
                        if s_open { "" } else { " hidden" },
                        if s_open { render_structured_solution(c) } else { String::new() }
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
                        {h_sol_html}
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
                with_corrections,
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

fn exercise_card_subtitle(ex: &Value) -> Option<String> {
    for key in ["title", "topic", "theme", "subtitle"] {
        if let Some(raw) = ex[key].as_str() {
            let trimmed = raw.trim();
            if !trimmed.is_empty() && !trimmed.to_lowercase().starts_with("exercice ") {
                return Some(render_inline_title(trimmed));
            }
        }
    }
    let id = ex["id"].as_str().unwrap_or("").to_lowercase();
    for year in 2010..=2030u32 {
        let y = year.to_string();
        if id.contains(&y) {
            if id.contains("rattrapage") || id.contains("ratt") {
                return Some(format!("Bac {y} · Rattrapage"));
            }
            if id.contains("normale") || id.contains("norm") {
                return Some(format!("Bac {y} · Normale"));
            }
            return Some(format!("Bac {y}"));
        }
    }
    None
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

fn render_exo_print_button(is_ar: bool) -> String {
    let tip = if is_ar {
        "طباعة / تصدير PDF"
    } else {
        "Imprimer / Exporter en PDF"
    };
    let ico = icon("print", 17, "");
    html! {
        button type="button"
            class="exo-sheet-print no-print"
            data-action=(Action::ExoPrint.as_str())
            title=(tip)
            aria-label=(tip) {
            span class="exo-sheet-print__ico" aria-hidden="true" { (PreEscaped(ico)) }
        }
    }
    .into_string()
}

fn render_exo_options_menu(
    st: &ExerciseState,
    store: &Store,
    _is_dark: bool,
    show_content_actions: bool,
    show_corrections: bool,
) -> String {
    let is_ar = store.is_ar();
    let disp_lbl = if is_ar { "العرض" } else { "Affichage" };
    let paper_lbl = if is_ar { "ورق مربعات" } else { "Papier quadrillé" };
    let paper_hint = if is_ar { "شبكة دفتر التمارين" } else { "Quadrillage cahier" };
    let zoom_lbl = if is_ar { "حجم النص" } else { "Taille du texte" };

    let sols_lbl = if st.all_sols {
        if is_ar { "إخفاء جميع الحلول" } else { "Masquer les corrigés" }
    } else if is_ar {
        "إظهار جميع الحلول"
    } else {
        "Afficher les corrigés"
    };
    let hints_lbl = if st.all_hints {
        if is_ar { "إخفاء جميع التلميحات" } else { "Masquer les indices" }
    } else if is_ar {
        "إظهار جميع التلميحات"
    } else {
        "Afficher les indices"
    };
    let print_lbl = if is_ar { "طباعة / PDF" } else { "Imprimer / PDF" };

    let ico_grid = icon("grid", 15, "");
    let ico_eye = icon("eye", 15, "");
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
                @if show_corrections {
                    button type="button" class="les-menu__item ar-auto" data-action=(Action::ExoToggleAllSols.as_str()) {
                        (PreEscaped(ico_eye))
                        span { (sols_lbl) }
                    }
                }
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
    let menu_html = render_exo_options_menu(&ExerciseState::default(), store, is_dark, false, false);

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
    let mut pop_items = String::new();
    for (k, item) in all_ex.iter().enumerate() {
        let p = item["path"].as_str().unwrap_or("");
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
        let outline = json_engine::exercise::op_exercise_outline(rich_item, &json!({ "path": p }));
        let q_count = outline["questionCount"].as_u64().unwrap_or(0);
        let sub_opt = exercise_card_subtitle(rich_item).or_else(|| exercise_card_subtitle(item));
        let (sub_lbl, sub_muted, q_tag) = match sub_opt {
            Some(topic) => {
                let qt = if q_count > 0 {
                    format!(r##"<span class="exo-pop-q">{q_count}q</span>"##)
                } else {
                    String::new()
                };
                (topic, false, qt)
            }
            None if q_count > 0 => (
                format!("{q_count} question{}", if q_count > 1 { "s" } else { "" }),
                true,
                String::new(),
            ),
            None => (format!("Ex. {item_num:02}"), true, String::new()),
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
            r##"<a class="exo-pop-item{cur_cls}{done_cls}" role="listitem" href="#/eleve/{cid}/exercices/{chid}?ex={p_enc}"{aria}>
              <span class="exo-pop-num">{item_num:02}</span>
              <span class="exo-pop-main"><span class="{sub_cls}">{sub_lbl}</span>{q_tag}</span>
              {st_html}
            </a>"##,
            cur_cls = if is_cur { " is-active" } else { "" },
            done_cls = if item_done { " is-done" } else { "" },
            cid = esc_attr(class_id),
            chid = esc_attr(chapter_id),
            p_enc = url_encode(p),
            aria = if is_cur { r##" aria-current="page""## } else { "" },
        ));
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

    let prev_cap = if cur_idx > 0 {
        if let Some(prev) = all_ex.get(cur_idx - 1) {
            format!(
                r##"<a class="ib exo-top-arrow" href="#/eleve/{}/exercices/{}?ex={}" aria-label="Exercice précédent" title="Exercice précédent (←)">{}</a>"##,
                esc_attr(class_id),
                esc_attr(chapter_id),
                url_encode(prev["path"].as_str().unwrap_or("")),
                icon("chevron-left", 15, "")
            )
        } else {
            format!(
                r##"<button type="button" class="ib exo-top-arrow" disabled aria-label="Exercice précédent">{}</button>"##,
                icon("chevron-left", 15, "")
            )
        }
    } else {
        format!(
            r##"<button type="button" class="ib exo-top-arrow" disabled aria-label="Exercice précédent">{}</button>"##,
            icon("chevron-left", 15, "")
        )
    };

    let next_ex = all_ex.get(cur_idx + 1);
    let next_cap = match next_ex {
        Some(next) => format!(
            r##"<a class="ib exo-top-arrow" href="#/eleve/{}/exercices/{}?ex={}" aria-label="Exercice suivant" title="Exercice suivant (→)">{}</a>"##,
            esc_attr(class_id),
            esc_attr(chapter_id),
            url_encode(next["path"].as_str().unwrap_or("")),
            icon("chevron-right", 15, "")
        ),
        None => format!(
            r##"<button type="button" class="ib exo-top-arrow" disabled aria-label="Exercice suivant">{}</button>"##,
            icon("chevron-right", 15, "")
        ),
    };

    let is_ar = store.is_ar();
    let pass_btn = match next_ex {
        Some(next) => format!(
            r##"<a class="exo-pass ar-auto" href="#/eleve/{}/exercices/{}?ex={}">{}</a>"##,
            esc_attr(class_id),
            esc_attr(chapter_id),
            url_encode(next["path"].as_str().unwrap_or("")),
            if is_ar { "التالي" } else { "Passer" }
        ),
        None => format!(
            r##"<a class="exo-pass ar-auto" href="#/eleve/{}">{}</a>"##,
            esc_attr(class_id),
            if is_ar { "إنهاء" } else { "TERMINER" }
        ),
    };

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
    let parts_html = render_exercise_parts(&qs, done, "ex0", &base_dir, root_prefix, st, false);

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
        Some(p) if p > 0.0 => format!(r##"<span class="exo-pts-tag">{} pts</span>"##, p),
        _ => String::new(),
    };

    let backdrop = if st.switcher_open {
        format!(r##"<div class="exo-pop-backdrop no-print" {} aria-hidden="true"></div>"##, data_action(Action::ExoSwitcherClose))
    } else {
        String::new()
    };

    let back_aria = if is_ar { "العودة إلى البرنامج" } else { "Retour au programme" };
    let list_tip = if is_ar { "قائمة التمارين" } else { "Liste des exercices" };
    let opts_tip = if is_ar { "خيارات العرض" } else { "Options d’affichage" };
    let close_tip = if is_ar { "إغلاق" } else { "Fermer" };
    let badge_exo = if is_ar { "تمرين" } else { "Exercice" };
    let print_btn = render_exo_print_button(is_ar);
    let prog_lbl = if is_ar {
        format!("تقدم السلسلة : {done_count}/{total}")
    } else {
        format!("Progression de la série : {done_count}/{total} ({pct}%)")
    };
    let rp_html = render_exo_progress_bar(pct, &prog_lbl);
    let menu_html = render_exo_options_menu(st, store, is_dark, true, false);
    let paper_attr = if st.grid_paper { "seyes" } else { "plain" };

    format!(
        r##"{rp_html}
        <main class="page-main page-main--exo" id="exo" data-paper="{paper_attr}" style="font-size:{zoom}%">
          {backdrop}
          <header class="top no-print">
            <a class="ib" href="#/eleve/{cid}" aria-label="{back_aria}" title="{back_aria}">{ico_back}</a>
            <span class="top-meta">{series_title}</span>
            <span class="cnt">
              <nav class="exo-top-nav" aria-label="Navigation dans la série">
                {prev_cap}
                <button type="button" class="exo-top-pos{done_cls}" id="exo-switcher-btn" {act_sw_tog} aria-expanded="{sw_open}" aria-controls="exo-switcher-pop" title="{list_tip}">
                  <span class="exo-top-idx">{cur_num}</span><span class="exo-top-tot">/{total}</span>
                </button>
                {next_cap}
              </nav>
              <button type="button" class="ib{sw_active_cls}" id="exo-list-btn" {act_sw_tog} aria-expanded="{sw_open}" aria-controls="exo-switcher-pop" aria-label="{list_tip}" title="{list_tip}">{ico_list}</button>
              <button type="button" class="ib" id="exo-menu-btn" popovertarget="exo-menu" aria-label="{opts_tip}" title="{opts_tip}">{ico_more}</button>
            </span>

            <div class="exo-switcher-pop{pop_open_cls}" id="exo-switcher-pop" role="region" aria-label="{list_tip}"{pop_hidden}>
              <div class="exo-pop-head">
                <strong class="exo-pop-title">{series_title}</strong>
                <span class="exo-pop-stat">{done_count}/{total}</span>
                <button type="button" class="ib exo-pop-close" {act_sw_close} aria-label="{close_tip}" title="{close_tip}">{ico_x}</button>
              </div>
              <div class="exo-pop-bar" aria-hidden="true"><i style="width:{pct}%"></i></div>
              <div class="exo-pop-list" role="list">{pop_items}</div>
            </div>
          </header>
          {menu_html}

          <div class="exo-sheets">
            <section class="exo-sheet{sheet_done}" id="exo-sheet-0" data-i="0">
              <header class="exo-sheet-head">
                <div class="exo-sheet-head__l">
                  <h1 class="exo-title-badge" tabindex="-1">
                    <span class="exo-badge-label ar-auto">{badge_exo}</span>
                    <span class="exo-badge-num">{ex_num:02}</span>
                  </h1>
                  <div class="exo-sheet-meta">
                    {pts_html}
                    {diff_html}
                  </div>
                </div>
                {print_btn}
              </header>
              {ctx_html}
              <ol class="exo-parts" id="ex-questions">{parts_html}</ol>
              <footer class="exo-foot no-print">
                <span class="exo-foot-status ar-auto">{foot_status}</span>
                <div class="exo-foot-acts">
                  <button type="button" class="exo-val" id="ex-validate" {act_eval} data-eval-idx="0" aria-pressed="{done}">{val_lbl}</button>
                  {pass_btn}
                </div>
              </footer>
            </section>
          </div>
        </main>"##,
        zoom = st.zoom,
        act_sw_tog = data_action(Action::ExoSwitcherToggle),
        act_sw_close = data_action(Action::ExoSwitcherClose),
        act_eval = data_action(Action::ExoOpenEval),
        cid = esc_attr(class_id),
        ico_back = icon("chevron-left", 18, ""),
        ico_list = icon("list", 17, ""),
        ico_more = icon("more-vertical", 17, ""),
        ico_x = icon("xmark", 15, ""),
        sw_open = st.switcher_open,
        sw_active_cls = if st.switcher_open { " is-active" } else { "" },
        done_cls = if done { " is-done" } else { "" },
        pop_open_cls = if st.switcher_open { " is-open" } else { "" },
        pop_hidden = if st.switcher_open { "" } else { " hidden" },
        sheet_done = if done { " done" } else { "" },
        val_lbl = validate_label(ev_code, is_ar),
    )
}

pub fn render_exam_detail(
    class_id: &str,
    path: &str,
    exam: &Value,
    st: &ExerciseState,
    store: &Store,
    is_dark: bool,
    root_prefix: &str,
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
    let cur_idx = st.active_exam_idx.min(total - 1);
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
        let pts_tag = item["points"]
            .as_f64()
            .filter(|&p| p > 0.0)
            .map(|p| format!(r##"<span class="exo-pop-q">{p}pt</span>"##))
            .unwrap_or_default();
        let (sub_lbl, sub_muted) = match exercise_card_subtitle(item) {
            Some(topic) => (topic, false),
            None => (format!("Ex. {num:02}"), true),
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
    for (i, ex) in exercises.iter().enumerate() {
        let eid = ex["id"].as_str().unwrap_or("");
        let saved = store.get_exercise(class_id, &exam_chapter, eid);
        let ev_code = saved.and_then(|s| s["evaluated"].as_str());
        let done = ev_code.is_some();
        let ex_num = ex["number"].as_u64().unwrap_or((i + 1) as u64);
        let diff_html = render_difficulty_stars(ex["difficulty"].as_str(), None, None);
        let pts_html = ex["points"].as_f64().filter(|&p| p > 0.0).map(|p| format!(r##"<span class="exo-pts-tag">{p} pts</span>"##)).unwrap_or_default();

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
        let parts_html = render_exercise_parts(&qs, done, &format!("exam-{i}"), &base_dir, root_prefix, st, true);

        let foot_status = if let Some(code) = ev_code {
            format!("Validé ({}).", eval_label(code).0)
        } else {
            "Validez pour enregistrer votre progression.".into()
        };

        let next_btn = if i + 1 < exercises.len() {
            format!(
                r##"<button type="button" class="exo-pass" {} data-ex-i="{}">Exercice suivant</button>"##,
                data_action(Action::ExamJump),
                i + 1
            )
        } else {
            String::new()
        };

        let print_btn = if i == 0 {
            render_exo_print_button(is_ar)
        } else {
            String::new()
        };

        sheets_html.push_str(&format!(
            r##"<section class="exo-sheet{done_cls}" id="exo-sheet-{i}" data-i="{i}">
              <header class="exo-sheet-head">
                <div class="exo-sheet-head__l">
                  <h2 class="exo-title-badge"{ti}>
                    <span class="exo-badge-label">Exercice</span>
                    <span class="exo-badge-num">{ex_num:02}</span>
                  </h2>
                  <div class="exo-sheet-meta">
                    {pts_html}
                    {diff_html}
                  </div>
                </div>
                {print_btn}
              </header>
              {ctx_html}
              <ol class="exo-parts">{parts_html}</ol>
              <footer class="exo-foot no-print">
                <span class="exo-foot-status">{foot_status}</span>
                <div class="exo-foot-acts">
                  <button type="button" class="exo-val" {act_eval} data-eval-idx="{i}" aria-pressed="{done}">{val_lbl}</button>
                  {next_btn}
                </div>
              </footer>
            </section>"##,
            act_eval = data_action(Action::ExoOpenEval),
            done_cls = if done { " done" } else { "" },
            ti = if i == 0 { r##" tabindex="-1""## } else { "" },
            val_lbl = validate_label(ev_code, is_ar),
        ));
    }

    let back_tab = if is_olympiad { "olympiades" } else { "examens" };
    let prev_dis = if cur_idx == 0 { " disabled" } else { "" };
    let next_dis = if cur_idx + 1 >= total { " disabled" } else { "" };
    let backdrop = if st.switcher_open {
        format!(r##"<div class="exo-pop-backdrop no-print" {} aria-hidden="true"></div>"##, data_action(Action::ExoSwitcherClose))
    } else {
        String::new()
    };

    let act_exam_jump = data_action(Action::ExamJump);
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
    let rp_html = render_exo_progress_bar(pct, &prog_lbl);
    let menu_html = render_exo_options_menu(st, store, is_dark, true, true);
    let paper_attr = if st.grid_paper { "seyes" } else { "plain" };

    format!(
        r##"{rp_html}
        <main class="page-main page-main--exo" id="exo" data-paper="{paper_attr}" style="font-size:{zoom}%">
          <h1 class="sr-only" data-plain-title="{t_attr}">{t_esc}</h1>
          {backdrop}
          <header class="top no-print">
            <a class="ib" href="#/eleve/{cid}?tab={back_tab}" aria-label="{back_aria}" title="{back_aria}">{ico_back}</a>
            <span class="top-meta">{t_esc}</span>
            <span class="cnt">
              <span class="exo-top-chrono" aria-live="off">{dur_h}<span id="tm">{tm}</span></span>
              <nav class="exo-top-nav" aria-label="Exercices de l’épreuve">
                <button type="button" class="ib exo-top-arrow" {act_exam_jump} data-ex-i="{prev_i}" aria-label="Exercice précédent"{prev_dis}>{ico_prev}</button>
                <button type="button" class="exo-top-pos" id="exo-switcher-btn" {act_sw_tog} aria-expanded="{sw_open}" aria-controls="exo-switcher-pop" title="{list_tip}">
                  <span class="exo-top-idx">{cur_num}</span><span class="exo-top-tot">/{total}</span>
                </button>
                <button type="button" class="ib exo-top-arrow" {act_exam_jump} data-ex-i="{next_i}" aria-label="Exercice suivant"{next_dis}>{ico_next}</button>
              </nav>
              <button type="button" class="ib{sw_active_cls}" id="exo-list-btn" {act_sw_tog} aria-expanded="{sw_open}" aria-controls="exo-switcher-pop" aria-label="{list_tip}" title="{list_tip}">{ico_list}</button>
              <button type="button" class="ib" id="exo-menu-btn" popovertarget="exo-menu" aria-label="{opts_tip}" title="{opts_tip}">{ico_more}</button>
            </span>

            <div class="exo-switcher-pop{pop_open_cls}" id="exo-switcher-pop" role="region" aria-label="{list_tip}"{pop_hidden}>
              <div class="exo-pop-head">
                <strong class="exo-pop-title">{t_esc}</strong>
                <span class="exo-pop-stat">{done_count}/{total}</span>
                <button type="button" class="ib exo-pop-close" {act_sw_close} aria-label="{close_tip}" title="{close_tip}">{ico_x}</button>
              </div>
              <div class="exo-pop-bar" aria-hidden="true"><i style="width:{pct}%"></i></div>
              <div class="exo-pop-list" role="list">{pop_items}</div>
            </div>
          </header>
          {menu_html}
          <div class="exo-sheets" id="exam-sheets">{sheets_html}</div>
        </main>"##,
        zoom = st.zoom,
        t_attr = esc_attr(&clean_title),
        t_esc = esc(&clean_title),
        cid = esc_attr(class_id),
        ico_back = icon("chevron-left", 18, ""),
        ico_prev = icon("chevron-left", 15, ""),
        ico_next = icon("chevron-right", 15, ""),
        ico_list = icon("list", 17, ""),
        ico_more = icon("more-vertical", 17, ""),
        ico_x = icon("xmark", 15, ""),
        prev_i = cur_idx.saturating_sub(1),
        next_i = (cur_idx + 1).min(total - 1),
        cur_num = cur_idx + 1,
        sw_open = st.switcher_open,
        sw_active_cls = if st.switcher_open { " is-active" } else { "" },
        pop_open_cls = if st.switcher_open { " is-open" } else { "" },
        pop_hidden = if st.switcher_open { "" } else { " hidden" },
        tm = fmt_time(st.elapsed_sec),
    )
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
        assert!(html.contains(r##"<a class="ib" href="#/eleve/2eme-bac-sc-math""##), "expected unified .ib back button");
        assert!(html.contains(r#"<span class="exo-top-idx">3</span>"#));
        assert!(html.contains(r#"id="exo-list-btn""#), "expected exercise list button");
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
        assert!(html.contains(">Passer<"));
        assert!(html.contains("p2.json"));
    }

    #[test]
    fn renders_exam_bareme_and_correction_toggle() {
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
        );
        assert!(html.contains("3 pts"), "expected exercise total points");
        assert!(html.contains(r#"<span class="exo-q-pts" title="Barème">1.25 pts</span>"#), "expected bareme 1.25 pts: {html}");
        assert!(html.contains(r#"<span class="exo-q-pts" title="Barème">0.5 pt</span>"#), "expected bareme 0.5 pt: {html}");
        // Le barème est dans la zone d'actions, juste avant le bouton « ? » (et non dans l'énoncé).
        assert!(
            html.contains(r#"<span class="exo-q-pts" title="Barème">0.5 pt</span><button type="button" class="exo-idx""#),
            "barème must sit right before the hint button: {html}"
        );
        assert!(!html.contains(r#"Distance.<span class="exo-q-pts""#));
        assert!(html.contains("Corrigé"), "expected Corrigé button when correction exists");
        assert!(!html.contains("exo-done-chip"), "top Valide badge should not be rendered");
        assert!(html.contains(r#"class="exo-sheet-print no-print""#));
        assert!(!html.contains("exo-sheet-print__lbl"), "print button must be icon-only without text label");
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
        assert!(html.contains(r#"class="exo-sheet-print no-print""#));
        assert!(html.contains(&data_action(Action::ExoPrint)));
        assert!(html.contains(r#"class="mx-ico""#));
        assert!(html.contains(r#"class="ico-duo""#));
        assert!(html.contains(r#"aria-label="Imprimer / Exporter en PDF""#));
        assert!(!html.contains("exo-sheet-print__lbl"), "print button must stay icon-only");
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
