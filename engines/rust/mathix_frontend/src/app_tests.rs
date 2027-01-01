//! Tests d'intégration du runtime `App` (parcours élève, quotas invité, examens, concours, Studio & console admin).

#[cfg(feature = "admin")]
use std::collections::BTreeMap;
use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::math_html::{render_inline_title, render_math};
use crate::router::{parse_route, Route};
use crate::store::{Store, KEY_GUEST_QUOTA, KEY_PRINT};
use crate::views::quiz::QuizState;
use crate::App;


/// App élève authentifiée pour les tests fonctionnels complets.
fn guest_app() -> App {
    let mut app = App::new();
    let _ = app.store.set_profile_field("loginSkipped", json!(true));
    let _ = app.store.sign_in(json!({
        "uid": "st-test-01",
        "phone": "+212600000001",
        "firstName": "Amina",
        "lastName": "Test",
        "displayName": "Amina Test",
        "provider": "phone"
    }));
    app
}

/// App élève véritablement en mode « Accès sans compte » (non authentifiée).
fn unauthed_guest_app() -> App {
    let mut app = App::new();
    let _ = app.store.set_profile_field("loginSkipped", json!(true));
    app
}

#[test]
fn login_screen_gates_entry_until_google_or_guest() {
    let mut app = App::new();
    app.classes = vec![json!({ "id": "tronc-commun-sc", "title": "Tronc commun" })];
    let res = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    assert_eq!(app.current_route, Route::Login);
    assert!(!app.current_route.has_sidebar());
    let effs = res["effects"].as_array().unwrap();
    let sync = effs.iter().find(|e| e["type"] == "sync-shell").unwrap();
    assert_eq!(sync["hasSb"], json!(false));
    assert_eq!(sync["view"], json!("login"));
    let html = effs.iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(html.contains("login-screen"));
    assert!(html.contains(&data_action(Action::StudentPhoneSubmit)));
    assert!(html.contains(r#"name="phone""#));
    assert!(!html.contains(r#"name="password""#), "le mot de passe vient après le numéro");
    assert!(html.contains(&data_action(Action::StudentGoogleLogin)));
    assert!(html.contains(&data_action(Action::StudentContinueGuest)));

    // Le compte connecté ouvre le choix de la classe.
    let ph_ok = app.handle("account-result", &json!({
        "ok": true,
        "user": {
            "uid": "st-p-1234",
            "phone": "+212612345678",
            "firstName": "Salma",
            "lastName": "Bennani",
            "displayName": "Salma Bennani",
            "provider": "phone"
        },
        "now": 1500
    }));
    assert_eq!(app.current_route, Route::RolePicker);
    let role_html = ph_ok["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(role_html.contains("Choisissez votre classe"));
    assert!(role_html.contains("Salma"));

    // Logout returns cleanly to Route::Login with sidebar disabled
    let out = app.handle("event", &json!({ "action": "student-logout", "data": {}, "now": 2000 }));
    assert_eq!(app.current_route, Route::Login);
    assert_eq!(
        out["effects"].as_array().unwrap().iter().find(|e| e["type"] == "sync-shell").unwrap()["hasSb"],
        json!(false)
    );

    // Guest continuation exits Route::Login
    let gst = app.handle("event", &json!({ "action": "student-continue-guest", "data": {}, "now": 2500 }));
    assert_eq!(app.current_route, Route::RolePicker);
    assert!(gst["effects"].as_array().unwrap().iter().any(|e| e["type"] == "set-hash" && e["hash"] == "#/classes"));
}

#[test]
fn login_screen_omits_welcome_label_and_logo_uses_mathix_badge() {
    let mut app = App::new();
    let res = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/connexion",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let html = res["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["type"] == "mount")
        .unwrap()["html"]
        .as_str()
        .unwrap();
    assert!(!html.contains("Bienvenue sur Mathix"), "Bienvenue sur Mathix must be removed: {html}");
    assert!(!html.contains("mx-logo-svg"), "login SVG icon logo must be removed: {html}");
    assert!(!html.contains("login-mark"), "login-mark logo box must be removed: {html}");
    assert!(!html.contains("mx-art-frame"), "frameless Mathix wordmark must not render an ink box frame: {html}");
    assert!(html.contains("login-hero"), "login-hero container above login-card missing: {html}");
    assert!(html.contains("login-wordmark"), "login brand container missing: {html}");
    assert!(html.contains(r#"class="mx-glyph" role="img" aria-label="Mathix""#), "login must show the engraved brand mark: {html}");
    assert!(html.contains(r#"id="login-stage""#) && html.contains("mx-cv--ridges") && html.contains("mx-cv--rings"), "login brand stage canvases missing: {html}");
    assert!(html.contains(r#"<h2 class="login-title ar-auto">Connexion ou inscription</h2>"#), "login title missing: {html}");
    assert!(!html.contains("mx-wordmark") && !html.contains("mx-alpha"), "Mαthix text wordmark must be gone: {html}");
    assert!(!html.contains("/public/assets/aistudio/"), "login must not reference an untracked image asset: {html}");
    assert!(!html.contains("mx-wordmark--kinetic") && !html.contains("mx-i-probe"), "kinetic wordmark must be removed: {html}");
    assert!(!html.contains("mx-alpha-glyph") && !html.contains("mx-alpha-body"), "SVG alpha glyph must be removed: {html}");
    assert!(!html.contains("mx-kinetic-canvas") && !html.contains("mx-kinetic-dot"), "kinetic canvas and dot must be removed: {html}");
    assert!(!html.contains("mx-alpha-ribbon") && !html.contains("mx-alpha-goo"), "old SVG morph layers must be removed: {html}");
    assert!(html.contains(r#"class="login-card" data-mode="login""#), "login-card data-mode=login missing: {html}");
    let hero_pos = html.find(r#"class="login-hero""#).expect("login-hero missing");
    let wordmark_pos = html.find(r#"class="login-wordmark"#).expect("login-wordmark missing");
    let card_pos = html.find(r#"class="login-card""#).expect("login-card missing");
    assert!(
        hero_pos < wordmark_pos && wordmark_pos < card_pos,
        "app logo must appear inside login-hero strictly above login-card"
    );

    // Un numéro nouveau mène à la création du compte.
    app.handle("event", &json!({ "action": "student-phone-submit", "data": { "phone": "0612345678" }, "now": 1050 }));
    let reg_res = app.handle("account-result", &json!({ "ok": true, "exists": false, "phone": "+212612345678" }));
    let reg_html = reg_res["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["type"] == "mount")
        .unwrap()["html"]
        .as_str()
        .unwrap();
    assert!(reg_html.contains(r#"class="login-card" data-mode="register""#), "login-card data-mode=register missing: {reg_html}");
    assert!(reg_html.contains(r#"class="mx-lang-capsule""#), "Futuristic FR/AR lang capsule missing on login: {reg_html}");
    assert!(reg_html.contains(&format!(r#"{} data-lang="ar""#, data_action(Action::SetLang))), "Arabic capsule pill missing: {reg_html}");

    let ar_res = app.handle("event", &json!({ "action": "set-lang", "value": "ar", "data": { "lang": "ar" }, "now": 1200 }));
    let ar_html = ar_res["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["type"] == "mount")
        .unwrap()["html"]
        .as_str()
        .unwrap();
    assert!(ar_html.contains("هذا الرقم جديد.") && ar_html.contains("أنشئ حسابك"), "Arabic register title and lead missing after set-lang: {ar_html}");
    assert!(ar_res["effects"].as_array().unwrap().iter().any(|e| {
        e["type"] == "sync-shell" && e["lang"] == "ar" && e["palette"] == "manuscrit"
    }));
    // La langue ne touche pas aux couleurs choisies.
    assert_eq!(app.store.palette(), "manuscrit");

    let _ = app.handle("event", &json!({ "action": "set-palette", "data": { "pal": "atelier" }, "now": 1300 }));
    let fr_res = app.handle("event", &json!({ "action": "set-lang", "data": { "lang": "fr" }, "now": 1350 }));
    assert!(fr_res["effects"].as_array().unwrap().iter().any(|e| {
        e["type"] == "sync-shell" && e["lang"] == "fr" && e["palette"] == "atelier"
    }));
    assert_eq!(app.store.palette(), "atelier");
}

#[test]
fn arabic_profile_gets_back_the_palette_replaced_by_the_old_rule() {
    let load = |profile: Value| {
        let mut store = crate::store::Store::new();
        let migrated = store.load_from_storage(&json!({ "mathplus:profile": profile.to_string() }), &json!({}));
        (migrated, store.palette().to_string(), store.profile.get("frPalette").is_some())
    };
    let forced = json!({ "lang": "ar", "palette": "mineral", "paletteVer": 2, "frPalette": "manuscrit" });
    assert_eq!(load(forced), (true, "manuscrit".to_string(), false));
    let chosen = json!({ "lang": "ar", "palette": "mineral", "paletteVer": 2, "paletteBase": "manuscrit" });
    assert_eq!(load(chosen), (false, "mineral".to_string(), false));
    let french = json!({ "lang": "fr", "palette": "atelier", "paletteVer": 2, "frPalette": "atelier" });
    assert_eq!(load(french), (true, "atelier".to_string(), false));
}

#[test]
fn ocean_is_the_default_and_never_replaces_a_choice() {
    let load = |profile: Value| {
        let mut store = crate::store::Store::new();
        let migrated = store.load_from_storage(&json!({ "mathplus:profile": profile.to_string() }), &json!({}));
        (migrated, store.palette().to_string(), store.profile.clone())
    };
    assert_eq!(crate::store::Store::new().palette(), "manuscrit");
    // Sauge inscrite d'office par l'ancienne version : remplacée une seule fois.
    let (migrated, pal, mut saved) = load(json!({ "palette": "quizlet", "paletteVer": 2, "firstName": "Aya" }));
    assert_eq!((migrated, pal.as_str(), &saved["firstName"]), (true, "manuscrit", &json!("Aya")));
    assert!(!load(saved.clone()).0);
    // Sauge choisie ensuite dans les paramètres : gardée.
    saved["palette"] = json!("quizlet");
    let (migrated, pal, _) = load(saved);
    assert_eq!((migrated, pal.as_str()), (false, "quizlet"));
    // Autre couleur choisie auparavant : gardée.
    for kept in ["atelier", "mineral"] {
        assert_eq!(load(json!({ "palette": kept, "paletteVer": 2 })).1, kept);
    }
}

#[test]
fn guest_access_allows_any_class_with_flexible_max_one_full_chapter_per_class() {
    let mut app = unauthed_guest_app();
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": { "mathplus:profile": r#"{"classId":"2eme-bac-sc-math","loginSkipped":true}"# },
        "session": {},
        "now": 1000
    }));
    let class_doc_2bac = json!({
        "title": "2e Bac Sciences Mathématiques",
        "chapters": [
            {
                "id": "mise-a-niveau",
                "title": "Mise à niveau",
                "pinned": true,
                "revisions": [{ "path": "data/2eme-bac-sc-math/mise-a-niveau/rev.json" }],
                "quizzes": [{ "path": "data/2eme-bac-sc-math/mise-a-niveau/quiz.json" }],
                "hasExercises": false
            },
            {
                "id": "limites-continuite",
                "title": "Limites et continuité",
                "revisions": [
                    { "path": "data/2eme-bac-sc-math/limites-continuite/rev1.json" },
                    { "path": "data/2eme-bac-sc-math/limites-continuite/rev2.json" }
                ],
                "quizzes": [{ "path": "data/2eme-bac-sc-math/limites-continuite/quiz1.json" }],
                "hasExercises": true
            },
            {
                "id": "suites-numeriques",
                "title": "Suites numériques",
                "revisions": [
                    { "path": "data/2eme-bac-sc-math/suites-numeriques/rev1.json" },
                    { "path": "data/2eme-bac-sc-math/suites-numeriques/rev2.json" }
                ],
                "quizzes": [{ "path": "data/2eme-bac-sc-math/suites-numeriques/quiz1.json" }],
                "hasExercises": true
            }
        ]
    });
    let dash = app.handle("fetch-result", &json!({
        "id": "data/classes/2eme-bac-sc-math.json",
        "ok": true,
        "data": class_doc_2bac
    }));
    let dash_html = dash["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["type"] == "mount")
        .unwrap()["html"]
        .as_str()
        .unwrap();
    // Advanced tabs stay locked for guests
    assert!(dash_html.contains(r#"data-tab="examens" aria-selected="false" data-locked="true""#));
    // No extra banner zone created: tooltip conveys the flexible 1-chapter-per-class rule
    assert!(!dash_html.contains("guest-quota-bar"));
    assert!(dash_html.contains("1 chapitre complet au choix dans cette classe"));
    assert!(dash_html.contains("#/2eme-bac-sc-math/limites-continuite/fiche\""));
    assert!(dash_html.contains("#/2eme-bac-sc-math/suites-numeriques/fiche\""));
    assert!(!dash_html.contains("is-guest-locked"));

    // Clicking Examens tab as guest redirects to login with a real toast message
    let ex_tab = app.handle("event", &json!({ "action": "dash-tab", "data": { "tab": "examens" }, "now": 1200 }));
    assert_eq!(app.current_route, Route::Login);
    assert!(ex_tab["effects"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["type"] == "toast" && e["message"].as_str().map(|s| !s.is_empty()).unwrap_or(false)));

    // Guest freely chooses Chapter 3 ("suites-numeriques") instead of Chapter 1!
    let claim_res = app.handle("hashchange", &json!({
        "hash": "#/eleve/2eme-bac-sc-math/revision/suites-numeriques/data/2eme-bac-sc-math/suites-numeriques/rev1.json"
    }));
    assert!(matches!(app.current_route, Route::Revision { ref chapter_id, .. } if chapter_id == "suites-numeriques"));
    // Persists mathplus:guest-quota and shows activation toast
    let claim_effs = claim_res["effects"].as_array().unwrap();
    assert!(claim_effs.iter().any(|e| e["type"] == "storage-set" && e["key"] == KEY_GUEST_QUOTA));
    assert!(claim_effs.iter().any(|e| e["type"] == "toast" && e["message"].as_str().unwrap_or("").contains("Suites numériques")));

    // Inside the claimed chapter ("suites-numeriques"): ALL revisions, quiz, and ALL exercises work!
    let _ = app.handle("hashchange", &json!({
        "hash": "#/eleve/2eme-bac-sc-math/revision/suites-numeriques/data/2eme-bac-sc-math/suites-numeriques/rev2.json"
    }));
    assert!(matches!(app.current_route, Route::Revision { ref path, .. } if path.ends_with("rev2.json")));

    let _ = app.handle("hashchange", &json!({
        "hash": "#/eleve/2eme-bac-sc-math/quiz/suites-numeriques/data/2eme-bac-sc-math/suites-numeriques/quiz1.json"
    }));
    assert!(matches!(app.current_route, Route::Quiz { ref chapter_id, .. } if chapter_id == "suites-numeriques"));

    let _ = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/suites-numeriques/manifest.json",
        "ok": true,
        "data": {
            "title": "Suites numériques",
            "exercises": [
                { "id": "e1", "number": 1, "path": "data/2eme-bac-sc-math/suites-numeriques/ex1.json" },
                { "id": "e2", "number": 2, "path": "data/2eme-bac-sc-math/suites-numeriques/ex2.json" }
            ]
        }
    }));
    let _ = app.handle("hashchange", &json!({
        "hash": "#/eleve/2eme-bac-sc-math/exercices/suites-numeriques?ex=data/2eme-bac-sc-math/suites-numeriques/ex2.json"
    }));
    assert!(matches!(app.current_route, Route::ExerciseDetail { ref ex_path, .. } if ex_path.ends_with("ex2.json")));

    // Path-spoofing another chapter's file under the claimed chapter ID is blocked!
    let _ = app.handle("hashchange", &json!({
        "hash": "#/eleve/2eme-bac-sc-math/revision/suites-numeriques/data/2eme-bac-sc-math/limites-continuite/rev1.json"
    }));
    assert_eq!(app.current_route, Route::Login);

    // Returning to 2eme-bac dashboard shows Offert badge & tooltip on Suites numériques and locks other chapters
    let dash_after = app.handle("hashchange", &json!({ "hash": "#/eleve/2eme-bac-sc-math" }));
    let dash_after_html = dash_after["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["type"] == "mount")
        .unwrap()["html"]
        .as_str()
        .unwrap();
    assert!(!dash_after_html.contains("guest-quota-bar"));
    assert!(dash_after_html.contains("Chapitre offert actif : « Suites numériques »"));
    assert!(dash_after_html.contains("is-guest-claimed"));
    assert!(dash_after_html.contains("is-guest-locked"));
    assert!(!dash_after_html.contains("#/2eme-bac-sc-math/limites-continuite/fiche"));
    assert!(dash_after_html.contains("#/2eme-bac-sc-math/suites-numeriques/fiche"));

    // Direct navigation to another chapter in the SAME class bounces to login with message
    let blk = app.handle("hashchange", &json!({
        "hash": "#/eleve/2eme-bac-sc-math/revision/limites-continuite/data/2eme-bac-sc-math/limites-continuite/rev1.json"
    }));
    assert_eq!(app.current_route, Route::Login);
    assert!(blk["effects"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["type"] == "toast" && e["message"].as_str().unwrap_or("").contains("Suites numériques")));

    // Resetting progress does NOT bypass the consumed guest quota!
    let _ = app.store.reset_all();
    assert_eq!(
        app.store.guest_claimed_chapter("2eme-bac-sc-math", Some(&class_doc_2bac)).as_deref(),
        Some("suites-numeriques")
    );

    // Switching to ANOTHER class ("1ere-bac-sc-math") gives an independent fresh 0/1 chapter choice!
    let _ = app.handle("hashchange", &json!({ "hash": "#/eleve/1ere-bac-sc-math" }));
    let class_doc_1bac = json!({
        "title": "1re Bac Sciences Mathématiques",
        "chapters": [
            {
                "id": "logique",
                "title": "Notions de logique",
                "revisions": [{ "path": "data/1ere-bac-sc-math/logique/rev1.json" }],
                "quizzes": [{ "path": "data/1ere-bac-sc-math/logique/quiz1.json" }],
                "hasExercises": true
            },
            {
                "id": "ensembles",
                "title": "Ensembles et applications",
                "revisions": [{ "path": "data/1ere-bac-sc-math/ensembles/rev1.json" }],
                "quizzes": [{ "path": "data/1ere-bac-sc-math/ensembles/quiz1.json" }],
                "hasExercises": true
            }
        ]
    });
    let dash_1bac = app.handle("fetch-result", &json!({
        "id": "data/classes/1ere-bac-sc-math.json",
        "ok": true,
        "data": class_doc_1bac
    }));
    let dash_1bac_html = dash_1bac["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["type"] == "mount")
        .unwrap()["html"]
        .as_str()
        .unwrap();
    assert!(!dash_1bac_html.contains("guest-quota-bar"));
    assert!(!dash_1bac_html.contains("is-guest-locked"));
    assert!(dash_1bac_html.contains("1 chapitre complet au choix dans cette classe"));

    // Guest claims "ensembles" in 1ere-bac; "logique" then locks while "suites-numeriques" stays active in 2eme-bac
    let _ = app.handle("hashchange", &json!({
        "hash": "#/eleve/1ere-bac-sc-math/quiz/ensembles/data/1ere-bac-sc-math/ensembles/quiz1.json"
    }));
    assert!(matches!(app.current_route, Route::Quiz { ref chapter_id, .. } if chapter_id == "ensembles"));
    assert_eq!(app.store.guest_total_claimed_classes(), 2);

    let _ = app.handle("hashchange", &json!({
        "hash": "#/eleve/1ere-bac-sc-math/revision/logique/data/1ere-bac-sc-math/logique/rev1.json"
    }));
    assert_eq!(app.current_route, Route::Login);

    // Signing in unlocks all chapters across all classes immediately
    let _ = app.store.sign_in(json!({ "uid": "st-99", "provider": "phone" }));
    let _ = app.handle("hashchange", &json!({
        "hash": "#/eleve/2eme-bac-sc-math/revision/limites-continuite/data/2eme-bac-sc-math/limites-continuite/rev1.json"
    }));
    assert!(matches!(app.current_route, Route::Revision { ref chapter_id, .. } if chapter_id == "limites-continuite"));
}

#[test]
fn admin_announcement_emits_native_notify_to_matching_student() {
    let mut st = guest_app();
    let _ = st.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": { "mathplus:profile": r#"{"classId":"2eme-bac-sc-math","loginSkipped":true}"# },
        "session": {},
        "now": 1000
    }));

    // Announcement targeting another class is filtered out
    let other_res = st.handle("cloud-sync-apply", &json!({
        "config": {
            "announcement": {
                "id": "ntf-10",
                "title": "Info 1re Bac",
                "body": "Révision logique",
                "classId": "1ere-bac-sc-math",
                "url": "#/eleve/1ere-bac-sc-math",
                "sentAt": 10
            }
        },
        "manual": false
    }));
    assert!(!other_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "native-notify"));

    // Announcement targeting this student's class emits native-notify effect
    let match_res = st.handle("cloud-sync-apply", &json!({
        "config": {
            "announcement": {
                "id": "ntf-20",
                "title": "Examen blanc",
                "body": "Nouvelle série 2e Bac disponible",
                "classId": "2eme-bac-sc-math",
                "url": "#/eleve/2eme-bac-sc-math",
                "sentAt": 20
            }
        },
        "manual": false
    }));
    assert!(match_res["effects"].as_array().unwrap().iter().any(|e| {
        e["type"] == "native-notify"
            && e["id"] == "ntf-20"
            && e["title"] == "Examen blanc"
            && e["url"] == "#/2eme-bac-sc-math"
    }));
}

#[test]
fn route_parsing_student() {
    assert_eq!(parse_route("#/connexion", false, None, false), Route::Login);
    assert_eq!(parse_route("#/inscription", false, None, false), Route::Login);
    assert_eq!(parse_route("#/eleve", false, None, true), Route::Login);
    assert_eq!(parse_route("#/eleve", false, None, false), Route::RolePicker);
    assert_eq!(
        parse_route("#/eleve/2eme-bac-sc-math?tab=problemes", false, None, false),
        Route::Dashboard {
            class_id: "2eme-bac-sc-math".into(),
            tab: "problemes".into()
        }
    );
    assert_eq!(
        parse_route("#/eleve/2eme-bac-sc-math/revision/problemes/data/2eme-bac-sc-math/problemes/prob_rsa.json", false, None, false),
        Route::Revision {
            class_id: "2eme-bac-sc-math".into(),
            chapter_id: "problemes".into(),
            path: "data/2eme-bac-sc-math/problemes/prob_rsa.json".into(),
        }
    );
    assert!(App::has_problemes("1ere-bac-sc-math"));
    assert!(!App::has_problemes("1ere-bac-sc-ex"));
    assert!(App::has_problemes("2eme-bac-sc-math"));
}

#[test]
fn math_html_supports_textbf_setcounter_nested_lists_and_tables() {
    let html = render_math(r"\textbf{Définition} : \begin{enumerate}\setcounter{enumi}{2}\item Premier\begin{enumerate}\item Sous-item\end{enumerate}\end{enumerate}");
    assert!(html.contains("<strong>Définition</strong>"), "got: {html}");
    assert!(!html.contains(r"\textbf"), "literal \\textbf leaked: {html}");
    assert!(html.contains(">3</span>"), "setcounter missing: {html}");
    assert!(html.contains(">a)</span>"), "nested marker missing: {html}");
    assert!(html.contains("Sous-item"), "nested item missing: {html}");

    // \textbf wrapping math and \textbf after \$ escaped dollar
    let mixed = render_math(r"Coût $5\$$ puis \textbf{Théorème $a = b$} et \textbf{Note} : $x \iff y$.");
    assert!(mixed.contains("<strong>Théorème"), "mixed math in textbf failed: {mixed}");
    assert!(mixed.contains("<strong>Note</strong>"), "textbf after escaped dollar failed: {mixed}");
    assert!(!mixed.contains(r"\textbf"), "literal \\textbf leaked in mixed: {mixed}");

    // \textbf on a line with math command must not be wrapped into display math
    let line = render_math("Intro\n\\textbf{A} \\iff B\nSuite");
    assert!(line.contains("<strong>A</strong>"), "mid-line textbf broken: {line}");
    assert!(!line.contains(r"\textbf"), "literal \\textbf leaked on line: {line}");

    let title = render_inline_title(r"Notion de logique : $P \Rightarrow Q$");
    assert!(title.contains("math-tex"), "inline title math missing: {title}");
    assert!(title.contains("Notion de logique"), "inline title text missing: {title}");
}

#[test]
fn store_progressive_unlock_and_backup() {
    let mut st = Store::new();
    assert_eq!(st.unlock_state("1ere-bac-sc-math", "logique", "Logique"), (false, false));
    let _ = st.set_revision_pct("1ere-bac-sc-math", "logique", "rev.json", 15, 1000);
    assert_eq!(st.unlock_state("1ere-bac-sc-math", "logique", "Logique"), (true, false));
    let _ = st.record_quiz_answered("1ere-bac-sc-math", "logique", 2, 10, None, 2000);
    assert_eq!(st.unlock_state("1ere-bac-sc-math", "logique", "Logique"), (true, true));

    // Mise à niveau follows standard padlock unlock rules unless freeMode is enabled
    assert_eq!(st.unlock_state("2eme-bac-sc-math", "mise-a-niveau", "Mise à niveau"), (false, false));
    let _ = st.set_revision_pct("2eme-bac-sc-math", "mise-a-niveau", "rev.json", 10, 1500);
    assert_eq!(st.unlock_state("2eme-bac-sc-math", "mise-a-niveau", "Mise à niveau"), (true, false));
    let _ = st.record_quiz_answered("2eme-bac-sc-math", "mise-a-niveau", 3, 20, None, 2500);
    assert_eq!(st.unlock_state("2eme-bac-sc-math", "mise-a-niveau", "Mise à niveau"), (true, true));

    let backup = st.export_backup(3000);
    let mut st2 = Store::new();
    assert!(st2.import_backup(&backup).is_ok());
    assert_eq!(st2.revision_pct("1ere-bac-sc-math", "logique", Some("rev.json")), 15);
}

#[test]
fn quiz_attempt_is_saved_and_resumed_after_reload() {
    let doc = json!({
        "title": "Logique",
        "questions": [
            { "type": "mcq", "prompt": "$2+2=$", "options": ["3", "4"], "correctIndex": 1 },
            { "type": "input", "prompt": "Calculer $3 \\times 5$", "answer": "15" },
            { "type": "mcq", "prompt": "$1+1=$", "options": ["2", "3"], "correctIndex": 0 }
        ]
    });
    let mut qs = QuizState::default();
    qs.init_from_doc("c", "ch", &doc, false, "", "");
    qs.selected_choice = Some(1);
    assert!(qs.evaluate_current());
    assert!(!qs.advance());
    qs.input_value = "14".into();
    assert!(!qs.evaluate_current());
    let snap = qs.attempt_snapshot(500).expect("snapshot");
    assert_eq!(snap["answered"], 2);

    let mut st = Store::new();
    let _ = st.record_quiz_answered("c", "ch", qs.answered_count(), 3, Some(snap.clone()), 500);
    assert_eq!(st.quiz_attempt_progress("c", "ch"), Some((2, 3)));

    // « Rechargement » : nouvel état, reprise sur la 3e question, réponses et score conservés.
    let mut qs2 = QuizState::default();
    qs2.init_from_doc("c", "ch", &doc, false, "", "");
    assert!(qs2.restore_attempt(st.quiz_attempt("c", "ch").unwrap()));
    assert_eq!(qs2.current_idx, 2);
    assert_eq!(qs2.score, 1);
    assert_eq!(qs2.answered_count(), 2);
    assert!(qs2.slots[1].submitted && qs2.slots[1].input_value == "14");

    // Quiz modifié entre-temps : la tentative n'est pas reprise.
    let mut doc_changed = doc.clone();
    doc_changed["questions"][0]["prompt"] = json!("$2+3=$");
    let mut qs3 = QuizState::default();
    qs3.init_from_doc("c", "ch", &doc_changed, false, "", "");
    assert!(!qs3.restore_attempt(&snap));
    assert_eq!(qs3.current_idx, 0);

    // Tentative terminée : plus rien à reprendre.
    let _ = st.record_quiz_attempt("c", "ch", 2, 3, 40, 900);
    assert!(st.quiz_attempt("c", "ch").is_none());
    assert_eq!(st.quiz_attempt_progress("c", "ch"), None);
}

#[test]
fn quiz_grading_engine() {
    let doc = json!({
        "title": "Logique",
        "questions": [
            { "type": "mcq", "prompt": "$2+2=$", "options": ["3", "4"], "correctIndex": 1 },
            { "type": "input", "prompt": "Calculer $3 \\times 5$", "answer": "15" }
        ]
    });
    let mut qs = QuizState::default();
    qs.init_from_doc("1ere-bac-sc-math", "logique", &doc, false, "", "");
    qs.selected_choice = Some(1);
    assert!(qs.evaluate_current());
    assert!(!qs.advance());
    qs.input_value = " 15 ".into();
    assert!(qs.evaluate_current());
    assert!(qs.advance());
    assert!(qs.finished);
    assert_eq!(qs.score, 2);
}

#[test]
fn app_end_to_end_init_and_render() {
    let mut app = guest_app();
    let res = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    assert_eq!(res["ok"], json!(true));
    let manifest = json!({
        "classes": [
            { "id": "1ere-bac-sc-math", "title": "1ère Bac Sciences Mathématiques", "path": "data/1ere-bac-sc-math/manifest.json" }
        ]
    });
    let r2 = app.handle("fetch-result", &json!({
        "id": "data/manifest.json",
        "ok": true,
        "data": manifest
    }));
    let effs = r2["effects"].as_array().unwrap();
    let mount = effs.iter().find(|e| e["type"] == "mount").unwrap();
    let html = mount["html"].as_str().unwrap();
    assert!(html.contains(r##"href="#/1ere-bac-sc-math""##), "{html}");
    assert!(html.contains(r#"class="cls-niv""#) && html.contains("Sciences Mathématiques"), "{html}");
    assert!(!html.contains(r#"data-filter="lycee""#), "filtre inutile avec un seul cycle : {html}");
}

#[test]
fn dashboard_recovers_from_invalid_class_and_transient_fetch_error() {
    // 1. Stale/invalid classId in localStorage redirects to RolePicker once manifest loads
    let mut app = guest_app();
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": { "mathplus:profile": r#"{"classId":"obsolete-class","loginSkipped":true}"# },
        "session": {},
        "now": 1000
    }));
    let manifest = json!({
        "classes": [
            { "id": "2eme-bac-sc-math", "title": "2ème Bac Sciences Mathématiques", "path": "data/classes/2eme-bac-sc-math.json" }
        ]
    });
    let r = app.handle("fetch-result", &json!({
        "id": "data/manifest.json",
        "ok": true,
        "data": manifest
    }));
    assert_eq!(app.current_route, Route::RolePicker);
    let mount = r["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap();
    assert!(mount["html"].as_str().unwrap().contains("Choisissez votre classe"));

    // 2. Transient fetch failure shows error card (not infinite skeleton) and retry-load re-queues fetch
    let _ = app.handle("hashchange", &json!({ "hash": "#/eleve/2eme-bac-sc-math", "now": 2000 }));
    let r_fail = app.handle("fetch-result", &json!({
        "id": "data/classes/2eme-bac-sc-math.json",
        "ok": false,
        "data": null
    }));
    let err_html = r_fail["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(err_html.contains("Réessayer"), "expected retry button, got: {err_html}");
    assert!(!err_html.contains("Chargement du programme"), "should not stay stuck on skeleton");

    let r_retry = app.handle("event", &json!({ "action": "retry-load", "data": {}, "now": 3000 }));
    let has_refetch = r_retry["effects"].as_array().unwrap().iter().any(|e| {
        e["type"] == "fetch" && e["id"] == "data/classes/2eme-bac-sc-math.json"
    });
    assert!(has_refetch, "retry-load must re-queue failed class manifest fetch");
}

#[test]
fn dashboard_hides_cadre_in_learn_tab_and_locks_mise_a_niveau() {
    let mut app = guest_app();
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/manifest.json",
        "ok": true,
        "data": { "classes": [{ "id": "2eme-bac-sc-math", "title": "2ème Bac Sc Math" }] }
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/examen/cadre_referentiel.json",
        "ok": true,
        "data": { "sections": [{ "category": "method", "id": "m1", "title": "Savoir dériver" }] }
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/examen/index.json",
        "ok": true,
        "data": { "examens": [{ "title": "Bac 2024", "year": 2024, "session": "Normale", "path": "data/2eme-bac-sc-math/examen/e1.json" }] }
    }));
    let res = app.handle("fetch-result", &json!({
        "id": "data/classes/2eme-bac-sc-math.json",
        "ok": true,
        "data": {
            "title": "2ème Bac Sc Math",
            "chapters": [
                {
                    "id": "mise-a-niveau",
                    "title": "Mise à niveau",
                    "revisions": [{ "path": "data/2eme-bac-sc-math/mise-a-niveau/rev.json" }],
                    "quizzes": [{ "path": "data/2eme-bac-sc-math/mise-a-niveau/quiz.json" }],
                    "hasExercises": true
                }
            ]
        }
    }));
    let learn_html = res["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(!learn_html.contains("Cadre référentiel officiel"), "Cadre banner must not appear in Apprendre tab: {learn_html}");
    assert!(!learn_html.contains("cadre-link"), "cadre-link must not appear in Apprendre tab");
    assert!(learn_html.contains("Verrouillé"), "Mise à niveau must start locked with padlock");
    assert!(!learn_html.contains(r#"class="meta""#), "Chapter rows must not display fiche/quiz/exercices metadata subline");

    let ex_tab = app.handle("event", &json!({ "action": "dash-tab", "data": { "tab": "examens" }, "now": 2000 }));
    let ex_html = ex_tab["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| (e["type"] == "patch" && e["selector"] == "#dash-panel") || e["type"] == "mount")
        .unwrap()["html"]
        .as_str()
        .unwrap();
    assert!(ex_html.contains("Cadre ↗"), "Cadre link should remain in Examens tab");
}

#[test]
fn revision_warning_button_and_upgraded_focus_mode() {
    let mut app = guest_app();
    let sheet_path = "data/2eme-bac-sc-math/limites-continuite/revisions/fiche.json";
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": format!("#/eleve/2eme-bac-sc-math/revision/limites-continuite/{sheet_path}"),
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let doc = json!({
        "header": { "title": "Limites" },
        "sections": [{
            "id": "s1",
            "title": "Limites",
            "blocks": [
                {
                    "type": "definition",
                    "title": "C'est quoi \\mathqst{la continuité}",
                    "content": "Soit $f$ définie au voisinage de $a$.\\par\\smallskip On dit que $f$ est continue en $a$ si $\\lim_{x \\to a} f(x) = f(a)$."
                },
                {
                    "type": "application",
                    "content": "\\qst{Calculer $\\lim_{x \\to 1} \\frac{x^2-1}{x-1}$.}\\begin{enumerate}\\item On factorise : $(x-1)(x+1)$.\\item On simplifie et on passe à la limite : $2$.\\end{enumerate}"
                },
                {
                    "type": "warning",
                    "content": "Ne pas confondre $\\sqrt{x^2}=|x|$ et $x$ au voisinage de $-\\infty$."
                }
            ]
        }]
    });
    let r = app.handle("fetch-result", &json!({
        "id": sheet_path,
        "ok": true,
        "data": doc
    }));
    let html = r["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(html.contains(r#"class="warn-btn""#), "warning block must render sticky-note warn-btn");
    assert!(html.contains(r#"data-blk-idx="3""#), "warning trigger must carry block index");
    assert!(html.contains(">Attention</span>"), "warning button must show Attention label");

    // Open Focus on warning block (blk 3)
    let r_warn = app.handle("event", &json!({ "action": "focus-nav-block", "data": { "blkIdx": "3" }, "now": 2000 }));
    let dlg_w = r_warn["effects"].as_array().unwrap().iter().find(|e| e["type"] == "dialog").unwrap();
    assert_eq!(dlg_w["open"], json!(true));
    assert_eq!(dlg_w["attrs"]["data-k"], json!("a"));
    let w_html = dlg_w["html"].as_str().unwrap();
    assert!(w_html.contains("Point de vigilance"), "warning focus mode should display vigilance context");
    assert!(!w_html.contains("focus-step-hidden"), "single warning card must be immediately legible");

    // Open Focus on application block (blk 2): statement separated + progressive steps
    let r_app = app.handle("event", &json!({ "action": "focus-nav-block", "data": { "blkIdx": "2" }, "now": 3000 }));
    let dlg_a = r_app["effects"].as_array().unwrap().iter().find(|e| e["type"] == "dialog").unwrap();
    assert_eq!(dlg_a["attrs"]["data-k"], json!("e"));
    let a_html = dlg_a["html"].as_str().unwrap();
    assert!(a_html.contains("focus-stmt"), "application focus must separate statement");
    assert!(a_html.contains("focus-sol"), "application focus must separate solution steps");
    assert!(a_html.contains("Étape 1 / 2"), "step progress indicator should appear");
    assert!(a_html.contains("focus-step-hidden"), "second step should start veiled");

    // Advance via ArrowRight keyboard shortcut
    let r_key = app.handle("event", &json!({ "action": "keydown", "data": { "key": "ArrowRight", "ctrl": false, "shift": false }, "now": 3500 }));
    let dlg_k = r_key["effects"].as_array().unwrap().iter().find(|e| e["type"] == "dialog").unwrap();
    assert!(dlg_k["html"].as_str().unwrap().contains("Étape 2 / 2"));

    // Toggle full view mode
    let r_tog = app.handle("event", &json!({ "action": "focus-toggle-mode", "data": {}, "now": 4000 }));
    let dlg_t = r_tog["effects"].as_array().unwrap().iter().find(|e| e["type"] == "dialog").unwrap();
    let t_html = dlg_t["html"].as_str().unwrap();
    assert!(t_html.contains("Étape par étape"), "full view should offer switching back to step-by-step");
    assert!(!t_html.contains("focus-step-hidden"), "full view must unblur all steps");
}

#[test]
fn examens_unboxed_clean_rows_and_filters() {
    let mut app = guest_app();
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math?tab=examens",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/manifest.json",
        "ok": true,
        "data": { "classes": [{ "id": "2eme-bac-sc-math", "title": "2ème Bac Sc Math" }] }
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/examen/index.json",
        "ok": true,
        "data": {
            "themes": [
                { "id": "analyse", "name": "Analyse" },
                { "id": "arithmetique", "name": "Arithmétique" },
                { "id": "algebre", "name": "Algèbre & Structures" }
            ],
            "themeDistribution": { "analyse": 2, "arithmetique": 1 },
            "examens": [
                { "title": "Session Normale 2024", "type": "national", "year": 2024, "session": "normale", "exerciseCount": 4, "path": "data/2eme-bac-sc-math/examen/nat_2024_normale.json" },
                { "title": "Session Rattrapage 2024", "type": "national", "year": 2024, "session": "rattrapage", "exerciseCount": 5, "path": "data/2eme-bac-sc-math/examen/nat_2024_rattrapage.json" }
            ]
        }
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/examen/nat_2024_normale.json",
        "ok": true,
        "data": {
            "exercises": [
                { "id": "ex1", "number": 1, "theme": "arithmetique", "difficulty": "moyen", "topic": "Arithmétique dans Z" },
                { "id": "ex2", "number": 2, "theme": "analyse", "topic": "Étude de fonctions" }
            ]
        }
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/examen/nat_2024_rattrapage.json",
        "ok": true,
        "data": {
            "exercises": [
                { "id": "ex1", "number": 1, "theme": "analyse", "topic": "Intégrales" }
            ]
        }
    }));
    let res = app.handle("fetch-result", &json!({
        "id": "data/classes/2eme-bac-sc-math.json",
        "ok": true,
        "data": { "title": "2ème Bac Sc Math", "chapters": [] }
    }));
    let html = res["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(html.contains(r#"class="flt-dock""#));
    // Trois vues : Sujets (annales par année), Thèmes, Simulations.
    assert!(!html.contains(r#"data-filter="year""#), "the Années view duplicated Sujets");
    assert!(html.contains(&format!(r#"{} data-filter="themes""#, data_action(Action::ExamFilter))));
    assert!(html.contains(&format!(r#"{} data-filter="simulations""#, data_action(Action::ExamFilter))));
    // Une ligne par année, ses sessions en pastilles directes (normale puis rattrapage).
    assert_eq!(html.matches(r#"class="idx-yr">2024</span>"#).count(), 1);
    let n = html.find(r#"class="sess-pill" data-sess="n""#).expect("normale pill");
    let r = html.find(r#"class="sess-pill" data-sess="r""#).expect("rattrapage pill");
    assert!(n < r, "normale before rattrapage");
    assert!(html.contains(">Session normale<") && html.contains(">Normale<"), "long and short labels");
    assert!(!html.contains(r#"class="it""#), "Examens must not render boxed .it cards");
    assert!(!html.contains(r#"class="tg "#), "Examens must not render .tg badge boxes");
    assert!(!html.contains(r#"type="search""#), "Examens must have zero search inputs");

    // Sujets sans dépli ; plus aucun filtre. Le dépli reste celui des thèmes et simulations.
    assert!(html.contains(r#"<li class="yr-row""#) && !html.contains(r#"data-acc="y-2024""#), "{html}");
    assert!(!html.contains("exam-subbar") && !html.contains("flt-chip"), "no filter chips on Examens");
    app.handle("event", &json!({ "action": "exam-filter", "data": { "filter": "simulations" }, "now": 1250 }));
    // Tout est replié par défaut : le premier clic déplie, le second replie.
    let open = app.handle("event", &json!({ "action": "exam-open", "data": { "key": "l-1" }, "now": 1300 }));
    let effs = open["effects"].as_array().unwrap();
    assert!(effs.iter().any(|e| e["type"] == "set-class" && e["selector"] == r#"#dash-panel .acc[data-acc="l-1"]"# && e["on"] == true), "{effs:?}");
    assert!(!effs.iter().any(|e| e["type"] == "patch"), "toggling an entry must not re-render");
    let close = app.handle("event", &json!({ "action": "exam-open", "data": { "key": "l-1" }, "now": 1350 }));
    assert!(close["effects"].as_array().unwrap().iter().any(|e| e["type"] == "set-class" && e["on"] == false));

    // Thèmes : un thème par entrée, ses exercices au dépli.
    let th_tab = app.handle("event", &json!({ "action": "exam-filter", "data": { "filter": "themes" }, "now": 1400 }));
    let th_html = th_tab["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#exam-results").unwrap()["html"].as_str().unwrap();
    assert!(th_html.contains(r#"data-acc="t-arithmetique""#));
    assert!(!th_html.contains(r#"data-acc="t-algebre""#), "0-count theme must be omitted once exams load");
    let start = th_html.find(r#"data-acc="t-arithmetique""#).unwrap();
    let arith = &th_html[start..];
    let arith = &arith[..arith.find(r#"<li class="acc"#).unwrap_or(arith.len())];
    // Une ligne par exercice du thème : ni titre ni barème, lien direct vers l'exercice.
    // Année, session au centre, difficulté en étoiles à droite ; le numéro reste lu par le lecteur d'écran.
    assert!(arith.contains(r#"<span class="thm-sess"><span class="sess" data-sess="n">Normale</span></span>"#), "{arith}");
    assert!(arith.contains(r#"<span class="idx-stars" title="Moyen" role="img" aria-label="Moyen">★★☆</span>"#), "{arith}");
    assert!(arith.contains("· Exercice 1 · Moyen") && !arith.contains(r#"class="idx-sub">Exercice"#), "{arith}");
    assert!(!arith.contains("Arithmétique dans Z"), "exercise title must not be listed");
    assert!(!arith.contains("Exercice 2"), "off-theme exercise must not be listed");
    assert!(!arith.contains("Rattrapage"));
    assert!(arith.contains("?theme=arithmetique&amp;ex=ex1") || arith.contains("?theme=arithmetique&ex=ex1"));

    // Simulations : composées d'exercices de bac (ici trop peu de sujets → message clair).
    let sim_filt = app.handle("event", &json!({ "action": "exam-filter", "data": { "filter": "simulations" }, "now": 2000 }));
    let sim_html = sim_filt["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#exam-results").unwrap()["html"].as_str().unwrap();
    assert!(sim_html.contains("simulation"), "{sim_html}");
}

#[test]
fn concours_school_tabs_filters_and_is_correct_grading() {
    let mut app = guest_app();
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math?tab=concours",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/manifest.json",
        "ok": true,
        "data": {
            "classes": [{ "id": "2eme-bac-sc-math", "title": "2ème Bac Sc Math" }],
            "concours": [
                { "id": "ensa", "name": "ENSA" },
                { "id": "ensam", "name": "ENSAM" },
                { "id": "medecine", "name": "Médecine" }
            ]
        }
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/concours/schools.json",
        "ok": true,
        "data": {
            "schools": [
                {
                    "id": "ensa", "name": "ENSA", "questionsPerExam": 30, "totalQuestions": 155, "timePerQuestion": 45,
                    "themes": [
                        { "id": "analyse", "name": "Analyse" },
                        { "id": "algebre", "name": "Algèbre & Géométrie" },
                        { "id": "probabilites", "name": "Probabilités" }
                    ],
                    "themeCounts": { "analyse": 72, "algebre": 54, "probabilites": 29 }
                },
                {
                    "id": "ensam", "name": "ENSAM", "questionsPerExam": 25, "totalQuestions": 64, "timePerQuestion": 50,
                    "themes": [
                        { "id": "analyse", "name": "Analyse" },
                        { "id": "algebre", "name": "Algèbre" }
                    ],
                    "themeCounts": { "analyse": 33, "algebre": 31 }
                },
                {
                    "id": "medecine", "name": "Faculté Médecine", "questionsPerExam": 20, "totalQuestions": 403, "timePerQuestion": 60,
                    "themes": [
                        { "id": "analyse", "name": "Analyse" },
                        { "id": "algebre", "name": "Algèbre" },
                        { "id": "complexes", "name": "Nombres complexes" },
                        { "id": "probabilites", "name": "Probabilités & Statistiques" }
                    ],
                    "themeCounts": { "analyse": 261, "algebre": 28, "complexes": 52, "probabilites": 45 }
                }
            ]
        }
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/concours/ensa/manifest.json",
        "ok": true,
        "data": {
            "id": "ensa",
            "name": "ENSA",
            "questionsPerExam": 30,
            "timePerQuestion": 45,
            "annales": [
                { "year": "2025", "path": "data/concours/ensa/ensa_2025.json", "questionsCount": 20 }
            ],
            "quizzes": [
                { "theme": "analyse", "title": "Analyse", "path": "data/concours/ensa/quiz/ensa_analyse_quiz.json", "questionsCount": 20 },
                { "theme": "algebre", "title": "Algèbre & Géométrie", "path": "data/concours/ensa/quiz/ensa_algebre_quiz.json", "questionsCount": 15 }
            ]
        }
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/concours/medecine/manifest.json",
        "ok": true,
        "data": {
            "id": "medecine",
            "name": "Faculté Médecine",
            "questionsPerExam": 20,
            "timePerQuestion": 60,
            "annales": [
                { "year": "2016 · Rabat", "path": "data/concours/medecine/med_rabat_2016.json", "questionsCount": 11 },
                { "year": "2015", "path": "data/concours/medecine/med_2015.json", "questionsCount": 0 }
            ],
            "quizzes": [
                { "theme": "analyse", "title": "Analyse", "path": "data/concours/medecine/quiz/med_analyse_quiz.json", "questionsCount": 13 },
                { "theme": "probabilites", "title": "Probabilités & Statistiques", "path": "data/concours/medecine/quiz/med_probabilites_quiz.json", "questionsCount": 10 }
            ]
        }
    }));
    let res = app.handle("fetch-result", &json!({
        "id": "data/classes/2eme-bac-sc-math.json",
        "ok": true,
        "data": { "title": "2ème Bac Sc Math", "chapters": [] }
    }));
    let html = res["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(html.contains(&format!(r#"class="cc-school-tab" {} data-school="ensa" aria-selected="true">ENSA</button>"#, data_action(Action::ConcSchool))));
    assert!(html.contains(&format!(r#"class="cc-school-tab" {} data-school="ensam" aria-selected="false">ENSAM</button>"#, data_action(Action::ConcSchool))));
    assert!(html.contains(&format!(r#"class="cc-school-tab" {} data-school="medecine" aria-selected="false">Médecine</button>"#, data_action(Action::ConcSchool))));
    assert!(html.contains(&format!(r#"{} data-kind="simulation""#, data_action(Action::ConcKind))));
    assert!(html.contains("Simulation complète"));
    assert!(html.contains("30 q."));
    assert!(html.contains(r#"<li class="yr-row yr-row--conc"><span class="yr-lbl">Annales</span>"#));
    assert!(html.contains(r#"title="20 questions">2025</a>"#), "annales as year chips");
    assert!(!html.contains(">Session 2025<"), "no repeated « Session » label");
    assert!(html.contains("29 q."), "Probabilités must keep its min(29, 30) count");
    assert!(html.contains("Algèbre &amp; Géométrie"));
    assert!(!html.contains(r#"class="it""#), "Concours must not render boxed .it cards");

    // Switch via segmented school button `data.school` payload to Médecine
    let med = app.handle("event", &json!({ "action": "conc-school", "data": { "school": "medecine" }, "now": 2000 }));
    let med_patch = med["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#conc-body").unwrap();
    let med_html = med_patch["html"].as_str().unwrap();
    assert!(med_html.contains("Simulation complète"));
    assert!(med_html.contains("20 q."));
    assert!(med_html.contains(r#"title="11 questions">2016 · Rabat</a>"#), "{med_html}");
    assert!(!med_html.contains("Session 2015"), "0-question annales must be filtered out");
    assert!(med_html.contains("Nombres complexes"));

    // Filter by kind "annales"
    let ann = app.handle("event", &json!({ "action": "conc-kind", "data": { "kind": "annales" }, "now": 2500 }));
    let ann_html = ann["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#conc-results").unwrap()["html"].as_str().unwrap();
    assert!(ann_html.contains(">2016 · Rabat<"));
    assert!(!ann_html.contains("Simulation complète"));
    assert!(!ann_html.contains("Nombres complexes"));

    // Filter by kind "simulation"
    let sim = app.handle("event", &json!({ "action": "conc-kind", "data": { "kind": "simulation" }, "now": 3000 }));
    let sim_html = sim["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#conc-results").unwrap()["html"].as_str().unwrap();
    assert!(sim_html.contains("Simulation complète"));
    assert!(!sim_html.contains("Rabat"));

    // Route::Concours parses explicit path & thematic bank routes
    let route = parse_route("#/eleve/2eme-bac-sc-math/concours/medecine?mode=simulation&path=data%2Fconcours%2Fmedecine%2Fmed_rabat_2016.json", false, None, false);
    assert_eq!(route, Route::Concours {
        class_id: "2eme-bac-sc-math".into(),
        school_id: "medecine".into(),
        mode: "simulation".into(),
        path: Some("data/concours/medecine/med_rabat_2016.json".into()),
        theme: None,
    });
    let _ = app.handle("hashchange", &json!({ "hash": "#/eleve/2eme-bac-sc-math/concours/medecine?mode=training&theme=complexes", "now": 3500 }));
    let r_ann = app.handle("fetch-result", &json!({
        "id": "data/concours/medecine/med_rabat_2016.json",
        "ok": true,
        "data": {
            "questions": [
                { "type": "mcq", "theme": "analyse", "prompt": "Lim", "options": ["0", "1"], "correctIndex": 0 },
                { "type": "mcq", "theme": "complexes", "prompt": "Module de $1+i$", "options": ["1", "$\\sqrt{2}$"], "correctIndex": 1 }
            ]
        }
    }));
    let q_mount = r_ann["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(q_mount.contains("Module de"), "Thematic Concours quiz must aggregate matching theme questions");
    assert!(!q_mount.contains("Lim"), "Non-matching theme questions must be excluded");

    let qdoc = json!({
        "questions": [{
            "type": "mcq",
            "prompt": "Test $1+1$",
            "options": [
                { "id": "a", "text": "$1$", "isCorrect": false },
                { "id": "b", "text": "$2$", "isCorrect": true }
            ]
        }]
    });
    let mut qs = QuizState::default();
    qs.init_from_doc_with_opts("2eme-bac-sc-math", "concours", &qdoc, true, "medecine", "simulation", Some("Médecine 2016"), Some(60), false);
    assert_eq!(qs.time_left, 60);
    assert_eq!(qs.title, "Médecine 2016");
    qs.selected_choice = Some(1);
    assert!(qs.evaluate_current(), "isCorrect option flag must grade accurately");
}

#[test]
fn sidebar_only_on_student_dashboard() {
    let mut app = guest_app();
    let has_sb_for = |app: &mut App, hash: &str| -> bool {
        let res = app.handle("hashchange", &json!({ "hash": hash, "now": 1000 }));
        res["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["type"] == "sync-shell")
            .unwrap()["hasSb"]
            .as_bool()
            .unwrap()
    };

    assert!(has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math"));
    assert!(has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math?tab=examens"));
    assert!(has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math?tab=concours"));
    assert!(!has_sb_for(&mut app, "#/eleve"));
    assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/cadre"));
    assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/revision/ch1/data/r.json"));
    assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/quiz/ch1/data/q.json"));
    assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/concours/ensa?mode=training"));
    assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/exercices/ch1"));
    assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/exercices/ch1?ex=data/e.json"));
    assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/examen/data/ex.json"));
}

#[test]
fn orientation_active_class_direct_and_patch_in_place() {
    let mut app = guest_app();
    let init_res = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let init_effs = init_res["effects"].as_array().unwrap();
    assert!(init_effs.iter().any(|e| e["type"] == "fetch" && e["id"] == "data/orientation/index.json"));
    assert!(init_effs.iter().any(|e| e["type"] == "fetch" && e["id"] == "data/orientation/2eme-bac-sc-math.json"));

    let _ = app.handle("event", &json!({ "action": "sb-orient", "data": {}, "now": 1100 }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/orientation/index.json",
        "ok": true,
        "data": {
            "classes": [
                { "id": "2eme-bac-sc-math", "short": "2e Bac SM", "label": "2ème Bac Sc. Math", "file": "data/orientation/2eme-bac-sc-math.json" }
            ],
            "methodTips": [{ "title": "Fiche", "text": "Synthèse." }],
            "orientationPaths": [{ "name": "CPGE", "badge": "Excellence", "desc": "MPSI", "req": "SM" }]
        }
    }));
    let hyd = app.handle("fetch-result", &json!({
        "id": "data/orientation/2eme-bac-sc-math.json",
        "ok": true,
        "data": {
            "classId": "2eme-bac-sc-math",
            "source": "MEN BIOF — Juin 2015",
            "pdfUrl": "public/assets/aistudio/recommandations_p_dagogiques_bac_biof_ccab4a64.pdf",
            "chapters": [
                {
                    "id": "limites",
                    "section": "Analyse",
                    "title": "Limites et continuité",
                    "pages": "p. 21-22",
                    "contents": ["Continuité en un point"],
                    "capacities": ["Utiliser le TVI"],
                    "recommendations": ["On admet le TVI."],
                    "horsProgramme": ["La notion de continuité uniforme est hors programme."]
                },
                {
                    "id": "arith",
                    "section": "Algèbre",
                    "title": "Arithmétique",
                    "pages": "p. 25",
                    "contents": ["Divisibilité dans Z"],
                    "capacities": ["Utiliser Bézout"],
                    "recommendations": ["Relier au PGCD."],
                    "horsProgramme": []
                }
            ]
        }
    }));
    let modal_body = hyd["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "modal").unwrap()["body"].as_str().unwrap();
    // Direct student-focused content: both chapters visible, no class picker, no search, no HP/PDF/domain chips/counts
    assert!(modal_body.contains("Limites et continuité"));
    assert!(modal_body.contains("Arithmétique"));
    assert!(modal_body.contains("Continuité en un point"));
    assert!(modal_body.contains(">Contenus</button>"));
    assert!(modal_body.contains(">Capacités</button>"));
    assert!(modal_body.contains(">Conseils</button>"));
    assert!(!modal_body.contains(" open>"), "all orientation chapters must be collapsed by default");
    assert!(!modal_body.contains("orient-class-sel"));
    assert!(!modal_body.contains("orient-search"));
    assert!(!modal_body.contains("orient-domains"));
    assert!(!modal_body.contains("Bulletin PDF"));
    assert!(!modal_body.contains("Hors programme"));
    assert!(!modal_body.contains("p. 21-22"));
    assert!(!modal_body.contains("pts</span>"));

    // Switch chapter 1 facet to Conseils -> patches #orient-ch-list-1 cleanly in place
    let rec = app.handle("event", &json!({ "action": "orient-mode", "data": { "ch": "1", "mode": "recommendations" }, "now": 1200 }));
    let rec_patch = rec["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "patch" && e["selector"] == "#orient-ch-list-1").unwrap()["html"].as_str().unwrap();
    assert!(rec_patch.contains("On admet le TVI."));
}

#[test]
fn les_problemes_se_rangent_par_theme_ou_par_niveau() {
    let app = guest_app();
    let doc = json!({
        "themes": [{ "id": "suites", "name": "Suites" }, { "id": "geo", "name": "Géométrie" }, { "id": "vide", "name": "Thème vide" }],
        "problemes": [
            { "title": "Problème ardu ?", "theme": "suites", "difficulty": "difficile", "path": "data/c/problemes/a.json" },
            { "title": "Problème simple ?", "theme": "suites", "difficulty": "facile", "path": "data/c/problemes/b.json" },
            { "title": "Problème plan ?", "theme": "geo", "difficulty": "facile", "path": "data/c/problemes/c.json" }
        ]
    });
    let store = &app.store;
    let st = crate::views::dashboard::DashboardState::default();
    let themes = crate::views::dashboard::DashboardState { prob_view: "themes".into(), ..Default::default() };
    let vue = |st: &_, d: &serde_json::Value| crate::views::dashboard::render_problems_view("c", Some(d), st, store);
    let h = vue(&st, &doc);
    let place = |x: &str| h.find(x).unwrap_or_else(|| panic!("absent : {x}"));
    assert!(place(">Sujets<") < place(">Thèmes<") && place(">Thèmes<") < place(">Niveaux<"));
    assert!(!h.contains("acc-hd") && h.matches("clean-it__t").count() == 3, "« Sujets » : tous les noms, sans dépli");
    let h = vue(&themes, &doc);
    assert!(h.contains(r#"data-acc="pt-suites""#) && h.contains(r#"data-acc="pt-geo""#) && !h.contains("Thème vide"));
    assert!(h.find("Problème simple").unwrap() < h.find("Problème ardu").unwrap(), "du plus simple au plus difficile");
    assert!(!h.contains(r#"class="acc open""#), "tout est replié au départ");
    let h = vue(&crate::views::dashboard::DashboardState { prob_view: "niveaux".into(), exam_open: "pn-1".into(), ..Default::default() }, &doc);
    assert!(h.contains(r#"class="acc open" data-acc="pn-1""#) && h.contains(r#"data-acc="pn-3""#) && !h.contains("pn-2"));
    assert!(h.contains(r#"<li class="acc-sub">Géométrie</li>"#));
    let un = json!({ "themes": [], "problemes": [doc["problemes"][0]] });
    assert!(!vue(&st, &un).contains("acc-hd"), "un seul thème : la liste seule");
}

#[test]
fn olympiads_smart_facet_filtering_without_search_bar() {
    let mut app = guest_app();
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/1ere-bac-sc-math?tab=olympiades",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/manifest.json",
        "ok": true,
        "data": { "classes": [{ "id": "1ere-bac-sc-math", "title": "1ère Bac Sc Math" }] }
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/1ere-bac-sc-math/olympiad/manifest.json",
        "ok": true,
        "data": {
            "items": [
                { "year": 2014, "title": "Olympiade Internationale de Mathématiques (IMO) 2014 — Sujet officiel", "badge": "International", "duration": 240, "exerciseCount": 2, "path": "data/1er-bac-sc-math/olympiad/2014.json" },
                { "year": 2015, "title": "Olympiade Mathématique Marocaine 2015 — Épreuve nationale", "badge": "National", "duration": 180, "exerciseCount": 2, "path": "data/1er-bac-sc-math/olympiad/2015.json" },
                { "year": 2024, "title": "Olympiade Internationale de Mathématiques (IMO) 2024 — Sujet officiel", "badge": "International", "duration": 240, "exerciseCount": 2, "path": "data/1er-bac-sc-math/olympiad/2024.json" },
                { "year": 2025, "title": "Olympiade Mathématique Marocaine 2025 — Épreuve nationale", "badge": "National", "duration": 180, "exerciseCount": 2, "path": "data/1er-bac-sc-math/olympiad/2025.json" }
            ]
        }
    }));
    let res = app.handle("fetch-result", &json!({
        "id": "data/classes/1ere-bac-sc-math.json",
        "ok": true,
        "data": { "title": "1ère Bac Sc Math", "chapters": [] }
    }));
    let html = res["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(!html.contains(r#"type="search""#), "Olympiades must have zero search inputs");
    assert!(html.contains("IMO · Internationale"), "IMO titles must be concise");
    assert!(html.contains("Olympiade Marocaine"), "Moroccan Olympiad titles must be concise");
    assert!(!html.contains("Sujet officiel"), "Verbose suffix must be stripped");
    assert!(html.find("2025").unwrap() < html.find("2014").unwrap(), "Default order must be newest first");

    // Filter to International -> dims 2015 & 2025 ticks and shows 2/4 reset
    let intl = app.handle("event", &json!({ "action": "oly-scope", "data": { "scope": "international" }, "now": 1200 }));
    let intl_html = intl["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#oly-view").unwrap()["html"].as_str().unwrap();
    assert!(intl_html.contains("2/4 · ×"));
    assert!(intl_html.contains(&format!(r#"class="flt-yr is-dim" {} data-year="2025" aria-pressed="false" disabled"#, data_action(Action::OlyYear))));
    assert!(intl_html.contains("IMO · Internationale"));
    assert!(!intl_html.contains("Olympiade Marocaine"));

    // Click year 2024 -> narrows to 1/4
    let y24 = app.handle("event", &json!({ "action": "oly-year", "data": { "year": "2024" }, "now": 1300 }));
    let y24_html = y24["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#oly-view").unwrap()["html"].as_str().unwrap();
    assert!(y24_html.contains("1/4 · ×"));
    assert!(y24_html.contains("2024.json"));
    assert!(!y24_html.contains("2014.json"));

    // Reset -> restores all 4 and flips chronological sort
    let rst = app.handle("event", &json!({ "action": "oly-reset", "data": {}, "now": 1400 }));
    let rst_html = rst["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#oly-view").unwrap()["html"].as_str().unwrap();
    assert!(rst_html.contains("Olympiade Marocaine"));
    assert!(rst_html.contains("IMO · Internationale"));

    let flip = app.handle("event", &json!({ "action": "oly-sort", "data": {}, "now": 1500 }));
    let flip_html = flip["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#oly-view").unwrap()["html"].as_str().unwrap();
    assert!(flip_html.contains("↑ Ancien"));
    let res_part = flip_html.split(r#"id="oly-results""#).nth(1).unwrap();
    assert!(res_part.find("2014.json").unwrap() < res_part.find("2025.json").unwrap());
}

#[test]
fn chapter_steps_show_activity_icon_or_padlock() {
    let mut app = guest_app();
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/manifest.json",
        "ok": true,
        "data": { "classes": [{ "id": "2eme-bac-sc-math", "title": "2e Bac SM" }] }
    }));
    let res = app.handle("fetch-result", &json!({
        "id": "data/classes/2eme-bac-sc-math.json",
        "ok": true,
        "data": {
            "title": "2e Bac SM",
            "chapters": [{
                "id": "limites",
                "title": "Limites et continuité",
                "revisions": [{ "path": "data/2eme-bac-sc-math/limites/revision.json" }],
                "quizzes": [{ "path": "data/2eme-bac-sc-math/limites/quiz.json" }],
                "exercises": [{ "path": "data/2eme-bac-sc-math/limites/ex1.json" }]
            }]
        }
    }));
    let html = res["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    // Fiche de cours ouverte -> si u + icône du livre (maquette) ; Quiz & Exercices fermés -> si l + cadenas
    assert!(html.contains(r#"<span class="si u" aria-hidden="true">"#));
    assert!(html.contains(r#"<span class="si l" aria-hidden="true">"#));
    assert!(html.contains("M10 5.7C8.3 4.6"), "Open revision step must use the book icon");
    assert!(!html.contains("M7.75 10V6.85a4.25 4.25 0 0 1 7.95-2.1"), "Open steps no longer show an open padlock");
    assert!(html.contains("M7.75 10V7a4.25 4.25 0 0 1 8.5 0v3"), "Locked step must use lock icon");
    assert!(!html.contains("M12 6.5C10.6 5 8.5 4.2"), "Old book-open icon must not appear on steps");
    assert!(!html.contains("M3 13h2.5l2 6.5L12 4h9"), "Old square-root icon must not appear on steps");
    assert!(!html.contains("M8.5 18.5h.01"), "Old calculator icon must not appear on steps");
}

#[cfg(feature = "admin")]
#[test]
fn admin_login_and_studio_preview() {
    let mut app = guest_app();
    let init_res = app.handle("init", &json!({
        "isAdmin": true,
        "rootPrefix": "../",
        "hash": "#/dashboard",
        "prefersDark": false,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    assert!(init_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "auth-check"));

    let submit = app.handle("event", &json!({
        "action": "admin-login",
        "data": { "pass": "test-server-secret" },
        "now": 2000
    }));
    assert!(!app.store.admin_authed);
    assert!(submit["effects"].as_array().unwrap().iter().any(|e| e["type"] == "auth-submit" && e["action"] == "login"));

    let verified = app.handle("auth-result", &json!({
        "ok": true,
        "mode": "env",
        "now": 2100
    }));
    assert!(app.store.admin_authed);
    let effs = verified["effects"].as_array().unwrap();
    let mount = effs.iter().find(|e| e["type"] == "mount").unwrap();
    let admin_html = mount["html"].as_str().unwrap();
    assert!(admin_html.contains("mx-logo--sb") && admin_html.contains(r#"<strong class="sb-brand-name">Admin</strong>"#));
    assert!(effs.iter().any(|e| e["type"] == "cloud-sync-pull"));
}

#[cfg(feature = "admin")]
#[test]
fn admin_login_handles_empty_passcode_and_server_lockout() {
    let mut app = guest_app();
    app.handle("init", &json!({
        "isAdmin": true,
        "rootPrefix": "/",
        "hash": "#/dashboard",
        "prefersDark": false,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    app.handle("auth-status", &json!({
        "mode": "exclusive",
        "claimed": true,
        "authenticated": false,
        "now": 1100
    }));

    // Empty passcode rejected locally before hitting server
    let empty = app.handle("event", &json!({
        "action": "admin-login",
        "data": { "pass": "   " },
        "now": 1200
    }));
    assert!(!empty["effects"].as_array().unwrap().iter().any(|e| e["type"] == "auth-submit"));
    let empty_html = empty["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(empty_html.contains("Saisissez votre code"));

    // Lockout feedback from server disables submit button
    let locked = app.handle("auth-result", &json!({
        "ok": false,
        "error": "Accès temporairement bloqué.",
        "remainingAttempts": 0,
        "retryAfterSec": 900,
        "now": 1300
    }));
    let locked_html = locked["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(locked_html.contains("Verrouillage actif"));
}

#[test]
fn dashboard_places_theme_toggle_next_to_changer() {
    let mut app = guest_app();
    app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math",
        "prefersDark": false,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let res = app.handle("fetch-result", &json!({
        "id": "data/classes/2eme-bac-sc-math.json",
        "ok": true,
        "data": { "id": "2eme-bac-sc-math", "title": "2e Bac Sc. Math", "chapters": [{ "id": "limites", "title": "Limites" }] },
        "now": 1100
    }));
    let html = res["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(html.contains(r#"class="hero-actions""#));
    assert!(html.contains("hero-theme-btn"));
    assert!(html.contains(&data_action(Action::ToggleTheme)));
    assert!(!html.contains(r#"class="hero-switch""#));
    assert!(!html.contains(&data_action(Action::ToggleLang)));
    // Titres sans deux-points (typographie française) ; « Bonjour » seul sans prénom.
    assert!(html.contains(">Bonjour") && !html.contains("Bonjour :"));
    assert!(html.contains(">Programme<") && !html.contains("Programme :"));
    // Tout est replié par défaut : le chapitre ne s'ouvre qu'au clic, et se referme au second.
    assert!(html.contains(r#"<li class="ch" data-ch-id="limites""#) && !html.contains(r#"class="ch open"#), "{html}");
    let tog = app.handle("event", &json!({ "action": "dash-toggle-chapter", "data": { "ch": "limites" }, "now": 1120 }));
    assert!(tog["effects"].as_array().unwrap().iter().any(|e| e["type"] == "set-class" && e["on"] == true && e["selector"] == r#".ch[data-ch-id="limites"]"#));
    let closed = app.handle("event", &json!({ "action": "dash-toggle-chapter", "data": { "ch": "limites" }, "now": 1130 }));
    assert!(closed["effects"].as_array().unwrap().iter().any(|e| e["type"] == "set-class" && e["on"] == false));
    for (result, expanded) in [(&tog, "true"), (&closed, "false")] {
        let effects = result["effects"].as_array().unwrap();
        assert!(effects.iter().any(|e| e["type"] == "set-attr" && e["attr"] == "aria-expanded" && e["value"] == expanded));
        assert!(!effects.iter().any(|e| matches!(e["type"].as_str(), Some("sync-shell" | "mount"))));
    }

    // Language & class switching happen through the Paramètres modal in session
    let os = app.handle("event", &json!({ "action": "open-settings", "data": {}, "now": 1150 }));
    let open_eff = os["effects"].as_array().unwrap().iter().find(|e| e["type"] == "open-settings").unwrap();
    assert_eq!(open_eff["currentClassId"], "2eme-bac-sc-math");
    let lang_res = app.handle("event", &json!({ "action": "set-lang", "value": "ar", "data": {}, "now": 1200 }));
    let ar_html = lang_res["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(ar_html.contains("مرحباً") && !ar_html.contains("مرحباً :"));
    assert!(ar_html.contains("البرنامج الدراسي") && !ar_html.contains("البرنامج الدراسي :"));
    // Redundant set-lang to the already-active language is a clean no-op
    let noop_lang = app.handle("event", &json!({ "action": "set-lang", "value": "ar", "data": {}, "now": 1210 }));
    assert!(noop_lang["effects"].as_array().unwrap().is_empty());
    // Live theme switch from Paramètres radios updates shell immediately
    let th_res = app.handle("event", &json!({ "action": "set-theme", "value": "dark", "data": {}, "now": 1220 }));
    assert!(th_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "sync-shell" && e["theme"] == "dark"));
    let cls_res = app.handle("event", &json!({ "action": "set-class", "value": "2eme-bac-sc-ex", "data": {}, "now": 1250 }));
    assert!(cls_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "set-hash" && e["hash"] == "#/2eme-bac-sc-ex"));
}

#[test]
fn config_chapter_unlock_immediately_unlocks_student_steps() {
    let mut st = Store::new();
    assert_eq!(st.unlock_state("2eme-bac-sc-math", "limites", "Limites"), (false, false));
    let _ = st.set_config_unlock_chapter("2eme-bac-sc-math", "limites");
    assert!(st.is_config_chapter_unlocked("2eme-bac-sc-math", "limites"));
    assert_eq!(st.unlock_state("2eme-bac-sc-math", "limites", "Limites"), (true, true));
}

#[test]
fn quiz_hint_and_retry_wrong_only_events() {
    let mut app = guest_app();
    app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math/quiz/limites/data/2eme-bac-sc-math/limites/quiz.json",
        "prefersDark": false,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/limites/quiz.json",
        "ok": true,
        "data": {
            "title": "Limites",
            "questions": [
                { "type": "input", "prompt": "Calculer $1/2$", "answer": "0.5", "hint": "Diviser 1 par 2" },
                { "type": "input", "prompt": "Calculer $-3+1$", "answer": "-2" }
            ]
        },
        "now": 1100
    }));
    // Hint toggle reveals inline hint
    let hres = app.handle("event", &json!({ "action": "quiz-hint", "data": {}, "now": 1200 }));
    let hhtml = hres["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(hhtml.contains("Diviser 1 par 2"));

    // Q1 right with French decimal / fraction equivalence
    app.handle("event", &json!({ "action": "quiz-input", "data": {}, "value": "\\frac{1}{2}", "now": 1300 }));
    app.handle("event", &json!({ "action": "quiz-submit", "data": {}, "now": 1400 }));
    assert_eq!(app.quiz_state.score, 1);
    app.handle("event", &json!({ "action": "quiz-next", "data": {}, "now": 1500 }));

    // Q2 wrong with sign error -> diagnostic hint. La saisie ouvre les trois boutons de certitude.
    let saisie = app.handle("event", &json!({ "action": "quiz-input", "data": {}, "value": "2", "now": 1600 }));
    assert!(saisie["effects"].as_array().unwrap().iter().any(|e| e["type"] == "set-attr" && e["selector"] == "#quiz-sur"));
    // Entrée ne choisit pas la certitude à la place de l'élève.
    let entree = app.handle("event", &json!({ "action": "keydown", "data": { "key": "Enter" }, "now": 1650 }));
    assert!(entree["effects"].as_array().unwrap().iter().any(|e| e["type"] == "focus" && e["selector"] == "#quiz-sur button"));
    assert!(!app.quiz_state.submitted);
    let sub = app.handle("event", &json!({ "action": "quiz-submit", "data": { "conf": "2" }, "now": 1700 }));
    assert_eq!(app.quiz_state.certitude, Some(2));
    let sub_html = sub["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
    assert!(sub_html.contains("Attention au signe"), "missing sign diagnostic: {sub_html}");
    app.handle("event", &json!({ "action": "quiz-next", "data": {}, "now": 1800 }));
    assert!(app.quiz_state.finished);
    // L'essai enregistré garde les certitudes : une réponse sûre et fausse.
    let essai = &app.store.quiz["2eme-bac-sc-math::limites"]["history"][0];
    assert_eq!(essai["cal"], json!([[0, 0], [0, 0], [0, 1]]), "{essai}");

    // Retry wrong only -> keeps only the missed question
    let retry = app.handle("event", &json!({ "action": "quiz-retry-wrong", "data": {}, "now": 1900 }));
    assert!(!app.quiz_state.finished);
    assert_eq!(app.quiz_state.questions.len(), 1);
    assert!(retry["effects"].as_array().unwrap().iter().any(|e| e["type"] == "timer" && e["active"] == true));
}

#[cfg(feature = "admin")]
#[test]
fn admin_full_audit_fetches_missing_classes_and_audits_overrides() {
    let mut app = guest_app();
    app.handle("init", &json!({
        "isAdmin": true,
        "rootPrefix": "../",
        "hash": "#/pilotage",
        "prefersDark": false,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    app.handle("auth-result", &json!({
        "ok": true,
        "mode": "claimed",
        "expiresAt": 14_401_000,
        "now": 1100
    }));
    app.handle("fetch-result", &json!({
        "id": "data/manifest.json",
        "ok": true,
        "data": { "classes": [{ "id": "tc-sc", "title": "Tronc Commun", "path": "data/classes/tc-sc.json" }] },
        "now": 1200
    }));
    // Simulate initial prefetch failure so admin-run-audit must actively retry fetching it
    app.handle("fetch-result", &json!({
        "id": "data/classes/tc-sc.json",
        "ok": false,
        "data": null,
        "now": 1220
    }));
    let _ = app.store.publish_override(
        "data/tc-sc/ordre/quiz.json",
        r#"{"title":"Bad","questions":[{"prompt":"$x + 1"}]}"#,
        "Bad",
        1250,
    );

    let run = app.handle("event", &json!({ "action": "admin-run-audit", "data": {}, "now": 1300 }));
    assert!(app.admin_state.audit_pending);
    assert!(run["effects"].as_array().unwrap().iter().any(|e| e["type"] == "fetch" && e["id"] == "data/classes/tc-sc.json"));

    let done = app.handle("fetch-result", &json!({
        "id": "data/classes/tc-sc.json",
        "ok": true,
        "data": { "id": "tc-sc", "title": "Tronc Commun", "chapters": [{ "id": "ordre", "title": "Ordre" }] },
        "now": 1400
    }));
    assert!(!app.admin_state.audit_pending);
    assert_eq!(app.admin_state.audit_reports.len(), 2);
    assert_eq!(app.admin_state.audit_reports[0]["chapters"].as_u64(), Some(1));
    assert_eq!(app.admin_state.audit_reports[1]["kind"].as_str(), Some("override"));
    assert_eq!(app.admin_state.audit_reports[1]["valid"].as_bool(), Some(false));
    assert_eq!(done["effects"].as_array().unwrap().iter().find(|e| e["type"] == "toast").is_some(), true);
}

#[cfg(feature = "admin")]
#[test]
fn admin_detects_source_drift_of_published_file_after_reload() {
    // Publication Studio persistée avant le rechargement, avec l'empreinte d'une ancienne version du fichier.
    let published = json!({
        "data/tc-sc/ordre/quiz/ordre_quiz.json": {
            "json": r#"{"title":"Quiz publié","questions":[]}"#,
            "title": "Quiz publié",
            "publishedAt": 500,
            "validated": true,
            "baseHash": "ancienne-empreinte"
        }
    });
    let mut app = guest_app();
    app.handle("init", &json!({
        "isAdmin": true,
        "rootPrefix": "../",
        "hash": "#/contenu",
        "prefersDark": false,
        "storage": { "mathplus:overrides": published.to_string() },
        "session": {},
        "now": 1000
    }));
    let auth = app.handle("auth-result", &json!({
        "ok": true,
        "mode": "claimed",
        "expiresAt": 14_401_000,
        "now": 1100
    }));
    // Le fichier déployé est chargé même si la publication le masque côté affichage.
    assert!(auth["effects"].as_array().unwrap().iter().any(|e| e["type"] == "fetch"
        && e["id"] == "data/tc-sc/ordre/quiz/ordre_quiz.json"
        && e["url"] == "../public/data/tc-sc/ordre/quiz/ordre_quiz.json"));
    assert_eq!(app.store.override_base_drift("data/tc-sc/ordre/quiz/ordre_quiz.json"), None);

    // Le fichier source a été modifié à la main puis redéployé : la dérive est signalée.
    app.handle("fetch-result", &json!({
        "id": "data/tc-sc/ordre/quiz/ordre_quiz.json",
        "ok": true,
        "data": { "title": "Quiz modifié dans le dossier", "questions": [] },
        "now": 1200
    }));
    assert_eq!(app.store.override_base_drift("data/tc-sc/ordre/quiz/ordre_quiz.json"), Some(true));
    // La publication reste le document servi.
    assert_eq!(app.get_doc("data/tc-sc/ordre/quiz/ordre_quiz.json").unwrap()["title"], "Quiz publié");
    assert!(app.render_route_html().contains("le fichier source déployé a changé"));

    // Pas de second chargement une fois la version déployée connue.
    let tab = app.handle("event", &json!({ "action": "admin-tab", "data": { "tab": "contenu" }, "now": 1300 }));
    assert!(!tab["effects"].as_array().unwrap().iter().any(|e| e["type"] == "fetch"
        && e["id"] == "data/tc-sc/ordre/quiz/ordre_quiz.json"));
}

#[test]
fn studio_publication_survives_a_new_deploy_of_the_json_files() {
    // Publication Studio d'un sujet d'examen et d'un exercice, reçue par la synchronisation.
    let published = json!({
        "data/tc-sc/examen/nat_2024.json": {
            "json": r#"{"id":"nat_2024","title":"Sujet corrigé dans le Studio"}"#,
            "title": "Correction",
            "publishedAt": 500,
            "validated": true
        },
        "data/tc-sc/ordre/exercises/ex_01.json": {
            "json": r#"{"id":"ex_01","title":"Exercice ajouté dans le Studio"}"#,
            "title": "Ajout",
            "publishedAt": 600,
            "validated": true
        }
    });
    let mut app = guest_app();
    app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve",
        "prefersDark": false,
        "storage": { "mathplus:overrides": published.to_string() },
        "session": {},
        "now": 1000
    }));
    // Nouveau commit / déploiement : les fichiers de l'app arrivent avec un autre contenu.
    for (id, title) in [
        ("data/tc-sc/examen/nat_2024.json", "Sujet du nouveau commit"),
        ("data/tc-sc/ordre/exercises/ex_01.json", "Exercice du nouveau commit"),
    ] {
        app.data_cache.insert(id.into(), json!({ "id": "x", "title": title }));
    }
    // Lecture directe (révision, quiz, exercice) : la publication prime.
    assert_eq!(app.get_doc("data/tc-sc/ordre/exercises/ex_01.json").unwrap()["title"], "Exercice ajouté dans le Studio");
    // Vues d'examens (listes, thèmes, simulations) : la publication prime aussi.
    let docs = app.effective_docs();
    assert_eq!(docs["data/tc-sc/examen/nat_2024.json"]["title"], "Sujet corrigé dans le Studio");
    assert_eq!(docs["data/tc-sc/ordre/exercises/ex_01.json"]["title"], "Exercice ajouté dans le Studio");
    drop(docs);
    // Le fichier déployé reste en mémoire (pour la détection de conflit), sans être servi.
    assert_eq!(app.data_cache["data/tc-sc/examen/nat_2024.json"]["title"], "Sujet du nouveau commit");
}

#[test]
fn direct_exercise_entry_skips_list_and_links_next_exercise() {
    let mut app = guest_app();
    app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math/exercices/limites",
        "prefersDark": false,
        "storage": {},
        "session": {},
        "now": 1000
    }));

    let man_res = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/limites/manifest.json",
        "ok": true,
        "data": {
            "title": "Limites",
            "exercises": [
                { "id": "ex1", "path": "data/2eme-bac-sc-math/limites/exercises/ex1.json" },
                { "id": "ex2", "path": "data/2eme-bac-sc-math/limites/exercises/ex2.json" }
            ]
        },
        "now": 1100
    }));
    let effs = man_res["effects"].as_array().unwrap();
    assert!(effs.iter().any(|e| e["type"] == "set-hash" && e["hash"] == "#/2eme-bac-sc-math/limites/exercices/1"), "l'adresse suit l'exercice ouvert");
    assert!(effs.iter().any(|e| e["type"] == "timer" && e["active"] == true));
    assert!(matches!(
        app.current_route,
        Route::ExerciseDetail { ref ex_path, .. } if ex_path == "data/2eme-bac-sc-math/limites/exercises/ex1.json"
    ));

    // Load ex1: the bar carries the ‹ › links that swipe and ← / → follow (host side).
    let r = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/limites/exercises/ex1.json",
        "ok": true,
        "data": { "id": "ex1", "context": "Test", "questions": [] },
        "now": 1200
    }));
    let html = r["effects"].as_array().unwrap().iter().filter_map(|e| e["html"].as_str()).collect::<String>();
    assert!(
        html.contains(r##"href="#/2eme-bac-sc-math/limites/exercices/2" aria-label="Suivant · Exercice 02" data-swipe="next""##),
        "next link for keyboard and swipe: {html}"
    );
}

#[test]
fn print_studio_opens_updates_options_and_emits_print_document() {
    let mut app = guest_app();
    app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math/exercices/limites?ex=data/2eme-bac-sc-math/limites/exercises/ex1.json",
        "prefersDark": false,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/limites/manifest.json",
        "ok": true,
        "data": {
            "title": "Limites et continuité",
            "exercises": [
                { "id": "ex1", "number": 1, "path": "data/2eme-bac-sc-math/limites/exercises/ex1.json" },
                { "id": "ex2", "number": 2, "path": "data/2eme-bac-sc-math/limites/exercises/ex2.json" }
            ]
        },
        "now": 1050
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/limites/exercises/ex1.json",
        "ok": true,
        "data": {
            "id": "ex1",
            "number": 1,
            "context": "Soit $f(x) = x^2$.",
            "questions": [
                {
                    "id": "q1",
                    "content": "Calculer $f(2)$.",
                    "hint": "Remplacer $x$ par $2$.",
                    "correction": "$f(2) = 4$."
                }
            ]
        },
        "now": 1100
    }));

    // Tick must NOT emit DOM patch #tm on ExerciseDetail
    let tick_res = app.handle("tick", &json!({ "now": 2100 }));
    let tick_effs = tick_res["effects"].as_array().unwrap();
    assert!(!tick_effs.iter().any(|e| e["selector"] == "#tm"));
    assert_eq!(app.exo_state.elapsed_sec, 1);

    // Open print studio
    let open_res = app.handle("event", &json!({ "action": "exo-print", "data": {}, "now": 2200 }));
    assert!(app.print_state.open);
    let open_effs = open_res["effects"].as_array().unwrap();
    let dlg_eff = open_effs.iter().find(|e| e["type"] == "dialog" && e["selector"] == "#print-dlg").unwrap();
    assert_eq!(dlg_eff["open"], true);
    let dlg_html = dlg_eff["html"].as_str().unwrap();
    assert!(dlg_html.contains(r#"<h2 class="st-print-modal__title">Imprimer</h2>"#));
    assert!(dlg_html.contains(r#"<span class="print-question-number">1.</span>"#));

    // Switch scope to "all" -> prefetches ex2 and refreshes dialog
    let scope_res = app.handle("event", &json!({
        "action": "print-opt",
        "data": { "opt": "scope", "val": "all" },
        "now": 2300
    }));
    let scope_effs = scope_res["effects"].as_array().unwrap();
    assert!(scope_effs.iter().any(|e| e["type"] == "fetch" && e["id"] == "data/2eme-bac-sc-math/limites/exercises/ex2.json"));

    // Un texte saisi ne refait que l'en-tête et le pied de page, et il est retenu.
    let text_res = app.handle("event", &json!({
        "action": "print-opt", "data": { "opt": "school" }, "value": "Lycée Ibn Sina", "now": 2310
    }));
    let text_effs = text_res["effects"].as_array().unwrap();
    assert!(!text_effs.iter().any(|e| e["type"] == "dialog"));
    assert!(text_effs.iter().any(|e| e["type"] == "patch" && e["selector"] == "#print-dlg .print-head"
        && e["html"].as_str().unwrap().contains("Lycée Ibn Sina")));
    let kept = text_effs.iter().find(|e| e["type"] == "storage-set" && e["key"] == KEY_PRINT).unwrap();
    let mut other = guest_app();
    other.handle("init", &json!({ "isAdmin": false, "hash": "", "storage": { KEY_PRINT: kept["value"] }, "session": {}, "now": 1 }));
    assert_eq!(other.print_state.school, "Lycée Ibn Sina");

    // Interrupteur, puis navigation : le navigateur mesure, le moteur décide de la page.
    let _ = app.handle("event", &json!({
        "action": "print-opt", "data": { "opt": "showPoints" }, "checked": false, "now": 2320
    }));
    assert!(!app.print_state.show_points);
    let nav = |app: &mut App, data: Value| {
        let r = app.handle("event", &json!({ "action": "print-nav", "data": data, "now": 2330 }));
        let e = r["effects"].as_array().unwrap().iter().find(|e| e["type"] == "print-page").unwrap().clone();
        (e["page"].as_u64().unwrap(), e["pages"].as_u64().unwrap())
    };
    assert_eq!(nav(&mut app, json!({ "to": "measure", "pages": 3 })), (1, 3));
    assert_eq!(nav(&mut app, json!({ "to": "next" })), (2, 3));
    assert_eq!(nav(&mut app, json!({ "to": "measure", "pages": 1 })), (1, 1));

    // Switch mode to full and confirm print -> emits print-document
    let _ = app.handle("event", &json!({
        "action": "print-opt",
        "data": { "opt": "mode", "val": "full" },
        "now": 2350
    }));
    let confirm_res = app.handle("event", &json!({ "action": "print-confirm", "data": {}, "now": 2400 }));
    assert!(!app.print_state.open);
    let confirm_effs = confirm_res["effects"].as_array().unwrap();
    let print_eff = confirm_effs.iter().find(|e| e["type"] == "print-document").unwrap();
    let doc_html = print_eff["html"].as_str().unwrap();
    assert!(doc_html.contains("print-surface"));
    assert!(doc_html.contains("Lycée Ibn Sina"));
    assert_eq!(print_eff["widthMm"], 178.0);
    assert!(doc_html.starts_with("<style>@page"), "le pied de page numéroté est confié à @page");
    assert!(!doc_html.contains("print-correction"), "no correction mode anymore");
}

#[test]
fn sidebar_contextual_tips_and_modal_states_sync() {
    let mut app = guest_app();
    let init = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-ex",
        "prefersDark": false,
        "viewportWidth": 1440,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let sh = init["effects"].as_array().unwrap().iter().rev().find(|e| e["type"] == "sync-shell").unwrap();
    assert_eq!(sh["sbHomeTip"], "2e Bac Sc. Ex. · Changer de classe");
    assert_eq!(sh["sbOrientTip"], "Orientation · 2e Bac Sc. Ex.");
    assert_eq!(sh["orientOpen"], false);
    assert_eq!(sh["helpOpen"], false);

    // Open Orientation -> orientOpen=true, helpOpen=false
    let r_or = app.handle("event", &json!({ "action": "sb-orient", "data": {}, "now": 1100 }));
    let sh_or = r_or["effects"].as_array().unwrap().iter().rev().find(|e| e["type"] == "sync-shell").unwrap();
    assert_eq!(sh_or["orientOpen"], true);
    assert_eq!(sh_or["helpOpen"], false);

    // Open Help -> helpOpen=true, orientOpen=false
    let r_hp = app.handle("event", &json!({ "action": "sb-help", "data": {}, "now": 1200 }));
    let sh_hp = r_hp["effects"].as_array().unwrap().iter().rev().find(|e| e["type"] == "sync-shell").unwrap();
    assert_eq!(sh_hp["orientOpen"], false);
    assert_eq!(sh_hp["helpOpen"], true);

    // Modal dismissed via Escape/backdrop (modal-closed) -> clears both
    let r_cl = app.handle("event", &json!({ "action": "modal-closed", "data": {}, "now": 1300 }));
    let sh_cl = r_cl["effects"].as_array().unwrap().iter().rev().find(|e| e["type"] == "sync-shell").unwrap();
    assert_eq!(sh_cl["orientOpen"], false);
    assert_eq!(sh_cl["helpOpen"], false);
}

#[test]
fn sidebar_collapse_button_and_resize_stay_in_sync() {
    let mut app = guest_app();
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-ex",
        "prefersDark": false,
        "viewportWidth": 1440,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    // Sidebar is collapsed by default
    assert!(app.is_sb_collapsed());

    // Explicit click on #sb-toggle expands and updates icon + labels
    let exp = app.handle("event", &json!({ "action": "sb-toggle", "data": {}, "now": 1100 }));
    assert!(!app.is_sb_collapsed());
    let sh_exp = exp["effects"].as_array().unwrap().iter().find(|e| e["type"] == "sync-shell").unwrap();
    assert_eq!(sh_exp["sbCollapsed"], false);
    assert_eq!(sh_exp["sbToggleLabel"], "Replier la barre latérale");
    assert_eq!(sh_exp["sbToggleTip"], "Replier (Ctrl+B)");
    assert!(sh_exp["sbToggleIcon"].as_str().unwrap().contains("<svg"));

    // Second click collapses in 1 click
    let col = app.handle("event", &json!({ "action": "sb-toggle", "data": {}, "now": 1200 }));
    assert!(app.is_sb_collapsed());
    let sh_col = col["effects"].as_array().unwrap().iter().find(|e| e["type"] == "sync-shell").unwrap();
    assert_eq!(sh_col["sbCollapsed"], true);
    assert_eq!(sh_col["sbToggleLabel"], "Déplier la barre latérale");
    assert_eq!(sh_col["sbToggleTip"], "Déplier (Ctrl+B)");
    assert_ne!(sh_col["sbToggleIcon"], sh_exp["sbToggleIcon"]);
}

#[cfg(feature = "admin")]
#[test]
fn admin_sidebar_toggle_updates_aria_and_icon_for_click_and_ctrl_b() {
    let mut app = App::new();
    app.is_admin = true;
    app.admin_state.auth_mode = "ready".into();

    // The admin sidebar starts collapsed; clicking expands it.
    assert!(app.admin_state.collapsed);
    let r1 = app.handle("event", &json!({ "action": "admin-toggle-sb", "data": {}, "now": 1000 }));
    assert!(!app.admin_state.collapsed);
    let e1 = r1["effects"].as_array().unwrap();
    assert!(e1.iter().any(|e| e["type"] == "set-class" && e["selector"] == "#adm-shell" && e["on"] == false));
    assert!(e1.iter().any(|e| e["type"] == "set-attr" && e["selector"] == "#adm-sb-toggle" && e["attr"] == "aria-expanded" && e["value"] == "true"));
    assert!(e1.iter().any(|e| e["type"] == "set-attr" && e["selector"] == "#adm-sb-toggle" && e["attr"] == "aria-label" && e["value"] == "Replier la barre latérale"));
    assert!(e1.iter().any(|e| e["type"] == "patch" && e["selector"] == "#adm-sb-toggle"));
    // Must NOT re-mount whole #app DOM
    assert!(!e1.iter().any(|e| e["type"] == "mount"));

    // Ctrl+B collapses again with updated ARIA & icon.
    let r2 = app.handle("event", &json!({ "action": "keydown", "data": { "key": "b", "ctrl": true, "shift": false }, "now": 1100 }));
    assert!(app.admin_state.collapsed);
    let e2 = r2["effects"].as_array().unwrap();
    assert!(e2.iter().any(|e| e["type"] == "set-class" && e["selector"] == "#adm-shell" && e["on"] == true));
    assert!(e2.iter().any(|e| e["type"] == "set-attr" && e["selector"] == "#adm-sb-toggle" && e["attr"] == "aria-expanded" && e["value"] == "false"));
    assert!(e2.iter().any(|e| e["type"] == "set-attr" && e["selector"] == "#adm-sb-toggle" && e["attr"] == "aria-label" && e["value"] == "Déplier la barre latérale"));
    assert!(e2.iter().any(|e| e["type"] == "patch" && e["selector"] == "#adm-sb-toggle"));
}

#[test]
fn revision_brain_tracks_blanks_blocks_scroll_and_resists_gaming() {
    let mut app = guest_app();
    let sheet_path = "data/2eme-bac-sc-ex/calcul-integral/revisions/fiche.json";
    let doc = json!({
        "header": { "title": "Calcul intégral" },
        "sections": [
            {
                "title": "Primitives",
                "blocks": [
                    { "type": "definition", "title": "Primitive", "content": "$F'(x) = \\blank{f(x)}$ et $\\blank{F+C}$." },
                    { "type": "application", "difficulty": 2, "content": "\\qst{Calculer $\\int_0^1 x\\,dx$.} On a $\\blank{\\frac{1}{2}}$ et $\\blank{1}$." }
                ]
            },
            {
                "title": "Propriétés",
                "blocks": [
                    { "type": "theorem", "title": "Linéarité", "content": "$\\int (af+bg) = a\\blank{\\int f} + b\\blank{\\int g}$." }
                ]
            }
        ]
    });
    let sh = json_engine::pedagogy::sheet_hash(sheet_path);

    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": format!("#/eleve/2eme-bac-sc-ex/revision/calcul-integral/{sheet_path}"),
        "prefersDark": false,
        "viewportWidth": 1440,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": sheet_path,
        "ok": true,
        "data": doc,
        "now": 1050
    }));

    // 1. Initial opening gives 3% (not 15%)
    assert_eq!(app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path)), 3);

    // 2. Whipping scroll to 100% without opening blocks or blanks is strongly capped
    let _ = app.handle("scroll", &json!({ "ratio": 1.0, "sections": [0, 1], "now": 1500 }));
    let after_scroll = app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path));
    assert!(after_scroll <= 25, "scroll alone gave too much: {after_scroll}");

    // 3. Bulk "Révéler les blancs" does NOT cheat the progression score
    let _ = app.handle("event", &json!({ "action": "rev-toggle-blanks", "data": {}, "now": 2000 }));
    assert_eq!(
        app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path)),
        after_scroll,
        "bulk reveal must not cheat progress"
    );
    // Turn bulk reveal off
    let _ = app.handle("event", &json!({ "action": "rev-toggle-blanks", "data": {}, "now": 2100 }));

    // 4. Opening a Socratic block & Focus mode increases progress
    let _ = app.handle("event", &json!({ "action": "rev-toggle-block", "data": { "blkIdx": "1" }, "now": 3000 }));
    let _ = app.handle("event", &json!({ "action": "focus-nav-block", "data": { "blkIdx": "2" }, "now": 4000 }));
    let after_blocks = app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path));
    assert!(after_blocks > after_scroll && after_blocks <= 36, "blocks alone should stay <= 36 with 0 blanks: {after_blocks}");

    // 5. Deliberately revealing fill-in-the-blanks visibly drives progress up
    let b1 = format!("b:{sh}:1:0");
    let b2 = format!("b:{sh}:1:1");
    let b3 = format!("b:{sh}:2:0");
    let b4 = format!("b:{sh}:2:1");
    let b5 = format!("b:{sh}:3:0");
    let b6 = format!("b:{sh}:3:1");

    let r_b1 = app.handle("event", &json!({ "action": "toggle-blank", "data": { "bid": b1, "revealed": "true" }, "now": 5500 }));
    let pct_b1 = app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path));
    assert!(pct_b1 > after_blocks, "revealing first blank must increase progress ({pct_b1} vs {after_blocks})");
    assert!(r_b1["effects"].as_array().unwrap().iter().any(|e| e["type"] == "patch" && e["selector"] == "#les-pct"));

    // Hiding a blank to self-test never regresses progress
    let _ = app.handle("event", &json!({ "action": "toggle-blank", "data": { "bid": b1, "revealed": "false" }, "now": 6500 }));
    assert_eq!(app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path)), pct_b1);

    // Working all remaining blanks + block 3 reaches 100% organically
    for (i, bid) in [b2, b3, b4, b5, b6].iter().enumerate() {
        let _ = app.handle("event", &json!({
            "action": "toggle-blank",
            "data": { "bid": bid.as_str(), "revealed": "true" },
            "now": 8000 + (i as u64) * 1200
        }));
    }
    // Active dwell ticks (10 seconds while visible)
    for t in 0..10 {
        let _ = app.handle("tick", &json!({ "visible": true, "now": 16000 + t * 1000 }));
    }
    let final_pct = app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path));
    assert_eq!(final_pct, 100, "full active recall + reading should reach 100% organically");
}

#[test]
fn revision_does_not_remount_on_cloud_sync_auth_storage_or_unrelated_fetch() {
    let mut app = guest_app();
    let sheet_path = "data/2eme-bac-sc-ex/calcul-integral/revisions/fiche.json";
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": format!("#/eleve/2eme-bac-sc-ex/revision/calcul-integral/{sheet_path}"),
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let sheet_doc = json!({
        "title": "Fiche Calcul intégral",
        "sections": [
            {
                "title": "Intégrale",
                "blocks": [
                    { "type": "definition", "title": "Déf", "question": "Quelle définition ?", "content": "Contenu $\\fill{F(b)-F(a)}$" }
                ]
            }
        ]
    });
    let _ = app.handle("fetch-result", &json!({
        "id": sheet_path,
        "ok": true,
        "data": sheet_doc,
        "now": 1100
    }));
    // User opens a question block
    let _ = app.handle("event", &json!({ "action": "rev-toggle-block", "data": { "blkIdx": "1" }, "now": 2000 }));

    // 1. Cloud sync echoes back revision progress (or merges remote progress) -> MUST NOT remount #app
    let cloud_res = app.handle("cloud-sync-apply", &json!({
        "student": {
            "progress-revision": {
                "2eme-bac-sc-ex::calcul-integral": {
                    "sheets": { (sheet_path): 40 },
                    "lastActiveAt": 3000
                }
            }
        },
        "manual": false,
        "now": 4800
    }));
    assert!(
        !cloud_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "mount"),
        "cloud-sync-apply must never remount an open revision sheet and collapse <details>"
    );

    // 2. Session vérifiée après coup, valable ou terminée -> MUST NOT remount #app
    app.handle("account-result", &json!({ "ok": true, "silent": true, "user": { "uid": "st-test-01" }, "now": 4900 }));
    let auth_res = app.handle("account-result", &json!({ "ok": false, "silent": true, "code": "session-expired", "now": 5000 }));
    assert!(
        !auth_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "mount"),
        "account-result must never remount an open revision sheet"
    );

    // 3. Cross-tab storage-sync -> MUST NOT remount #app
    let st_res = app.handle("storage-sync", &json!({
        "key": "mathplus:progress:revision",
        "value": "{}",
        "now": 5500
    }));
    assert!(
        !st_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "mount"),
        "storage-sync must never remount an open revision sheet"
    );

    // 4. Unrelated background fetch finishing -> MUST NOT remount #app
    let fetch_res = app.handle("fetch-result", &json!({
        "id": "data/manifest.json",
        "ok": true,
        "data": { "classes": [] },
        "now": 6000
    }));
    assert!(
        !fetch_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "mount"),
        "unrelated background fetch must never remount an already loaded revision sheet"
    );
}

#[test]
fn published_overrides_refresh_open_revision_quiz_and_exercise_live() {
    // 1. Open Revision sheet updates live when override arrives via cloud-sync-apply
    let mut app = guest_app();
    let rev_path = "data/2eme-bac-sc-math/fonctions-logarithmes/revisions/fiche.json";
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": format!("#/eleve/2eme-bac-sc-math/revision/fonctions-logarithmes/{rev_path}"),
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": rev_path,
        "ok": true,
        "data": { "header": { "title": "Ancien cours" }, "sections": [{ "title": "S1", "blocks": [{ "type": "text", "content": "Ancien texte" }] }] },
        "now": 1100
    }));
    let ov_rev = json!({
        "header": { "title": "Nouveau cours Studio" },
        "sections": [{ "title": "S1", "blocks": [{ "type": "text", "content": "Texte modifié par admin" }] }]
    }).to_string();
    let sync_rev = app.handle("cloud-sync-apply", &json!({
        "overrides": {
            (rev_path): { "json": ov_rev, "title": "Nouveau cours Studio", "publishedAt": 2000 }
        },
        "now": 2000
    }));
    let rev_html = sync_rev["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "mount")
        .expect("revision must remount when published override changes")["html"].as_str().unwrap();
    assert!(rev_html.contains("Nouveau cours Studio"));
    assert!(rev_html.contains("Texte modifié par admin"));

    // 2. Open Quiz reloads questions live when override arrives via storage-sync (BroadcastChannel)
    let q_path = "data/2eme-bac-sc-math/fonctions-logarithmes/quiz/q.json";
    let _ = app.handle("hashchange", &json!({
        "hash": format!("#/eleve/2eme-bac-sc-math/quiz/fonctions-logarithmes/{q_path}"),
        "now": 2100
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": q_path,
        "ok": true,
        "data": { "title": "Ancien Quiz", "questions": [{ "id": "q1", "type": "boolean", "prompt": "Ancien énoncé", "isTrue": true }] },
        "now": 2200
    }));
    let ov_map = json!({
        (q_path): {
            "json": json!({ "title": "Quiz Studio Live", "questions": [{ "id": "q1", "type": "boolean", "prompt": "Nouvel énoncé Studio", "isTrue": false }] }).to_string(),
            "title": "Quiz Studio Live",
            "publishedAt": 2300
        }
    }).to_string();
    let sync_qz = app.handle("storage-sync", &json!({
        "key": "mathplus:overrides",
        "value": ov_map,
        "now": 2300
    }));
    let qz_html = sync_qz["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "mount")
        .expect("quiz must reload and remount when published override changes")["html"].as_str().unwrap();
    assert!(qz_html.contains("Nouvel énoncé Studio"));

    // 3. Open Exercise updates live when override arrives via cloud-sync-apply
    let ex_path = "data/2eme-bac-sc-math/fonctions-logarithmes/exercises/ex_01.json";
    let _ = app.handle("hashchange", &json!({
        "hash": format!("#/eleve/2eme-bac-sc-math/exercices/fonctions-logarithmes?ex={}", crate::html::url_encode(ex_path)),
        "now": 2400
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": ex_path,
        "ok": true,
        "data": { "id": "ex-1", "topic": "Ancien Exo", "questions": [{ "id": "q1", "subQuestions": [{ "id": "a", "content": "Vieille sous-question" }] }] },
        "now": 2500
    }));
    let sync_ex = app.handle("cloud-sync-apply", &json!({
        "overrides": {
            (ex_path): {
                "json": json!({ "id": "ex-1", "topic": "Exo Studio Live", "questions": [{ "id": "q1", "subQuestions": [{ "id": "a", "content": "Sous-question modifiée Studio" }] }] }).to_string(),
                "title": "Exo Studio Live",
                "publishedAt": 2600
            }
        },
        "now": 2600
    }));
    let ex_html = sync_ex["effects"].as_array().unwrap().iter()
        .find(|e| e["type"] == "mount")
        .expect("exercise must remount when published override changes")["html"].as_str().unwrap();
    assert!(ex_html.contains("Sous-question modifiée Studio"));
}

#[cfg(feature = "admin")]
#[test]
fn admin_studio_editing_portfolio_pilotage_and_notifications_work_end_to_end() {
    let mut app = App::new();
    app.classes = vec![json!({ "id": "2eme-bac-sc-math", "title": "2e Bac SM" })];
    let _ = app.handle("init", &json!({
        "isAdmin": true,
        "rootPrefix": "/",
        "hash": "#/users",
        "prefersDark": false,
        "viewportWidth": 1280,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("auth-result", &json!({ "ok": true, "mode": "exclusive", "now": 1100 }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/classes/2eme-bac-sc-math.json",
        "ok": true,
        "data": {
            "id": "2eme-bac-sc-math",
            "chapters": [{ "id": "suites", "title": "Suites numériques", "revisions": [{ "path": "data/2eme-bac-sc-math/suites/rev.json", "title": "Cours" }] }]
        },
        "now": 1150
    }));

    // 1. Studio editing: preserve array on cela_permet_de, edit quiz option & exercise subQuestion, publish pushes immediately
    app.studio_state.open_doc("data/2eme-bac-sc-math/suites/rev.json", json!({
        "header": { "title": "Suites" },
        "sections": [{ "title": "S1", "blocks": [{ "type": "cela_permet_de", "content": ["A", "B"] }] }]
    }));
    let _ = app.handle("event", &json!({
        "action": "studio-rev-blk-content",
        "data": { "si": "0", "bi": "0" },
        "value": "Item 1\nItem 2\nItem 3",
        "now": 1200
    }));
    assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0]["content"], json!(["Item 1", "Item 2", "Item 3"]));

    app.studio_state.open_doc("data/2eme-bac-sc-math/suites/quiz.json", json!({
        "title": "Quiz Suites",
        "questions": [{ "id": "q1", "type": "mcq", "question": "Old", "options": [{ "id": "a", "text": "X", "isCorrect": true }, { "id": "b", "text": "Y", "isCorrect": false }] }]
    }));
    let _ = app.handle("event", &json!({ "action": "studio-quiz-prompt", "data": { "qi": "0" }, "value": "New Prompt", "now": 1210 }));
    let _ = app.handle("event", &json!({ "action": "studio-quiz-opt-text", "data": { "qi": "0", "oi": "1" }, "value": "Z", "now": 1220 }));
    let _ = app.handle("event", &json!({ "action": "studio-quiz-opt-correct", "data": { "qi": "0", "oi": "1" }, "now": 1230 }));
    let q0 = &app.studio_state.draft_doc.as_ref().unwrap()["questions"][0];
    assert_eq!(q0["prompt"], "New Prompt");
    assert!(q0.get("question").is_none());
    assert_eq!(q0["options"][1]["text"], "Z");
    assert_eq!(q0["options"][1]["isCorrect"], true);
    assert_eq!(q0["options"][0]["isCorrect"], false);

    app.studio_state.open_doc("data/2eme-bac-sc-math/suites/ex_01.json", json!({
        "id": "ex-1",
        "topic": "Suites",
        "questions": [{ "id": "q1", "content": "Q1", "subQuestions": [{ "id": "a", "content": "Old SQ" }] }]
    }));
    let _ = app.handle("event", &json!({ "action": "studio-exo-sq-content", "data": { "qi": "0", "sqi": "0" }, "value": "Updated SQ", "now": 1240 }));
    assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["questions"][0]["subQuestions"][0]["content"], "Updated SQ");

    let pub_res = app.handle("event", &json!({ "action": "studio-publish", "data": {}, "now": 1250 }));
    assert!(pub_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "cloud-push-now"));
    assert!(app.store.get_override("data/2eme-bac-sc-math/suites/ex_01.json").is_some());

    // 2. Portfolio modal open -> detail result -> switch tabs -> copy report
    let pf_open = app.handle("event", &json!({
        "action": "admin-open-portfolio",
        "data": { "student": "st-42", "class": "2eme-bac-sc-math" },
        "now": 1300
    }));
    assert!(pf_open["effects"].as_array().unwrap().iter().any(|e| e["type"] == "admin-fetch-student-detail" && e["studentId"] == "st-42"));
    let pf_res = app.handle("admin-student-detail-result", &json!({
        "studentId": "st-42",
        "ok": true,
        "found": true,
        "record": {
            "uid": "st-42",
            "displayName": "Adam El Mansouri",
            "profile": { "firstName": "Adam", "lastName": "El Mansouri", "classId": "2eme-bac-sc-math" },
            "progress-revision": { "2eme-bac-sc-math::suites": { "sheets": { "data/2eme-bac-sc-math/suites/rev.json": 85 } } },
            "progress-quiz": { "2eme-bac-sc-math::suites": { "history": [{ "at": 1200, "score": 9, "total": 10, "pct": 90, "durationSec": 180 }] } },
            "progress-exercises": {},
            "progress-core": { "masteredSkills": { "2eme-bac-sc-math": ["sk1"] } }
        },
        "now": 1350
    }));
    let pf_modal = pf_res["effects"].as_array().unwrap().iter().find(|e| e["type"] == "modal").unwrap();
    assert_eq!(pf_modal["portfolio"], true);
    assert!(pf_modal["body"].as_str().unwrap().contains("Suites numériques"));

    let pf_diag = app.handle("event", &json!({ "action": "admin-pf-tab", "data": { "tab": "diagnostic" }, "now": 1360 }));
    assert!(pf_diag["effects"].as_array().unwrap().iter().find(|e| e["type"] == "modal").unwrap()["body"].as_str().unwrap().contains("Par rapport à la classe"));

    let pf_copy = app.handle("event", &json!({ "action": "admin-pf-copy-report", "data": {}, "now": 1370 }));
    assert!(pf_copy["effects"].as_array().unwrap().iter().any(|e| e["type"] == "copy-text" && e["text"].as_str().unwrap().contains("Adam El Mansouri")));

    // 3. Notifications send + history persistence
    let n_res = app.handle("event", &json!({
        "action": "admin-send-notif",
        "data": { "title": "Devoir", "body": "Préparez les suites", "classId": "2eme-bac-sc-math", "priority": "high" },
        "now": 1400
    }));
    assert!(n_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "cloud-push-now"));
    assert_eq!(app.store.announcement_history().len(), 1);
}

#[cfg(feature = "admin")]
#[test]
fn studio_revision_crud_media_editor_format_and_batch_import() {
    let mut app = App::new();
    app.is_admin = true;
    app.root_prefix = "../".into();
    app.admin_state.auth_mode = "ready".into();
    app.studio_state.class_id = "2eme-bac-sc-math".into();
    app.current_route = Route::Admin { tab: "studio".into(), query: BTreeMap::new() };
    app.data_cache.insert(
        "data/2eme-bac-sc-math/manifest.json".into(),
        json!({
            "classId": "2eme-bac-sc-math",
            "chapters": [
                {
                    "id": "suites",
                    "title": "Suites numériques",
                    "revisionPath": "data/2eme-bac-sc-math/suites/rev.json",
                    "quizPath": "data/2eme-bac-sc-math/suites/quiz.json"
                }
            ]
        }),
    );
    app.data_cache.insert(
        "data/2eme-bac-sc-math/suites/manifest.json".into(),
        json!({ "exercises": [] }),
    );

    // 1. Open Revision, add a block, move it up, undo, redo
    app.studio_state.open_doc("data/2eme-bac-sc-math/suites/rev.json", json!({
        "title": "Révision Suites",
        "sections": [{
            "title": "Définitions",
            "blocks": [
                { "type": "definition", "title": "Suite", "content": "Une suite réelle." }
            ]
        }]
    }));
    app.studio_state.add_block_type = "theorem".into();
    let _ = app.handle("event", &json!({ "action": "studio-rev-blk-add", "data": { "si": "0" }, "now": 2000 }));
    assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"].as_array().unwrap().len(), 2);
    assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][1]["type"], "theorem");

    let _ = app.handle("event", &json!({ "action": "studio-rev-blk-move", "data": { "si": "0", "bi": "1", "dir": "-1" }, "now": 2010 }));
    assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0]["type"], "theorem");

    // Undo brings definition back to index 0
    let _ = app.handle("event", &json!({ "action": "studio-undo", "data": {}, "now": 2020 }));
    assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0]["type"], "definition");
    // Redo restores move
    let _ = app.handle("event", &json!({ "action": "studio-redo", "data": {}, "now": 2030 }));
    assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0]["type"], "theorem");

    // 2. Contextual block Media Editor: open -> upload cloud image -> edit caption -> save -> live preview renders /api/media
    let open_m = app.handle("event", &json!({ "action": "studio-open-media-editor", "data": { "kind": "rev-block", "si": "0", "bi": "0" }, "now": 2040 }));
    assert!(open_m["effects"].as_array().unwrap().iter().any(|e| e["type"] == "modal" && e["open"] == true));

    let up_res = app.handle("media-uploaded", &json!({
        "ok": true,
        "target": { "mode": "block-editor" },
        "items": [{ "url": "/api/media?id=deadbeef-courbe.png", "name": "courbe.png", "width": 640, "height": 420 }],
        "now": 2050
    }));
    assert_eq!(app.studio_state.media_draft.len(), 1);
    assert!(up_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "modal" && e["body"].as_str().unwrap().contains("/api/media?id=deadbeef-courbe.png")));

    let _ = app.handle("event", &json!({ "action": "studio-blk-media-field", "data": { "mi": "0", "f": "caption" }, "value": "Courbe représentative", "now": 2060 }));
    let save_m = app.handle("event", &json!({ "action": "studio-blk-media-save", "data": {}, "now": 2070 }));
    let saved_blk = &app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0];
    assert_eq!(saved_blk["media"]["src"], "/api/media?id=deadbeef-courbe.png");
    assert_eq!(saved_blk["media"]["caption"], "Courbe représentative");
    // Live preview must render the attached image with /api/media src and caption
    let pv_html = save_m["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e.get("html").and_then(Value::as_str))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(pv_html.contains("/api/media?id=deadbeef-courbe.png"));
    assert!(pv_html.contains("Courbe représentative"));

    // 2 bis. Une figure TikZ s'ajoute aux médias : dessinée dans la vignette, modifiable dans l'atelier, écrite telle quelle.
    let _ = app.handle("event", &json!({ "action": "studio-open-media-editor", "data": { "kind": "rev-block", "si": "0", "bi": "0" }, "now": 2071 }));
    let code = "%! vue 0:4 0:2\n\\draw (0,0) -- (1,1);";
    let val = json!({ "src": null, "code": code, "alt": "Un segment", "aspect": 2, "recit": null }).to_string();
    let pose = app.handle("event", &json!({ "action": "studio-blk-media-tikz", "data": { "mi": "", "val": val }, "value": "", "now": 2072 }));
    let body = pose["effects"].as_array().unwrap().iter().find_map(|e| e["body"].as_str()).unwrap().to_string();
    assert!(body.contains(r#"class="st-mini""#) && body.contains(r#"data-kind="tikz""#) && body.contains("data-atelier=\"modifie\" data-sortie=\"media\" data-mi=\"1\""), "{body}");
    assert!(body.contains(r#"id="st-tikz-media""#) && body.contains(".tikz,.tex"), "{body}");
    let _ = app.handle("event", &json!({ "action": "studio-blk-media-save", "data": {}, "now": 2073 }));
    let media = app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0]["media"].clone();
    assert_eq!(media["src"], "/api/media?id=deadbeef-courbe.png");
    assert_eq!((&media["additionalImages"][0]["code"], &media["additionalImages"][0]["aspect"]), (&json!(code), &json!(2)));
    // La figure remplace l'image : son fichier et ses mesures partent, la place choisie reste.
    let _ = app.handle("event", &json!({ "action": "studio-open-media-editor", "data": { "kind": "rev-block", "si": "0", "bi": "0" }, "now": 2074 }));
    let val = json!({ "src": "data/c/ch/figures/a.tikz", "code": null, "alt": "A", "recit": true }).to_string();
    let _ = app.handle("event", &json!({ "action": "studio-blk-media-tikz", "data": { "mi": "0", "val": val }, "value": "", "now": 2075 }));
    let m = &app.studio_state.media_draft[0];
    assert_eq!((m["src"].as_str(), m["recit"].as_bool(), m["position"].as_str()), (Some("data/c/ch/figures/a.tikz"), Some(true), Some("bottom")));
    assert!(m.get("naturalWidth").is_none() && m.get("autoFit").is_none());

    // 3. Fixed studio-format uses `formatted` key without blanking raw_json
    let _ = app.handle("event", &json!({ "action": "studio-json-input", "data": {}, "value": r#"{"title":"Test","sections":[]}"#, "now": 2075 }));
    let _ = app.handle("event", &json!({ "action": "studio-format", "data": {}, "now": 2080 }));
    assert!(app.studio_state.raw_json.contains("\n"));
    assert!(app.studio_state.raw_json.contains("\"title\": \"Test\""));

    // 4. Chapter Resource Manager + Batch JSON Import (paste array with 1 exercise + 1 quiz)
    let _ = app.handle("event", &json!({ "action": "studio-open-res-manager", "data": { "ch": "suites" }, "now": 2090 }));
    let batch_json = serde_json::to_string(&json!([
        {
            "topic": "Limites de suites",
            "difficulty": "Moyen",
            "questions": [{ "id": "q1", "content": "Calculer $\\lim u_n$." }]
        },
        {
            "title": "Quiz Limites",
            "questions": [{
                "id": "q1",
                "type": "boolean",
                "prompt": "Toute suite croissante est bornée.",
                "isTrue": false
            }]
        }
    ])).unwrap();
    let _ = app.handle("event", &json!({ "action": "studio-import-paste-input", "data": {}, "value": batch_json, "now": 2100 }));
    let _ = app.handle("event", &json!({ "action": "studio-import-analyze", "data": {}, "now": 2110 }));
    assert_eq!(app.studio_state.import_entries.len(), 2);
    assert_eq!(app.studio_state.import_entries[0]["kind"], "exercise");
    assert_eq!(app.studio_state.import_entries[1]["kind"], "quiz");

    let commit_res = app.handle("event", &json!({ "action": "studio-import-commit", "data": {}, "now": 2120 }));
    assert!(commit_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "cloud-push-now"));
    // Exercise manifest now has 1 imported exercise, and chapter manifest now has quizCount = 1
    let ex_man = app.get_doc("data/2eme-bac-sc-math/suites/manifest.json").unwrap();
    assert_eq!(ex_man["exercises"].as_array().unwrap().len(), 1);
}

#[cfg(feature = "admin")]
#[test]
fn frontend_ui_never_exposes_rust_or_webassembly_mentions() {
    let mut app = App::new();
    app.is_admin = true;
    app.root_prefix = "../".into();
    app.admin_state.auth_mode = "ready".into();
    app.studio_state.class_id = "2eme-bac-sc-math".into();
    app.data_cache.insert(
        "data/2eme-bac-sc-math/manifest.json".into(),
        json!({
            "classId": "2eme-bac-sc-math",
            "chapters": [{ "id": "suites", "title": "Suites", "revisionPath": "data/2eme-bac-sc-math/suites/rev.json" }]
        }),
    );
    app.studio_state.open_doc("data/2eme-bac-sc-math/suites/rev.json", json!({
        "title": "Révision Suites",
        "sections": [{ "title": "Intro", "blocks": [{ "type": "text", "content": "Cours." }] }]
    }));

    for tab in ["dashboard", "contenu", "studio", "animations", "pilotage", "users", "notifications", "journal"] {
        app.current_route = Route::Admin { tab: tab.into(), query: BTreeMap::new() };
        let mut effs = Vec::new();
        app.render_current_route(&mut effs, "none");
        let combined: String = effs
            .iter()
            .filter_map(|e| e.get("html").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n")
            .to_lowercase();
        assert!(!combined.contains("rust"), "tab {tab} exposed 'rust' in rendered HTML");
        assert!(!combined.contains("wasm"), "tab {tab} exposed 'wasm' in rendered HTML");
        assert!(!combined.contains("webassembly"), "tab {tab} exposed 'webassembly' in rendered HTML");
    }
}

#[test]
fn eval_save_reports_hint_usage_for_admin_portfolio() {
    let mut app = guest_app();
    app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math/exercices/limites?ex=data/2eme-bac-sc-math/limites/exercises/ex1.json",
        "prefersDark": false,
        "storage": {},
        "session": {},
        "now": 1000
    }));
    let _ = app.handle("fetch-result", &json!({
        "id": "data/2eme-bac-sc-math/limites/exercises/ex1.json",
        "ok": true,
        "data": { "id": "ex1", "number": 1, "questions": [
            { "id": "q1", "content": "Calculer $f(2)$.", "hint": "Remplacer." },
            { "id": "q2", "content": "Calculer $f(3)$.", "hint": "Idem." }
        ]},
        "now": 1100
    }));
    // Ouvre puis referme le même indice : il compte une fois ; un indice d'une
    // autre épreuve (préfixe différent) ne compte pas.
    for target in ["ex0-p0-q0-hint", "ex0-p0-q0-hint", "exam-3-p0-q0-hint"] {
        app.handle("event", &json!({ "action": "exo-toggle-hint", "data": { "target": target }, "now": 1200 }));
    }
    // Ouvrir un indice ne redessine pas la page : deux attributs changent.
    let out = app.handle("event", &json!({ "action": "exo-toggle-hint", "data": { "target": "ex0-p0-q0-hint" }, "now": 1250 }));
    let effs = out["effects"].as_array().unwrap();
    assert!(effs.iter().all(|e| e["type"] != "mount"), "{out}");
    assert_eq!(effs.iter().filter(|e| e["type"] == "set-attr").count(), 2, "{out}");
    app.handle("event", &json!({ "action": "eval-save", "data": { "lv": "medium" }, "now": 1300 }));
    let rec = &app.store.exercises["2eme-bac-sc-math::limites"]["exercises"]["ex1"];
    assert_eq!(rec["evaluated"], "medium");
    assert_eq!(rec["hintsUsed"], 1, "{rec}");
    assert_eq!(rec["hintsAll"], false);

    // Nouvelle feuille : le compteur repart de zéro.
    app.handle("event", &json!({ "action": "exo-toggle-all-hints", "data": {}, "now": 1400 }));
    assert!(app.exo_state.hints_all_used);
    app.handle("hashchange", &json!({ "hash": "#/eleve/2eme-bac-sc-math/exercices/limites?ex=data/2eme-bac-sc-math/limites/exercises/ex2.json", "now": 1500 }));
    assert!(app.exo_state.hints_seen.is_empty() && !app.exo_state.hints_all_used);
}

#[test]
fn nudge_plan_turns_progress_into_dated_study_reminders() {
    let day: u64 = 86_400_000;
    let now: u64 = 1_780_000_000_000;
    let mut app = guest_app();
    let _ = app.handle("init", &json!({
        "isAdmin": false,
        "rootPrefix": "",
        "hash": "#/eleve/2eme-bac-sc-math",
        "prefersDark": false,
        "viewportWidth": 390,
        "storage": {
            "mathplus:profile": r#"{"classId":"2eme-bac-sc-math","loginSkipped":true,"lang":"fr"}"#
        },
        "session": {},
        "now": now
    }));
    // Programme pas encore chargé : aucun plan (la page garde le précédent).
    let none = app.handle("nudge-plan", &json!({ "now": now, "month": 11, "day": 3 }));
    assert!(none["plan"].is_null());

    let _ = app.handle("fetch-result", &json!({
        "id": "data/classes/2eme-bac-sc-math.json",
        "ok": true,
        "data": { "chapters": [
            { "id": "limites", "title": "Limites et continuité",
              "revisions": [{ "path": "data/2eme-bac-sc-math/limites/rev.json" }],
              "quizzes": [{ "path": "data/2eme-bac-sc-math/limites/quiz.json" }] },
            { "id": "derivation", "title": "Dérivation",
              "revisions": [{ "path": "data/2eme-bac-sc-math/derivation/rev.json" }] }
        ] },
        "now": now
    }));
    let _ = app.store.set_revision_pct("2eme-bac-sc-math", "limites", "data/2eme-bac-sc-math/limites/rev.json", 45, now - day);
    let res = app.handle("nudge-plan", &json!({ "now": now, "month": 5, "day": 2 }));
    let plan = &res["plan"];
    assert_eq!(plan["lastStudyAt"].as_u64().unwrap(), now - day);
    let cands = plan["candidates"].as_array().unwrap();
    let sheet = cands.iter().find(|c| c["kind"] == "sheet").expect("fiche en cours");
    assert!(sheet["body"].as_str().unwrap().contains("45 %"));
    assert_eq!(sheet["url"], "#/2eme-bac-sc-math/limites/fiche");
    assert!(cands.iter().any(|c| c["kind"] == "next" && c["title"].as_str().unwrap().contains("Dérivation")));
    assert!(cands.iter().any(|c| c["kind"] == "exam"), "saison du bac : annales proposées");
    assert!(cands.iter().any(|c| c["kind"] == "comeback"));
}

#[test]
fn view_state_survives_a_silent_update() {
    let init = |resume: Value| {
        let mut app = App::new();
        app.handle("init", &json!({
            "hash": "#/eleve/2eme-bac-sc-ex",
            "storage": { "mathplus:profile": "{\"classId\":\"2eme-bac-sc-ex\",\"lang\":\"fr\"}" },
            "session": {},
            "resume": resume,
            "now": 1000
        }));
        app
    };
    let mut old = init(Value::Null);
    old.dash_state.open_chapter_id = Some("continuite".into());
    old.dash_state.oly_asc = true;
    let view = old.handle("view-state", &json!({}))["view"].clone();
    assert_eq!(init(view).dash_state, old.dash_state);

    // Version précédente : champs inconnus ignorés, champs manquants à leur défaut.
    let partial = init(json!({ "open_chapter_id": "suites", "disparu": 1 }));
    assert_eq!(partial.dash_state.open_chapter_id.as_deref(), Some("suites"));
    assert!(!partial.dash_state.oly_asc);
    // État illisible : démarrage normal.
    assert_eq!(init(json!("?")).dash_state, init(Value::Null).dash_state);
}

#[test]
fn une_lecon_animee_tient_lieu_de_cours_dans_un_chapitre_sans_fiche() {
    const LECON: &str = "data/2eme-bac-sc-ex/complexes/animations/nombres-complexes.json";
    let ouvre = |revisions: Value| {
        let mut app = App::new();
        app.handle("init", &json!({
            "hash": "#/eleve/2eme-bac-sc-ex",
            "storage": { "mathplus:profile": r#"{"classId":"2eme-bac-sc-ex","loginSkipped":true,"lang":"fr"}"# },
            "session": {}, "now": 1000
        }));
        app.handle("fetch-result", &json!({ "id": "data/classes/2eme-bac-sc-ex.json", "ok": true, "now": 1001, "data": { "chapters": [{
            "id": "complexes", "title": "Les nombres complexes", "hasExercises": false, "revisions": revisions,
            "animations": [{ "id": "nombres-complexes", "title": "Les nombres complexes", "path": LECON, "duree": 484, "questionsCount": 24 }],
            "quizzes": [{ "id": "q", "path": "data/2eme-bac-sc-ex/complexes/quiz/complexes_quiz.json" }]
        }] } }));
        app
    };
    let avance = |app: &mut App, pct: u64| {
        app.handle("hashchange", &json!({ "hash": format!("#/eleve/2eme-bac-sc-ex/animation/complexes/{LECON}"), "now": 2000 }));
        app.handle("event", &json!({ "action": "lesson-progress", "data": { "path": format!("/public/{LECON}?v=1"), "pct": pct }, "now": 2001 }));
    };
    let pct = |app: &App| app.store.revision_pct("2eme-bac-sc-ex", "complexes", None);

    // Sans fiche : la leçon est l'étape conseillée, et son avancée ouvre le quiz comme le ferait une lecture.
    let mut app = ouvre(json!([]));
    avance(&mut app, 0);
    assert_eq!((pct(&app), app.store.unlock_state("2eme-bac-sc-ex", "complexes", "").0), (3, false), "ouvrir la leçon ne suffit pas");
    avance(&mut app, 13);
    assert_eq!((pct(&app), app.store.unlock_state("2eme-bac-sc-ex", "complexes", "").0), (13, true));
    avance(&mut app, 4);
    assert_eq!(pct(&app), 13, "recommencer ne fait rien perdre");
    let html = app.handle("hashchange", &json!({ "hash": "#/eleve/2eme-bac-sc-ex", "now": 3000 })).to_string();
    assert!(html.contains("Leçon animée") && html.contains("En cours · 13"), "la ligne montre l'avancée");
    assert!(!html.contains("Fiche de cours"));
    let plan = app.handle("nudge-plan", &json!({ "now": 4000, "month": 11, "day": 3 })).to_string();
    assert!(plan.contains("#/2eme-bac-sc-ex/complexes/lecon") && !plan.contains("complexes/fiche"), "{plan}");

    // À côté d'une fiche, une animation reste un plus.
    let mut app = ouvre(json!([{ "id": "r", "path": "data/2eme-bac-sc-ex/complexes/revisions/f.json" }]));
    avance(&mut app, 60);
    assert_eq!(pct(&app), 0);
    let html = app.handle("hashchange", &json!({ "hash": "#/eleve/2eme-bac-sc-ex", "now": 3000 })).to_string();
    assert!(html.contains("Fiche de cours") && !html.contains("Leçon animée"));
}

/// Élève déjà passé par l'écran d'entrée, qui ouvre directement `hash`.
fn eleve_sur(hash: &str) -> (App, Value) {
    let mut app = App::new();
    let out = app.handle("init", &json!({
        "hash": hash,
        "storage": { "mathplus:profile": r#"{"classId":"c","loginSkipped":true,"lang":"fr"}"#, "mathplus:account": r#"{"id":"u1","firstName":"A"}"# },
        "session": {}, "now": 1000
    }));
    (app, out)
}

fn recoit(app: &mut App, id: &str, data: Value) -> Value {
    app.handle("fetch-result", &json!({ "id": id, "ok": true, "now": 2000, "data": data }))
}

fn barre(out: &Value) -> Option<&str> {
    out["effects"].as_array()?.iter().rev().find(|e| e["type"] == "set-hash")?["hash"].as_str()
}

fn liste(fiches: &[&str], films: &[&str]) -> Value {
    let f = |v: &[&str], k: &str| v.iter().map(|n| json!({ "path": format!("data/c/s/{k}/{n}.json") })).collect::<Vec<_>>();
    json!({ "id": "c", "chapters": [{ "id": "s", "title": "Suites", "revisions": f(fiches, "revisions"), "animations": f(films, "animations") }] })
}

const CLASSE: &str = "data/classes/c.json";

#[test]
fn un_lien_court_ouvert_directement_attend_la_liste_puis_ouvre_sa_page() {
    let (mut app, out) = eleve_sur("#/c/s/fiche-2");
    assert!(matches!(app.current_route, Route::EnAttente { .. }));
    assert!(out.to_string().contains("Ouverture de la page"), "{out}");
    assert!(out["effects"].as_array().unwrap().iter().any(|e| e["type"] == "fetch" && e["id"] == CLASSE), "{out}");
    let out = recoit(&mut app, CLASSE, liste(&["a", "b"], &[]));
    assert!(matches!(app.current_route, Route::Revision { ref path, .. } if path == "data/c/s/revisions/b.json"));
    assert_eq!(barre(&out), None, "l'adresse est déjà la bonne");

    // Liste introuvable : une carte pour réessayer, et la même page au bout.
    let (mut app, _) = eleve_sur("#/c/s/fiche");
    let out = app.handle("fetch-result", &json!({ "id": CLASSE, "ok": false, "now": 2000 }));
    assert!(out.to_string().contains("Impossible d’ouvrir cette page"), "{out}");
    app.handle("event", &json!({ "action": "retry-load", "data": {}, "now": 3000 }));
    recoit(&mut app, CLASSE, liste(&["a"], &[]));
    assert!(matches!(app.current_route, Route::Revision { .. }));
}

#[test]
fn un_ancien_lien_s_ouvre_encore_et_prend_la_forme_courte() {
    let (mut app, out) = eleve_sur("#/eleve/c/revision/s/data/c/s/revisions/a.json");
    assert!(matches!(app.current_route, Route::Revision { .. }));
    assert_eq!(barre(&out), None, "la liste n'est pas encore là");
    let out = recoit(&mut app, CLASSE, liste(&["a"], &[]));
    assert_eq!(barre(&out), Some("#/c/s/fiche"));
    // Le nom sous lequel la page est rangée ne change pas.
    let shell = app.handle("event", &json!({ "action": "set-theme", "value": "dark", "data": {}, "now": 2500 }));
    let shell = shell["effects"].as_array().unwrap().iter().find(|e| e["type"] == "sync-shell").unwrap().clone();
    assert_eq!(shell["page"], "/eleve/c/revision/s/data/c/s/revisions/a.json");

    // La fiche a laissé sa place à une leçon animée : l'ancien lien y mène, liste connue ou non.
    let (mut app, _) = eleve_sur("#/eleve/c/revision/s/data/c/s/revisions/a.json");
    let out = recoit(&mut app, CLASSE, liste(&[], &["film"]));
    assert!(matches!(app.current_route, Route::Animation { .. }));
    assert_eq!(barre(&out), Some("#/c/s/lecon"));
    let out = app.handle("hashchange", &json!({ "hash": "#/eleve/c/revision/s/data/c/s/revisions/a.json", "now": 3000 }));
    assert!(matches!(app.current_route, Route::Animation { .. }));
    assert_eq!(barre(&out), Some("#/c/s/lecon"));
}

#[test]
fn une_publication_du_studio_ne_deplace_que_la_page_qui_n_etait_pas_la_bonne() {
    let publie = |app: &mut App, l: Value| {
        app.handle("cloud-sync-apply", &json!({ "now": 4000, "manual": false, "overrides": { CLASSE: { "json": l.to_string(), "updatedAt": 4000 } } }))
    };
    let ouverte = |app: &App| app.current_hash.rsplit('/').next().unwrap_or("").to_string();

    // `fiche-2` n'existe que dans la liste publiée, qui arrive après celle du site.
    let (mut app, _) = eleve_sur("#/c/s/fiche-2");
    recoit(&mut app, CLASSE, liste(&["a"], &[]));
    assert_eq!(ouverte(&app), "a.json");
    let out = publie(&mut app, liste(&["a", "neuve"], &[]));
    assert_eq!(ouverte(&app), "neuve.json", "{out}");

    // Une fiche en cours de lecture reste ouverte tant qu'elle est dans le chapitre.
    let (mut app, _) = eleve_sur("#/c/s/fiche");
    recoit(&mut app, CLASSE, liste(&["a"], &[]));
    publie(&mut app, liste(&["avant", "a"], &[]));
    assert_eq!(ouverte(&app), "a.json");
    publie(&mut app, liste(&["avant"], &[]));
    assert_eq!(ouverte(&app), "avant.json");
}
