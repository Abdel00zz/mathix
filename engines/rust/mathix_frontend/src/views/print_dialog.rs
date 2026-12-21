//! Fenêtre d'impression : modèles, onglets de réglages et aperçu page par page.
//! Aucun réglage n'est décidé côté navigateur ; il mesure les pages et les affiche.

use crate::actions::{data_action, Action};
use crate::html::{esc, esc_attr, icon};
use crate::views::print::{filter_print_entries, footer_text, render_print_surface, tidy_class, PrintContext};
use crate::views::print_state::{PrintStudioState, ACCENTS, FONT_MAX, FONT_MIN, TABS};

/// Petite feuille dessinée, pour reconnaître d'un coup d'œil un modèle ou un en-tête.
fn sketch(kind: &str) -> String {
    let lines = |x1: f32, x2: f32, ys: &[f32]| -> String {
        ys.iter().map(|y| format!("M{x1} {y}H{x2}")).collect()
    };
    let (thin, bold) = match kind {
        // modèles
        "exam" => (format!("M7 9h9M24 9h9{}", lines(7.0, 33.0, &[25.0, 29.0, 33.0, 41.0, 45.0])), "M13 15h14M7 21h6M7 37h6".to_string()),
        "test" => (
            format!("M7 7h26v11H7zM15 7v11M26 7v11M7 22h15M27 20.5h6v4h-6z{}", lines(7.0, 33.0, &[33.0, 37.0, 41.0, 45.0])),
            "M17.5 12.5h6M7 29h6".to_string(),
        ),
        "seyes" => (
            "M7 9h9M24 9h9M7 25h26v8H7zM7 29h26M12 25v8M7 39h26v8H7zM7 43h26M12 39v8".to_string(),
            "M13 15h14M7 21h12M7 36h12".to_string(),
        ),
        "compact" => (
            format!("M20 14v33{}{}", lines(7.0, 17.5, &[20.0, 23.0, 26.0, 29.0, 36.0, 39.0, 42.0, 45.0]), lines(22.5, 33.0, &[17.0, 20.0, 23.0, 30.0, 33.0, 36.0, 39.0, 45.0])),
            "M7 9h13M7 16h5M7 33h5M22.5 27h5M22.5 42h5".to_string(),
        ),
        // en-têtes (cadrage court)
        "classic" => ("M7 9h10M23 9h10M7 13h26".to_string(), "M12 20h16".to_string()),
        "official" => ("M7 7h26v14H7zM15 7v14M25 7v14M9.500 12h3M9.500 16h3M27.500 12h3M27.500 16h3".to_string(), "M17.500 14h5".to_string()),
        "plain" => ("M25 13h8M7 19h26".to_string(), "M7 12h14".to_string()),
        _ => (lines(7.0, 33.0, &[9.0, 13.0, 17.0, 21.0]), String::new()),
    };
    let short = matches!(kind, "classic" | "official" | "plain" | "none");
    let (h, sheet) = if short {
        (27, r#"<path class="f" d="M3 27V5a2 2 0 0 1 2-2h30a2 2 0 0 1 2 2v22"/>"#)
    } else {
        (54, r#"<rect class="f" x="3" y="3" width="34" height="48" rx="2"/>"#)
    };
    format!(
        r#"<svg class="st-sketch" viewBox="0 0 40 {h}" aria-hidden="true">{sheet}<path d="{thin}"/><path class="b" d="{bold}"/></svg>"#
    )
}

/// Choix exclusif entre quelques valeurs.
fn seg(label: &str, opt: &str, current: &str, choices: &[(&str, &str)]) -> String {
    let act = data_action(Action::PrintOpt);
    let buttons: String = choices
        .iter()
        .map(|(val, txt)| {
            format!(
                r##"<button type="button" {act} data-opt="{opt}" data-val="{val}" aria-pressed="{on}">{txt}</button>"##,
                on = *val == current,
                txt = esc(txt),
            )
        })
        .collect();
    format!(
        r##"<div class="st-pr-fld"><span class="st-pr-lbl" id="st-l-{opt}">{label}</span><div class="st-pr-seg" role="group" aria-labelledby="st-l-{opt}">{buttons}</div></div>"##
    )
}

fn toggle(opt: &str, label: &str, hint: &str, on: bool) -> String {
    format!(
        r##"<label class="st-pr-toggle">
          <span class="st-pr-toggle__txt"><span>{label}</span><small>{hint}</small></span>
          <input type="checkbox" role="switch" {act} data-opt="{opt}"{chk} />
        </label>"##,
        act = data_action(Action::PrintOpt),
        chk = if on { " checked" } else { "" },
    )
}

fn field(opt: &str, label: &str, value: &str, placeholder: &str) -> String {
    format!(
        r##"<label class="st-pr-fld"><span class="st-pr-lbl">{label}</span><input type="text" class="st-pr-inp" {act} data-opt="{opt}" value="{val}" placeholder="{ph}" autocomplete="off" /></label>"##,
        act = data_action(Action::PrintOpt),
        val = esc_attr(value),
        ph = esc_attr(placeholder),
    )
}

fn group(title: &str, body: &str) -> String {
    format!(r##"<section class="st-pr-sec"><h3 class="st-pr-sec__hd">{title}</h3>{body}</section>"##)
}

fn plural(n: usize) -> &'static str {
    if n > 1 { "s" } else { "" }
}

/// Choix des exercices : numéros à toucher et saisie « 1, 3, 5-7 ».
fn range_field(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let (entries, info) = filter_print_entries(ctx, st);
    let (count, total) = (entries.len(), ctx.entries.len());
    let has_err = info.active && (!info.invalid_tokens.is_empty() || count == 0);
    let hint = if !info.active {
        format!("Les {total} exercices. Touchez un numéro pour l’écarter, ou écrivez par exemple 1, 3, 5-7.")
    } else if !info.invalid_tokens.is_empty() {
        let sample = info.invalid_tokens.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
        format!("Non compris : {sample}. Écrivez par exemple 1, 3, 5-7.")
    } else if count == 0 {
        let nums = || ctx.entries.iter().map(|e| e.num);
        format!("Aucun exercice à ces numéros : ils vont de {} à {}.", nums().min().unwrap_or(1), nums().max().unwrap_or(1))
    } else if !info.missing_nums.is_empty() {
        let miss = info.missing_nums.iter().take(4).map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
        format!("{count} exercice{} retenu{}. Introuvable : {miss}.", plural(count), plural(count))
    } else {
        format!("{count} exercice{} sur {total}.", plural(count))
    };
    let act = data_action(Action::PrintOpt);
    let chips: String = ctx
        .entries
        .iter()
        .map(|e| {
            format!(
                r##"<button type="button" class="st-pr-chip" {act} data-opt="exercise" data-val="{n}" aria-pressed="{on}" aria-label="Exercice {n}">{n}</button>"##,
                n = e.num,
                on = info.selected.contains(&e.num),
            )
        })
        .collect();
    format!(
        r##"<div class="st-pr-fld">
          <label class="st-pr-lbl" for="st-pr-range-inp">Exercices à imprimer</label>
          <div class="st-pr-chips" role="group" aria-label="Exercices à imprimer">{chips}</div>
          <input id="st-pr-range-inp" type="text" class="st-pr-inp" {act} data-opt="exerciseRange" value="{val}" placeholder="Tous" autocomplete="off" spellcheck="false" aria-invalid="{has_err}" aria-describedby="st-pr-range-hint" />
          <p id="st-pr-range-hint" class="st-pr-hint{cls}">{hint}</p>
        </div>"##,
        val = esc_attr(&st.exercise_range),
        cls = if has_err { " is-err" } else { "" },
        hint = esc(&hint),
    )
}

fn content_panel(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let count = filter_print_entries(ctx, st).0.len();
    let mut choice = String::new();
    if ctx.can_scope_all {
        choice.push_str(&seg("Portée", "scope", &st.scope, &[("current", "Cet exercice"), ("all", &ctx.scope_all_label)]));
        if st.scope == "all" && ctx.entries.len() > 1 {
            choice.push_str(&range_field(ctx, st));
        }
    }
    let mut version = seg("Version", "mode", &st.mode, &[("statement", "Énoncé"), ("hints", "Indices"), ("worksheet", "Rédaction")]);
    if st.mode == "worksheet" {
        version.push_str(&seg("Réglure des cadres", "answerStyle", &st.answer_style, &[
            ("grid", "Carreaux"), ("slate", "Lignes"), ("seyes", "Seyès"), ("dotted", "Points"), ("blank", "Blanc"),
        ]));
        version.push_str(&seg("Hauteur des cadres", "answerHeight", &st.answer_height, &[
            ("short", "Courte"), ("medium", "Moyenne"), ("tall", "Grande"),
        ]));
    }
    version.push_str(&toggle("showPoints", "Barème", "Points de chaque question, s’ils sont connus", st.show_points));
    version.push_str(&toggle("showTitles", "Sujet de l’exercice", "Écrit à côté de son numéro", st.show_titles));

    let mut cuts = toggle("keepTogether", "Ne pas couper un exercice", "Il passe entier à la page suivante", st.keep_together);
    if count > 1 {
        cuts.push_str(&toggle("pageBreak", "Un exercice par page", "Chaque exercice ouvre une feuille", st.page_break_per_ex));
    }
    let first = if choice.is_empty() { String::new() } else { group("Exercices", &choice) };
    format!("{first}{}{}", group("Texte", &version), group("Coupures", &cuts))
}

fn page_panel(st: &PrintStudioState) -> String {
    let s = st.sheet();
    let paper = format!(
        "{}{}{}",
        seg("Papier", "paper", &st.paper, &[("a4", "A4"), ("a5", "A5"), ("letter", "Lettre US")]),
        seg("Orientation", "orientation", &st.orientation, &[("portrait", "Portrait"), ("landscape", "Paysage")]),
        seg("Marges", "margins", &st.margins, &[("narrow", "Étroites"), ("normal", "Normales"), ("wide", "Larges")]),
    );
    let mm = |v: f64| format!("{v:.1}").trim_end_matches(".0").replace('.', ",");
    let paper = format!(r##"{paper}<p class="st-pr-hint">Zone de texte : {} × {} mm.</p>"##, mm(s.text_width()), mm(s.text_height()));

    let mut layout = seg("Colonnes", "columns", &st.columns.to_string(), &[("1", "Une"), ("2", "Deux")]);
    if st.columns == 2 {
        layout.push_str(&toggle("columnRule", "Filet entre les colonnes", "Trait vertical fin", st.column_rule));
    }
    let act = data_action(Action::PrintOpt);
    layout.push_str(&format!(
        r##"<div class="st-pr-fld"><span class="st-pr-lbl" id="st-l-fontSize">Taille du texte</span>
          <div class="st-pr-step" role="group" aria-labelledby="st-l-fontSize">
            <button type="button" {act} data-opt="fontSize" data-val="down" aria-label="Réduire"{min}>−</button>
            <output>{size} pt</output>
            <button type="button" {act} data-opt="fontSize" data-val="up" aria-label="Agrandir"{max}>+</button>
          </div></div>"##,
        size = st.font_size.to_string().replace('.', ","),
        min = if st.font_size <= FONT_MIN { " disabled" } else { "" },
        max = if st.font_size >= FONT_MAX { " disabled" } else { "" },
    ));
    layout.push_str(&seg("Interligne", "lineSpacing", &st.line_spacing, &[("tight", "Serré"), ("normal", "Normal"), ("airy", "Aéré")]));
    format!("{}{}", group("Feuille", &paper), group("Composition", &layout))
}

fn header_panel(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let act = data_action(Action::PrintOpt);
    let cards: String = [("classic", "Classique"), ("official", "Officiel"), ("plain", "Épuré"), ("none", "Aucun")]
        .iter()
        .map(|(val, label)| {
            format!(
                r##"<button type="button" class="st-pr-card" {act} data-opt="headerStyle" data-val="{val}" aria-pressed="{on}">{ico}<span>{label}</span></button>"##,
                on = st.header_style == *val,
                ico = sketch(val),
            )
        })
        .collect();
    let model = format!(r##"<div class="st-pr-cards" role="group" aria-label="Modèle d’en-tête">{cards}</div>"##);

    let texts = if st.header_style == "none" {
        r##"<p class="st-pr-hint">Choisissez un en-tête pour y écrire l’établissement, le titre ou la durée.</p>"##.to_string()
    } else {
        let title = math_engine::analyze::plain_title(&ctx.doc_title);
        let known = |prefix: &str| {
            ctx.details.iter().find_map(|d| d.strip_prefix(prefix)).unwrap_or("").trim().to_string()
        };
        let duration = known("Durée :");
        // L'épuré n'a pas de place pour l'établissement ni l'enseignant.
        let origin = if st.header_style == "plain" {
            String::new()
        } else {
            format!(
                r##"<div class="st-pr-duo">{}{}</div>"##,
                field("school", "Établissement", &st.school, "Mathix"),
                field("teacher", "Enseignant", &st.teacher, "Mathématiques"),
            )
        };
        format!(
            r##"{}{origin}{}<div class="st-pr-duo">{}{}</div>{}"##,
            field("title", "Titre", &st.title, &title),
            field("className", "Classe", &st.class_name, &tidy_class(&ctx.class_label)),
            field("duration", "Durée", &st.duration, if duration.is_empty() { "2 h" } else { &duration }),
            field("date", "Date", &st.date, "12 janvier 2027"),
            field("note", "Consigne", &st.note, "Calculatrice non programmable autorisée"),
        )
    };
    let student = format!(
        "{}{}",
        toggle("showStudentLine", "Nom, classe et date", "Lignes à remplir par l’élève", st.show_student_line),
        toggle("showGrade", "Case de la note", "Sur 20, ou sur le total du barème", st.show_grade),
    );
    format!("{}{}{}", group("Modèle", &model), group("Textes", &texts), group("Élève", &student))
}

fn style_panel(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let act = data_action(Action::PrintOpt);
    let swatches: String = ACCENTS
        .iter()
        .map(|(val, label, css)| {
            format!(
                r##"<button type="button" class="st-pr-ink" {act} data-opt="accent" data-val="{val}" aria-pressed="{on}" style="--ink-c:{css}"><i></i>{label}</button>"##,
                on = st.accent == *val,
            )
        })
        .collect();
    let look = format!(
        r##"{}{}<div class="st-pr-fld"><span class="st-pr-lbl" id="st-l-accent">Couleur</span><div class="st-pr-inks" role="group" aria-labelledby="st-l-accent">{swatches}</div></div>"##,
        seg("Caractères", "font", &st.font, &[("serif", "Livre"), ("sans", "Moderne")]),
        seg("Numéro des exercices", "numberStyle", &st.number_style, &[("solid", "Plein"), ("outline", "Contour"), ("plain", "Sobre")]),
    );
    let mut foot = toggle("showPageNumbers", "Numéros de page", "« 1 / 3 » en bas à droite", st.show_page_numbers);
    foot.push_str(&toggle("showFooter", "Mention en bas de page", "En bas à gauche de chaque page", st.show_footer));
    if st.show_footer {
        let mut bare = st.clone();
        bare.footer.clear();
        foot.push_str(&field("footer", "Texte de la mention", &st.footer, &footer_text(ctx, &bare)));
    }
    format!("{}{}", group("Apparence", &look), group("Pied de page", &foot))
}

/// Pied de page dessiné dans l'aperçu ; à l'impression, il vient de `@page`.
pub fn render_preview_footer(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let num = if st.show_page_numbers { r#"<b data-pv-foot-num></b>"# } else { "" };
    format!("<span>{}</span>{num}", esc(&footer_text(ctx, st)))
}

/// Résumé affiché à côté du bouton d'impression.
fn summary(ctx: &PrintContext, st: &PrintStudioState) -> (String, bool) {
    let (entries, info) = filter_print_entries(ctx, st);
    let (count, total) = (entries.len(), ctx.entries.len());
    let head = if ctx.missing_count > 0 && st.scope == "all" {
        format!("Chargement de {} exercice{}…", ctx.missing_count, plural(ctx.missing_count))
    } else if info.active {
        format!("{count} sur {total} exercice{}", plural(total))
    } else {
        format!("{count} exercice{}", plural(count))
    };
    (format!("{head} · {} · {}", st.mode_label(), st.paper_label()), count == 0)
}

pub fn render_print_modal_html(ctx: &PrintContext, st: &PrintStudioState) -> String {
    let s = st.sheet();
    let act_opt = data_action(Action::PrintOpt);
    let act_preset = data_action(Action::PrintPreset);
    let act_nav = data_action(Action::PrintNav);
    let act_close = data_action(Action::PrintClose);

    let presets: String = [("exam", "Sujet"), ("test", "Devoir"), ("seyes", "Cahier"), ("compact", "Compact")]
        .iter()
        .map(|(val, label)| {
            format!(
                r##"<button type="button" class="st-pr-preset" {act_preset} data-preset="{val}" aria-pressed="{on}">{ico}<span>{label}</span></button>"##,
                on = st.preset_active(val),
                ico = sketch(val),
            )
        })
        .collect();

    let tabs: String = TABS
        .iter()
        .map(|(id, label, ico)| {
            let on = st.tab == *id;
            format!(
                r##"<button type="button" role="tab" id="st-tab-{id}" class="st-pr-tab" {act_opt} data-opt="tab" data-val="{id}" aria-selected="{on}" aria-controls="st-pr-panel" tabindex="{ti}">{ico}<span>{label}</span></button>"##,
                ti = if on { "0" } else { "-1" },
                ico = icon(ico, 15, ""),
            )
        })
        .collect();
    let panel = match st.tab.as_str() {
        "page" => page_panel(st),
        "header" => header_panel(ctx, st),
        "style" => style_panel(ctx, st),
        _ => content_panel(ctx, st),
    };

    let nav = |to: &str, label: &str, ico: &str| {
        format!(r##"<button type="button" class="st-pv-btn" {act_nav} data-to="{to}" aria-label="{label}" title="{label}">{}</button>"##, icon(ico, 16, ""))
    };
    let zoom = |val: &str, label: &str| {
        format!(
            r##"<button type="button" {act_opt} data-opt="zoom" data-val="{val}" aria-pressed="{}">{label}</button>"##,
            st.zoom == val
        )
    };
    let (sum, empty) = summary(ctx, st);

    format!(
        r##"<div class="st-print-modal__shell" lang="fr" dir="ltr">
          <header class="st-print-modal__head">
            <div class="st-print-modal__head-txt">
              <h2 class="st-print-modal__title">Imprimer</h2>
              <p class="st-print-modal__sub">{sub}</p>
            </div>
            <div class="st-print-modal__head-acts">
              <button type="button" class="btn sm st-print-modal__toggle-pv" {act_pv}>{pv_lbl}</button>
              <button type="button" class="close-x" {act_close} aria-label="Fermer" title="Fermer">{ico_x}</button>
            </div>
          </header>

          <div class="st-print-modal__grid{mob}">
            <aside class="st-print-modal__aside" aria-label="Réglages d’impression">
              <div class="st-pr-presets" role="group" aria-label="Modèles de feuille">{presets}</div>
              <div class="st-pr-tabs" role="tablist" aria-label="Réglages">{tabs}</div>
              <div class="st-pr-panel" id="st-pr-panel" role="tabpanel" aria-labelledby="st-tab-{tab}" data-tab="{tab}">{panel}</div>
            </aside>

            <div class="st-print-modal__preview">
              <div class="st-pv-viewport" data-zoom="{zoom_v}">
                <div class="st-pv-holder">
                  <div class="st-pv-page print-preview" data-page="{page}" data-w="{w}" data-h="{h}" style="--pw:{w}mm;--ph:{h}mm;--pt:{mt}mm;--ps:{ms}mm;--pb:{mb}mm">
                    <div class="st-pv-flow">{surface}</div>
                    <div class="st-pv-foot" lang="fr">{foot}</div>
                  </div>
                </div>
              </div>
              <div class="st-pv-bar">
                <div class="st-pv-nav" role="group" aria-label="Pages">{n_prev}<span class="st-pv-num" data-pv-pages aria-live="polite">…</span>{n_next}</div>
                <div class="st-pr-seg st-pv-zoom" role="group" aria-label="Taille de l’aperçu">{z_page}{z_width}</div>
              </div>
            </div>
          </div>

          <footer class="st-print-modal__foot">
            <button type="button" class="btn st-print-modal__reset" {act_preset} data-preset="reset">{ico_reset} Réinitialiser</button>
            <span class="st-print-modal__sum">{sum}</span>
            <div class="st-print-modal__foot-right">
              <button type="button" class="btn st-print-modal__cancel" {act_close}>Annuler</button>
              <button type="button" class="btn primary" {act_confirm}{disabled}>{ico_print} Imprimer ou PDF</button>
            </div>
          </footer>
        </div>"##,
        act_pv = data_action(Action::PrintTogglePv),
        act_confirm = data_action(Action::PrintConfirm),
        sub = esc(&math_engine::analyze::plain_title(&ctx.doc_title)),
        pv_lbl = if st.mobile_preview { "Réglages" } else { "Aperçu" },
        mob = if st.mobile_preview { " is-mob-pv" } else { "" },
        tab = st.tab,
        zoom_v = st.zoom,
        page = st.page,
        w = s.width,
        h = s.height,
        mt = s.top,
        ms = s.side,
        mb = s.bottom,
        surface = render_print_surface(ctx, st),
        foot = render_preview_footer(ctx, st),
        n_prev = nav("prev", "Page précédente", "chevron-left"),
        n_next = nav("next", "Page suivante", "chevron-right"),
        z_page = zoom("page", "Page entière"),
        z_width = zoom("width", "Largeur"),
        sum = esc(&sum),
        disabled = if empty { " disabled" } else { "" },
        ico_x = icon("xmark", 18, ""),
        ico_reset = icon("refresh", 14, ""),
        ico_print = icon("print", 16, ""),
    )
}
