//! Class picker view (#/eleve) with concise editorial copy and smart Lycée / Collège switcher.

use serde_json::Value;
use crate::html::{brand_art_badge, brand_wordmark_html, esc, esc_attr, icon, lang_toggle_button, theme_toggle_button};
use crate::store::Store;

pub fn render_role_results(classes: &[Value], filter: &str, store: &Store) -> String {
    let is_ar = store.is_ar();
    let cur_class = store.class_id().unwrap_or("");
    let filtered: Vec<&Value> = classes
        .iter()
        .filter(|c| {
            let id = c.get("id").and_then(Value::as_str).unwrap_or("");
            match filter {
                "lycee" => !id.contains("college"),
                "college" => id.contains("college"),
                _ => true,
            }
        })
        .collect();

    if filtered.is_empty() {
        let empty_lbl = if is_ar { "لم يتم العثور على أي مستوى." } else { "Aucune classe trouvée." };
        return format!(
            r##"<div class="empty">{}<div class="ar-auto">{empty_lbl}</div></div>"##,
            icon("graduation", 22, "")
        );
    }

    let items: String = filtered
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let id = c.get("id").and_then(Value::as_str).unwrap_or("");
            let title = c.get("title").and_then(Value::as_str).unwrap_or(id);
            let sub = c.get("subtitle").and_then(Value::as_str).unwrap_or("");
            let level = if id.contains("college") {
                if is_ar { "الإعدادي" } else { "Collège" }
            } else if is_ar {
                "الثانوي التأهيلي"
            } else {
                "Lycée"
            };
            let is_cur = id == cur_class;
            let meta_lbl = if is_cur {
                if is_ar { "الحالي".to_string() } else { "Actuelle".to_string() }
            } else {
                format!("{:02} · {level}", i + 1)
            };
            let sub_txt = if !sub.is_empty() {
                sub.to_string()
            } else if id == "2eme-bac-sc-math" || id == "2eme-bac-sc-ex" {
                if is_ar { "دروس · امتحانات · مسائل · مباريات".into() } else { "Cours · Examens · Problèmes · Concours".into() }
            } else if id == "1ere-bac-sc-math" || id == "tronc-commun-sc" {
                if is_ar { "دروس · مسائل · أولمبياد".into() } else { "Cours · Problèmes · Olympiades".into() }
            } else if is_ar {
                "دروس · اختبارات · تمارين".into()
            } else {
                "Cours · Quiz · Exercices".into()
            };
            format!(
                r##"<li>
                  <a class="it{cur_cls}" href="#/eleve/{id_attr}" data-action="pick-class" data-class="{id_attr}">
                    <div>
                      <span class="rt2">{title_esc}</span>
                      <span class="sub2">{sub_esc}</span>
                    </div>
                    <span class="mt">{meta_esc}</span>
                    {chev}
                  </a>
                </li>"##,
                cur_cls = if is_cur { " is-cur" } else { "" },
                id_attr = esc_attr(id),
                title_esc = esc(title),
                sub_esc = esc(&sub_txt),
                meta_esc = esc(&meta_lbl),
                chev = icon("chevron-down", 15, "chev"),
            )
        })
        .collect();

    format!(r##"<ul class="lst" aria-label="Liste des classes">{items}</ul>"##)
}

const GOOGLE_G_SVG: &str = r##"<svg class="google-g-ico" width="15" height="15" viewBox="0 0 24 24" aria-hidden="true"><path fill="#4285F4" d="M23.49 12.27c0-.79-.07-1.54-.19-2.27H12v4.51h6.47c-.29 1.48-1.14 2.73-2.4 3.58v3h3.86c2.26-2.09 3.56-5.17 3.56-8.82z"/><path fill="#34A853" d="M12 24c3.24 0 5.95-1.08 7.93-2.91l-3.86-3c-1.08.72-2.45 1.16-4.07 1.16-3.13 0-5.78-2.11-6.73-4.96H1.29v3.09C3.26 21.3 7.31 24 12 24z"/><path fill="#FBBC05" d="M5.27 14.29c-.25-.72-.38-1.49-.38-2.29s.14-1.57.38-2.29V6.62H1.29C.47 8.24 0 10.06 0 12s.47 3.76 1.29 5.38l3.98-3.09z"/><path fill="#EA4335" d="M12 4.75c1.77 0 3.35.61 4.6 1.8l3.42-3.42C17.95 1.19 15.24 0 12 0 7.31 0 3.26 2.7 1.29 6.62l3.98 3.09c.95-2.85 3.6-4.96 6.73-4.96z"/></svg>"##;

fn render_role_google_auth(store: &Store) -> String {
    if let Some(u) = store.active_user() {
        let fn_s = u.get("firstName").and_then(Value::as_str).unwrap_or("").trim();
        let dn = u.get("displayName").and_then(Value::as_str).unwrap_or("").trim();
        let email = u.get("email").and_then(Value::as_str).unwrap_or("").trim();
        let phone = u.get("phone").and_then(Value::as_str).unwrap_or("").trim();
        let provider = u.get("provider").and_then(Value::as_str).unwrap_or("");
        let is_phone = provider == "phone" || (!phone.is_empty() && email.is_empty());
        let short = if !fn_s.is_empty() {
            fn_s
        } else if !dn.is_empty() {
            dn.split_whitespace().next().unwrap_or(dn)
        } else if !phone.is_empty() {
            phone
        } else if !email.is_empty() {
            email.split('@').next().unwrap_or(email)
        } else {
            "Connecté"
        };
        let tip = if is_phone {
            format!("Compte Téléphone ({phone}) · Paramètres")
        } else if !email.is_empty() {
            format!("Synchronisé ({email}) · Paramètres")
        } else {
            "Synchronisé sur Cloud Firestore · Paramètres".to_string()
        };
        let logout_lbl = if store.is_ar() { "خروج" } else { "Déconnexion" };
        format!(
            r##"<div class="google-user-pill">
              <button type="button" class="google-user-chip" data-action="open-settings" title="{tip_a}">
                <span class="google-user-dot" aria-hidden="true"></span>
                <span class="google-user-name">{short_e}</span>
              </button>
              <button type="button" class="google-logout-btn ar-auto" data-action="student-logout" title="{logout_lbl}">{logout_lbl}</button>
            </div>"##,
            tip_a = esc_attr(&tip),
            short_e = esc(short),
        )
    } else {
        let login_lbl = if store.is_ar() { "تسجيل الدخول" } else { "Se connecter" };
        format!(r##"<a class="google-auth-btn ar-auto" href="#/connexion" data-action="go-login" title="{login_lbl}"><span>{login_lbl}</span></a>"##)
    }
}

/// Vrai si l'élève doit être redirigé vers la route de connexion (ni compte connecté, ni mode invité).
pub fn needs_login_screen(store: &Store) -> bool {
    store.google_user.is_none()
        && store.student_user.is_none()
        && !store.profile.get("loginSkipped").and_then(Value::as_bool).unwrap_or(false)
}

/// Écran de connexion élève séparé (#/connexion) — Téléphone + Nom/Prénom + Mot de passe, Google ou Invité.
pub fn render_login_screen(
    mode: &str,
    error_msg: Option<&str>,
    loading: bool,
    is_dark: bool,
    is_ar: bool,
) -> String {
    let is_register = mode == "register";
    let theme_lbl = if is_dark {
        if is_ar { "الوضع الفاتح" } else { "Mode clair" }
    } else if is_ar {
        "الوضع الداكن"
    } else {
        "Mode sombre"
    };
    let theme_btn = theme_toggle_button(is_dark, theme_lbl, "");
    let lang_btn = lang_toggle_button(is_ar, "");
    let ico_eye = icon("eye", 17, "");
    let ico_eye_off = icon("eye-off", 17, "");
    let big_g = GOOGLE_G_SVG.replace(r#"width="15" height="15""#, r#"width="18" height="18""#);

    let err_html = match error_msg.filter(|s| !s.trim().is_empty()) {
        Some(msg) => format!(r##"<div class="login-err" role="alert">{}</div>"##, esc(msg)),
        None => String::new(),
    };

    let (fn_lbl, ln_lbl, phone_lbl, pass_lbl) = if is_ar {
        ("الاسم الشخصي", "الاسم العائلي", "رقم الهاتف", "كلمة المرور")
    } else {
        ("Prénom", "Nom", "Numéro de téléphone", "Mot de passe")
    };
    let name_fields = if is_register {
        format!(
            r##"<div class="login-name-row">
              <label class="login-fld">
                <span class="ar-auto">{fn_lbl}</span>
                <input type="text" name="firstName" required minlength="2" maxlength="60" autocomplete="given-name" placeholder="{fn_lbl}" />
              </label>
              <label class="login-fld">
                <span class="ar-auto">{ln_lbl}</span>
                <input type="text" name="lastName" required minlength="2" maxlength="60" autocomplete="family-name" placeholder="{ln_lbl}" />
              </label>
            </div>"##
        )
    } else {
        String::new()
    };

    let pw_ac = if is_register { "new-password" } else { "current-password" };
    let pw_hint = if is_register {
        let hint_txt = if is_ar {
            "6 أحرف على الأقل (3 أحرف مختلفة على الأقل)"
        } else {
            "6 caractères min. (au moins 3 caractères différents)"
        };
        format!(r##"<span class="login-hint ar-auto">{hint_txt}</span>"##)
    } else {
        String::new()
    };
    let dis_attr = if loading { " disabled" } else { "" };
    let submit_lbl = if loading {
        if is_register {
            if is_ar { "جارٍ إنشاء الحساب…" } else { "Création en cours…" }
        } else if is_ar {
            "جارٍ تسجيل الدخول…"
        } else {
            "Connexion en cours…"
        }
    } else if is_register {
        if is_ar { "إنشاء حسابي" } else { "Créer mon compte" }
    } else if is_ar {
        "تسجيل الدخول"
    } else {
        "Se connecter"
    };
    let eyebrow = if is_ar {
        "الرياضيات · الثانوي التأهيلي والإعدادي"
    } else {
        "Mathématiques · Lycée &amp; Collège"
    };
    let lead = if is_register {
        if is_ar {
            "أنشئ حسابك على Mathix لفتح جميع الدروس والاختبارات والتمارين والامتحانات."
        } else {
            "Créez votre compte Mathix pour débloquer tous les chapitres, quiz, exercices et examens."
        }
    } else if is_ar {
        "سجّل دخولك إلى Mathix للوصول إلى جميع الدروس والاختبارات والتمارين والنتائج."
    } else {
        "Connectez-vous à Mathix pour retrouver tous vos cours, quiz, exercices et scores."
    };
    let (tab_login_lbl, tab_reg_lbl) = if is_ar {
        ("تسجيل الدخول", "إنشاء حساب")
    } else {
        ("Connexion", "Créer un compte")
    };
    let sep_lbl = if is_ar { "أو" } else { "أو" };
    let sep_lbl = if is_ar { sep_lbl } else { "ou" };
    let google_lbl = if is_ar { "المتابعة عبر Google" } else { "Continuer avec Google" };
    let guest_lbl = if is_ar { "الدخول بدون حساب" } else { "Accéder sans compte" };
    let dir_attr = if is_ar { r#" dir="rtl""# } else { "" };
    let wordmark = brand_wordmark_html("");
    let brand_badge = brand_art_badge(
        &format!(r##"<h1 class="login-wordmark" id="login-title" tabindex="-1">{wordmark}</h1>"##),
        "mx-art-badge--hero",
    );

    format!(
        r##"<main class="login-screen" id="login-page" aria-labelledby="login-title">
          <div class="login-top-tools">
            {lang_btn}
            {theme_btn}
          </div>
          <section class="login-card" data-mode="{mode_attr}">
            <div class="login-brand">
              {brand_badge}
            </div>
            <span class="login-eyebrow ar-auto"{dir_attr}>{eyebrow}</span>
            <p class="login-lead ar-auto"{dir_attr}>{lead}</p>
            <div class="login-tabs" role="tablist" aria-label="Mode d’accès">
              <button type="button" class="login-tab ar-auto" role="tab" data-action="login-mode" data-mode="login" aria-selected="{is_login}">{tab_login_lbl}</button>
              <button type="button" class="login-tab ar-auto" role="tab" data-action="login-mode" data-mode="register" aria-selected="{is_register}">{tab_reg_lbl}</button>
            </div>
            {err_html}
            <form class="login-form" data-action="student-phone-submit" data-mode="{mode_attr}"{dir_attr}>
              {name_fields}
              <label class="login-fld">
                <span class="ar-auto">{phone_lbl}</span>
                <input type="tel" name="phone" inputmode="tel" autocomplete="tel" placeholder="06 12 34 56 78" dir="ltr" required />
              </label>
              <label class="login-fld">
                <span class="ar-auto">{pass_lbl}</span>
                <div class="adm-pass-wrap">
                  <input id="stu-pass" class="adm-pass-inp" type="password" name="password" required minlength="6" maxlength="128" autocomplete="{pw_ac}" placeholder="{pass_lbl}" />
                  <button type="button" class="adm-pass-eye" data-toggle-pass="stu-pass" aria-label="Afficher le mot de passe" aria-pressed="false" title="Afficher / Masquer">
                    <span class="adm-eye-show">{ico_eye}</span>
                    <span class="adm-eye-hide" hidden>{ico_eye_off}</span>
                  </button>
                </div>
                {pw_hint}
              </label>
              <button type="submit" class="login-submit ar-auto"{dis_attr}>{submit_lbl}</button>
            </form>
            <div class="login-sep ar-auto" role="separator"><span>{sep_lbl}</span></div>
            <button type="button" class="login-google ar-auto" data-action="student-google-login">{big_g}<span>{google_lbl}</span></button>
            <button type="button" class="login-guest ar-auto" data-action="student-continue-guest">{guest_lbl}</button>
          </section>
        </main>"##,
        is_login = !is_register,
        mode_attr = if is_register { "register" } else { "login" },
    )
}

pub fn render_role_picker(classes: &[Value], filter: &str, store: &Store, is_dark: bool) -> String {
    let is_ar = store.is_ar();
    let total = classes.len();
    let lycee_n = classes
        .iter()
        .filter(|c| !c.get("id").and_then(Value::as_str).unwrap_or("").contains("college"))
        .count();
    let college_n = total.saturating_sub(lycee_n);
    let results_html = render_role_results(classes, filter, store);
    let theme_lbl = if is_dark {
        if is_ar { "الوضع الفاتح" } else { "Mode clair" }
    } else if is_ar {
        "الوضع الداكن"
    } else {
        "Mode sombre"
    };
    let theme_btn = theme_toggle_button(is_dark, theme_lbl, "hero-theme-btn");
    let lang_btn = lang_toggle_button(is_ar, "");
    let google_html = render_role_google_auth(store);
    let (kicker_lbl, h1_lbl, all_lbl, lyc_lbl, col_lbl) = if is_ar {
        ("المستويات", "مستواك الدراسي", "الكل", "الثانوي التأهيلي", "الإعدادي")
    } else {
        ("Classes", "Votre classe", "Tous", "Lycée", "Collège")
    };

    format!(
        r##"<main class="page-main" id="classes-page">
          <header class="hero-header hero-header--compact">
            <div class="hero-top">
              <span class="hero-kicker ar-auto">{kicker_lbl}</span>
              <div class="hero-actions">
                {google_html}
                {lang_btn}
                {theme_btn}
              </div>
            </div>
            <h1 class="ar-auto" tabindex="-1">{h1_lbl}</h1>
          </header>
          <div class="flt-dock">
            <div class="flt-row">
              <div class="exam-filters" role="group" aria-label="Cycle">
                <span class="ef-morph-pill" aria-hidden="true"></span>
                <button type="button" class="ef-btn ar-auto" data-action="role-filter" data-filter="all" aria-pressed="{p_all}">{all_lbl} <em class="flt-cnt">{total}</em></button>
                <button type="button" class="ef-btn ar-auto" data-action="role-filter" data-filter="lycee" aria-pressed="{p_lyc}">{lyc_lbl} <em class="flt-cnt">{lycee_n}</em></button>
                <button type="button" class="ef-btn ar-auto" data-action="role-filter" data-filter="college" aria-pressed="{p_col}">{col_lbl} <em class="flt-cnt">{college_n}</em></button>
              </div>
            </div>
          </div>
          <div id="role-results">{results_html}</div>
        </main>"##,
        p_all = filter == "all",
        p_lyc = filter == "lycee",
        p_col = filter == "college",
    )
}
