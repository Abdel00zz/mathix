//! Student Dashboard (Apprendre, Examens, Problèmes, Olympiades, Concours) + Cadre Référentiel.
//! Features concise editorial typography and innovative zero-search-bar Smart Facet Filtering (.flt-dock).

use std::collections::{BTreeMap, BTreeSet};
use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{esc, esc_attr, fmt_pct, format_class_name, icon, theme_toggle_button_compact, url_encode};
use crate::math_html::{render_inline_title, render_math_inline};
use crate::store::{Store, EXERCISE_UNLOCK_THRESHOLD, QUIZ_UNLOCK_THRESHOLD};

#[derive(Clone, Debug, Default)]
pub struct DashboardState {
    pub active_tab: String,
    // Problèmes smart facets (no search bar)
    pub prob_theme: String,
    pub prob_diff: String,   // "" | "facile" | "moyen" | "difficile"
    pub prob_status: String, // "" | "unread" | "started"
    // Examens smart facets
    pub exam_filter: String,  // "" | "year" | "themes" | "simulations"
    pub exam_year: String,
    pub exam_session: String, // "" | "normale" | "rattrapage"
    pub exam_theme: String,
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
        if let Some(arr) = doc.get(*k).and_then(Value::as_array) {
            if !arr.is_empty() {
                return true;
            }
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
        format!(r##"<span class="tab-lock-ico" aria-hidden="true">{}</span>"##, icon("lock", 12, ""))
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
              <span class="hero-kicker">{cls_esc}</span>
              <div class="hero-actions">
                {google_chip}
                {theme_btn}
              </div>
            </div>
            <h1 id="hi" class="ar-auto" data-greet="1" tabindex="-1">{greeting}</h1>
          </header>
          <nav class="tabs" id="nav-tabs" role="tablist" aria-label="Sections">
            <span class="morph-pill" aria-hidden="true"></span>
            {tabs_html}
          </nav>
          <section id="dash-panel" data-tab="{active_tab}">{panel_html}</section>
        </main>"##,
        cls_esc = esc(&cls_title),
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
        .cloned()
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
        format!(
            r##"<li class="stp l stp--account" data-locked="true" title="{lock_title_attr}">
              <span class="si l" aria-hidden="true">{lock}</span>
              <span class="tx"><b class="ar-auto">{label}</b><small class="ar-auto">{detail}</small></span>
              <button type="button" class="stp-btn stp-btn--acct ar-auto" {act} data-reason="{reason}">{acct_cta}</button>
            </li>"##,
            lock = icon("lock", 17, ""),
            act = data_action(Action::RequireAccount),
        )
    };

    let mut total_pct_sum: u64 = 0;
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
        let revisions = ch.get("revisions").and_then(Value::as_array).cloned().unwrap_or_default();
        let quizzes = ch.get("quizzes").and_then(Value::as_array).cloned().unwrap_or_default();
        let has_exercises = ch.get("hasExercises").and_then(Value::as_bool).unwrap_or(true);

        let rev_pct = store.revision_pct(class_id, ch_id, None);
        let quiz_best = store.quiz_best_pct(class_id, ch_id);
        let quiz_ans = store.quiz_answered_pct(class_id, ch_id);
        let ex_done = store.count_exercises_done(class_id, ch_id);
        let (quiz_open, ex_open) = store.unlock_state(class_id, ch_id, title);

        let ex_total_est = if has_exercises {
            ch.get("exerciseCount")
                .and_then(Value::as_u64)
                .unwrap_or((ex_done as u64).max(4))
        } else {
            0
        };
        let (blanks_worked, blanks_total) = store.chapter_blank_stats(class_id, ch_id);
        let mastery_res = json_engine::exercise::op_chapter_mastery(&json!({
            "lang": store.lang(),
            "hasRevision": !revisions.is_empty(),
            "hasQuiz": !quizzes.is_empty(),
            "exerciseTotal": ex_total_est,
            "revPct": rev_pct,
            "blanksWorked": blanks_worked,
            "blanksTotal": blanks_total,
            "quizBestPct": quiz_best.unwrap_or(0),
            "quizAnsweredPct": quiz_ans,
            "quizSubmitted": quiz_best.is_some(),
            "exercises": store.chapter_exercises_map(class_id, ch_id),
        }));
        // Répétition espacée : un chapitre réussi mais dont la rétention estimée est passée sous
        // le seuil (ou fragilisé par des échecs récents) est signalé dans les éléments existants
        // (étape Quiz + ligne de conseil), au lieu d'afficher « terminé » indéfiniment.
        let review_due = store
            .chapter_retention(class_id, ch_id)
            .filter(|r| matches!(r.status, "a-revoir" | "fragile"));
        // Côté élève : un conseil d'action, sans pourcentage (le chiffre exact reste côté enseignant).
        let review_rec = review_due.as_ref().map(|r| {
            let fragile = r.status == "fragile";
            match (is_ar, fragile) {
                (true, true) => "مراجعة مقترحة: أخطاء متكررة مؤخرًا، أعد قراءة الملخص ثم أعد الاختبار".to_string(),
                (true, false) => "مراجعة مقترحة: مرّ وقت على آخر اختبار، أعد قراءة الملخص ثم أعد الاختبار".to_string(),
                (false, true) => "Révision conseillée : erreurs récentes répétées, relis la fiche puis refais le quiz".to_string(),
                (false, false) => "Révision conseillée : ton dernier quiz date un peu, relis la fiche puis refais le quiz pour ancrer le chapitre".to_string(),
            }
        });
        let mastery_rec = review_rec.as_deref().unwrap_or_else(|| {
            mastery_res
                .get("recommendation")
                .and_then(Value::as_str)
                .unwrap_or("")
        });
        let has_started = rev_pct > 0 || quiz_best.is_some() || quiz_ans > 0 || ex_done > 0;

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
        total_pct_sum += ch_pct;

        let is_guest_claimed = !is_auth && quota.claimed_ch_id.as_deref() == Some(ch_id);
        let is_chapter_allowed = is_auth || !has_claimed || is_guest_claimed;

        let is_open = match open_id_valid {
            Some("") => false,
            Some(open_id) => open_id == ch_id,
            None => {
                if !is_auth {
                    quota.default_open_ch_id.as_deref() == Some(ch_id)
                        || (quota.default_open_ch_id.is_none() && idx == 0)
                } else {
                    idx == 0
                }
            }
        };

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
                    r##"<li class="stp" data-state="{st_attr}">
                      <span class="{si_cls}" aria-hidden="true">{ico}</span>
                      <span class="tx"><b class="ar-auto">{lbl_rev}</b><small class="ar-auto">{sub_txt}</small></span>
                      <a class="stp-btn ar-auto" data-cta="{cta_attr}" href="#/eleve/{cid}/revision/{chid}/{rpath}">{cta_lbl}</a>
                    </li>"##,
                    ico = icon("lock-open", 17, ""),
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
                        r##"<li class="stp" data-state="{ea}">
                          <span class="{esi}" aria-hidden="true">{ico}</span>
                          <span class="tx"><b>Fiche {} · {}</b><small>{}</small></span>
                          <a class="stp-btn ar-auto" data-cta="{ec}" href="#/eleve/{cid}/revision/{chid}/{ep}">{elbl}</a>
                        </li>"##,
                        k + 1,
                        render_inline_title(et),
                        if epct > 0 { format!("Lu · {}", fmt_pct(epct as f64)) } else { "Complément".into() },
                        ico = icon("lock-open", 17, ""),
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
                    let qb = quiz_best.unwrap_or(0);
                    let (st_attr, si_cls, cta_attr, cta_lbl, sub_txt) = if qb >= 60 && review_due.is_some() {
                        ("p", "si u p", "p", if is_ar { "مراجعة" } else { "Réviser" }, format!("{} {} · {}", if is_ar { "النتيجة" } else { "Score" }, fmt_pct(qb as f64), if is_ar { "للمراجعة" } else { "à réactiver" }))
                    } else if qb >= 60 {
                        ("d", "si u d", "d", if is_ar { "إعادة" } else { "Refaire" }, format!("{} {}", if is_ar { "النتيجة" } else { "Score" }, fmt_pct(qb as f64)))
                    } else if quiz_best.is_some() {
                        ("p", "si u p", "p", if is_ar { "تحسين" } else { "Améliorer" }, format!("{} {}", if is_ar { "النتيجة" } else { "Score" }, fmt_pct(qb as f64)))
                    } else {
                        ("", "si u", "", if is_ar { "بدء" } else { "Démarrer" }, if is_ar { "مؤقت · مجاني" } else { "Chronométré · Offert" }.into())
                    };
                    steps_html.push_str(&format!(
                        r##"<li class="stp" data-state="{st_attr}">
                          <span class="{si_cls}" aria-hidden="true">{ico}</span>
                          <span class="tx"><b class="ar-auto">{lbl_quiz}</b><small class="ar-auto">{sub_txt}</small></span>
                          <a class="stp-btn ar-auto" data-cta="{cta_attr}" href="#/eleve/{cid}/quiz/{chid}/{qpath}">{cta_lbl}</a>
                        </li>"##,
                        ico = icon("lock-open", 17, ""),
                        cid = esc_attr(class_id),
                        chid = esc_attr(ch_id),
                        qpath = esc_attr(q_path),
                    ));
                } else {
                    steps_html.push_str(&account_lock_row(lbl_quiz, acct_req, "quiz"));
                }
            } else if quiz_open {
                let qb = quiz_best.unwrap_or(0);
                let (st_attr, si_cls, cta_attr, cta_lbl, sub_txt) = if qb >= 60 && review_due.is_some() {
                    ("p", "si u p", "p", if is_ar { "مراجعة" } else { "Réviser" }, format!("{} {} · {}", if is_ar { "النتيجة" } else { "Score" }, fmt_pct(qb as f64), if is_ar { "للمراجعة" } else { "à réactiver" }))
                } else if qb >= 60 {
                    ("d", "si u d", "d", if is_ar { "إعادة" } else { "Refaire" }, format!("{} {}", if is_ar { "النتيجة" } else { "Score" }, fmt_pct(qb as f64)))
                } else if quiz_best.is_some() {
                    ("p", "si u p", "p", if is_ar { "تحسين" } else { "Améliorer" }, format!("{} {}", if is_ar { "النتيجة" } else { "Score" }, fmt_pct(qb as f64)))
                } else {
                    ("", "si u", "", if is_ar { "بدء" } else { "Démarrer" }, if is_ar { "اختبار مؤقت" } else { "Chronométré" }.into())
                };
                steps_html.push_str(&format!(
                    r##"<li class="stp" data-state="{st_attr}">
                      <span class="{si_cls}" aria-hidden="true">{ico}</span>
                      <span class="tx"><b class="ar-auto">{lbl_quiz}</b><small class="ar-auto">{sub_txt}</small></span>
                      <a class="stp-btn ar-auto" data-cta="{cta_attr}" href="#/eleve/{cid}/quiz/{chid}/{qpath}">{cta_lbl}</a>
                    </li>"##,
                    ico = icon("lock-open", 17, ""),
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
                    r##"<li class="stp l" aria-disabled="true" title="Lisez {QUIZ_UNLOCK_THRESHOLD}&nbsp;% du cours pour débloquer">
                      <span class="si l" aria-hidden="true">{lock}</span>
                      <span class="tx"><b class="ar-auto">{lbl_quiz}</b><small class="ar-auto">{lock_sub}</small></span>
                      <span class="stp-lock-tag ar-auto">{lock_tag}</span>
                    </li>"##,
                    lock = icon("lock", 17, ""),
                ));
            }
        }

        // 3. Exercises (toute la série du chapitre offert est accessible en accès sans compte)
        if has_exercises {
            if !is_auth {
                if store.is_guest_allowed_exercise_chapter(class_id, class_doc, ch_id) {
                    let (st_attr, si_cls, cta_attr, cta_lbl, sub_txt) = if ex_done > 0 {
                        (
                            "d",
                            "si u d",
                            "d",
                            if is_ar { "متابعة" } else { "Continuer" },
                            if is_ar {
                                format!("{ex_done} منجز")
                            } else {
                                format!("{ex_done} validé{}", if ex_done > 1 { "s" } else { "" })
                            },
                        )
                    } else {
                        (
                            "",
                            "si u",
                            "",
                            if is_ar { "فتح" } else { "Ouvrir" },
                            if is_ar { "سلسلة تمارين · مجاني" } else { "Série d’exercices · Offert" }.into(),
                        )
                    };
                    steps_html.push_str(&format!(
                        r##"<li class="stp" data-state="{st_attr}">
                          <span class="{si_cls}" aria-hidden="true">{ico}</span>
                          <span class="tx"><b class="ar-auto">{lbl_exo}</b><small class="ar-auto">{sub_txt}</small></span>
                          <a class="stp-btn ar-auto" data-cta="{cta_attr}" href="#/eleve/{cid}/exercices/{chid}">{cta_lbl}</a>
                        </li>"##,
                        ico = icon("lock-open", 17, ""),
                        cid = esc_attr(class_id),
                        chid = esc_attr(ch_id),
                    ));
                } else {
                    steps_html.push_str(&account_lock_row(lbl_exo, acct_req, "exercices"));
                }
            } else if ex_open {
                let (st_attr, si_cls, cta_attr, cta_lbl, sub_txt) = if ex_done > 0 {
                    ("d", "si u d", "d", if is_ar { "متابعة" } else { "Continuer" }, if is_ar { format!("{ex_done} منجز") } else { format!("{ex_done} validé{}", if ex_done > 1 { "s" } else { "" }) })
                } else {
                    ("", "si u", "", if is_ar { "فتح" } else { "Ouvrir" }, if is_ar { "سلسلة تمارين" } else { "Série d’exercices" }.into())
                };
                steps_html.push_str(&format!(
                    r##"<li class="stp" data-state="{st_attr}">
                      <span class="{si_cls}" aria-hidden="true">{ico}</span>
                      <span class="tx"><b class="ar-auto">{lbl_exo}</b><small class="ar-auto">{sub_txt}</small></span>
                      <a class="stp-btn ar-auto" data-cta="{cta_attr}" href="#/eleve/{cid}/exercices/{chid}">{cta_lbl}</a>
                    </li>"##,
                    ico = icon("lock-open", 17, ""),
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
                    r##"<li class="stp l" aria-disabled="true" title="Complétez {EXERCISE_UNLOCK_THRESHOLD}&nbsp;% du quiz pour débloquer">
                      <span class="si l" aria-hidden="true">{lock}</span>
                      <span class="tx"><b class="ar-auto">{lbl_exo}</b><small class="ar-auto">{lock_sub}</small></span>
                      <span class="stp-lock-tag ar-auto">{lock_tag}</span>
                    </li>"##,
                    lock = icon("lock", 17, ""),
                ));
            }
        }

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
                ico = icon("lock", 13, ""),
            );
            if ch_pct > 0 {
                format!("{lock_ico}<span>{ch_pct}&nbsp;%</span>")
            } else {
                lock_ico
            }
        } else {
            format!("<span>{ch_pct}&nbsp;%</span>")
        };

        let guide_html = if has_started && !mastery_rec.is_empty() {
            format!(r##"<p class="ch-guide">{}</p>"##, esc(mastery_rec))
        } else {
            String::new()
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
            r##"<li class="ch{open_cls}{guest_cls}" data-ch-id="{chid}"{prog_attr}>
              <span class="node" style="--p:{ch_pct}"><span>{num}</span></span>
              <button type="button" class="head" {act_ch} data-ch="{chid}" aria-expanded="{is_open}"{head_tip_attr}>
                <span class="head-main">
                  <span class="ttl">{title_html}</span>
                  {ch_badge_html}
                </span>
                <span class="rside">
                  {rside_meta_html}
                  {chev}
                </span>
              </button>
              <div class="panel"><div>{pilot_note_html}<ul class="steps">{steps_html}</ul>{guide_html}</div></div>
            </li>"##,
            act_ch = data_action(Action::DashToggleChapter),
            open_cls = if is_open { " open" } else { "" },
            chid = esc_attr(ch_id),
            num = idx + 1,
            title_html = render_inline_title(title),
            chev = icon("chevron-down", 14, "chev"),
        ));
    }

    let avg_pct = if !chapters.is_empty() {
        total_pct_sum / chapters.len() as u64
    } else {
        0
    };

    if chapters.is_empty() {
        return format!(
            r##"<div class="empty">{}<div>Aucun chapitre publié.</div></div>"##,
            icon("book-open", 24, "")
        );
    }

    let prog_title = if is_ar { "البرنامج الدراسي" } else { "Programme" };
    let ch_pl = if chapters.len() > 1 { "s" } else { "" };
    let total_lbl = if is_ar {
        format!("{} درس · {}&nbsp;%", chapters.len(), avg_pct)
    } else {
        format!("{} chapitre{ch_pl} · {}&nbsp;%", chapters.len(), avg_pct)
    };
    format!(
        r##"<div class="sec sec--prog">
            <h2 class="ar-auto">{prog_title}</h2>
            <span id="total" class="ar-auto">{total_lbl}</span>
          </div>
          <ol class="path">{chapter_rows}</ol>"##,
    )
}

/* ═══════════════════════════ BRIQUES COMMUNES (SYNTHÈSE · PROCHAINE ÉTAPE) ═══════════════════════════ */

/// L'action suivante proposée à l'élève dans le bandeau de synthèse.
struct NextStep {
    kicker: &'static str,
    title: String,
    href: String,
}

/// Bandeau de synthèse d'un onglet : anneau de progression, chiffre clé, détail et,
/// à droite, la prochaine étape (reprendre ou commencer). Un seul coup d'œil suffit
/// pour savoir où l'on en est et quoi faire maintenant.
fn pulse_strip(pct: u64, value: &str, label: &str, detail: &str, next: Option<NextStep>) -> String {
    let pct = pct.min(100);
    let next_html = next
        .map(|n| {
            format!(
                r##"<a class="dx-next" href="{href}">
                  <span class="dx-next__txt"><span class="dx-next__k">{k}</span><span class="dx-next__t">{t}</span></span>
                  <span class="dx-next__go" aria-hidden="true">{chev}</span>
                </a>"##,
                href = n.href,
                k = n.kicker,
                t = n.title,
                chev = icon("chevron-right", 15, ""),
            )
        })
        .unwrap_or_default();
    format!(
        r##"<div class="dx-pulse">
          <span class="dx-ring" style="--p:{pct}" role="img" aria-label="{pct} % accompli"><b>{pct}<small>%</small></b></span>
          <div class="dx-pulse__txt">
            <span class="dx-pulse__v">{value}<span class="dx-pulse__l"> {label}</span></span>
            <span class="dx-pulse__d">{detail}</span>
          </div>
          {next_html}
        </div>"##
    )
}

/// Pastilles de progression : une par exercice (pleine = validé, demi = entamé).
fn progress_dots(marks: &[Mark]) -> String {
    if marks.is_empty() {
        return String::new();
    }
    let dots: String = marks
        .iter()
        .map(|m| match m {
            Mark::Done => r##"<i class="on"></i>"##,
            Mark::Started => r##"<i class="mid"></i>"##,
            Mark::Todo => "<i></i>",
        })
        .collect();
    format!(r##"<span class="dx-dots" aria-hidden="true">{dots}</span>"##)
}

#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Todo,
    Started,
    Done,
}

/// État d'un exercice d'examen dans la progression de l'élève, avec son dernier accès.
fn exam_exercise_mark(class_id: &str, exam_id: &str, ex_id: &str, store: &Store) -> (Mark, u64) {
    match store.get_exercise(class_id, &format!("exam-{exam_id}"), ex_id) {
        Some(rec) => {
            let last = rec.get("lastActiveAt").and_then(Value::as_u64).unwrap_or(0);
            if rec.get("evaluated").and_then(Value::as_str).is_some() {
                (Mark::Done, last)
            } else {
                (Mark::Started, last)
            }
        }
        None => (Mark::Todo, 0),
    }
}

/// Progression d'un sujet d'examen : une marque par exercice et le dernier accès.
/// Sujet pas encore chargé : autant de marques vides que d'exercices annoncés.
struct ExamProgress {
    marks: Vec<Mark>,
    last: u64,
}

impl ExamProgress {
    fn done(&self) -> usize {
        self.marks.iter().filter(|m| **m == Mark::Done).count()
    }
    fn touched(&self) -> bool {
        self.marks.iter().any(|m| *m != Mark::Todo)
    }
    fn total(&self) -> usize {
        self.marks.len()
    }
}

fn exam_progress(class_id: &str, ex: &Value, exam_docs: &BTreeMap<String, Value>, store: &Store) -> ExamProgress {
    let path = ex.get("path").and_then(Value::as_str).unwrap_or("");
    let announced = ex.get("exerciseCount").and_then(Value::as_u64).unwrap_or(0) as usize;
    let Some(doc) = exam_docs.get(canonical_doc_key(path)) else {
        return ExamProgress { marks: vec![Mark::Todo; announced], last: 0 };
    };
    let eid = doc.get("id").and_then(Value::as_str).unwrap_or("exam");
    let mut marks = Vec::new();
    let mut last = 0u64;
    if let Some(exs) = doc.get("exercises").and_then(Value::as_array) {
        for (k, e) in exs.iter().enumerate() {
            let id = e.get("id").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| format!("ex{}", k + 1));
            let (m, t) = exam_exercise_mark(class_id, eid, &id, store);
            marks.push(m);
            last = last.max(t);
        }
    }
    if marks.is_empty() {
        marks = vec![Mark::Todo; announced];
    }
    ExamProgress { marks, last }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n > 1 { many } else { one })
}

/* ═══════════════════════════ PROBLÈMES (SMART FACET DOCK) ═══════════════════════════ */

fn clean_problem_subtitle(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() {
        return String::new();
    }
    let lower = s.to_lowercase();
    if lower.starts_with("problème") || lower.starts_with("probleme") {
        if let Some(pos) = s.find("—").or_else(|| s.find("–")).or_else(|| s.find(" - ")) {
            let sep_len = if s[pos..].starts_with("—") {
                "—".len()
            } else if s[pos..].starts_with("–") {
                "–".len()
            } else {
                3
            };
            return s[pos + sep_len..].trim().to_string();
        }
    }
    s.to_string()
}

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
        .cloned()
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
    for p in &list {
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
    for p in &list {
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
            lens_btns.push_str(&format!(
                r##"<button type="button" class="ef-btn" {act_pst} data-status="unread" aria-pressed="{sel}">Non lus</button>"##,
                act_pst = data_action(Action::ProbStatus),
                sel = st.prob_status == "unread",
            ));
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
    let pulse = problems_pulse(class_id, &list, store);
    format!(r##"{pulse}{dock}<div id="prob-results">{results_html}</div>"##)
}

fn problem_clean_title(p: &Value) -> String {
    let raw_title = p.get("title").and_then(Value::as_str).unwrap_or("");
    let stripped = json_engine::domain::op_problem_strip_prefix(&json!({ "title": raw_title }));
    stripped.get("title").and_then(Value::as_str).unwrap_or(raw_title).to_string()
}

/// Synthèse des problèmes : combien explorés, combien terminés, et lequel ouvrir maintenant
/// (le problème en cours le plus avancé, sinon un problème facile encore jamais ouvert).
fn problems_pulse(class_id: &str, list: &[Value], store: &Store) -> String {
    let total = list.len();
    if total == 0 {
        return String::new();
    }
    let pct_of = |p: &Value| store.revision_pct(class_id, "problemes", Some(p.get("path").and_then(Value::as_str).unwrap_or("")));
    let mut started = 0usize;
    let mut finished = 0usize;
    let mut sum = 0u64;
    let mut best_open: Option<(&Value, u64)> = None;
    for p in list {
        let pct = pct_of(p).min(100);
        sum += pct;
        if pct > 0 {
            started += 1;
        }
        if pct >= 100 {
            finished += 1;
        } else if pct > 0 && best_open.map(|(_, b)| pct > b).unwrap_or(true) {
            best_open = Some((p, pct));
        }
    }
    let href_of = |p: &Value| {
        format!(
            "#/eleve/{}/revision/problemes/{}",
            esc_attr(class_id),
            esc_attr(p.get("path").and_then(Value::as_str).unwrap_or(""))
        )
    };
    let next = if let Some((p, pct)) = best_open {
        Some(NextStep {
            kicker: "Reprendre",
            title: format!("{} <em>· {pct}&nbsp;%</em>", render_inline_title(&problem_clean_title(p))),
            href: href_of(p),
        })
    } else {
        let unread = |want: &str| {
            list.iter().find(|p| {
                pct_of(p) == 0
                    && (want.is_empty() || norm_difficulty(p.get("difficulty").and_then(Value::as_str).unwrap_or("")) == want)
            })
        };
        unread("facile").or_else(|| unread("moyen")).or_else(|| unread("")).map(|p| NextStep {
            kicker: if started == 0 { "Pour commencer" } else { "À découvrir" },
            title: render_inline_title(&problem_clean_title(p)),
            href: href_of(p),
        })
    };
    let detail = if started == 0 {
        "Des situations concrètes, du plus abordable au plus exigeant.".to_string()
    } else {
        let in_progress = started - finished;
        format!("{} · {}", plural(finished, "terminé", "terminés"), plural(in_progress, "en cours", "en cours"))
    };
    pulse_strip(
        sum / total as u64,
        &format!("{started}<small>/{total}</small>"),
        "problèmes explorés",
        &detail,
        next,
    )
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
        .cloned()
        .unwrap_or_default();
    let mut theme_labels: BTreeMap<String, String> = BTreeMap::new();
    // Une teinte stable par thème : l'œil regroupe les cartes sans lire l'étiquette.
    let mut theme_hues: BTreeMap<String, u32> = BTreeMap::new();
    if let Some(arr) = problems_doc.and_then(|d| d.get("themes")).and_then(Value::as_array) {
        for (i, t) in arr.iter().enumerate() {
            if let Some(id) = t.get("id").and_then(Value::as_str) {
                let name = t.get("name").and_then(Value::as_str).unwrap_or(id);
                theme_labels.insert(id.to_string(), name.to_string());
                theme_hues.insert(id.to_string(), (252 + i as u32 * 47) % 360);
            }
        }
    }

    let mut rows = String::new();
    let mut shown = 0usize;
    for p in &list {
        let clean_title = problem_clean_title(p);
        let theme_id = p.get("theme").and_then(Value::as_str).unwrap_or("");
        let theme_name = theme_labels.get(theme_id).map(|s| s.as_str()).unwrap_or(theme_id);
        let raw_sub = p.get("subtitle").and_then(Value::as_str).unwrap_or("");
        let clean_sub = clean_problem_subtitle(raw_sub);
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

        let sub_html = if !clean_sub.is_empty() && clean_sub.to_lowercase() != theme_name.to_lowercase() {
            format!(r##"<span class="pb-card__s">{}</span>"##, render_inline_title(&clean_sub))
        } else {
            String::new()
        };
        let level = match diff_code {
            "facile" => 1,
            "moyen" => 2,
            "difficile" => 3,
            _ => 0,
        };
        let diff_html = if level > 0 {
            let bars: String = (1..=3).map(|i| if i <= level { r##"<i class="on"></i>"## } else { "<i></i>" }).collect();
            format!(
                r##"<span class="pb-diff" data-lv="{level}"><span class="pb-diff__bars" aria-hidden="true">{bars}</span>{lbl}</span>"##,
                lbl = diff_display(diff_code),
            )
        } else {
            String::new()
        };
        let (state_cls, prog_html) = if pct >= 100 {
            (" is-done", format!(r##"<span class="pb-prog is-done">{} Terminé</span>"##, icon("check", 12, "")))
        } else if pct > 0 {
            (
                " is-started",
                format!(
                    r##"<span class="pb-prog"><span class="pb-prog__bar"><i style="width:{pct}%"></i></span>{pct}&nbsp;%</span>"##
                ),
            )
        } else {
            ("", String::new())
        };
        let hue = theme_hues.get(theme_id).copied().unwrap_or(252);
        let kicker = if theme_name.is_empty() {
            String::new()
        } else {
            format!(r##"<span class="pb-card__k">{}</span>"##, esc(theme_name))
        };
        rows.push_str(&format!(
            r##"<li>
              <a class="pb-card{state_cls}" style="--h:{hue}" href="#/eleve/{cid}/revision/problemes/{path_attr}">
                {kicker}
                <span class="pb-card__t">{title_html}</span>
                {sub_html}
                <span class="pb-card__f">{diff_html}{prog_html}</span>
              </a>
            </li>"##,
            cid = esc_attr(class_id),
            path_attr = esc_attr(path),
            title_html = render_inline_title(&clean_title),
        ));
    }

    let html = if shown == 0 {
        format!(
            r##"<div class="empty"><div>Aucun problème pour cette sélection.</div><button type="button" class="flt-reset" {act}>Tout afficher</button></div>"##,
            act = data_action(Action::ProbReset),
        )
    } else {
        format!(r##"<ul class="pb-grid">{rows}</ul>"##)
    };
    (html, shown)
}

pub fn render_problems_results(
    class_id: &str,
    problems_doc: Option<&Value>,
    st: &DashboardState,
    store: &Store,
) -> String {
    render_problems_results_counted(class_id, problems_doc, st, store).0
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

/// Simulations d'épreuve par niveau : étoiles réelles, nombre d'exercices, progression.
fn render_simulations_list(
    class_id: &str,
    exams_doc: Option<&Value>,
    exam_docs: &BTreeMap<String, Value>,
    store: &Store,
) -> String {
    let Some(sims) = crate::views::simulation::build_simulations(exams_doc, exam_docs) else {
        return r##"<div class="empty"><div>Préparation des simulations…</div></div>"##.into();
    };
    if sims.is_empty() {
        return r##"<div class="empty"><div>Pas assez de sujets pour composer une simulation.</div></div>"##.into();
    }
    let mut cols = String::new();
    for level in 1u8..=3 {
        let mut rows = String::new();
        for sim in sims.iter().filter(|s| s.level == level) {
            let marks: Vec<Mark> = sim
                .exercises
                .iter()
                .map(|e| exam_exercise_mark(class_id, &sim.id, e.get("id").and_then(Value::as_str).unwrap_or(""), store).0)
                .collect();
            let n = marks.len();
            let done = marks.iter().filter(|m| **m == Mark::Done).count();
            let (state_cls, status) = if n > 0 && done >= n {
                (" is-done", format!(r##"<span class="sim-row__st is-done">{} Terminé</span>"##, icon("check", 12, "")))
            } else if marks.iter().any(|m| *m != Mark::Todo) {
                (" is-started", format!(r##"<span class="sim-row__st is-started">{done}/{n}</span>"##))
            } else {
                ("", String::new())
            };
            let pts = if sim.points.fract() == 0.0 {
                format!("{}", sim.points as i64)
            } else {
                format!("{:.2}", sim.points).trim_end_matches('0').to_string()
            };
            rows.push_str(&format!(
                r##"<li>
                  <a class="sim-row{state_cls}" href="#/eleve/{cid}/examen/{p}" title="Difficulté {st}/3">
                    <span class="sim-row__t">Épreuve {num}</span>
                    <span class="sim-row__m">{n} ex. · {pts} pts</span>
                    {dots}
                    {status}
                  </a>
                </li>"##,
                cid = esc_attr(class_id),
                p = esc_attr(&crate::views::simulation::simulation_path(class_id, &sim.id)),
                st = sim.stars,
                num = sim.number,
                dots = progress_dots(&marks),
            ));
        }
        if rows.is_empty() {
            continue;
        }
        let (hd, desc) = match level {
            1 => ("Abordable", "Pour s’échauffer et prendre ses repères."),
            2 => ("Standard", "Le niveau d’un sujet de bac ordinaire."),
            _ => ("Exigeant", "Pour viser la mention et les grandes écoles."),
        };
        let stars: String = (1..=3u8).map(|i| if i <= level { '★' } else { '☆' }).collect();
        cols.push_str(&format!(
            r##"<section class="sim-col" data-lv="{level}">
              <header class="sim-col__hd">
                <span class="sim-col__stars" aria-label="Niveau {level} sur 3">{stars}</span>
                <h3 class="sim-col__t">{hd}</h3>
                <p class="sim-col__d">{desc}</p>
              </header>
              <ul class="sim-col__lst">{rows}</ul>
            </section>"##
        ));
    }
    format!(
        r##"<p class="flt-note">Épreuves complètes composées d’exercices de bac — un par thème principal — et chronométrées comme le jour J.</p>
        <div class="sim-cols">{cols}</div>"##
    )
}

/// Annales regroupées par année : une ligne par année, une case par session, avec la
/// progression de l'élève (exercices validés) quand le sujet est chargé.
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
    let mut cards = String::new();
    for (y, mut exams) in years {
        // Ordre de l'année scolaire : normale avant rattrapage.
        exams.reverse();
        let mut cells = String::new();
        let mut year_done = true;
        for ex in exams {
            let path = ex.get("path").and_then(Value::as_str).unwrap_or("");
            let prog = exam_progress(class_id, ex, exam_docs, store);
            let (total, done) = (prog.total(), prog.done());
            let (meta, state_cls) = if total > 0 && done >= total {
                ("Terminé".to_string(), " is-done")
            } else if prog.touched() {
                (format!("{done}/{total}"), " is-started")
            } else if total > 0 {
                (format!("{total} ex."), "")
            } else {
                (String::new(), "")
            };
            if state_cls != " is-done" {
                year_done = false;
            }
            cells.push_str(&format!(
                r##"<a class="ann-cell{state_cls}" href="#/eleve/{cid}/examen/{p}">
                  <span class="ann-cell__t">{t}</span>
                  <span class="ann-cell__m">{m}</span>
                  {dots}
                </a>"##,
                cid = esc_attr(class_id),
                p = esc_attr(path),
                t = esc(&short_session(&exam_session_label(ex))),
                m = esc(&meta),
                dots = progress_dots(&prog.marks),
            ));
        }
        let yr = if y > 0 { y.to_string() } else { String::new() };
        let done_badge = if year_done { icon("circle-check", 14, "ann-card__ok") } else { String::new() };
        cards.push_str(&format!(
            r##"<li class="ann-card{dcls}"><span class="ann-card__hd"><span class="idx-yr">{yr}</span>{done_badge}</span><div class="ann-cells">{cells}</div></li>"##,
            dcls = if year_done { " is-done" } else { "" },
        ));
    }
    format!(r##"<ul class="ann-grid">{cards}</ul>"##)
}

pub fn render_exams_pulse(
    class_id: &str,
    exams_doc: Option<&Value>,
    exam_docs: &BTreeMap<String, Value>,
    store: &Store,
) -> String {
    exams_pulse(class_id, &sorted_exams_list(exams_doc), exam_docs, store)
}

/// Synthèse des examens : sujets entamés, exercices validés et sujet à ouvrir maintenant
/// (le dernier sujet travaillé s'il n'est pas fini, sinon le plus récent jamais ouvert).
fn exams_pulse(class_id: &str, list: &[Value], exam_docs: &BTreeMap<String, Value>, store: &Store) -> String {
    if list.is_empty() {
        return String::new();
    }
    let mut ex_total = 0usize;
    let mut ex_done = 0usize;
    let mut started = 0usize;
    let mut finished = 0usize;
    let mut resume: Option<(&Value, u64, usize, usize)> = None;
    let mut fresh: Option<&Value> = None;
    for ex in list {
        let prog = exam_progress(class_id, ex, exam_docs, store);
        let (total, done) = (prog.total(), prog.done());
        ex_total += total;
        ex_done += done;
        if prog.touched() {
            started += 1;
        }
        let complete = total > 0 && done >= total;
        if complete {
            finished += 1;
        } else if prog.touched() {
            if resume.map(|(_, l, _, _)| prog.last > l).unwrap_or(true) {
                resume = Some((ex, prog.last, done, total));
            }
        } else {
            // Sujet jamais ouvert : le plus récent, session normale d'abord (ordre du calendrier).
            let year = |e: &Value| e.get("year").and_then(Value::as_u64).unwrap_or(0);
            let normale = |e: &Value| e.get("session").and_then(Value::as_str).unwrap_or("").to_lowercase().contains("normale");
            let better = match fresh {
                None => true,
                Some(f) => year(ex) > year(f) || (year(ex) == year(f) && normale(ex) && !normale(f)),
            };
            if better {
                fresh = Some(ex);
            }
        }
    }
    let label_of = |ex: &Value| {
        let y = ex.get("year").and_then(Value::as_u64).map(|y| y.to_string()).unwrap_or_default();
        format!("{y} · {}", esc(&short_session(&exam_session_label(ex)))).trim_start_matches(" · ").to_string()
    };
    let href_of = |ex: &Value| {
        format!("#/eleve/{}/examen/{}", esc_attr(class_id), esc_attr(ex.get("path").and_then(Value::as_str).unwrap_or("")))
    };
    let next = if let Some((ex, _, done, total)) = resume {
        Some(NextStep { kicker: "Reprendre", title: format!("{} <em>· {done}/{total}</em>", label_of(ex)), href: href_of(ex) })
    } else {
        fresh.map(|ex| NextStep {
            kicker: if started == 0 { "Commencer" } else { "Sujet suivant" },
            title: label_of(ex),
            href: href_of(ex),
        })
    };
    let pct = if ex_total > 0 { (ex_done * 100 / ex_total) as u64 } else { 0 };
    let detail = if started == 0 {
        format!("{} d’annales officielles, classées de la plus récente à la plus ancienne.", plural(list.len(), "session", "sessions"))
    } else {
        format!(
            "{} sur {ex_total} · {}",
            plural(ex_done, "exercice validé", "exercices validés"),
            plural(finished, "sujet terminé", "sujets terminés")
        )
    };
    pulse_strip(pct, &format!("{started}<small>/{}</small>", list.len()), "sujets entamés", &detail, next)
}

fn render_theme_exercise_rows(
    class_id: &str,
    exams_doc: Option<&Value>,
    exam_docs: &BTreeMap<String, Value>,
    theme_id: &str,
    store: &Store,
) -> String {
    let (items, missing) = theme_exercises(exams_doc, exam_docs, theme_id);
    if items.is_empty() {
        return if missing > 0 {
            r##"<div class="empty"><div>Chargement des exercices…</div></div>"##.into()
        } else {
            r##"<div class="empty"><div>Aucun exercice d’examen pour ce thème.</div></div>"##.into()
        };
    }
    let marks: Vec<Mark> = items
        .iter()
        .map(|it| exam_exercise_mark(class_id, &it.exam_id, &it.ex_id, store).0)
        .collect();
    let n_done = marks.iter().filter(|m| **m == Mark::Done).count();
    let n_primary = items.iter().filter(|i| i.primary).count();
    let n_partial = items.len() - n_primary;
    let pct = n_done * 100 / items.len();

    let tile = |it: &ThemeExercise, m: Mark| -> String {
        let (cls, st) = match m {
            Mark::Done => (" is-done", icon("check", 12, "ex-tile__st")),
            Mark::Started => (" is-started", r##"<span class="ex-tile__st ex-tile__dot" aria-hidden="true"></span>"##.to_string()),
            Mark::Todo => ("", String::new()),
        };
        let sess = short_session(&it.session);
        format!(
            r##"<li><a class="ex-tile{cls}" href="{href}" aria-label="{yr} {sess_a}, exercice {num}">
              <span class="ex-tile__hd"><span class="ex-tile__y">{yr}</span>{st}</span>
              <span class="ex-tile__s">{sess_e}</span>
              <span class="ex-tile__n">Exercice {num}</span>
            </a></li>"##,
            href = exam_theme_href(class_id, &it.path, theme_id, &it.ex_id),
            yr = esc(&it.year),
            sess_a = esc_attr(&sess),
            sess_e = esc(&sess),
            num = it.number,
        )
    };

    let mut out = format!(
        r##"<div class="th-sum">
          <span class="th-sum__t">{n} <small>{lbl}</small></span>
          <span class="th-sum__bar" role="img" aria-label="{pct} % validés"><i style="width:{pct}%"></i></span>
          <span class="th-sum__m">{done_lbl}</span>
        </div>"##,
        n = items.len(),
        lbl = if items.len() > 1 { "exercices de bac" } else { "exercice de bac" },
        done_lbl = if n_done > 0 { plural(n_done, "validé", "validés") } else { "Aucun validé".into() },
    );
    let mut push_group = |title: Option<String>, primary: bool| {
        let tiles: String = items
            .iter()
            .zip(&marks)
            .filter(|(it, _)| it.primary == primary)
            .map(|(it, m)| tile(it, *m))
            .collect();
        if tiles.is_empty() {
            return;
        }
        if let Some(t) = title {
            out.push_str(&t);
        }
        out.push_str(&format!(r##"<ul class="ex-grid">{tiles}</ul>"##));
    };
    // Les deux groupes ne sont titrés que lorsqu'ils coexistent.
    if n_partial > 0 && n_primary > 0 {
        push_group(Some(format!(r##"<div class="cc-sec-hd">Exercice entier <em>{n_primary}</em></div>"##)), true);
        push_group(Some(format!(r##"<div class="cc-sec-hd">Partie d’un problème <em>{n_partial}</em></div>"##)), false);
    } else {
        push_group(None, n_primary > 0);
    }
    if missing > 0 {
        out.push_str(r##"<p class="flt-note">Chargement des autres sujets…</p>"##);
    }
    out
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

pub fn render_exams_subbar(
    exams_doc: Option<&Value>,
    exam_docs: &BTreeMap<String, Value>,
    st: &DashboardState,
) -> String {
    match st.exam_filter.as_str() {
        "themes" => {
            let themes = exam_themes_list(exams_doc, exam_docs);
            if themes.is_empty() {
                return String::new();
            }
            let (total_exams, loaded_exams) = collect_loaded_exams(exams_doc, exam_docs);
            let all_loaded = total_exams > 0 && loaded_exams.len() == total_exams;
            let act_ethm = data_action(Action::ExamTheme);
            let active = if st.exam_theme.is_empty() {
                themes.first().map(|(t, _)| t.clone()).unwrap_or_default()
            } else {
                st.exam_theme.clone()
            };
            let mut chips = String::new();
            for (tid, tname) in &themes {
                // Compteur en exercices (ce que la liste affiche), une fois tous les sujets chargés.
                let cnt_html = if all_loaded {
                    let cnt = theme_exercises(exams_doc, exam_docs, tid).0.len();
                    format!(r##" <em class="flt-cnt" title="{cnt} exercice{pl}">{cnt}</em>"##, pl = if cnt > 1 { "s" } else { "" })
                } else {
                    String::new()
                };
                chips.push_str(&format!(
                    r##"<button type="button" class="flt-chip" {act_ethm} data-theme="{ta}" aria-pressed="{sel}">{te}{cnt_html}</button>"##,
                    ta = esc_attr(tid),
                    sel = active == *tid,
                    te = esc(tname),
                ));
            }
            format!(r##"<div class="flt-rail" role="group" aria-label="Thème">{chips}</div>"##)
        }
        _ => String::new(),
    }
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

    if st.exam_filter == "themes" {
        let theme = if st.exam_theme.is_empty() {
            exam_themes_list(exams_doc, exam_docs).into_iter().next().map(|(t, _)| t).unwrap_or_default()
        } else {
            st.exam_theme.clone()
        };
        return render_theme_exercise_rows(class_id, exams_doc, exam_docs, &theme, store);
    }
    if st.exam_filter == "simulations" {
        return render_simulations_list(class_id, exams_doc, exam_docs, store);
    }
    // Vue « Sujets » : les annales par année.
    render_annales_grid(class_id, &list, exam_docs, store)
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
    let list = exams_doc
        .and_then(|d| d.get("examens").or_else(|| d.get("exams")))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if list.is_empty() {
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

    let subbar_html = render_exams_subbar(exams_doc, exam_docs, st);
    let results_html = render_exams_results(class_id, exams_doc, exam_docs, st, store);
    let pulse = render_exams_pulse(class_id, exams_doc, exam_docs, store);

    format!(
        r##"<div id="exam-pulse">{pulse}</div><div class="flt-dock">
            <div class="flt-row">
              <div class="exam-filters" role="group" aria-label="Vue">
                <span class="ef-morph-pill" aria-hidden="true"></span>
                <button type="button" class="ef-btn" {act_ef} data-filter="" aria-pressed="{f_all}">Sujets</button>
                <button type="button" class="ef-btn" {act_ef} data-filter="themes" aria-pressed="{f_thm}">Thèmes</button>
                <button type="button" class="ef-btn" {act_ef} data-filter="simulations" aria-pressed="{f_sim}">Simulations</button>
              </div>
              <div class="flt-meta">{cadre_link}</div>
            </div>
            <div id="exam-subbar">{subbar_html}</div>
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
        if st.oly_scope.is_empty() || sc == st.oly_scope {
            if !yr.is_empty() {
                matching_years.insert(yr);
            }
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

pub fn render_olympiads_results(class_id: &str, oly_doc: Option<&Value>, st: &DashboardState) -> String {
    let mut list = oly_doc
        .and_then(|d| d.get("items").or_else(|| d.get("olympiads")))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if list.is_empty() {
        return format!(r##"<div class="empty">{}<div>Aucun sujet publié.</div></div>"##, icon("sparkles", 22, ""));
    }
    list.sort_by(|a, b| {
        let ya = item_year_str(a).parse::<u64>().unwrap_or(0);
        let yb = item_year_str(b).parse::<u64>().unwrap_or(0);
        if st.oly_asc { ya.cmp(&yb) } else { yb.cmp(&ya) }
    });
    render_olympiads_results_counted(class_id, &list, st).0
}

fn render_olympiads_tab(class_id: &str, oly_doc: Option<&Value>, st: &DashboardState) -> String {
    format!(r##"<div id="oly-view">{}</div>"##, render_olympiads_view(class_id, oly_doc, st))
}

/* ═══════════════════════════ CONCOURS (SLEEK DUAL-RAIL) ═══════════════════════════ */

#[derive(Clone)]
struct ConcoursSchoolMeta {
    id: String,
    tab_label: String,
    full_name: String,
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
        let full_name = manifest
            .and_then(|m| m.get("fullName").and_then(Value::as_str))
            .or_else(|| s.get("fullName").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();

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
            full_name,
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

/// Durée lisible d'une épreuve chronométrée (« 22 min 30 s », « 1 h 05 »).
fn format_duration(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    if h > 0 {
        format!("{h} h {m:02}")
    } else if s > 0 {
        format!("{m} min {s} s")
    } else {
        format!("{m} min")
    }
}

pub fn render_concours_results(data: &DashboardData, st: &DashboardState, store: &Store) -> String {
    let class_id = data.class_id;
    let schools = collect_concours_schools(data);
    let active_sid = active_concours_school_id(data, st);
    let Some(school) = schools.into_iter().find(|s| s.id == active_sid) else {
        return String::new();
    };

    let show_sim = st.conc_kind.is_empty() || st.conc_kind == "simulation";
    let show_annales = st.conc_kind.is_empty() || st.conc_kind == "annales";
    let show_themes = st.conc_kind.is_empty() || st.conc_kind == "themes";
    let chev = icon("chevron-right", 15, "");
    let mut out = String::new();

    // 1. La simulation complète, mise en avant : c'est l'épreuve du jour J.
    if show_sim {
        let sim_href = format!(
            "#/eleve/{}/concours/{}?mode=simulation",
            esc_attr(class_id),
            url_encode(&school.id),
        );
        let qpe = school.questions_per_exam;
        let dur = if school.time_per_question > 0 {
            format!(" · {}", format_duration(qpe * school.time_per_question))
        } else {
            String::new()
        };
        let (stat, stat_cls) = match store.concours_record(&school.id, "simulation") {
            Some((att, best)) => (
                format!("Meilleur score <b>{best}&nbsp;%</b> · {}", plural(att as usize, "tentative", "tentatives")),
                " has-score",
            ),
            None => ("Pas encore tentée".to_string(), ""),
        };
        let kicker = if school.full_name.is_empty() {
            esc(&school.tab_label)
        } else {
            format!("{} <span>· {}</span>", esc(&school.tab_label), esc(&school.full_name))
        };
        out.push_str(&format!(
            r##"<a class="cc-hero{stat_cls}" href="{sim_href}">
              <span class="cc-hero__k">{kicker}</span>
              <span class="cc-hero__t">Simulation complète</span>
              <span class="cc-hero__m">{qpe} q.{dur} · questions tirées de toute la banque, chronométrées comme le jour J</span>
              <span class="cc-hero__f">
                <span class="cc-hero__stat">{stat}</span>
                <span class="cc-hero__go">Lancer {chev}</span>
              </span>
            </a>"##,
        ));
    }

    // 2. L'entraînement ciblé par thème.
    if show_themes {
        let mut tiles = String::new();
        for t in &school.themes {
            if !st.conc_theme.is_empty() && t.id != st.conc_theme {
                continue;
            }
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
            let meta = if count > 0 { format!("{count} q.") } else { String::new() };
            let bank = if t.total_count > count {
                format!(r##"<span class="cc-tile__s"> · banque de {}</span>"##, t.total_count)
            } else {
                String::new()
            };
            tiles.push_str(&format!(
                r##"<li><a class="cc-tile" href="{href}">
                  <span class="cc-tile__t">{title}</span>
                  <span class="cc-tile__m">{meta}{bank}</span>
                  <span class="cc-tile__go" aria-hidden="true">{chev}</span>
                </a></li>"##,
                title = esc(&t.name),
            ));
        }
        if !tiles.is_empty() {
            let rec = store
                .concours_record(&school.id, "training")
                .map(|(_, best)| format!(r##"<em>meilleur {best}&nbsp;%</em>"##))
                .unwrap_or_default();
            out.push_str(&format!(
                r##"<div class="cc-sec-hd">Entraînement par thème {rec}</div><ul class="cc-tiles">{tiles}</ul>"##
            ));
        }
    }

    // 3. Les annales, année par année.
    if show_annales && !school.annales.is_empty() {
        let mut tiles = String::new();
        for a in &school.annales {
            let href = format!(
                "#/eleve/{}/concours/{}?mode=simulation&path={}",
                esc_attr(class_id),
                url_encode(&school.id),
                url_encode(&a.path),
            );
            let label = a.label.trim();
            let label = label
                .strip_prefix("Session ")
                .or_else(|| label.strip_prefix("session "))
                .unwrap_or(label);
            // « 2017-2018 · Oujda » : l'année en chiffres, le lieu ou l'épreuve en précision.
            let (yr, place) = match label.split_once(" · ") {
                Some((y, p)) => (y.trim(), p.trim()),
                None => (label, ""),
            };
            let place_html = if place.is_empty() {
                String::new()
            } else {
                format!(r##"<span class="cc-year__p">{}</span>"##, esc(place))
            };
            tiles.push_str(&format!(
                r##"<li><a class="cc-year" href="{href}" aria-label="Session {la}, {cnt} questions">
                  <span class="cc-year__y">{ye}</span>
                  {place_html}
                  <span class="cc-year__m">{cnt} q.</span>
                </a></li>"##,
                la = esc_attr(label),
                ye = esc(yr),
                cnt = a.count,
            ));
        }
        out.push_str(&format!(
            r##"<div class="cc-sec-hd">Annales <em>{}</em></div><ul class="cc-years">{tiles}</ul>"##,
            school.annales.len()
        ));
    }

    if out.is_empty() {
        r##"<div class="empty"><div>Aucun sujet disponible.</div></div>"##.into()
    } else {
        out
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

    // Les sections (simulation · thèmes · annales) sont toutes visibles d'un coup d'œil :
    // un seul choix reste à faire, celui de l'école.
    format!(
        r##"<div class="flt-dock cc-dock">
            <div class="flt-row">
              <div class="cc-school-tabs" id="cc-school-tabs" role="tablist" aria-label="École">
                <span class="cc-school-pill" aria-hidden="true"></span>
                {school_btns}
              </div>
            </div>
          </div>
          <div id="conc-body" class="cc-body" data-school="{active_sid}">{body_html}</div>"##,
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

#[cfg(test)]
mod tests {
    use super::*;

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
            exam_theme: "suites-numeriques".into(),
            ..DashboardState::default()
        };
        let sub = render_exams_subbar(Some(&index), &docs, &st);
        assert!(sub.contains(r#"data-theme="suites-numeriques""#));
        assert!(sub.contains(r#"<em class="flt-cnt" title="1 exercice">1</em>"#));
        let res = render_exams_results("2eme-bac-sc-ex", Some(&index), &docs, &st, &Store::new());
        assert!(res.contains("Exercice 4"));
        assert!(!res.contains("11 pts") && !res.contains("Fonction et suite"), "no title nor barème in the list: {res}");
        assert!(res.contains("?theme=suites-numeriques&ex=ex4"));
    }

    #[test]
    fn exams_pulse_resumes_last_worked_unfinished_exam() {
        let index = json!({
            "examens": [
                { "id": "a", "year": 2025, "session": "normale", "exerciseCount": 2, "path": "data/c/examen/a.json" },
                { "id": "b", "year": 2024, "session": "normale", "exerciseCount": 2, "path": "data/c/examen/b.json" }
            ]
        });
        let mut docs = BTreeMap::new();
        docs.insert("data/c/examen/a.json".into(), json!({ "id": "a", "exercises": [{ "id": "e1" }, { "id": "e2" }] }));
        docs.insert("data/c/examen/b.json".into(), json!({ "id": "b", "exercises": [{ "id": "e1" }, { "id": "e2" }] }));
        let mut store = Store::new();
        let mut done = serde_json::Map::new();
        done.insert("evaluated".into(), json!("easy"));
        let _ = store.set_exercise("c", "exam-b", "e1", done, 10);

        let st = DashboardState::default();
        let html = render_exams_tab("c", Some(&index), &docs, false, None, &st, &store);
        assert!(html.contains("Reprendre"), "{html}");
        assert!(html.contains("2024 · Normale <em>· 1/2</em>"));
        assert!(html.contains("1 exercice validé sur 4"));
        assert!(html.contains(r#"<i class="on"></i><i></i>"#), "one dot per exercise");
        let sim = render_exams_results("c", Some(&index), &docs, &DashboardState { exam_filter: "simulations".into(), ..st }, &store);
        assert!(!sim.is_empty());
    }
}
