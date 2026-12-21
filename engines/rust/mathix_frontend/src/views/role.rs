//! Class picker view (#/eleve) & login screen (#/connexion) built with typed
//! domain models and auto-escaping `maud::html!` templates.

use maud::{html, PreEscaped};
use serde_json::Value;

use crate::actions::Action;
use crate::html::{icon, lang_selector_capsule, theme_toggle_button, BRAND_GLYPH};
use crate::models::ClassEntry;
use crate::store::Store;
use super::dashboard::{class_crumb_parts, ordinal_html};

fn parse_classes(classes: &[Value]) -> Vec<ClassEntry> {
    classes
        .iter()
        .filter_map(|v| serde_json::from_value::<ClassEntry>(v.clone()).ok())
        .filter(|c| !c.id.is_empty())
        .collect()
}

pub fn render_role_results(classes: &[Value], filter: &str, store: &Store) -> String {
    let is_ar = store.is_ar();
    let cur_class = store.class_id().unwrap_or("");
    let entries = parse_classes(classes);
    let filtered: Vec<&ClassEntry> = entries
        .iter()
        .filter(|c| match filter {
            "lycee" => !c.is_college(),
            "college" => c.is_college(),
            _ => true,
        })
        .collect();

    if filtered.is_empty() {
        let empty_lbl = if is_ar {
            "لم يتم العثور على أي مستوى."
        } else {
            "Aucune classe trouvée."
        };
        return html! {
            div class="empty" {
                (PreEscaped(icon("graduation", 22, "")))
                div class="ar-auto" { (empty_lbl) }
            }
        }
        .into_string();
    }

    let chev = icon("chevron-right", 14, "chev");
    html! {
        ul class="lst" aria-label="Liste des classes" {
            @for cls in &filtered {
                @let title = if cls.title.is_empty() { cls.id.as_str() } else { cls.title.as_str() };
                @let is_cur = cls.id == cur_class;
                @let (niv, fil) = class_crumb_parts(&cls.id, title, is_ar);
                @let href = format!("#/eleve/{}", cls.id);
                li {
                    a
                        aria-current=[is_cur.then_some("true")]
                        class=(if is_cur { "it is-cur" } else { "it" })
                        href=(href)
                        data-action=(Action::PickClass)
                        data-class=(cls.id)
                    {
                        span class="rt2 ar-auto" {
                            span class="cls-niv" { (PreEscaped(ordinal_html(&niv))) }
                            @if !fil.is_empty() {
                                " "
                                span class="cls-fil" { (PreEscaped(ordinal_html(&fil))) }
                            }
                        }
                        (PreEscaped(&chev))
                    }
                }
            }
        }
    }
    .into_string()
}

const GOOGLE_G_SVG: &str = r##"<svg class="google-g-ico" width="15" height="15" viewBox="0 0 24 24" aria-hidden="true"><path fill="#4285F4" d="M23.49 12.27c0-.79-.07-1.54-.19-2.27H12v4.51h6.47c-.29 1.48-1.14 2.73-2.4 3.58v3h3.86c2.26-2.09 3.56-5.17 3.56-8.82z"/><path fill="#34A853" d="M12 24c3.24 0 5.95-1.08 7.93-2.91l-3.86-3c-1.08.72-2.45 1.16-4.07 1.16-3.13 0-5.78-2.11-6.73-4.96H1.29v3.09C3.26 21.3 7.31 24 12 24z"/><path fill="#FBBC05" d="M5.27 14.29c-.25-.72-.38-1.49-.38-2.29s.14-1.57.38-2.29V6.62H1.29C.47 8.24 0 10.06 0 12s.47 3.76 1.29 5.38l3.98-3.09z"/><path fill="#EA4335" d="M12 4.75c1.77 0 3.35.61 4.6 1.8l3.42-3.42C17.95 1.19 15.24 0 12 0 7.31 0 3.26 2.7 1.29 6.62l3.98 3.09c.95-2.85 3.6-4.96 6.73-4.96z"/></svg>"##;

fn render_role_google_auth(store: &Store) -> maud::Markup {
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
        html! {
            div class="google-user-pill" {
                button
                    type="button"
                    class="google-user-chip"
                    data-action=(Action::OpenSettings)
                    title=(tip)
                {
                    span class="google-user-dot" aria-hidden="true" {}
                    span class="google-user-name" { (short) }
                }
                button
                    type="button"
                    class="google-logout-btn ar-auto"
                    data-action=(Action::StudentLogout)
                    title=(logout_lbl)
                {
                    (logout_lbl)
                }
            }
        }
    } else {
        let login_lbl = if store.is_ar() {
            "تسجيل الدخول"
        } else {
            "Se connecter"
        };
        html! {
            a
                class="google-auth-btn ar-auto"
                href="#/connexion"
                data-action=(Action::GoLogin)
                title=(login_lbl)
            {
                span { (login_lbl) }
            }
        }
    }
}

/// Vrai si l'élève doit être redirigé vers la route de connexion (ni compte connecté, ni mode invité).
pub fn needs_login_screen(store: &Store) -> bool {
    store.google_user.is_none()
        && store.student_user.is_none()
        && !store
            .profile
            .get("loginSkipped")
            .and_then(Value::as_bool)
            .unwrap_or(false)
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
    let mode_attr = if is_register { "register" } else { "login" };
    let theme_lbl = if is_dark {
        if is_ar { "الوضع الفاتح" } else { "Mode clair" }
    } else if is_ar {
        "الوضع الداكن"
    } else {
        "Mode sombre"
    };
    let theme_btn = theme_toggle_button(is_dark, theme_lbl, "");
    let lang_btn = lang_selector_capsule(is_ar);
    let ico_eye = icon("eye", 17, "");
    let ico_eye_off = icon("eye-off", 17, "");
    let big_g = GOOGLE_G_SVG.replace(r#"width="15" height="15""#, r#"width="18" height="18""#);

    let err_clean = error_msg.filter(|s| !s.trim().is_empty());

    let (fn_lbl, ln_lbl, phone_lbl, pass_lbl) = if is_ar {
        ("الاسم الشخصي", "الاسم العائلي", "رقم الهاتف", "كلمة المرور")
    } else {
        ("Prénom", "Nom", "Numéro de téléphone", "Mot de passe")
    };
    let pw_ac = if is_register {
        "new-password"
    } else {
        "current-password"
    };
    let pw_hint = if is_register {
        Some(if is_ar {
            "6 أحرف على الأقل (3 أحرف مختلفة على الأقل)"
        } else {
            "6 caractères min. (au moins 3 caractères différents)"
        })
    } else {
        None
    };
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
        "Mathématiques · Lycée & Collège"
    };
    let lead = if is_register {
        if is_ar {
            "افتح جميع الفصول واحفظ نتائجك أينما كنت."
        } else {
            "Débloquez tous les chapitres et sauvegardez vos scores, où que vous soyez."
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
    let sep_lbl = if is_ar { "أو" } else { "ou" };
    let google_lbl = if is_ar {
        "المتابعة عبر Google"
    } else {
        "Continuer avec Google"
    };
    let guest_lbl = if is_ar {
        "الدخول بدون حساب"
    } else {
        "Accéder sans compte"
    };
    let guest_tip = if is_ar {
        "وصول لجميع المستويات · فصل واحد كامل من اختيارك لكل مستوى (الملخص، الاختبار والتمارين)"
    } else {
        "Accès à toutes les classes · 1 chapitre complet au choix par classe (cours, quiz et exercices)"
    };
    let dir_opt = if is_ar { Some("rtl") } else { None };
    let title = match (is_ar, is_register) {
        (true, true) => "أنشئ حسابك",
        (true, false) => "مرحبًا بعودتك",
        (false, true) => "Créez votre compte",
        (false, false) => "Bon retour",
    };
    let tabs_aria = if is_ar { "طريقة الدخول" } else { "Mode d’accès" };
    let (fn_ph, ln_ph) = if is_ar { ("اسمك الشخصي", "اسمك العائلي") } else { ("Votre prénom", "Votre nom") };
    let (eye_show, eye_hide) = if is_ar {
        ("إظهار كلمة المرور", "إخفاء كلمة المرور")
    } else {
        ("Afficher le mot de passe", "Masquer le mot de passe")
    };

    html! {
        main class="login-screen" id="login-page" data-mode=(mode_attr) aria-labelledby="login-title" {
            div class="login-top-tools" {
                (PreEscaped(&lang_btn))
                (PreEscaped(&theme_btn))
            }
            // Scène de marque : le logo gravé sur des lignes de crête (connexion) ou une
            // rosace de cercles (inscription), animées par l'hôte sur deux canevas.
            aside class="login-hero" id="login-stage" {
                canvas class="mx-cv mx-cv--ridges" aria-hidden="true" {}
                canvas class="mx-cv mx-cv--rings" aria-hidden="true" {}
                div class="mx-veil" aria-hidden="true" {}
                header class="login-brand" {
                    h1 class="login-wordmark" id="login-title" tabindex="-1" {
                        (PreEscaped(BRAND_GLYPH))
                    }
                    p class={ "login-eyebrow" @if is_ar { " ar-auto" } } dir=[dir_opt] { (eyebrow) }
                }
            }
            section class="login-panel" {
                div class="login-card" data-mode=(mode_attr) {
                    h2 class="login-title ar-auto" dir=[dir_opt] { (title) }
                    p class="login-lead ar-auto" dir=[dir_opt] { (lead) }
                    div class="login-tabs" role="tablist" aria-label=(tabs_aria) {
                        span class="login-pill" aria-hidden="true" {}
                        button
                            type="button"
                            class="login-tab ar-auto"
                            role="tab"
                            data-action=(Action::LoginMode)
                            data-mode="login"
                            aria-selected=(!is_register)
                        {
                            (tab_login_lbl)
                        }
                        button
                            type="button"
                            class="login-tab ar-auto"
                            role="tab"
                            data-action=(Action::LoginMode)
                            data-mode="register"
                            aria-selected=(is_register)
                        {
                            (tab_reg_lbl)
                        }
                    }
                    @if let Some(msg) = err_clean {
                        div class="login-err ar-auto" role="alert" { (msg) }
                    }
                    form
                        class="login-form"
                        data-action=(Action::StudentPhoneSubmit)
                        data-mode=(mode_attr)
                        dir=[dir_opt]
                    {
                        @if is_register {
                            div class="login-name-row" {
                                label class="login-fld" {
                                    span class="ar-auto" { (fn_lbl) }
                                    input
                                        type="text"
                                        name="firstName"
                                        required
                                        minlength="2"
                                        maxlength="60"
                                        autocomplete="given-name"
                                        autocapitalize="words"
                                        enterkeyhint="next"
                                        placeholder=(fn_ph);
                                }
                                label class="login-fld" {
                                    span class="ar-auto" { (ln_lbl) }
                                    input
                                        type="text"
                                        name="lastName"
                                        required
                                        minlength="2"
                                        maxlength="60"
                                        autocomplete="family-name"
                                        autocapitalize="words"
                                        enterkeyhint="next"
                                        placeholder=(ln_ph);
                                }
                            }
                        }
                        label class="login-fld" {
                            span class="ar-auto" { (phone_lbl) }
                            input
                                type="tel"
                                name="phone"
                                inputmode="tel"
                                autocomplete="tel"
                                enterkeyhint="next"
                                placeholder="06 12 34 56 78"
                                dir="ltr"
                                required;
                        }
                        label class="login-fld" {
                            span class="ar-auto" { (pass_lbl) }
                            span class="login-pass" {
                                input
                                    id="stu-pass"
                                    type="password"
                                    name="password"
                                    required
                                    minlength="6"
                                    maxlength="128"
                                    autocomplete=(pw_ac)
                                    autocapitalize="off"
                                    spellcheck="false"
                                    enterkeyhint="go"
                                    placeholder="••••••••";
                                button
                                    type="button"
                                    class="login-eye"
                                    data-toggle-pass="stu-pass"
                                    data-label-show=(eye_show)
                                    data-label-hide=(eye_hide)
                                    aria-label=(eye_show)
                                    aria-pressed="false"
                                {
                                    span class="adm-eye-show" { (PreEscaped(&ico_eye)) }
                                    span class="adm-eye-hide" hidden { (PreEscaped(&ico_eye_off)) }
                                }
                            }
                            @if let Some(hint_txt) = pw_hint {
                                span class="login-hint ar-auto" { (hint_txt) }
                            }
                        }
                        button type="submit" class="login-submit ar-auto" disabled[loading] aria-busy=[loading.then_some("true")] {
                            span { (submit_lbl) }
                        }
                    }
                    div class="login-sep ar-auto" role="separator" {
                        span { (sep_lbl) }
                    }
                    button type="button" class="login-google ar-auto" data-action=(Action::StudentGoogleLogin) {
                        (PreEscaped(&big_g))
                        span { (google_lbl) }
                    }
                    button
                        type="button"
                        class="login-guest ar-auto"
                        data-action=(Action::StudentContinueGuest)
                        title=(guest_tip)
                    {
                        (guest_lbl)
                    }
                }
            }
        }
    }
    .into_string()
}

pub fn render_role_picker(classes: &[Value], filter: &str, store: &Store, is_dark: bool) -> String {
    let is_ar = store.is_ar();
    let entries = parse_classes(classes);
    let total = entries.len();
    let lycee_n = entries.iter().filter(|c| !c.is_college()).count();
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
    let google_markup = render_role_google_auth(store);
    let (kicker_lbl, h1_lbl, all_lbl, lyc_lbl, col_lbl) = if is_ar {
        ("مرحبًا بك في Mathix", "اختر مستواك الدراسي", "الكل", "الثانوي التأهيلي", "الإعدادي")
    } else {
        ("Bienvenue sur Mathix", "Choisissez votre classe", "Tous", "Lycée", "Collège")
    };

    html! {
        main class="page-main" id="classes-page" {
            header class="hero-header hero-header--compact" {
                div class="hero-top" {
                    span class="hero-kicker ar-auto" { (kicker_lbl) }
                    div class="hero-actions" {
                        (google_markup)
                        (PreEscaped(&theme_btn))
                    }
                }
                h1 class="ar-auto" tabindex="-1" { (h1_lbl) }
            }
            // Un seul cycle au catalogue : un filtre n'aurait rien à trier.
            @if lycee_n > 0 && college_n > 0 {
                div class="flt-dock" {
                    div class="flt-row" {
                        div class="exam-filters" role="group" aria-label="Cycle" {
                            span class="ef-morph-pill" aria-hidden="true" {}
                            button
                                type="button"
                                class="ef-btn ar-auto"
                                data-action=(Action::RoleFilter)
                                data-filter="all"
                                aria-pressed=(filter == "all")
                            {
                                (all_lbl) " " em class="flt-cnt" { (total) }
                            }
                            button
                                type="button"
                                class="ef-btn ar-auto"
                                data-action=(Action::RoleFilter)
                                data-filter="lycee"
                                aria-pressed=(filter == "lycee")
                            {
                                (lyc_lbl) " " em class="flt-cnt" { (lycee_n) }
                            }
                            button
                                type="button"
                                class="ef-btn ar-auto"
                                data-action=(Action::RoleFilter)
                                data-filter="college"
                                aria-pressed=(filter == "college")
                            {
                                (col_lbl) " " em class="flt-cnt" { (college_n) }
                            }
                        }
                    }
                }
            }
            div id="role-results" { (PreEscaped(&results_html)) }
        }
    }
    .into_string()
}
