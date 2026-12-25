//! Écran de connexion (#/connexion) : le numéro d'abord, puis « Bon retour » ou « Créez
//! votre compte ». Google et l'accès sans compte ne sont proposés qu'à la première étape.

use json_engine::account::{display_phone, message, PASSWORD_MAX};
use maud::{html, Markup, PreEscaped};

use super::role::GOOGLE_G_SVG;
use crate::account::{LoginState, LoginStep};
use crate::actions::Action;
use crate::html::{icon, lang_selector_capsule, theme_toggle_button, BRAND_GLYPH};
use crate::store::Store;

/// Vrai si l'élève n'a encore choisi ni un compte ni l'accès sans compte.
pub fn needs_login_screen(store: &Store) -> bool {
    store.account.is_none() && store.profile["loginSkipped"] != true
}

pub fn render_login_screen(login: &LoginState, store: &Store, is_dark: bool) -> String {
    let is_ar = store.is_ar();
    let t = |fr: &'static str, ar: &'static str| if is_ar { ar } else { fr };
    let dir = is_ar.then_some("rtl");
    let mode = if login.step == LoginStep::Create { "register" } else { "login" };
    let known = store.account.as_ref().and_then(|a| a["firstName"].as_str()).unwrap_or("");
    let (title, lead, submit) = match login.step {
        LoginStep::Phone => (
            t("Connexion ou inscription", "الدخول أو التسجيل").to_string(),
            t(
                "Écrivez votre numéro : Mathix sait si vous avez déjà un compte.",
                "اكتب رقمك: Mathix يعرف إن كان لديك حساب.",
            ),
            t("Continuer", "متابعة"),
        ),
        LoginStep::Password => (
            format!("{} {known}", t("Bon retour", "مرحبا بعودتك")).trim().to_string(),
            t("Entrez le mot de passe de votre compte.", "أدخل كلمة مرور حسابك."),
            t("Se connecter", "تسجيل الدخول"),
        ),
        LoginStep::Create => (
            t("Créez votre compte", "أنشئ حسابك").to_string(),
            t(
                "Ce numéro est nouveau. Ajoutez votre nom et un mot de passe.",
                "هذا الرقم جديد. أضف اسمك وكلمة مرور.",
            ),
            t("Créer mon compte", "إنشاء حسابي"),
        ),
    };
    let theme_lbl = if is_dark { t("Mode clair", "الوضع الفاتح") } else { t("Mode sombre", "الوضع الداكن") };
    let error = login.error.as_ref().map(|(code, min)| message(code, is_ar, *min)).unwrap_or_default();
    let google_first = store.session_expired && store.account.as_ref().is_some_and(|a| a["provider"] == "google");

    html! {
        main class="login-screen" id="login-page" data-mode=(mode) data-step=(format!("{:?}", login.step)) aria-labelledby="login-title" {
            div class="login-top-tools" {
                (PreEscaped(lang_selector_capsule(is_ar)))
                (PreEscaped(theme_toggle_button(is_dark, theme_lbl, "")))
            }
            // Scène de marque : le logo gravé sur des lignes de crête (connexion) ou une
            // rosace de cercles (inscription), animées par l'hôte sur deux canevas.
            aside class="login-hero" id="login-stage" {
                canvas class="mx-cv mx-cv--ridges" aria-hidden="true" {}
                canvas class="mx-cv mx-cv--rings" aria-hidden="true" {}
                div class="mx-veil" aria-hidden="true" {}
                header class="login-brand" {
                    h1 class="login-wordmark" id="login-title" tabindex="-1" { (PreEscaped(BRAND_GLYPH)) }
                    p class={ "login-eyebrow" @if is_ar { " ar-auto" } } dir=[dir] {
                        (t("Mathématiques · Lycée & Collège", "الرياضيات · الثانوي التأهيلي والإعدادي"))
                    }
                }
            }
            section class="login-panel" {
                div class="login-card" data-mode=(mode) {
                    h2 class="login-title ar-auto" dir=[dir] { (title) }
                    p class="login-lead ar-auto" dir=[dir] { (lead) }
                    p class="login-err ar-auto" id="login-err" role="alert" dir=[dir] hidden[error.is_empty()] { (error) }
                    form class="login-form" data-action=(Action::StudentPhoneSubmit) dir=[dir] novalidate aria-busy=[login.busy.then_some("true")] {
                        @if login.step == LoginStep::Phone {
                            label class="login-fld" {
                                span class="ar-auto" { (t("Numéro de téléphone", "رقم الهاتف")) }
                                input type="tel" name="phone" value=(login.typed) data-first inputmode="tel"
                                    autocomplete="username" enterkeyhint="go" placeholder="06 12 34 56 78" dir="ltr"
                                    aria-describedby="login-err";
                            }
                        } @else {
                            div class="login-who" {
                                // Lu par les gestionnaires de mots de passe.
                                input type="text" name="username" value=(login.phone) autocomplete="username" readonly tabindex="-1" aria-hidden="true";
                                bdi class="login-who-num" dir="ltr" { (display_phone(&login.phone)) }
                                button type="button" class="login-link ar-auto" data-action=(Action::LoginChangePhone) { (t("Changer", "تغيير")) }
                            }
                            @if login.step == LoginStep::Create {
                                div class="login-name-row" {
                                    (name_field("firstName", t("Prénom", "الاسم الشخصي"), "given-name", true))
                                    (name_field("lastName", t("Nom", "الاسم العائلي"), "family-name", false))
                                }
                            }
                            (password_field(login.step == LoginStep::Password, is_ar))
                        }
                        button type="submit" class="login-submit ar-auto" disabled[login.busy] { span { (submit) } }
                    }
                    @if login.step == LoginStep::Password {
                        details class="login-help" {
                            summary class="login-link ar-auto" { (t("Mot de passe oublié ?", "نسيت كلمة المرور؟")) }
                            p class="ar-auto" dir=[dir] {
                                (t(
                                    "Demandez-en un nouveau à votre professeur. Votre progression reste gardée.",
                                    "اطلب كلمة جديدة من أستاذك. تقدمك يبقى محفوظا.",
                                ))
                            }
                        }
                    }
                    @if login.step == LoginStep::Phone {
                        div class="login-sep ar-auto" role="separator" { span { (t("ou", "أو")) } }
                        button type="button" class={ "login-google ar-auto" @if google_first { " is-first" } } data-action=(Action::StudentGoogleLogin) disabled[login.busy] {
                            (PreEscaped(GOOGLE_G_SVG.replace(r#"width="15" height="15""#, r#"width="18" height="18""#)))
                            span { (t("Continuer avec Google", "المتابعة عبر Google")) }
                        }
                    }
                    @if login.step == LoginStep::Phone || store.session_expired {
                        button type="button" class="login-guest ar-auto" data-action=(Action::StudentContinueGuest)
                            title=[(!store.session_expired).then_some(t(
                                "Toutes les classes · 1 chapitre complet au choix par classe",
                                "جميع المستويات · فصل واحد كامل من اختيارك لكل مستوى",
                            ))]
                        {
                            @if store.session_expired { (t("Plus tard", "لاحقا")) } @else { (t("Accéder sans compte", "الدخول بدون حساب")) }
                        }
                    }
                }
            }
        }
    }
    .into_string()
}

fn name_field(name: &str, label: &str, complete: &str, first: bool) -> Markup {
    html! {
        label class="login-fld" {
            span class="ar-auto" { (label) }
            input type="text" name=(name) data-first[first] maxlength="60" autocomplete=(complete) autocapitalize="words"
                enterkeyhint="next" aria-describedby="login-err";
        }
    }
}

fn password_field(current: bool, is_ar: bool) -> Markup {
    let t = |fr: &'static str, ar: &'static str| if is_ar { ar } else { fr };
    let (show, hide) = (t("Afficher le mot de passe", "إظهار كلمة المرور"), t("Masquer le mot de passe", "إخفاء كلمة المرور"));
    html! {
        div class="login-fld" {
            label class="ar-auto" for="stu-pass" { (t("Mot de passe", "كلمة المرور")) }
            span class="login-pass" {
                input id="stu-pass" type="password" name="password" data-first[current] maxlength=(PASSWORD_MAX)
                    autocomplete=(if current { "current-password" } else { "new-password" }) autocapitalize="off"
                    spellcheck="false" enterkeyhint="go" aria-describedby="login-err";
                button type="button" class="login-eye" data-toggle-pass="stu-pass" data-label-show=(show) data-label-hide=(hide)
                    aria-label=(show) aria-pressed="false"
                {
                    span class="adm-eye-show" { (PreEscaped(icon("eye", 17, ""))) }
                    span class="adm-eye-hide" hidden { (PreEscaped(icon("eye-off", 17, ""))) }
                }
            }
            @if !current {
                span class="login-hint ar-auto" { (t("6 caractères au moins", "6 أحرف على الأقل")) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(step: LoginStep, error: Option<&str>) -> String {
        let login = LoginState {
            step,
            phone: "+212612345678".into(),
            typed: "06<b>".into(),
            busy: false,
            error: error.map(|c| (c.into(), 0)),
        };
        render_login_screen(&login, &Store::new(), false)
    }

    #[test]
    fn chaque_etape_ne_demande_que_le_necessaire() {
        let phone = page(LoginStep::Phone, None);
        assert!(phone.contains(r#"name="phone""#) && phone.contains("login-google") && phone.contains("Accéder sans compte"));
        assert!(!phone.contains(r#"type="password""#) && !phone.contains("06<b>"));

        let back = page(LoginStep::Password, Some("password-wrong"));
        assert!(back.contains("Bon retour") && back.contains("current-password") && back.contains("06 12 34 56 78"));
        assert!(back.contains("Mot de passe incorrect") && back.contains("Mot de passe oublié"));
        assert!(!back.contains("firstName") && !back.contains("login-google"));

        let new = page(LoginStep::Create, None);
        assert!(new.contains("Créez votre compte") && new.contains("firstName") && new.contains("new-password"));
        assert!(new.contains(r#"data-mode="register""#) && !new.contains("oublié"));
    }
}
