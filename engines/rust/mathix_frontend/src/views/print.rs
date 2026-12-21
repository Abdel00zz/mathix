//! Feuille d'exercices imprimée : choix des exercices, en-tête, corps et règles `@page`.
//! Commune aux exercices et examens (`exo-print`) et au Studio (`studio-print`).
//! Les réglages sont dans `print_state`, la fenêtre dans `print_dialog`.

use std::collections::{BTreeSet, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use serde_json::Value;

use crate::html::{dir_of_path, esc, esc_attr};
use crate::math_html::{
    render_inline_title, render_math, wrap_with_media,
};
use crate::views::dashboard::ordinal_html;
use crate::views::print_state::PrintStudioState;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExerciseRangeParse {
    pub active: bool,
    pub selected: Vec<u64>,
    pub invalid_tokens: Vec<String>,
    pub missing_nums: Vec<u64>,
}

const MAX_RANGE_SPAN: u64 = 500;

/// Parse une sélection textuelle d'exercices (ex. `"1, 3, 5-7"`, `"7 - 5 ; 2–3"`).
/// Une chaîne vide conserve tous les exercices disponibles.
pub fn parse_exercise_range(raw: &str, available: &[u64]) -> ExerciseRangeParse {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ExerciseRangeParse {
            active: false,
            selected: available.to_vec(),
            invalid_tokens: Vec::new(),
            missing_nums: Vec::new(),
        };
    }

    // Normalise les tirets (en-dash, em-dash) et supprime les espaces autour d'un tiret.
    let mut normalized = String::with_capacity(trimmed.len());
    let chars: Vec<char> = trimmed.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if matches!(ch, '-' | '–' | '—') {
            while normalized.ends_with(char::is_whitespace) {
                normalized.pop();
            }
            normalized.push('-');
            i += 1;
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
        } else {
            normalized.push(ch);
            i += 1;
        }
    }

    let mut requested: HashSet<u64> = HashSet::new();
    let mut invalid_tokens: Vec<String> = Vec::new();

    for tok in normalized
        .split(|c: char| c == ',' || c == ';' || c == '،' || c.is_whitespace())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Some((a_s, b_s)) = tok.split_once('-') {
            if b_s.contains('-') {
                invalid_tokens.push(tok.to_string());
                continue;
            }
            match (a_s.parse::<u64>(), b_s.parse::<u64>()) {
                (Ok(a), Ok(b)) if a >= 1 && b >= 1 => {
                    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                    if hi - lo > MAX_RANGE_SPAN {
                        invalid_tokens.push(tok.to_string());
                    } else {
                        for k in lo..=hi {
                            requested.insert(k);
                        }
                    }
                }
                _ => invalid_tokens.push(tok.to_string()),
            }
        } else {
            match tok.parse::<u64>() {
                Ok(n) if n >= 1 => {
                    requested.insert(n);
                }
                _ => invalid_tokens.push(tok.to_string()),
            }
        }
    }

    let (selected, mut missing_nums) = if !available.is_empty() {
        let avail_set: HashSet<u64> = available.iter().copied().collect();
        let sel: Vec<u64> = available
            .iter()
            .copied()
            .filter(|n| requested.contains(n))
            .collect();
        let miss: Vec<u64> = requested
            .into_iter()
            .filter(|n| !avail_set.contains(n))
            .collect();
        (sel, miss)
    } else {
        let mut sel: Vec<u64> = requested.into_iter().collect();
        sel.sort_unstable();
        (sel, Vec::new())
    };
    missing_nums.sort_unstable();

    ExerciseRangeParse {
        active: true,
        selected,
        invalid_tokens,
        missing_nums,
    }
}

/// Écrit une sélection sous sa forme la plus courte : « 1, 3, 5-7 ».
fn format_range(nums: &BTreeSet<u64>) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut it = nums.iter().copied().peekable();
    while let Some(start) = it.next() {
        let mut end = start;
        while it.peek() == Some(&(end + 1)) {
            end += 1;
            it.next();
        }
        out.push(match end - start {
            0 => start.to_string(),
            1 => format!("{start}, {end}"),
            _ => format!("{start}-{end}"),
        });
    }
    out.join(", ")
}

/// Ajoute ou retire un exercice de la sélection. Le dernier retenu ne peut pas être
/// retiré ; tout sélectionner revient à une sélection vide.
pub fn toggle_exercise(raw: &str, num: u64, available: &[u64]) -> String {
    let parsed = parse_exercise_range(raw, available);
    let mut sel: BTreeSet<u64> = parsed.selected.into_iter().collect();
    if !available.contains(&num) {
        return raw.to_string();
    }
    if !sel.remove(&num) {
        sel.insert(num);
    } else if sel.is_empty() {
        sel.insert(num);
    }
    if available.iter().all(|n| sel.contains(n)) { String::new() } else { format_range(&sel) }
}

pub(crate) fn filter_print_entries<'a>(
    ctx: &'a PrintContext,
    st: &PrintStudioState,
) -> (Vec<&'a PrintExerciseEntry>, ExerciseRangeParse) {
    let available: Vec<u64> = ctx.entries.iter().map(|e| e.num).collect();
    if st.scope != "all" || ctx.entries.len() <= 1 || st.exercise_range.trim().is_empty() {
        return (
            ctx.entries.iter().collect(),
            ExerciseRangeParse {
                active: false,
                selected: available,
                invalid_tokens: Vec::new(),
                missing_nums: Vec::new(),
            },
        );
    }
    let parsed = parse_exercise_range(&st.exercise_range, &available);
    let sel_set: HashSet<u64> = parsed.selected.iter().copied().collect();
    let entries: Vec<&'a PrintExerciseEntry> = ctx
        .entries
        .iter()
        .filter(|e| sel_set.contains(&e.num))
        .collect();
    (entries, parsed)
}

#[derive(Clone, Debug)]
pub struct PrintExerciseEntry {
    pub num: u64,
    pub title: Option<String>,
    pub path: String,
    pub doc: Option<Value>,
}

#[derive(Clone, Debug)]
pub struct PrintContext {
    pub header_kicker: String,
    pub doc_title: String,
    pub class_label: String,
    pub year_label: String,
    pub scope_all_label: String,
    pub can_scope_all: bool,
    pub missing_count: usize,
    pub entries: Vec<PrintExerciseEntry>,
    pub root_prefix: String,
    /// Mentions officielles de l'épreuve (durée, coefficient…), affichées sous la classe.
    pub details: Vec<String>,
}

/// Points au format français : « 1 pt », « 2,5 pts ».
pub fn fmt_points(f: f64) -> String {
    let n = if f.fract() == 0.0 { format!("{}", f as i64) } else { format!("{f}").replace('.', ",") };
    format!("{n} pt{}", if f >= 2.0 { "s" } else { "" })
}

/// « 2ème Bac » et « 1ère Bac » s'écrivent « 2e Bac » et « 1re Bac ».
pub(crate) fn tidy_class(s: &str) -> String {
    s.replace("ème ", "e ").replace("ère ", "re ")
}

/// Sujet d'un exercice, sans le nom du chapitre en préfixe ni son ancien numéro ;
/// rien s'il ne fait que répéter le titre de la série.
fn entry_subject(entry: &PrintExerciseEntry, doc_title: &str) -> Option<String> {
    let raw = math_engine::analyze::plain_title(entry.title.as_deref()?);
    let raw = raw.split(" (Exercice").next().unwrap_or(&raw).trim();
    let tail = [" — ", " - ", " – "].iter().filter_map(|sep| raw.split_once(sep)).map(|(_, t)| t.trim()).next();
    let subject = tail.unwrap_or(raw);
    let bare = |s: &str| {
        let low = s.to_lowercase();
        let low = low.trim_start_matches("les ").trim_start_matches("la ").trim_start_matches("le ").to_string();
        low.chars().filter(|c| c.is_alphanumeric()).collect::<String>()
    };
    (!subject.is_empty() && bare(subject) != bare(&math_engine::analyze::plain_title(doc_title)))
        .then(|| subject.to_string())
}

fn css_string(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control())
        .map(|c| match c {
            '"' => "\\\"".to_string(),
            '\\' => "\\\\".to_string(),
            '<' => "\\3c ".to_string(),
            c => c.to_string(),
        })
        .collect()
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

/// Réglure d'un cadre de rédaction, en traits vectoriels à l'échelle réelle (1 unité = 1 mm).
/// Un filet aussi fin en dégradé ou en image de fond disparaît ou se floute dans un PDF.
fn ruling(style: &str) -> String {
    const W: u32 = 300;
    const H: u32 = 48;
    let rows = |step: u32, from: u32| -> String { (from..=H).step_by(step as usize).map(|y| format!("M0 {y}H{W}")).collect() };
    let cols = |step: u32, from: u32| -> String { (from..W).step_by(step as usize).map(|x| format!("M{x} 0V{H}")).collect() };
    let path = |d: String, color: &str, width: &str| format!(r##"<path d="{d}" stroke="{color}" stroke-width="{width}"/>"##);
    let body = match style {
        "grid" => path(rows(5, 5) + &cols(5, 5), "#cbd4cf", "0.12"),
        "slate" => path(rows(8, 8), "#b3beb8", "0.15"),
        "dotted" => format!(r##"<path d="{}" stroke="#8d9a93" stroke-width="0.42" stroke-linecap="round" stroke-dasharray="0 5" stroke-dashoffset="-3"/>"##, rows(5, 4)),
        "seyes" => [
            path(rows(2, 2), "#d6d3ef", "0.09"),
            path(cols(8, 4), "#bdb9e3", "0.12"),
            path(rows(8, 8), "#8f89cc", "0.16"),
            path(format!("M12 0V{H}"), "#e27f91", "0.24"),
        ]
        .concat(),
        _ => return String::new(),
    };
    format!(r##"<svg viewBox="0 0 {W} {H}" fill="none" aria-hidden="true">{body}</svg>"##)
}

fn render_print_subquestion(
    sq: &Value,
    label_txt: &str,
    base_dir: &str,
    root_prefix: &str,
    st: &PrintStudioState,
    is_main_cell: bool,
    lead_num: Option<usize>,
) -> String {
    let content = sq
        .get("content")
        .or_else(|| sq.get("question"))
        .or_else(|| sq.get("statement"))
        .or_else(|| sq.get("prompt"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let body_html = wrap_with_media(
        &sq["media"],
        &render_math(content),
        "default",
        "exercise",
        base_dir,
        root_prefix,
    );
    let pts_cell = sq
        .get("points")
        .and_then(Value::as_f64)
        .filter(|&f| f > 0.0 && st.show_points)
        .map(|f| format!(r##"<td class="print-pts-cell">{}</td>"##, fmt_points(f)))
        .unwrap_or_default();

    let hint = sq
        .get("hint")
        .or_else(|| sq.get("indication"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let extra_html = match st.mode.as_str() {
        "hints" => hint
            .map(|h| {
                format!(
                    r##"<div class="print-hint"><span class="print-hint__lbl">Indice</span>{}</div>"##,
                    render_math(h)
                )
            })
            .unwrap_or_default(),
        "worksheet" => format!(
            r##"<div class="print-answer-box" data-style="{}">{}</div>"##,
            esc_attr(&st.answer_style),
            ruling(&st.answer_style)
        ),
        _ => String::new(),
    };

    let cell_cls = if is_main_cell {
        "print-content-cell print-main-question-cell"
    } else {
        "print-content-cell"
    };
    let num_cls = if is_main_cell {
        "print-question-number"
    } else {
        "print-subquestion-label"
    };
    let cell_w_cls = if is_main_cell {
        "print-question-number-cell"
    } else {
        "print-subquestion-label-cell"
    };

    // Question sans énoncé propre : son numéro ouvre la première sous-question (« 1. a. … »).
    let (cell_w_cls, label_html) = match lead_num {
        Some(n) => (
            "print-lead-label-cell",
            format!(r##"<span class="print-question-number">{n}.</span><span class="{num_cls}">{}</span>"##, esc(label_txt)),
        ),
        None => (cell_w_cls, format!(r##"<span class="{num_cls}">{}</span>"##, esc(label_txt))),
    };
    format!(
        r##"<table class="print-question-table"><tbody><tr>
          <td class="{cell_w_cls}">{label_html}</td>
          <td class="{cell_cls}"><div class="print-content">{body_html}</div></td>{pts_cell}
        </tr></tbody></table>{extra_html}"##,
    )
}

fn render_print_exercise_block(
    entry: &PrintExerciseEntry,
    root_prefix: &str,
    st: &PrintStudioState,
    doc_title: &str,
) -> String {
    let badge_num = entry.num;
    let Some(ref ex) = entry.doc else {
        return format!(
            r##"<article class="print-exercise">
              <div class="print-exercise-banner">
                <span class="print-exercise-badge"><span class="print-badge-lbl">Exercice</span><span class="print-badge-num">{badge_num}</span></span>
              </div>
              <div class="print-empty-state">Chargement de l’exercice {badge_num}…</div>
            </article>"##
        );
    };

    let base_dir = dir_of_path(&entry.path);
    let pts_tag = ex["points"]
        .as_f64()
        .filter(|&p| p > 0.0 && st.show_points)
        .map(|p| format!(r##"<span class="print-exercise-pts">{}</span>"##, esc(&fmt_points(p))))
        .unwrap_or_default();
    let subject = if st.show_titles { entry_subject(entry, doc_title) } else { None };
    let title_tag = subject
        .map(|t| format!(r##"<h2 class="print-exercise-title">{}</h2>"##, render_inline_title(&t)))
        .unwrap_or_default();
    // Le thème n'apporte rien dans une série de chapitre : il n'est donné que pour une épreuve.
    let theme_tag = ex["theme"]
        .as_str()
        .filter(|t| !t.is_empty() && st.source_kind == "exam" && title_tag.is_empty())
        .map(|t| format!(r##"<span class="print-exercise-theme">{}</span>"##, esc(&crate::views::exercise::humanize_theme(t))))
        .unwrap_or_default();

    let ctx_raw = ex["context"].as_str().unwrap_or("");
    let ctx_media = &ex["media"];
    let stmt_html = if !ctx_raw.trim().is_empty() || !ctx_media.is_null() {
        let inner = if !ctx_raw.trim().is_empty() {
            render_math(ctx_raw)
        } else {
            String::new()
        };
        format!(
            r##"<div class="print-statement"><div class="print-statement-content">{}</div></div>"##,
            wrap_with_media(ctx_media, &inner, "default", "exercise", &base_dir, root_prefix)
        )
    } else {
        String::new()
    };

    let qs = ex["questions"].as_array().map(Vec::as_slice).unwrap_or_default();
    let partie_total = qs
        .iter()
        .filter(|q| matches!(q.get("type").and_then(Value::as_str), Some("header" | "partie")))
        .count();

    let mut q_list_html = String::new();
    let mut q_num = 0usize;
    let mut part_idx = 0usize;

    for (idx, p) in qs.iter().enumerate() {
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
                let p_title = match raw_title {
                    Some(t) => render_inline_title(t),
                    None => format!("Partie {}", roman_part(part_idx)),
                };
                let p_content = match raw_content {
                    Some(c) => format!(
                        r##"<div class="print-part-content">{}</div>"##,
                        wrap_with_media(&p["media"], &render_math(c), "default", "exercise", &base_dir, root_prefix)
                    ),
                    None => String::new(),
                };
                q_list_html.push_str(&format!(
                    r##"<div class="print-part-header">
                      <div class="print-part-row">
                        <span class="print-part-line"></span>
                        <h3 class="print-part-title">{p_title}</h3>
                        <span class="print-part-line"></span>
                      </div>
                      {p_content}
                    </div>"##
                ));
            }
            if part_idx > 1 && crate::views::exercise::should_reset_qnum_for_part(qs, idx) {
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
            if !text_raw.trim().is_empty() || !p["media"].is_null() {
                let inner = if !text_raw.trim().is_empty() {
                    render_math(text_raw)
                } else {
                    String::new()
                };
                q_list_html.push_str(&format!(
                    r##"<div class="print-text-block">{}</div>"##,
                    wrap_with_media(&p["media"], &inner, "default", "exercise", &base_dir, root_prefix)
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
            .and_then(Value::as_array)
            .filter(|a| !a.is_empty());

        if let Some(sub_qs) = sub {
            let heading = p
                .get("title")
                .or_else(|| p.get("part"))
                .or_else(|| p.get("label"))
                .or_else(|| p.get("content"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let has_head = heading.is_some() || !p["media"].is_null();
            let head_html = if has_head {
                let txt = heading.map(render_math).unwrap_or_default();
                let body = wrap_with_media(&p["media"], &txt, "default", "exercise", &base_dir, root_prefix);
                format!(
                    r##"<table class="print-question-table"><tbody><tr>
                      <td class="print-question-number-cell"><span class="print-question-number">{q_num}.</span></td>
                      <td class="print-content-cell print-main-question-cell"><div class="print-content">{body}</div></td>
                    </tr></tbody></table>"##
                )
            } else {
                String::new()
            };

            let mut sub_html = String::new();
            for (qi, sq) in sub_qs.iter().enumerate() {
                let ltr = ((b'a' + (qi % 26) as u8) as char).to_string();
                let lead = (!has_head && qi == 0).then_some(q_num);
                let item = render_print_subquestion(
                    sq,
                    &format!("{ltr}."),
                    &base_dir,
                    root_prefix,
                    st,
                    false,
                    lead,
                );
                let cls = if lead.is_some() { "print-subquestion-item is-lead" } else { "print-subquestion-item" };
                sub_html.push_str(&format!(r##"<div class="{cls}">{item}</div>"##));
            }
            q_list_html.push_str(&format!(
                r##"<div class="print-question-block">{head_html}<div class="print-subquestions">{sub_html}</div></div>"##
            ));
        } else {
            let row = render_print_subquestion(
                p,
                &format!("{q_num}."),
                &base_dir,
                root_prefix,
                st,
                true,
                None,
            );
            q_list_html.push_str(&format!(r##"<div class="print-question-block">{row}</div>"##));
        }
    }

    format!(
        r##"<article class="print-exercise">
          <div class="print-exercise-banner">
            <span class="print-exercise-badge"><span class="print-badge-lbl">Exercice</span><span class="print-badge-num">{badge_num}</span></span>
            {title_tag}
            <span class="print-exercise-rule"></span>
            {theme_tag}
            {pts_tag}
          </div>
          {stmt_html}
          <div class="print-question-list">{q_list_html}</div>
        </article>"##,
    )
}

/// Mentions de la feuille : durée, coefficient, date et barème des exercices retenus.
fn sheet_details(ctx: &PrintContext, st: &PrintStudioState, total: f64) -> String {
    let mut details: Vec<String> = ctx.details.clone();
    let duration = st.duration.trim();
    if !duration.is_empty() {
        details.retain(|d| !d.starts_with("Durée"));
        details.insert(0, format!("Durée : {duration}"));
    }
    if st.show_points && total > 0.0 {
        details.push(format!("Barème : {}", fmt_points(total)));
    }
    let date = st.date.trim();
    if !date.is_empty() {
        details.push(date.to_string());
    } else if details.is_empty() && !ctx.year_label.is_empty() {
        details.push(ctx.year_label.clone());
    }
    details.iter().map(|d| esc(d)).collect::<Vec<_>>().join(r#"<span class="print-dot">·</span>"#)
}

/// En-tête de la feuille, seul élément (avec le pied de page) qui dépend des textes saisis.
pub fn render_print_header(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let (entries, _) = filter_print_entries(ctx, st);
    let total: f64 = entries.iter().filter_map(|e| e.doc.as_ref().and_then(|d| d["points"].as_f64())).sum();

    let student_row = if st.show_student_line || st.show_grade {
        let mut fields = String::new();
        if st.show_student_line {
            fields.push_str(r##"<span class="is-wide">Nom et prénom <i></i></span>"##);
            if st.class_name.trim().is_empty() {
                fields.push_str(r##"<span>Classe <i></i></span>"##);
            }
            if st.date.trim().is_empty() {
                fields.push_str(r##"<span>Date <i></i></span>"##);
            }
        }
        let grade = if st.show_grade {
            let out_of = if st.show_points && total > 0.0 { fmt_points(total) } else { "20".into() };
            let out_of = out_of.split(' ').next().unwrap_or("20").to_string();
            format!(r##"<div class="print-grade"><small>Note</small><b>/ {out_of}</b></div>"##)
        } else {
            String::new()
        };
        format!(r##"<div class="print-student"><div class="print-student-cartouche">{fields}</div>{grade}</div>"##)
    } else {
        String::new()
    };

    if st.header_style == "none" {
        return if student_row.is_empty() {
            String::new()
        } else {
            format!(r##"<header class="print-sheet-header" data-style="none">{student_row}</header>"##)
        };
    }

    let or = |val: &str, default: &str| {
        let v = val.trim();
        esc(if v.is_empty() { default } else { v })
    };
    let brand = or(&st.school, "Mathix");
    let caption = or(&st.teacher, "Mathématiques");
    let class_label = if st.class_name.trim().is_empty() {
        ordinal_html(&tidy_class(&ctx.class_label))
    } else {
        ordinal_html(&tidy_class(st.class_name.trim()))
    };
    let title = render_inline_title(if st.title.trim().is_empty() { &ctx.doc_title } else { st.title.trim() });
    let kicker = match st.mode.as_str() {
        "hints" => "Énoncé et indices",
        "worksheet" => "Feuille de rédaction",
        _ if ctx.header_kicker.starts_with("Épreuve") => "Sujet",
        _ if st.header_style == "official" => "Épreuve de mathématiques",
        _ if ctx.can_scope_all || st.source_kind == "exercise" => "Série d’exercices",
        _ => "Exercice",
    };
    let details = sheet_details(ctx, st, total);
    let note = if st.note.trim().is_empty() {
        String::new()
    } else {
        format!(r##"<p class="print-note">{}</p>"##, render_inline_title(st.note.trim()))
    };

    let origin = format!(r##"<div class="print-origin"><p class="print-brand">{brand}</p><p class="print-brand-caption">{caption}</p></div>"##);
    let meta = format!(r##"<div class="print-meta-block"><p class="print-class-label">{class_label}</p><p class="print-year-label">{details}</p></div>"##);
    let heading = format!(r##"<h1 class="print-title"><span class="print-title-kicker">{kicker}</span><span class="print-title-main">{title}</span></h1>"##);

    let body = match st.header_style.as_str() {
        "official" => format!(r##"<div class="print-frame">{origin}{heading}{meta}</div>"##),
        "plain" => format!(r##"<div class="print-sheet-topline">{heading}{meta}</div>"##),
        _ => format!(r##"<div class="print-sheet-topline">{origin}{meta}</div><div class="print-title-wrap">{heading}</div>"##),
    };
    let style = &st.header_style;
    format!(r##"<header class="print-sheet-header" data-style="{style}">{body}{student_row}{note}</header>"##)
}

/// Texte du pied de page (vide s'il est masqué).
pub fn footer_text(ctx: &PrintContext, st: &PrintStudioState) -> String {
    if !st.show_footer {
        return String::new();
    }
    let own = st.footer.trim();
    if !own.is_empty() {
        return own.to_string();
    }
    let or = |val: &str, default: &str| if val.trim().is_empty() { default.to_string() } else { val.trim().to_string() };
    format!(
        "{} · {} — {}",
        or(&st.school, "Mathix"),
        tidy_class(&or(&st.class_name, &ctx.class_label)),
        or(&st.title, &math_engine::analyze::plain_title(&ctx.doc_title)),
    )
}

/// La feuille `.print-surface`, identique dans l'aperçu et dans le document envoyé à l'imprimante.
pub fn render_print_surface(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let (entries, _range) = filter_print_entries(ctx, st);
    let font_family = if st.font == "sans" {
        r#""Plus Jakarta Sans", system-ui, -apple-system, sans-serif"#
    } else {
        r#""Newsreader", "Times New Roman", Georgia, serif"#
    };

    let exercises: String =
        entries.iter().map(|e| render_print_exercise_block(e, &ctx.root_prefix, st, &ctx.doc_title)).collect();
    // Tant que cette empreinte ne change pas, le navigateur garde les exercices déjà
    // composés : seuls l'en-tête et les mesures de la feuille sont refaits.
    let mut key = DefaultHasher::new();
    exercises.hash(&mut key);

    let flag = |on: bool| if on { "1" } else { "0" };
    format!(
        r##"<div class="print-surface" lang="fr" dir="ltr" data-font="{font}" data-columns="{cols}" data-rule="{rule}" data-break="{brk}" data-keep="{keep}" data-num="{num}" data-space="{space}" style="--print-font-family:{ff};--print-font-size:{fs}pt;--print-line-height:{lh:.2};--print-accent:{accent};--print-answer-height:{ah}mm">
          <div class="print-document">
            <div class="print-head">{header}</div>
            <div class="print-exercises" data-key="{key:x}">{exercises}</div>
          </div>
        </div>"##,
        font = st.font,
        cols = st.columns,
        rule = flag(st.column_rule),
        brk = flag(st.page_break_per_ex && entries.len() > 1),
        keep = flag(st.keep_together),
        num = st.number_style,
        space = st.line_spacing,
        ff = esc_attr(font_family),
        fs = st.font_size,
        lh = st.line_height(),
        accent = st.accent_css(),
        ah = st.answer_height_mm(),
        header = render_print_header(ctx, st),
        key = key.finish(),
    )
}

/// Document envoyé à l'impression : la feuille et ses règles `@page`
/// (pied de page courant et numérotation « n / N » gérés par le moteur du navigateur).
pub fn render_print_job(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let s = st.sheet();
    let left = css_string(&footer_text(ctx, st));
    let numbers = if st.show_page_numbers { r#"counter(page) " / " counter(pages)"# } else { r#""""# };
    format!(
        r##"<style>@page {{ size: {size}; margin: {top}mm {side}mm {bottom}mm;
  @bottom-left {{ content: "{left}"; font: 500 7.4pt/1.2 "Plus Jakarta Sans", system-ui, sans-serif; color: #5b6761; vertical-align: top; padding-top: 4mm; }}
  @bottom-right {{ content: {numbers}; font: 600 7.6pt/1.2 "Plus Jakarta Sans", system-ui, sans-serif; color: #3c4742; font-variant-numeric: tabular-nums; vertical-align: top; padding-top: 4mm; }}
}}</style>{surface}"##,
        size = st.css_page_size(),
        top = s.top,
        side = s.side,
        bottom = s.bottom,
        surface = render_print_surface(ctx, st),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{data_action, Action};
    use crate::views::print_dialog::render_print_modal_html;
    use serde_json::json;

    fn sample_context() -> PrintContext {
        PrintContext {
            header_kicker: "Analyse · Série guidée".into(),
            doc_title: "Limites et continuité".into(),
            class_label: "2e Bac Sc. Math".into(),
            year_label: "2025 – 2026".into(),
            scope_all_label: "Toute la série (2)".into(),
            can_scope_all: true,
            missing_count: 0,
            root_prefix: "".into(),
            details: vec!["Durée : 3 h".into()],
            entries: vec![
                PrintExerciseEntry {
                    num: 3,
                    title: Some("Étude de fonction".into()),
                    path: "data/c/ch/ex3.json".into(),
                    doc: Some(json!({
                        "id": "ex3",
                        "number": 3,
                        "points": 4,
                        "theme": "analyse",
                        "context": "Soit $f(x) = x^2$.",
                        "questions": [
                            {
                                "id": "q1",
                                "content": "Limites aux bornes",
                                "subQuestions": [
                                    {
                                        "id": "sq1",
                                        "content": "Calculer $\\lim_{x\\to +\\infty} f(x)$.",
                                        "hint": "Comparer à $x$.",
                                        "points": 1.5,
                                        "correction": "On a $\\lim f(x) = +\\infty$."
                                    }
                                ]
                            },
                            {
                                "id": "q2",
                                "content": "Tracer $\\mathcal{C}_f$.",
                                "correction": "Parabole."
                            }
                        ]
                    })),
                },
            ],
        }
    }

    #[test]
    fn renders_dotted_numbering_and_modes_in_a4_surface() {
        let ctx = sample_context();
        let mut st = PrintStudioState::default();

        let stmt_html = render_print_surface(&ctx, &st);
        assert!(stmt_html.contains(r#"<span class="print-badge-lbl">Exercice</span><span class="print-badge-num">3</span>"#));
        assert!(stmt_html.contains(r#"<span class="print-question-number">1.</span>"#));
        assert!(stmt_html.contains(r#"<span class="print-subquestion-label">a.</span>"#));
        assert!(stmt_html.contains(r#"<span class="print-question-number">2.</span>"#));
        assert!(!stmt_html.contains("print-correction"));
        assert!(!stmt_html.contains("print-answer-box"));

        st.apply_option("mode", "full", None);
        assert_eq!(st.mode, "statement", "le mode « corrigé » n'existe plus");

        st.apply_preset("seyes");
        assert_eq!(st.mode, "worksheet");
        assert_eq!(st.answer_style, "seyes");
        let work_html = render_print_surface(&ctx, &st);
        assert!(work_html.contains(r#"class="print-answer-box" data-style="seyes"><svg"#));
        st.apply_option("answerStyle", "blank", None);
        assert!(render_print_surface(&ctx, &st).contains(r#"data-style="blank"></div>"#));
    }

    #[test]
    fn modal_contains_preview_and_controls() {
        let ctx = sample_context();
        let st = PrintStudioState::default();
        let modal = render_print_modal_html(&ctx, &st);
        assert!(modal.contains(r#"<h2 class="st-print-modal__title">Imprimer</h2>"#));
        assert!(modal.contains(r#"data-opt="showPoints""#));
        assert!(modal.contains("data-pv-pages"));
        assert!(modal.contains(&data_action(Action::PrintConfirm)));
        assert!(modal.contains(&data_action(Action::PrintPreset)));
        assert!(modal.contains("Toute la série (2)"));
    }

    #[test]
    fn points_toggle_and_print_job_page_rules() {
        let ctx = sample_context();
        let mut st = PrintStudioState::default();
        let html = render_print_surface(&ctx, &st);
        assert!(html.contains(r#"<td class="print-pts-cell">1,5 pt</td>"#), "{html}");
        assert!(html.contains(r#"<span class="print-exercise-pts">4 pts</span>"#));
        assert!(html.contains("Durée : 3 h"));
        assert!(html.contains("Barème : 4 pts"));
        assert!(html.contains("Mathix"));
        assert!(!html.contains("MATHIX"));

        st.apply_option("showPoints", "", Some(false));
        let html = render_print_surface(&ctx, &st);
        assert!(!html.contains("print-pts-cell"));
        assert!(!html.contains("print-exercise-pts"));
        assert!(!html.contains("Barème"));

        st.apply_option("mode", "hints", None);
        let html = render_print_surface(&ctx, &st);
        assert!(html.contains(r#"<span class="print-hint__lbl">Indice</span>"#));

        let job = render_print_job(&ctx, &st);
        assert!(job.starts_with("<style>@page"));
        assert!(job.contains(r#"counter(page) " / " counter(pages)"#));
        assert!(job.contains("Mathix · 2e Bac Sc. Math — Limites et continuité"));
        assert_eq!(css_string(r#"a"b\c"#), r#"a\"b\\c"#);
    }

    #[test]
    fn parses_and_filters_exercise_ranges_cleanly() {
        let avail = vec![1, 2, 3, 4, 5, 6, 7];
        let empty = parse_exercise_range("  ", &avail);
        assert!(!empty.active);
        assert_eq!(empty.selected, avail);

        let parsed = parse_exercise_range("1, 3, 7 - 5 ; 2–3", &avail);
        assert!(parsed.active);
        assert_eq!(parsed.selected, vec![1, 2, 3, 5, 6, 7]);
        assert!(parsed.invalid_tokens.is_empty());

        let bad = parse_exercise_range("1, foo, 9", &avail);
        assert_eq!(bad.selected, vec![1]);
        assert_eq!(bad.invalid_tokens, vec!["foo".to_string()]);
        assert_eq!(bad.missing_nums, vec![9]);

        let mut ctx = sample_context();
        ctx.entries.push(PrintExerciseEntry {
            num: 5,
            title: Some("Suites".into()),
            path: "data/c/ch/ex5.json".into(),
            doc: Some(json!({ "id": "ex5", "number": 5, "points": 6, "questions": [] })),
        });
        let mut st = PrintStudioState::default();
        st.apply_option("scope", "all", None);
        st.apply_option("exerciseRange", "5", None);
        let html = render_print_surface(&ctx, &st);
        assert!(html.contains(r#"<span class="print-badge-num">5</span>"#));
        assert!(!html.contains(r#"<span class="print-badge-num">3</span>"#));
        assert!(html.contains("Barème : 6 pts"));
        let modal = render_print_modal_html(&ctx, &st);
        assert!(modal.contains(r#"data-opt="exerciseRange""#));
        assert!(modal.contains("1 sur 2 exercices"));
        assert!(modal.contains(r#"data-opt="exercise" data-val="3" aria-pressed="false""#));
        assert!(modal.contains(r#"data-opt="exercise" data-val="5" aria-pressed="true""#));
    }

    #[test]
    fn touching_a_number_rewrites_the_range() {
        let avail = [1, 2, 3, 4, 5, 6, 7];
        assert_eq!(toggle_exercise("", 4, &avail), "1-3, 5-7");
        assert_eq!(toggle_exercise("1-3, 5-7", 4, &avail), "", "tout est choisi");
        assert_eq!(toggle_exercise("1, 3", 4, &avail), "1, 3, 4");
        assert_eq!(toggle_exercise("3", 3, &avail), "3", "au moins un exercice reste");
        assert_eq!(toggle_exercise("2", 9, &avail), "2");
    }

    #[test]
    fn header_carries_the_teacher_texts_escaped() {
        let ctx = sample_context();
        let mut st = PrintStudioState::default();
        let html = render_print_header(&ctx, &st);
        assert!(html.contains("Mathix") && html.contains("Limites et continuité"));
        assert!(html.contains("2<sup>e</sup>&nbsp;Bac Sc. Math"), "{html}");
        for (opt, val) in [
            ("school", "Lycée <b>Ibn Sina</b>"), ("teacher", "Mme Alami"), ("title", "Devoir n° 2"),
            ("duration", "1 h 30"), ("date", "12 janvier 2027"), ("note", "Calculatrice autorisée"),
        ] {
            st.apply_option(opt, val, None);
        }
        st.apply_preset("test");
        let html = render_print_header(&ctx, &st);
        assert!(html.contains(r#"data-style="official""#));
        assert!(html.contains("Lycée &lt;b&gt;Ibn Sina&lt;/b&gt;") && !html.contains("<b>Ibn Sina"));
        for t in ["Mme Alami", "Devoir n° 2", "Durée : 1 h 30", "12 janvier 2027", "Calculatrice autorisée", "/ 4"] {
            assert!(html.contains(t), "manque : {t}");
        }
        assert!(!html.contains("Durée : 3 h"), "la durée saisie remplace celle de l'épreuve");
        assert!(!html.contains("Limites et continuité"));
        let job = render_print_job(&ctx, &st);
        assert!(job.contains("Lycée \\3c b>Ibn Sina"), "pas de balise dans la feuille de style : {}", &job[..400]);

        st.apply_option("headerStyle", "none", None);
        st.apply_option("showStudentLine", "", Some(false));
        st.apply_option("showGrade", "", Some(false));
        assert!(render_print_header(&ctx, &st).is_empty());
    }

    #[test]
    fn page_rules_follow_the_settings() {
        let ctx = sample_context();
        let mut st = PrintStudioState::default();
        st.apply_option("paper", "a5", None);
        st.apply_option("orientation", "landscape", None);
        st.apply_option("showPageNumbers", "", Some(false));
        st.apply_option("footer", "Bonne chance", None);
        let job = render_print_job(&ctx, &st);
        assert!(job.starts_with("<style>@page { size: A5 landscape;"), "{}", &job[..120]);
        assert!(job.contains(r#"content: "Bonne chance""#) && !job.contains("counter("));
        st.apply_option("showFooter", "", Some(false));
        assert!(!render_print_job(&ctx, &st).contains("Bonne chance"));
    }

    #[test]
    fn exercises_keep_their_key_when_only_the_look_changes() {
        let ctx = sample_context();
        let mut st = PrintStudioState::default();
        let key = |st: &PrintStudioState| {
            let html = render_print_surface(&ctx, st);
            html.split("data-key=\"").nth(1).unwrap().split('"').next().unwrap().to_string()
        };
        let k = key(&st);
        for (opt, val) in [("columns", "2"), ("fontSize", "12"), ("accent", "blue"), ("title", "X"), ("paper", "a5")] {
            st.apply_option(opt, val, None);
        }
        assert_eq!(key(&st), k);
        st.apply_option("mode", "hints", None);
        assert_ne!(key(&st), k);
    }

    #[test]
    fn exercise_subject_drops_what_the_sheet_title_already_says() {
        let subject = |t: &str| {
            entry_subject(&PrintExerciseEntry { num: 1, title: Some(t.into()), path: String::new(), doc: None }, "Les nombres complexes")
        };
        assert_eq!(subject("Nombres Complexes"), None);
        assert_eq!(subject("Calcul Intégral - Suites définies par une intégrale (Exercice 42)").as_deref(), Some("Suites définies par une intégrale"));
        assert_eq!(subject("Plan, sphère, droite").as_deref(), Some("Plan, sphère, droite"));
    }
}
