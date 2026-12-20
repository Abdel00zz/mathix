//! Advanced Rust A4 Print Engine & Interactive Print Studio Modal.
//! Shared between Student Exercises / Exams (`exo-print`) and Admin Studio (`studio-print`).

use std::collections::HashSet;

use serde_json::Value;

use crate::actions::{data_action, Action};
use crate::html::{dir_of_path, esc, esc_attr, icon};
use crate::math_html::{
    render_inline_title, render_math, wrap_with_media,
};

#[derive(Clone, Debug)]
pub struct PrintStudioState {
    pub open: bool,
    pub mobile_preview: bool,
    pub source_kind: String,    // "exercise" | "exam" | "studio"
    pub scope: String,          // "current" | "all"
    pub exercise_range: String, // ex. "1, 3, 5-7" (vide = tous les exercices)
    pub mode: String,           // "statement" | "hints" | "worksheet"
    pub columns: u8,            // 1 | 2
    pub font: String,           // "serif" | "sans"
    pub font_size_pt: String,   // "9.5" | "10.2" | "11.2"
    pub answer_style: String,   // "grid" | "slate" | "seyes"
    pub show_header: bool,
    pub show_student_line: bool,
    pub page_break_per_ex: bool,
    pub show_points: bool,
}

impl Default for PrintStudioState {
    fn default() -> Self {
        Self {
            open: false,
            mobile_preview: false,
            source_kind: "exercise".into(),
            scope: "current".into(),
            exercise_range: String::new(),
            mode: "statement".into(),
            columns: 1,
            font: "serif".into(),
            font_size_pt: "10.2".into(),
            answer_style: "grid".into(),
            show_header: true,
            show_student_line: true,
            page_break_per_ex: false,
            show_points: true,
        }
    }
}

impl PrintStudioState {
    pub fn apply_option(&mut self, opt: &str, val: &str, checked: Option<bool>) {
        match opt {
            "scope" if matches!(val, "current" | "all") => self.scope = val.to_string(),
            "exerciseRange" => {
                self.exercise_range = val.chars().take(160).collect();
            }
            "mode" if matches!(val, "statement" | "hints" | "worksheet") => {
                self.mode = val.to_string();
            }
            "columns" => {
                self.columns = if val == "2" { 2 } else { 1 };
            }
            "font" if matches!(val, "serif" | "sans") => self.font = val.to_string(),
            "fontSize" if matches!(val, "9.5" | "10.2" | "11.2") => {
                self.font_size_pt = val.to_string();
            }
            "answerStyle" if matches!(val, "grid" | "slate" | "seyes") => {
                self.answer_style = val.to_string();
            }
            "showHeader" => {
                self.show_header = checked.unwrap_or(!self.show_header);
            }
            "showStudentLine" => {
                self.show_student_line = checked.unwrap_or(!self.show_student_line);
            }
            "pageBreak" => {
                self.page_break_per_ex = checked.unwrap_or(!self.page_break_per_ex);
            }
            "showPoints" => {
                self.show_points = checked.unwrap_or(!self.show_points);
            }
            _ => {}
        }
    }

    pub fn apply_preset(&mut self, preset: &str) {
        match preset {
            "exam" => {
                self.mode = "statement".into();
                self.columns = 1;
                self.font = "serif".into();
                self.font_size_pt = "10.2".into();
                self.show_header = true;
                self.show_student_line = true;
            }
            "seyes" => {
                self.mode = "worksheet".into();
                self.answer_style = "seyes".into();
                self.columns = 1;
                self.font = "serif".into();
                self.font_size_pt = "10.2".into();
                self.show_header = true;
                self.show_student_line = true;
            }
            "compact" => {
                self.mode = "statement".into();
                self.columns = 2;
                self.font = "sans".into();
                self.font_size_pt = "9.5".into();
                self.show_header = true;
                self.show_student_line = false;
            }
            _ => {}
        }
    }
}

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

fn filter_print_entries<'a>(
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
            r##"<div class="print-answer-box" data-style="{}"></div>"##,
            esc_attr(&st.answer_style)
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
    use_page_break: bool,
) -> String {
    let pb_attr = if use_page_break { "true" } else { "false" };
    let badge_num = format!("{:02}", entry.num);
    let Some(ref ex) = entry.doc else {
        return format!(
            r##"<article class="print-exercise" data-page-break="{pb_attr}">
              <div class="print-exercise-banner">
                <span class="print-exercise-badge"><span class="print-badge-lbl">EXERCICE</span><span class="print-badge-num">{badge_num}</span></span>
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
    // Le thème de l'exercice, discret, à droite du bandeau (utile pour les simulations et le mode thème).
    let theme_tag = ex["theme"]
        .as_str()
        .filter(|t| !t.is_empty())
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
        r##"<article class="print-exercise" data-page-break="{pb_attr}">
          <div class="print-exercise-banner">
            <span class="print-exercise-badge"><span class="print-badge-lbl">EXERCICE</span><span class="print-badge-num">{badge_num}</span></span>
            {pts_tag}
            {theme_tag}
          </div>
          {stmt_html}
          <div class="print-question-list">{q_list_html}</div>
        </article>"##,
    )
}

/// Renders the clean A4 `.print-surface` DOM used both inside the live preview and in `#prof-studio-print-job`.
pub fn render_print_surface(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let (visible_entries, _range) = filter_print_entries(ctx, st);
    let font_family = if st.font == "sans" {
        r#""Plus Jakarta Sans", system-ui, -apple-system, sans-serif"#
    } else {
        r#""Newsreader", "Times New Roman", Georgia, serif"#
    };
    let line_height = if st.columns == 2 { "1.46" } else { "1.56" };
    let col_rule = if st.columns == 2 {
        "0.45pt solid #cbd5e1"
    } else {
        "none"
    };

    let header_html = if st.show_header {
        let student_row = if st.show_student_line {
            r##"<div class="print-student-cartouche">
              <span>Nom &amp; Prénom : <i></i></span>
              <span>Classe : <i class="is-short"></i></span>
              <span>Date : <i class="is-short"></i></span>
            </div>"##
        } else {
            ""
        };
        // Durée, coefficient… et total du barème calculé sur les exercices retenus.
        let mut details: Vec<String> = ctx.details.clone();
        let total: f64 = visible_entries
            .iter()
            .filter_map(|e| e.doc.as_ref().and_then(|d| d["points"].as_f64()))
            .sum();
        if st.show_points && total > 0.0 {
            details.push(format!("Barème : {}", fmt_points(total)));
        }
        if details.is_empty() && !ctx.year_label.is_empty() {
            details.push(ctx.year_label.clone());
        }
        let details_html = details.iter().map(|d| esc(d)).collect::<Vec<_>>().join(r#"<span class="print-dot">·</span>"#);
        format!(
            r##"<header class="print-sheet-header">
              <div class="print-sheet-topline">
                <div>
                  <p class="print-brand">Mathix</p>
                  <p class="print-brand-caption">{kicker}</p>
                </div>
                <div class="print-meta-block">
                  <p class="print-class-label">{cls_lbl}</p>
                  <p class="print-year-label">{details_html}</p>
                </div>
              </div>
              <div class="print-title-wrap">
                <h1 class="print-title">
                  <span class="print-title-kicker">{mode_kicker}</span>
                  <span class="print-title-main">{doc_title}</span>
                </h1>
              </div>
              {student_row}
            </header>"##,
            kicker = esc(&ctx.header_kicker),
            cls_lbl = esc(&ctx.class_label),
            mode_kicker = match st.mode.as_str() {
                "hints" => "Énoncé &amp; indices",
                "worksheet" => "Feuille de rédaction",
                _ if ctx.header_kicker.starts_with("Épreuve") => "Sujet",
                _ => "Série d’exercices",
            },
            doc_title = render_inline_title(&ctx.doc_title),
        )
    } else {
        String::new()
    };

    let mut ex_blocks = String::new();
    let count = visible_entries.len();
    for (i, entry) in visible_entries.iter().enumerate() {
        let use_pb = st.page_break_per_ex && count > 1 && i + 1 < count;
        ex_blocks.push_str(&render_print_exercise_block(
            entry,
            &ctx.root_prefix,
            st,
            use_pb,
        ));
    }

    let mode_label = match st.mode.as_str() {
        "hints" => "Avec indices",
        "worksheet" => "Feuille de rédaction",
        _ => "Énoncé",
    };

    format!(
        r##"<div class="print-surface" lang="fr" data-font="{font_a}" data-columns="{cols}" data-pts="{pts_a}" style="--print-font-family:{ff};--print-font-size:{fs}pt;--print-line-height:{lh};--print-columns:{cols};--print-column-gap:8mm;--print-column-rule:{cr};--print-ink:#111827;--print-paper:#ffffff;--print-accent:#1e293b;--print-muted:#475569;--print-rule:#cbd5e1;--print-answer-height:22mm">
          <div class="print-document">
            {header_html}
            <div class="print-exercises">{ex_blocks}</div>
          </div>
          <footer class="print-sheet-footer">
            <p>Mathix · {cls_lbl} · {mode_label}</p>
            <p>Page 1 · {count} exercice{pl}</p>
          </footer>
        </div>"##,
        font_a = esc_attr(&st.font),
        pts_a = if st.show_points { "on" } else { "off" },
        cols = st.columns,
        ff = esc_attr(font_family),
        fs = esc_attr(&st.font_size_pt),
        lh = line_height,
        cr = col_rule,
        cls_lbl = esc(&ctx.class_label),
        pl = if count > 1 { "s" } else { "" },
    )
}

/// Marges de la page imprimée, partagées avec l'aperçu (en mm : haut, côtés, bas).
pub const PAGE_MARGIN_MM: (f64, f64, f64) = (14.0, 15.0, 17.0);

/// Document envoyé à l'impression : la surface A4 et ses règles `@page`
/// (pied de page courant et numérotation « n / N » gérés par le moteur du navigateur).
pub fn render_print_job(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let (top, side, bottom) = PAGE_MARGIN_MM;
    let left = css_string(&format!("Mathix · {} — {}", ctx.class_label, math_engine::analyze::plain_title(&ctx.doc_title)));
    format!(
        r##"<style>@page {{ size: A4 portrait; margin: {top}mm {side}mm {bottom}mm;
  @bottom-left {{ content: "{left}"; font: 500 7.4pt/1.2 "Plus Jakarta Sans", system-ui, sans-serif; color: #64748b; vertical-align: top; padding-top: 4mm; }}
  @bottom-right {{ content: counter(page) " / " counter(pages); font: 600 7.6pt/1.2 "Plus Jakarta Sans", system-ui, sans-serif; color: #475569; font-variant-numeric: tabular-nums; vertical-align: top; padding-top: 4mm; }}
}}</style>{surface}"##,
        surface = render_print_surface(ctx, st),
    )
}

fn seg_btn(opt: &str, val: &str, label: &str, active: bool) -> String {
    let act = data_action(Action::PrintOpt);
    format!(
        r##"<button type="button" {act} data-opt="{opt}" data-val="{val}" aria-pressed="{active}">{label}</button>"##
    )
}

pub fn render_print_modal_html(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let preview_surface = render_print_surface(ctx, st);
    let (visible_entries, range_info) = filter_print_entries(ctx, st);
    let total_count = ctx.entries.len();
    let count = visible_entries.len();
    let mode_lbl = match st.mode.as_str() {
        "hints" => "Avec indices",
        "worksheet" => "Feuille de rédaction",
        _ => "Énoncé seul",
    };
    let act_opt = data_action(Action::PrintOpt);
    let toggle = |opt: &str, label: &str, hint: &str, on: bool| -> String {
        format!(
            r##"<label class="st-pr-toggle">
              <span class="st-pr-toggle__txt"><span>{label}</span><small>{hint}</small></span>
              <input type="checkbox" role="switch" {act_opt} data-opt="{opt}"{chk} />
            </label>"##,
            chk = if on { " checked" } else { "" },
        )
    };

    let scope_sec = if ctx.can_scope_all {
        let range_fld = if st.scope == "all" && total_count > 1 {
            let has_err = range_info.active && (!range_info.invalid_tokens.is_empty() || count == 0);
            let hint_cls = if has_err {
                "st-pr-range-hint is-err"
            } else if range_info.active {
                "st-pr-range-hint is-ok"
            } else {
                "st-pr-range-hint"
            };
            let hint_txt = if !range_info.active {
                format!("Laisser vide pour les {total_count} exercices · ex. 1, 3, 5-7")
            } else if !range_info.invalid_tokens.is_empty() {
                let sample = range_info.invalid_tokens.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
                format!("Format invalide ({sample}) · ex. 1, 3, 5-7")
            } else if count == 0 {
                let min_n = ctx.entries.iter().map(|e| e.num).min().unwrap_or(1);
                let max_n = ctx.entries.iter().map(|e| e.num).max().unwrap_or(total_count as u64);
                format!("Aucun exercice trouvé (disponibles : {min_n}–{max_n})")
            } else if !range_info.missing_nums.is_empty() {
                let miss = range_info.missing_nums.iter().take(4).map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
                format!(
                    "{count} sélectionné{} · ignoré(s) : {miss}",
                    if count > 1 { "s" } else { "" }
                )
            } else {
                format!(
                    "{count} exercice{} sélectionné{} sur {total_count}",
                    if count > 1 { "s" } else { "" },
                    if count > 1 { "s" } else { "" },
                )
            };
            format!(
                r##"<div class="st-pr-fld st-pr-range-fld">
                  <label for="st-pr-range-inp">Exercices à imprimer</label>
                  <input id="st-pr-range-inp" type="text" class="st-pr-range-inp" {act_opt} data-opt="exerciseRange" value="{val}" placeholder="ex. 1, 3, 5-7" autocomplete="off" spellcheck="false" aria-invalid="{inv}" />
                  <p class="{hint_cls}">{hint_e}</p>
                </div>"##,
                val = esc_attr(&st.exercise_range),
                inv = if has_err { "true" } else { "false" },
                hint_e = esc(&hint_txt),
            )
        } else {
            String::new()
        };
        format!(
            r##"<div class="st-pr-fld">
              <label>Portée</label>
              <div class="st-seg">{b_cur}{b_all}</div>
            </div>{range_fld}"##,
            b_cur = seg_btn("scope", "current", "Cet exercice", st.scope == "current"),
            b_all = seg_btn("scope", "all", &esc(&ctx.scope_all_label), st.scope == "all"),
        )
    } else {
        String::new()
    };

    let answer_sec = if st.mode == "worksheet" {
        format!(
            r##"<div class="st-pr-fld">
              <label>Cadre de rédaction</label>
              <div class="st-seg">{g}{l}{s}</div>
            </div>"##,
            g = seg_btn("answerStyle", "grid", "Quadrillé", st.answer_style == "grid"),
            l = seg_btn("answerStyle", "slate", "Ligné", st.answer_style == "slate"),
            s = seg_btn("answerStyle", "seyes", "Seyès", st.answer_style == "seyes"),
        )
    } else {
        String::new()
    };

    let pb_toggle = if count > 1 {
        toggle("pageBreak", "Un exercice par page", "Saut de page après chaque exercice", st.page_break_per_ex)
    } else {
        String::new()
    };

    let sum_text = if range_info.active {
        format!(
            "{count} sur {total_count} exercice{} · {mode_lbl}",
            if total_count > 1 { "s" } else { "" }
        )
    } else {
        format!(
            "{count} exercice{} · {mode_lbl}",
            if count > 1 { "s" } else { "" }
        )
    };
    let confirm_disabled = if range_info.active && count == 0 { " disabled" } else { "" };

    let pv_caption = if ctx.missing_count > 0 && st.scope == "all" {
        format!("Chargement de {} exercice(s)…", ctx.missing_count)
    } else {
        "Mise en page…".to_string()
    };
    let (mt, ms, mb) = PAGE_MARGIN_MM;

    format!(
        r##"<div class="st-print-modal__shell">
          <header class="st-print-modal__head">
            <div class="st-print-modal__head-txt">
              <h2 class="st-print-modal__title">Imprimer</h2>
              <p class="st-print-modal__sub">{sub_e}</p>
            </div>
            <div class="st-print-modal__head-acts">
              <button type="button" class="btn sm st-print-modal__toggle-pv" {act_pv}>{pv_btn_lbl}</button>
              <button type="button" class="close-x" {act_close} aria-label="Fermer" title="Fermer">{ico_x}</button>
            </div>
          </header>

          <div class="st-print-modal__grid{mob_cls}">
            <div class="st-print-modal__preview">
              <div class="st-pv-viewport">
                <div class="st-pv-holder">
                  <div class="st-pv-page print-preview" data-mt="{mt}" data-mb="{mb}" style="padding:{mt}mm {ms}mm {mb}mm">
                    {preview_surface}
                  </div>
                </div>
              </div>
              <p class="st-pv-caption" aria-live="polite"><span data-pv-pages>{pv_caption}</span><span class="st-pv-caption__sep">·</span><span>A4 portrait · {cols} col. · {fs} pt</span></p>
            </div>

            <aside class="st-print-modal__aside" aria-label="Paramètres d’impression">
              <div class="st-pr-presets" role="group" aria-label="Modèles">
                <button type="button" class="st-pr-preset" {act_preset} data-preset="exam" aria-pressed="{p_exam}"><b>Sujet</b><small>Énoncé, 1 colonne</small></button>
                <button type="button" class="st-pr-preset" {act_preset} data-preset="seyes" aria-pressed="{p_seyes}"><b>Cahier</b><small>Cadres Seyès</small></button>
                <button type="button" class="st-pr-preset" {act_preset} data-preset="compact" aria-pressed="{p_comp}"><b>Compact</b><small>2 colonnes</small></button>
              </div>

              <section class="st-pr-sec">
                <h3 class="st-pr-sec__hd">Contenu</h3>
                <div class="st-pr-sec__body">
                  {scope_sec}
                  <div class="st-pr-fld">
                    <label>Version</label>
                    <div class="st-seg">{m_stmt}{m_hint}{m_work}</div>
                  </div>
                  {answer_sec}
                  {t_pts}
                </div>
              </section>

              <section class="st-pr-sec">
                <h3 class="st-pr-sec__hd">Mise en page</h3>
                <div class="st-pr-sec__body">
                  <div class="st-pr-fld">
                    <label>Colonnes</label>
                    <div class="st-seg">{c1}{c2}</div>
                  </div>
                  <div class="st-pr-fld">
                    <label>Police</label>
                    <div class="st-seg">{f_ser}{f_san}</div>
                  </div>
                  <div class="st-pr-fld">
                    <label>Taille du texte</label>
                    <div class="st-seg">{fs_s}{fs_m}{fs_l}</div>
                  </div>
                </div>
              </section>

              <section class="st-pr-sec">
                <h3 class="st-pr-sec__hd">Feuille</h3>
                <div class="st-pr-sec__body">
                  {t_hd}
                  {t_st}
                  {pb_toggle}
                </div>
              </section>
            </aside>
          </div>

          <footer class="st-print-modal__foot">
            <span class="st-print-modal__sum">{sum_text}</span>
            <div class="st-print-modal__foot-right">
              <button type="button" class="btn" {act_close}>Annuler</button>
              <button type="button" class="btn primary" {act_confirm}{confirm_disabled}>{ico_print} Imprimer ou PDF</button>
            </div>
          </footer>
        </div>"##,
        act_pv = data_action(Action::PrintTogglePv),
        act_close = data_action(Action::PrintClose),
        act_preset = data_action(Action::PrintPreset),
        act_confirm = data_action(Action::PrintConfirm),
        sub_e = esc(&math_engine::analyze::plain_title(&ctx.doc_title)),
        pv_btn_lbl = if st.mobile_preview { "Réglages" } else { "Aperçu" },
        mob_cls = if st.mobile_preview { " is-mob-pv" } else { "" },
        cols = st.columns,
        p_exam = st.mode == "statement" && st.columns == 1 && st.show_student_line,
        p_seyes = st.mode == "worksheet" && st.answer_style == "seyes",
        p_comp = st.mode == "statement" && st.columns == 2,
        m_stmt = seg_btn("mode", "statement", "Énoncé", st.mode == "statement"),
        m_hint = seg_btn("mode", "hints", "Indices", st.mode == "hints"),
        m_work = seg_btn("mode", "worksheet", "Rédaction", st.mode == "worksheet"),
        t_pts = toggle("showPoints", "Barème", "Points de chaque question", st.show_points),
        c1 = seg_btn("columns", "1", "Une", st.columns == 1),
        c2 = seg_btn("columns", "2", "Deux", st.columns == 2),
        f_ser = seg_btn("font", "serif", "Académique", st.font == "serif"),
        f_san = seg_btn("font", "sans", "Moderne", st.font == "sans"),
        fs = esc(&st.font_size_pt.replace('.', ",")),
        fs_s = seg_btn("fontSize", "9.5", "Compacte", st.font_size_pt == "9.5"),
        fs_m = seg_btn("fontSize", "10.2", "Standard", st.font_size_pt == "10.2"),
        fs_l = seg_btn("fontSize", "11.2", "Confort", st.font_size_pt == "11.2"),
        t_hd = toggle("showHeader", "En-tête", "Titre, classe et mentions de l’épreuve", st.show_header),
        t_st = toggle("showStudentLine", "Nom et date", "Ligne à remplir par l’élève", st.show_student_line),
        ico_x = icon("xmark", 18, ""),
        ico_print = icon("print", 16, ""),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert!(stmt_html.contains(r#"<span class="print-badge-lbl">EXERCICE</span><span class="print-badge-num">03</span>"#));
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
        assert!(work_html.contains(r#"class="print-answer-box" data-style="seyes""#));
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
        assert!(html.contains(r#"<span class="print-badge-num">05</span>"#));
        assert!(!html.contains(r#"<span class="print-badge-num">03</span>"#));
        assert!(html.contains("Barème : 6 pts"));
        let modal = render_print_modal_html(&ctx, &st);
        assert!(modal.contains(r#"data-opt="exerciseRange""#));
        assert!(modal.contains("1 sur 2 exercices"));
    }
}
