//! Exercise Detail & Exam/Olympiad Detail views (Cahier Seyès & Floating Switcher).

use std::collections::BTreeSet;
use serde_json::{json, Value};

use crate::html::{
    dir_of_path, esc, esc_attr, fmt_time, icon, render_difficulty_stars,
    theme_toggle_button_compact, url_encode,
};
use crate::math_html::{
    render_inline_title, render_math, render_structured_solution, wrap_with_media,
};
use crate::store::Store;

#[derive(Clone, Debug, Default)]
pub struct ExerciseState {
    pub elapsed_sec: u64,
    pub timer_paused: bool,
    pub open_hints: BTreeSet<String>,
    pub open_sols: BTreeSet<String>,
    pub active_exam_idx: usize,
    pub pending_eval_idx: usize,
    pub switcher_open: bool,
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
        Some(code) if is_ar => {
            let lbl = match code {
                "easy" => "سهل",
                "hard" => "صعب",
                _ => "متوسط",
            };
            format!("✓ {lbl}")
        }
        Some(code) => format!("✓ {}", eval_label(code).0.to_uppercase()),
        None if is_ar => "تأكيد التمرين".into(),
        None => "VALIDER EXERCICE".into(),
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
    if !store.is_authenticated() {
        return exercises
            .first()
            .and_then(|ex| ex["path"].as_str())
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty());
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
    let sol_id = format!("{q_id}-sol");

    let content = sq
        .get("content")
        .or_else(|| sq.get("question"))
        .or_else(|| sq.get("statement"))
        .or_else(|| sq.get("prompt"))
        .and_then(Value::as_str)
        .unwrap_or("");

    let pts = sq.get("points").and_then(|v| {
        v.as_f64()
            .map(|f| {
                if f.fract() == 0.0 {
                    format!("{} pt{}", f as i64, if f > 1.0 { "s" } else { "" })
                } else {
                    format!("{f} pts")
                }
            })
            .or_else(|| v.as_str().map(|s| s.to_string()))
    });

    let hint = sq
        .get("hint")
        .or_else(|| sq.get("indication"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty());
    let corr = sq
        .get("correction")
        .or_else(|| sq.get("solution"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty());

    let media = &sq["media"];
    let q_body = wrap_with_media(
        media,
        &render_math(content),
        "default",
        "exercise",
        base_dir,
        root_prefix,
    );
    let pts_badge = pts
        .map(|p| format!(r##"<span class="exo-q-pts">{}</span>"##, esc(&p)))
        .unwrap_or_default();

    let hint_open = st.open_hints.contains(&hint_id);
    let sol_open = done || st.open_sols.contains(&sol_id);

    let mut acts = String::new();
    if corr.is_some() {
        acts.push_str(&format!(
            r##"<button type="button" class="exo-sol-btn" data-action="exo-toggle-sol" data-target="{sol_id}" aria-expanded="{sol_open}" aria-controls="{sol_id}">Corrigé</button>"##
        ));
    }
    if hint.is_some() {
        let h_lbl = if hint_open {
            "Masquer l’indice"
        } else {
            "Afficher l’indice"
        };
        acts.push_str(&format!(
            r##"<button type="button" class="exo-idx" data-action="exo-toggle-hint" data-target="{hint_id}" aria-expanded="{hint_open}" aria-controls="{hint_id}" title="{h_lbl}" aria-label="{h_lbl}">?</button>"##
        ));
    }

    let has_acts = !acts.is_empty();
    let acts_html = if has_acts {
        format!(r##"<div class="exo-q-actions no-print">{acts}</div>"##)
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
          <div class="exo-qt">{q_body}{pts_badge}</div>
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
                let h_open = st.open_hints.contains(&h_id);
                let s_open = done || st.open_sols.contains(&s_id);
                let mut h_acts = String::new();
                if parent_corr.is_some() {
                    h_acts.push_str(&format!(
                        r##"<button type="button" class="exo-sol-btn" data-action="exo-toggle-sol" data-target="{s_id}" aria-expanded="{s_open}" aria-controls="{s_id}">Corrigé</button>"##
                    ));
                }
                if parent_hint.is_some() {
                    let h_lbl = if h_open { "Masquer l’indice" } else { "Afficher l’indice" };
                    h_acts.push_str(&format!(
                        r##"<button type="button" class="exo-idx" data-action="exo-toggle-hint" data-target="{h_id}" aria-expanded="{h_open}" aria-controls="{h_id}" title="{h_lbl}" aria-label="{h_lbl}">?</button>"##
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

/// Fallback view when a chapter manifest truly has 0 exercises or is unavailable.
pub fn render_exercise_list(
    class_id: &str,
    _chapter_id: &str,
    chapter_title: &str,
    manifest: &Value,
    _store: &Store,
    is_dark: bool,
) -> String {
    let exercises = manifest["exercises"].as_array().cloned().unwrap_or_default();
    let clean_ch = math_engine::analyze::plain_title(chapter_title);
    let cid = esc_attr(class_id);
    let th_lbl = if is_dark { "Mode clair (Maj+D)" } else { "Mode sombre (Maj+D)" };
    let ico_back = icon("chevron-left", 16, "");

    if !exercises.is_empty() {
        return format!(
            r##"<main class="page-main page-main--exo" id="exo">
              <div class="exo-sheets"><section class="exo-sheet"><p class="exo-stmt">Ouverture de l’exercice…</p></section></div>
            </main>"##
        );
    }

    format!(
        r##"<main class="page-main page-main--exo" id="exo">
          <header class="exo-bar no-print">
            <div class="exo-bar__in">
              <a class="exo-float-back" href="#/eleve/{cid}" aria-label="Retour au programme" title="Retour au programme">
                {ico_back}
              </a>
              <div class="exo-bar-right">
                {theme_btn}
              </div>
            </div>
          </header>
          <div class="exo-sheets">
            <section class="exo-sheet">
              <h1 class="exo-title--list" data-plain-title="{clean_attr}">{title_html}</h1>
              <div class="empty">{ico_calc}<div>Aucun exercice publié pour ce chapitre.</div><a class="btn sm" href="#/eleve/{cid}">Retour au programme</a></div>
            </section>
          </div>
        </main>"##,
        clean_attr = esc_attr(&clean_ch),
        title_html = render_inline_title(chapter_title),
        ico_calc = icon("calculator", 26, ""),
        theme_btn = theme_toggle_button_compact(is_dark, th_lbl),
    )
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

    let is_auth = store.is_authenticated();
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
        let is_locked = !is_auth && k > 0;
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
        if is_locked {
            pop_items.push_str(&format!(
                r##"<button type="button" class="exo-pop-item is-locked" role="listitem" data-action="require-account" data-reason="exercice" title="Connectez-vous pour accéder à cet exercice">
                  <span class="exo-pop-num">{item_num:02}</span>
                  <span class="exo-pop-main"><span class="{sub_cls}">{sub_lbl}</span>{q_tag}</span>
                  <span class="exo-pop-st is-lock" aria-label="Compte requis">{lock_ico}</span>
                </button>"##,
                lock_ico = icon("lock", 12, ""),
            ));
            continue;
        }
        let st_html = if let Some(code) = item_ev {
            let (lbl, cls) = eval_label(code);
            format!(r##"<span class="exo-pop-st is-{cls}" title="Validé · {lbl}" aria-label="Validé ({lbl})">✓</span>"##)
        } else if is_cur {
            r##"<span class="exo-pop-st is-cur" title="En cours" aria-label="En cours"><i></i></span>"##.into()
        } else if item_saved.and_then(|s| s["correctionsViewed"].as_bool()).unwrap_or(false) {
            r##"<span class="exo-pop-st is-seen" title="Corrigé consulté" aria-label="Corrigé consulté"><i></i></span>"##.into()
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
                r##"<a class="exo-cap-arrow" href="#/eleve/{}/exercices/{}?ex={}" aria-label="Exercice précédent" title="Exercice précédent (←)">{}</a>"##,
                esc_attr(class_id),
                esc_attr(chapter_id),
                url_encode(prev["path"].as_str().unwrap_or("")),
                icon("chevron-left", 15, "")
            )
        } else {
            format!(
                r##"<button type="button" class="exo-cap-arrow" disabled aria-label="Exercice précédent">{}</button>"##,
                icon("chevron-left", 15, "")
            )
        }
    } else {
        format!(
            r##"<button type="button" class="exo-cap-arrow" disabled aria-label="Exercice précédent">{}</button>"##,
            icon("chevron-left", 15, "")
        )
    };

    let next_ex = all_ex.get(cur_idx + 1);
    let next_locked = next_ex.is_some() && !is_auth;
    let next_cap = match next_ex {
        Some(_) if next_locked => format!(
            r##"<button type="button" class="exo-cap-arrow is-locked" data-action="require-account" data-reason="exercice" aria-label="Connectez-vous pour l’exercice suivant" title="Connectez-vous pour débloquer les autres exercices">{}</button>"##,
            icon("lock", 14, "")
        ),
        Some(next) => format!(
            r##"<a class="exo-cap-arrow" href="#/eleve/{}/exercices/{}?ex={}" aria-label="Exercice suivant" title="Exercice suivant (→)">{}</a>"##,
            esc_attr(class_id),
            esc_attr(chapter_id),
            url_encode(next["path"].as_str().unwrap_or("")),
            icon("chevron-right", 15, "")
        ),
        None => format!(
            r##"<button type="button" class="exo-cap-arrow" disabled aria-label="Exercice suivant">{}</button>"##,
            icon("chevron-right", 15, "")
        ),
    };

    let is_ar = store.is_ar();
    let pass_btn = match next_ex {
        Some(_) if next_locked => format!(
            r##"<button type="button" class="exo-pass is-locked ar-auto" data-action="require-account" data-reason="exercice">{}<span>{}</span></button>"##,
            icon("lock", 13, ""),
            if is_ar { "فتح الباقي" } else { "DÉBLOQUER LA SUITE" }
        ),
        Some(next) => format!(
            r##"<a class="exo-pass ar-auto" href="#/eleve/{}/exercices/{}?ex={}">{}</a>"##,
            esc_attr(class_id),
            esc_attr(chapter_id),
            url_encode(next["path"].as_str().unwrap_or("")),
            if is_ar { "التالي" } else { "PASSER" }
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
        Some(p) if p > 0.0 => format!(r##"<span class="exo-pts-tag">{} pts</span>"##, p),
        _ => String::new(),
    };

    let backdrop = if st.switcher_open {
        r##"<div class="exo-pop-backdrop no-print" data-action="exo-switcher-close" aria-hidden="true"></div>"##
    } else {
        ""
    };

    let back_aria = if is_ar { "العودة إلى البرنامج" } else { "Retour au programme" };
    let kicker_exo = if is_ar { "تمرين" } else { "EXERCICE" };
    let badge_exo = if is_ar { "تمرين" } else { "Exercice" };
    let done_chip = if is_ar { "✓ مكتمل" } else { "✓ Validé" };
    let print_tip = if is_ar { "طباعة / تصدير PDF" } else { "Imprimer / Exporter en PDF" };
    let th_lbl = if is_dark {
        if is_ar { "الوضع الفاتح (Shift+D)" } else { "Mode clair (Maj+D)" }
    } else if is_ar {
        "الوضع الداكن (Shift+D)"
    } else {
        "Mode sombre (Maj+D)"
    };

    format!(
        r##"<main class="page-main page-main--exo" id="exo">
          {backdrop}
          <header class="exo-bar no-print">
            <div class="exo-bar__in">
              <a class="exo-float-back" href="#/eleve/{cid}" aria-label="{back_aria}" title="{back_aria}">
                {ico_back}
              </a>

              <div class="exo-cap-wrap" id="exo-cap-wrap">
                <div class="exo-nav-capsule" role="navigation" aria-label="Navigation dans la série">
                  {prev_cap}
                  <button type="button" class="exo-cap-center" id="exo-switcher-btn" data-action="exo-switcher-toggle" aria-expanded="{sw_open}" aria-controls="exo-switcher-pop" title="{kicker_exo}">
                    <span class="exo-cap-kicker ar-auto">{kicker_exo}</span>
                    <span class="exo-cap-idx">{cur_num}</span>
                    <span class="exo-cap-tot">/ {total}</span>
                    <span class="exo-cap-dot{done_cls}" aria-hidden="true"></span>
                    <span class="exo-cap-chev" aria-hidden="true">{ico_chev_down}</span>
                  </button>
                  {next_cap}
                  <div class="exo-cap-prog" id="exo-prog" style="transform:scaleX({ratio:.3})"></div>
                </div>

                <div class="exo-switcher-pop{pop_open_cls}" id="exo-switcher-pop" role="region" aria-label="Série d’exercices"{pop_hidden}>
                  <div class="exo-pop-head">
                    <strong class="exo-pop-title">{series_title}</strong>
                    <span class="exo-pop-stat">{done_count}/{total}</span>
                  </div>
                  <div class="exo-pop-bar" aria-hidden="true"><i style="width:{pct}%"></i></div>
                  <div class="exo-pop-list" role="list">{pop_items}</div>
                </div>
              </div>

              <div class="exo-bar-right">
                {theme_btn}
              </div>
            </div>
          </header>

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
                    <span class="exo-done-chip ar-auto" id="ex-done-chip"{chip_hid}>{done_chip}</span>
                    {diff_html}
                  </div>
                </div>
                <button type="button" class="exo-sheet-print no-print" data-action="exo-print" title="{print_tip}" aria-label="{print_tip}">{ico_print}</button>
              </header>
              {ctx_html}
              <ol class="exo-parts" id="ex-questions">{parts_html}</ol>
              <footer class="exo-foot no-print">
                <span class="exo-foot-status ar-auto">{foot_status}</span>
                <div class="exo-foot-acts">
                  <button type="button" class="exo-val exo-ico" id="ex-validate" data-action="exo-open-eval" data-eval-idx="0" aria-pressed="{done}">{val_lbl}</button>
                  {pass_btn}
                </div>
              </footer>
            </section>
          </div>
        </main>"##,
        cid = esc_attr(class_id),
        ico_back = icon("chevron-left", 16, ""),
        ico_chev_down = icon("chevron-down", 13, ""),
        sw_open = st.switcher_open,
        done_cls = if done { " is-done" } else { "" },
        pop_open_cls = if st.switcher_open { " is-open" } else { "" },
        pop_hidden = if st.switcher_open { "" } else { " hidden" },
        ico_print = icon("print", 17, ""),
        theme_btn = theme_toggle_button_compact(is_dark, th_lbl),
        sheet_done = if done { " done" } else { "" },
        chip_hid = if done { "" } else { " hidden" },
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
            r##"<button type="button" class="exo-pop-item{cur_cls}{done_cls}" role="listitem" data-action="exam-tab" data-ex-i="{k}"{aria}>
              <span class="exo-pop-num">{num:02}</span>
              <span class="exo-pop-main"><span class="{sub_cls}">{sub_lbl}</span>{pts_tag}</span>
              {st_html}
            </button>"##,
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
        let parts_html = render_exercise_parts(&qs, done, &format!("exam-{i}"), &base_dir, root_prefix, st);

        let foot_status = if let Some(code) = ev_code {
            format!("Validé ({}).", eval_label(code).0)
        } else {
            "Validez pour enregistrer votre progression.".into()
        };

        let next_btn = if i + 1 < exercises.len() {
            format!(
                r##"<button type="button" class="exo-pass" data-action="exam-jump" data-ex-i="{}">PASSER</button>"##,
                i + 1
            )
        } else {
            String::new()
        };

        let print_btn = if i == 0 {
            format!(
                r##"<button type="button" class="exo-sheet-print no-print" data-action="exo-print" title="Imprimer / Exporter en PDF" aria-label="Imprimer">{}</button>"##,
                icon("print", 17, "")
            )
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
                    <span class="exo-done-chip"{chip_hid}>✓ Validé</span>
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
                  <button type="button" class="exo-val exo-ico" data-action="exo-open-eval" data-eval-idx="{i}" aria-pressed="{done}">{val_lbl}</button>
                  {next_btn}
                </div>
              </footer>
            </section>"##,
            done_cls = if done { " done" } else { "" },
            ti = if i == 0 { r##" tabindex="-1""## } else { "" },
            chip_hid = if done { "" } else { " hidden" },
            val_lbl = validate_label(ev_code, is_ar),
        ));
    }

    let back_tab = if is_olympiad { "olympiades" } else { "examens" };
    let prev_dis = if cur_idx == 0 { " disabled" } else { "" };
    let next_dis = if cur_idx + 1 >= total { " disabled" } else { "" };
    let backdrop = if st.switcher_open {
        r##"<div class="exo-pop-backdrop no-print" data-action="exo-switcher-close" aria-hidden="true"></div>"##
    } else {
        ""
    };

    format!(
        r##"<main class="page-main page-main--exo" id="exo">
          <h1 class="sr-only" data-plain-title="{t_attr}">{t_esc}</h1>
          {backdrop}
          <header class="exo-bar no-print">
            <div class="exo-bar__in">
              <a class="exo-float-back" href="#/eleve/{cid}?tab={back_tab}" aria-label="Retour aux examens" title="Retour">
                {ico_back}
              </a>

              <div class="exo-cap-wrap" id="exo-cap-wrap">
                <div class="exo-nav-capsule" role="navigation" aria-label="Exercices de l’épreuve">
                  <button type="button" class="exo-cap-arrow" data-action="exam-jump" data-ex-i="{prev_i}" aria-label="Exercice précédent"{prev_dis}>{ico_prev}</button>
                  <button type="button" class="exo-cap-center" id="exo-switcher-btn" data-action="exo-switcher-toggle" aria-expanded="{sw_open}" aria-controls="exo-switcher-pop">
                    <span class="exo-cap-kicker">EXERCICE</span>
                    <span class="exo-cap-idx">{cur_num}</span>
                    <span class="exo-cap-tot">/ {total}</span>
                    <span class="exo-cap-chev" aria-hidden="true">{ico_chev_down}</span>
                  </button>
                  <button type="button" class="exo-cap-arrow" data-action="exam-jump" data-ex-i="{next_i}" aria-label="Exercice suivant"{next_dis}>{ico_next}</button>
                  <div class="exo-cap-prog" id="exo-prog" style="transform:scaleX({ratio:.3})"></div>
                </div>

                <div class="exo-switcher-pop{pop_open_cls}" id="exo-switcher-pop" role="region" aria-label="Exercices du sujet"{pop_hidden}>
                  <div class="exo-pop-head">
                    <strong class="exo-pop-title">{t_esc}</strong>
                    <span class="exo-pop-stat">{done_count}/{total}</span>
                  </div>
                  <div class="exo-pop-bar" aria-hidden="true"><i style="width:{pct}%"></i></div>
                  <div class="exo-pop-list" role="list">{pop_items}</div>
                </div>
              </div>

              <div class="exo-bar-right">
                <span class="exo-chrono exo-ico" aria-live="off">{dur_h}<span id="tm">{tm}</span></span>
                {theme_btn}
              </div>
            </div>
          </header>
          <div class="exo-sheets" id="exam-sheets">{sheets_html}</div>
        </main>"##,
        t_attr = esc_attr(&clean_title),
        t_esc = esc(&clean_title),
        cid = esc_attr(class_id),
        ico_back = icon("chevron-left", 16, ""),
        ico_prev = icon("chevron-left", 15, ""),
        ico_next = icon("chevron-right", 15, ""),
        ico_chev_down = icon("chevron-down", 13, ""),
        prev_i = cur_idx.saturating_sub(1),
        next_i = (cur_idx + 1).min(total - 1),
        cur_num = cur_idx + 1,
        sw_open = st.switcher_open,
        pop_open_cls = if st.switcher_open { " is-open" } else { "" },
        pop_hidden = if st.switcher_open { "" } else { " hidden" },
        tm = fmt_time(st.elapsed_sec),
        theme_btn = theme_toggle_button_compact(is_dark, if is_dark { "Mode clair (Maj+D)" } else { "Mode sombre (Maj+D)" }),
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
        assert!(html.contains("VALIDER EXERCICE"));
        assert!(html.contains("TERMINER"));
        assert!(html.contains("EXERCICE"));
        assert!(html.contains(r#"<span class="exo-cap-idx">3</span>"#));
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
    fn guest_exercise_picker_and_detail_lock_subsequent_exercises() {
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
        // Même si l'exercice 1 est validé, un invité reste sur le 1er exercice
        assert_eq!(pick_smart_exercise_path(&man, "c", "ch", &guest_store).as_deref(), Some("p1.json"));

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
        assert!(html.contains(r#"data-action="require-account""#));
        assert!(html.contains("DÉBLOQUER LA SUITE"));
        assert!(html.contains("exo-pop-item is-locked"));
    }
}
