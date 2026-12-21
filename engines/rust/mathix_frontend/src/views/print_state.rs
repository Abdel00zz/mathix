//! Réglages de l'atelier d'impression : valeurs admises, modèles, format de la
//! feuille, page affichée dans l'aperçu et mémoire d'une séance à l'autre.
//! Toute valeur passe par `apply_option`, y compris celles relues du navigateur.

use serde_json::{json, Value};

/// Onglets de la fenêtre d'impression : (identifiant, libellé, icône).
pub const TABS: [(&str, &str, &str); 4] = [
    ("content", "Contenu", "list"),
    ("page", "Page", "file"),
    ("header", "En-tête", "edit"),
    ("style", "Style", "sliders"),
];

/// Couleurs du titre et des numéros : (identifiant, libellé, teinte imprimée).
pub const ACCENTS: [(&str, &str, &str); 4] = [
    ("ink", "Noir", "#141a17"),
    ("green", "Vert", "#234a3a"),
    ("blue", "Bleu", "#22406b"),
    ("plum", "Prune", "#5c2c4e"),
];

pub const FONT_MIN: f64 = 8.5;
pub const FONT_MAX: f64 = 13.0;

#[derive(Clone, Debug)]
pub struct PrintStudioState {
    // Fenêtre
    pub open: bool,
    pub mobile_preview: bool,
    pub tab: String,
    pub zoom: String, // "page" | "width"
    pub page: u32,
    pub pages: u32,
    pub source_kind: String, // "exercise" | "exam" | "studio"
    doc_key: String,
    // Contenu
    pub scope: String,          // "current" | "all"
    pub exercise_range: String, // ex. "1, 3, 5-7" (vide = tous les exercices)
    pub mode: String,           // "statement" | "hints" | "worksheet"
    pub answer_style: String,   // "grid" | "slate" | "seyes" | "dotted" | "blank"
    pub answer_height: String,  // "short" | "medium" | "tall"
    pub show_points: bool,
    pub show_titles: bool,
    pub page_break_per_ex: bool,
    pub keep_together: bool,
    // Page
    pub paper: String,       // "a4" | "a5" | "letter"
    pub orientation: String, // "portrait" | "landscape"
    pub margins: String,     // "narrow" | "normal" | "wide"
    pub columns: u8,         // 1 | 2
    pub column_rule: bool,
    pub font_size: f64,       // en points, par demi-point
    pub line_spacing: String, // "tight" | "normal" | "airy"
    // En-tête
    pub header_style: String, // "classic" | "official" | "plain" | "none"
    pub show_student_line: bool,
    pub show_grade: bool,
    pub school: String,
    pub teacher: String,
    pub title: String,
    pub class_name: String,
    pub duration: String,
    pub date: String,
    pub note: String,
    // Style
    pub font: String,         // "serif" | "sans"
    pub number_style: String, // "solid" | "outline" | "plain"
    pub accent: String,       // voir ACCENTS
    pub show_footer: bool,
    pub show_page_numbers: bool,
    pub footer: String,
}

impl Default for PrintStudioState {
    fn default() -> Self {
        Self {
            open: false,
            mobile_preview: false,
            tab: "content".into(),
            zoom: "page".into(),
            page: 1,
            pages: 1,
            source_kind: "exercise".into(),
            doc_key: String::new(),
            scope: "current".into(),
            exercise_range: String::new(),
            mode: "statement".into(),
            answer_style: "grid".into(),
            answer_height: "medium".into(),
            show_points: true,
            show_titles: false,
            page_break_per_ex: false,
            keep_together: false,
            paper: "a4".into(),
            orientation: "portrait".into(),
            margins: "normal".into(),
            columns: 1,
            column_rule: true,
            font_size: 10.5,
            line_spacing: "normal".into(),
            header_style: "classic".into(),
            show_student_line: true,
            show_grade: false,
            school: String::new(),
            teacher: String::new(),
            title: String::new(),
            class_name: String::new(),
            duration: String::new(),
            date: String::new(),
            note: String::new(),
            font: "serif".into(),
            number_style: "solid".into(),
            accent: "ink".into(),
            show_footer: true,
            show_page_numbers: true,
            footer: String::new(),
        }
    }
}

/// Dimensions de la feuille et de ses marges, en millimètres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    pub width: f64,
    pub height: f64,
    pub top: f64,
    pub side: f64,
    pub bottom: f64,
}

impl Sheet {
    pub fn text_width(&self) -> f64 {
        self.width - 2.0 * self.side
    }
    pub fn text_height(&self) -> f64 {
        self.height - self.top - self.bottom
    }
}

/// Texte saisi : une seule ligne, longueur bornée.
fn line(val: &str, max: usize) -> String {
    val.chars().filter(|c| !c.is_control()).take(max).collect()
}

fn one_of(val: &str, allowed: &[&str], slot: &mut String) {
    if allowed.contains(&val) {
        *slot = val.to_string();
    }
}

impl PrintStudioState {
    /// Réglages à deux états, commandés par un interrupteur.
    pub fn is_toggle(opt: &str) -> bool {
        matches!(
            opt,
            "showPoints" | "showTitles" | "pageBreak" | "keepTogether" | "columnRule" | "showStudentLine"
                | "showGrade" | "showFooter" | "showPageNumbers"
        )
    }

    /// Champs de texte libres : seuls l'en-tête et le pied de page en dépendent.
    pub fn is_text(opt: &str) -> bool {
        matches!(opt, "school" | "teacher" | "title" | "className" | "duration" | "date" | "note" | "footer")
    }

    pub fn apply_option(&mut self, opt: &str, val: &str, checked: Option<bool>) {
        // Écrire ou choisir l'en-tête ramène l'aperçu à la page où il se trouve.
        if (Self::is_text(opt) && opt != "footer") || matches!(opt, "headerStyle" | "showStudentLine" | "showGrade") {
            self.page = 1;
        }
        let flip = |cur: bool| checked.unwrap_or(!cur);
        match opt {
            "tab" => one_of(val, &TABS.map(|t| t.0), &mut self.tab),
            "zoom" => one_of(val, &["page", "width"], &mut self.zoom),

            "scope" => one_of(val, &["current", "all"], &mut self.scope),
            "exerciseRange" => self.exercise_range = line(val, 160),
            "mode" => one_of(val, &["statement", "hints", "worksheet"], &mut self.mode),
            "answerStyle" => one_of(val, &["grid", "slate", "seyes", "dotted", "blank"], &mut self.answer_style),
            "answerHeight" => one_of(val, &["short", "medium", "tall"], &mut self.answer_height),
            "showPoints" => self.show_points = flip(self.show_points),
            "showTitles" => self.show_titles = flip(self.show_titles),
            "pageBreak" => self.page_break_per_ex = flip(self.page_break_per_ex),
            "keepTogether" => self.keep_together = flip(self.keep_together),

            "paper" => one_of(val, &["a4", "a5", "letter"], &mut self.paper),
            "orientation" => one_of(val, &["portrait", "landscape"], &mut self.orientation),
            "margins" => one_of(val, &["narrow", "normal", "wide"], &mut self.margins),
            "columns" => self.columns = if val == "2" { 2 } else { 1 },
            "columnRule" => self.column_rule = flip(self.column_rule),
            "fontSize" => {
                let next = match val {
                    "up" => self.font_size + 0.5,
                    "down" => self.font_size - 0.5,
                    v => v.parse().ok().filter(|f: &f64| f.is_finite()).unwrap_or(self.font_size),
                };
                self.font_size = ((next * 2.0).round() / 2.0).clamp(FONT_MIN, FONT_MAX);
            }
            "lineSpacing" => one_of(val, &["tight", "normal", "airy"], &mut self.line_spacing),

            "headerStyle" => one_of(val, &["classic", "official", "plain", "none"], &mut self.header_style),
            "showStudentLine" => self.show_student_line = flip(self.show_student_line),
            "showGrade" => self.show_grade = flip(self.show_grade),
            "school" => self.school = line(val, 70),
            "teacher" => self.teacher = line(val, 60),
            "title" => self.title = line(val, 110),
            "className" => self.class_name = line(val, 60),
            "duration" => self.duration = line(val, 30),
            "date" => self.date = line(val, 40),
            "note" => self.note = line(val, 200),

            "font" => one_of(val, &["serif", "sans"], &mut self.font),
            "numberStyle" => one_of(val, &["solid", "outline", "plain"], &mut self.number_style),
            "accent" => one_of(val, &ACCENTS.map(|a| a.0), &mut self.accent),
            "showFooter" => self.show_footer = flip(self.show_footer),
            "showPageNumbers" => self.show_page_numbers = flip(self.show_page_numbers),
            "footer" => self.footer = line(val, 90),
            _ => {}
        }
    }

    /// Modèles : ils fixent la mise en page et laissent les textes, le papier et la couleur.
    pub fn apply_preset(&mut self, preset: &str) {
        let opts: &[(&str, &str)] = match preset {
            "exam" => &[
                ("mode", "statement"), ("columns", "1"), ("font", "serif"), ("fontSize", "10.5"),
                ("lineSpacing", "normal"), ("margins", "normal"), ("headerStyle", "classic"),
                ("showStudentLine", "1"), ("showGrade", "0"),
            ],
            "test" => &[
                ("mode", "statement"), ("columns", "1"), ("font", "serif"), ("fontSize", "11"),
                ("lineSpacing", "normal"), ("margins", "normal"), ("headerStyle", "official"),
                ("showStudentLine", "1"), ("showGrade", "1"),
            ],
            "seyes" => &[
                ("mode", "worksheet"), ("answerStyle", "seyes"), ("columns", "1"), ("font", "serif"),
                ("fontSize", "10.5"), ("lineSpacing", "normal"), ("margins", "normal"),
                ("headerStyle", "classic"), ("showStudentLine", "1"), ("showGrade", "0"),
            ],
            "compact" => &[
                ("mode", "statement"), ("columns", "2"), ("font", "serif"), ("fontSize", "9.5"),
                ("lineSpacing", "tight"), ("margins", "narrow"), ("headerStyle", "plain"),
                ("showStudentLine", "0"), ("showGrade", "0"),
            ],
            // Retour aux réglages d'origine, sans quitter le document ni l'onglet ouverts.
            "reset" => {
                *self = Self {
                    open: self.open,
                    mobile_preview: self.mobile_preview,
                    tab: self.tab.clone(),
                    zoom: self.zoom.clone(),
                    source_kind: self.source_kind.clone(),
                    doc_key: self.doc_key.clone(),
                    scope: self.scope.clone(),
                    ..Self::default()
                };
                return;
            }
            _ => return,
        };
        for (opt, val) in opts {
            self.apply_option(opt, val, Some(*val == "1"));
        }
    }

    /// Le modèle est-il celui en cours ? (l'appliquer ne changerait rien)
    pub fn preset_active(&self, preset: &str) -> bool {
        let mut other = self.clone();
        other.apply_preset(preset);
        other.saved() == self.saved()
    }

    /// Réglages gardés dans le navigateur : ceux qui valent d'une feuille à l'autre.
    /// Le titre, la date, la durée… appartiennent au document et n'y figurent pas.
    pub fn saved(&self) -> Value {
        json!({
            "mode": self.mode,
            "answerStyle": self.answer_style,
            "answerHeight": self.answer_height,
            "showPoints": self.show_points,
            "showTitles": self.show_titles,
            "pageBreak": self.page_break_per_ex,
            "keepTogether": self.keep_together,
            "paper": self.paper,
            "orientation": self.orientation,
            "margins": self.margins,
            "columns": self.columns.to_string(),
            "columnRule": self.column_rule,
            "fontSize": self.font_size.to_string(),
            "lineSpacing": self.line_spacing,
            "headerStyle": self.header_style,
            "showStudentLine": self.show_student_line,
            "showGrade": self.show_grade,
            "school": self.school,
            "teacher": self.teacher,
            "font": self.font,
            "numberStyle": self.number_style,
            "accent": self.accent,
            "showFooter": self.show_footer,
            "showPageNumbers": self.show_page_numbers,
            "footer": self.footer,
        })
    }

    /// Relit les réglages gardés ; une valeur inconnue ou abîmée est ignorée.
    pub fn restore(&mut self, raw: &str) {
        let Ok(Value::Object(map)) = serde_json::from_str::<Value>(raw) else { return };
        let known = self.saved();
        for (opt, val) in &map {
            if known.get(opt).is_none() {
                continue;
            }
            match val {
                Value::Bool(b) if Self::is_toggle(opt) => self.apply_option(opt, "", Some(*b)),
                Value::String(s) if !Self::is_toggle(opt) => self.apply_option(opt, s, None),
                _ => {}
            }
        }
    }

    /// Ouvre la fenêtre pour un document ; ce qui était propre au précédent est effacé.
    pub fn open_for(&mut self, kind: &str, doc_key: &str) {
        self.source_kind = kind.into();
        self.open = true;
        self.mobile_preview = false;
        self.exercise_range.clear();
        self.page = 1;
        self.pages = 1;
        if self.doc_key != doc_key {
            self.doc_key = doc_key.into();
            for field in [&mut self.title, &mut self.class_name, &mut self.duration, &mut self.date, &mut self.note] {
                field.clear();
            }
        }
    }

    /// Déplacement dans l'aperçu. `pages` est le nombre de pages mesuré par le navigateur.
    pub fn go_to(&mut self, to: &str, pages: Option<u32>) {
        if let Some(n) = pages {
            self.pages = n.clamp(1, 999);
        }
        let target = match to {
            "first" => 1,
            "prev" => self.page.saturating_sub(1),
            "next" => self.page + 1,
            "last" => self.pages,
            _ => self.page,
        };
        self.page = target.clamp(1, self.pages);
    }

    pub fn sheet(&self) -> Sheet {
        let (w, h) = match self.paper.as_str() {
            "a5" => (148.0, 210.0),
            "letter" => (215.9, 279.4),
            _ => (210.0, 297.0),
        };
        let (width, height) = if self.orientation == "landscape" { (h, w) } else { (w, h) };
        let (top, side, bottom) = match self.margins.as_str() {
            "narrow" => (9.0, 10.0, 13.0),
            "wide" => (20.0, 24.0, 22.0),
            _ => (14.0, 16.0, 17.0),
        };
        // A5 : marges ramenées à la taille de la feuille.
        let k = if self.paper == "a5" { 0.8 } else { 1.0 };
        Sheet { width, height, top: top * k, side: side * k, bottom: f64::max(bottom * k, 11.0) }
    }

    /// Valeur de `size` dans la règle `@page`.
    pub fn css_page_size(&self) -> String {
        let paper = match self.paper.as_str() {
            "a5" => "A5",
            "letter" => "letter",
            _ => "A4",
        };
        format!("{paper} {}", self.orientation)
    }

    /// Libellé court du format, ex. « A4 portrait ».
    pub fn paper_label(&self) -> String {
        let paper = match self.paper.as_str() {
            "a5" => "A5",
            "letter" => "Lettre US",
            _ => "A4",
        };
        format!("{paper} {}", if self.orientation == "landscape" { "paysage" } else { "portrait" })
    }

    pub fn mode_label(&self) -> &'static str {
        match self.mode.as_str() {
            "hints" => "Énoncé et indices",
            "worksheet" => "Feuille de rédaction",
            _ => "Énoncé",
        }
    }

    pub fn accent_css(&self) -> &'static str {
        ACCENTS.iter().find(|a| a.0 == self.accent).map_or(ACCENTS[0].2, |a| a.2)
    }

    pub fn line_height(&self) -> f64 {
        let base = match self.line_spacing.as_str() {
            "tight" => 1.38,
            "airy" => 1.76,
            _ => 1.55,
        };
        // Lignes courtes : l'œil retrouve la suivante sans tant d'interligne.
        if self.columns == 2 { base - 0.06 } else { base }
    }

    pub fn answer_height_mm(&self) -> u32 {
        match self.answer_height.as_str() {
            "short" => 16,
            "tall" => 48,
            _ => 24,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_or_out_of_range_values_are_refused() {
        let mut st = PrintStudioState::default();
        let before = st.saved();
        for (opt, val) in [("paper", "a0"), ("accent", "red"), ("mode", "full"), ("headerStyle", "x"), ("nope", "1")] {
            st.apply_option(opt, val, None);
        }
        assert_eq!(st.saved(), before);

        st.apply_option("fontSize", "99", None);
        assert_eq!(st.font_size, FONT_MAX);
        st.apply_option("fontSize", "NaN", None);
        assert_eq!(st.font_size, FONT_MAX);
        for _ in 0..40 {
            st.apply_option("fontSize", "down", None);
        }
        assert_eq!(st.font_size, FONT_MIN);

        st.apply_option("school", &format!("Lycée\n{}", "a".repeat(400)), None);
        assert_eq!(st.school.chars().count(), 70);
        assert!(!st.school.contains('\n'));
    }

    #[test]
    fn settings_survive_a_reload_and_damaged_storage_is_ignored() {
        let mut st = PrintStudioState::default();
        st.apply_preset("compact");
        st.apply_option("school", "Lycée Al Khawarizmi", None);
        st.apply_option("paper", "a5", None);
        st.apply_option("showPoints", "", Some(false));
        st.apply_option("title", "Devoir n° 3", None);

        let mut back = PrintStudioState::default();
        back.restore(&st.saved().to_string());
        assert_eq!(back.saved(), st.saved());
        assert!(back.title.is_empty(), "le titre appartient au document");

        let mut safe = PrintStudioState::default();
        safe.restore("{oups");
        safe.restore(r#"{"paper":"a0","columns":2,"showPoints":"non","fontSize":"-4","open":true,"scope":"all"}"#);
        assert_eq!(safe.paper, "a4");
        assert!(safe.show_points);
        assert!(!safe.open);
        assert_eq!(safe.scope, "current");
        assert_eq!(safe.font_size, FONT_MIN);
    }

    #[test]
    fn presets_are_recognised_and_reset_keeps_the_document() {
        let mut st = PrintStudioState::default();
        assert!(st.preset_active("exam"), "le modèle d'origine est « Sujet »");
        for p in ["test", "seyes", "compact", "exam"] {
            st.apply_preset(p);
            assert!(st.preset_active(p));
            assert_eq!(["exam", "test", "seyes", "compact"].iter().filter(|q| st.preset_active(q)).count(), 1);
        }
        st.apply_option("accent", "blue", None);
        assert!(st.preset_active("exam"), "la couleur ne fait pas partie du modèle");
        st.apply_option("columns", "2", None);
        assert!(!st.preset_active("exam"));

        st.open_for("exercise", "a");
        st.apply_option("scope", "all", None);
        st.apply_option("tab", "header", None);
        st.apply_preset("reset");
        assert!(st.open && st.scope == "all" && st.tab == "header" && st.columns == 1);
    }

    #[test]
    fn document_fields_are_cleared_for_another_document_only() {
        let mut st = PrintStudioState::default();
        st.open_for("exercise", "limites");
        st.apply_option("title", "Devoir", None);
        st.apply_option("teacher", "M. Alami", None);
        st.open_for("exercise", "limites");
        assert_eq!(st.title, "Devoir");
        st.open_for("exercise", "suites");
        assert!(st.title.is_empty());
        assert_eq!(st.teacher, "M. Alami");
    }

    #[test]
    fn page_navigation_stays_inside_the_document() {
        let mut st = PrintStudioState::default();
        st.go_to("measure", Some(3));
        st.go_to("prev", None);
        assert_eq!((st.page, st.pages), (1, 3));
        st.go_to("last", None);
        st.go_to("next", None);
        assert_eq!(st.page, 3);
        st.go_to("measure", Some(2));
        assert_eq!(st.page, 2, "document raccourci : on reste sur sa dernière page");
        st.go_to("measure", Some(0));
        assert_eq!((st.page, st.pages), (1, 1));

        st.go_to("measure", Some(4));
        st.go_to("last", None);
        st.apply_option("footer", "x", None);
        assert_eq!(st.page, 4);
        st.apply_option("title", "x", None);
        assert_eq!(st.page, 1, "l'en-tête se voit pendant qu'on l'écrit");
    }

    #[test]
    fn sheet_follows_paper_and_orientation() {
        let mut st = PrintStudioState::default();
        assert_eq!((st.sheet().width, st.sheet().height), (210.0, 297.0));
        st.apply_option("orientation", "landscape", None);
        assert_eq!((st.sheet().width, st.sheet().height), (297.0, 210.0));
        assert_eq!(st.css_page_size(), "A4 landscape");
        st.apply_option("paper", "a5", None);
        for m in ["narrow", "normal", "wide"] {
            st.apply_option("margins", m, None);
            let s = st.sheet();
            assert!(s.text_width() > 100.0 && s.text_height() > 90.0);
            assert!(s.bottom >= 11.0, "la place du pied de page est réservée");
        }
    }
}
