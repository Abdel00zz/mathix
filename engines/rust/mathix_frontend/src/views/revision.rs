//! Lesson & Problem sheet viewer (#/eleve/:classId/revision/:chapterId/:path).
//! Uses native Mathix lesson.css classes (#les.page-main--lesson, .is-problem-sheet,
//! .rp, .top, .ls-zone, .ls-intro-zone, details.blk.is-socratic, .bx[data-label], .app-sol).

use maud::{html, PreEscaped};
use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{dir_of_path, esc, esc_attr, format_class_name, icon};
use crate::lexicon::CompiledLexicon;
use crate::math_html::{
    media_by_anchor, render_content_with_item_figures, render_inline_title, render_math,
    render_math_inline, render_structured_solution, without_anchor, wrap_with_media,
};
use crate::store::Store;

const APP_SOL_ICON: &str = r#"<span class="crayon-ic" aria-hidden="true"><svg class="stylo" viewBox="0 0 80 46" width="80" height="46" focusable="false"><path class="parafe-lueur" pathLength="1" d="M5 34.5c7-9 13-11 14-6s-7 10-3 11 10-11 15-10-1 9 4 9 6-2 11.5-2"/><path class="parafe" pathLength="1" d="M5 34.5c7-9 13-11 14-6s-7 10-3 11 10-11 15-10-1 9 4 9 6-2 11.5-2"/><g class="eclats"><circle class="etincelle e1" cx="46.5" cy="36.5" r="1.4"/><circle class="etincelle e2" cx="44" cy="39" r="1.05"/><circle class="etincelle e3" cx="49.5" cy="39.2" r="1.15"/></g><g class="plume"><path class="corps" d="M47 36.5l2.6-8.3L69 7.5a3.1 3.1 0 0 1 4.5-.1l.3.3a3.1 3.1 0 0 1 0 4.4L54.6 33z"/><path class="bague" d="M49.6 28.2l5 4.8M65.4 11.3l4.9 4.8"/><path class="mine" d="M47 36.5l1.1-3.5 2.3 1.95z"/></g></svg><svg class="ferme" viewBox="0 0 24 24" width="18" height="18" focusable="false"><path class="croix-a" pathLength="1" d="M6.5 6.5l11 11"/><path class="croix-b" pathLength="1" d="M17.5 6.5l-11 11"/></svg></span>"#;

#[derive(Clone, Debug)]
pub struct FocusBlockNav {
    pub blk_idx: usize,
    pub label: String,
    pub kind_code: String,
}

#[derive(Clone, Debug)]
pub struct RevisionState {
    pub class_id: String,
    pub chapter_id: String,
    pub path: String,
    pub seyes: bool,
    pub zoom: i32,
    pub all_open: bool,
    pub all_blanks: bool,
    pub toc_open: bool,
    pub menu_open: bool,
    pub focus_blk_idx: usize,
    pub focus_kind: String,
    pub focus_ctype: String,
    pub focus_badge: String,
    pub focus_title_html: String,
    pub focus_stmt_html: String,
    pub focus_steps: Vec<String>,
    pub focus_extra_html: String,
    pub focus_idx: usize,
    pub focus_step_mode: bool,
    pub focus_nav: Vec<FocusBlockNav>,
    pub focus_open: bool,
    pub last_blank_at: u64,
    /// Essais manqués par trou (`bid`) sur la fiche ouverte : la réponse est donnée au deuxième.
    pub blank_misses: std::collections::BTreeMap<String, u8>,
    pub last_activity_at: u64,
    pub pending_active_sec: u32,
    pub dom_blank_counts: std::collections::BTreeMap<usize, usize>,
}

impl Default for RevisionState {
    fn default() -> Self {
        Self {
            class_id: String::new(),
            chapter_id: String::new(),
            path: String::new(),
            seyes: false,
            zoom: 100,
            all_open: false,
            all_blanks: false,
            toc_open: false,
            menu_open: false,
            focus_blk_idx: 0,
            focus_kind: String::from("d"),
            focus_ctype: String::new(),
            focus_badge: String::from("Mode Focus"),
            focus_title_html: String::new(),
            focus_stmt_html: String::new(),
            focus_steps: Vec::new(),
            focus_extra_html: String::new(),
            focus_idx: 0,
            focus_step_mode: true,
            focus_nav: Vec::new(),
            focus_open: false,
            last_blank_at: 0,
            blank_misses: Default::default(),
            last_activity_at: 0,
            pending_active_sec: 0,
            dom_blank_counts: std::collections::BTreeMap::new(),
        }
    }
}

fn canonical_block_type(raw: &str) -> String {
    let k = raw.trim().to_lowercase();
    match k.as_str() {
        "définition" | "def" | "vocabulaire" | "notation" => "definition",
        "théorème" | "thm" => "theorem",
        "propriété" | "prop" => "property",
        "proposition" => "proposition",
        "lemme" => "lemma",
        "corollaire" => "corollary",
        "méthode" | "methode" | "technique" | "algorithme" => "method",
        "démonstration" | "preuve" => "proof",
        "exemple" | "exemples" => "example",
        "exercice" | "application" | "exercice_application" | "exercice-application" => "application",
        "remarque" | "remarques" | "observation" => "remark",
        "attention" | "piège" | "piege" | "erreur" | "mise_en_garde" => "warning",
        "astuce" | "conseil" | "intuition" => "tip",
        "rappel" | "prerequis" | "prérequis" => "recall",
        "résumé" | "resume" | "synthese" | "synthèse" | "bilan" => "summary",
        "formule" | "formulaire" => "formula",
        "histoire" | "historique" | "contexte" | "culture" => "history",
        "objectif" | "objectifs" => "objective",
        "cela_permet_de" => "cela_permet_de",
        "indice" | "indication" => "hint",
        "solution" | "corrige" | "corrigé" | "correction" => "solution",
        "probleme" | "problème" | "enonce" | "énoncé" => "problem",
        "intro" | "introduction" => "intro",
        "explanation" | "text" | "paragraph" => "text",
        _ => return k,
    }
    .to_string()
}

/// Returns (label, kind_code, is_revealable, is_numbered)
fn block_meta(btype: &str) -> (&'static str, &'static str, bool, bool) {
    match btype {
        "definition" => ("Définition", "d", true, true),
        "theorem" => ("Théorème", "d", true, true),
        "property" => ("Propriété", "d", true, true),
        "proposition" => ("Proposition", "d", true, true),
        "lemma" => ("Lemme", "d", true, true),
        "corollary" => ("Corollaire", "d", true, true),
        "method" => ("Méthode", "m", true, true),
        "formula" => ("Formule", "d", true, false),
        "proof" => ("Démonstration", "u", true, false),
        "example" => ("Exemple", "e", false, false),
        "application" => ("Application", "e", false, true),
        "remark" => ("Remarque", "r", false, false),
        "warning" => ("Attention", "a", false, false),
        "tip" => ("Astuce", "v", false, false),
        "recall" => ("Rappel", "r", true, false),
        "summary" => ("Synthèse", "g", true, false),
        "history" => ("Histoire", "v", false, false),
        "objective" => ("Objectif", "d", false, false),
        "cela_permet_de" => ("Cela permet de", "g", false, false),
        "hint" => ("Indice", "a", true, false),
        "solution" => ("Solution", "g", true, false),
        "problem" => ("Problème", "p", false, false),
        "intro" | "text" => ("", "p", false, false),
        _ => ("Note", "r", false, false),
    }
}

/// Determines whether a rendered revision block participates in the
/// "Tout déplier / Tout replier" bulk disclosure control.
/// `application` exercises are intentionally excluded so students reveal
/// their solutions individually rather than opening them in bulk.
pub fn is_bulk_collapsible_block(ctype: &str, has_qst_split: bool, is_revealable: bool) -> bool {
    if ctype == "application" {
        return false;
    }
    has_qst_split || is_revealable
}

fn content_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(arr) => {
            let parts: Vec<String> = arr
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect();
            if parts.len() > 1 {
                let items: String = parts.iter().map(|p| format!("\\item {p}\n")).collect();
                format!("\\begin{{itemize}}\n{items}\\end{{itemize}}")
            } else {
                parts.into_iter().next().unwrap_or_default()
            }
        }
        _ => String::new(),
    }
}

fn section_letter(idx: usize) -> String {
    let ch = (b'A' + (idx % 26) as u8) as char;
    format!("{ch}.")
}

fn format_hero_title(display_title: &str, is_problem: bool) -> String {
    if !is_problem
        && let Some(rest) = display_title
            .strip_prefix("Fiche ")
            .or_else(|| display_title.strip_prefix("Fiche : "))
            .or_else(|| display_title.strip_prefix("Fiche — "))
        {
            return format!(
                r##"<span class="revision-hero-word">Fiche</span> <span class="revision-hero-rest">{}</span>"##,
                render_inline_title(rest.trim())
            );
        }
    render_inline_title(display_title)
}

fn format_socratic_lead(prefix: &str) -> String {
    let trimmed = prefix.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let mut chars = trimmed.chars();
    let Some(first) = chars.next() else { return String::new() };
    let rest: String = chars.collect();
    if first.is_alphabetic() {
        format!(
            r##"<span class="soc-lead"><span class="soc-cap">{}</span>{}</span>"##,
            esc(&first.to_string()),
            render_inline_title(&rest)
        )
    } else {
        format!(r##"<span class="soc-lead">{}</span>"##, render_inline_title(trimmed))
    }
}

#[derive(Clone, Debug)]
pub struct StaticRevisionOutput {
    pub display_title: String,
    pub plain_title: String,
    pub subtitle: String,
    pub excerpt: String,
    pub minutes: u64,
    pub is_problem: bool,
    pub has_lexicon: bool,
    pub collapsible_count: usize,
    pub has_collapsible: bool,
    pub has_blanks: bool,
    pub toc_items_html: String,
    pub hero_title_html: String,
    pub subtitle_html: String,
    pub sections_html: String,
    pub lexique_html: String,
}

fn plain_excerpt(doc: &Value, fallback: &str) -> String {
    if let Some(sub) = doc["header"]["subtitle"].as_str() {
        let cleaned = math_engine::analyze::plain_title(sub).trim().to_string();
        if cleaned.len() >= 24 {
            return truncate_excerpt(&cleaned, 158);
        }
    }
    if let Some(sections) = doc["sections"].as_array() {
        for sec in sections {
            if let Some(blocks) = sec["blocks"].as_array() {
                for blk in blocks {
                    let raw = content_to_string(&blk["content"]);
                    let cleaned = math_engine::analyze::plain_title(&raw);
                    let compact: String = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
                    if compact.len() >= 30 {
                        return truncate_excerpt(&compact, 158);
                    }
                }
            }
        }
    }
    truncate_excerpt(fallback, 158)
}

fn truncate_excerpt(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
    if let Some(idx) = out.rfind(' ')
        && idx > max_chars / 2 {
            out.truncate(idx);
        }
    out.push('…');
    out
}

/// Lettres de section arabes (ordre abjad marocain) en vis-à-vis de `A.`, `B.`, `C.`…
pub(crate) fn section_letter_ar(idx: usize) -> &'static str {
    const AR: &[&str] = &[
        "أ.", "ب.", "ج.", "د.", "هـ.", "و.", "ز.", "ح.", "ط.", "ي.",
        "ك.", "ل.", "م.", "ن.", "س.", "ع.", "ف.", "ص.", "ق.", "ر.",
    ];
    AR.get(idx).copied().unwrap_or("•")
}

/// Rend un titre arabe inline et applique au point d'interrogation `؟` la même police
/// sérif que la version française (symétrisée en RTL via `.lh-qm`).
pub(crate) fn render_inline_title_ar(s: &str) -> String {
    render_inline_title(s).replace('؟', r#"<span class="lh-qm" aria-label="؟">?</span>"#)
}

/// Traduction arabe de secours pour les sections Révision Express déjà publiées
/// sans champ `titleAr` explicite. Tout `titleAr` présent dans le JSON reste prioritaire.
pub(crate) fn fallback_section_title_ar(sec_id: &str, sec_title: &str) -> Option<&'static str> {
    match sec_id.trim() {
        // 2e Bac Sc. Exp. — Fonctions logarithmes (Révision Express)
        "ln-express-equations" | "log-express-equations" => {
            Some(r"كيف نحلّ معادلة أو متراجحة تتضمن $\ln$؟")
        }
        "ln-express-calcul" => Some("كيف نحسب باللوغاريتمات؟"),
        "ln-express-nombre-e" => Some(r"كيف نستخدم العدد $e$ في الحل؟"),
        "ln-express-limites" => Some(r"كيف نحسب نهاية تتضمن $\ln$؟"),
        "ln-express-etude" => Some(r"كيف نشتقّ وندرس دالة تتضمن $\ln$؟"),
        "ln-express-primitives" => Some(r"كيف نجد دالة أصلية تُظهر $\ln$؟"),
        "ln-express-base-a" | "log-express-base-a" => {
            Some(r"كيف نستخدم اللوغاريتم للأساس $a$ والعشري؟")
        }
        // 2e Bac Sc. Math — Fonctions logarithmes (Révision Express)
        "log-express-definition" => Some(r"كيف تُعرّف الدالة $\ln$؟"),
        "log-express-algebre" => Some(r"كيف نحسب بالخاصيات الجبرية للدالة $\ln$؟"),
        "log-express-variations" => Some(r"كيف نستخدم تغيّرات ونهايات الدالة $\ln$؟"),
        "log-express-indetermination" => Some(r"كيف نزيل شكلاً غير محدّد مع $\ln$؟"),
        "log-express-derivee" => Some(r"كيف نشتقّ دالة تتضمن $\ln$ ونجد دوالها الأصلية؟"),
        // 2e Bac Sc. Exp. — Continuité d'une fonction numérique (Révision Express)
        "cont-express-point" => Some("كيف ندرس اتصال دالة في نقطة؟"),
        "cont-express-intervalle" => Some("كيف نبيّن أن دالة متصلة على مجال؟"),
        "cont-express-image" => Some("ما هي صورة مجال بدالة متصلة؟"),
        "cont-express-tvi" => Some("كيف نبيّن أن معادلة تقبل حلاً؟"),
        "cont-express-reciproque" => Some("متى تقبل دالة دالةً عكسية؟"),
        "cont-express-racines" => Some(r"كيف نحسب بالجذور من الرتبة $n$؟"),
        // 2e Bac Sc. Exp. — Nombres complexes (Révision Express)
        "nc-express-forme-algebrique" => Some("كيف نكتب ونقارن الأعداد العقدية؟"),
        "nc-express-operations" => Some("كيف نحسب بالأعداد العقدية؟"),
        "nc-express-geometrie" => Some("كيف نترجم هندسة المستوى بالأعداد العقدية؟"),
        "nc-express-conjugue" => Some("كيف نستخدم مرافق عدد عقدي؟"),
        "nc-express-module" => Some("كيف نستخدم معيار عدد عقدي؟"),
        "nc-express-trigonometrique" => Some("كيف نكتب عدداً عقدياً على الشكل المثلثي؟"),
        "nc-express-angles" => Some("كيف نستخدم العمدة لدراسة الزوايا؟"),
        "nc-express-second-degre" => Some(r"كيف نحلّ معادلة من الدرجة الثانية في $\mathbb{C}$؟"),
        "nc-express-exponentielle" => Some("كيف نستخدم الكتابة الأسّية لعدد عقدي؟"),
        "nc-express-linearisation" => Some("كيف ننشر ونُخطّط باستعمال الكتابة الأسّية؟"),
        "nc-express-transformations" => Some("كيف نعبّر عن تحويل في المستوى بالأعداد العقدية؟"),
        // 2e Bac Sc. Exp. — Suites numériques (Révision Express)
        "suites-express-reference" => Some("كيف نحسب بالمتتاليات المرجعية؟"),
        "suites-express-limites" => Some("كيف نحسب نهاية متتالية؟"),
        "suites-express-monotone" => Some("كيف نبيّن تقارب متتالية دون معرفة نهايتها؟"),
        "suites-express-comparaison" => Some("كيف نستعمل التأطير والمقارنة لحساب نهاية؟"),
        "suites-express-geometrique" => Some("كيف نحسب نهاية متتالية هندسية؟"),
        "suites-express-recurrente" => Some(r"كيف ندرس متتالية ترجعية من الشكل $u_{n+1}=f(u_n)$؟"),
        _ => {
            let norm = sec_title.trim().replace('’', "'");
            match norm.as_str() {
                "Comment résoudre une équation ou une inéquation avec ln ?" => {
                    Some(r"كيف نحلّ معادلة أو متراجحة تتضمن $\ln$؟")
                }
                "Comment calculer avec les logarithmes ?" => Some("كيف نحسب باللوغاريتمات؟"),
                "Comment utiliser le nombre $e$ pour résoudre ?" => {
                    Some(r"كيف نستخدم العدد $e$ في الحل؟")
                }
                "Comment calculer une limite avec ln ?" => Some(r"كيف نحسب نهاية تتضمن $\ln$؟"),
                "Comment dériver et étudier une fonction avec ln ?" => {
                    Some(r"كيف نشتقّ وندرس دالة تتضمن $\ln$؟")
                }
                "Comment trouver une primitive qui fait apparaître ln ?" => {
                    Some(r"كيف نجد دالة أصلية تُظهر $\ln$؟")
                }
                "Comment utiliser le logarithme de base $a$ et le logarithme décimal ?" => {
                    Some(r"كيف نستخدم اللوغاريتم للأساس $a$ والعشري؟")
                }
                "Comment étudier la continuité d'une fonction en un point ?" => {
                    Some("كيف ندرس اتصال دالة في نقطة؟")
                }
                "Comment prouver qu'une fonction est continue sur un intervalle ?" => {
                    Some("كيف نبيّن أن دالة متصلة على مجال؟")
                }
                "Quelle est l'image d'un intervalle par une fonction continue ?" => {
                    Some("ما هي صورة مجال بدالة متصلة؟")
                }
                "Comment prouver qu'une équation admet une solution ?" => {
                    Some("كيف نبيّن أن معادلة تقبل حلاً؟")
                }
                "Quand une fonction admet-elle une fonction réciproque ?" => {
                    Some("متى تقبل دالة دالةً عكسية؟")
                }
                "Comment calculer avec les racines $n$-ièmes ?" => {
                    Some(r"كيف نحسب بالجذور من الرتبة $n$؟")
                }
                _ => None,
            }
        }
    }
}

fn render_revision_core(
    doc: &Value,
    st: &RevisionState,
    is_ar: bool,
    root_prefix: &str,
    is_static: bool,
) -> StaticRevisionOutput {
    let is_problem = st.chapter_id == "problemes"
        || st.path.contains("/problemes/")
        || doc["header"]["category"].as_str() == Some("probleme");

    let raw_title = doc["header"]["title"]
        .as_str()
        .or_else(|| doc["title"].as_str())
        .unwrap_or("Fiche de cours");
    let display_title = if is_problem {
        let s = json_engine::domain::op_problem_strip_prefix(&json!({ "title": raw_title }));
        s["title"].as_str().unwrap_or(raw_title).to_string()
    } else {
        raw_title.to_string()
    };
    let plain_title = math_engine::analyze::plain_title(&display_title);

    let subtitle = doc["header"]["subtitle"].as_str().unwrap_or("");
    let sections = doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
    let base_dir = dir_of_path(&st.path);

    let corpus: String = sections
        .iter()
        .flat_map(|s| s["blocks"].as_array().map(Vec::as_slice).unwrap_or_default())
        .map(|b| content_to_string(&b["content"]))
        .collect::<Vec<_>>()
        .join("\n");
    let rm = math_engine::socratic::compute_reading_metrics(&corpus);
    let minutes = rm["minutes"].as_u64().unwrap_or(5);
    let lexicon = CompiledLexicon::from_doc(doc);
    let has_lexicon = lexicon.is_some();
    let hl = |html: String| -> String {
        match lexicon.as_ref() {
            Some(lex) => lex.highlight_html(&html),
            None => html,
        }
    };

    let open_all = is_static || st.all_open;
    let mut toc_items = String::new();
    let mut sections_html = String::new();
    let mut type_counters: std::collections::BTreeMap<&'static str, usize> = std::collections::BTreeMap::new();
    let mut global_blk_idx = 0usize;
    let mut letter_idx = 0usize;
    let mut collapsible_count = 0usize;

    for (si, sec) in sections.iter().enumerate() {
        let sec_id = format!("sec-{si}");
        let raw_sec_id = sec["id"].as_str().unwrap_or("");
        let sec_title = sec["title"].as_str().unwrap_or("");
        let sec_title_ar = sec["titleAr"]
            .as_str()
            .or_else(|| sec["title_ar"].as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| fallback_section_title_ar(raw_sec_id, sec_title))
            .unwrap_or("");
        let sec_intro = sec["intro"].as_str().unwrap_or("");
        let blocks = sec["blocks"].as_array().map(Vec::as_slice).unwrap_or_default();

        let is_intro_only = sec_title.is_empty()
            && !blocks.is_empty()
            && blocks.iter().all(|b| {
                let ct = canonical_block_type(b["type"].as_str().unwrap_or("text"));
                matches!(ct.as_str(), "intro" | "history")
            });

        let ltr = if !sec_title.is_empty() {
            let l = section_letter(letter_idx);
            let l_ar = section_letter_ar(letter_idx);
            letter_idx += 1;
            if is_static {
                toc_items.push_str(&format!(
                    r##"<a class="static-toc-link" href="#{sec_id}"><b>{l}</b><span>{}</span></a>"##,
                    render_inline_title(sec_title)
                ));
            } else {
                toc_items.push_str(&format!(
                    r##"<button type="button" {} data-target="#{sec_id}"><b>{l}</b><span>{}</span></button>"##,
                    data_action(Action::RevJump),
                    render_inline_title(sec_title)
                ));
            }
            Some((l, l_ar))
        } else {
            None
        };

        let mut blocks_html = String::new();
        for blk in blocks {
            global_blk_idx += 1;
            let raw_type = blk["type"].as_str().unwrap_or("text");
            let ctype = canonical_block_type(raw_type);
            let (base_label, kind_code, is_revealable, is_numbered) = block_meta(&ctype);
            let blk_title = blk["title"].as_str().unwrap_or("");
            let content_raw = content_to_string(&blk["content"]);
            let media = &blk["media"];

            let num_suffix = if is_numbered && !is_problem {
                let c = type_counters.entry(base_label).or_insert(0);
                *c += 1;
                format!(" {c}")
            } else {
                String::new()
            };

            let is_plain_problem_block = is_problem && matches!(ctype.as_str(), "problem" | "text" | "intro");

            let qst_split = if matches!(ctype.as_str(), "application" | "example") {
                math_engine::analyze::split_question_content(&content_raw)
            } else {
                None
            };

            if is_plain_problem_block {
                let body_html = render_content_with_item_figures(
                    &content_raw,
                    media,
                    "revision",
                    "default",
                    &base_dir,
                    root_prefix,
                );
                let lead_media = without_anchor(media, "item");
                let wrapped = hl(wrap_with_media(&lead_media, &body_html, "revision", "default", &base_dir, root_prefix));
                let is_dup_title = !blk_title.is_empty()
                    && (blk_title.trim().eq_ignore_ascii_case(display_title.trim())
                        || blk_title.trim() == display_title.trim()
                        || blk_title.trim() == plain_title.trim());
                let title_h = if !blk_title.is_empty() && !is_dup_title {
                    format!(r##"<h3 class="blk-title">{}</h3>"##, render_inline_title(blk_title))
                } else {
                    String::new()
                };
                blocks_html.push_str(&format!(
                    r##"<div class="blk" data-t="problem" data-blk-idx="{global_blk_idx}">{title_h}<div class="bx">{wrapped}</div></div>"##
                ));
            } else if ctype == "cela_permet_de" {
                let items: String = match &blk["content"] {
                    Value::Array(arr) => arr
                        .iter()
                        .filter_map(Value::as_str)
                        .map(|s| format!(r##"<li class="revision-purpose-item"><span class="revision-purpose-bullet" aria-hidden="true"></span><span>{}</span></li>"##, hl(render_math_inline(s))))
                        .collect(),
                    _ => format!(r##"<li class="revision-purpose-item"><span class="revision-purpose-bullet" aria-hidden="true"></span><span>{}</span></li>"##, hl(render_math(&content_raw))),
                };
                blocks_html.push_str(&format!(
                    r##"<div class="revision-purpose-block" data-blk-idx="{global_blk_idx}">
                      <div class="revision-purpose-heading"><span class="revision-purpose-badge">Cela permet de&nbsp;:</span></div>
                      <ul class="revision-purpose-list">{items}</ul>
                    </div>"##
                ));
            } else if let Some((stmt, corr)) = qst_split {
                let bulk_eligible = is_bulk_collapsible_block(&ctype, true, is_revealable);
                if bulk_eligible {
                    collapsible_count += 1;
                }
                let lead_m = media_by_anchor(media, "lead", "application");
                let content_m = media_by_anchor(media, "content", "application");
                let stmt_html = hl(wrap_with_media(
                    &lead_m,
                    &render_math(&stmt),
                    "revision",
                    "default",
                    &base_dir,
                    root_prefix,
                ));
                let corr_html = hl(wrap_with_media(
                    &content_m,
                    &render_structured_solution(&corr),
                    "revision",
                    "default",
                    &base_dir,
                    root_prefix,
                ));
                let exclude_attr = if bulk_eligible { "" } else { r#" data-bulk-exclude="1""# };
                let open_attr = if open_all && (is_static || bulk_eligible) { " open" } else { "" };
                blocks_html.push_str(&format!(
                    r##"<div class="blk" data-k="{kind_code}" data-t="{ctype}" data-blk-idx="{global_blk_idx}">
                      <div class="bh">
                        <span class="bt">{base_label}{num_suffix}</span>
                      </div>
                      <div class="bx">
                        <div>{stmt_html}</div>
                        <details class="app-sol"{exclude_attr}{open_attr}>
                          <summary class="app-sol-summary" aria-label="Voir la solution" title="Voir la solution"><span class="app-sol-pill">{APP_SOL_ICON}</span></summary>
                          <div class="app-correction-panel sol-bx">
                            <div class="app-steps-list">{corr_html}</div>
                          </div>
                        </details>
                      </div>
                    </div>"##
                ));
            } else if is_revealable {
                if is_bulk_collapsible_block(&ctype, false, true) {
                    collapsible_count += 1;
                }
                let (prefix, focus) = if !blk_title.is_empty() {
                    math_engine::socratic::split_socratic_focus(blk_title)
                } else {
                    (format!("{base_label}{num_suffix}"), String::new())
                };
                let q_text = if !focus.is_empty() {
                    format!(
                        r##"{} <span class="soc-focus">{}</span>"##,
                        format_socratic_lead(&prefix),
                        render_inline_title(&focus)
                    )
                } else {
                    format_socratic_lead(&prefix)
                };
                let inner_body = if ctype == "solution" {
                    render_structured_solution(&content_raw)
                } else {
                    render_content_with_item_figures(
                        &content_raw,
                        media,
                        "revision",
                        "default",
                        &base_dir,
                        root_prefix,
                    )
                };
                let rem_media = without_anchor(media, "item");
                let wrapped = hl(wrap_with_media(&rem_media, &inner_body, "revision", "default", &base_dir, root_prefix));
                let open_attr = if open_all { " open" } else { "" };
                let bx_label = if base_label.is_empty() {
                    String::new()
                } else {
                    format!(r##" data-label="{}""##, esc_attr(&format!("{base_label}{num_suffix}")))
                };
                let show_qmark = !focus.is_empty() || blk_title.trim().ends_with('?');
                let qmark_html = if show_qmark {
                    r##"<span class="q-mark" aria-hidden="true">?</span>"##
                } else {
                    ""
                };
                blocks_html.push_str(&format!(
                    r##"<details class="blk is-socratic" data-k="{kind_code}" data-t="{ctype}" data-blk-idx="{global_blk_idx}"{open_attr}>
                      <summary>
                        <span class="blk-q">{q_text}{qmark_html}</span>
                      </summary>
                      <div class="bx"{bx_label}>
                        {wrapped}
                      </div>
                    </details>"##
                ));
            } else if ctype == "remark" && !is_static {
                let inner_body = render_content_with_item_figures(
                    &content_raw,
                    media,
                    "revision",
                    "default",
                    &base_dir,
                    root_prefix,
                );
                let rem_media = without_anchor(media, "item");
                let wrapped = hl(wrap_with_media(&rem_media, &inner_body, "revision", "default", &base_dir, root_prefix));
                let open_attr = if open_all { " open" } else { "" };
                blocks_html.push_str(&format!(
                    r##"<details class="blk is-warn-trigger is-remark-trigger" data-k="r" data-t="remark" data-blk-idx="{global_blk_idx}"{open_attr}><summary class="warn-btn is-remark" title="Afficher ou masquer la remarque">{ico_remark}<span class="bt remark-label">{base_label}</span></summary><div class="bx warn-inline-bx">{wrapped}</div></details>"##,
                    ico_remark = icon("sparkles", 15, "warn-ico remark-ico"),
                ));
            } else if ctype == "warning" && !is_static {
                let inner_body = render_content_with_item_figures(
                    &content_raw,
                    media,
                    "revision",
                    "default",
                    &base_dir,
                    root_prefix,
                );
                let rem_media = without_anchor(media, "item");
                let wrapped = hl(wrap_with_media(&rem_media, &inner_body, "revision", "default", &base_dir, root_prefix));
                let open_attr = if open_all { " open" } else { "" };
                blocks_html.push_str(&format!(
                    r##"<details class="blk is-warn-trigger" data-k="a" data-t="warning" data-blk-idx="{global_blk_idx}"{open_attr}><summary class="warn-btn" title="Afficher ou masquer le point de vigilance">{ico_warn}<span class="bt">{base_label}</span></summary><div class="bx warn-inline-bx">{wrapped}</div></details>"##,
                    ico_warn = icon("warning", 15, "warn-ico"),
                ));
            } else {
                let inner_body = render_content_with_item_figures(
                    &content_raw,
                    media,
                    "revision",
                    "default",
                    &base_dir,
                    root_prefix,
                );
                let rem_media = without_anchor(media, "item");
                let wrapped = hl(wrap_with_media(&rem_media, &inner_body, "revision", "default", &base_dir, root_prefix));
                let label_badge = if base_label.is_empty() {
                    String::new()
                } else {
                    format!(r##"<span class="bt">{base_label}{num_suffix}</span>"##)
                };
                let bh = if !label_badge.is_empty() {
                    format!(r##"<div class="bh">{label_badge}</div>"##)
                } else {
                    String::new()
                };
                let t_html = if !blk_title.is_empty() && ctype != "intro" && ctype != "text" {
                    format!(r##"<h3 class="blk-title">{}</h3>"##, render_inline_title(blk_title))
                } else {
                    String::new()
                };
                blocks_html.push_str(&format!(
                    r##"<div class="blk" data-k="{kind_code}" data-t="{ctype}" data-blk-idx="{global_blk_idx}">{bh}{t_html}<div class="bx">{wrapped}</div></div>"##
                ));
            }
        }

        if is_intro_only {
            sections_html.push_str(&format!(
                r##"<section class="ls-intro-zone" id="{sec_id}">{blocks_html}</section>"##
            ));
        } else {
            let sec_h = match ltr {
                Some((l, l_ar)) => {
                    let ar_cls = if sec_title_ar.is_empty() { "" } else { " has-ar" };
                    let ar_span = if sec_title_ar.is_empty() {
                        String::new()
                    } else {
                        format!(
                            r##"<span class="lh-ar ar-auto" dir="rtl" lang="ar"><span class="ltr-ar">{l_ar}</span><span class="lh-ar-t">{}</span></span>"##,
                            render_inline_title_ar(sec_title_ar)
                        )
                    };
                    format!(
                        r##"<header class="section-header"><h2 class="lh{ar_cls}"><span class="lh-fr" dir="ltr" lang="fr"><span class="ltr">{l}</span><span class="lh-t">{}</span></span>{ar_span}</h2></header>"##,
                        render_inline_title(sec_title)
                    )
                }
                None => String::new(),
            };
            let intro_h = if !sec_intro.is_empty() {
                format!(r##"<div class="blk" data-t="text"><div class="bx">{}</div></div>"##, hl(render_math(sec_intro)))
            } else {
                String::new()
            };
            sections_html.push_str(&format!(
                r##"<section class="ls-zone" id="{sec_id}">{sec_h}<div class="section-body">{intro_h}{blocks_html}</div></section>"##
            ));
        }
    }

    // Lexique bilingue FR/AR (if present)
    let lexique_html = if let Some(lex) = doc.get("lexique").or_else(|| doc.get("glossary")).and_then(Value::as_array) {
        if !lex.is_empty() {
            let items: String = lex
                .iter()
                .map(|it| {
                    let term = it["term"].as_str().or_else(|| it["fr"].as_str()).unwrap_or("");
                    let ar = it["ar"]
                        .as_str()
                        .or_else(|| it["arabic"].as_str())
                        .unwrap_or("");
                    let def = it["definition"].as_str().or_else(|| it["desc"].as_str()).unwrap_or("");
                    let variants: Vec<&str> = it["variants"]
                        .as_array()
                        .map(|items| items.iter().filter_map(Value::as_str).collect())
                        .unwrap_or_default();
                    let variants_value = Value::Array(
                        variants.iter().map(|variant| Value::String((*variant).to_string())).collect(),
                    );
                    let variants_attr = esc_attr(&serde_json::to_string(&variants_value).unwrap_or_else(|_| "[]".to_string()));
                    format!(
                        r##"<div class="lex-item" data-lex-term="{}" data-lex-ar="{}" data-lex-variants="{}"><div class="lex-hd"><strong class="lex-term">{}</strong>{}</div>{}</div>"##,
                        esc_attr(term),
                        esc_attr(ar),
                        variants_attr,
                        render_inline_title(term),
                        if ar.is_empty() { String::new() } else { format!(r##"<span class="lex-ar ar-auto" dir="rtl" lang="ar">{}</span>"##, esc(ar)) },
                        if def.is_empty() { String::new() } else { format!(r##"<div class="lex-def">{}</div>"##, render_math_inline(def)) },
                    )
                })
                .collect();
            let _ = is_ar;
            format!(
                r##"<section class="ls-zone" id="les-lexique"><header class="section-header"><h2 class="lh has-ar"><span class="lh-fr" dir="ltr" lang="fr"><span class="lh-t">Lexique</span></span><span class="lh-ar ar-auto" dir="rtl" lang="ar">المعجم الرياضي</span></h2></header><div class="section-body"><div class="lex-grid">{items}</div></div></section>"##
            )
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    let hero_title_html = format_hero_title(&display_title, is_problem);
    let subtitle_html = if subtitle.is_empty() {
        String::new()
    } else {
        format!(r##"<p class="sub" style="margin-top:8px">{}</p>"##, render_inline_title(subtitle))
    };
    let excerpt = plain_excerpt(doc, &plain_title);

    let has_collapsible = collapsible_count > 0;
    let has_blanks = sections_html.contains("math-blank");

    StaticRevisionOutput {
        display_title,
        plain_title,
        subtitle: subtitle.to_string(),
        excerpt,
        minutes,
        is_problem,
        has_lexicon,
        collapsible_count,
        has_collapsible,
        has_blanks,
        toc_items_html: toc_items,
        hero_title_html,
        subtitle_html,
        sections_html,
        lexique_html,
    }
}

/// Renders a revision document into static SEO-indexable HTML fragments, reusing
/// the exact same native Rust lesson renderer as the live SPA.
pub fn render_revision_static_article(
    doc: &Value,
    class_id: &str,
    chapter_id: &str,
    path: &str,
    root_prefix: &str,
) -> StaticRevisionOutput {
    let st = RevisionState {
        class_id: class_id.to_string(),
        chapter_id: chapter_id.to_string(),
        path: path.to_string(),
        all_open: true,
        ..RevisionState::default()
    };
    render_revision_core(doc, &st, false, root_prefix, true)
}

pub fn render_revision_view(
    doc: &Value,
    st: &RevisionState,
    store: &Store,
    is_dark: bool,
    root_prefix: &str,
) -> String {
    let is_ar = store.is_ar();
    let core = render_revision_core(doc, st, is_ar, root_prefix, false);
    let is_problem = core.is_problem;
    let display_title = core.display_title;
    let plain_title = core.plain_title;
    let minutes = core.minutes;
    let toc_items = core.toc_items_html;
    let sections_html = core.sections_html;
    let lexique_html = core.lexique_html;
    let hero_title = core.hero_title_html;
    let sub_html = core.subtitle_html;
    let has_lexicon = core.has_lexicon;

    let toc_lbl = if is_ar { "الفهرس" } else { "Sommaire" };
    let app_lbl = if is_ar { "المظهر" } else { "Apparence" };
    let done_btn_lbl = if is_ar { "تحديد الدرس كمقروء (100%)" } else { "Marquer la fiche comme lue (100%)" };
    let back_prog_lbl = if is_ar { "العودة إلى البرنامج" } else { "Retour au programme" };
    let back_tip = if is_ar { "عودة" } else { "Retour" };
    let opts_tip = if is_ar { "خيارات القراءة" } else { "Options de lecture" };
    let close_tip = if is_ar { "إغلاق" } else { "Fermer" };
    let seyes_lbl = if is_ar { "ورقة مسطرة (Seyès)" } else { "Papier Seyès" };
    let seyes_hint = if is_ar { "تسطير الدفتر" } else { "Quadrillage cahier" };
    let zoom_lbl = if is_ar { "حجم النص" } else { "Taille du texte" };
    let print_lbl = if is_ar { "طباعة / PDF" } else { "Imprimer / PDF" };
    let read_min_lbl = if is_ar { "دقيقة قراءة" } else { "min de lecture" };

    let th = store.theme();
    let seg_idx = match th { "light" => 0, "dark" => 1, _ => 2 };
    let (th_l_lbl, th_d_lbl, th_a_lbl) = if is_ar {
        ("فاتح", "داكن", "تلقائي")
    } else {
        ("Clair", "Sombre", "Auto")
    };
    let th_state = match th {
        "auto" => format!("{th_a_lbl} · {}", if is_dark { th_d_lbl } else { th_l_lbl }),
        "dark" => th_d_lbl.into(),
        _ => th_l_lbl.into(),
    };
    let dom_counts_opt = if st.dom_blank_counts.is_empty() {
        None
    } else {
        Some(&st.dom_blank_counts)
    };
    let topo = json_engine::pedagogy::extract_sheet_topology(doc, &st.path, dom_counts_opt);
    let signals = store.revision_signals(&st.class_id, &st.chapter_id, &st.path);
    let revealed = store.revealed_blanks_for_sheet(&st.class_id, &st.chapter_id, &st.path);
    let legacy_floor = store.revision_pct(&st.class_id, &st.chapter_id, Some(&st.path));
    let assessment = json_engine::pedagogy::evaluate_revision_progress(&topo, &signals, &revealed, legacy_floor);
    let rev_pct = assessment.pct;
    let blanks_pct = assessment.blanks_weighted_pct;
    let stage_attr = esc_attr(assessment.mastery_stage);
    let pct_tip = esc_attr(&assessment.summary_tooltip);
    let sheet_hash_attr = esc_attr(&topo.sheet_hash);
    let back_href = if is_problem {
        format!("#/eleve/{}?tab=problemes", esc_attr(&st.class_id))
    } else {
        format!("#/eleve/{}", esc_attr(&st.class_id))
    };

    let mut page_cls = String::from("page-main page-main--lesson");
    if is_problem { page_cls.push_str(" is-problem-sheet"); }
    if st.all_blanks { page_cls.push_str(" reveal-all-blanks"); }
    let paper_attr = if st.seyes && !is_problem { "seyes" } else { "plain" };
    let lex_ready_attr = if has_lexicon { r#" data-lex-ready="1""# } else { "" };

    let toggle_all_btn = if core.has_collapsible {
        let open_lbl = if is_ar {
            if st.all_open { "طي الكل" } else { "توسيع الكل" }
        } else if st.all_open {
            "Tout replier"
        } else {
            "Tout déplier"
        };
        html! {
            button type="button" class="les-menu__item ar-auto" data-action=(Action::RevToggleAll.as_str()) {
                (PreEscaped(icon("eye", 15, "")))
                span { (open_lbl) }
            }
        }
        .into_string()
    } else {
        String::new()
    };
    let toggle_blanks_btn = if !topo.blanks.is_empty() || core.has_blanks {
        let blank_lbl = if is_ar {
            if st.all_blanks { "إخفاء الفراغات" } else { "إظهار الفراغات" }
        } else if st.all_blanks {
            "Masquer les blancs"
        } else {
            "Révéler les blancs"
        };
        html! {
            button type="button" class="les-menu__item ar-auto" data-action=(Action::RevToggleBlanks.as_str()) {
                (PreEscaped(icon("sparkles", 15, "")))
                span { (blank_lbl) }
            }
        }
        .into_string()
    } else {
        String::new()
    };

    format!(
        r##"<div class="rp no-print" data-brain="1" data-stage="{stage_attr}" style="--rev-pct:{rev_pct};--rev-blanks:{blanks_pct}" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="{rev_pct}" aria-label="{pct_tip}"><i id="les-prog"></i></div>
        <main class="{page_cls}" id="les" data-paper="{paper_attr}" data-stage="{stage_attr}" data-sheet-hash="{sheet_hash_attr}"{lex_ready_attr} style="--les-zoom:{zoom_f};--rev-pct:{rev_pct};--rev-blanks:{blanks_pct}">
          <header class="top no-print">
            <a class="ib" href="{back_href}" aria-label="{back_prog_lbl}" title="{back_tip}">{ico_back}</a>
            <span class="top-meta">{title_inline}</span>
            <span class="cnt">
              <span id="rt">~{minutes} min</span>
              <span id="les-pct" title="{pct_tip}" aria-label="{pct_tip}">{rev_pct}%</span>
              {toc_btn}
              <button type="button" class="ib" id="les-menu-btn" popovertarget="les-menu" aria-label="{opts_tip}" title="{opts_tip}">{ico_more}</button>
            </span>
          </header>

          <div id="toc" popover>
            <div style="display:flex;align-items:center;justify-content:space-between">
              <p class="ctx ar-auto">{toc_lbl}</p>
              <button type="button" class="ib" popovertarget="toc" popovertargetaction="hide" aria-label="{close_tip}">{ico_x}</button>
            </div>
            {toc_items}
          </div>

          <div id="les-menu" popover>
            <div class="les-menu__head">
              <p class="ctx ar-auto">{app_lbl}</p>
              <span class="les-menu__state ar-auto" id="les-theme-state">{th_state}</span>
            </div>
            <div class="les-theme-seg" id="les-theme-seg" role="radiogroup" aria-label="{app_lbl}" style="--seg-idx:{seg_idx}">
              <button type="button" role="radio" class="les-theme-opt ar-auto{cls_l}" {act_theme} data-les-theme="light" aria-checked="{th_l}">{th_l_lbl}</button>
              <button type="button" role="radio" class="les-theme-opt ar-auto{cls_d}" {act_theme} data-les-theme="dark" aria-checked="{th_d}">{th_d_lbl}</button>
              <button type="button" role="radio" class="les-theme-opt ar-auto{cls_a}" {act_theme} data-les-theme="auto" aria-checked="{th_a}">{th_a_lbl}</button>
            </div>
            <div class="les-menu__row">
              <span class="les-menu__row-meta">{ico_grid}<span class="les-menu__row-txt"><span class="les-menu__lbl ar-auto">{seyes_lbl}</span><span class="les-menu__hint ar-auto">{seyes_hint}</span></span></span>
              <button type="button" class="les-switch" role="switch" {act_seyes} aria-checked="{seyes}" aria-label="{seyes_lbl}"></button>
            </div>
            <div class="les-menu__zoom">
              <span class="les-menu__lbl ar-auto">{zoom_lbl}</span>
              <div class="les-menu__stepper">
                <button type="button" id="btn-zoom-out" {act_zoom} data-delta="-10" aria-label="A-"{zoom_out_dis}>A-</button>
                <span id="les-zoom-val">{zoom}%</span>
                <button type="button" id="btn-zoom-in" {act_zoom} data-delta="10" aria-label="A+"{zoom_in_dis}>A+</button>
              </div>
            </div>
            <hr class="les-menu__sep" />
            {toggle_all_btn}
            {toggle_blanks_btn}
            <button type="button" class="les-menu__item ar-auto" {act_print}>{ico_pr}<span>{print_lbl}</span></button>
          </div>

          <header class="revision-hero">
            <h1 class="revision-hero-title" tabindex="-1" data-plain-title="{plain_attr}">{hero_title}</h1>
            {sub_html}
          </header>

          {sections_html}
          {lexique_html}

          <footer class="les-footer no-print">
            <div class="row" style="margin-bottom:10px">
              <button type="button" class="btn primary ar-auto" {act_done}>{ico_chk} {done_btn_lbl}</button>
              <a class="btn ar-auto" href="{back_href}">{back_prog_lbl}</a>
            </div>
            <p class="les-footer__meta ar-auto">{cls_name} · ~{minutes} {read_min_lbl}</p>
          </footer>
          <button type="button" class="les-top-fab no-print" id="les-top-fab" aria-label="Haut de page" title="Haut de page">{ico_up}</button>
        </main>"##,
        act_theme = data_action(Action::RevTheme),
        act_seyes = data_action(Action::RevSeyes),
        act_zoom = data_action(Action::RevZoom),
        act_print = data_action(Action::RevPrint),
        act_done = data_action(Action::RevMarkDone),
        zoom = st.zoom,
        zoom_f = format!("{:.2}", st.zoom as f64 / 100.0),
        zoom_out_dis = if st.zoom <= 80 { " disabled" } else { "" },
        zoom_in_dis = if st.zoom >= 140 { " disabled" } else { "" },
        ico_back = icon("arrow-left", 17, "ico-back"),
        title_inline = render_inline_title(&display_title),
        toc_btn = if !toc_items.is_empty() {
            format!(r##"<button type="button" class="ib" id="les-toc-btn" popovertarget="toc" aria-label="Sommaire" title="Sommaire">{}</button>"##, icon("list", 17, ""))
        } else {
            String::new()
        },
        ico_more = icon("more-vertical", 17, ""),
        ico_x = icon("xmark", 16, ""),
        th_l = th == "light",
        th_d = th == "dark",
        th_a = th == "auto",
        cls_l = if th == "light" { " is-active" } else { "" },
        cls_d = if th == "dark" { " is-active" } else { "" },
        cls_a = if th == "auto" { " is-active" } else { "" },
        seyes = st.seyes,
        ico_grid = icon("grid", 15, ""),
        ico_pr = icon("print", 15, ""),
        ico_chk = icon("circle-check", 16, ""),
        ico_up = icon("arrow-up", 18, ""),
        cls_name = esc(&format_class_name(&st.class_id)),
        plain_attr = esc_attr(&plain_title),
    )
}

fn split_top_level_focus_chunks(raw: &str) -> Vec<String> {
    let mut raw_chunks: Vec<String> = Vec::new();
    let mut cur = String::new();
    let bytes = raw.as_bytes();
    let mut i = 0usize;
    let mut brace_depth = 0usize;
    let mut env_depth = 0usize;
    let mut in_display = false;
    let mut in_inline = false;

    while i < bytes.len() {
        let rest = &raw[i..];
        if rest.starts_with("$$") {
            in_display = !in_display;
            cur.push_str("$$");
            i += 2;
            continue;
        }
        if !in_display && bytes[i] == b'$' {
            let escaped = i > 0 && bytes[i - 1] == b'\\';
            if !escaped {
                in_inline = !in_inline;
            }
            cur.push('$');
            i += 1;
            continue;
        }
        if !in_display && !in_inline {
            if rest.starts_with("\\begin{") {
                env_depth += 1;
                cur.push_str("\\begin{");
                i += 7;
                continue;
            }
            if rest.starts_with("\\end{") {
                env_depth = env_depth.saturating_sub(1);
                cur.push_str("\\end{");
                i += 5;
                continue;
            }
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                // Keep escaped chars together
                let ch = raw[i + 1..].chars().next().unwrap();
                if rest.starts_with("\\par")
                    && brace_depth == 0
                    && env_depth == 0
                    && rest.as_bytes().get(4).map(|b| !b.is_ascii_alphabetic()).unwrap_or(true)
                {
                    let trimmed = cur.trim();
                    if !trimmed.is_empty() {
                        raw_chunks.push(trimmed.to_string());
                    }
                    cur.clear();
                    i += 4;
                    // Skip trailing \smallskip / \medskip / \bigskip
                    loop {
                        let s = raw[i..].trim_start();
                        let skipped = raw[i..].len() - s.len();
                        i += skipped;
                        let mut matched_skip = false;
                        for sk in ["\\smallskip", "\\medskip", "\\bigskip", "\\par"] {
                            if raw[i..].starts_with(sk)
                                && raw[i + sk.len()..].chars().next().map(|c| !c.is_ascii_alphabetic()).unwrap_or(true)
                            {
                                i += sk.len();
                                matched_skip = true;
                                break;
                            }
                        }
                        if !matched_skip {
                            break;
                        }
                    }
                    continue;
                }
                cur.push('\\');
                cur.push(ch);
                i += 1 + ch.len_utf8();
                continue;
            }
            if bytes[i] == b'{' {
                brace_depth += 1;
            } else if bytes[i] == b'}' {
                brace_depth = brace_depth.saturating_sub(1);
            }
        }
        let ch = rest.chars().next().unwrap();
        cur.push(ch);
        i += ch.len_utf8();
    }
    let tail = cur.trim();
    if !tail.is_empty() {
        raw_chunks.push(tail.to_string());
    }

    // Merge dangling colons (e.g., "On obtient :" -> formula) and tiny non-structural fragments
    let mut merged: Vec<String> = Vec::new();
    let mut idx = 0usize;
    while idx < raw_chunks.len() {
        let mut piece = raw_chunks[idx].clone();
        while idx + 1 < raw_chunks.len() {
            let p_trim = piece.trim_end();
            let next_p = &raw_chunks[idx + 1];
            let next_starts_math_or_env = next_p.starts_with("$$")
                || next_p.starts_with("\\begin{")
                || next_p.starts_with("\\[");
            let dangling_intro = p_trim.ends_with(':') && (next_starts_math_or_env || p_trim.len() < 90);
            let tiny_fragment = piece.len() < 42
                && !piece.contains("$$")
                && !piece.contains("\\begin{")
                && !piece.contains("\\boxed");
            if dangling_intro || tiny_fragment {
                piece.push_str("\\par\\smallskip ");
                piece.push_str(next_p);
                idx += 1;
            } else {
                break;
            }
        }
        merged.push(piece);
        idx += 1;
    }
    merged
}

pub fn focus_split_steps(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let base = math_engine::structure::split_solution_steps(trimmed);
    if base.len() >= 2 {
        return base;
    }
    let para_steps = split_top_level_focus_chunks(trimmed);
    if para_steps.len() >= 2 {
        return para_steps;
    }
    if !base.is_empty() {
        base
    } else {
        vec![trimmed.to_string()]
    }
}

pub fn open_focus_for_block(
    doc: &Value,
    target_blk_idx: usize,
    st: &mut RevisionState,
    root_prefix: &str,
) -> bool {
    let Some(sections) = doc["sections"].as_array() else {
        return false;
    };
    let is_problem = st.chapter_id == "problemes"
        || st.path.contains("/problemes/")
        || doc["header"]["category"].as_str() == Some("probleme");
    let base_dir = dir_of_path(&st.path);

    let mut type_counters: std::collections::BTreeMap<&'static str, usize> = std::collections::BTreeMap::new();
    let mut global_blk_idx = 0usize;
    let mut nav: Vec<FocusBlockNav> = Vec::new();
    let mut found = false;

    for sec in sections {
        let blocks = sec["blocks"].as_array().map(Vec::as_slice).unwrap_or_default();
        for blk in blocks {
            global_blk_idx += 1;
            let raw_type = blk["type"].as_str().unwrap_or("text");
            let ctype = canonical_block_type(raw_type);
            let (base_label, kind_code, is_revealable, is_numbered) = block_meta(&ctype);
            let blk_title = blk["title"].as_str().unwrap_or("");
            let content_raw = content_to_string(&blk["content"]);
            let media = &blk["media"];

            let num_suffix = if is_numbered && !is_problem {
                let c = type_counters.entry(base_label).or_insert(0);
                *c += 1;
                format!(" {c}")
            } else {
                String::new()
            };

            let badge_label = if base_label.is_empty() {
                "Mode Focus".to_string()
            } else {
                format!("{base_label}{num_suffix}")
            };

            let is_plain_problem_block = is_problem && matches!(ctype.as_str(), "problem" | "text" | "intro");
            let qst_split = if matches!(ctype.as_str(), "application" | "example") {
                math_engine::analyze::split_question_content(&content_raw)
            } else {
                None
            };
            let is_focusable = !is_plain_problem_block
                && (qst_split.is_some()
                    || is_revealable
                    || matches!(ctype.as_str(), "warning" | "remark" | "application" | "example"));

            if is_focusable {
                nav.push(FocusBlockNav {
                    blk_idx: global_blk_idx,
                    label: badge_label.clone(),
                    kind_code: kind_code.to_string(),
                });
            }

            if global_blk_idx == target_blk_idx {
                found = true;
                st.focus_blk_idx = target_blk_idx;
                st.focus_kind = kind_code.to_string();
                st.focus_ctype = ctype.clone();
                st.focus_badge = badge_label;

                st.focus_title_html = if !blk_title.is_empty() {
                    if is_revealable {
                        let (prefix, focus) = math_engine::socratic::split_socratic_focus(blk_title);
                        let q_text = if !focus.is_empty() {
                            format!(
                                r##"{} <span class="soc-focus">{}</span>"##,
                                format_socratic_lead(&prefix),
                                render_inline_title(&focus)
                            )
                        } else {
                            format_socratic_lead(&prefix)
                        };
                        let qmark = if !focus.is_empty() || blk_title.trim().ends_with('?') {
                            " ?"
                        } else {
                            ""
                        };
                        format!("{q_text}{qmark}")
                    } else {
                        render_inline_title(blk_title)
                    }
                } else {
                    String::new()
                };

                let lexicon = CompiledLexicon::from_doc(doc);
                let hl_focus = |html: String| -> String {
                    match lexicon.as_ref() {
                        Some(lex) => lex.highlight_html(&html),
                        None => html,
                    }
                };
                if let Some((stmt, corr)) = qst_split {
                    let lead_m = media_by_anchor(media, "lead", "application");
                    let content_m = media_by_anchor(media, "content", "application");
                    st.focus_stmt_html = hl_focus(wrap_with_media(
                        &lead_m,
                        &render_math(&stmt),
                        "revision",
                        "default",
                        &base_dir,
                        root_prefix,
                    ));
                    let steps = focus_split_steps(&corr);
                    let steps = if steps.is_empty() { vec![corr] } else { steps };
                    st.focus_steps = steps.iter().map(|s| hl_focus(render_math(s))).collect();
                    st.focus_extra_html = hl_focus(wrap_with_media(&content_m, "", "revision", "default", &base_dir, root_prefix));
                } else {
                    st.focus_stmt_html.clear();
                    let steps = focus_split_steps(&content_raw);
                    let steps = if steps.is_empty() { vec![content_raw.clone()] } else { steps };
                    st.focus_steps = if ctype == "solution" {
                        steps.iter().map(|s| hl_focus(render_structured_solution(s))).collect()
                    } else {
                        steps.iter().map(|s| hl_focus(render_math(s))).collect()
                    };
                    let rem_media = without_anchor(media, "item");
                    st.focus_extra_html = hl_focus(wrap_with_media(&rem_media, "", "revision", "default", &base_dir, root_prefix));
                }

                st.focus_idx = 0;
                st.focus_step_mode = st.focus_steps.len() > 1 && ctype != "warning";
                st.focus_open = true;
            }
        }
    }

    if found {
        st.focus_nav = nav;
    }
    found
}

fn focus_badge_icon(ctype: &str, kind: &str) -> &'static str {
    match (ctype, kind) {
        ("warning", _) | (_, "a") => "warning",
        ("remark", _) => "sparkles",
        ("theorem" | "lemma" | "corollary" | "formula", _) => "square-root",
        ("method", _) | (_, "m") => "sliders",
        ("application" | "example", _) | (_, "e") => "calculator",
        ("proof", _) | (_, "u") => "shield",
        ("summary", _) | (_, "g") => "sparkles",
        _ => "book-open",
    }
}

pub fn render_focus_dialog(st: &RevisionState) -> String {
    let total = st.focus_steps.len().max(1);
    let cur = st.focus_idx.min(total - 1);
    let is_step_mode = st.focus_step_mode && total > 1;
    let pct = if is_step_mode {
        ((cur + 1) * 100) / total
    } else {
        100
    };
    let kind = if st.focus_kind.is_empty() { "d" } else { st.focus_kind.as_str() };
    let badge_ico = icon(focus_badge_icon(&st.focus_ctype, kind), 13, "focus-badge-ico");

    let mode_tag = if st.focus_ctype == "warning" && !is_step_mode {
        "Point de vigilance".to_string()
    } else if total == 1 {
        "Vue ciblée".to_string()
    } else if is_step_mode {
        format!("Étape {} sur {total}", cur + 1)
    } else {
        format!("Vue complète · {total} étapes")
    };

    let mode_toggle_btn = if total > 1 {
        let (lbl, ico_name, active_cls) = if is_step_mode {
            ("Vue complète", "eye", "")
        } else {
            ("Étape par étape", "sliders", " is-active")
        };
        format!(
            r##"<button type="button" class="focus-pill-btn{active_cls}" {} title="Basculer entre l’affichage étape par étape et la vue complète (V)">{ico}<span>{lbl}</span></button>"##,
            data_action(Action::FocusToggleMode),
            ico = icon(ico_name, 13, ""),
        )
    } else {
        String::new()
    };

    let nav_pos = st.focus_nav.iter().position(|n| n.blk_idx == st.focus_blk_idx);
    let block_nav_btns = if st.focus_nav.len() > 1 {
        let prev_blk = nav_pos.and_then(|p| if p > 0 { st.focus_nav.get(p - 1) } else { None });
        let next_blk = nav_pos.and_then(|p| st.focus_nav.get(p + 1));
        let prev_btn = match prev_blk {
            Some(b) => format!(
                r##"<button type="button" class="ib focus-blk-nav" {} data-blk-idx="{}" title="Bloc précédent : {}" aria-label="Bloc précédent : {}">{}</button>"##,
                data_action(Action::FocusNavBlock),
                b.blk_idx,
                esc_attr(&b.label),
                esc_attr(&b.label),
                icon("chevron-left", 15, ""),
            ),
            None => format!(
                r##"<button type="button" class="ib focus-blk-nav" disabled aria-label="Aucun bloc précédent">{}</button>"##,
                icon("chevron-left", 15, ""),
            ),
        };
        let next_btn = match next_blk {
            Some(b) => format!(
                r##"<button type="button" class="ib focus-blk-nav" {} data-blk-idx="{}" title="Bloc suivant : {}" aria-label="Bloc suivant : {}">{}</button>"##,
                data_action(Action::FocusNavBlock),
                b.blk_idx,
                esc_attr(&b.label),
                esc_attr(&b.label),
                icon("chevron-right", 15, ""),
            ),
            None => format!(
                r##"<button type="button" class="ib focus-blk-nav" disabled aria-label="Aucun bloc suivant">{}</button>"##,
                icon("chevron-right", 15, ""),
            ),
        };
        format!(r##"<div class="focus-blk-nav-group" role="group" aria-label="Navigation entre blocs">{prev_btn}{next_btn}</div>"##)
    } else {
        String::new()
    };

    let title_html = if !st.focus_title_html.is_empty() {
        format!(r##"<h2 class="focus-dlg__title">{}</h2>"##, st.focus_title_html)
    } else {
        String::new()
    };

    let stmt_html = if !st.focus_stmt_html.is_empty() {
        format!(
            r##"<div class="focus-stmt"><span class="focus-section-eyebrow">Énoncé</span>{}</div>"##,
            st.focus_stmt_html
        )
    } else {
        String::new()
    };

    let mut steps_html = String::new();
    for (i, step_html) in st.focus_steps.iter().enumerate() {
        let step_cls = if !is_step_mode {
            if total > 1 { "focus-step-unit is-focus-done" } else { "focus-step-unit is-focus-single" }
        } else if i < cur {
            "focus-step-unit is-focus-done"
        } else if i == cur {
            "focus-step-unit is-focus-current"
        } else {
            "focus-step-unit focus-step-hidden"
        };
        let hidden_attrs = if is_step_mode && i > cur {
            format!(
                r##" {} role="button" tabindex="0" title="Cliquez pour révéler l’étape suivante" aria-label="Révéler l’étape suivante""##,
                data_action(Action::FocusNext),
            )
        } else {
            String::new()
        };
        let step_num = if total > 1 {
            format!(r##"<span class="focus-step-idx" aria-hidden="true">{:02}</span>"##, i + 1)
        } else {
            String::new()
        };
        steps_html.push_str(&format!(
            r##"<div class="{step_cls}"{hidden_attrs}>{step_num}<div class="focus-step-body">{step_html}</div></div>"##
        ));
    }

    let sol_wrap = if !st.focus_stmt_html.is_empty() {
        format!(
            r##"<div class="focus-sol"><span class="focus-section-eyebrow">Résolution</span><div class="focus-steps-stack">{steps_html}</div></div>"##
        )
    } else {
        format!(r##"<div class="focus-steps-stack">{steps_html}</div>"##)
    };

    let tap_hint = if is_step_mode && cur + 1 < total {
        r##"<p class="focus-tap-hint">Cliquez sur la suite masquée ou appuyez sur <kbd>→</kbd> / <kbd>Espace</kbd> pour avancer</p>"##
    } else {
        ""
    };

    let dots: String = if is_step_mode && total <= 14 {
        (0..total)
            .map(|i| {
                let cls = if i == cur {
                    "focus-dot is-now"
                } else if i < cur {
                    "focus-dot is-done"
                } else {
                    "focus-dot"
                };
                format!(
                    r##"<button type="button" class="{cls}" {} data-idx="{i}" aria-label="Aller à l’étape {}"></button>"##,
                    data_action(Action::FocusGoto),
                    i + 1
                )
            })
            .collect()
    } else {
        String::new()
    };

    let foot_meta = if is_step_mode {
        format!(
            r##"<div class="focus-foot-meta"><span class="focus-step-label">Étape {} / {total}</span><div class="focus-dots">{dots}</div></div>"##,
            cur + 1
        )
    } else if let Some(pos) = nav_pos {
        format!(
            r##"<div class="focus-foot-meta"><span class="focus-step-label">Bloc {} / {}</span></div>"##,
            pos + 1,
            st.focus_nav.len()
        )
    } else {
        r##"<div class="focus-foot-meta"><span class="focus-step-label">Lecture focalisée</span></div>"##.to_string()
    };

    let controls_html = if is_step_mode {
        let prev_btn = format!(
            r##"<button type="button" class="btn sm focus-nav-btn" {}{}>← Précédent</button>"##,
            data_action(Action::FocusPrev),
            if cur == 0 { " disabled" } else { "" }
        );
        if cur + 1 < total {
            format!(
                r##"{prev_btn}<button type="button" class="btn primary sm focus-next-btn" {}>Étape suivante →</button>"##,
                data_action(Action::FocusNext),
            )
        } else {
            let restart = format!(
                r##"<button type="button" class="btn sm focus-ghost-btn" {} data-idx="0" title="Reprendre depuis l’étape 1">Recommencer</button>"##,
                data_action(Action::FocusGoto),
            );
            let next_or_close = match nav_pos.and_then(|p| st.focus_nav.get(p + 1)) {
                Some(nb) => format!(
                    r##"<button type="button" class="btn primary sm focus-next-btn" {} data-blk-idx="{}" title="Passer à : {}">Bloc suivant →</button>"##,
                    data_action(Action::FocusNavBlock),
                    nb.blk_idx,
                    esc_attr(&nb.label)
                ),
                None => format!(
                    r##"<button type="button" class="btn primary sm focus-next-btn" {}>Terminer</button>"##,
                    data_action(Action::FocusClose),
                ),
            };
            format!("{prev_btn}{restart}{next_or_close}")
        }
    } else {
        let next_blk_btn = match nav_pos.and_then(|p| st.focus_nav.get(p + 1)) {
            Some(nb) => format!(
                r##"<button type="button" class="btn sm focus-nav-btn" {} data-blk-idx="{}">{} →</button>"##,
                data_action(Action::FocusNavBlock),
                nb.blk_idx,
                esc(&nb.label)
            ),
            None => String::new(),
        };
        format!(
            r##"{next_blk_btn}<button type="button" class="btn primary sm focus-next-btn" {}>Fermer</button>"##,
            data_action(Action::FocusClose),
        )
    };

    format!(
        r##"<div class="focus-dlg__prog"><i style="width:{pct}%"></i></div>
          <header class="focus-dlg__head" data-k="{kind_attr}" data-ctype="{ctype_attr}">
            <div class="focus-dlg__id">
              <span class="focus-dlg__badge">{badge_ico}<span>{badge}</span></span>
              <span class="focus-dlg__mode-tag">{mode_tag}</span>
            </div>
            <div class="focus-dlg__head-actions">
              {mode_toggle_btn}
              {block_nav_btns}
              <button type="button" class="ib focus-close-btn" {act_focus_close} aria-label="Fermer le mode Focus" title="Fermer (Échap)">{ico_x}</button>
            </div>
          </header>
          <div class="focus-dlg__body{stepping_cls}">
            {title_html}
            <div class="focus-dlg__content" data-focus-blk-idx="{focus_blk_idx}" data-lex-ready="1">{stmt_html}{sol_wrap}{extra_html}</div>
            {tap_hint}
          </div>
          <footer class="focus-dlg__foot">
            {foot_meta}
            <div class="focus-foot-controls">{controls_html}</div>
          </footer>"##,
        act_focus_close = data_action(Action::FocusClose),
        kind_attr = esc_attr(kind),
        ctype_attr = esc_attr(&st.focus_ctype),
        badge = esc(&st.focus_badge),
        ico_x = icon("xmark", 18, ""),
        stepping_cls = if is_step_mode && cur + 1 < total { " is-stepping" } else { "" },
        focus_blk_idx = st.focus_blk_idx,
        extra_html = st.focus_extra_html,
    )
}

#[cfg(test)]
mod smart_menu_tests {
    use super::*;

    fn mk_state() -> RevisionState {
        RevisionState {
            class_id: "2eme-bac-sc-math".into(),
            chapter_id: "suites-numeriques".into(),
            path: "data/2eme-bac-sc-math/suites-numeriques/revisions/test.json".into(),
            ..RevisionState::default()
        }
    }

    #[test]
    fn hides_toggle_all_and_blanks_when_sheet_has_nothing_to_expand() {
        let doc = json!({
            "header": { "title": "Fiche simple" },
            "sections": [{
                "title": "Introduction",
                "blocks": [
                    { "type": "intro", "content": "Un rappel rapide sans accordéon." },
                    { "type": "example", "content": "Exemple direct sans commande qst : $u_n = n+1$." },
                    { "type": "remark", "content": "Une remarque ouverte en mode Focus." }
                ]
            }]
        });
        let html = render_revision_view(&doc, &mk_state(), &Store::new(), false, "");
        assert!(!html.contains(&data_action(Action::RevToggleAll)), "Tout déplier must be hidden when no <details> exist");
        assert!(!html.contains("Tout déplier"));
        assert!(!html.contains(&data_action(Action::RevToggleBlanks)), "Révéler les blancs must be hidden when no blanks exist");
        assert!(html.contains(&data_action(Action::RevPrint)), "Print action must remain available");
    }

    #[test]
    fn bulk_collapsible_helper_excludes_application_blocks() {
        assert!(!is_bulk_collapsible_block("application", true, false));
        assert!(!is_bulk_collapsible_block("application", false, false));
        assert!(is_bulk_collapsible_block("example", true, false));
        assert!(!is_bulk_collapsible_block("example", false, false));
        assert!(is_bulk_collapsible_block("definition", false, true));
        assert!(is_bulk_collapsible_block("theorem", false, true));
        assert!(!is_bulk_collapsible_block("intro", false, false));
        assert!(!is_bulk_collapsible_block("remark", false, false));
    }

    #[test]
    fn hides_toggle_all_when_only_application_qst_blocks_exist() {
        let doc = json!({
            "header": { "title": "Fiche avec applications uniquement" },
            "sections": [{
                "title": "Applications",
                "blocks": [
                    { "type": "intro", "content": "Un peu de contexte." },
                    { "type": "application", "content": "\\qst{Calculer $2+2$.} On trouve $4$." },
                    { "type": "exercice", "content": "\\question{Calculer $3+3$.} On trouve $6$." }
                ]
            }]
        });
        let mut st = mk_state();
        st.all_open = true;
        let html = render_revision_view(&doc, &st, &Store::new(), false, "");
        assert!(html.contains(r#"<details class="app-sol" data-bulk-exclude="1">"#));
        assert!(!html.contains(r#"<details class="app-sol" data-bulk-exclude="1" open>"#), "application solutions must stay closed during bulk open");
        assert!(!html.contains(&data_action(Action::RevToggleAll)), "Tout déplier must NOT appear when only application blocks are collapsible");
        assert!(!html.contains("Tout déplier"));
        assert!(!html.contains("Tout replier"));
    }

    #[test]
    fn shows_toggle_all_for_non_application_collapsible_blocks_while_excluding_applications() {
        let doc = json!({
            "header": { "title": "Fiche mixte" },
            "sections": [{
                "title": "Cours et applications",
                "blocks": [
                    { "type": "definition", "title": "Suite bornée ?", "content": "Il existe $M$ tel que \\blank{$|u_n| \\le M$}." },
                    { "type": "example", "content": "\\qst{Calculer $u_1$.} On trouve $u_1=2$." },
                    { "type": "application", "content": "\\qst{Calculer $u_2$.} On trouve $u_2=4$." }
                ]
            }]
        });
        let mut st = mk_state();
        st.all_open = true;
        let html = render_revision_view(&doc, &st, &Store::new(), false, "");
        assert!(html.contains(r#"<details class="blk is-socratic" data-k="d" data-t="definition" data-blk-idx="1" open>"#));
        assert!(html.contains(r#"<details class="app-sol" open>"#), "example qst block participates in bulk open");
        assert!(html.contains(r#"<details class="app-sol" data-bulk-exclude="1">"#), "application qst block is excluded from bulk open");
        assert!(html.contains(&data_action(Action::RevToggleAll)));
        assert!(html.contains(&data_action(Action::RevToggleBlanks)));
    }

    #[test]
    fn renders_bilingual_section_heading_with_inline_math() {
        let doc = json!({
            "header": { "title": "Fonctions logarithmes", "titleAr": "الدوال اللوغاريتمية" },
            "sections": [{
                "title": "Propriétés algébriques de $\\ln$",
                "titleAr": "الخاصيات الجبرية للدالة $\\ln$",
                "blocks": [
                    { "type": "intro", "content": "Rappel des relations algébriques." }
                ]
            }]
        });
        let html = render_revision_view(&doc, &mk_state(), &Store::new(), false, "");
        assert!(html.contains(r#"<h2 class="lh has-ar">"#));
        assert!(html.contains(r#"<span class="lh-fr" dir="ltr" lang="fr"><span class="ltr">A.</span><span class="lh-t">"#));
        assert!(html.contains(r#"<span class="lh-ar ar-auto" dir="rtl" lang="ar">"#));
        assert!(html.contains("الخاصيات الجبرية للدالة"));
    }

    #[test]
    fn falls_back_to_express_arabic_title_when_json_omits_title_ar() {
        let doc = json!({
            "header": { "title": "Continuité · Révision Express" },
            "sections": [{
                "id": "cont-express-tvi",
                "title": "Comment prouver qu’une équation admet une solution ?",
                "blocks": [{ "type": "intro", "content": "TVI." }]
            }]
        });
        let html = render_revision_view(&doc, &mk_state(), &Store::new(), false, "");
        assert!(html.contains(r#"<h2 class="lh has-ar">"#));
        assert!(html.contains(r#"<span class="ltr-ar">أ.</span>"#));
        assert!(html.contains("كيف نبيّن أن معادلة تقبل حلاً"));
        assert!(html.contains(r#"<span class="lh-qm" aria-label="؟">?</span>"#));
    }
}
