//! Student modals: Concise Official Curriculum Explorer, Help & Shortcuts, Media Lightbox.
//! Rendered with auto-escaping `maud::html!` templates.

use std::collections::BTreeMap;

use maud::{html, PreEscaped};
use serde_json::Value;

use crate::actions::Action;
use crate::html::{format_class_name, icon};
use crate::math_html::render_math_inline;
use crate::orientation::{
    borrow_chapter_lines, borrow_chapters, borrow_method_tips, borrow_orientation_paths,
};

#[derive(Clone, Debug)]
pub struct OrientationModalState {
    pub open: bool,
    pub class_id: String,
    pub active_tab: String,                  // "programme" | "conseils" | "filieres"
    pub detail_modes: BTreeMap<u32, String>, // chapter_id -> "contents" | "capacities" | "recommendations"
}

impl Default for OrientationModalState {
    fn default() -> Self {
        Self {
            open: false,
            class_id: "2eme-bac-sc-math".into(),
            active_tab: "programme".into(),
            detail_modes: BTreeMap::new(),
        }
    }
}

pub fn render_orientation_chapter_items(class_doc: Option<&Value>, ch_id: u32, mode: &str) -> String {
    let Some(doc) = class_doc else {
        return String::new();
    };
    let lines = borrow_chapter_lines(doc, ch_id, mode);
    html! {
        @for line in lines {
            li {
                span { (PreEscaped(render_math_inline(line))) }
            }
        }
    }
    .into_string()
}

pub fn render_orientation_tab_content(
    st: &OrientationModalState,
    index_doc: Option<&Value>,
    class_doc: Option<&Value>,
    is_ar: bool,
) -> String {
    let loading_lbl = if is_ar { "جاري التحميل…" } else { "Chargement…" };
    let chev = icon("chevron-down", 15, "chev");

    if st.active_tab == "programme" {
        if let Some(doc) = class_doc {
            let chapters = borrow_chapters(doc);
            if chapters.is_empty() {
                let empty_lbl = if is_ar {
                    "البرنامج الرسمي قيد التحديث."
                } else {
                    "Programme en cours de mise à jour."
                };
                return html! {
                    div class="empty" { div class="ar-auto" { (empty_lbl) } }
                }
                .into_string();
            }
            let (m_contents, m_caps, m_recs, grp_aria) = if is_ar {
                ("المحتويات", "القدرات", "توجيهات", "المحاور")
            } else {
                ("Contenus", "Capacités", "Conseils", "Volet")
            };
            html! {
                div class="orient-acc" {
                    @for (idx, item) in chapters.iter().enumerate() {
                        @let mode = st
                            .detail_modes
                            .get(&item.id)
                            .map(String::as_str)
                            .unwrap_or("contents");
                        @let lines = match mode {
                            "capacities" => &item.capacities,
                            "recommendations" if !item.recommendations.is_empty() => &item.recommendations,
                            _ => &item.contents,
                        };
                        @let list_id = format!("orient-ch-list-{}", item.id);
                        @let ch_num = format!("{:02}", idx + 1);
                        details class="cr orient-ch" {
                            summary {
                                span class="cn" aria-hidden="true" { (ch_num) }
                                span class="orient-head" {
                                    b class="orient-title" { (PreEscaped(render_math_inline(item.title))) }
                                }
                                (PreEscaped(&chev))
                            }
                            div class="bx" {
                                div class="orient-choices-wrap" {
                                    div class="orient-choices" role="group" aria-label=(grp_aria) {
                                        button
                                            type="button"
                                            class="ar-auto"
                                            data-action=(Action::OrientMode)
                                            data-ch=(item.id)
                                            data-mode="contents"
                                            aria-pressed=(mode == "contents")
                                        {
                                            (m_contents)
                                        }
                                        button
                                            type="button"
                                            class="ar-auto"
                                            data-action=(Action::OrientMode)
                                            data-ch=(item.id)
                                            data-mode="capacities"
                                            aria-pressed=(mode == "capacities")
                                        {
                                            (m_caps)
                                        }
                                        @if !item.recommendations.is_empty() {
                                            button
                                                type="button"
                                                class="ar-auto"
                                                data-action=(Action::OrientMode)
                                                data-ch=(item.id)
                                                data-mode="recommendations"
                                                aria-pressed=(mode == "recommendations")
                                            {
                                                (m_recs)
                                            }
                                        }
                                    }
                                }
                                ul class="orient-list" id=(list_id) {
                                    @for line in lines {
                                        li { span { (PreEscaped(render_math_inline(line))) } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            .into_string()
        } else {
            html! { div class="empty" { div class="ar-auto" { (loading_lbl) } } }.into_string()
        }
    } else if st.active_tab == "conseils" {
        if index_doc.is_none() {
            return html! { div class="empty" { div class="ar-auto" { (loading_lbl) } } }.into_string();
        }
        let tips = borrow_method_tips(index_doc, &st.class_id);
        html! {
            div class="orient-acc" {
                @for (idx, t) in tips.iter().enumerate() {
                    details class="cr orient-ch orient-ch--tip" {
                        summary {
                            span class="cn" aria-hidden="true" { (format!("{:02}", idx + 1)) }
                            span class="orient-head" {
                                b class="orient-title" { (PreEscaped(render_math_inline(t.title))) }
                                @if !t.summary.is_empty() {
                                    small class="orient-sub" { (PreEscaped(render_math_inline(t.summary))) }
                                }
                            }
                            (PreEscaped(&chev))
                        }
                        @if !t.steps.is_empty() {
                            div class="bx" {
                                ul class="orient-list" {
                                    @for s in &t.steps {
                                        li { span { (PreEscaped(render_math_inline(s))) } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        .into_string()
    } else {
        if index_doc.is_none() {
            return html! { div class="empty" { div class="ar-auto" { (loading_lbl) } } }.into_string();
        }
        let paths = borrow_orientation_paths(index_doc, &st.class_id);
        let access_lbl = if is_ar { "شروط الولوج :" } else { "Accès :" };
        html! {
            div class="orient-acc" {
                @for (idx, p) in paths.iter().enumerate() {
                    details class="cr orient-ch orient-ch--path" {
                        summary {
                            span class="cn" aria-hidden="true" { (format!("{:02}", idx + 1)) }
                            span class="orient-head" {
                                b class="orient-title" { (p.title) }
                                @if !p.tag.is_empty() {
                                    span class="orient-tag" { (p.tag) }
                                }
                            }
                            (PreEscaped(&chev))
                        }
                        div class="bx" {
                            @if !p.description.is_empty() {
                                p class="orient-desc" { (p.description) }
                            }
                            @if !p.requirements.is_empty() {
                                p class="orient-access" {
                                    strong class="ar-auto" { (access_lbl) } " " (p.requirements)
                                }
                            }
                        }
                    }
                }
            }
        }
        .into_string()
    }
}

pub fn render_orientation_modal_body(
    st: &OrientationModalState,
    index_doc: Option<&Value>,
    class_doc: Option<&Value>,
    has_cadre: bool,
    is_ar: bool,
) -> (String, String) {
    let list_html = render_orientation_tab_content(st, index_doc, class_doc, is_ar);
    let (l1, l2, l3, cadre_lbl) = if is_ar {
        ("البرنامج", "المنهجية", "المسالك", "الإطار المرجعي")
    } else {
        ("Programme", "Méthode", "Filières", "Cadre référentiel")
    };
    let tabs_aria = if is_ar { "الأقسام" } else { "Sections" };
    let body = html! {
        div class="orient-shell" {
            div class="orient-tabs" id="orient-tabs" role="tablist" aria-label=(tabs_aria) {
                button
                    type="button"
                    role="tab"
                    class="ar-auto"
                    data-action=(Action::OrientTab)
                    data-otab="programme"
                    aria-selected=(st.active_tab == "programme")
                {
                    (l1)
                }
                button
                    type="button"
                    role="tab"
                    class="ar-auto"
                    data-action=(Action::OrientTab)
                    data-otab="conseils"
                    aria-selected=(st.active_tab == "conseils")
                {
                    (l2)
                }
                button
                    type="button"
                    role="tab"
                    class="ar-auto"
                    data-action=(Action::OrientTab)
                    data-otab="filieres"
                    aria-selected=(st.active_tab == "filieres")
                {
                    (l3)
                }
            }
            div id="orient-list" { (PreEscaped(&list_html)) }
        }
    }
    .into_string();

    let footer = if has_cadre {
        let href = format!("#/eleve/{}/cadre", st.class_id);
        html! {
            a class="btn primary ar-auto" href=(href) data-action=(Action::ModalClose) {
                (cadre_lbl)
            }
        }
        .into_string()
    } else {
        String::new()
    };
    (body, footer)
}

pub fn render_help_modal_body(is_ar: bool) -> String {
    let faq = if is_ar {
        [
            ("الاسترجاع النشط", "فقرات مطوية افتراضياً.", "حاول استحضار كل تعريف أو مبرهنة قبل فتحها. انقر مرتين على أي فقرة لتفعيل وضع التركيز."),
            ("خانات الكشف", "خطوات مخفية للتدريب.", "انقر على خانات « ? » لإظهار خطوة البرهان، أو افتح الكل من قائمة الخيارات."),
            ("التقدم التدريجي", "الدرس ← الاختبار ← التمارين.", "يُفتح الاختبار عند 10\u{00a0}% من الدرس، والتمارين عند 15\u{00a0}% من الاختبار. يمكنك تفعيل الوصول الحر من الإعدادات."),
            ("الاختصارات", "لوحة مفاتيح سريعة.", "الاختبار: <kbd>A</kbd>–<kbd>D</kbd> أو <kbd>1</kbd>–<kbd>4</kbd> و<kbd>Enter</kbd> للتأكيد · <kbd>Ctrl</kbd>+<kbd>B</kbd> للشريط الجانبي · <kbd>Shift</kbd>+<kbd>D</kbd> للمظهر."),
        ]
    } else {
        [
            ("Rappel actif", "Notions repliées par défaut.", "Essayez de formuler chaque définition ou théorème avant de l’ouvrir. Double-cliquez sur un bloc pour passer en mode Focus."),
            ("Zones à révéler", "Étapes masquées.", "Cliquez sur les zones « ? » pour révéler une étape, ou ouvrez tout depuis le menu Options."),
            ("Progression", "Cours → Quiz → Exercices.", "Quiz débloqué à 10\u{00a0}% du cours, exercices à 15\u{00a0}% du quiz. Mode libre disponible dans Paramètres."),
            ("Raccourcis", "Clavier rapide.", "Quiz : <kbd>A</kbd>–<kbd>D</kbd> ou <kbd>1</kbd>–<kbd>4</kbd>, <kbd>Entrée</kbd> valide · <kbd>Ctrl</kbd>+<kbd>B</kbd> barre latérale · <kbd>Maj</kbd>+<kbd>D</kbd> thème."),
        ]
    };
    let chev = icon("chevron-down", 15, "chev");
    let colophon_label = if is_ar { "فكرة وإبداع" } else { "Idée et création" };
    let colophon_cls = if is_ar { "help-colophon is-ar" } else { "help-colophon" };
    html! {
        @for (i, (t, d, b)) in faq.iter().enumerate() {
            details class="cr" name="help-faq" open[i == 0] {
                summary {
                    span class="cn" { (format!("{:02}", i + 1)) }
                    span {
                        b class="ar-auto" { (t) }
                        small class="ar-auto" { (d) }
                    }
                    (PreEscaped(&chev))
                }
                div class="bx" {
                    p class="ar-auto" style="margin:0; font-size:13.5px; line-height:1.58; color:var(--muted)" {
                        (PreEscaped(b))
                    }
                }
            }
        }
        section class=(colophon_cls) aria-label=(colophon_label) {
            div class="help-colophon__ornament" aria-hidden="true" {
                span class="help-colophon__rule" {}
                span class="help-colophon__diamond" {}
                span class="help-colophon__mark" { "α" }
                span class="help-colophon__diamond" {}
                span class="help-colophon__rule help-colophon__rule--end" {}
            }
            p class="help-colophon__kicker ar-auto" { (colophon_label) }
            div class="help-colophon__names" {
                @if is_ar {
                    span class="help-colophon__primary ar-auto" lang="ar" dir="rtl" { "بدوح عبدالمالك" }
                    span class="help-colophon__sep" aria-hidden="true" {}
                    span class="help-colophon__secondary" lang="fr" dir="ltr" { "Boudouh Abdelmalek" }
                } @else {
                    span class="help-colophon__primary" lang="fr" dir="ltr" { "Boudouh Abdelmalek" }
                    span class="help-colophon__sep" aria-hidden="true" {}
                    span class="help-colophon__secondary ar-auto" lang="ar" dir="rtl" { "بدوح عبدالمالك" }
                }
            }
        }
    }
    .into_string()
}

pub fn render_lightbox_html(src: &str, alt: &str, cap: &str) -> String {
    html! {
        div class="media-lb__wrap" {
            button
                class="ib media-lb__close"
                type="button"
                data-action=(Action::LightboxClose)
                aria-label="Fermer"
            {
                (PreEscaped(icon("xmark", 20, "")))
            }
            img
                class="media-lb__img"
                src=(src)
                alt=(alt)
                decoding="async"
                referrerpolicy="no-referrer";
            @if !cap.is_empty() {
                div class="media-lb__cap" { (PreEscaped(render_math_inline(cap))) }
            }
        }
    }
    .into_string()
}

pub fn orientation_subtitle(class_id: &str) -> String {
    format_class_name(class_id)
}
