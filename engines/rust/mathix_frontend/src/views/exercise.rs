//! Exercise Detail & Exam/Olympiad Detail views (Cahier Seyès & Floating Switcher).

use std::cell::Cell;
use std::collections::BTreeSet;
use maud::{html, PreEscaped};
use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{dir_of_path, esc, esc_attr, fmt_clock, fmt_time, icon, render_difficulty_stars, render_timer_pill, url_encode};
use crate::math_html::{
    render_inline_title, render_math, wrap_with_media,
};
use crate::store::Store;

#[derive(Clone, Debug)]
pub struct ExerciseState {
    pub elapsed_sec: u64,
    /// Ouverture de la feuille ou de l'épreuve (ms) : identifie la séance d'épreuve.
    pub session_at: u64,
    pub timer_paused: bool,
    pub open_hints: BTreeSet<String>,
    pub active_exam_idx: usize,
    pub pending_eval_idx: usize,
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
            session_at: 0,
            timer_paused: false,
            open_hints: BTreeSet::new(),
            active_exam_idx: 0,
            pending_eval_idx: 0,
            grid_paper: false,
            show_pts: true,
            zoom: 100,
            all_hints: false,
            hints_seen: BTreeSet::new(),
            hints_all_used: false,
            series_last: Cell::new(None),
        }
    }
}

fn eval_label(code: &str) -> (&'static str, &'static str) {
    match code {
        "easy" => ("Facile", "ok"),
        "hard" => ("Difficile", "err"),
        _ => ("Moyen", "am"),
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
                    _ => "Moyen",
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

/// Vrai si l'`id` marque la première question d'une partie : lettres, éventuellement
/// « p2q », puis « 1 » (`r1`, `qb1`, `qII1`, `p2q1`, `p3q1`…), mais ni `q11` ni `q2-1`.
pub(crate) fn is_part_first_id(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    let Some(head) = id.strip_suffix('1') else { return false };
    let head = match head.strip_prefix('p') {
        Some(rest) if rest.starts_with(|c: char| c.is_ascii_digit()) => rest.trim_start_matches(|c: char| c.is_ascii_digit()),
        _ => head,
    };
    !head.is_empty() && head.chars().all(|c| c.is_ascii_lowercase())
}

/// La numérotation repart à 1 après une partie dont la première question a un `id`
/// de début de partie (voir [`is_part_first_id`]).
pub(crate) fn should_reset_qnum_for_part(questions: &[Value], part_list_idx: usize) -> bool {
    for next in questions.iter().skip(part_list_idx + 1) {
        let t = next.get("type").and_then(Value::as_str).unwrap_or("");
        if matches!(t, "header" | "partie" | "text") {
            continue;
        }
        return is_part_first_id(next.get("id").and_then(Value::as_str).unwrap_or(""));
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

/// Empreinte FNV-1a d'une série (chapitre, épreuve ou thème).
fn nav_key(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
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

/// Navigateur de série commun aux exercices d'un chapitre et aux exercices d'un
/// thème d'examen : `hrefs` donne le lien de chaque exercice de la série.
///
/// Le rail est un sélecteur : une rainure creusée, à la largeur de la série
/// (7 numéros au plus sur ordinateur, 5 sur téléphone), où les numéros gravés
/// défilent ; la bille de verre noire marque l'exercice courant et rejoint les
/// bords pour le premier et le dernier (jamais de vide). Chaque numéro porte son
/// rang (`--k`) : la profondeur de champ se calcule en CSS selon sa distance à la
/// bille. Doigt (glissé vertical ou horizontal), molette ou appui sur un numéro
/// (assets/js/wasm-host.js). Les flèches restent dans le balisage, masquées :
/// clavier (← →) et balayage de la feuille. Une série plus longue que la rainure
/// porte deux butées (« 1… », « …n ») qui disent jusqu'où elle va.
fn render_series_nav(
    hrefs: &[String],
    cur_idx: usize,
    done_flags: &[bool],
    nums: &[u64],
    is_ar: bool,
    prev_idx: Option<usize>,
) -> String {
    let n = hrefs.len();
    if n == 0 {
        return String::new();
    }
    let is_done = |k: usize| done_flags.get(k).copied().unwrap_or(false);
    let num_of = |k: usize| nums.get(k).copied().unwrap_or((k + 1) as u64);
    let ex_word = if is_ar { "تمرين" } else { "Exercice" };

    // Prochain exercice non validé, en partant du suivant et en revenant au début si besoin.
    let next_todo = (1..n).map(|d| (cur_idx + d) % n).find(|&k| !is_done(k));
    let hint = if is_done(cur_idx) || cur_idx + 1 >= n { next_todo } else { None };

    let mut groove = String::new();
    if n > 1 {
        let mut strip = String::new();
        for (k, href) in hrefs.iter().enumerate() {
            let is_cur = k == cur_idx;
            let mut cls = String::from("exo-rail__num");
            if is_cur {
                cls.push_str(" is-cur");
            } else if k.abs_diff(cur_idx) == 1 {
                cls.push_str(" is-near");
            }
            if is_done(k) {
                cls.push_str(" is-done");
            }
            if hint == Some(k) {
                cls.push_str(" is-next");
            }
            let state = match (is_done(k), is_cur, hint == Some(k)) {
                (true, _, _) => if is_ar { " · منجز" } else { " · validé" },
                (false, true, _) => if is_ar { " · الحالي" } else { " · en cours" },
                (false, false, true) => if is_ar { " · التالي للإنجاز" } else { " · à faire ensuite" },
                _ => "",
            };
            // Un seul arrêt de tabulation (le courant) : ← → parcourent la série.
            strip.push_str(&format!(
                r##"<a class="{cls}" href="{href}" style="--k:{k}" aria-label="{ex_word} {num:02}{state}"{cur} draggable="false">{num}</a>"##,
                href = esc_attr(href),
                num = num_of(k),
                cur = if is_cur { r#" aria-current="page""# } else { r#" tabindex="-1""# },
            ));
        }
        groove = format!(
            r##"<div class="exo-rail__groove"><div class="exo-rail__view"><div class="exo-rail__strip">{strip}</div></div><span class="exo-rail__ball" aria-hidden="true"><span class="exo-rail__ball-num">{cur}</span></span></div>"##,
            cur = num_of(cur_idx),
        );
    }

    let step = |k: Option<usize>, dir: &str, lbl: &str| -> String {
        match k.and_then(|k| hrefs.get(k).map(|h| (k, h))) {
            Some((k, href)) => format!(
                r##"<a class="exo-rail__step" href="{href}" aria-label="{lbl} · {ex_word} {num:02}" data-swipe="{dir}" tabindex="-1"></a>"##,
                href = esc_attr(href),
                num = num_of(k),
            ),
            None => String::new(),
        }
    };
    let (lbl_prev, lbl_next) = if is_ar { ("السابق", "التالي") } else { ("Précédent", "Suivant") };
    let steps = if n > 1 {
        format!("{}{}", step(cur_idx.checked_sub(1), "prev", lbl_prev), step(Some(cur_idx + 1).filter(|&k| k < n), "next", lbl_next))
    } else {
        String::new()
    };

    // Série plus longue que la rainure (4 numéros visibles au minimum) : deux
    // butées gravées hors de la rainure, « 1… » et « …26 », disent que la série
    // continue et jusqu'où, et mènent d'un appui au premier ou au dernier exercice.
    // Le CSS les montre seulement du côté où des numéros sont cachés.
    let caps = |side: &str| -> String {
        if n <= 4 {
            return String::new();
        }
        let (k, lbl) = match (side, is_ar) {
            ("start", false) => (0, "Premier"),
            ("start", true) => (0, "الأول"),
            (_, false) => (n - 1, "Dernier"),
            (_, true) => (n - 1, "الأخير"),
        };
        let num = format!(r#"<span class="exo-rail__cap-num">{}</span>"#, num_of(k));
        let dots = r#"<span class="exo-rail__cap-dots" aria-hidden="true">…</span>"#;
        let body = if side == "start" { format!("{num}{dots}") } else { format!("{dots}{num}") };
        format!(
            r##"<a class="exo-rail__cap{done}" data-side="{side}" href="{href}" aria-label="{lbl} · {ex_word} {num:02}" tabindex="-1" draggable="false">{body}</a>"##,
            done = if is_done(k) { " is-done" } else { "" },
            href = esc_attr(&hrefs[k]),
            num = num_of(k),
        )
    };

    // Position dans la série, dite au lecteur d'écran (pas de compteur affiché).
    let nav_lbl = if is_ar {
        format!("التنقل في السلسلة · {ex_word} {} من {n}", cur_idx + 1)
    } else {
        format!("Navigation dans la série · {ex_word} {} sur {n}", cur_idx + 1)
    };
    // Sens du déplacement : la bille part de l'exercice quitté.
    let dir = match prev_idx {
        Some(p) if p < cur_idx => "next",
        Some(_) => "prev",
        None => "none",
    };
    format!(
        r##"<nav class="exo-rail no-print" aria-label="{nav_lbl}" data-dir="{dir}" style="--n:{n};--i:{cur_idx};--from:{from}">{steps}{cap_start}{groove}{cap_end}</nav>"##,
        from = prev_idx.filter(|&p| p < n).unwrap_or(cur_idx),
        cap_start = caps("start"),
        cap_end = caps("end"),
    )
}

/// Statut du pied de feuille (exercice, épreuve) : « Validé (Moyen) en 12:04. ».
fn foot_status(ev_code: Option<&str>, dur: u64, is_ar: bool) -> String {
    match ev_code {
        Some(code) => {
            let lbl = if is_ar {
                match code {
                    "easy" => "سهل",
                    "hard" => "صعب",
                    _ => "متوسط",
                }
            } else {
                eval_label(code).0
            };
            match (dur > 0, is_ar) {
                (true, true) => format!("تم التحقق ({lbl}) في {}.", fmt_time(dur)),
                (true, false) => format!("Validé ({lbl}) en {}.", fmt_time(dur)),
                (false, true) => format!("تم التحقق ({lbl})."),
                (false, false) => format!("Validé ({lbl})."),
            }
        }
        None if is_ar => "قم بالتحقق لحفظ تقدمك.".into(),
        None => "Validez pour enregistrer votre progression.".into(),
    }
}

/// Pied de validation, identique pour un exercice et pour une épreuve.
fn render_foot(status: &str, eval_idx: &str, ev_code: Option<&str>, is_ar: bool) -> String {
    format!(
        r##"<footer class="exo-foot no-print">
              <span class="exo-foot-status ar-auto">{status}</span>
              <div class="exo-foot-acts">
                <button type="button" class="exo-val" id="ex-validate" {act} data-eval-idx="{eval_idx}" aria-pressed="{done}">{lbl}</button>
              </div>
            </footer>"##,
        act = data_action(Action::ExoOpenEval),
        done = ev_code.is_some(),
        lbl = match (ev_code, eval_idx, is_ar) {
            (None, "all", true) => "تأكيد الامتحان".into(),
            (None, "all", false) => "Valider l’épreuve".into(),
            _ => validate_label(ev_code, is_ar),
        },
    )
}

/// Feuille d'un exercice (en-tête « Exercice 01 », barème, difficulté, énoncé, questions).
#[allow(clippy::too_many_arguments)]
fn render_sheet(i: usize, ex: &Value, ex_num: u64, done: bool, diff_html: &str, parts_html: &str, ctx_html: &str, heading: &str, is_ar: bool) -> String {
    let pts_html = ex["points"]
        .as_f64()
        .filter(|&p| p > 0.0)
        .map(|p| format!(r##"<span class="exo-pts-tag">{} pts</span>"##, p.to_string().replace('.', ",")))
        .unwrap_or_default();
    // `.ar-auto` annule capitales et espacement : à réserver à l'arabe.
    let (badge, badge_cls) = if is_ar { ("تمرين", "exo-badge-label ar-auto") } else { ("Exercice", "exo-badge-label") };
    format!(
        r##"<section class="exo-sheet{done_cls}" id="exo-sheet-{i}" data-i="{i}">
              <header class="exo-sheet-head">
                <div class="exo-sheet-head__l">
                  <{heading} class="exo-title-badge" tabindex="-1">
                    <span class="{badge_cls}">{badge}</span>
                    <span class="exo-badge-num">{ex_num:02}</span>
                  </{heading}>
                  <div class="exo-sheet-meta">{pts_html}</div>
                </div>
                <div class="exo-sheet-head__r">{diff_html}</div>
              </header>
              {ctx_html}
              <ol class="exo-parts">{parts_html}</ol>
            </section>"##,
        done_cls = if done { " done" } else { "" },
    )
}

/// Énoncé commun (texte + figure) d'un exercice.
fn render_context(ex: &Value, base_dir: &str, root_prefix: &str) -> String {
    let raw = ex["context"].as_str().unwrap_or("");
    let media = &ex["media"];
    if raw.trim().is_empty() && media.is_null() {
        return String::new();
    }
    let inner = if raw.trim().is_empty() { String::new() } else { render_math(raw) };
    format!(r##"<div class="exo-stmt">{}</div>"##, wrap_with_media(media, &inner, "default", "exercise", base_dir, root_prefix))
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
    let exercises = manifest["exercises"].as_array().map(Vec::as_slice).unwrap_or_default();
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
    let ico_back = icon("arrow-left", 17, "ico-back");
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
    let all_ex = manifest["exercises"].as_array().map(Vec::as_slice).unwrap_or_default();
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
    let hrefs: Vec<String> = all_ex
        .iter()
        .map(|it| format!("#/eleve/{class_id}/exercices/{chapter_id}?ex={}", url_encode(it["path"].as_str().unwrap_or(""))))
        .collect();
    let rail_html = render_series_nav(&hrefs, cur_idx, &done_flags, &item_nums, is_ar, prev_idx);

    let outline = json_engine::exercise::op_exercise_outline(exercise, &json!({ "path": ex_path }));
    let diff_html = render_difficulty_stars(
        exercise["difficulty"].as_str(),
        outline["difficultyStars"].as_u64(),
        outline["difficultyLabel"].as_str(),
    );
    let base_dir = dir_of_path(ex_path);
    let ctx_html = render_context(exercise, &base_dir, root_prefix);
    let qs = exercise["questions"].as_array().map(Vec::as_slice).unwrap_or_default();
    let parts_html = render_exercise_parts(&qs, done, "ex0", &base_dir, root_prefix, st);
    let sheet_html = render_sheet(0, exercise, ex_num, done, &diff_html, &parts_html, &ctx_html, "h1", is_ar);
    let foot_html = render_foot(&foot_status(ev_code, saved_dur, is_ar), "0", ev_code, is_ar);

    let back_aria = if is_ar { "العودة إلى البرنامج" } else { "Retour au programme" };
    let prog_lbl = if is_ar {
        format!("تقدم السلسلة : {done_count}/{total}")
    } else {
        format!("Progression de la série : {done_count}/{total} ({pct}%)")
    };
    let top = render_exo_top(&format!("#/eleve/{}", esc_attr(class_id)), back_aria, &format!(r##"<span class="top-meta">{series_title}</span>"##), &rail_html, "", is_ar);
    render_exo_page(&render_exo_progress_bar(pct, &prog_lbl), &top, st, store, is_dark, "", &format!("{sheet_html}{foot_html}"))
}

/// Barre du haut commune (exercice, épreuve) : retour, titre éventuel, rail de
/// série éventuel, puis compteur ou chrono et options.
fn render_exo_top(back_href: &str, back_aria: &str, meta_html: &str, nav_html: &str, side_html: &str, is_ar: bool) -> String {
    let opts_tip = if is_ar { "خيارات العرض" } else { "Options d’affichage" };
    format!(
        r##"<header class="top no-print">
            <div class="exo-top-l">
              <a class="ib" href="{back_href}" aria-label="{back_aria}" title="{back_aria}">{ico_back}</a>
              {meta_html}
            </div>
            {nav_html}
            <span class="cnt">
              {side_html}
              <button type="button" class="ib" id="exo-menu-btn" popovertarget="exo-menu" aria-label="{opts_tip}" title="{opts_tip}">{ico_more}</button>
            </span>
          </header>"##,
        ico_back = icon("arrow-left", 17, "ico-back"),
        ico_more = icon("more-vertical", 17, ""),
    )
}

/// Page commune (exercice, épreuve) : jauge, barre, menu d'options, feuilles.
fn render_exo_page(rp_html: &str, top_html: &str, st: &ExerciseState, store: &Store, is_dark: bool, head_html: &str, body_html: &str) -> String {
    format!(
        r##"{rp_html}
        <main class="page-main page-main--exo" id="exo" data-paper="{paper}" data-pts="{pts}" style="--exo-zoom:{zoom:.2}">
          {head_html}
          {top_html}
          {menu}
          <div class="exo-sheets">{body_html}</div>
        </main>"##,
        paper = if st.grid_paper { "seyes" } else { "plain" },
        pts = if st.show_pts { "on" } else { "off" },
        zoom = st.zoom as f64 / 100.0,
        menu = render_exo_options_menu(st, store, is_dark, true),
    )
}

/// Titre du sujet en tête de document : « Examen National 2025 » puis, en
/// sous-titre, la session (« Normale », « Rattrapage »…) et sa nature.
fn exam_doc_title(exam: &Value, clean_title: &str, is_ar: bool) -> (String, Option<(String, &'static str)>) {
    let year = exam["year"].as_u64();
    let session = exam["session"].as_str().map(str::trim).filter(|s| !s.is_empty());
    let national = exam["type"].as_str().is_none_or(|t| t == "national");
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

#[allow(clippy::too_many_arguments)]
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
    let exercises = exam["exercises"].as_array().map(Vec::as_slice).unwrap_or_default();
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
    let base_dir = dir_of_path(path);
    let total = exercises.len();
    let saved = |ex: &Value| store.get_exercise(class_id, &exam_chapter, ex["id"].as_str().unwrap_or(""));
    let evals: Vec<Option<&str>> = exercises.iter().map(|ex| saved(ex).and_then(|s| s["evaluated"].as_str())).collect();
    let done_count = evals.iter().filter(|e| e.is_some()).count();

    // Mode thème : un seul exercice (celui du thème), dans la série du thème.
    let theme = theme.filter(|t| {
        !t.theme_id.is_empty() && exercises.iter().any(|e| crate::views::dashboard::exercise_matches_theme(e, &t.theme_id))
    });
    let mut cur_idx = st.active_exam_idx.min(total - 1);
    if let Some(t) = theme
        && !crate::views::dashboard::exercise_matches_theme(&exercises[cur_idx], &t.theme_id) {
            cur_idx = exercises
                .iter()
                .position(|e| crate::views::dashboard::exercise_matches_theme(e, &t.theme_id))
                .unwrap_or(cur_idx);
        }

    let sheet = |i: usize, ex: &Value| -> String {
        let done = evals[i].is_some();
        let ex_num = ex["number"].as_u64().unwrap_or((i + 1) as u64);
        let qs = ex["questions"].as_array().map(Vec::as_slice).unwrap_or_default();
        let mut parts_html = render_exercise_parts(&qs, done, &format!("exam-{i}"), &base_dir, root_prefix, st);
        // Problème dont le thème n'est qu'une partie : la partie concernée est signalée.
        if let Some(t) = theme
            && let Some(n) = theme_focus_part(ex, &t.theme_id) {
                let anchor = format!(r##"<li class="exo-part-node" id="exam-{i}-part{n}"><div class="exo-part-divider"><span class="exo-part-pill">"##);
                if let Some(at) = parts_html.find(&anchor) {
                    let tagged = format!(r##"<li class="exo-part-node is-theme-focus" id="exam-{i}-part{n}"><div class="exo-part-divider"><span class="exo-part-pill">"##);
                    parts_html.replace_range(at..at + anchor.len(), &tagged);
                    if let Some(end) = parts_html[at..].find("</span>").map(|e| at + e + "</span>".len()) {
                        parts_html.insert_str(end, &format!(r##"<span class="exo-part-theme">{}</span>"##, esc(&t.theme_name)));
                    }
                }
            }
        let diff_html = render_difficulty_stars(ex["difficulty"].as_str(), None, None);
        let ctx_html = render_context(ex, &base_dir, root_prefix);
        render_sheet(i, ex, ex_num, done, &diff_html, &parts_html, &ctx_html, "h2", is_ar)
    };

    let back_tab = if is_olympiad { "olympiades" } else { "examens" };
    let back_href = format!("#/eleve/{}?tab={back_tab}", esc_attr(class_id));
    let back_aria = if is_ar { "العودة إلى الامتحانات" } else { "Retour aux examens" };

    if let Some(t) = theme {
        // Thème : on y entre depuis la liste de l'onglet et on y revient ; pas de
        // navigation d'un exercice à l'autre, seulement la progression du thème.
        let done_flags: Vec<bool> = t
            .items
            .iter()
            .map(|it| store.get_exercise(class_id, &format!("exam-{}", it.exam_id), &it.ex_id).and_then(|s| s["evaluated"].as_str()).is_some())
            .collect();
        let year = exam["year"].as_u64().map(|y| y.to_string()).unwrap_or_default();
        let sess = crate::views::dashboard::exam_session_label(exam);
        let meta = [t.theme_name.clone(), year, sess].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        let theme_done = done_flags.iter().filter(|d| **d).count();
        let tpct = (theme_done as f64 / t.items.len().max(1) as f64 * 100.0).round() as u64;
        let ev = evals[cur_idx];
        let dur = saved(&exercises[cur_idx]).and_then(|s| s["durationSec"].as_u64()).unwrap_or(0);
        let body = format!("{}{}", sheet(cur_idx, &exercises[cur_idx]), render_foot(&foot_status(ev, dur, is_ar), &cur_idx.to_string(), ev, is_ar));
        let top = render_exo_top(&back_href, back_aria, &format!(r##"<span class="top-meta">{}</span>"##, esc(&meta)), "", "", is_ar);
        let rp = render_exo_progress_bar(tpct, &format!("Progression du thème : {theme_done}/{} ({tpct}%)", t.items.len()));
        return render_exo_page(&rp, &top, st, store, is_dark, &sr_title(&clean_title), &body);
    }

    // Épreuve complète : un seul document, un seul pied de validation (toute l'épreuve).
    let (doc_title, doc_sess) = exam_doc_title(exam, &clean_title, is_ar);
    let sess_html = doc_sess
        .map(|(word, kind)| format!(r##"<p class="exam-doc-sess" data-sess="{kind}">Session <span class="exam-doc-sess__w">{}</span></p>"##, esc(&word)))
        .unwrap_or_default();
    let sheets: String = exercises.iter().enumerate().map(|(i, ex)| sheet(i, ex)).collect();
    let all_ev = if done_count == total { evals[0] } else { None };
    let status = match (all_ev, done_count) {
        (Some(_), _) => foot_status(all_ev, exercises.iter().filter_map(|e| saved(e).and_then(|s| s["durationSec"].as_u64())).max().unwrap_or(st.elapsed_sec), is_ar).replace(if is_ar { "تم التحقق" } else { "Validé" }, if is_ar { "تم التحقق من الامتحان" } else { "Épreuve validée" }),
        (None, 0) => foot_status(None, 0, is_ar),
        (None, n) if is_ar => format!("{n}/{total} تمارين محققة."),
        (None, n) => format!("{n}/{total} exercices validés."),
    };
    let body = format!(
        r##"<article class="exam-paper" aria-labelledby="exam-doc-title">
              <header class="exam-doc-head">
                <h1 class="exam-doc-title" id="exam-doc-title" tabindex="-1">{title}</h1>
                {sess_html}
              </header>
              {sheets}
            </article>
            {foot}"##,
        title = esc(&doc_title),
        foot = render_foot(&status, "all", all_ev, is_ar),
    );
    // Minuteur unifié (.mx-timer) : temps écoulé + durée officielle éventuelle.
    let dur_min = exam["duration"].as_u64().filter(|&d| d > 0);
    let dur_sub = dur_min
        .map(|d| format!("/ {} h", (d + 30) / 60))
        .unwrap_or_default();
    let timer_state = exam_timer_state_class(st.elapsed_sec, dur_min);
    let chrono_aria = if is_ar { "المدة المنقضية" } else { "Temps écoulé" };
    let chrono = render_timer_pill(
        "exam-timer",
        "tm",
        &fmt_clock(st.elapsed_sec),
        &dur_sub,
        timer_state,
        chrono_aria,
        "exo-timer",
    );
    let top = render_exo_top(&back_href, back_aria, "", "", &chrono, is_ar);
    let pct = (done_count as f64 / total as f64 * 100.0).round() as u64;
    let prog_lbl = if is_ar { format!("تقدم الامتحان : {done_count}/{total}") } else { format!("Progression de l’épreuve : {done_count}/{total} ({pct}%)") };
    render_exo_page(&render_exo_progress_bar(pct, &prog_lbl), &top, st, store, is_dark, "", &body)
}

/// État visuel du minuteur d'épreuve selon la part de durée officielle écoulée.
pub fn exam_timer_state_class(elapsed_sec: u64, dur_min: Option<u64>) -> &'static str {
    let Some(dur_s) = dur_min.filter(|&d| d > 0).map(|d| d * 60) else {
        return "";
    };
    if elapsed_sec >= dur_s {
        " is-out"
    } else if elapsed_sec * 10 >= dur_s * 9 {
        " is-low"
    } else if elapsed_sec * 4 >= dur_s * 3 {
        " is-warn"
    } else {
        ""
    }
}

/// Titre accessible (lecteurs d'écran) quand la feuille n'en affiche pas.
fn sr_title(title: &str) -> String {
    format!(r##"<h1 class="sr-only" data-plain-title="{}">{}</h1>"##, esc_attr(title), esc(title))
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
        // Le rail (numéros gravés + bille) est au centre de la barre du haut.
        let (l, bnav, cnt, sheet) = (
            html.find(r#"class="exo-top-l""#).expect("left zone"),
            html.find(r#"<nav class="exo-rail no-print""#).expect("series navigator"),
            html.find(r#"<span class="cnt">"#).expect("actions"),
            html.find(r#"class="exo-sheet"#).expect("sheet"),
        );
        assert!(l < bnav && bnav < cnt && cnt < sheet, "navigator sits in the top bar, between title and actions");
        assert!(html.contains(r##"<a class="ib" href="#/eleve/2eme-bac-sc-math""##), "expected unified .ib back button");
        // Pas de compteur affiché : la position est dite au lecteur d'écran.
        assert!(!html.contains("exo-count"), "no visible n/N counter");
        assert!(html.contains("Navigation dans la série · Exercice 3 sur 3"), "{html}");
        // Dernier exercice, rien de validé : le numéro du premier non validé est signalé.
        assert!(html.contains(r##"<a class="exo-rail__num is-next" href="#/eleve/2eme-bac-sc-math/exercices/limites?ex=data%2Fc%2Fch%2Fex1.json""##), "{html}");
        assert!(html.contains(r#"<a class="exo-rail__num is-cur""#));
        assert!(html.contains(r#"<span class="exo-rail__ball-num">3</span>"#), "the ball carries the current number");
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
        assert!(html.contains(r##"<a class="exo-rail__num is-near is-next" href="#/eleve/c/exercices/ch?ex=p2.json" style="--k:1" aria-label="Exercice 02 · à faire ensuite""##), "{html}");
    }

    #[test]
    fn series_rail_engraves_numbers_and_hints_next_unfinished() {
        let all: Vec<String> = ["p1.json", "p2.json", "p3.json"].iter().map(|p| format!("#/eleve/c/exercices/ch?ex={p}")).collect();
        let nums = [1u64, 2, 3];

        // Exercice 1 validé, 2 déjà validé, 3 à faire : le numéro 3 est signalé.
        let rail = render_series_nav(&all, 0, &[true, true, false], &nums, false, None);
        assert!(rail.contains(r##"<a class="exo-rail__num is-cur is-done" href="#/eleve/c/exercices/ch?ex=p1.json" style="--k:0" aria-label="Exercice 01 · validé" aria-current="page" draggable="false">1</a>"##), "{rail}");
        assert!(rail.contains(r#"exo-rail__view"><div class="exo-rail__strip">"#) && rail.matches(r#"tabindex="-1" draggable"#).count() == 2, "{rail}");
        assert!(rail.contains(r##"<a class="exo-rail__num is-next" href="#/eleve/c/exercices/ch?ex=p3.json""##), "{rail}");
        assert!(rail.contains(r#"style="--n:3;--i:0;--from:0""#), "{rail}");
        assert!(!rail.contains("<svg"));
        // Premier exercice : seule la flèche suivante (clavier, balayage).
        assert!(!rail.contains(r#"data-swipe="prev""#), "{rail}");
        assert!(rail.contains(r##"<a class="exo-rail__step" href="#/eleve/c/exercices/ch?ex=p2.json" aria-label="Suivant · Exercice 02" data-swipe="next" tabindex="-1"></a>"##), "{rail}");

        // Non validé, avec un suivant : aucune suggestion ; voisins éclairés.
        let rail = render_series_nav(&all, 1, &[false, false, false], &nums, false, None);
        assert!(!rail.contains("is-next"), "{rail}");
        assert_eq!(rail.matches("is-near").count(), 2, "{rail}");

        // Tout validé : aucune suggestion ; libellés arabes.
        let rail = render_series_nav(&all, 2, &[true, true, true], &nums, true, None);
        assert!(!rail.contains("is-next") && rail.contains("منجز"));
        assert!(rail.contains(r#"data-swipe="prev""#) && !rail.contains(r#"data-swipe="next""#), "last exercise: only a way back");

        // Série vide : rien.
        assert!(render_series_nav(&[], 0, &[], &[], false, None).is_empty());
        // Série longue : tous les numéros sont dans la bande (elle défile).
        let long: Vec<String> = (0..36).map(|k| format!("#/x{k}")).collect();
        let rail = render_series_nav(&long, 14, &[false; 36], &[], false, Some(2));
        assert_eq!(rail.matches(r#"class="exo-rail__num"#).count(), 36, "{rail}");
        assert!(rail.contains("--n:36;--i:14;--from:2") && rail.contains("Exercice 15 sur 36") && rail.contains(r#"style="--k:35""#), "{rail}");
        // Butées : la série continue jusqu'à 36, d'un appui au premier ou au dernier.
        assert!(rail.contains(r##"<a class="exo-rail__cap" data-side="start" href="#/x0" aria-label="Premier · Exercice 01" tabindex="-1" draggable="false"><span class="exo-rail__cap-num">1</span><span class="exo-rail__cap-dots" aria-hidden="true">…</span></a>"##), "{rail}");
        assert!(rail.contains(r##"data-side="end" href="#/x35" aria-label="Dernier · Exercice 36""##) && rail.contains(r#"…</span><span class="exo-rail__cap-num">36</span></a></nav>"#), "{rail}");
        // Série courte (tout tient dans la rainure) : pas de butée.
        assert!(!render_series_nav(&all, 0, &[false; 3], &nums, false, None).contains("exo-rail__cap"));

        // La bille part de l'exercice quitté.
        let rail = render_series_nav(&all, 2, &[false; 3], &nums, false, Some(0));
        assert!(rail.contains(r#"data-dir="next""#) && rail.contains("--i:2;--from:0"), "{rail}");
        let st = ExerciseState::default();
        assert_eq!(series_nav_prev(&st, "c/ch", 0), None, "first opening: still");
        assert_eq!(series_nav_prev(&st, "c/ch", 2), Some(0));
        assert_eq!(series_nav_prev(&st, "c/ch", 2), None, "same exercise re-rendered: still");
        assert_eq!(series_nav_prev(&st, "c/other", 1), None, "other series: still");
    }

    #[test]
    fn part_first_ids_reset_numbering() {
        for id in ["r1", "s1", "qb1", "qII1", "qe1", "p2q1", "p3q1", "P2Q1"] {
            assert!(is_part_first_id(id), "{id} devrait ouvrir une partie");
        }
        for id in ["q4", "q11", "p2q11", "q2-1", "1", "sq1a", "p2q2"] {
            assert!(!is_part_first_id(id), "{id} ne devrait pas ouvrir une partie");
        }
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
        assert!(!html.contains(r#"class="top-meta""#), "the title is not in the bar");
        // Même pied que l'exercice, une seule fois, après le document : il valide toute l'épreuve.
        assert_eq!(html.matches(r#"<footer class="exo-foot"#).count(), 1, "one validation footer");
        let paper_end = html.find("</article>").expect("paper end");
        let foot = html.find(r#"<footer class="exo-foot"#).unwrap();
        assert!(paper_end < foot, "validation sits after the document");
        assert!(html.contains(r#"data-eval-idx="all""#), "validates the whole exam");
        assert!(html.contains("Valider l’épreuve"), "exam-level label");
        assert!(!html.contains("exo-switcher-pop") && !html.contains("exo-list-btn"), "no table-of-contents popover");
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
        assert!(html.contains(r#"id="exam-doc-title" tabindex="-1">Examen National 2025</h1>"#), "{html}");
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
            difficulty: "",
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
        // Thème : retour à la liste, pas de navigation entre exercices.
        assert!(!html.contains("exo-bnav"), "no exercise-to-exercise navigation in theme mode: {html}");
        assert!(html.contains(r##"href="#/eleve/c?tab=examens""##), "back goes to the themes list");
        assert!(!html.contains(">Exercice suivant<"), "no footer next button in theme mode");
        assert!(html.contains("exo-part-node is-theme-focus"), "the suites part is flagged");
        assert!(html.contains(r#"<span class="exo-part-theme">Suites Numériques</span>"#));
        assert!(html.contains("Suites Numériques · 2020 · Session normale"));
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
