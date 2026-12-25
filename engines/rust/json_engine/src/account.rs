//! Comptes élèves : une seule définition des règles, pour le serveur en ligne (WASM),
//! le serveur Rust et l'écran de connexion.
//!
//! Le parcours part du numéro : le serveur dit si un compte existe, puis l'écran demande
//! soit le mot de passe (retour), soit le nom et un nouveau mot de passe (première fois).

use serde_json::{json, Value};

use crate::exercise::sanitize_str;

const DAY_MS: u64 = 24 * 60 * 60 * 1000;
/// Une session dure 180 jours, prolongée à chaque visite espacée d'au moins un jour.
pub const SESSION_TTL_MS: u64 = 180 * DAY_MS;
const SESSION_RENEW_MS: u64 = DAY_MS;
pub const PASSWORD_MIN: usize = 6;
pub const PASSWORD_MAX: usize = 128;
/// Essais ratés sur un même numéro, puis sur une même adresse (toute une salle), en 5 minutes.
pub const TRIES_PER_PHONE: usize = 6;
pub const TRIES_PER_ADDRESS: usize = 80;
/// Numéros cherchés depuis une même adresse en 5 minutes : assez pour une salle, pas pour un robot.
pub const LOOKUPS_PER_ADDRESS: usize = 200;

/// Numéro lu dans une saisie libre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Phone {
    /// Forme internationale : `+212612345678`.
    pub e164: String,
    /// Forme enregistrée par les anciennes versions quand elle diffère.
    pub legacy: Option<String>,
    /// Le numéro peut recevoir un nouveau compte.
    pub registrable: bool,
}

impl Phone {
    pub fn candidates(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.e164.as_str()).chain(self.legacy.as_deref())
    }
}

/// Lit un numéro marocain ou international, chiffres arabes compris.
pub fn parse_phone(raw: &str) -> Option<Phone> {
    let mut plus = false;
    let mut digits = String::new();
    for c in raw.trim().chars() {
        let d = match c {
            '0'..='9' => c as u32 - '0' as u32,
            '\u{0660}'..='\u{0669}' => c as u32 - 0x0660,
            '\u{06F0}'..='\u{06F9}' => c as u32 - 0x06F0,
            '+' if digits.is_empty() => {
                plus = true;
                continue;
            }
            _ => continue,
        };
        digits.push(char::from_digit(d, 10)?);
    }
    if !plus && let Some(rest) = digits.strip_prefix("00") {
        digits = rest.to_string();
        plus = true;
    }
    let old = digits.clone();
    if digits.starts_with("2120") && digits.len() == 13 {
        digits.replace_range(3..4, "");
    } else if !plus && digits.len() == 10 && digits.starts_with('0') {
        digits.replace_range(0..1, "212");
    } else if !plus && digits.len() == 9 && digits.starts_with(['5', '6', '7']) {
        // « 612345678 » : le zéro du début est souvent oublié.
        digits.insert_str(0, "212");
    }
    if !(8..=15).contains(&digits.len()) {
        return None;
    }
    let registrable = match digits.strip_prefix("212") {
        Some(national) => national.len() == 9 && national.starts_with(['5', '6', '7', '8']),
        None => plus,
    };
    let legacy = (!plus && old.len() == 9 && digits.len() == 12).then(|| format!("+{old}"));
    Some(Phone { e164: format!("+{digits}"), legacy, registrable })
}

/// `+212612345678` → `06 12 34 56 78` ; les autres pays gardent la forme internationale.
pub fn display_phone(e164: &str) -> String {
    let Some(national) = e164.strip_prefix("+212").filter(|n| n.len() == 9 && n.is_ascii()) else {
        return e164.to_string();
    };
    let full = format!("0{national}");
    (0..5).map(|i| &full[2 * i..2 * i + 2]).collect::<Vec<_>>().join(" ")
}

/// Premier défaut d'un mot de passe neuf.
pub fn password_defect(password: &str) -> Option<&'static str> {
    let n = password.chars().count();
    if !(PASSWORD_MIN..=PASSWORD_MAX).contains(&n) {
        return Some("password-short");
    }
    let mut seen: Vec<char> = password.chars().collect();
    seen.sort_unstable();
    seen.dedup();
    (seen.len() < 3).then_some("password-weak")
}

/// Vérifie une inscription ; rend le prénom et le nom nettoyés.
pub fn check_registration(first: &str, last: &str, password: &str) -> Result<(String, String), &'static str> {
    let first = sanitize_str(first.trim(), 60);
    let last = sanitize_str(last.trim(), 60);
    if first.chars().count() < 2 || last.chars().count() < 2 {
        return Err("name-short");
    }
    match password_defect(password) {
        Some(code) => Err(code),
        None => Ok((first, last)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionStep {
    Expired,
    Keep,
    /// Encore valable, mais ouverte depuis plus d'un jour : on la prolonge.
    Renew,
}

pub fn session_step(iat: u64, exp: u64, now: u64) -> SessionStep {
    if exp <= now {
        SessionStep::Expired
    } else if now.saturating_sub(iat) >= SESSION_RENEW_MS {
        SessionStep::Renew
    } else {
        SessionStep::Keep
    }
}

/// Message pour l'élève : ce qui s'est passé, puis quoi faire.
pub fn message(code: &str, arabic: bool, minutes: u64) -> String {
    let (fr, ar) = match code {
        "phone-required" => ("Entrez votre numéro de téléphone.", "أدخل رقم هاتفك."),
        "phone-invalid" => (
            "Ce numéro n’est pas complet. Exemple : 06 12 34 56 78.",
            "هذا الرقم غير مكتمل. مثال: 06 12 34 56 78.",
        ),
        "name-short" => (
            "Écrivez votre prénom et votre nom (2 lettres au moins).",
            "اكتب اسمك الشخصي واسمك العائلي (حرفان على الأقل).",
        ),
        "password-required" => ("Entrez votre mot de passe.", "أدخل كلمة المرور."),
        "password-short" => (
            "Choisissez un mot de passe d’au moins 6 caractères.",
            "اختر كلمة مرور من 6 أحرف على الأقل.",
        ),
        "password-weak" => (
            "Ce mot de passe est trop simple : utilisez au moins 3 caractères différents.",
            "كلمة المرور سهلة جدا: استعمل 3 أحرف مختلفة على الأقل.",
        ),
        "password-wrong" => (
            "Mot de passe incorrect. Vérifiez les majuscules et réessayez.",
            "كلمة المرور غير صحيحة. تحقق من الأحرف وأعد المحاولة.",
        ),
        "no-account" => (
            "Aucun compte avec ce numéro. Créez-le en une minute.",
            "لا يوجد حساب بهذا الرقم. أنشئه في دقيقة.",
        ),
        "exists" => (
            "Vous avez déjà un compte avec ce numéro. Entrez votre mot de passe.",
            "لديك حساب بهذا الرقم. أدخل كلمة المرور.",
        ),
        "offline" => (
            "Pas de connexion à Internet. Votre travail reste gardé sur cet appareil.",
            "لا يوجد اتصال بالإنترنت. عملك محفوظ على هذا الجهاز.",
        ),
        "session-expired" => (
            "Votre session est terminée. Reconnectez-vous pour enregistrer vos progrès.",
            "انتهت جلستك. سجل الدخول من جديد لحفظ تقدمك.",
        ),
        "google-blocked" => (
            "Un bloqueur de publicité empêche Google de s’ouvrir. Entrez avec votre numéro, ou désactivez le bloqueur pour ce site.",
            "مانع الإعلانات يمنع فتح Google. ادخل برقم هاتفك، أو أوقف المانع لهذا الموقع.",
        ),
        "google-popup" => (
            "Votre navigateur a bloqué la fenêtre de Google. Autorisez-la, puis réessayez.",
            "منع المتصفح نافذة Google. اسمح بها ثم أعد المحاولة.",
        ),
        "google-app" => (
            "Google refuse de s’ouvrir dans cette application. Ouvrez Mathix dans Chrome ou Safari.",
            "لا يمكن فتح Google داخل هذا التطبيق. افتح Mathix في Chrome أو Safari.",
        ),
        "google-failed" => (
            "La connexion avec Google n’a pas abouti. Réessayez, ou entrez avec votre numéro.",
            "لم يكتمل الدخول عبر Google. أعد المحاولة أو ادخل برقم هاتفك.",
        ),
        "locked" => {
            return if arabic {
                format!("محاولات كثيرة. أعد المحاولة بعد {minutes} دقيقة.")
            } else {
                format!("Trop d’essais. Réessayez dans {minutes} min.")
            };
        }
        _ => (
            "Le serveur ne répond pas. Réessayez dans un instant.",
            "الخادم لا يستجيب. أعد المحاولة بعد قليل.",
        ),
    };
    if arabic { ar } else { fr }.to_string()
}

/// Opérations `account-*` appelées par le serveur en ligne.
pub fn op_account(op: &str, req: &Value) -> Value {
    let text = |key: &str| req[key].as_str().unwrap_or("");
    let num = |key: &str| req[key].as_u64().unwrap_or(0);
    match op {
        "account-phone" => match parse_phone(text("phone")) {
            Some(p) => json!({
                "ok": true, "phone": p.e164, "registrable": p.registrable,
                "candidates": p.candidates().collect::<Vec<_>>(),
            }),
            None => json!({ "ok": true, "phone": null, "registrable": false, "candidates": [] }),
        },
        "account-register" => match check_registration(text("firstName"), text("lastName"), text("password")) {
            Ok((first, last)) => json!({ "ok": true, "firstName": first, "lastName": last }),
            Err(code) => json!({ "ok": true, "code": code }),
        },
        "account-session" => json!({
            "ok": true,
            "step": match session_step(num("iat"), num("exp"), num("now")) {
                SessionStep::Expired => "expired",
                SessionStep::Keep => "keep",
                SessionStep::Renew => "renew",
            },
        }),
        "account-message" => json!({ "ok": true, "message": message(text("code"), req["lang"] == "ar", num("minutes")) }),
        "account-rules" => json!({
            "ok": true, "sessionTtlMs": SESSION_TTL_MS,
            "triesPerPhone": TRIES_PER_PHONE, "triesPerAddress": TRIES_PER_ADDRESS,
            "lookupsPerAddress": LOOKUPS_PER_ADDRESS,
        }),
        _ => json!({ "ok": false, "error": "opération de compte inconnue" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e164(raw: &str) -> String {
        parse_phone(raw).map(|p| p.e164).unwrap_or_default()
    }

    #[test]
    fn toutes_les_ecritures_d_un_numero_donnent_le_meme_compte() {
        for raw in [
            "0612345678", "06 12 34 56 78", "06-12-34-56-78", "612345678", "+212612345678",
            "+212 0612345678", "00212612345678", "002120612345678", "2120612345678", "٠٦١٢٣٤٥٦٧٨",
            "\u{202a}+212 6 12 34 56 78\u{202c}",
        ] {
            assert_eq!(e164(raw), "+212612345678", "{raw}");
        }
        assert_eq!(e164("+33 6 12 34 56 78"), "+33612345678");
        for raw in ["", "abc", "0612", "1234567890123456"] {
            assert!(parse_phone(raw).is_none(), "{raw}");
        }
    }

    #[test]
    fn un_ancien_compte_sans_zero_reste_trouvable() {
        let p = parse_phone("612345678").unwrap();
        assert_eq!(p.candidates().collect::<Vec<_>>(), ["+212612345678", "+612345678"]);
        assert_eq!(parse_phone("0612345678").unwrap().legacy, None);
    }

    #[test]
    fn seul_un_numero_complet_recoit_un_nouveau_compte() {
        assert!(parse_phone("0612345678").unwrap().registrable);
        assert!(parse_phone("+33612345678").unwrap().registrable);
        assert!(!parse_phone("06123456").unwrap().registrable);
        assert!(!parse_phone("+2126123456").unwrap().registrable);
    }

    #[test]
    fn l_affichage_suit_l_usage_marocain() {
        assert_eq!(display_phone("+212612345678"), "06 12 34 56 78");
        assert_eq!(display_phone("+33612345678"), "+33612345678");
    }

    #[test]
    fn l_inscription_dit_ce_qui_manque() {
        assert_eq!(check_registration("A", "Bennani", "secret1"), Err("name-short"));
        assert_eq!(check_registration("Aya", "Bennani", "abc"), Err("password-short"));
        assert_eq!(check_registration("Aya", "Bennani", "aaaaaaa"), Err("password-weak"));
        assert_eq!(check_registration(" Aya ", "Bennani", "secret1"), Ok(("Aya".into(), "Bennani".into())));
        assert_eq!(check_registration("آية", "بناني", "كلمةسر1"), Ok(("آية".into(), "بناني".into())));
    }

    #[test]
    fn la_session_se_prolonge_puis_expire() {
        let start = 1_000;
        let end = start + SESSION_TTL_MS;
        assert_eq!(session_step(start, end, start + 1), SessionStep::Keep);
        assert_eq!(session_step(start, end, start + SESSION_RENEW_MS), SessionStep::Renew);
        assert_eq!(session_step(start, end, end), SessionStep::Expired);
    }

    #[test]
    fn chaque_message_existe_dans_les_deux_langues() {
        for code in [
            "phone-required", "phone-invalid", "name-short", "password-required", "password-short",
            "password-weak", "password-wrong", "no-account", "exists", "offline", "session-expired",
            "google-blocked", "google-popup", "google-app", "google-failed", "locked", "server",
        ] {
            let (fr, ar) = (message(code, false, 3), message(code, true, 3));
            assert_ne!(fr, ar);
            assert!(ar.chars().any(|c| ('\u{0600}'..='\u{06ff}').contains(&c)), "{code}");
            assert!(!fr.contains('—'));
        }
    }
}
