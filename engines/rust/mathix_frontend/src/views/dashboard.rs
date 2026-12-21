//! Student Dashboard (Apprendre, Examens, Problèmes, Olympiades, Concours) + Cadre Référentiel.
//! Features concise editorial typography and innovative zero-search-bar Smart Facet Filtering (.flt-dock).

use std::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{esc, esc_attr, fmt_pct, format_class_name, icon, theme_toggle_button_compact, url_encode};
use crate::math_html::{render_inline_title, render_math_inline};
use crate::store::{Store, EXERCISE_UNLOCK_THRESHOLD, QUIZ_UNLOCK_THRESHOLD};

/// Onglet, filtres et chapitre ouvert. Sérialisable : une mise à jour silencieuse
/// remplace le moteur et lui rend cet état ; un champ absent ou inconnu garde son défaut.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DashboardState {
    pub active_tab: String,
    // Problèmes smart facets (no search bar)
    pub prob_theme: String,
    pub prob_diff: String,   // "" | "facile" | "moyen" | "difficile"
    pub prob_status: String, // "" | "unread" | "started"
    // Examens smart facets
    pub exam_filter: String, // "" | "themes" | "simulations"
    pub exam_open: String,   // entrée d'accordéon ouverte : "" ou "-" = aucune (tout replié)
    // Olympiades smart facets (no search bar)
    pub oly_scope: String, // "" | "national" | "international" | ...
    pub oly_year: String,  // "" | "2025" | ...
    pub oly_asc: bool,     // false = newest first (default), true = oldest first
    // Concours smart facets
    pub conc_school: String,
    pub conc_kind: String, // "" | "annales" | "themes" | "simulation"
    pub conc_theme: String,
    // Learn tab
    pub open_chapter_id: Option<String>,
    // Cadre smart facets (no search bar)
    pub cadre_domain: String,
    pub cadre_status: String, // "" | "todo" | "done"
}

pub struct DashboardData<'a> {
    pub class_id: &'a str,
    pub class_doc: &'a Value,
    pub problems: Option<&'a Value>,
    pub exams: Option<&'a Value>,
    pub exam_docs: &'a BTreeMap<String, Value>,
    pub olympiads: Option<&'a Value>,
    pub concours: Option<&'a Value>,
    pub concours_schools: Option<&'a Value>,
    pub concours_manifests: Vec<(&'a str, Value)>,
    pub cadre: Option<&'a Value>,
}

fn has_any_array(v: Option<&Value>, keys: &[&str]) -> bool {
    let Some(doc) = v else { return false };
    for k in keys {
        if let Some(arr) = doc.get(*k).and_then(Value::as_array)
            && !arr.is_empty() {
                return true;
            }
    }
    false
}

pub fn dashboard_capabilities(class_id: &str, data: &DashboardData) -> (bool, bool, bool, bool, bool) {
    let has_exams = crate::App::has_examens(class_id) || has_any_array(data.exams, &["examens", "exams"]);
    let has_probs = crate::App::has_problemes(class_id) || has_any_array(data.problems, &["problemes", "problems"]);
    let has_oly = crate::App::has_olympiads(class_id) || has_any_array(data.olympiads, &["items", "olympiads"]);
    let has_conc = crate::App::has_concours(class_id)
        || has_any_array(data.concours_schools, &["schools", "concours"])
        || has_any_array(data.concours, &["concours", "schools"]);
    let has_cadre = crate::App::has_cadre(class_id) || data.cadre.map(|v| !v.is_null()).unwrap_or(false);
    (has_exams, has_probs, has_oly, has_conc, has_cadre)
}

pub fn render_dashboard_panel<'a>(
    data: &DashboardData<'a>,
    st: &DashboardState,
    store: &Store,
) -> (&'static str, String) {
    let class_id = data.class_id;
    let (has_exams, has_probs, has_oly, has_conc, has_cadre) = dashboard_capabilities(class_id, data);

    let is_auth = store.is_authenticated();
    let active_tab = if !is_auth {
        "cours"
    } else {
        match st.active_tab.as_str() {
            "examens" if has_exams => "examens",
            "problemes" if has_probs => "problemes",
            "olympiades" if has_oly => "olympiades",
            "concours" if has_conc => "concours",
            _ => "cours",
        }
    };

    let panel_html = match active_tab {
        "examens" => render_exams_tab(class_id, data.exams, data.exam_docs, has_cadre, data.cadre, st, store),
        "problemes" => render_problems_tab(class_id, data.problems, st, store),
        "olympiades" => render_olympiads_tab(class_id, data.olympiads, st),
        "concours" => render_concours_tab(data, st, store),
        _ => render_learn_tab(class_id, data.class_doc, st, store),
    };

    (active_tab, panel_html)
}

pub fn render_dashboard(data: &DashboardData, st: &DashboardState, store: &Store, is_dark: bool) -> String {
    let is_ar = store.is_ar();
    let class_id = data.class_id;
    let first = store.first_name().trim();
    let greeting = if first.is_empty() {
        if is_ar { "مرحباً".to_string() } else { "Bonjour".to_string() }
    } else if is_ar {
        format!("مرحباً {}", esc(first))
    } else {
        format!("Bonjour {}", esc(first))
    };
    let cls_title = data
        .class_doc
        .get("title")
        .and_then(Value::as_str)
        .map(|s| s.to_string())
        .unwrap_or_else(|| format_class_name(class_id));

    let (has_exams, has_probs, has_oly, has_conc, _) = dashboard_capabilities(class_id, data);
    let (active_tab, panel_html) = render_dashboard_panel(data, st, store);

    let is_auth = store.is_authenticated();
    let tab_lock_ico = if is_auth {
        String::new()
    } else {
        format!(r##"<span class="tab-lock-ico" aria-hidden="true">{}</span>"##, icon("lock", 16, ""))
    };
    let tab_lock_attr = if is_auth {
        ""
    } else if is_ar {
        r##" data-locked="true" title="سجّل دخولك للوصول إلى هذا القسم""##
    } else {
        r##" data-locked="true" title="Connectez-vous pour accéder à cette section""##
    };

    let (t_learn, t_exams, t_probs, t_oly, t_conc) = if is_ar {
        ("التعلّم", "الامتحانات", "المسائل", "الأولمبياد", "المباريات")
    } else {
        ("Apprendre", "Examens", "Problèmes", "Olympiades", "Concours")
    };
    let act_tab = data_action(Action::DashTab);
    let mut tabs_html = format!(
        r##"<button type="button" class="ar-auto" role="tab" {act_tab} data-tab="cours" aria-selected="{sel}">{t_learn}</button>"##,
        sel = active_tab == "cours",
    );
    if has_exams {
        tabs_html.push_str(&format!(
            r##"<button type="button" class="ar-auto" role="tab" {act_tab} data-tab="examens" aria-selected="{sel}"{tab_lock_attr}>{t_exams}{tab_lock_ico}</button>"##,
            sel = active_tab == "examens",
        ));
    }
    if has_probs {
        tabs_html.push_str(&format!(
            r##"<button type="button" class="ar-auto" role="tab" {act_tab} data-tab="problemes" aria-selected="{sel}"{tab_lock_attr}>{t_probs}{tab_lock_ico}</button>"##,
            sel = active_tab == "problemes",
        ));
    }
    if has_oly {
        tabs_html.push_str(&format!(
            r##"<button type="button" class="ar-auto" role="tab" {act_tab} data-tab="olympiades" aria-selected="{sel}"{tab_lock_attr}>{t_oly}{tab_lock_ico}</button>"##,
            sel = active_tab == "olympiades",
        ));
    }
    if has_conc {
        tabs_html.push_str(&format!(
            r##"<button type="button" class="ar-auto" role="tab" {act_tab} data-tab="concours" aria-selected="{sel}"{tab_lock_attr}>{t_conc}{tab_lock_ico}</button>"##,
            sel = active_tab == "concours",
        ));
    }

    let theme_lbl = if is_dark {
        if is_ar { "الوضع الفاتح" } else { "Mode clair" }
    } else if is_ar {
        "الوضع الداكن"
    } else {
        "Mode sombre"
    };
    let theme_btn = theme_toggle_button_compact(is_dark, theme_lbl);
    let google_chip = if store.active_user().is_some() {
        String::new()
    } else {
        let login_lbl = if is_ar { "تسجيل الدخول" } else { "Se connecter" };
        let quota = store.guest_class_quota(class_id, data.class_doc);
        let login_tip = if let Some(ref ct) = quota.claimed_ch_title {
            let clean_t = math_engine::analyze::plain_title(ct);
            if is_ar {
                format!("الفصل المجاني المفعّل : « {clean_t} » (1/1 في هذا المستوى) · سجّل دخولك لفتح كل الفصول")
            } else {
                format!("Chapitre offert actif : « {clean_t} » (1/1 dans cette classe) · Connectez-vous pour tout débloquer")
            }
        } else if is_ar {
            "دخول بدون حساب : فصل واحد كامل من اختيارك في هذا المستوى (الملخص، الاختبار والتمارين)".into()
        } else {
            "Accès sans compte : 1 chapitre complet au choix dans cette classe (cours, quiz et exercices)".into()
        };
        format!(
            r##"<a class="google-auth-btn google-auth-btn--sm ar-auto" href="#/connexion" {act} title="{tip}" data-tip="{tip}"><span>{login_lbl}</span></a>"##,
            act = data_action(Action::GoLogin),
            tip = esc_attr(&login_tip),
        )
    };

    format!(
        r##"<main class="page-main" id="dash">
          <header class="hero-header hero-header--compact">
            <div class="hero-top">
              {crumb}
              <div class="hero-actions">
                {google_chip}
                {theme_btn}
              </div>
            </div>
            <h1 id="hi" class="ar-auto" data-greet="1" tabindex="-1">{greeting}{dot}</h1>
          </header>
          <div class="tabs" id="nav-tabs" role="tablist" aria-label="Sections">
            <span class="morph-pill" aria-hidden="true"></span>
            {tabs_html}
          </div>
          <section id="dash-panel" data-tab="{active_tab}" role="tabpanel">{panel_html}</section>
        </main>"##,
        crumb = class_crumb(class_id, &cls_title, is_ar),
        dot = if is_ar { "" } else { r#"<i class="hi-dot" aria-hidden="true">.</i>"# },
    )
}

/// Niveau et filière d'une classe, pour le fil d'Ariane de l'en-tête :
/// « 2e Bac / Sciences Expérimentales », « الثانية باكالوريا / علوم تجريبية ».
pub(super) fn class_crumb_parts(class_id: &str, title: &str, is_ar: bool) -> (String, String) {
    if is_ar {
        let ar = match class_id {
            "tronc-commun-sc" => Some(("الجذع المشترك", "علمي")),
            "1ere-annee-college" => Some(("الإعدادي", "السنة الأولى")),
            "2eme-annee-college" => Some(("الإعدادي", "السنة الثانية")),
            "3eme-annee-college" => Some(("الإعدادي", "السنة الثالثة")),
            "1ere-bac-sc-ex" => Some(("الأولى باكالوريا", "علوم تجريبية")),
            "1ere-bac-sc-math" => Some(("الأولى باكالوريا", "علوم رياضية")),
            "2eme-bac-sc-ex" => Some(("الثانية باكالوريا", "علوم تجريبية")),
            "2eme-bac-sc-math" => Some(("الثانية باكالوريا", "علوم رياضية")),
            _ => None,
        };
        if let Some((n, f)) = ar {
            return (n.to_string(), f.to_string());
        }
    }
    let t = title.trim();
    if let Some(i) = t.find(" Bac ") {
        return (t[..i + 4].to_string(), t[i + 5..].trim().to_string());
    }
    if let Some(rest) = t.strip_prefix("Tronc Commun ").or_else(|| t.strip_prefix("Tronc commun ")) {
        return ("Tronc commun".to_string(), rest.trim().to_string());
    }
    if let Some(year) = t.strip_suffix(" année collégiale") {
        return ("Collège".to_string(), format!("{} année", year.trim()));
    }
    (t.to_string(), String::new())
}

/// Ordinal à la française en tête de libellé : « 2e Bac » → 2<sup>e</sup>&nbsp;Bac,
/// « 1re année » → 1<sup>re</sup>&nbsp;année. « 2ème » et « 1ère », fautifs mais courants
/// dans les titres saisis, prennent la même forme ; le reste est échappé tel quel.
pub(crate) fn ordinal_html(text: &str) -> String {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 {
        let rest = &text[digits..];
        for (written, suf) in [("re", "re"), ("er", "er"), ("e", "e"), ("ère", "re"), ("ème", "e")] {
            if let Some(after) = rest.strip_prefix(written).and_then(|r| r.strip_prefix(' ')) {
                return format!("{}<sup>{suf}</sup>&nbsp;{}", &text[..digits], esc(after.trim_start()));
            }
        }
    }
    esc(text)
}

/// Étiquette de la classe, en tête de l'accueil : fil d'Ariane discret à la
/// Notion (texte gris, sans fond) ; un clic ouvre les paramètres pour changer
/// de classe.
fn class_crumb(class_id: &str, title: &str, is_ar: bool) -> String {
    let (niv, fil) = class_crumb_parts(class_id, title, is_ar);
    let tip = if is_ar { "تغيير المستوى" } else { "Changer de classe" };
    // Forme courte de la filière, montrée quand la barre manque de place.
    let court = match fil.as_str() {
        "Sciences Expérimentales" => Some("Sc. Exp."),
        "Sciences Mathématiques" => Some("Sc. Math."),
        _ => None,
    };
    let fil_html = match (fil.is_empty(), court) {
        (true, _) => String::new(),
        (false, Some(c)) => format!(
            r#"<span class="hk-fil hk-long">{}</span><span class="hk-fil hk-court" aria-hidden="true">{c}</span>"#,
            ordinal_html(&fil)
        ),
        (false, None) => format!(r#"<span class="hk-fil">{}</span>"#, ordinal_html(&fil)),
    };
    format!(
        r#"<button type="button" class="hero-kicker ar-auto" {act} title="{tip}" aria-label="{label} · {tip}"><span class="hk-niv">{niv}</span>{fil_html}</button>"#,
        act = data_action(Action::OpenSettings),
        label = esc_attr(format!("{niv} {fil}").trim()),
        niv = ordinal_html(&niv),
    )
}

fn render_learn_tab(
    class_id: &str,
    class_doc: &Value,
    st: &DashboardState,
    store: &Store,
) -> String {
    let chapters = class_doc
        .get("chapters")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();

    let is_ar = store.is_ar();
    let is_auth = store.is_authenticated();
    let quota = store.guest_class_quota(class_id, class_doc);
    let has_claimed = quota.claimed_ch_id.is_some();
    let acct_cta = if is_ar { "دخول" } else { "Connexion" };
    let acct_req = if is_ar { "يتطلب حساب" } else { "Compte requis" };
    let lock_title_attr = if is_ar {
        "سجّل دخولك لفتح هذا العنصر"
    } else {
        "Connectez-vous pour débloquer cet élément"
    };
    let lbl_rev = if is_ar { "ملخص الدرس" } else { "Fiche de cours" };
    let lbl_quiz = if is_ar { "اختبار" } else { "Quiz" };
    let lbl_exo = if is_ar { "تمارين" } else { "Exercices" };
    let account_lock_row = |label: &str, detail: &str, reason: &str| -> String {
        let step_ico = match reason {
            "revision" => "book-open",
            "quiz" => "quiz",
            "exercices" => "edit",
            _ => "lock",
        };
        format!(
            r##"<li data-kind="{reason}" class="stp l stp--account" data-locked="true" title="{lock_title_attr}">
              <span class="si" aria-hidden="true">{ico}</span>
              <span class="tx"><b class="ar-auto">{label}</b><small class="ar-auto">{detail}</small></span>
              <button type="button" class="stp-btn stp-btn--acct ar-auto" {act} data-reason="{reason}">{acct_cta}</button>
            </li>"##,
            ico = icon(step_ico, 22, ""),
            act = data_action(Action::RequireAccount),
        )
    };

    let mut chapter_rows = String::new();

    let open_id_valid = st.open_chapter_id.as_deref().and_then(|oid| {
        if oid.is_empty() {
            Some("")
        } else if chapters
            .iter()
            .any(|c| c.get("id").and_then(Value::as_str) == Some(oid))
        {
            Some(oid)
        } else {
            None
        }
    });

    for (idx, ch) in chapters.iter().enumerate() {
        let ch_id = ch.get("id").and_then(Value::as_str).unwrap_or("");
        let title = ch.get("title").and_then(Value::as_str).unwrap_or(ch_id);
        let revisions = ch.get("revisions").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        let quizzes = ch.get("quizzes").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        let has_exercises = ch.get("hasExercises").and_then(Value::as_bool).unwrap_or(true);

        let rev_pct = store.revision_pct(class_id, ch_id, None);
        let quiz_best = store.quiz_best_pct(class_id, ch_id);
        let quiz_ans = store.quiz_answered_pct(class_id, ch_id);
        let ex_done = store.count_exercises_done(class_id, ch_id);
        let quiz_attempt = store.quiz_attempt_progress(class_id, ch_id);
        let ex_started = ex_done > 0 || store.has_exercise_activity(class_id, ch_id);
        let ex_total_known = ch.get("exerciseCount").and_then(Value::as_u64);
        let (quiz_open, ex_open) = store.unlock_state(class_id, ch_id, title);

        let ex_total_est = if has_exercises {
            ch.get("exerciseCount")
                .and_then(Value::as_u64)
                .unwrap_or((ex_done as u64).max(4))
        } else {
            0
        };
        // Répétition espacée : un chapitre réussi mais dont la rétention estimée est passée sous
        // le seuil (ou fragilisé par des échecs récents) est signalé dans les éléments existants
        // (étape Quiz « Réviser »), au lieu d'afficher « terminé » indéfiniment.
        let review_due = store
            .chapter_retention(class_id, ch_id)
            .filter(|r| matches!(r.status, "a-revoir" | "fragile"));

        let pct_res = json_engine::domain::op_chapter_pct(&json!({
            "hasRevision": !revisions.is_empty(),
            "hasQuiz": !quizzes.is_empty(),
            "exerciseTotal": ex_total_est,
            "revPct": rev_pct,
            "quizSubmitted": quiz_best.is_some(),
            "quizAnsweredPct": quiz_ans,
            "exercisesDone": ex_done
        }));
        let ch_pct = pct_res.get("pct").and_then(Value::as_u64).unwrap_or(rev_pct);

        let is_guest_claimed = !is_auth && quota.claimed_ch_id.as_deref() == Some(ch_id);
        let is_chapter_allowed = is_auth || !has_claimed || is_guest_claimed;

        // Tout est replié par défaut : seule l'entrée que l'élève a ouverte se déplie.
        let is_open = matches!(open_id_valid, Some(open_id) if !open_id.is_empty() && open_id == ch_id);

        let mut steps_html = String::new();

        // 1. Revision sheets (toutes les fiches du chapitre offert sont accessibles en accès sans compte)
        if let Some(first_rev) = revisions.first() {
            let r_path = first_rev.get("path").and_then(Value::as_str).unwrap_or("");
            if is_auth || store.is_guest_allowed_revision(class_id, class_doc, ch_id, r_path) {
                let (st_attr, si_cls, cta_attr, cta_lbl, sub_txt) = if rev_pct >= 80 {
                    ("d", "si u d", "d", if is_ar { "مراجعة" } else { "Relire" }, format!("{} · {}", if is_ar { "مقروء" } else { "Lu" }, fmt_pct(rev_pct as f64)))
                } else if rev_pct > 0 {
                    ("p", "si u p", "p", if is_ar { "متابعة" } else { "Continuer" }, format!("{} · {}", if is_ar { "قيد القراءة" } else { "En cours" }, fmt_pct(rev_pct as f64)))
                } else if !is_auth {
                    ("", "si u", "", if is_ar { "قراءة" } else { "Lire" }, if is_ar { "تذكير نشط · مجاني" } else { "Rappel actif · Offert" }.into())
                } else {
                    ("", "si u", "", if is_ar { "قراءة" } else { "Lire" }, if is_ar { "تذكير نشط" } else { "Rappel actif" }.into())
                };
                steps_html.push_str(&format!(
                    r##"<li data-kind="revision" class="stp" data-state="{st_attr}">
                      <span class="{si_cls}" aria-hidden="true">{ico}</span>
                      <span class="tx"><b class="ar-auto">{lbl_rev}</b><small class="ar-auto">{sub_txt}</small></span>
                      <a class="stp-btn ar-auto" data-cta="{cta_attr}" href="#/eleve/{cid}/revision/{chid}/{rpath}">{cta_lbl}</a>
                    </li>"##,
                    ico = icon("book-open", 22, ""),
                    cid = esc_attr(class_id),
                    chid = esc_attr(ch_id),
                    rpath = esc_attr(r_path),
                ));
            } else {
                steps_html.push_str(&account_lock_row(lbl_rev, acct_req, "revision"));
            }
            for (k, extra) in revisions.iter().enumerate().skip(1) {
                let ep = extra.get("path").and_then(Value::as_str).unwrap_or("");
                let et = extra.get("title").and_then(Value::as_str).unwrap_or("Complément");
                if is_auth || store.is_guest_allowed_revision(class_id, class_doc, ch_id, ep) {
                    let epct = store.revision_pct(class_id, ch_id, Some(ep));
                    let (ea, esi, ec, elbl) = if epct >= 80 {
                        ("d", "si u d", "d", if is_ar { "مراجعة" } else { "Relire" })
                    } else if epct > 0 {
                        ("p", "si u p", "p", if is_ar { "متابعة" } else { "Continuer" })
                    } else {
                        ("", "si u", "", if is_ar { "قراءة" } else { "Lire" })
                    };
                    steps_html.push_str(&format!(
                        r##"<li data-kind="revision" class="stp" data-state="{ea}">
                          <span class="{esi}" aria-hidden="true">{ico}</span>
                          <span class="tx"><b>Fiche {} · {}</b><small>{}</small></span>
                          <a class="stp-btn ar-auto" data-cta="{ec}" href="#/eleve/{cid}/revision/{chid}/{ep}">{elbl}</a>
                        </li>"##,
                        k + 1,
                        render_inline_title(et),
                        if epct >= 80 {
                            format!("{} · {}", if is_ar { "مقروء" } else { "Lu" }, fmt_pct(epct as f64))
                        } else if epct > 0 {
                            format!("{} · {}", if is_ar { "قيد القراءة" } else { "En cours" }, fmt_pct(epct as f64))
                        } else {
                            "Complément".into()
                        },
                        ico = icon("book-open", 22, ""),
                        cid = esc_attr(class_id),
                        chid = esc_attr(ch_id),
                        ep = esc_attr(ep),
                    ));
                } else {
                    let lbl = format!("Fiche {} · {}", k + 1, render_inline_title(et));
                    steps_html.push_str(&account_lock_row(&lbl, acct_req, "revision"));
                }
            }
        }

        // 2. Quizzes (quiz complet du chapitre offert accessible en accès sans compte)
        if let Some(first_qz) = quizzes.first() {
            let q_path = first_qz.get("path").and_then(Value::as_str).unwrap_or("");
            if !is_auth {
                if store.is_guest_allowed_quiz(class_id, class_doc, ch_id, q_path) {
                    let (st_attr, si_cls, cta_attr, cta_lbl, sub_txt) =
                        quiz_step_state(is_ar, quiz_best, quiz_attempt, review_due.is_some(), true);
                    steps_html.push_str(&format!(
                        r##"<li data-kind="quiz" class="stp" data-state="{st_attr}">
                          <span class="{si_cls}" aria-hidden="true">{ico}</span>
                          <span class="tx"><b class="ar-auto">{lbl_quiz}</b><small class="ar-auto">{sub_txt}</small></span>
                          <a class="stp-btn ar-auto" data-cta="{cta_attr}" href="#/eleve/{cid}/quiz/{chid}/{qpath}">{cta_lbl}</a>
                        </li>"##,
                        ico = icon("quiz", 22, ""),
                        cid = esc_attr(class_id),
                        chid = esc_attr(ch_id),
                        qpath = esc_attr(q_path),
                    ));
                } else {
                    steps_html.push_str(&account_lock_row(lbl_quiz, acct_req, "quiz"));
                }
            } else if quiz_open {
                let (st_attr, si_cls, cta_attr, cta_lbl, sub_txt) =
                    quiz_step_state(is_ar, quiz_best, quiz_attempt, review_due.is_some(), false);
                steps_html.push_str(&format!(
                    r##"<li data-kind="quiz" class="stp" data-state="{st_attr}">
                      <span class="{si_cls}" aria-hidden="true">{ico}</span>
                      <span class="tx"><b class="ar-auto">{lbl_quiz}</b><small class="ar-auto">{sub_txt}</small></span>
                      <a class="stp-btn ar-auto" data-cta="{cta_attr}" href="#/eleve/{cid}/quiz/{chid}/{qpath}">{cta_lbl}</a>
                    </li>"##,
                    ico = icon("quiz", 22, ""),
                    cid = esc_attr(class_id),
                    chid = esc_attr(ch_id),
                    qpath = esc_attr(q_path),
                ));
            } else {
                let lock_tag = if is_ar { "مقفل" } else { "Verrouillé" };
                let lock_sub = if is_ar {
                    format!("ابتداءً من {QUIZ_UNLOCK_THRESHOLD}&nbsp;% من الدرس")
                } else {
                    format!("Dès {QUIZ_UNLOCK_THRESHOLD}&nbsp;% du cours")
                };
                steps_html.push_str(&format!(
                    r##"<li data-kind="quiz" class="stp l" aria-disabled="true" title="Lisez {QUIZ_UNLOCK_THRESHOLD}&nbsp;% du cours pour débloquer">
                      <span class="si l" aria-hidden="true">{lock}</span>
                      <span class="tx"><b class="ar-auto">{lbl_quiz}</b><small class="ar-auto">{lock_sub}</small></span>
                      <span class="stp-lock-tag ar-auto">{lock_tag}</span>
                    </li>"##,
                    lock = icon("lock", 22, ""),
                ));
            }
        }

        // 3. Exercises (toute la série du chapitre offert est accessible en accès sans compte)
        if has_exercises {
            if !is_auth {
                if store.is_guest_allowed_exercise_chapter(class_id, class_doc, ch_id) {
                    let (st_attr, si_cls, cta_attr, cta_lbl, sub_txt) =
                        exercise_step_state(is_ar, ex_done, ex_total_known, ex_started, true);
                    steps_html.push_str(&format!(
                        r##"<li data-kind="exercices" class="stp" data-state="{st_attr}">
                          <span class="{si_cls}" aria-hidden="true">{ico}</span>
                          <span class="tx"><b class="ar-auto">{lbl_exo}</b><small class="ar-auto">{sub_txt}</small></span>
                          <a class="stp-btn ar-auto" data-cta="{cta_attr}" href="#/eleve/{cid}/exercices/{chid}">{cta_lbl}</a>
                        </li>"##,
                        ico = icon("edit", 22, ""),
                        cid = esc_attr(class_id),
                        chid = esc_attr(ch_id),
                    ));
                } else {
                    steps_html.push_str(&account_lock_row(lbl_exo, acct_req, "exercices"));
                }
            } else if ex_open {
                let (st_attr, si_cls, cta_attr, cta_lbl, sub_txt) =
                    exercise_step_state(is_ar, ex_done, ex_total_known, ex_started, false);
                steps_html.push_str(&format!(
                    r##"<li data-kind="exercices" class="stp" data-state="{st_attr}">
                      <span class="{si_cls}" aria-hidden="true">{ico}</span>
                      <span class="tx"><b class="ar-auto">{lbl_exo}</b><small class="ar-auto">{sub_txt}</small></span>
                      <a class="stp-btn ar-auto" data-cta="{cta_attr}" href="#/eleve/{cid}/exercices/{chid}">{cta_lbl}</a>
                    </li>"##,
                    ico = icon("edit", 22, ""),
                    cid = esc_attr(class_id),
                    chid = esc_attr(ch_id),
                ));
            } else {
                let lock_tag = if is_ar { "مقفل" } else { "Verrouillé" };
                let lock_sub = if is_ar {
                    format!("ابتداءً من {EXERCISE_UNLOCK_THRESHOLD}&nbsp;% من الاختبار")
                } else {
                    format!("Dès {EXERCISE_UNLOCK_THRESHOLD}&nbsp;% du quiz")
                };
                steps_html.push_str(&format!(
                    r##"<li data-kind="exercices" class="stp l" aria-disabled="true" title="Complétez {EXERCISE_UNLOCK_THRESHOLD}&nbsp;% du quiz pour débloquer">
                      <span class="si l" aria-hidden="true">{lock}</span>
                      <span class="tx"><b class="ar-auto">{lbl_exo}</b><small class="ar-auto">{lock_sub}</small></span>
                      <span class="stp-lock-tag ar-auto">{lock_tag}</span>
                    </li>"##,
                    lock = icon("lock", 22, ""),
                ));
            }
        }

        mark_next_step(&mut steps_html, quiz_attempt.is_some());

        let prog_attr = if ch_pct >= 100 {
            r#" data-prog="done""#
        } else if ch_pct > 0 {
            r#" data-prog="active""#
        } else {
            ""
        };
        let guest_cls = if !is_auth && !is_chapter_allowed {
            " is-guest-locked"
        } else if is_guest_claimed {
            " is-guest-claimed"
        } else {
            ""
        };

        let class_pilot = store.class_pilot(class_id);
        let is_piloted_ch = class_pilot
            .and_then(|p| p.get("chapterId"))
            .and_then(Value::as_str)
            == Some(ch_id);

        let mut ch_badge_html = if is_guest_claimed {
            let tag = if is_ar { "مجاني" } else { "Offert" };
            let tag_tip = if is_ar {
                "الفصل المجاني المفعّل (1/1 في هذا المستوى) · الملخص والاختبار والتمارين متاحة بالكامل"
            } else {
                "Chapitre offert actif (1/1 dans cette classe) · Cours, quiz et exercices complets"
            };
            format!(r##"<span class="ch-trial-tag ar-auto" title="{tag_tip}">{tag}</span>"##)
        } else {
            String::new()
        };
        if is_piloted_ch {
            let p_tag = if is_ar { "في القسم" } else { "En cours" };
            let p_dl = class_pilot
                .and_then(|p| p.get("deadline"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let p_tip = if p_dl.is_empty() {
                if is_ar {
                    "الفصل المقرّر حالياً من طرف الأستاذ"
                } else {
                    "Chapitre actuellement suivi en classe"
                }
                .to_string()
            } else if is_ar {
                format!("الفصل المقرّر حالياً · الأجل : {p_dl}")
            } else {
                format!("Chapitre actuellement suivi en classe · Échéance : {p_dl}")
            };
            ch_badge_html.push_str(&format!(
                r##"<span class="ch-pilot-tag ar-auto" title="{}">{p_tag}</span>"##,
                esc_attr(&p_tip)
            ));
        }
        let locked_ch_tip = if !is_auth && !is_chapter_allowed {
            let active_t = quota
                .claimed_ch_title
                .as_deref()
                .map(math_engine::analyze::plain_title)
                .filter(|s| !s.trim().is_empty());
            match (is_ar, active_t) {
                (true, Some(t)) => format!(
                    "الدخول بدون حساب محدود في فصل واحد لكل مستوى (« {t} » مفعّل حالياً) · سجّل دخولك لفتح كل الفصول"
                ),
                (true, None) => "الدخول بدون حساب محدود في فصل واحد لكل مستوى · سجّل دخولك لفتح كل الفصول".into(),
                (false, Some(t)) => format!(
                    "Accès sans compte limité à 1 chapitre par classe (« {t} » actif) · Connectez-vous pour tout débloquer"
                ),
                (false, None) => "Accès sans compte limité à 1 chapitre par classe · Connectez-vous pour tout débloquer".into(),
            }
        } else {
            String::new()
        };
        let head_tip_attr = if !locked_ch_tip.is_empty() {
            format!(r#" title="{}""#, esc_attr(&locked_ch_tip))
        } else if !is_auth && !has_claimed {
            let open_tip = if is_ar {
                "دخول بدون حساب : اختر فصلاً واحداً مجانياً في هذا المستوى (الملخص، الاختبار والتمارين)"
            } else {
                "Accès sans compte : 1 chapitre complet au choix dans cette classe (cours, quiz et exercices)"
            };
            format!(r#" title="{}""#, esc_attr(open_tip))
        } else {
            String::new()
        };
        let rside_meta_html = if !is_auth && !is_chapter_allowed {
            let lock_ico = format!(
                r##"<span class="ch-lock-ico" aria-hidden="true" title="{tip}">{ico}</span>"##,
                tip = esc_attr(&locked_ch_tip),
                ico = icon("lock", 19, ""),
            );
            if ch_pct > 0 {
                format!("{lock_ico}<span>{ch_pct}&nbsp;%</span>")
            } else {
                lock_ico
            }
        } else {
            format!("<span>{ch_pct}&nbsp;%</span>")
        };

        let pilot_note_html = if is_piloted_ch {
            let p_note = class_pilot
                .and_then(|p| p.get("note"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let p_dl = class_pilot
                .and_then(|p| p.get("deadline"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if p_note.is_empty() && p_dl.is_empty() {
                String::new()
            } else {
                let lbl = if is_ar { "توجيه الأستاذ" } else { "Consigne" };
                let dl_part = if p_dl.is_empty() {
                    String::new()
                } else if is_ar {
                    format!(" · الأجل : {}", esc(p_dl))
                } else {
                    format!(" · Échéance : {}", esc(p_dl))
                };
                format!(
                    r##"<p class="ch-pilot-note ar-auto"><strong>{lbl}{dl_part}</strong>{sep}{}</p>"##,
                    esc(p_note),
                    sep = if p_note.is_empty() { "" } else { " — " },
                )
            }
        } else {
            String::new()
        };

        chapter_rows.push_str(&format!(
            r##"<li class="ch{open_cls}{guest_cls}" data-ch-id="{chid}"{prog_attr} style="--i:{idx}">
              <button type="button" class="head" {act_ch} data-ch="{chid}" aria-expanded="{is_open}"{head_tip_attr}>
                <span class="node" style="--ch-p:{ch_pct}" aria-hidden="true">
                  <svg class="node-ring" viewBox="0 0 38 38"><circle class="node-track" cx="19" cy="19" r="17"/><circle class="node-arc" cx="19" cy="19" r="17" pathLength="100"/></svg>
                  <span class="node-n">{num}</span>
                </span>
                <span class="head-main">
                  <span class="ttl">{title_html}</span>
                  {ch_badge_html}
                </span>
                <span class="rside">
                  {rside_meta_html}
                  {chev}
                </span>
              </button>
              <div class="panel"><div class="panel-in">{pilot_note_html}<ul class="steps">{steps_html}</ul></div></div>
            </li>"##,
            act_ch = data_action(Action::DashToggleChapter),
            open_cls = if is_open { " open" } else { "" },
            chid = esc_attr(ch_id),
            num = idx + 1,
            title_html = render_inline_title(title),
            chev = icon("chevron-down", 14, "chev"),
        ));
    }

    if chapters.is_empty() {
        return format!(
            r##"<div class="empty">{}<div>Aucun chapitre publié.</div></div>"##,
            icon("book-open", 24, "")
        );
    }

    let prog_title = if is_ar { "البرنامج الدراسي" } else { "Programme" };
    format!(
        r##"<div class="sec sec--prog">
            <h2 class="ar-auto">{prog_title}</h2>
          </div>
          <ol class="path">{chapter_rows}</ol>"##,
    )
}

/* ═══════════════════════════ PROBLÈMES (SMART FACET DOCK) ═══════════════════════════ */

fn norm_difficulty(raw: &str) -> &'static str {
    let l = raw.trim().to_lowercase();
    if l.starts_with("facil") || l == "easy" || l == "1" {
        "facile"
    } else if l.starts_with("diffic") || l == "hard" || l == "3" || l.starts_with("avanc") {
        "difficile"
    } else if l.starts_with("moy") || l == "medium" || l == "2" {
        "moyen"
    } else {
        ""
    }
}

fn diff_display(code: &str) -> &'static str {
    match code {
        "facile" => "Facile",
        "moyen" => "Moyen",
        "difficile" => "Difficile",
        _ => "",
    }
}

pub fn render_problems_view(
    class_id: &str,
    problems_doc: Option<&Value>,
    st: &DashboardState,
    store: &Store,
) -> String {
    let list = problems_doc
        .and_then(|d| d.get("problemes").or_else(|| d.get("problems")))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if list.is_empty() {
        return format!(r##"<div class="empty">{}<div>Aucun problème publié.</div></div>"##, icon("compass", 22, ""));
    }

    // Build theme map & order
    let mut theme_labels: BTreeMap<String, String> = BTreeMap::new();
    let mut theme_order: Vec<String> = Vec::new();
    if let Some(arr) = problems_doc.and_then(|d| d.get("themes")).and_then(Value::as_array) {
        for t in arr {
            if let Some(id) = t.get("id").and_then(Value::as_str) {
                let name = t.get("name").and_then(Value::as_str).unwrap_or(id);
                theme_labels.insert(id.to_string(), name.to_string());
                theme_order.push(id.to_string());
            }
        }
    }
    if theme_order.is_empty() {
        let themes_val = json_engine::domain::op_problem_themes(&json!({ "problems": list }));
        if let Some(arr) = themes_val.get("themes").and_then(Value::as_array) {
            for v in arr {
                if let Some(s) = v.as_str() {
                    theme_labels.insert(s.to_string(), s.to_string());
                    theme_order.push(s.to_string());
                }
            }
        }
    }

    // Analyze available difficulties & progress across list
    let mut present_diffs: BTreeSet<&'static str> = BTreeSet::new();
    let mut any_started = false;
    for p in list {
        let d = norm_difficulty(p.get("difficulty").and_then(Value::as_str).unwrap_or(""));
        if !d.is_empty() {
            present_diffs.insert(d);
        }
        let path = p.get("path").and_then(Value::as_str).unwrap_or("");
        if store.revision_pct(class_id, "problemes", Some(path)) > 0 {
            any_started = true;
        }
    }

    // Count matches per theme under active difficulty & status
    let matches_lens = |p: &Value| -> bool {
        if !st.prob_diff.is_empty() {
            let d = norm_difficulty(p.get("difficulty").and_then(Value::as_str).unwrap_or(""));
            if d != st.prob_diff {
                return false;
            }
        }
        if !st.prob_status.is_empty() {
            let path = p.get("path").and_then(Value::as_str).unwrap_or("");
            let pct = store.revision_pct(class_id, "problemes", Some(path));
            if st.prob_status == "unread" && pct > 0 {
                return false;
            }
            if st.prob_status == "started" && pct == 0 {
                return false;
            }
        }
        true
    };

    let mut theme_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut lens_total = 0usize;
    for p in list {
        if matches_lens(p) {
            lens_total += 1;
            let tid = p.get("theme").and_then(Value::as_str).unwrap_or("");
            if !tid.is_empty() {
                *theme_counts.entry(tid.to_string()).or_insert(0) += 1;
            }
        }
    }

    // Build difficulty + progress lens row (only when >1 difficulty exists or student started reading)
    let mut lens_btns = String::new();
    let act_pdiff = data_action(Action::ProbDiff);
    if present_diffs.len() > 1 || any_started {
        lens_btns.push_str(&format!(
            r##"<button type="button" class="ef-btn" {act_pdiff} data-diff="" aria-pressed="{sel}">Tous</button>"##,
            sel = st.prob_diff.is_empty() && st.prob_status.is_empty(),
        ));
        for code in ["facile", "moyen", "difficile"] {
            if present_diffs.contains(code) {
                let cnt = list
                    .iter()
                    .filter(|p| {
                        let ok_t = st.prob_theme.is_empty()
                            || p.get("theme").and_then(Value::as_str).unwrap_or("") == st.prob_theme;
                        ok_t && norm_difficulty(p.get("difficulty").and_then(Value::as_str).unwrap_or("")) == code
                    })
                    .count();
                lens_btns.push_str(&format!(
                    r##"<button type="button" class="ef-btn{dim}" {act_pdiff} data-diff="{code}" aria-pressed="{sel}">{lbl} <em class="flt-cnt">{cnt}</em></button>"##,
                    dim = if cnt == 0 && st.prob_diff != code { " is-dim" } else { "" },
                    sel = st.prob_diff == code,
                    lbl = diff_display(code),
                ));
            }
        }
        if any_started {
            let act_pst = data_action(Action::ProbStatus);
            for (code, lbl) in [("unread", "Non lus"), ("started", "Commencés")] {
                let cnt = list
                    .iter()
                    .filter(|p| {
                        let ok_t = st.prob_theme.is_empty()
                            || p.get("theme").and_then(Value::as_str).unwrap_or("") == st.prob_theme;
                        let pct = store.revision_pct(class_id, "problemes", Some(p.get("path").and_then(Value::as_str).unwrap_or("")));
                        ok_t && ((code == "unread") == (pct == 0))
                    })
                    .count();
                lens_btns.push_str(&format!(
                    r##"<button type="button" class="ef-btn" {act_pst} data-status="{code}" aria-pressed="{sel}">{lbl} <em class="flt-cnt">{cnt}</em></button>"##,
                    sel = st.prob_status == code,
                ));
            }
        }
    }

    // Build theme ribbon
    let act_pthm = data_action(Action::ProbTheme);
    let mut theme_chip_n = 0usize;
    let mut theme_chips = format!(
        r##"<button type="button" class="flt-chip" {act_pthm} data-theme="" aria-pressed="{sel}">Tous <em class="flt-cnt">{lens_total}</em></button>"##,
        sel = st.prob_theme.is_empty(),
    );
    for th_id in &theme_order {
        let cnt = *theme_counts.get(th_id).unwrap_or(&0);
        // Hide themes with 0 total problems in the catalog
        let catalog_cnt = list
            .iter()
            .filter(|p| p.get("theme").and_then(Value::as_str).unwrap_or("") == th_id)
            .count();
        if catalog_cnt == 0 {
            continue;
        }
        let lbl = theme_labels.get(th_id).map(|s| s.as_str()).unwrap_or(th_id);
        theme_chip_n += 1;
        theme_chips.push_str(&format!(
            r##"<button type="button" class="flt-chip{dim}" {act_pthm} data-theme="{ta}" aria-pressed="{sel}">{te} <em class="flt-cnt">{cnt}</em></button>"##,
            dim = if cnt == 0 && st.prob_theme != *th_id { " is-dim" } else { "" },
            ta = esc_attr(th_id),
            sel = st.prob_theme == *th_id,
            te = esc(lbl),
        ));
    }

    let (results_html, shown) = render_problems_results_counted(class_id, problems_doc, st, store);
    let has_active = !st.prob_theme.is_empty() || !st.prob_diff.is_empty() || !st.prob_status.is_empty();
    let total = list.len();
    let count_lbl = if has_active {
        format!(
            r##"<button type="button" class="flt-reset" {act_prst} title="Tout afficher">{shown}/{total} · ×</button>"##,
            act_prst = data_action(Action::ProbReset),
        )
    } else {
        // Sans filtre actif, le total n'apporte rien : la liste parle d'elle-même.
        String::new()
    };

    let top_row = if !lens_btns.is_empty() {
        format!(
            r##"<div class="flt-row">
              <div class="exam-filters" role="group" aria-label="Niveau">{lens_btns}<span class="ef-morph-pill" aria-hidden="true"></span></div>
              <div class="flt-meta">{count_lbl}</div>
            </div>"##
        )
    } else {
        String::new()
    };

    // Un seul thème : pas de rail de filtres, il ne filtrerait rien.
    let show_rail = theme_chip_n > 1 || !st.prob_theme.is_empty();
    let rail = if show_rail {
        format!(
            r##"<div class="flt-rail" role="group" aria-label="Thèmes">
              {theme_chips}
              {inline_meta}
            </div>"##,
            inline_meta = if lens_btns.is_empty() && !count_lbl.is_empty() {
                format!(r##"<span class="flt-rail__meta">{count_lbl}</span>"##)
            } else {
                String::new()
            },
        )
    } else {
        String::new()
    };
    let dock = if top_row.is_empty() && rail.is_empty() {
        String::new()
    } else {
        format!(r##"<div class="flt-dock">{top_row}{rail}</div>"##)
    };
    format!(r##"{dock}<div id="prob-results">{results_html}</div>"##)
}

fn render_problems_tab(class_id: &str, problems_doc: Option<&Value>, st: &DashboardState, store: &Store) -> String {
    format!(r##"<div id="prob-view">{}</div>"##, render_problems_view(class_id, problems_doc, st, store))
}

fn render_problems_results_counted(
    class_id: &str,
    problems_doc: Option<&Value>,
    st: &DashboardState,
    store: &Store,
) -> (String, usize) {
    let list = problems_doc
        .and_then(|d| d.get("problemes").or_else(|| d.get("problems")))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut theme_labels: BTreeMap<String, String> = BTreeMap::new();
    if let Some(arr) = problems_doc.and_then(|d| d.get("themes")).and_then(Value::as_array) {
        for t in arr {
            if let Some(id) = t.get("id").and_then(Value::as_str) {
                let name = t.get("name").and_then(Value::as_str).unwrap_or(id);
                theme_labels.insert(id.to_string(), name.to_string());
            }
        }
    }

    let mut rows = String::new();
    let mut shown = 0usize;
    for p in list {
        let raw_title = p.get("title").and_then(Value::as_str).unwrap_or("");
        let stripped = json_engine::domain::op_problem_strip_prefix(&json!({ "title": raw_title }));
        let clean_title = stripped.get("title").and_then(Value::as_str).unwrap_or(raw_title);
        let theme_id = p.get("theme").and_then(Value::as_str).unwrap_or("");
        let theme_name = theme_labels.get(theme_id).map(|s| s.as_str()).unwrap_or(theme_id);
        let diff_code = norm_difficulty(p.get("difficulty").and_then(Value::as_str).unwrap_or(""));
        let path = p.get("path").and_then(Value::as_str).unwrap_or("");
        let pct = store.revision_pct(class_id, "problemes", Some(path));

        if !st.prob_theme.is_empty() && theme_id != st.prob_theme {
            continue;
        }
        if !st.prob_diff.is_empty() && diff_code != st.prob_diff {
            continue;
        }
        if st.prob_status == "unread" && pct > 0 {
            continue;
        }
        if st.prob_status == "started" && pct == 0 {
            continue;
        }
        shown += 1;

        // Titre, puis le thème en étiquette ; à droite la difficulté en étoiles et
        // l'avancement de lecture.
        let tag = if theme_name.is_empty() {
            String::new()
        } else {
            format!(r##"<span class="prob-tags"><span class="prob-tag">{}</span></span>"##, esc(theme_name))
        };
        let level = match diff_code { "facile" => 1, "moyen" => 2, "difficile" => 3, _ => 0 };
        let stars = if level > 0 {
            let s: String = (1..=3).map(|i| if i <= level { '★' } else { '☆' }).collect();
            format!(r##"<span class="idx-stars" aria-label="{}">{s}</span>"##, diff_display(diff_code))
        } else {
            String::new()
        };
        let read = if pct >= 100 {
            r##"<span class="idx-meta is-done">Lu</span>"##.to_string()
        } else if pct > 0 {
            format!(r##"<span class="idx-meta is-started">{pct}&nbsp;%</span>"##)
        } else {
            String::new()
        };
        rows.push_str(&format!(
            r##"<li style="--i:{i}">
              <a class="clean-it prob-it" href="#/eleve/{cid}/revision/problemes/{path_attr}">
                <div class="clean-it__main">
                  <span class="clean-it__t">{title_html}</span>
                  {tag}
                </div>
                <span class="prob-side">{stars}{read}</span>
                <span class="clean-it__ch">{chev}</span>
              </a>
            </li>"##,
            i = shown - 1,
            cid = esc_attr(class_id),
            path_attr = esc_attr(path),
            title_html = render_inline_title(clean_title),
            chev = icon("chevron-right", 14, ""),
        ));
    }

    let html = if shown == 0 {
        format!(
            r##"<div class="empty"><div>Aucun problème pour cette sélection.</div><button type="button" class="flt-reset" {act}>Tout afficher</button></div>"##,
            act = data_action(Action::ProbReset),
        )
    } else {
        format!(r##"<ul class="clean-lst">{rows}</ul>"##)
    };
    (html, shown)
}

/* ═══════════════════════════ EXAMENS NATIONAUX ═══════════════════════════ */

fn capitalize_word(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(first) => first.to_uppercase().collect::<String>() + ch.as_str(),
        None => String::new(),
    }
}

fn canonical_doc_key(path: &str) -> &str {
    let s = path.trim().trim_start_matches('/');
    s.strip_prefix("public/").unwrap_or(s)
}

pub fn exercise_matches_theme(ex: &Value, theme_id: &str) -> bool {
    if ex.get("theme").and_then(Value::as_str) == Some(theme_id) {
        return true;
    }
    ex.get("subThemes")
        .or_else(|| ex.get("themes"))
        .and_then(Value::as_array)
        .map(|arr| arr.iter().any(|v| v.as_str() == Some(theme_id)))
        .unwrap_or(false)
}

/// Un exercice d'examen rattaché à un thème : une ligne de la vue « Thèmes ».
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeExercise {
    pub path: String,
    /// Identifiant du sujet (clé de progression « exam-{id} »).
    pub exam_id: String,
    pub year: String,
    pub session: String,
    pub ex_id: String,
    pub number: u64,
    /// Vrai quand le thème est le thème principal de l'exercice (sinon : partie d'un problème).
    pub primary: bool,
    /// Difficulté normalisée (« facile », « moyen », « difficile »), vide si absente.
    pub difficulty: &'static str,
}

/// Exercices d'examens du thème, dans l'ordre pédagogique : d'abord ceux dont c'est le thème
/// principal, puis ceux où il n'est qu'une partie d'un problème ; chaque groupe du plus récent
/// au plus ancien. Le second élément compte les sujets pas encore chargés.
pub fn theme_exercises(
    exams_doc: Option<&Value>,
    exam_docs: &BTreeMap<String, Value>,
    theme_id: &str,
) -> (Vec<ThemeExercise>, usize) {
    let mut primary = Vec::new();
    let mut partial = Vec::new();
    let mut missing = 0usize;
    if theme_id.is_empty() {
        return (primary, missing);
    }
    for ex in sorted_exams_list(exams_doc) {
        let Some(path) = ex.get("path").and_then(Value::as_str).filter(|p| !p.is_empty()) else {
            continue;
        };
        let Some(doc) = exam_docs.get(canonical_doc_key(path)) else {
            missing += 1;
            continue;
        };
        let year = ex.get("year").and_then(Value::as_u64).map(|y| y.to_string()).unwrap_or_default();
        let session = exam_session_label(&ex);
        if let Some(exs) = doc.get("exercises").and_then(Value::as_array) {
            for (k, e) in exs.iter().enumerate() {
                if !exercise_matches_theme(e, theme_id) {
                    continue;
                }
                let item = ThemeExercise {
                    path: path.to_string(),
                    exam_id: doc.get("id").and_then(Value::as_str).unwrap_or("exam").to_string(),
                    year: year.clone(),
                    session: session.clone(),
                    ex_id: e.get("id").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| format!("ex{}", k + 1)),
                    number: e.get("number").and_then(Value::as_u64).unwrap_or((k + 1) as u64),
                    primary: e.get("theme").and_then(Value::as_str) == Some(theme_id),
                    difficulty: norm_difficulty(e.get("difficulty").and_then(Value::as_str).unwrap_or("")),
                };
                if item.primary { primary.push(item) } else { partial.push(item) }
            }
        }
    }
    primary.extend(partial);
    (primary, missing)
}

/// Libellé court de la session : « Session normale », « Session rattrapage ».
pub fn exam_session_label(ex: &Value) -> String {
    let session = ex.get("session").and_then(Value::as_str).unwrap_or("");
    if session.is_empty() {
        return ex.get("title").and_then(Value::as_str).unwrap_or("National").to_string();
    }
    let lower = session.to_lowercase();
    if lower.starts_with("session") { capitalize_word(&lower) } else { format!("Session {lower}") }
}

/// « Session rattrapage » → « Rattrapage » (l'année et le contexte suffisent).
pub fn short_session(label: &str) -> String {
    let t = label.trim();
    let rest = t.strip_prefix("Session ").or_else(|| t.strip_prefix("session ")).unwrap_or(t);
    let mut c = rest.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Code couleur d'une session : « n » normale (bleu), « r » rattrapage (rouge).
fn session_kind(label: &str) -> &'static str {
    let l = label.to_lowercase();
    if l.contains("rattrap") {
        "r"
    } else if l.contains("normal") {
        "n"
    } else {
        ""
    }
}

/// Étiquette de session colorée (pastille).
fn session_tag(label: &str) -> String {
    format!(
        r##"<span class="sess" data-sess="{k}">{t}</span>"##,
        k = session_kind(label),
        t = esc(&short_session(label)),
    )
}

/// Lien vers un exercice d'examen ouvert en mode thème.
pub fn exam_theme_href(class_id: &str, path: &str, theme_id: &str, ex_id: &str) -> String {
    format!(
        "#/eleve/{}/examen/{}?theme={}&ex={}",
        esc_attr(class_id),
        esc_attr(path),
        url_encode(theme_id),
        url_encode(ex_id)
    )
}

/// Nom affiché d'un thème d'examen (« Suites Numériques »), à défaut l'identifiant mis en forme.
pub fn exam_theme_name(exams_doc: Option<&Value>, theme_id: &str) -> String {
    exams_doc
        .and_then(|d| d.get("themes"))
        .and_then(Value::as_array)
        .and_then(|arr| arr.iter().find(|t| t.get("id").and_then(Value::as_str) == Some(theme_id)))
        .and_then(|t| t.get("name").and_then(Value::as_str))
        .map(str::to_string)
        .unwrap_or_else(|| capitalize_word(&theme_id.replace('-', " ")))
}

/* ── Accordéon commun des trois vues d'examens ─────────────────────────────
   Une liste d'entrées (années, thèmes, niveaux) ; un clic en déplie une seule
   à la fois. L'ouverture est mémorisée côté état et basculée par classes
   (set-class), sans re-rendu : la transition CSS joue dans les deux sens. */

/// Clé d'accordéon ouverte : aucune par défaut (tout est replié), sinon celle que
/// l'élève a dépliée ; « - » = refermée explicitement.
pub fn exam_acc_open(st: &DashboardState) -> String {
    match st.exam_open.as_str() {
        "" | "-" => String::new(),
        k => k.to_string(),
    }
}

/// Micro-piste : un segment par élément (session, thème…), rempli selon (validés, total).
fn acc_track(parts: &[(usize, usize, &str)]) -> String {
    let segs: String = parts
        .iter()
        .map(|(d, t, k)| {
            let p = if *t > 0 { (*d * 100 / *t).min(100) } else { 0 };
            let cls = if p >= 100 { r##" class="is-full""## } else { "" };
            let sess = if k.is_empty() { String::new() } else { format!(r##" data-sess="{k}""##) };
            format!(r##"<i{cls}{sess} style="--fill:{p}%"></i>"##)
        })
        .collect();
    format!(r##"<span class="acc-track" aria-hidden="true">{segs}</span>"##)
}

fn acc_item(key: &str, open: &str, head: &str, rows: &str) -> String {
    let is_open = key == open;
    format!(
        r##"<li class="acc{cls}" data-acc="{ka}">
          <button type="button" class="acc-hd" {act} data-key="{ka}" aria-expanded="{is_open}">{head}<span class="acc-chev" aria-hidden="true">{chev}</span></button>
          <div class="acc-bd"><div class="acc-in"><ul class="acc-rows">{rows}</ul></div></div>
        </li>"##,
        cls = if is_open { " open" } else { "" },
        ka = esc_attr(key),
        act = data_action(Action::ExamOpen),
        chev = icon("chevron-right", 14, ""),
    )
}

fn acc_row(i: usize, href: &str, inner: &str) -> String {
    format!(
        r##"<li style="--i:{i}"><a class="clean-it idx-row" href="{href}">{inner}<span class="clean-it__ch">{chev}</span></a></li>"##,
        chev = icon("chevron-right", 14, ""),
    )
}

fn status_meta(done: usize, total: usize, touched: bool, fallback: String) -> String {
    if total > 0 && done >= total {
        r##"<span class="idx-meta is-done">Terminé</span>"##.into()
    } else if touched {
        format!(r##"<span class="idx-meta is-started">{done}/{total}</span>"##)
    } else if fallback.is_empty() {
        String::new()
    } else {
        format!(r##"<span class="idx-meta">{fallback}</span>"##)
    }
}

/// Simulations : un niveau par entrée, ses épreuves au dépli.
fn render_simulations_list(
    class_id: &str,
    exams_doc: Option<&Value>,
    exam_docs: &BTreeMap<String, Value>,
    st: &DashboardState,
    store: &Store,
) -> String {
    let Some(sims) = crate::views::simulation::build_simulations(exams_doc, exam_docs) else {
        return r##"<div class="empty"><div>Préparation des simulations…</div></div>"##.into();
    };
    if sims.is_empty() {
        return r##"<div class="empty"><div>Pas assez de sujets pour composer une simulation.</div></div>"##.into();
    }
    let open = exam_acc_open(st);
    let mut items = String::new();
    for level in 1u8..=3 {
        let mut rows = String::new();
        let mut track = Vec::new();
        for (i, sim) in sims.iter().filter(|s| s.level == level).enumerate() {
            let n = sim.exercises.len();
            let mut done = 0usize;
            let mut touched = false;
            for e in &sim.exercises {
                let id = e.get("id").and_then(Value::as_str).unwrap_or("");
                if let Some(rec) = store.get_exercise(class_id, &format!("exam-{}", sim.id), id) {
                    touched = true;
                    if rec.get("evaluated").and_then(Value::as_str).is_some() {
                        done += 1;
                    }
                }
            }
            track.push((done, n, ""));
            let pts = if sim.points.fract() == 0.0 {
                format!("{}", sim.points as i64)
            } else {
                format!("{:.2}", sim.points).trim_end_matches('0').to_string()
            };
            rows.push_str(&acc_row(
                i,
                &format!(
                    "#/eleve/{}/examen/{}",
                    esc_attr(class_id),
                    esc_attr(&crate::views::simulation::simulation_path(class_id, &sim.id))
                ),
                &format!(
                    r##"<span class="clean-it__t">Épreuve {num}<span class="idx-sub"> · {n} ex. · {pts} pts</span></span>{st}"##,
                    num = sim.number,
                    st = status_meta(done, n, touched, String::new()),
                ),
            ));
        }
        if rows.is_empty() {
            continue;
        }
        let stars: String = (1..=3u8).map(|i| if i <= level { '★' } else { '☆' }).collect();
        let (name, desc) = match level {
            1 => ("Facile", "Consolider les réflexes essentiels, notion par notion."),
            2 => ("Moyen", "Le rythme et l’exigence de l’examen national."),
            _ => ("Difficile", "Approfondir le raisonnement, viser une rédaction irréprochable."),
        };
        let head = format!(
            r##"<span class="acc-tt"><span class="acc-t">{name}</span><span class="acc-desc">{desc}</span></span><span class="idx-stars" aria-label="Niveau {level} sur 3">{stars}</span>{tr}<span class="acc-n">{cnt}</span>"##,
            tr = acc_track(&track),
            cnt = track.len(),
        );
        items.push_str(&acc_item(&format!("l-{level}"), &open, &head, &rows));
    }
    format!(r##"<ul class="acc-list acc-list--cards">{items}</ul>"##)
}

/// Sujets : une ligne par année, ses sessions posées directement en pastilles
/// (spéciale, normale, rattrapage), sans dépli.
fn render_annales_grid(
    class_id: &str,
    list: &[Value],
    exam_docs: &BTreeMap<String, Value>,
    store: &Store,
) -> String {
    let mut years: Vec<(u64, Vec<&Value>)> = Vec::new();
    for ex in list {
        let y = ex.get("year").and_then(Value::as_u64).unwrap_or(0);
        match years.iter_mut().find(|(yy, _)| *yy == y) {
            Some((_, v)) => v.push(ex),
            None => years.push((y, vec![ex])),
        }
    }
    let mut rows = String::new();
    for (i, (y, mut exams)) in years.into_iter().enumerate() {
        // Ordre de l'année scolaire : spéciale, normale, puis rattrapage.
        exams.reverse();
        let mut pills = String::new();
        for ex in exams {
            let path = ex.get("path").and_then(Value::as_str).unwrap_or("");
            let label = exam_session_label(ex);
            let (done, total, touched) = exam_done_total(class_id, ex, exam_docs, store);
            let state = if total > 0 && done >= total {
                format!(r##"<span class="sp-st is-done" aria-label="Terminé">{}</span>"##, icon("check", 12, ""))
            } else if touched {
                format!(r##"<span class="sp-st">{done}/{total}</span>"##)
            } else {
                String::new()
            };
            let yr = if y > 0 { format!("{y} · ") } else { String::new() };
            pills.push_str(&format!(
                r##"<a class="sess-pill" data-sess="{k}" href="#/eleve/{cid}/examen/{pa}" aria-label="{yr}{la}"><span class="sp-t"><span class="sp-l">{te}</span><span class="sp-s">{ts}</span></span>{state}<span class="sp-ch" aria-hidden="true">{chev}</span></a>"##,
                k = session_kind(&label),
                cid = esc_attr(class_id),
                pa = esc_attr(path),
                la = esc_attr(&label),
                te = esc(&label),
                ts = esc(&short_session(&label)),
                chev = icon("chevron-right", 13, ""),
            ));
        }
        let yr = if y > 0 { y.to_string() } else { String::new() };
        rows.push_str(&format!(
            r##"<li class="yr-row" style="--i:{i}"><span class="idx-yr">{yr}</span><div class="yr-sess">{pills}</div></li>"##
        ));
    }
    format!(r##"<ul class="yr-list">{rows}</ul>"##)
}

/// Thèmes : un thème par entrée, ses exercices de bac au dépli.
fn render_theme_accordion(
    class_id: &str,
    exams_doc: Option<&Value>,
    exam_docs: &BTreeMap<String, Value>,
    st: &DashboardState,
    store: &Store,
) -> String {
    let themes = exam_themes_list(exams_doc, exam_docs);
    if themes.is_empty() {
        return r##"<div class="empty"><div>Chargement des thèmes…</div></div>"##.into();
    }
    let open = exam_acc_open(st);
    let mut items = String::new();
    let mut any_missing = false;
    for (tid, tname) in &themes {
        let (mut list, missing) = theme_exercises(exams_doc, exam_docs, tid);
        any_missing |= missing > 0;
        // Année la plus récente d'abord ; dans une même année, normale avant rattrapage.
        list.sort_by_cached_key(|i| {
            (!i.primary, std::cmp::Reverse(i.year.clone()), i.session.to_lowercase().contains("rattrap"), i.number)
        });
        if list.is_empty() {
            continue;
        }
        let both = list.iter().any(|i| i.primary) && list.iter().any(|i| !i.primary);
        let mut rows = String::new();
        let mut done_n = 0usize;
        let mut cur: Option<bool> = None;
        for (i, it) in list.iter().enumerate() {
            if both && cur != Some(it.primary) {
                if !it.primary {
                    rows.push_str(r##"<li class="acc-sub">Dans un problème</li>"##);
                }
                cur = Some(it.primary);
            }
            let done = store
                .get_exercise(class_id, &format!("exam-{}", it.exam_id), &it.ex_id)
                .and_then(|s| s["evaluated"].as_str())
                .is_some();
            if done {
                done_n += 1;
            }
            // Année à gauche, session au centre, difficulté en étoiles à droite.
            let level = match it.difficulty { "facile" => 1, "moyen" => 2, "difficile" => 3, _ => 0 };
            let stars: String = if level > 0 { (1..=3).map(|k| if k <= level { '★' } else { '☆' }).collect() } else { String::new() };
            let diff = diff_display(it.difficulty);
            let label = [esc(&it.year), esc(&it.session), format!("Exercice {}", it.number), diff.to_string()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            rows.push_str(&format!(
                r##"<li style="--i:{i}"><a class="clean-it thm-row{dn}" href="{href}" aria-label="{label}{vd}"><span class="idx-yr">{yr}</span><span class="thm-sess">{sess}</span><span class="thm-end">{ok}<span class="idx-stars" title="{diff}">{stars}</span></span><span class="clean-it__ch">{chev}</span></a></li>"##,
                dn = if done { " is-done" } else { "" },
                href = exam_theme_href(class_id, &it.path, tid, &it.ex_id),
                vd = if done { " · Validé" } else { "" },
                yr = esc(&it.year),
                sess = session_tag(&it.session),
                ok = if done { format!(r##"<span class="thm-ok" aria-hidden="true">{}</span>"##, icon("check", 13, "")) } else { String::new() },
                chev = icon("chevron-right", 14, ""),
            ));
        }
        let head = format!(
            r##"<span class="acc-t">{te}</span>{tr}<span class="acc-n">{cnt}</span>"##,
            te = esc(tname),
            tr = acc_track(&[(done_n, list.len(), "")]),
            cnt = list.len(),
        );
        items.push_str(&acc_item(&format!("t-{tid}"), &open, &head, &rows));
    }
    let tail = if any_missing { r##"<p class="flt-note">Chargement des autres sujets…</p>"## } else { "" };
    format!(r##"<ul class="acc-list">{items}</ul>{tail}"##)
}

fn collect_loaded_exams<'a>(
    exams_doc: Option<&'a Value>,
    exam_docs: &'a BTreeMap<String, Value>,
) -> (usize, Vec<&'a Value>) {
    let list = exams_doc
        .and_then(|d| d.get("examens").or_else(|| d.get("exams")))
        .and_then(Value::as_array);
    let total_exams = list.map(|a| a.len()).unwrap_or(0);
    let loaded_exams: Vec<&Value> = list
        .map(|a| {
            a.iter()
                .filter_map(|ex| ex.get("path").and_then(Value::as_str))
                .filter_map(|p| exam_docs.get(canonical_doc_key(p)))
                .collect()
        })
        .unwrap_or_default();
    (total_exams, loaded_exams)
}

pub fn exam_themes_list(
    exams_doc: Option<&Value>,
    exam_docs: &BTreeMap<String, Value>,
) -> Vec<(String, String)> {
    let (total_exams, loaded_exams) = collect_loaded_exams(exams_doc, exam_docs);
    let all_loaded = total_exams > 0 && loaded_exams.len() == total_exams;

    let dist = exams_doc
        .and_then(|d| d.get("themeDistribution"))
        .and_then(Value::as_object)
        .filter(|m| !m.is_empty());

    let mut out = Vec::new();
    if let Some(arr) = exams_doc.and_then(|d| d.get("themes")).and_then(Value::as_array) {
        for t in arr {
            let Some(id) = t.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
                continue;
            };
            let name = t.get("name").and_then(Value::as_str).unwrap_or(id);
            if all_loaded {
                let matches_any = loaded_exams.iter().any(|doc| {
                    doc.get("exercises")
                        .and_then(Value::as_array)
                        .map(|exs| exs.iter().any(|e| exercise_matches_theme(e, id)))
                        .unwrap_or(false)
                });
                if !matches_any {
                    continue;
                }
            } else if let Some(d) = dist {
                let cnt = d.get(id).and_then(Value::as_u64).unwrap_or(0);
                if cnt == 0 {
                    continue;
                }
            }
            out.push((id.to_string(), name.to_string()));
        }
    }

    if out.is_empty() && !loaded_exams.is_empty() {
        let mut seen = BTreeMap::new();
        for doc in loaded_exams {
            if let Some(exs) = doc.get("exercises").and_then(Value::as_array) {
                for e in exs {
                    if let Some(tid) = e.get("theme").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                        seen.entry(tid.to_string())
                            .or_insert_with(|| capitalize_word(&tid.replace('-', " ")));
                    }
                    if let Some(sub) = e.get("subThemes").or_else(|| e.get("themes")).and_then(Value::as_array) {
                        for st in sub {
                            if let Some(tid) = st.as_str().filter(|s| !s.is_empty()) {
                                seen.entry(tid.to_string())
                                    .or_insert_with(|| capitalize_word(&tid.replace('-', " ")));
                            }
                        }
                    }
                }
            }
        }
        out = seen.into_iter().collect();
    }
    out
}

/// Progression d'un sujet : (exercices validés, total, au moins un exercice ouvert).
fn exam_done_total(class_id: &str, ex: &Value, exam_docs: &BTreeMap<String, Value>, store: &Store) -> (usize, usize, bool) {
    let path = ex.get("path").and_then(Value::as_str).unwrap_or("");
    let announced = ex.get("exerciseCount").and_then(Value::as_u64).unwrap_or(0) as usize;
    let Some(doc) = exam_docs.get(canonical_doc_key(path)) else {
        return (0, announced, false);
    };
    let eid = doc.get("id").and_then(Value::as_str).unwrap_or("exam");
    let chapter = format!("exam-{eid}");
    let mut done = 0usize;
    let mut touched = false;
    if let Some(exs) = doc.get("exercises").and_then(Value::as_array) {
        for e in exs {
            if let Some(rec) = store.get_exercise(class_id, &chapter, e.get("id").and_then(Value::as_str).unwrap_or("")) {
                touched = true;
                if rec.get("evaluated").and_then(Value::as_str).is_some() {
                    done += 1;
                }
            }
        }
    }
    (done, announced, touched)
}

fn sorted_exams_list(exams_doc: Option<&Value>) -> Vec<Value> {
    let mut list = exams_doc
        .and_then(|d| d.get("examens").or_else(|| d.get("exams")))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    list.sort_by(|a, b| {
        let ya = a.get("year").and_then(Value::as_u64).unwrap_or(0);
        let yb = b.get("year").and_then(Value::as_u64).unwrap_or(0);
        let sa = match a.get("session").and_then(Value::as_str).unwrap_or("").to_lowercase().as_str() {
            s if s.contains("rattrapage") => 2u8,
            s if s.contains("normale") => 1u8,
            _ => 0u8,
        };
        let sb = match b.get("session").and_then(Value::as_str).unwrap_or("").to_lowercase().as_str() {
            s if s.contains("rattrapage") => 2u8,
            s if s.contains("normale") => 1u8,
            _ => 0u8,
        };
        yb.cmp(&ya).then_with(|| sb.cmp(&sa))
    });
    list
}

pub fn render_exams_results(
    class_id: &str,
    exams_doc: Option<&Value>,
    exam_docs: &BTreeMap<String, Value>,
    st: &DashboardState,
    store: &Store,
) -> String {
    let list = sorted_exams_list(exams_doc);
    if list.is_empty() {
        return format!(r##"<div class="empty">{}<div>Aucun examen publié.</div></div>"##, icon("file", 22, ""));
    }
    match st.exam_filter.as_str() {
        "themes" => render_theme_accordion(class_id, exams_doc, exam_docs, st, store),
        "simulations" => render_simulations_list(class_id, exams_doc, exam_docs, st, store),
        _ => render_annales_grid(class_id, &list, exam_docs, store),
    }
}

fn render_exams_tab(
    class_id: &str,
    exams_doc: Option<&Value>,
    exam_docs: &BTreeMap<String, Value>,
    has_cadre: bool,
    _cadre: Option<&Value>,
    st: &DashboardState,
    store: &Store,
) -> String {
    if sorted_exams_list(exams_doc).is_empty() {
        return format!(r##"<div class="empty">{}<div>Aucun examen publié.</div></div>"##, icon("file", 22, ""));
    }
    let cadre_link = if has_cadre {
        format!(
            r##"<a class="cadre-link" href="#/eleve/{cid}/cadre">Cadre ↗</a>"##,
            cid = esc_attr(class_id),
        )
    } else {
        String::new()
    };
    let results_html = render_exams_results(class_id, exams_doc, exam_docs, st, store);
    format!(
        r##"<div class="flt-dock">
            <div class="flt-row">
              <div class="exam-filters" role="group" aria-label="Vue">
                <span class="ef-morph-pill" aria-hidden="true"></span>
                <button type="button" class="ef-btn" {act_ef} data-filter="" aria-pressed="{f_all}">Sujets</button>
                <button type="button" class="ef-btn" {act_ef} data-filter="themes" aria-pressed="{f_thm}">Thèmes</button>
                <button type="button" class="ef-btn" {act_ef} data-filter="simulations" aria-pressed="{f_sim}">Simulations</button>
              </div>
              <div class="flt-meta">{cadre_link}</div>
            </div>
          </div>
          <div id="exam-results">{results_html}</div>"##,
        act_ef = data_action(Action::ExamFilter),
        f_all = !matches!(st.exam_filter.as_str(), "themes" | "simulations"),
        f_thm = st.exam_filter == "themes",
        f_sim = st.exam_filter == "simulations",
    )
}

/* ═══════════════════════════ OLYMPIADES (CHRONO-RIBBON SMART FACET) ═══════════════════════════ */

fn format_olympiad_short_title(raw: &str, badge: &str, year: &str) -> String {
    let lower = raw.to_lowercase();
    if lower.contains("(imo)") || lower.contains("internationale de mathématiques") || lower.contains("international mathematical") {
        return "IMO · Internationale".into();
    }
    if lower.contains("marocaine") {
        return "Olympiade Marocaine".into();
    }
    // Generic clean fallback: strip trailing "— Sujet officiel" / "— Épreuve nationale" and redundant year
    let mut s = raw
        .split("—")
        .next()
        .unwrap_or(raw)
        .split("–")
        .next()
        .unwrap_or(raw)
        .trim()
        .to_string();
    if !year.is_empty() {
        s = s.replace(year, "").trim().to_string();
    }
    if s.is_empty() {
        if !badge.is_empty() {
            format!("Olympiade · {}", capitalize_word(badge))
        } else {
            "Olympiade".into()
        }
    } else {
        s
    }
}

fn item_year_str(item: &Value) -> String {
    item.get("year")
        .and_then(|v| v.as_u64().map(|y| y.to_string()).or_else(|| v.as_str().map(|s| s.to_string())))
        .unwrap_or_default()
}

fn item_scope_str(item: &Value) -> String {
    item.get("badge")
        .or_else(|| item.get("stage"))
        .or_else(|| item.get("phase"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_lowercase()
}

pub fn render_olympiads_view(class_id: &str, oly_doc: Option<&Value>, st: &DashboardState) -> String {
    let mut list = oly_doc
        .and_then(|d| d.get("items").or_else(|| d.get("olympiads")))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if list.is_empty() {
        return format!(r##"<div class="empty">{}<div>Aucun sujet publié.</div></div>"##, icon("sparkles", 22, ""));
    }

    // Sort chronologically: newest first by default, or oldest first when st.oly_asc == true
    list.sort_by(|a, b| {
        let ya = item_year_str(a).parse::<u64>().unwrap_or(0);
        let yb = item_year_str(b).parse::<u64>().unwrap_or(0);
        if st.oly_asc { ya.cmp(&yb) } else { yb.cmp(&ya) }
    });

    // Collect distinct scopes (e.g., national, international) and years
    let mut scopes_order: Vec<String> = Vec::new();
    let mut scope_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut all_years: Vec<String> = Vec::new();
    let mut matching_years: BTreeSet<String> = BTreeSet::new();

    for item in &list {
        let sc = item_scope_str(item);
        let yr = item_year_str(item);
        if !sc.is_empty() {
            if !scopes_order.contains(&sc) {
                scopes_order.push(sc.clone());
            }
            if st.oly_year.is_empty() || yr == st.oly_year {
                *scope_counts.entry(sc.clone()).or_insert(0) += 1;
            }
        }
        if !yr.is_empty() && !all_years.contains(&yr) {
            all_years.push(yr.clone());
        }
        if (st.oly_scope.is_empty() || sc == st.oly_scope)
            && !yr.is_empty() {
                matching_years.insert(yr);
            }
    }

    // Put "national" before "international" for predictable order
    scopes_order.sort_by(|a, b| {
        let rank = |s: &str| match s {
            "regional" | "régional" => 0,
            "national" => 1,
            "international" => 2,
            _ => 3,
        };
        rank(a).cmp(&rank(b)).then_with(|| a.cmp(b))
    });

    // Build scope segmented buttons
    let total = list.len();
    let act_osc = data_action(Action::OlyScope);
    let mut scope_btns = format!(
        r##"<button type="button" class="ef-btn" {act_osc} data-scope="" aria-pressed="{sel}">Toutes <em class="flt-cnt">{total}</em></button>"##,
        sel = st.oly_scope.is_empty(),
    );
    for sc in &scopes_order {
        let cnt = *scope_counts.get(sc).unwrap_or(&0);
        scope_btns.push_str(&format!(
            r##"<button type="button" class="ef-btn{dim}" {act_osc} data-scope="{sa}" aria-pressed="{sel}">{sl} <em class="flt-cnt">{cnt}</em></button>"##,
            dim = if cnt == 0 && st.oly_scope != *sc { " is-dim" } else { "" },
            sa = esc_attr(sc),
            sel = st.oly_scope == *sc,
            sl = esc(&capitalize_word(sc)),
        ));
    }

    // Build Chrono-Ribbon timeline (dims years unavailable under current scope!)
    let act_oyr = data_action(Action::OlyYear);
    let mut year_ticks = format!(
        r##"<button type="button" class="flt-yr" {act_oyr} data-year="" aria-pressed="{sel}">Tout</button>"##,
        sel = st.oly_year.is_empty(),
    );
    for yr in &all_years {
        let avail = matching_years.contains(yr);
        let active = st.oly_year == *yr;
        let cls = if !avail && !active { "flt-yr is-dim" } else { "flt-yr" };
        let dis = if !avail && !active { " disabled" } else { "" };
        year_ticks.push_str(&format!(
            r##"<button type="button" class="{cls}" {act_oyr} data-year="{ya}" aria-pressed="{active}"{dis}>{ye}</button>"##,
            ya = esc_attr(yr),
            ye = esc(yr),
        ));
    }

    let (results_html, shown) = render_olympiads_results_counted(class_id, &list, st);
    let has_active = !st.oly_scope.is_empty() || !st.oly_year.is_empty();
    let sort_lbl = if st.oly_asc { "↑ Ancien" } else { "↓ Récent" };
    let reset_html = if has_active {
        format!(
            r##"<button type="button" class="flt-reset" {act_orst} title="Réinitialiser">{shown}/{total} · ×</button>"##,
            act_orst = data_action(Action::OlyReset),
        )
    } else {
        String::new()
    };

    format!(
        r##"<div class="flt-dock">
            <div class="flt-row">
              <div class="exam-filters" role="group" aria-label="Épreuve">
                <span class="ef-morph-pill" aria-hidden="true"></span>
                {scope_btns}
              </div>
              <div class="flt-meta">
                {reset_html}
                <button type="button" class="flt-sort" {act_osrt} title="Inverser l’ordre chronologique">{sort_lbl}</button>
              </div>
            </div>
            <div class="flt-timeline" role="group" aria-label="Années">{year_ticks}</div>
          </div>
          <div id="oly-results">{results_html}</div>"##,
        act_osrt = data_action(Action::OlySort),
    )
}

fn render_olympiads_results_counted(
    class_id: &str,
    sorted_list: &[Value],
    st: &DashboardState,
) -> (String, usize) {
    let mut rows = String::new();
    let mut shown = 0usize;
    for item in sorted_list {
        let raw_title = item.get("title").and_then(Value::as_str).unwrap_or("Olympiade");
        let year = item_year_str(item);
        let scope = item_scope_str(item);
        let path = item.get("path").and_then(Value::as_str).unwrap_or("");
        let ex_count = item.get("exerciseCount").and_then(Value::as_u64).unwrap_or(0);
        let dur = item.get("duration").and_then(Value::as_u64).unwrap_or(0);

        if !st.oly_scope.is_empty() && scope != st.oly_scope {
            continue;
        }
        if !st.oly_year.is_empty() && year != st.oly_year {
            continue;
        }
        shown += 1;

        let short_title = format_olympiad_short_title(raw_title, &scope, &year);
        let meta_parts: Vec<String> = [
            if dur > 0 { format!("{} h", (dur + 30) / 60) } else { String::new() },
            if ex_count > 0 { format!("{ex_count} ex.") } else { String::new() },
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();

        let yr_html = if !year.is_empty() {
            format!(r##"<span class="idx-yr">{}</span>"##, esc(&year))
        } else {
            String::new()
        };
        let meta_html = if !meta_parts.is_empty() {
            format!(r##"<span class="idx-meta">{}</span>"##, esc(&meta_parts.join(" · ")))
        } else {
            String::new()
        };

        rows.push_str(&format!(
            r##"<li>
              <a class="clean-it idx-row" href="#/eleve/{cid}/examen/{path_attr}">
                {yr_html}
                <span class="clean-it__t">{title_html}</span>
                {meta_html}
                <span class="clean-it__ch">{chev}</span>
              </a>
            </li>"##,
            cid = esc_attr(class_id),
            path_attr = esc_attr(path),
            title_html = render_inline_title(&short_title),
            chev = icon("chevron-right", 14, ""),
        ));
    }

    let html = if shown == 0 {
        format!(
            r##"<div class="empty"><div>Aucun sujet pour cette sélection.</div><button type="button" class="flt-reset" {act}>Tout afficher</button></div>"##,
            act = data_action(Action::OlyReset),
        )
    } else {
        format!(r##"<ul class="clean-lst">{rows}</ul>"##)
    };
    (html, shown)
}

fn render_olympiads_tab(class_id: &str, oly_doc: Option<&Value>, st: &DashboardState) -> String {
    format!(r##"<div id="oly-view">{}</div>"##, render_olympiads_view(class_id, oly_doc, st))
}

/* ═══════════════════════════ CONCOURS (SLEEK DUAL-RAIL) ═══════════════════════════ */

#[derive(Clone)]
struct ConcoursSchoolMeta {
    id: String,
    tab_label: String,
    questions_per_exam: u64,
    time_per_question: u64,
    annales: Vec<ConcoursItem>,
    themes: Vec<ConcoursThemeItem>,
}

#[derive(Clone)]
struct ConcoursItem {
    label: String,
    path: String,
    count: u64,
}

#[derive(Clone)]
struct ConcoursThemeItem {
    id: String,
    name: String,
    total_count: u64,
    quiz_path: Option<String>,
    quiz_count: u64,
}

fn collect_concours_schools(data: &DashboardData) -> Vec<ConcoursSchoolMeta> {
    let base_list = data
        .concours_schools
        .and_then(|d| d.get("schools"))
        .and_then(Value::as_array)
        .or_else(|| {
            data.concours
                .and_then(|d| d.get("concours").or_else(|| d.get("schools")))
                .and_then(Value::as_array)
        })
        .cloned()
        .unwrap_or_default();

    let mut out = Vec::new();
    for s in base_list {
        let sid = s.get("id").and_then(Value::as_str).unwrap_or("").to_string();
        if sid.is_empty() {
            continue;
        }
        let manifest = data
            .concours_manifests
            .iter()
            .find(|(id, _)| *id == sid)
            .map(|(_, v)| v);

        let raw_name = manifest
            .and_then(|m| m.get("name").and_then(Value::as_str))
            .or_else(|| s.get("name").and_then(Value::as_str))
            .unwrap_or(&sid);
        let tab_label = if sid == "medecine" || raw_name.contains("Médecine") {
            "Médecine".to_string()
        } else {
            raw_name.to_string()
        };
        let questions_per_exam = manifest
            .and_then(|m| m.get("questionsPerExam").and_then(Value::as_u64))
            .or_else(|| s.get("questionsPerExam").and_then(Value::as_u64))
            .filter(|&n| n > 0)
            .unwrap_or(30);
        let time_per_question = manifest
            .and_then(|m| m.get("timePerQuestion").and_then(Value::as_u64))
            .or_else(|| s.get("timePerQuestion").and_then(Value::as_u64))
            .unwrap_or(0);

        let mut theme_names: BTreeMap<String, String> = BTreeMap::new();
        let mut theme_order: Vec<String> = Vec::new();
        if let Some(themes) = s.get("themes").and_then(Value::as_array) {
            for t in themes {
                if let Some(tid) = t.get("id").and_then(Value::as_str).filter(|v| !v.is_empty()) {
                    let tname = t.get("name").and_then(Value::as_str).unwrap_or(tid);
                    theme_names.insert(tid.to_string(), tname.to_string());
                    theme_order.push(tid.to_string());
                }
            }
        }
        let theme_counts = s.get("themeCounts").and_then(Value::as_object);

        let annales_arr = manifest
            .and_then(|m| m.get("annales").and_then(Value::as_array))
            .or_else(|| s.get("annales").and_then(Value::as_array))
            .cloned()
            .unwrap_or_default();
        let mut annales = Vec::new();
        for a in annales_arr {
            let count = a
                .get("questionsCount")
                .or_else(|| a.get("count"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let path = a.get("path").and_then(Value::as_str).unwrap_or("").to_string();
            let label = a
                .get("year")
                .and_then(|v| v.as_str().map(|s| s.to_string()).or_else(|| v.as_u64().map(|n| n.to_string())))
                .or_else(|| a.get("title").and_then(Value::as_str).map(|s| s.to_string()))
                .unwrap_or_default();
            if count > 0 && !path.is_empty() && !label.is_empty() {
                annales.push(ConcoursItem { label, path, count });
            }
        }

        let mut quiz_by_theme: BTreeMap<String, (String, String, u64)> = BTreeMap::new();
        if let Some(q_arr) = manifest.and_then(|m| m.get("quizzes").and_then(Value::as_array)) {
            for q in q_arr {
                let count = q
                    .get("questionsCount")
                    .or_else(|| q.get("count"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                let path = q.get("path").and_then(Value::as_str).unwrap_or("").to_string();
                let theme_id = q.get("theme").and_then(Value::as_str).unwrap_or("").to_string();
                let title = q
                    .get("title")
                    .and_then(Value::as_str)
                    .map(|s| s.to_string())
                    .or_else(|| theme_names.get(&theme_id).cloned())
                    .unwrap_or_else(|| theme_id.clone());
                if count > 0 && !path.is_empty() && !theme_id.is_empty() {
                    if !theme_names.contains_key(&theme_id) {
                        theme_names.insert(theme_id.clone(), title.clone());
                        theme_order.push(theme_id.clone());
                    }
                    quiz_by_theme.insert(theme_id, (title, path, count));
                }
            }
        } else if let Some(fb_arr) = s.get("fallbackQuizPaths").and_then(Value::as_array) {
            for q in fb_arr {
                let path = q.get("path").and_then(Value::as_str).unwrap_or("").to_string();
                let theme_id = q.get("themeId").and_then(Value::as_str).unwrap_or("").to_string();
                let title = theme_names.get(&theme_id).cloned().unwrap_or_else(|| theme_id.clone());
                if !path.is_empty() && !theme_id.is_empty() {
                    if !theme_names.contains_key(&theme_id) {
                        theme_names.insert(theme_id.clone(), title.clone());
                        theme_order.push(theme_id.clone());
                    }
                    quiz_by_theme.insert(theme_id, (title, path, 0));
                }
            }
        }

        let mut themes = Vec::new();
        for tid in theme_order {
            let total_count = theme_counts
                .and_then(|m| m.get(&tid))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let quiz_info = quiz_by_theme.get(&tid);
            let quiz_count = quiz_info.map(|(_, _, c)| *c).unwrap_or(0);
            let quiz_path = quiz_info.map(|(_, p, _)| p.clone());
            if total_count == 0 && quiz_path.is_none() {
                continue;
            }
            let name = quiz_info
                .map(|(t, _, _)| t.clone())
                .or_else(|| theme_names.get(&tid).cloned())
                .unwrap_or_else(|| tid.clone());
            themes.push(ConcoursThemeItem {
                id: tid,
                name,
                total_count,
                quiz_path,
                quiz_count,
            });
        }

        annales.sort_by(|a, b| {
            let ya = a.label.chars().take(4).collect::<String>().parse::<u32>().unwrap_or(0);
            let yb = b.label.chars().take(4).collect::<String>().parse::<u32>().unwrap_or(0);
            yb.cmp(&ya)
        });

        out.push(ConcoursSchoolMeta {
            id: sid,
            tab_label,
            questions_per_exam,
            time_per_question,
            annales,
            themes,
        });
    }
    out
}

pub fn active_concours_school_id<'a>(data: &DashboardData, st: &DashboardState) -> String {
    let schools = collect_concours_schools(data);
    if !st.conc_school.is_empty() && schools.iter().any(|s| s.id == st.conc_school) {
        st.conc_school.clone()
    } else {
        schools.first().map(|s| s.id.clone()).unwrap_or_else(|| "ensa".into())
    }
}

pub fn render_concours_results(data: &DashboardData, st: &DashboardState, _store: &Store) -> String {
    let class_id = data.class_id;
    let schools = collect_concours_schools(data);
    let active_sid = active_concours_school_id(data, st);
    let Some(school) = schools.into_iter().find(|s| s.id == active_sid) else {
        return String::new();
    };

    let show_sim = st.conc_kind.is_empty() || st.conc_kind == "simulation";
    let show_annales = st.conc_kind.is_empty() || st.conc_kind == "annales";
    let show_themes = st.conc_kind.is_empty() || st.conc_kind == "themes";

    let mut rows = String::new();
    let mut shown = 0usize;

    if show_sim {
        shown += 1;
        let qpe = school.questions_per_exam;
        let mut meta = format!("{qpe} q.");
        if school.time_per_question > 0 {
            let secs = qpe * school.time_per_question;
            meta.push_str(&if secs % 60 == 0 { format!(" · {} min", secs / 60) } else { format!(" · {} min {} s", secs / 60, secs % 60) });
        }

        let sim_href = format!(
            "#/eleve/{}/concours/{}?mode=simulation",
            esc_attr(class_id),
            url_encode(&school.id),
        );
        rows.push_str(&format!(
            r##"<li>
              <a class="clean-it idx-row" href="{sim_href}">
                <span class="clean-it__t">Simulation complète</span>
                <span class="idx-meta">{meta}</span>
                <span class="clean-it__ch">{chev}</span>
              </a>
            </li>"##,
            chev = icon("chevron-right", 14, ""),
        ));
    }

    // Annales : une seule ligne, les sessions en pastilles (« 2025 », « 2016 · Rabat »).
    if show_annales && !school.annales.is_empty() {
        let mut chips = String::new();
        for a in &school.annales {
            shown += 1;
            let label = a.label.trim();
            let text = label.strip_prefix("Session ").or_else(|| label.strip_prefix("session ")).unwrap_or(label);
            chips.push_str(&format!(
                r##"<a class="yr-chip" href="#/eleve/{cid}/concours/{sid}?mode=simulation&path={pa}" aria-label="Session {la} · {cnt} questions" title="{cnt} questions">{te}</a>"##,
                cid = esc_attr(class_id),
                sid = url_encode(&school.id),
                pa = url_encode(&a.path),
                la = esc_attr(text),
                cnt = a.count,
                te = esc(text),
            ));
        }
        rows.push_str(&format!(
            r##"<li class="yr-row yr-row--conc"><span class="yr-lbl">Annales</span><div class="yr-sess">{chips}</div></li>"##
        ));
    }

    if show_themes {
        for t in &school.themes {
            if !st.conc_theme.is_empty() && t.id != st.conc_theme {
                continue;
            }
            shown += 1;
            let raw_count = if t.total_count > 0 { t.total_count } else { t.quiz_count };
            let count = if school.questions_per_exam > 0 && raw_count > 0 {
                raw_count.min(school.questions_per_exam)
            } else {
                raw_count
            };
            let href = if t.total_count > 0 || t.quiz_path.is_none() {
                format!(
                    "#/eleve/{}/concours/{}?mode=training&theme={}",
                    esc_attr(class_id),
                    url_encode(&school.id),
                    url_encode(&t.id),
                )
            } else {
                format!(
                    "#/eleve/{}/concours/{}?mode=training&path={}",
                    esc_attr(class_id),
                    url_encode(&school.id),
                    url_encode(t.quiz_path.as_deref().unwrap_or("")),
                )
            };
            let meta_html = if count > 0 {
                format!(r##"<span class="idx-meta">{count} q.</span>"##)
            } else {
                String::new()
            };
            rows.push_str(&format!(
                r##"<li>
                  <a class="clean-it idx-row" href="{href}">
                    <span class="clean-it__t">{title}</span>
                    {meta_html}
                    <span class="clean-it__ch">{chev}</span>
                  </a>
                </li>"##,
                title = esc(&t.name),
                chev = icon("chevron-right", 14, ""),
            ));
        }
    }

    if shown == 0 {
        r##"<div class="empty"><div>Aucun sujet disponible.</div></div>"##.into()
    } else {
        format!(r##"<ul class="clean-lst">{rows}</ul>"##)
    }
}

pub fn render_concours_body(data: &DashboardData, st: &DashboardState, store: &Store) -> String {
    let results_html = render_concours_results(data, st, store);
    format!(r##"<div id="conc-results">{results_html}</div>"##)
}

fn render_concours_tab(data: &DashboardData, st: &DashboardState, store: &Store) -> String {
    let schools = collect_concours_schools(data);
    if schools.is_empty() {
        return format!(r##"<div class="empty">{}<div>Aucun concours configuré.</div></div>"##, icon("target", 22, ""));
    }
    let active_sid = active_concours_school_id(data, st);

    let act_csch = data_action(Action::ConcSchool);
    let school_btns: String = schools
        .iter()
        .map(|s| {
            format!(
                r##"<button type="button" class="cc-school-tab" {act_csch} data-school="{sid}" aria-selected="{sel}">{lbl}</button>"##,
                sid = esc_attr(&s.id),
                sel = s.id == active_sid,
                lbl = esc(&s.tab_label),
            )
        })
        .collect();

    let body_html = render_concours_body(data, st, store);

    format!(
        r##"<div class="flt-dock">
            <div class="flt-row">
              <div class="cc-school-tabs" id="cc-school-tabs" role="tablist" aria-label="École">
                <span class="cc-school-pill" aria-hidden="true"></span>
                {school_btns}
              </div>
              <div class="cc-filters" role="group" aria-label="Mode">
                <span class="cc-morph-pill" aria-hidden="true"></span>
                <button type="button" class="cc-fbtn" {act_ck} data-kind="" aria-pressed="{k_all}">Tous</button>
                <button type="button" class="cc-fbtn" {act_ck} data-kind="annales" aria-pressed="{k_ann}">Annales</button>
                <button type="button" class="cc-fbtn" {act_ck} data-kind="themes" aria-pressed="{k_thm}">Thèmes</button>
                <button type="button" class="cc-fbtn" {act_ck} data-kind="simulation" aria-pressed="{k_sim}">Simulation</button>
              </div>
            </div>
          </div>
          <div id="conc-body" class="cc-body" data-school="{active_sid}">{body_html}</div>"##,
        act_ck = data_action(Action::ConcKind),
        k_all = st.conc_kind.is_empty(),
        k_ann = st.conc_kind == "annales",
        k_thm = st.conc_kind == "themes",
        k_sim = st.conc_kind == "simulation",
        active_sid = esc_attr(&active_sid),
    )
}

/* ═══════════════════════════ CADRE RÉFÉRENTIEL (MASTERY LENS) ═══════════════════════════ */

fn count_cadre_skills(cadre: Option<&Value>) -> usize {
    let Some(doc) = cadre else { return 0 };
    if let Some(secs) = doc.get("sections").and_then(Value::as_array) {
        return secs.iter().filter(|s| s["category"].as_str() == Some("method")).count();
    }
    let mut n = 0;
    if let Some(domains) = doc.get("domains").or_else(|| doc.get("domaines")).and_then(Value::as_array) {
        for d in domains {
            if let Some(chs) = d.get("chapters").or_else(|| d.get("chapitres")).and_then(Value::as_array) {
                for ch in chs {
                    if let Some(sk) = ch.get("skills").or_else(|| ch.get("competences")).and_then(Value::as_array) {
                        n += sk.len();
                    }
                }
            } else if let Some(sk) = d.get("skills").or_else(|| d.get("competences")).and_then(Value::as_array) {
                n += sk.len();
            }
        }
    }
    n
}

pub fn render_cadre_view(class_id: &str, cadre: Option<&Value>, st: &DashboardState, store: &Store) -> String {
    let Some(doc) = cadre else {
        return format!(
            r##"<main class="page-main"><div class="empty">{}<div>Cadre référentiel indisponible.</div><a class="btn sm" href="#/eleve/{}">Retour</a></div></main>"##,
            icon("target", 22, ""),
            esc_attr(class_id)
        );
    };

    let total_skills = count_cadre_skills(Some(doc));
    let mastered = store.mastered_count(class_id);
    let remaining = total_skills.saturating_sub(mastered);
    let pct = if total_skills > 0 { (mastered * 100) / total_skills } else { 0 };

    // Parse flat `sections` format (category: domain | subdomain | method)
    let mut grouped: Vec<(String, Vec<(String, Vec<(String, String)>)>)> = Vec::new();
    if let Some(secs) = doc.get("sections").and_then(Value::as_array) {
        for (i, item) in secs.iter().enumerate() {
            let cat = item["category"].as_str().unwrap_or("");
            let id = item["id"].as_str().map(|s| s.to_string()).unwrap_or_else(|| format!("sk-{i}"));
            let txt = item["title"].as_str().unwrap_or("").to_string();
            match cat {
                "domain" => {
                    grouped.push((txt, Vec::new()));
                }
                "subdomain" => {
                    if grouped.is_empty() {
                        grouped.push(("Programme".into(), Vec::new()));
                    }
                    grouped.last_mut().unwrap().1.push((txt, Vec::new()));
                }
                "method" => {
                    if grouped.is_empty() {
                        grouped.push(("Programme".into(), Vec::new()));
                    }
                    let subs = &mut grouped.last_mut().unwrap().1;
                    if subs.is_empty() {
                        subs.push(("Compétences".into(), Vec::new()));
                    }
                    subs.last_mut().unwrap().1.push((id, txt));
                }
                _ => {}
            }
        }
    }

    // Domain chips with live mastery fraction
    let act_cdom = data_action(Action::CadreDomain);
    let mut domain_chips = format!(
        r##"<button type="button" class="flt-chip" {act_cdom} data-domain="" aria-pressed="{}">Tous</button>"##,
        st.cadre_domain.is_empty()
    );
    for (dom_title, subs) in &grouped {
        let mut d_tot = 0usize;
        let mut d_done = 0usize;
        for (_, skills) in subs {
            for (sk_id, _) in skills {
                d_tot += 1;
                if store.is_skill_mastered(class_id, sk_id) {
                    d_done += 1;
                }
            }
        }
        domain_chips.push_str(&format!(
            r##"<button type="button" class="flt-chip" {act_cdom} data-domain="{da}" aria-pressed="{sel}">{de} <em class="flt-cnt">{d_done}/{d_tot}</em></button>"##,
            da = esc_attr(dom_title),
            sel = st.cadre_domain == *dom_title,
            de = esc(dom_title),
        ));
    }

    let mut sections_html = String::new();
    let act_ctog = data_action(Action::CadreToggle);
    for (dom_title, subs) in &grouped {
        if !st.cadre_domain.is_empty() && st.cadre_domain != *dom_title {
            continue;
        }
        let mut subs_html = String::new();
        for (sub_title, skills) in subs {
            let mut done_in_sub = 0usize;
            let mut skills_html = String::new();
            let mut visible_in_sub = 0usize;
            for (sk_id, sk_txt) in skills {
                let done = store.is_skill_mastered(class_id, sk_id);
                if st.cadre_status == "todo" && done {
                    continue;
                }
                if st.cadre_status == "done" && !done {
                    continue;
                }
                visible_in_sub += 1;
                if done { done_in_sub += 1; }
                skills_html.push_str(&format!(
                    r##"<button type="button" class="cadre-skill{dcls}" {act_ctog} data-skill="{sid}" aria-pressed="{done}">
                      <span class="cadre-skill__txt">{txt}</span>
                      <span class="cadre-skill__box" aria-hidden="true">✓</span>
                    </button>"##,
                    dcls = if done { " is-done" } else { "" },
                    sid = esc_attr(sk_id),
                    txt = render_math_inline(sk_txt),
                ));
            }
            if visible_in_sub > 0 {
                let complete_cls = if done_in_sub == visible_in_sub { " is-complete" } else { "" };
                subs_html.push_str(&format!(
                    r##"<div class="cadre-sub{complete_cls}">
                      <div class="cadre-sub__hd">
                        <h3 class="cadre-sub__title"><i class="cadre-sub__dot" aria-hidden="true"></i>{}</h3>
                        <span class="cadre-sub__cnt">{done_in_sub}/{visible_in_sub}</span>
                      </div>
                      <div class="cadre-sub__rail">{skills_html}</div>
                    </div>"##,
                    render_inline_title(sub_title),
                ));
            }
        }
        if !subs_html.is_empty() {
            sections_html.push_str(&format!(
                r##"<h2 class="cadre-domain">{}</h2>{subs_html}"##,
                render_inline_title(dom_title),
            ));
        }
    }

    if sections_html.is_empty() {
        sections_html = format!(
            r##"<div class="empty"><div>Aucune compétence dans cette vue.</div><button type="button" class="flt-reset" {act}>Tout afficher</button></div>"##,
            act = data_action(Action::CadreReset),
        );
    }

    let done_banner = if total_skills > 0 && mastered >= total_skills {
        r##"<div class="cadre-done-banner"><strong>Bravo !</strong> Cadre référentiel entièrement maîtrisé.</div>"##
    } else {
        ""
    };

    format!(
        r##"<main class="page-main" id="cadre-page">
          <div class="top">
            <a class="back" href="#/eleve/{cid}">{ico_back} Programme</a>
            <span class="cnt">{mastered} / {total_skills} · {pct}%</span>
          </div>
          <div class="bar"><i style="width:{pct}%"></i></div>
          <header class="hero-header hero-header--compact">
            <p class="hero-kicker">{cls_esc}</p>
            <h1 tabindex="-1">Cadre référentiel</h1>
          </header>
          <div class="flt-dock">
            <div class="flt-row">
              <div class="exam-filters" role="group" aria-label="Maîtrise">
                <span class="ef-morph-pill" aria-hidden="true"></span>
                <button type="button" class="ef-btn" {act_cst} data-status="" aria-pressed="{s_all}">Tout <em class="flt-cnt">{total_skills}</em></button>
                <button type="button" class="ef-btn" {act_cst} data-status="todo" aria-pressed="{s_todo}">À revoir <em class="flt-cnt">{remaining}</em></button>
                <button type="button" class="ef-btn" {act_cst} data-status="done" aria-pressed="{s_done}">Maîtrisé <em class="flt-cnt">{mastered}</em></button>
              </div>
            </div>
            <div class="flt-rail" role="group" aria-label="Domaines">{domain_chips}</div>
          </div>
          <div>{sections_html}</div>
          {done_banner}
        </main>"##,
        cid = esc_attr(class_id),
        ico_back = icon("chevron-left", 15, ""),
        cls_esc = esc(&format_class_name(class_id)),
        act_cst = data_action(Action::CadreStatus),
        s_all = st.cadre_status.is_empty(),
        s_todo = st.cadre_status == "todo",
        s_done = st.cadre_status == "done",
    )
}

/// Marque l'étape recommandée (`data-next`) : la tentative de quiz en cours si elle
/// existe, sinon la première étape ouverte qui n'est pas terminée. Elle seule porte
/// le bouton plein ; les autres restent au trait.
fn mark_next_step(steps_html: &mut String, prefer_quiz: bool) {
    const OPEN: &str = r#"class="stp" data-state=""#;
    let mut pick: Option<usize> = None;
    let mut from = 0;
    while let Some(rel) = steps_html[from..].find(OPEN) {
        let at = from + rel;
        let state_at = at + OPEN.len();
        let done = steps_html[state_at..].starts_with('d');
        let li_start = steps_html[..at].rfind("<li ").unwrap_or(at);
        let is_quiz = steps_html[li_start..at].contains(r#"data-kind="quiz""#);
        if prefer_quiz && is_quiz {
            pick = Some(at);
            break;
        }
        if !done && pick.is_none() {
            pick = Some(at);
            if !prefer_quiz {
                break;
            }
        }
        from = state_at;
    }
    if let Some(at) = pick {
        steps_html.insert_str(at + r#"class="stp""#.len(), r#" data-next="1""#);
    }
}

/// État du bouton « Quiz » d'un chapitre, dérivé de la progression réelle :
/// `(data-state, classes de l'icône, data-cta, libellé, sous-titre)`.
/// Une tentative entamée (réponses déjà validées) prime : « Reprendre · 7/20 ».
fn quiz_step_state(
    is_ar: bool,
    best: Option<u64>,
    attempt: Option<(u64, u64)>,
    review_due: bool,
    guest: bool,
) -> (&'static str, &'static str, &'static str, &'static str, String) {
    let score = |p: u64| format!("{} {}", if is_ar { "النتيجة" } else { "Score" }, fmt_pct(p as f64));
    if let Some((done, total)) = attempt {
        let sub = if is_ar { format!("قيد الإنجاز · {done}/{total}") } else { format!("En cours · {done}/{total}") };
        return ("p", "si u p", "p", if is_ar { "استئناف" } else { "Reprendre" }, sub);
    }
    match best {
        Some(b) if b >= 60 && review_due => (
            "p",
            "si u p",
            "r",
            if is_ar { "مراجعة" } else { "Réviser" },
            format!("{} · {}", score(b), if is_ar { "للمراجعة" } else { "à réactiver" }),
        ),
        Some(b) if b >= 60 => ("d", "si u d", "d", if is_ar { "إعادة" } else { "Refaire" }, score(b)),
        Some(b) => ("p", "si u p", "p", if is_ar { "تحسين" } else { "Améliorer" }, score(b)),
        None => (
            "",
            "si u",
            "",
            if is_ar { "بدء" } else { "Démarrer" },
            match (is_ar, guest) {
                (true, true) => "مؤقت · مجاني".into(),
                (true, false) => "اختبار مؤقت".into(),
                (false, true) => "Chronométré · Offert".into(),
                (false, false) => "Chronométré".into(),
            },
        ),
    }
}

/// État du bouton « Exercices » : terminé (« Revoir »), entamé (« Continuer · 3/12 »)
/// ou encore jamais ouvert (« Ouvrir »).
fn exercise_step_state(
    is_ar: bool,
    done: usize,
    total: Option<u64>,
    started: bool,
    guest: bool,
) -> (&'static str, &'static str, &'static str, &'static str, String) {
    let done_u = done as u64;
    match total {
        Some(t) if t > 0 && done_u >= t => (
            "d",
            "si u d",
            "d",
            if is_ar { "مراجعة" } else { "Revoir" },
            if is_ar { format!("مكتملة · {t}/{t}") } else { format!("Série terminée · {t}/{t}") },
        ),
        _ if done > 0 => (
            "p",
            "si u p",
            "p",
            if is_ar { "متابعة" } else { "Continuer" },
            match (is_ar, total.filter(|t| *t > 0)) {
                (true, Some(t)) => format!("{done}/{t} منجز"),
                (true, None) => format!("{done} منجز"),
                (false, Some(t)) => format!("{done}/{t} validé{}", if done > 1 { "s" } else { "" }),
                (false, None) => format!("{done} validé{}", if done > 1 { "s" } else { "" }),
            },
        ),
        _ if started => (
            "p",
            "si u p",
            "p",
            if is_ar { "متابعة" } else { "Continuer" },
            if is_ar { "قيد الإنجاز".into() } else { "En cours".into() },
        ),
        _ => (
            "",
            "si u",
            "",
            if is_ar { "فتح" } else { "Ouvrir" },
            match (is_ar, guest) {
                (true, true) => "سلسلة تمارين · مجاني".into(),
                (true, false) => "سلسلة تمارين".into(),
                (false, true) => "Série d’exercices · Offert".into(),
                (false, false) => "Série d’exercices".into(),
            },
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(kind: &str, state: &str) -> String {
        format!(r#"<li data-kind="{kind}" class="stp" data-state="{state}"><a class="stp-btn"></a></li>"#)
    }

    #[test]
    fn only_the_recommended_step_is_marked_next() {
        // Fiche lue, quiz pas encore fait : le quiz est l'étape recommandée.
        let mut html = [step("revision", "d"), step("quiz", ""), step("exercices", "")].concat();
        mark_next_step(&mut html, false);
        assert_eq!(html.matches("data-next").count(), 1);
        assert!(html.contains(r#"<li data-kind="quiz" class="stp" data-next="1" data-state="">"#));

        // Une tentative de quiz en cours passe devant une fiche entamée.
        let mut html = [step("revision", "p"), step("quiz", "p"), step("exercices", "")].concat();
        mark_next_step(&mut html, true);
        assert!(html.contains(r#"<li data-kind="quiz" class="stp" data-next="1""#));
        assert_eq!(html.matches("data-next").count(), 1);

        // Tout est terminé, ou tout est verrouillé : aucune action pleine.
        let mut html = [step("revision", "d"), step("quiz", "d")].concat();
        mark_next_step(&mut html, false);
        assert!(!html.contains("data-next"));
        let mut html = r#"<li data-kind="quiz" class="stp l" aria-disabled="true"></li>"#.to_string();
        mark_next_step(&mut html, false);
        assert!(!html.contains("data-next"));
    }

    #[test]
    fn step_buttons_follow_real_progress() {
        // Quiz entamé (7/20) sans tentative terminée : « Reprendre », plus « Démarrer ».
        let (st, _, cta, lbl, sub) = quiz_step_state(false, None, Some((7, 20)), false, false);
        assert_eq!((st, cta, lbl), ("p", "p", "Reprendre"));
        assert_eq!(sub, "En cours · 7/20");
        // Une tentative en cours prime même après un ancien score.
        assert_eq!(quiz_step_state(false, Some(80), Some((3, 20)), false, false).3, "Reprendre");
        assert_eq!(quiz_step_state(false, None, None, false, false).3, "Démarrer");
        assert_eq!(quiz_step_state(false, Some(80), None, false, false).3, "Refaire");
        assert_eq!(quiz_step_state(false, Some(40), None, false, false).3, "Améliorer");

        // Exercices : 1 sur 12 n'est pas « terminé ».
        let (st, _, _, lbl, sub) = exercise_step_state(false, 1, Some(12), true, false);
        assert_eq!((st, lbl), ("p", "Continuer"));
        assert_eq!(sub, "1/12 validé");
        assert_eq!(exercise_step_state(false, 12, Some(12), true, false).0, "d");
        assert_eq!(exercise_step_state(false, 12, Some(12), true, false).3, "Revoir");
        assert_eq!(exercise_step_state(false, 0, Some(12), true, false).4, "En cours");
        assert_eq!(exercise_step_state(false, 0, Some(12), false, false).3, "Ouvrir");
    }

    #[test]
    fn subthemes_match_suites_embedded_in_analyse() {
        let ex = json!({
            "id": "nat2008n-ex4",
            "number": 4,
            "theme": "analyse",
            "subThemes": ["suites-numeriques"],
            "points": 11,
            "topic": "Analyse et suite récurrente"
        });
        assert!(exercise_matches_theme(&ex, "analyse"));
        assert!(exercise_matches_theme(&ex, "suites-numeriques"));
        assert!(!exercise_matches_theme(&ex, "probabilites"));
    }

    #[test]
    fn exam_themes_counts_include_subthemes_when_all_loaded() {
        let index = json!({
            "themes": [
                { "id": "analyse", "name": "Étude de fonctions" },
                { "id": "suites-numeriques", "name": "Suites Numériques" }
            ],
            "examens": [
                {
                    "id": "nat-2008-n",
                    "year": 2008,
                    "session": "normale",
                    "exerciseCount": 4,
                    "path": "data/2eme-bac-sc-ex/examen/nat_2008_normale.json"
                }
            ]
        });
        let mut docs = BTreeMap::new();
        docs.insert(
            "data/2eme-bac-sc-ex/examen/nat_2008_normale.json".into(),
            json!({
                "exercises": [
                    { "id": "ex4", "number": 4, "theme": "analyse", "subThemes": ["suites-numeriques"], "points": 11, "topic": "Fonction et suite" }
                ]
            }),
        );
        let st = DashboardState {
            exam_filter: "themes".into(),
            exam_open: "t-suites-numeriques".into(),
            ..DashboardState::default()
        };
        let res = render_exams_results("2eme-bac-sc-ex", Some(&index), &docs, &st, &Store::new());
        assert!(res.contains(r#"<li class="acc open" data-acc="t-suites-numeriques">"#), "{res}");
        assert!(res.contains(r#"<span class="acc-t">Suites Numériques</span>"#));
        assert!(res.contains("Exercice 4"));
        assert!(!res.contains("11 pts") && !res.contains("Fonction et suite"), "no title nor barème in the list: {res}");
        assert!(res.contains("?theme=suites-numeriques&ex=ex4"));
    }

    #[test]
    fn class_label_sets_french_ordinals_in_superscript() {
        let h = class_crumb("2eme-bac-sc-ex", "2e Bac Sciences Expérimentales", false);
        assert!(h.contains(r#"<span class="hk-niv">2<sup>e</sup>&nbsp;Bac</span><span class="hk-fil hk-long">Sciences Expérimentales</span><span class="hk-fil hk-court" aria-hidden="true">Sc. Exp.</span>"#));
        assert!(h.contains(r#"aria-label="2e Bac Sciences Expérimentales · Changer de classe""#));
        let c = class_crumb("1ere-annee-college", "1re année collégiale", false);
        assert!(c.contains(r#"<span class="hk-fil">1<sup>re</sup>&nbsp;année</span>"#));
        assert_eq!(ordinal_html("2ème Bac"), "2<sup>e</sup>&nbsp;Bac");
        assert_eq!(ordinal_html("1ère Bac"), "1<sup>re</sup>&nbsp;Bac");
        assert_eq!(ordinal_html("Tronc commun"), "Tronc commun");
        assert_eq!(ordinal_html("2024"), "2024");
    }

    #[test]
    fn exam_years_rows() {
        let mut exams = Vec::new();
        for y in [2025u64, 2024, 2021, 2020, 2016, 2008] {
            for sess in ["normale", "rattrapage"] {
                exams.push(json!({ "id": format!("e{y}{sess}"), "year": y, "session": sess, "exerciseCount": 4, "path": format!("data/c/examen/{y}_{sess}.json") }));
            }
        }
        let index = json!({ "examens": exams });
        let docs = BTreeMap::new();
        let store = Store::new();

        // Une ligne par année, sans dépli ; deux pastilles, normale d'abord.
        let res = render_exams_results("c", Some(&index), &docs, &DashboardState::default(), &store);
        assert_eq!(res.matches(r#"<li class="yr-row""#).count(), 6, "{res}");
        assert!(!res.contains("acc-hd"), "Sujets has no accordion: {res}");
        let y24 = &res[res.find(r#">2024</span>"#).unwrap()..];
        let y24 = &y24[..y24.find(r#">2021</span>"#).unwrap()];
        assert!(y24.find(r#"data-sess="n""#).unwrap() < y24.find(r#"data-sess="r""#).unwrap());
        assert!(y24.contains(r##"href="#/eleve/c/examen/data/c/examen/2024_rattrapage.json" aria-label="2024 · Session rattrapage""##), "{y24}");
    }
}
