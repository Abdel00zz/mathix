//! Compte de l'élève dans l'application : entrée par le numéro, un seul compte actif,
//! et des données séparées quand plusieurs élèves partagent le même appareil.
//!
//! Le serveur décide du chemin : numéro connu → mot de passe, numéro nouveau → création.
//! Les règles et les messages viennent de [`json_engine::account`].

use json_engine::account::{self, check_registration, parse_phone};
use serde_json::{json, Value};

use crate::actions::Action;
use crate::router::Route;
use crate::store::{
    storage_effect, storage_effect_cloud, storage_str_effect, Store, KEY_ACCOUNT, KEY_ARCHIVE, KEY_CORE,
    KEY_EXERCISES, KEY_OWNER, KEY_PROFILE, KEY_QUIZ, KEY_RESET_AT, KEY_REVISION,
};
use crate::App;

/// Élèves gardés sur l'appareil après leur sortie, pour ne perdre aucun travail non envoyé.
const ARCHIVE_MAX: usize = 3;
/// Champs du profil propres à une personne ; langue, thème et couleurs restent à l'appareil.
const PERSONAL: [&str; 7] = ["classId", "firstName", "lastName", "phone", "school", "authProvider", "loginSkipped"];

pub fn valid_account(v: Value) -> Option<Value> {
    v["uid"].as_str().is_some_and(|uid| !uid.is_empty()).then_some(v)
}

impl Store {
    fn progress(&mut self) -> [(&'static str, &'static str, &mut Value); 4] {
        [
            (KEY_REVISION, "progress-revision", &mut self.revision),
            (KEY_QUIZ, "progress-quiz", &mut self.quiz),
            (KEY_EXERCISES, "progress-exercises", &mut self.exercises),
            (KEY_CORE, "progress-core", &mut self.core),
        ]
    }

    /// Range les données de l'élève précédent et sort celles du suivant.
    /// Celles d'un invité (`owner` vide) suivent l'élève qui se connecte.
    fn switch_owner(&mut self, next: &str) -> Vec<Value> {
        if self.owner == next {
            return Vec::new();
        }
        let saved = self.archive.as_object_mut().and_then(|a| a.remove(next));
        let guest = self.owner.is_empty();
        if !guest {
            let mut entry = json!({ "at": self.clock_ms, "profile": {}, "resetAt": self.reset_at });
            for key in PERSONAL {
                if let Some(v) = self.profile.as_object_mut().and_then(|p| p.remove(key)) {
                    entry["profile"][key] = v;
                }
            }
            for (_, ns, value) in self.progress() {
                entry[ns] = std::mem::replace(value, json!({}));
            }
            self.reset_at = None;
            let owner = std::mem::take(&mut self.owner);
            if let Some(archive) = self.archive.as_object_mut() {
                archive.insert(owner, entry);
                while archive.len() > ARCHIVE_MAX {
                    let oldest = archive.iter().min_by_key(|(_, e)| e["at"].as_u64()).map(|(k, _)| k.clone());
                    oldest.and_then(|k| archive.remove(&k));
                }
            }
        }
        if let Some(saved) = &saved {
            if let (Some(profile), Some(old)) = (self.profile.as_object_mut(), saved["profile"].as_object()) {
                profile.extend(old.clone());
            }
            self.reset_at = saved["resetAt"].as_u64();
            for (_, ns, value) in self.progress() {
                let merged = json_engine::exercise::op_merge_progress(
                    &json!({ "namespace": ns, "local": &*value, "remote": saved[ns] }),
                );
                *value = merged.get("merged").cloned().unwrap_or_else(|| saved[ns].clone());
            }
        }
        self.owner = next.to_string();
        let mut effs = vec![storage_str_effect(KEY_OWNER, (!next.is_empty()).then_some(next), false)];
        if !guest || saved.is_some() {
            effs.push(storage_effect_cloud(KEY_ARCHIVE, &self.archive));
            effs.push(storage_effect_cloud(KEY_PROFILE, &self.profile));
            effs.push(self.reset_at_effect());
            for (key, _, value) in self.progress() {
                effs.push(storage_effect_cloud(key, value));
            }
        }
        effs
    }

    pub fn reset_at_effect(&self) -> Value {
        storage_str_effect(KEY_RESET_AT, self.reset_at.map(|t| t.to_string()).as_deref(), false)
    }

    pub fn sign_in(&mut self, user: Value) -> Vec<Value> {
        let Some(user) = valid_account(user) else { return Vec::new() };
        let mut effs = self.switch_owner(user["uid"].as_str().unwrap_or(""));
        effs.push(storage_str_effect(KEY_ACCOUNT, Some(&user.to_string()), false));
        let before = self.profile.clone();
        for key in ["firstName", "lastName"] {
            let empty = self.profile[key].as_str().unwrap_or("").trim().is_empty();
            if let Some(v) = user[key].as_str().filter(|v| empty && !v.is_empty()) {
                self.profile[key] = json!(v);
            }
        }
        for (key, from) in [("phone", "phone"), ("authProvider", "provider")] {
            if let Some(v) = user[from].as_str().filter(|v| !v.is_empty()) {
                self.profile[key] = json!(v);
            }
        }
        self.profile["loginSkipped"] = json!(false);
        if self.profile != before {
            effs.push(storage_effect(KEY_PROFILE, &self.profile));
        }
        self.account = Some(user);
        self.session_expired = false;
        effs
    }

    pub fn sign_out(&mut self) -> Vec<Value> {
        let mut effs = self.switch_owner("");
        self.profile["loginSkipped"] = json!(false);
        effs.push(storage_effect_cloud(KEY_PROFILE, &self.profile));
        effs.push(storage_str_effect(KEY_ACCOUNT, None, false));
        self.account = None;
        self.session_expired = false;
        effs
    }
}

/// Étape de l'écran : le numéro d'abord, puis ce que le serveur a répondu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoginStep {
    #[default]
    Phone,
    Password,
    Create,
}

#[derive(Clone, Debug, Default)]
pub struct LoginState {
    pub step: LoginStep,
    /// Numéro reconnu par le serveur.
    pub phone: String,
    /// Numéro tel que l'élève l'a écrit.
    pub typed: String,
    pub busy: bool,
    /// Code du message affiché (`json_engine::account::message`) et minutes d'attente.
    pub error: Option<(String, u64)>,
}

impl LoginState {
    /// Champ à corriger pour ce message.
    fn field(&self) -> &'static str {
        match self.error.as_ref().map_or("", |(code, _)| code.as_str()) {
            "phone-required" | "phone-invalid" => "phone",
            "name-short" => "firstName",
            "password-required" | "password-short" | "password-weak" | "password-wrong" | "exists" => "password",
            _ => "",
        }
    }
}

impl App {
    pub(crate) fn on_account_action(&mut self, action: Action, data: &Value, effs: &mut Vec<Value>) {
        match action {
            Action::GoLogin => self.open_login(effs),
            Action::LoginChangePhone => self.login_change_phone(effs),
            Action::StudentPhoneSubmit => self.login_submit(data, effs),
            Action::StudentGoogleLogin => self.login_google(effs),
            Action::StudentLogout => self.sign_out(effs),
            Action::StudentContinueGuest => self.continue_guest(effs),
            _ => {}
        }
    }

    fn home_hash(&self) -> String {
        self.store.class_id().map_or_else(|| "#/eleve".into(), |cid| format!("#/eleve/{cid}"))
    }

    fn go(&mut self, hash: &str, effs: &mut Vec<Value>, transition: bool) {
        self.navigate_to(hash, effs, transition);
        effs.push(json!({ "type": "set-hash", "hash": hash, "silent": true }));
    }

    /// Ouvre l'écran de connexion. Une session terminée mène droit au mot de passe.
    pub(crate) fn open_login(&mut self, effs: &mut Vec<Value>) {
        self.login = LoginState::default();
        if self.store.session_expired {
            self.login.error = Some(("session-expired".into(), 0));
            if let Some(phone) = self.store.account.as_ref().and_then(|a| a["phone"].as_str()).filter(|p| !p.is_empty()) {
                self.login.step = LoginStep::Password;
                self.login.phone = phone.into();
                self.login.typed = phone.into();
            }
        }
        effs.push(json!({ "type": "dialog", "selector": "#set", "open": false }));
        self.go("#/connexion", effs, true);
    }

    fn login_step(&mut self, step: LoginStep, error: Option<&str>, effs: &mut Vec<Value>) {
        self.login.step = step;
        self.login.busy = false;
        self.login.error = error.map(|code| (code.into(), 0));
        self.render_current_route(effs, "none");
        effs.push(json!({ "type": "focus", "selector": "#login-page [data-first]" }));
    }

    /// Met à jour le message et le bouton sans reconstruire la page : rien de ce qui est
    /// déjà écrit dans le formulaire ne disparaît.
    fn login_status(&self, effs: &mut Vec<Value>) {
        let error = self.login.error.as_ref().map(|(code, min)| account::message(code, self.store.is_ar(), *min));
        effs.push(json!({
            "type": "login-status", "busy": self.login.busy, "error": error, "field": self.login.field(),
        }));
    }

    fn login_fail(&mut self, code: &str, minutes: u64, effs: &mut Vec<Value>) {
        self.login.busy = false;
        self.login.error = Some((code.into(), minutes));
        if matches!(self.current_route, Route::Login) {
            self.login_status(effs);
        } else {
            effs.push(json!({ "type": "toast", "message": account::message(code, self.store.is_ar(), minutes), "tone": "err" }));
        }
    }

    fn login_submit(&mut self, data: &Value, effs: &mut Vec<Value>) {
        if self.login.busy {
            return;
        }
        let text = |key: &str| data[key].as_str().unwrap_or("");
        let password = text("password");
        let (action, defect) = match self.login.step {
            LoginStep::Phone => {
                self.login.typed = text("phone").trim().into();
                let defect = match parse_phone(&self.login.typed) {
                    Some(_) => None,
                    None if self.login.typed.is_empty() => Some("phone-required"),
                    None => Some("phone-invalid"),
                };
                ("lookup", defect)
            }
            LoginStep::Password => ("login", password.is_empty().then_some("password-required")),
            LoginStep::Create => ("register", check_registration(text("firstName"), text("lastName"), password).err()),
        };
        if let Some(code) = defect {
            return self.login_fail(code, 0, effs);
        }
        self.login.busy = true;
        self.login.error = None;
        self.login_status(effs);
        effs.push(json!({
            "type": "account-request", "action": action, "phone": self.login.typed,
            "firstName": text("firstName"), "lastName": text("lastName"), "password": password,
            "classId": self.store.class_id().unwrap_or(""),
        }));
    }

    fn login_google(&mut self, effs: &mut Vec<Value>) {
        if !self.login.busy {
            self.login.busy = true;
            self.login.error = None;
            self.login_status(effs);
            effs.push(json!({ "type": "account-google" }));
        }
    }

    fn login_change_phone(&mut self, effs: &mut Vec<Value>) {
        self.login = LoginState::default();
        self.login_step(LoginStep::Phone, None, effs);
    }

    fn sign_out(&mut self, effs: &mut Vec<Value>) {
        let provider = self.store.account.as_ref().map(|a| a["provider"].clone());
        effs.append(&mut self.store.sign_out());
        self.login = LoginState::default();
        effs.push(json!({ "type": "account-logout", "provider": provider }));
        let msg = if self.store.is_ar() { "تم تسجيل الخروج" } else { "Vous êtes déconnecté" };
        effs.push(json!({ "type": "toast", "message": msg, "tone": "ok" }));
        self.go("#/connexion", effs, true);
    }

    fn continue_guest(&mut self, effs: &mut Vec<Value>) {
        self.login = LoginState::default();
        effs.push(self.store.set_profile_field("loginSkipped", json!(true)));
        let home = self.home_hash();
        self.go(&home, effs, true);
    }

    /// Réponse à une demande de compte, ou état de la session au démarrage (`silent`).
    pub(crate) fn op_account_result(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        if self.is_admin {
            return json!({ "ok": true, "effects": effs });
        }
        let silent = req["silent"] == true;
        let code = req["code"].as_str().unwrap_or("");
        if let Some(user) = valid_account(req["user"].clone()) {
            self.account_ready(user, req["created"] == true, silent, &mut effs);
        } else if let Some(exists) = req["exists"].as_bool() {
            self.login.phone = req["phone"].as_str().unwrap_or("").into();
            self.login_step(if exists { LoginStep::Password } else { LoginStep::Create }, None, &mut effs);
        } else if code == "session-expired" {
            self.session_over(&mut effs);
        } else if code == "no-account" && self.login.step == LoginStep::Password {
            self.login_step(LoginStep::Create, Some(code), &mut effs);
        } else if code == "exists" && self.login.step == LoginStep::Create {
            self.login_step(LoginStep::Password, Some(code), &mut effs);
        } else if code == "cancelled" {
            self.login.busy = false;
            self.login_status(&mut effs);
        } else if !silent {
            self.login_fail(code, req["minutes"].as_u64().unwrap_or(0), &mut effs);
        }
        json!({ "ok": true, "effects": effs })
    }

    fn account_ready(&mut self, user: Value, created: bool, silent: bool, effs: &mut Vec<Value>) {
        let known = self.store.account.as_ref() == Some(&user) && !self.store.session_expired;
        effs.append(&mut self.store.sign_in(user));
        self.login = LoginState::default();
        effs.push(json!({ "type": "cloud-sync-pull", "force": true }));
        if !silent {
            let name = self.store.first_name().trim().to_string();
            let msg = match (self.store.is_ar(), created) {
                (true, _) => format!("مرحبا {name}"),
                (false, true) => format!("Bienvenue {name}"),
                (false, false) => format!("Bon retour {name}"),
            };
            effs.push(json!({ "type": "toast", "message": msg.trim(), "tone": "ok" }));
        }
        if matches!(self.current_route, Route::Login) {
            let home = self.home_hash();
            self.go(&home, effs, !silent);
        } else if !known {
            self.refresh_outside_reading(effs);
        }
    }

    /// Redessine la page sauf si l'élève est en train de lire ou de répondre.
    fn refresh_outside_reading(&mut self, effs: &mut Vec<Value>) {
        if matches!(self.current_route, Route::RolePicker | Route::Dashboard { .. } | Route::ExerciseList { .. }) {
            self.push_shell_sync(effs);
            self.render_current_route(effs, "none");
        }
    }

    /// Le serveur ne reconnaît plus la session : le travail reste ici, l'écran le dit.
    fn session_over(&mut self, effs: &mut Vec<Value>) {
        if self.store.account.is_none() || self.store.session_expired {
            return;
        }
        self.store.session_expired = true;
        if matches!(self.current_route, Route::RolePicker | Route::Dashboard { .. }) {
            self.open_login(effs);
        } else {
            let msg = account::message("session-expired", self.store.is_ar(), 0);
            effs.push(json!({ "type": "toast", "message": msg, "tone": "warn" }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(hash: &str, storage: Value) -> App {
        let mut app = App::new();
        app.classes = vec![json!({ "id": "tronc-commun-sc", "title": "Tronc commun" })];
        app.handle("init", &json!({ "hash": hash, "storage": storage, "session": {}, "now": 1000 }));
        app
    }

    fn submit(app: &mut App, data: Value) -> Vec<Value> {
        let res = app.handle("event", &json!({ "action": "student-phone-submit", "data": data, "now": 2000 }));
        res["effects"].as_array().unwrap().clone()
    }

    fn find<'a>(effs: &'a [Value], kind: &str) -> &'a Value {
        effs.iter().find(|e| e["type"] == kind).unwrap_or(&Value::Null)
    }

    fn user(uid: &str, first: &str) -> Value {
        json!({ "uid": uid, "provider": "phone", "phone": "+212612345678", "firstName": first, "lastName": "Test" })
    }

    fn quiz(pct: u64) -> Value {
        json!({ "c::ch": { "answeredPct": pct, "history": [{ "at": pct, "score": 1, "total": 2, "pct": pct }] } })
    }

    #[test]
    fn le_numero_mene_au_bon_ecran() {
        let mut app = app("#/connexion", json!({}));
        assert_eq!(find(&submit(&mut app, json!({ "phone": "" })), "login-status")["field"], "phone");
        assert_eq!(find(&submit(&mut app, json!({ "phone": "0612" })), "account-request"), &Value::Null);

        let effs = submit(&mut app, json!({ "phone": "06 12 34 56 78" }));
        assert_eq!(find(&effs, "account-request")["action"], "lookup");
        assert!(submit(&mut app, json!({ "phone": "06 12 34 56 78" })).is_empty(), "double appui ignoré");

        // Numéro nouveau : création. Rien n'est envoyé tant que le formulaire est incomplet.
        app.handle("account-result", &json!({ "ok": true, "exists": false, "phone": "+212612345678" }));
        assert_eq!(app.login.step, LoginStep::Create);
        let effs = submit(&mut app, json!({ "firstName": "Aya", "lastName": "Bennani", "password": "abc" }));
        assert_eq!(find(&effs, "login-status")["field"], "password");
        assert_eq!(find(&effs, "mount"), &Value::Null, "la saisie reste en place");
        let effs = submit(&mut app, json!({ "firstName": "Aya", "lastName": "Bennani", "password": "algebre7" }));
        assert_eq!(find(&effs, "account-request")["action"], "register");

        // Le compte existait déjà : on passe au mot de passe, avec l'explication.
        app.handle("account-result", &json!({ "ok": false, "code": "exists" }));
        assert_eq!(app.login.step, LoginStep::Password);
        let effs = submit(&mut app, json!({ "password": "algebre7" }));
        assert_eq!(find(&effs, "account-request")["action"], "login");
        app.handle("account-result", &json!({ "ok": true, "user": user("a", "Aya") }));
        assert_eq!(app.current_route, Route::RolePicker);
        assert!(app.store.is_authenticated());
    }

    #[test]
    fn deux_eleves_sur_la_meme_tablette_ne_se_melangent_pas() {
        let mut store = Store::new();
        store.quiz = quiz(10); // Travail fait avant de créer le compte.
        store.sign_in(user("a", "Aya"));
        assert_eq!(store.quiz["c::ch"]["answeredPct"], 10);
        store.quiz = quiz(80);
        store.profile["classId"] = json!("tronc-commun-sc");
        store.profile["palette"] = json!("atelier");

        store.sign_out();
        assert_eq!(store.quiz, json!({}));
        assert_eq!(store.class_id(), None);
        assert_eq!(store.first_name(), "");
        assert_eq!(store.profile["palette"], "atelier");

        store.sign_in(user("b", "Badr"));
        assert_eq!(store.quiz, json!({}));
        assert_eq!(store.first_name(), "Badr");
        // Aya revient sans que Badr soit sorti.
        let effs = store.sign_in(user("a", "Aya"));
        assert_eq!(store.quiz["c::ch"]["answeredPct"], 80);
        assert_eq!(store.first_name(), "Aya");
        assert_eq!(store.class_id(), Some("tronc-commun-sc"));

        // Le tout survit à un redémarrage.
        let mut storage = json!({});
        for e in effs {
            storage[e["key"].as_str().unwrap()] = e["value"].clone();
        }
        let mut again = Store::new();
        again.load_from_storage(&storage, &json!({}));
        assert_eq!(again.quiz["c::ch"]["answeredPct"], 80);
        assert!(again.archive["b"].is_object());
    }

    #[test]
    fn une_session_terminee_se_dit_et_garde_le_travail() {
        let mut app = app("#/eleve", json!({
            "mathplus:student-user": user("a", "Aya").to_string(),
            "mathplus:progress:quiz": quiz(60).to_string(),
        }));
        assert_eq!(app.current_route, Route::RolePicker);
        app.handle("account-result", &json!({ "ok": false, "silent": true, "code": "session-expired" }));
        assert_eq!(app.current_route, Route::Login);
        assert_eq!(app.login.step, LoginStep::Password);
        assert!(app.render_route_html().contains("06 12 34 56 78"));
        assert_eq!(app.store.quiz["c::ch"]["answeredPct"], 60);
        app.handle("account-result", &json!({ "ok": true, "user": user("a", "Aya") }));
        assert!(!app.store.session_expired);
        assert_eq!(app.store.quiz["c::ch"]["answeredPct"], 60);
    }

    #[test]
    fn une_panne_du_reseau_ne_deconnecte_pas() {
        let mut app = app("#/eleve", json!({ "mathplus:student-user": user("a", "Aya").to_string() }));
        app.handle("account-result", &json!({ "ok": false, "silent": true, "code": "offline" }));
        assert!(app.store.is_authenticated() && !app.store.session_expired);
        assert_eq!(app.current_route, Route::RolePicker);
    }

    #[test]
    fn un_ancien_compte_google_est_repris() {
        let g = json!({ "uid": "g1", "provider": "google", "email": "a@b.c", "displayName": "Aya B" });
        let app = app("#/eleve", json!({ "mathplus:google-user": g.to_string() }));
        assert_eq!(app.store.account, Some(g));
        assert_eq!(app.store.owner, "g1");
    }

    #[test]
    fn une_remise_a_zero_faite_ailleurs_efface_aussi_ici() {
        let mut store = Store::new();
        store.sign_in(user("a", "Aya"));
        store.quiz = quiz(70);
        // Première synchronisation : le travail d'ici est gardé même si le compte a déjà été remis à zéro.
        store.apply_cloud_student(&json!({ "student": { "resetAt": 5, "progress-quiz": {} } }));
        assert_eq!(store.quiz["c::ch"]["answeredPct"], 70);
        store.apply_cloud_student(&json!({ "student": { "resetAt": 9, "progress-quiz": {} } }));
        assert_eq!(store.quiz, json!({}));
        assert_eq!(store.reset_at, Some(9));
    }
}
