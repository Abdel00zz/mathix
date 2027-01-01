//! Page d'une animation : une page vide sous un écran d'attente. Le lecteur (assets/js/animation.js) y ouvre le film,
//! avec le moteur des fiches ; s'il n'y arrive pas, la page le dit et propose de réessayer.

use crate::actions::{data_action, Action};
use crate::html::{attente, esc_attr, Lieu};

/// `url` : l'adresse du fichier de l'animation ; `class_id` : la classe où l'élève revient.
pub fn render_animation(url: &str, class_id: &str, is_ar: bool) -> String {
    let (charge, retour, panne, detail, encore) = if is_ar {
        ("جارٍ تحضير الرسوم المتحركة…", "العودة إلى الفصل", "تعذّر فتح الرسوم المتحركة", "تحقّق من الاتصال ثم أعد المحاولة.", "إعادة المحاولة")
    } else {
        ("Préparation de l’animation…", "Retour au chapitre", "Impossible d’ouvrir cette animation", "Vérifiez votre connexion puis réessayez.", "Réessayer")
    };
    format!(
        r##"<div class="mx-voile" role="status" aria-live="polite">{}</div><main class="page-main" id="anim" data-src="{}"><div class="empty" role="alert" hidden><p><b>{panne}</b></p><p class="body-muted">{detail}</p><p><button class="btn primary" type="button" {}>{encore}</button> <a class="btn" href="#/eleve/{}">{retour}</a></p></div></main>"##,
        attente(Lieu::Travail, charge),
        esc_attr(url),
        data_action(Action::RetryLoad),
        esc_attr(class_id),
    )
}
