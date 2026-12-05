//! Advanced Rust A4 Print Engine & Interactive Print Studio Modal.
//! Shared between Student Exercises / Exams (`exo-print`) and Admin Studio (`studio-print`).

use serde_json::Value;

use crate::actions::{data_action, Action};
use crate::html::{dir_of_path, esc, esc_attr, icon};
use crate::math_html::{
    render_inline_title, render_math, render_structured_solution, wrap_with_media,
};

#[derive(Clone, Debug)]
pub struct PrintStudioState {
    pub open: bool,
    pub mobile_preview: bool,
    pub source_kind: String, // "exercise" | "exam" | "studio"
    pub scope: String,       // "current" | "all"
    pub mode: String,        // "statement" | "hints" | "full" | "worksheet"
    pub columns: u8,         // 1 | 2
    pub font: String,        // "serif" | "sans"
    pub font_size_pt: String, // "9.5" | "10.2" | "11.2"
    pub answer_style: String, // "grid" | "slate" | "seyes"
    pub show_header: bool,
    pub show_student_line: bool,
    pub page_break_per_ex: bool,
}

impl Default for PrintStudioState {
    fn default() -> Self {
        Self {
            open: false,
            mobile_preview: false,
            source_kind: "exercise".into(),
            scope: "current".into(),
            mode: "statement".into(),
            columns: 1,
            font: "serif".into(),
            font_size_pt: "10.2".into(),
            answer_style: "grid".into(),
            show_header: true,
            show_student_line: true,
            page_break_per_ex: false,
        }
    }
}

impl PrintStudioState {
    pub fn apply_option(&mut self, opt: &str, val: &str, checked: Option<bool>) {
        match opt {
            "scope" if matches!(val, "current" | "all") => self.scope = val.to_string(),
            "mode" if matches!(val, "statement" | "hints" | "full" | "worksheet") => {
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
            "teacher" => {
                self.mode = "full".into();
                self.columns = 1;
                self.font = "serif".into();
                self.font_size_pt = "10.2".into();
                self.show_header = true;
                self.show_student_line = false;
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
    let pts_html = sq
        .get("points")
        .and_then(|v| {
            v.as_f64()
                .filter(|&f| f > 0.0)
                .map(|f| {
                    if f.fract() == 0.0 {
                        format!(" ({} pt{})", f as i64, if f > 1.0 { "s" } else { "" })
                    } else {
                        format!(" ({f} pts)")
                    }
                })
        })
        .unwrap_or_default();

    let hint = sq
        .get("hint")
        .or_else(|| sq.get("indication"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let corr = sq
        .get("correction")
        .or_else(|| sq.get("solution"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let extra_html = match st.mode.as_str() {
        "hints" => hint
            .map(|h| {
                format!(
                    r##"<div class="print-correction print-hint-box"><strong>Indice :</strong> {}</div>"##,
                    render_math(h)
                )
            })
            .unwrap_or_default(),
        "full" => corr
            .map(|c| {
                format!(
                    r##"<div class="print-correction">{}</div>"##,
                    render_structured_solution(c)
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

    format!(
        r##"<table class="print-question-table"><tbody><tr>
          <td class="{cell_w_cls}"><span class="{num_cls}">{lbl}</span></td>
          <td class="{cell_cls}"><div class="print-content">{body_html}{pts_html}</div></td>
        </tr></tbody></table>{extra_html}"##,
        lbl = esc(label_txt),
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
        .filter(|&p| p > 0.0)
        .map(|p| {
            let txt = if p.fract() == 0.0 {
                format!("{} pts", p as i64)
            } else {
                format!("{p} pts")
            };
            format!(r##"<span class="print-exercise-pts">{}</span>"##, esc(&txt))
        })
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

    let qs = ex["questions"].as_array().cloned().unwrap_or_default();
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
            if part_idx > 1 {
                for next in qs.iter().skip(idx + 1) {
                    let t = next.get("type").and_then(Value::as_str).unwrap_or("");
                    if matches!(t, "header" | "partie" | "text") {
                        continue;
                    }
                    let id = next.get("id").and_then(Value::as_str).unwrap_or("").to_lowercase();
                    if matches!(id.as_str(), "r1" | "qa1" | "qb1" | "qc1" | "qd1") {
                        q_num = 0;
                    }
                    break;
                }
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
            let head_html = if heading.is_some() || !p["media"].is_null() {
                let txt = heading.map(render_math).unwrap_or_default();
                let body = wrap_with_media(&p["media"], &txt, "default", "exercise", &base_dir, root_prefix);
                format!(
                    r##"<table class="print-question-table"><tbody><tr>
                      <td class="print-question-number-cell"><span class="print-question-number">{q_num}.</span></td>
                      <td class="print-content-cell print-main-question-cell"><div class="print-content">{body}</div></td>
                    </tr></tbody></table>"##
                )
            } else {
                format!(
                    r##"<table class="print-question-table"><tbody><tr>
                      <td class="print-question-number-cell"><span class="print-question-number">{q_num}.</span></td>
                      <td class="print-content-cell"></td>
                    </tr></tbody></table>"##
                )
            };

            let mut sub_html = String::new();
            for (qi, sq) in sub_qs.iter().enumerate() {
                let ltr = ((b'a' + (qi % 26) as u8) as char).to_string();
                let item = render_print_subquestion(
                    sq,
                    &format!("{ltr}."),
                    &base_dir,
                    root_prefix,
                    st,
                    false,
                );
                sub_html.push_str(&format!(r##"<div class="print-subquestion-item">{item}</div>"##));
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
            );
            q_list_html.push_str(&format!(r##"<div class="print-question-block">{row}</div>"##));
        }
    }

    format!(
        r##"<article class="print-exercise" data-page-break="{pb_attr}">
          <div class="print-exercise-banner">
            <span class="print-exercise-badge"><span class="print-badge-lbl">EXERCICE</span><span class="print-badge-num">{badge_num}</span></span>
            {pts_tag}
          </div>
          {stmt_html}
          <div class="print-question-list">{q_list_html}</div>
        </article>"##,
    )
}

/// Renders the clean A4 `.print-surface` DOM used both inside the live preview and in `#prof-studio-print-job`.
pub fn render_print_surface(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let font_family = if st.font == "sans" {
        r#""Instrument Sans", system-ui, -apple-system, sans-serif"#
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
        format!(
            r##"<header class="print-sheet-header">
              <div class="print-sheet-topline">
                <div>
                  <p class="print-brand">MATHIX</p>
                  <p class="print-brand-caption">{kicker}</p>
                </div>
                <div class="print-meta-block">
                  <p class="print-class-label">{cls_lbl}</p>
                  <p class="print-year-label">{yr_lbl}</p>
                </div>
              </div>
              <div class="print-title-wrap">
                <div class="print-title-card" data-frame="double">
                  <h1 class="print-title">
                    <span class="print-title-kicker">{mode_kicker}</span>
                    {doc_title}
                  </h1>
                </div>
              </div>
              {student_row}
            </header>"##,
            kicker = esc(&ctx.header_kicker),
            cls_lbl = esc(&ctx.class_label),
            yr_lbl = esc(&ctx.year_label),
            mode_kicker = match st.mode.as_str() {
                "hints" => "ÉNONCÉ &amp; INDICES",
                "full" => "ÉNONCÉ &amp; CORRIGÉ",
                "worksheet" => "FEUILLE D’EXERCICES",
                _ => "SÉRIE D’EXERCICES",
            },
            doc_title = render_inline_title(&ctx.doc_title),
        )
    } else {
        String::new()
    };

    let mut ex_blocks = String::new();
    let count = ctx.entries.len();
    for (i, entry) in ctx.entries.iter().enumerate() {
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
        "full" => "Corrigé complet",
        "worksheet" => "Feuille de rédaction",
        _ => "Énoncé",
    };

    format!(
        r##"<div class="print-surface" data-font="{font_a}" data-columns="{cols}" style="--print-font-family:{ff};--print-font-size:{fs}pt;--print-line-height:{lh};--print-columns:{cols};--print-column-gap:8mm;--print-column-rule:{cr};--print-ink:#111827;--print-paper:#ffffff;--print-accent:#1e293b;--print-muted:#475569;--print-rule:#cbd5e1;--print-answer-height:22mm">
          <div class="print-document">
            {header_html}
            <div class="print-exercises">{ex_blocks}</div>
          </div>
          <footer class="print-sheet-footer">
            <p>Mathix · {cls_lbl} · {mode_label}</p>
            <p>Format A4 · {count} exercice{pl}</p>
          </footer>
        </div>"##,
        font_a = esc_attr(&st.font),
        cols = st.columns,
        ff = esc_attr(font_family),
        fs = esc_attr(&st.font_size_pt),
        lh = line_height,
        cr = col_rule,
        cls_lbl = esc(&ctx.class_label),
        pl = if count > 1 { "s" } else { "" },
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
    let count = ctx.entries.len();
    let mode_lbl = match st.mode.as_str() {
        "hints" => "Avec indices",
        "full" => "Corrigé complet",
        "worksheet" => "Feuille élève",
        _ => "Énoncé seul",
    };

    let scope_sec = if ctx.can_scope_all {
        format!(
            r##"<div class="st-pr-fld">
              <label>Portée</label>
              <div class="st-seg">
                {b_cur}
                {b_all}
              </div>
            </div>"##,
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
              <div class="st-seg">
                {g}
                {l}
                {s}
              </div>
            </div>"##,
            g = seg_btn("answerStyle", "grid", "Quadrillé", st.answer_style == "grid"),
            l = seg_btn("answerStyle", "slate", "Ligné", st.answer_style == "slate"),
            s = seg_btn("answerStyle", "seyes", "Seyès", st.answer_style == "seyes"),
        )
    } else {
        String::new()
    };

    let pb_toggle = if count > 1 {
        let act_opt = data_action(Action::PrintOpt);
        format!(
            r##"<label class="st-pr-toggle">
              <span>1 exercice par page</span>
              <input type="checkbox" {act_opt} data-opt="pageBreak"{chk} />
            </label>"##,
            chk = if st.page_break_per_ex { " checked" } else { "" },
        )
    } else {
        String::new()
    };

    let pv_caption = if ctx.missing_count > 0 && st.scope == "all" {
        format!(
            "Aperçu A4 · Chargement de {} exercice(s) restant(s)…",
            ctx.missing_count
        )
    } else {
        format!(
            "Aperçu A4 en direct · {} col. · {} pt",
            st.columns, st.font_size_pt
        )
    };

    format!(
        r##"<div class="st-print-modal__shell">
          <header class="st-print-modal__head">
            <div>
              <h2 class="st-print-modal__title">Atelier d’impression A4</h2>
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
                <div class="st-pv-holder" style="max-width:210mm">
                  <div class="st-pv-page print-preview" style="padding:12mm 13mm 16mm;border-radius:4px">
                    {preview_surface}
                  </div>
                </div>
              </div>
              <p class="st-pv-caption">{pv_caption}</p>
            </div>

            <aside class="st-print-modal__aside" aria-label="Paramètres d’impression">
              <div class="st-pr-presets">
                <div class="st-pr-presets__hd"><span>Modèles rapides</span></div>
                <div class="st-pr-presets__list">
                  <span class="st-pr-chip"><button type="button" {act_preset} data-preset="exam" aria-pressed="{p_exam}">Sujet A4</button></span>
                  <span class="st-pr-chip"><button type="button" {act_preset} data-preset="teacher" aria-pressed="{p_teach}">Sujet &amp; Corrigé</button></span>
                  <span class="st-pr-chip"><button type="button" {act_preset} data-preset="seyes" aria-pressed="{p_seyes}">Cahier Seyès</button></span>
                  <span class="st-pr-chip"><button type="button" {act_preset} data-preset="compact" aria-pressed="{p_comp}">2 col.</button></span>
                </div>
              </div>
              <details class="st-pr-sec" open>
                <summary>Contenu &amp; Pédagogie <span class="chev">{ico_chev}</span></summary>
                <div class="st-pr-sec__body">
                  {scope_sec}
                  <div class="st-pr-fld">
                    <label>Mode d’impression</label>
                    <div class="st-seg">
                      {m_stmt}
                      {m_hint}
                    </div>
                    <div class="st-seg">
                      {m_full}
                      {m_work}
                    </div>
                  </div>
                  {answer_sec}
                </div>
              </details>

              <details class="st-pr-sec" open>
                <summary>Mise en page A4 <span class="chev">{ico_chev}</span></summary>
                <div class="st-pr-sec__body">
                  <div class="st-pr-fld">
                    <label>Colonnes</label>
                    <div class="st-seg">
                      {c1}
                      {c2}
                    </div>
                  </div>
                  <div class="st-pr-fld">
                    <label>Typographie</label>
                    <div class="st-seg">
                      {f_ser}
                      {f_san}
                    </div>
                  </div>
                  <div class="st-pr-fld">
                    <label>Corps <em>{fs} pt</em></label>
                    <div class="st-seg">
                      {fs_s}
                      {fs_m}
                      {fs_l}
                    </div>
                  </div>
                </div>
              </details>

              <details class="st-pr-sec" open>
                <summary>En-tête &amp; Feuille <span class="chev">{ico_chev}</span></summary>
                <div class="st-pr-sec__body">
                  <label class="st-pr-toggle">
                    <span>Cartouche &amp; titre Mathix</span>
                    <input type="checkbox" {act_opt} data-opt="showHeader"{chk_hd} />
                  </label>
                  <label class="st-pr-toggle">
                    <span>Ligne Nom / Prénom / Date</span>
                    <input type="checkbox" {act_opt} data-opt="showStudentLine"{chk_st} />
                  </label>
                  {pb_toggle}
                </div>
              </details>
            </aside>
          </div>

          <footer class="st-print-modal__foot">
            <span class="body-muted" style="font-size:12px">A4 · {count} exercice{pl} · {mode_lbl}</span>
            <div class="st-print-modal__foot-right">
              <button type="button" class="btn" {act_close}>Annuler</button>
              <button type="button" class="btn primary" {act_confirm}>{ico_print} Imprimer / PDF</button>
            </div>
          </footer>
        </div>"##,
        act_pv = data_action(Action::PrintTogglePv),
        act_close = data_action(Action::PrintClose),
        act_preset = data_action(Action::PrintPreset),
        act_opt = data_action(Action::PrintOpt),
        act_confirm = data_action(Action::PrintConfirm),
        sub_e = esc(&ctx.doc_title),
        pv_btn_lbl = if st.mobile_preview { "Réglages" } else { "Aperçu A4" },
        mob_cls = if st.mobile_preview { " is-mob-pv" } else { "" },
        ico_chev = icon("chevron-down", 14, ""),
        p_exam = st.mode == "statement" && st.columns == 1 && st.show_student_line,
        p_teach = st.mode == "full" && st.columns == 1,
        p_seyes = st.mode == "worksheet" && st.answer_style == "seyes",
        p_comp = st.mode == "statement" && st.columns == 2,
        m_stmt = seg_btn("mode", "statement", "Énoncé", st.mode == "statement"),
        m_hint = seg_btn("mode", "hints", "Indices", st.mode == "hints"),
        m_full = seg_btn("mode", "full", "Corrigé", st.mode == "full"),
        m_work = seg_btn("mode", "worksheet", "Rédaction", st.mode == "worksheet"),
        c1 = seg_btn("columns", "1", "1 colonne", st.columns == 1),
        c2 = seg_btn("columns", "2", "2 colonnes", st.columns == 2),
        f_ser = seg_btn("font", "serif", "Académique", st.font == "serif"),
        f_san = seg_btn("font", "sans", "Moderne", st.font == "sans"),
        fs = esc(&st.font_size_pt),
        fs_s = seg_btn("fontSize", "9.5", "Compact", st.font_size_pt == "9.5"),
        fs_m = seg_btn("fontSize", "10.2", "Standard", st.font_size_pt == "10.2"),
        fs_l = seg_btn("fontSize", "11.2", "Confort", st.font_size_pt == "11.2"),
        chk_hd = if st.show_header { " checked" } else { "" },
        chk_st = if st.show_student_line { " checked" } else { "" },
        pl = if count > 1 { "s" } else { "" },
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
            entries: vec![
                PrintExerciseEntry {
                    num: 3,
                    title: Some("Étude de fonction".into()),
                    path: "data/c/ch/ex3.json".into(),
                    doc: Some(json!({
                        "id": "ex3",
                        "number": 3,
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
        let full_html = render_print_surface(&ctx, &st);
        assert!(full_html.contains("print-correction"));
        assert!(full_html.contains("Parabole."));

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
        assert!(modal.contains("Atelier d’impression A4"));
        assert!(modal.contains(&data_action(Action::PrintConfirm)));
        assert!(modal.contains(&data_action(Action::PrintPreset)));
        assert!(modal.contains("Toute la série (2)"));
    }
}
