//! Class picker view (#/eleve) & login screen (#/connexion) built with typed
//! domain models and auto-escaping `maud::html!` templates.

use maud::{html, PreEscaped};
use serde_json::Value;

use crate::actions::Action;
use crate::html::{icon, theme_toggle_button};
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

pub(super) const GOOGLE_G_SVG: &str = r##"<svg class="google-g-ico" width="15" height="15" viewBox="0 0 24 24" aria-hidden="true"><path fill="#4285F4" d="M23.49 12.27c0-.79-.07-1.54-.19-2.27H12v4.51h6.47c-.29 1.48-1.14 2.73-2.4 3.58v3h3.86c2.26-2.09 3.56-5.17 3.56-8.82z"/><path fill="#34A853" d="M12 24c3.24 0 5.95-1.08 7.93-2.91l-3.86-3c-1.08.72-2.45 1.16-4.07 1.16-3.13 0-5.78-2.11-6.73-4.96H1.29v3.09C3.26 21.3 7.31 24 12 24z"/><path fill="#FBBC05" d="M5.27 14.29c-.25-.72-.38-1.49-.38-2.29s.14-1.57.38-2.29V6.62H1.29C.47 8.24 0 10.06 0 12s.47 3.76 1.29 5.38l3.98-3.09z"/><path fill="#EA4335" d="M12 4.75c1.77 0 3.35.61 4.6 1.8l3.42-3.42C17.95 1.19 15.24 0 12 0 7.31 0 3.26 2.7 1.29 6.62l3.98 3.09c.95-2.85 3.6-4.96 6.73-4.96z"/></svg>"##;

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
            "Synchronisé en ligne · Paramètres".to_string()
        };
        let expired = store.session_expired;
        let logout_lbl = match (expired, store.is_ar()) {
            (true, false) => "Se reconnecter",
            (true, true) => "سجل الدخول",
            (false, false) => "Déconnexion",
            (false, true) => "خروج",
        };
        html! {
            div class={ "google-user-pill" @if expired { " is-expired" } } {
                button
                    type="button"
                    class="google-user-chip"
                    data-action=(Action::OpenSettings)
                    title=(tip)
                {
                    span class="google-user-dot" aria-hidden="true" {}
                    span class="google-user-name" { (short) }
                }
                @if expired {
                    button type="button" class="google-logout-btn ar-auto" data-action=(Action::GoLogin) { (logout_lbl) }
                } @else {
                    button type="button" class="google-logout-btn ar-auto" data-action=(Action::StudentLogout) { (logout_lbl) }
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
