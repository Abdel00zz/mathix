//! Rendu élève des fiches « Révision express » (`"format": "express"`).
//!
//! La leçon se lit comme une page de livre, d'un seul tenant : formules et figures
//! numérotées à la suite, trous à toucher ou à choisir, une solution par étapes repliée
//! sous chaque application, sommaire sur le côté. Le HTML produit ici est statique ; `assets/js/express/runtime.js` lui donne vie (trous, corrections, bulles,
//! figures). Format : `doc/guides/FORMAT_EXPRESS.md`.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt::Write;

use json_engine::express::{self, read_group, scan_blanks, section_letter, BlankRef};
use serde_json::{json, Map, Value};

use crate::html::{esc, esc_attr};
use crate::math_html::{french_spacing, prepare_tex, resolve_media_src, sanitize_css_len, tex_slot, try_render_tkztab};

/// Version de vendor/mathix-tikz : dans l'URL, pour qu'un navigateur ne garde jamais une ancienne
/// réponse (/vendor/ est servi « immutable », y compris une erreur 404).
pub(crate) const TIKZ_V: &str = "2.1.0";

/// Ce que la vue doit savoir de la fiche ouverte, en plus du document.
pub struct ExpressPage<'a> {
    pub class_id: &'a str,
    pub chapter_id: &'a str,
    pub path: &'a str,
    pub root_prefix: &'a str,
    /// Identifiants de progression (`b:<hash>:<bloc>:<nom>`) déjà révélés.
    pub revealed: Vec<String>,
    /// Figures déclarées dans le manifeste du chapitre : id → chemin du fichier `.tikz`.
    pub figures: BTreeMap<String, String>,
    pub pct: u64,
    pub pct_tip: &'a str,
    pub stage: &'a str,
    /// Aperçu du Studio : ni progression ni mémoire élève, ancres `data-sync` pour l'éditeur.
    pub preview: bool,
}

/// Ajoute `data-sync="{key}"` à la première balise d'un fragment (aperçu Studio).
fn with_sync(html: String, key: &str) -> String {
    match html.find(|c: char| c == ' ' || c == '>') {
        Some(i) if html.starts_with('<') => format!("{} data-sync=\"{key}\"{}", &html[..i], &html[i..]),
        _ => html,
    }
}

/* ── Icônes de la page ──────────────────────────────────────────────────── */

fn ic(d: &str, cls: &str) -> String {
    format!(r#"<svg class="ic {cls}" viewBox="0 0 24 24" aria-hidden="true"><path d="{d}"/></svg>"#)
}
const P_PREV: &str = "M20 12H4M10.5 5.5L4 12l6.5 6.5";
const P_CLOSE: &str = "M6 6l12 12M18 6L6 18";
const P_RESET: &str = "M4.5 12a7.5 7.5 0 1 0 2.2-5.3M4.5 4.5v3.2h3.2";
const P_LIST: &str = "M4 6.5h16M4 12h16M4 17.5h16";
const P_DOTS: &str = "M5.5 12h.01M12 12h.01M18.5 12h.01";
const P_SHARE: &str = "M12 14.5V3.5M8 7.5l4-4 4 4M6.5 11H6a1.5 1.5 0 0 0-1.5 1.5v6A1.5 1.5 0 0 0 6 20h12a1.5 1.5 0 0 0 1.5-1.5v-6A1.5 1.5 0 0 0 18 11h-.5";
const P_PRINT: &str = "M7 9V4h10v5M7 17H5.5A1.5 1.5 0 0 1 4 15.5v-5A1.5 1.5 0 0 1 5.5 9h13a1.5 1.5 0 0 1 1.5 1.5v5a1.5 1.5 0 0 1-1.5 1.5H17M7 14h10v6H7z";

/// Menu « … » de la fiche : réglages de lecture puis actions (impression, partage,
/// remise à zéro). Popover natif ; comportement dans express/runtime.js.
fn options_html() -> String {
    format!(
        r#"<div id="xp-options" class="xp-options" popover role="menu" aria-label="Options de la fiche"><p class="xo-tete" aria-hidden="true">Options de la fiche</p><div class="xo-ligne" role="group" aria-label="Taille du texte"><span class="xo-g"><span class="glyphe" aria-hidden="true">Aa</span>Taille du texte</span><span class="xo-pas"><button type="button" role="menuitem" data-xo-z="-1" aria-label="Réduire le texte">−</button><output data-xo-zv aria-live="polite">100 %</output><button type="button" role="menuitem" data-xo-z="1" aria-label="Agrandir le texte">+</button></span></div><button type="button" role="menuitemcheckbox" class="xo-item" data-xo-ar aria-checked="true"><span class="glyphe ar-g" lang="ar" aria-hidden="true">ع</span><span class="xo-l">Traduction arabe</span><span class="xo-switch" aria-hidden="true"></span></button><hr><button type="button" role="menuitem" class="xo-item" data-xo-share>{}<span class="xo-l">Partager la fiche</span></button><button type="button" role="menuitem" class="xo-item" data-xo-print>{}<span class="xo-l">Imprimer</span><kbd data-xo-kbd>Ctrl P</kbd></button><hr><button type="button" role="menuitem" class="xo-item xo-raz" data-xp-reset>{}<span class="xo-l">Recommencer les trous</span></button></div>"#,
        ic(P_SHARE, ""),
        ic(P_PRINT, ""),
        ic(P_RESET, "")
    )
}
const CASE: &str = r#"<span class="case"><svg viewBox="0 0 16 16" aria-hidden="true"><polyline points="3.5 8.5 6.8 11.8 13 4.8"/></svg></span>"#;

fn ar_badge(s: &str, tag: &str, c: &Ctx) -> String {
    if s.trim().is_empty() {
        return String::new();
    }
    format!(r#"<{tag} class="ar badge" lang="ar" dir="rtl">{}</{tag}>"#, mk(s, c))
}

/* ── Contexte des trous ─────────────────────────────────────────────────── */

/// Contexte de rendu d'un bloc : réglages de ses trous et préfixe de progression.
struct Ctx<'a> {
    trous: Option<&'a Map<String, Value>>,
    /// `b:<hash>:<bloc>:` pour les trous du cours ; absent dans une correction.
    bid_prefix: Option<String>,
}

impl Ctx<'_> {
    fn plain() -> Ctx<'static> {
        Ctx { trous: None, bid_prefix: None }
    }
    fn solution(&self) -> Ctx<'_> {
        Ctx { trous: self.trous, bid_prefix: None }
    }
}

const SIZES: [&str; 5] = ["xs", "sm", "md", "lg", "xl"];

/// Un trou : une ligne à toucher (`clic`) ou une pastille qui ouvre des choix (`choix`).
fn blank_html(b: &BlankRef, c: &Ctx, math: bool) -> String {
    let id = b.id.clone().unwrap_or_default();
    let meta = c.trous.and_then(|t| t.get(&id)).unwrap_or(&Value::Null);
    let choix: Vec<&str> = meta["choix"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let size = meta["taille"].as_str().filter(|s| SIZES.contains(s)).unwrap_or("md");
    let mut attrs = format!(r#" data-id="{}" data-ans="{}""#, esc_attr(&id), esc_attr(b.answer.trim()));
    if let Some(p) = &c.bid_prefix {
        let _ = write!(attrs, r#" data-bid="{}""#, esc_attr(&format!("{p}{id}")));
    }
    if math {
        attrs.push_str(r#" data-tex="1""#);
    }
    if let Some(h) = meta["indice"].as_str().filter(|h| !h.trim().is_empty()) {
        let _ = write!(attrs, r#" data-hint="{}""#, esc_attr(h));
    }
    if let Some(e) = meta["erreurs"].as_object().filter(|e| !e.is_empty()) {
        let _ = write!(attrs, r#" data-err="{}""#, esc_attr(&Value::Object(e.clone()).to_string()));
    }
    let body = if choix.is_empty() {
        format!(r#"<button type="button" class="blank-input size-{size}" data-mode="clic" aria-label="Trou : toucher pour voir la réponse" title="Voir la réponse"{attrs}>?</button>"#)
    } else {
        let mut all = vec![b.answer.trim()];
        all.extend(choix);
        let list = serde_json::to_string(&all).unwrap_or_default();
        format!(
            r#"<button type="button" class="blank-input size-{size}" data-mode="choix" aria-label="Trou : choisir la réponse" title="Choisir" aria-haspopup="true" aria-expanded="false" data-choices="{}"{attrs}>···</button>"#,
            esc_attr(&list)
        )
    };
    format!(r#"<span class="blank-wrap">{body}</span>"#)
}

/* ── Texte balisé ───────────────────────────────────────────────────────── */

/// Le trou commence-t-il à l'intérieur d'un groupe de la formule (`\boxed{…}`, `\frac{…}{…}`,
/// `\left( … \right)`, environnement…) ? Couper la formule à cet endroit la casserait.
fn blank_nested(tex: &str, at: usize) -> bool {
    let b = tex.as_bytes();
    let mut depth = 0i32;
    let mut i = 0;
    while i < at {
        match b[i] {
            b'\\' => {
                let name: String = tex[i + 1..].chars().take_while(char::is_ascii_alphabetic).collect();
                match name.as_str() {
                    "left" | "begin" => depth += 1,
                    "right" | "end" => depth -= 1,
                    _ => {}
                }
                i += 1 + name.len().max(1);
                continue;
            }
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    depth > 0
}

/// Formule en ligne, coupée autour de ses trous : chaque morceau est un emplacement KaTeX.
/// Quand un trou est pris dans un groupe, la formule reste entière : le runtime la rend
/// lui-même, trous compris (`.xp-mf`), et les boutons des trous restent dans le DOM.
/// Longueur approchée d'une formule à l'écran : une commande compte pour un signe.
fn longueur_visible(tex: &str) -> usize {
    let mut n = 0;
    let mut it = tex.chars().peekable();
    while let Some(ch) = it.next() {
        match ch {
            '\\' => {
                while it.next_if(char::is_ascii_alphabetic).is_some() {}
                n += 1;
            }
            '{' | '}' | '^' | '_' | ' ' => {}
            _ => n += 1,
        }
    }
    n
}

fn math_html(tex: &str, c: &Ctx, pre: &str) -> String {
    let blanks = scan_blanks(tex);
    if blanks.is_empty() {
        if tex.trim().is_empty() {
            return String::new();
        }
        let slot = tex_slot(&format!("{pre}{tex}"), false);
        // Une formule courte au fil du texte ne se coupe pas en fin de ligne.
        return if pre.is_empty() && longueur_visible(tex) <= 20 { format!(r#"<span class="court">{slot}</span>"#) } else { slot };
    }
    if blanks.iter().any(|b| blank_nested(tex, b.start)) {
        let mut out = format!(r#"<span class="xp-mf" data-tex="{}"><span class="xp-mk"></span>"#, esc_attr(&prepare_tex(&format!("{pre}{tex}"))));
        for b in &blanks {
            out.push_str(&blank_html(b, c, true));
        }
        out.push_str("</span>");
        return out;
    }
    let mut out = String::new();
    let mut last = 0;
    for b in &blanks {
        let piece = &tex[last..b.start];
        if !piece.trim().is_empty() {
            out.push_str(&tex_slot(&format!("{pre}{piece}"), false));
        }
        out.push_str(&blank_html(b, c, true));
        last = b.end;
    }
    let tail = &tex[last..];
    if !tail.trim().is_empty() {
        out.push_str(&tex_slot(&format!("{pre}{tail}"), false));
    }
    out
}

/// Fin d'une formule `$…$` ouverte en `open` (les `\$` ne ferment pas).
fn math_end(s: &str, open: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut i = open + 1;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 2,
            b'$' => return Some(i),
            _ => i += 1,
        }
    }
    None
}

fn flush_text(buf: &mut String, out: &mut String) {
    if !buf.is_empty() {
        out.push_str(&french_spacing(&esc(buf)));
        buf.clear();
    }
}

/// Texte balisé → HTML : `$…$`, `\blank[id]{…}`, `\mot{k}{…}`, `\terme{k}{…}`,
/// `\textbf`, `\emph`, `~`. Tout le reste est du texte échappé.
fn mk(s: &str, c: &Ctx) -> String {
    mk_avec(s, c, "")
}

/// Texte d'une formule centrée : les fractions gardent leur grande taille.
fn mk_display(s: &str, c: &Ctx) -> String {
    mk_avec(s, c, "\\displaystyle ")
}

fn mk_avec(s: &str, c: &Ctx, pre: &str) -> String {
    let mut out = String::with_capacity(s.len() + 32);
    let mut buf = String::new();
    let mut i = 0;
    while i < s.len() {
        let ch = s[i..].chars().next().unwrap_or(' ');
        match ch {
            '$' => {
                if let Some(end) = math_end(s, i) {
                    flush_text(&mut buf, &mut out);
                    out.push_str(&math_html(&s[i + 1..end], c, pre));
                    i = end + 1;
                    continue;
                }
                buf.push('$');
            }
            '~' => buf.push('\u{a0}'),
            '\\' => {
                let rest = &s[i + 1..];
                let name: String = rest.chars().take_while(char::is_ascii_alphabetic).collect();
                let after = i + 1 + name.len();
                match name.as_str() {
                    "blank" => {
                        if let Some(b) = scan_blanks(&s[i..]).into_iter().next().filter(|b| b.start == 0) {
                            flush_text(&mut buf, &mut out);
                            out.push_str(&blank_html(&b, c, false));
                            i += b.end;
                            continue;
                        }
                    }
                    "mot" | "terme" => {
                        if let Some((key, k_end)) = read_group(s, after)
                            && let Some((txt, t_end)) = read_group(s, k_end)
                        {
                            flush_text(&mut buf, &mut out);
                            let (cls, attr) = if name == "mot" { ("mot-ar", "data-m") } else { ("terme", "data-g") };
                            let _ = write!(
                                out,
                                r#"<span class="{cls}" role="button" tabindex="0" {attr}="{}">{}</span>"#,
                                esc_attr(key.trim()),
                                mk(&txt, c)
                            );
                            i = t_end;
                            continue;
                        }
                    }
                    "textbf" | "emph" | "textit" => {
                        if let Some((txt, end)) = read_group(s, after) {
                            flush_text(&mut buf, &mut out);
                            let tag = if name == "textbf" { "b" } else { "em" };
                            let _ = write!(out, "<{tag}>{}</{tag}>", mk(&txt, c));
                            i = end;
                            continue;
                        }
                    }
                    "" => {
                        let next = rest.chars().next();
                        match next {
                            Some('\\') => {
                                flush_text(&mut buf, &mut out);
                                out.push_str("<br>");
                                i += 2;
                                continue;
                            }
                            Some(n @ ('$' | '{' | '}' | '%' | '&' | '#' | '_' | '~')) => {
                                buf.push(n);
                                i += 2;
                                continue;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
                buf.push('\\');
            }
            _ => buf.push(ch),
        }
        i += ch.len_utf8();
    }
    flush_text(&mut buf, &mut out);
    out
}

fn text_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/* ── Figures ────────────────────────────────────────────────────────────── */

/// Ce que partagent les éléments d'une fiche : la page, et les compteurs de la leçon
/// (formules et figures numérotées à la suite, d'une section à l'autre).
struct Figs<'a> {
    page: &'a ExpressPage<'a>,
    formules: Cell<usize>,
    figures: Cell<usize>,
    /// Vrai dans le cours, faux dans une application : seules les formules du cours sont numérotées.
    cours: Cell<bool>,
}

impl<'a> Figs<'a> {
    fn new(page: &'a ExpressPage<'a>) -> Self {
        Figs { page, formules: Cell::new(0), figures: Cell::new(0), cours: Cell::new(true) }
    }
    fn formule(&self) -> Option<usize> {
        self.cours.get().then(|| {
            self.formules.set(self.formules.get() + 1);
            self.formules.get()
        })
    }
    /// Légende numérotée : « Figure 3 : … ».
    fn legende(&self, tag: &str, texte: &str) -> String {
        if texte.trim().is_empty() {
            return String::new();
        }
        self.figures.set(self.figures.get() + 1);
        format!(r#"<{tag} class="legende"><b>Figure {}&#8239;:</b> <em>{}</em></{tag}>"#, self.figures.get(), mk(texte, &Ctx::plain()))
    }
    fn chapter_dir(&self) -> String {
        format!("data/{}/{}", self.page.class_id, self.page.chapter_id)
    }
    /// Fichier TikZ d'une figure : chemin du manifeste, sinon `figures/<ref>.tikz`.
    /// Un manifeste publié avant le passage à TikZ donne encore un chemin en `.js`.
    fn tikz_url(&self, r: &str, explicit: &str) -> String {
        let rel = if !explicit.trim().is_empty() {
            explicit.to_string()
        } else {
            self.page.figures.get(r).cloned().unwrap_or_else(|| format!("figures/{r}.tikz"))
        };
        let rel = rel.strip_suffix(".js").map(|b| format!("{b}.tikz")).unwrap_or(rel);
        resolve_media_src(&rel, &self.chapter_dir(), self.page.root_prefix)
    }
}

fn aspect_css(raw: &str) -> Option<String> {
    let t = raw.trim().replace(':', "/");
    let ok = !t.is_empty() && t.chars().all(|c| c.is_ascii_digit() || matches!(c, '/' | '.' | ' '));
    ok.then(|| format!("aspect-ratio:{t};"))
}

fn fig_box(it: &Value, f: &Figs, extra_cls: &str) -> String {
    let r = text_of(it, "ref");
    let kind = express::figure_kind(it);
    let alt = text_of(it, "alt");
    let mut box_style = String::new();
    if let Some(w) = it["width"].as_str().and_then(sanitize_css_len) {
        let _ = write!(box_style, "width:{w};");
    } else if let Some(w) = it["width"].as_f64() {
        let _ = write!(box_style, "width:{w}px;");
    }
    let mut stage_style = match &it["aspect"] {
        Value::Number(n) => n.as_f64().filter(|x| (0.2..=5.0).contains(x)).map(|x| format!("aspect-ratio:{x};")).unwrap_or_default(),
        v => v.as_str().and_then(aspect_css).unwrap_or_default(),
    };
    let framed = it["frame"].as_bool();
    let legend = f.legende("p", text_of(it, "legend"));
    let style_attr = |s: &str| if s.is_empty() { String::new() } else { format!(r#" style="{s}""#) };
    if kind == "tikz" {
        if framed == Some(false) {
            stage_style.push_str("border:0;");
        }
        // Le code écrit dans la fiche passe avant le fichier du chapitre.
        let code = text_of(it, "code");
        let source = if code.trim().is_empty() {
            let src = f.tikz_url(r, if text_of(it, "src").ends_with(".tikz") { text_of(it, "src") } else { "" });
            format!(r#"data-src="{}""#, esc_attr(&src))
        } else {
            format!(r#"data-code="{}""#, esc_attr(code).replace('\n', "&#10;"))
        };
        format!(
            r#"<div class="fig-box{extra_cls}" data-kind="tikz" data-fig="{}" {source}{}><div class="stage"{}><div class="xp-tikz" role="img" aria-label="{}"></div></div><div class="pied"></div>{legend}</div>"#,
            esc_attr(r),
            style_attr(&box_style),
            style_attr(&stage_style),
            esc_attr(alt)
        )
    } else {
        let src = resolve_media_src(text_of(it, "src"), &f.chapter_dir(), f.page.root_prefix);
        if framed != Some(true) {
            stage_style.push_str("border:0;");
        }
        let fit = match it["fit"].as_str() {
            Some("cover") => " object-fit:cover;",
            _ => "",
        };
        let zoom = if it["zoomable"].as_bool() == Some(true) { r#" data-zoomable="1""# } else { "" };
        format!(
            r#"<div class="fig-box fig-box--media{extra_cls}"{}><div class="stage stage--media"{}><img src="{}" alt="{}" loading="lazy" decoding="async"{zoom}{}></div>{legend}</div>"#,
            style_attr(&box_style),
            style_attr(&stage_style),
            esc_attr(&src),
            esc_attr(alt),
            if fit.is_empty() { String::new() } else { format!(r#" style="{}""#, fit.trim()) }
        )
    }
}

/// Figure : une seule, ou un rang de deux ou trois. Réglages : largeur, alignement,
/// habillage (`float`), proportions (`aspect`), cadre, légende.
fn figure_html(v: &Value, f: &Figs) -> String {
    let items: Vec<&Value> = v["items"].as_array().map(|a| a.iter().collect()).unwrap_or_else(|| vec![v]);
    if items.is_empty() {
        return String::new();
    }
    let n = items.len().clamp(1, 3);
    let mut cls = format!("fig n{n}");
    match v["align"].as_str() {
        Some("left") => cls.push_str(" fig--left"),
        Some("right") => cls.push_str(" fig--right"),
        _ => {}
    }
    match v["float"].as_str() {
        Some("left") => cls.push_str(" fig--float-left"),
        Some("right") => cls.push_str(" fig--float-right"),
        _ => {}
    }
    let boxes: String = items.iter().map(|it| fig_box(it, f, "")).collect();
    let caption = f.legende("figcaption", text_of(v, "caption"));
    format!(r#"<figure class="{cls}"><div class="rang">{boxes}</div>{caption}</figure>"#)
}

/* ── Éléments ───────────────────────────────────────────────────────────── */

/// Formule centrée, son nom au-dessus et son numéro à droite, comme dans un livre.
/// `"encadre": true` entoure les formules essentielles de la leçon.
fn formule_html(v: &Value, c: &Ctx, f: &Figs) -> String {
    let (label, text) = (text_of(v, "label"), text_of(v, "text"));
    let mut out = String::from(r#"<div class="formule">"#);
    let l = label.trim().trim_end_matches(':').trim_end();
    if !l.is_empty() {
        // Le nom ouvre une ligne : majuscule, sauf s'il commence par une formule ou une macro.
        let mut lettres = l.chars();
        let l = &match lettres.next() {
            Some(a) if a.is_lowercase() => a.to_uppercase().chain(lettres).collect::<String>(),
            _ => l.to_string(),
        };
        let _ = write!(out, "<p class=\"nom-f\">{}\u{202f}:</p>", mk(l, c));
    }
    let _ = write!(out, r#"<div class="eq{}"><div><span>{}</span></div>"#, if v["encadre"].as_bool() == Some(true) { " encadre" } else { "" }, mk_display(text, c));
    if let Some(n) = f.formule() {
        let _ = write!(out, r#"<span class="no">({n})</span>"#);
    }
    out.push_str("</div></div>");
    out
}

fn calc_cell(cell: &Value, c: &Ctx) -> String {
    math_html(cell.as_str().unwrap_or(""), c, "\\displaystyle ")
}

fn calc_html(v: &Value, c: &Ctx) -> String {
    let mut out = String::from(r#"<div class="calc eqs">"#);
    for row in v["rows"].as_array().map(Vec::as_slice).unwrap_or_default() {
        if let Some(s) = row.as_str() {
            let _ = write!(out, r#"<div class="l"><span class="u">{}</span></div>"#, math_html(s, c, "\\displaystyle "));
            continue;
        }
        let cells = row.as_array().map(Vec::as_slice).unwrap_or_default();
        let get = |k: usize| cells.get(k).unwrap_or(&Value::Null);
        out.push_str(r#"<div class="l">"#);
        for (k, cls) in ["i", "g", "r", "d"].iter().enumerate() {
            let _ = write!(out, r#"<span class="{cls}">{}</span>"#, calc_cell(get(k), c));
        }
        if let Some(n) = get(4).as_str().filter(|n| !n.trim().is_empty()) {
            let _ = write!(out, r#"<span class="n">{}</span>"#, mk(n, c));
        }
        out.push_str("</div>");
    }
    out.push_str("</div>");
    out
}

fn table_html(v: &Value, c: &Ctx) -> String {
    let mut out = String::from(r#"<div class="tab"><table"#);
    if let Some(l) = v["label"].as_str() {
        let _ = write!(out, r#" aria-label="{}""#, esc_attr(l));
    }
    out.push('>');
    if let Some(cols) = v["cols"].as_array().filter(|a| !a.is_empty()) {
        out.push_str("<colgroup>");
        for w in cols {
            match w.as_f64() {
                Some(p) if p > 0.0 => {
                    let _ = write!(out, r#"<col style="width:{p}%">"#);
                }
                _ => out.push_str("<col>"),
            }
        }
        out.push_str("</colgroup>");
    }
    if let Some(head) = v["head"].as_array().filter(|a| !a.is_empty()) {
        out.push_str("<thead><tr>");
        for h in head {
            let _ = write!(out, r#"<th scope="col">{}</th>"#, mk(h.as_str().unwrap_or(""), c));
        }
        out.push_str("</tr></thead>");
    }
    let row_head = v["rowHead"].as_bool() == Some(true);
    out.push_str("<tbody>");
    for row in v["rows"].as_array().map(Vec::as_slice).unwrap_or_default() {
        out.push_str("<tr>");
        for (k, cell) in row.as_array().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
            let tag = if row_head && k == 0 { r#"th scope="row""# } else { "td" };
            let close = if row_head && k == 0 { "th" } else { "td" };
            let _ = write!(out, "<{tag}>{}</{close}>", mk(cell.as_str().unwrap_or(""), c));
        }
        out.push_str("</tr>");
    }
    out.push_str("</tbody></table></div>");
    out
}

fn list_item(v: &Value, c: &Ctx, f: &Figs) -> String {
    match v {
        Value::String(s) => format!("<li><div>{}</div></li>", mk(s, c)),
        Value::Array(_) => format!("<li><div>{}</div></li>", elements(v, c, f)),
        other => format!("<li><div>{}</div></li>", element(other, c, f)),
    }
}

fn element(v: &Value, c: &Ctx, f: &Figs) -> String {
    if let Some(s) = v.as_str() {
        return format!("<p>{}</p>", mk(s, c));
    }
    let items = || v["items"].as_array().map(Vec::as_slice).unwrap_or_default();
    match v["t"].as_str().unwrap_or("p") {
        "p" => format!("<p>{}</p>", mk(text_of(v, "text"), c)),
        "eq" => formule_html(v, c, f),
        "ul" | "ol" => {
            let tag = if v["t"] == "ol" { "ol" } else { "ul" };
            let lis: String = items().iter().map(|x| list_item(x, c, f)).collect();
            format!("<{tag}>{lis}</{tag}>")
        }
        "lot" => {
            let it = items();
            let mut out = format!(r#"<div class="lot l{}">"#, it.len().min(4));
            for x in it {
                let label = text_of(x, "label");
                let _ = write!(out, "<div><span>{}</span><small>{}</small></div>", mk(text_of(x, "text"), c), mk(label, c));
            }
            out.push_str("</div>");
            out
        }
        "lignes" => items().iter().map(|x| formule_html(x, c, f)).collect(),
        "table" => table_html(v, c),
        "triangle" => {
            // triangle de nombres (Pascal) : une ligne par rangée, cellules centrées
            let mut out = format!(r#"<div class="triangle" role="group" aria-label="{}">"#, esc_attr(text_of(v, "aria")));
            for row in v["rows"].as_array().map(Vec::as_slice).unwrap_or_default() {
                out.push_str("<div>");
                for cell in row.as_array().map(Vec::as_slice).unwrap_or_default() {
                    let _ = write!(out, r#"<span class="n">{}</span>"#, mk(cell.as_str().unwrap_or(""), c));
                }
                out.push_str("</div>");
            }
            out.push_str("</div>");
            out
        }
        "tkz" => {
            let src = text_of(v, "src");
            match try_render_tkztab(src) {
                Some(h) => format!(r#"<div class="xp-tkz">{h}</div>"#),
                None => format!(r#"<div class="eq"><div>{}</div></div>"#, tex_slot(src, true)),
            }
        }
        "figure" => figure_html(v, f),
        "calc" => calc_html(v, c),
        "resultat" => {
            let parts = v["parts"].as_array().map(Vec::as_slice).unwrap_or_default();
            let mots = v["mots"].as_array().map(Vec::as_slice).unwrap_or_default();
            let mut out = String::from(r#"<p class="resultat">"#);
            for (k, p) in parts.iter().enumerate() {
                if k > 0
                    && let Some(m) = mots.get(k - 1).and_then(Value::as_str)
                {
                    let _ = write!(out, r#"<span class="mot">{}</span>"#, mk(m, c));
                }
                let _ = write!(out, r#"<span class="part">{}</span>"#, mk(p.as_str().unwrap_or(""), c));
            }
            out.push_str("</p>");
            out
        }
        "reflexe" => {
            let title = v["title"].as_str().filter(|t| !t.trim().is_empty()).unwrap_or("À retenir");
            format!(r#"<p class="reflexe"><b>{}</b>{}</p>"#, mk(title, c), mk(text_of(v, "text"), c))
        }
        other => format!(r#"<p class="xp-inconnu">Élément « {} » inconnu.</p>"#, esc(other)),
    }
}

fn elements(v: &Value, c: &Ctx, f: &Figs) -> String {
    match v {
        Value::Array(a) => a.iter().map(|x| element(x, c, f)).collect(),
        Value::Null => String::new(),
        other => element(other, c, f),
    }
}

/* ── Blocs ──────────────────────────────────────────────────────────────── */

fn qst_h3_inner(raw: &str, c: &Ctx) -> (bool, String) {
    let trimmed = raw.trim();
    let is_q = trimmed.ends_with('?');
    if !is_q {
        return (false, mk(trimmed, c));
    }
    let body = trimmed
        .trim_end_matches('?')
        .trim_end_matches(|ch: char| ch.is_whitespace() || ch == '\u{a0}' || ch == '\u{202f}');
    let (prefix, focus) = math_engine::socratic::split_socratic_focus(body);
    let balanced = prefix.matches('$').count() % 2 == 0;
    let inner = if balanced && !focus.is_empty() && !prefix.trim().is_empty() {
        format!(
            r#"<span class="q-lead">{}</span> <span class="q-cible">{}</span>"#,
            mk(prefix.trim(), c),
            mk(focus.trim(), c)
        )
    } else {
        format!(r#"<span class="q-cible">{}</span>"#, mk(body, c))
    };
    (
        true,
        format!(r#"<span class="q-corps">{inner}&#x202f;<span class="q-pt">?</span></span>"#),
    )
}

fn idee_html(blk: &Value, c: &Ctx, f: &Figs) -> String {
    let title = text_of(blk, "title");
    let title_ar = text_of(blk, "titleAr");
    if title.trim().is_empty() && title_ar.trim().is_empty() {
        return format!(r#"<section class="idee idee--intro">{}</section>"#, elements(&blk["body"], c, f));
    }
    let (is_q, h3_body) = qst_h3_inner(title, c);
    let cls = if is_q { "titre est-qst" } else { "titre" };
    format!(
        r#"<section class="idee"><header class="{cls}"><h3>{h3_body}</h3>{}</header>{}</section>"#,
        ar_badge(title_ar, "p", c),
        elements(&blk["body"], c, f)
    )
}

fn cadre_html(blk: &Value, c: &Ctx, f: &Figs) -> String {
    let title = text_of(blk, "title");
    let head = if title.is_empty() && text_of(blk, "titleAr").is_empty() {
        String::new()
    } else {
        format!(r#"<header class="titre"><h3>{}</h3>{}</header>"#, mk(title, c), ar_badge(text_of(blk, "titleAr"), "p", c))
    };
    format!(r#"<section class="cadre">{head}{}</section>"#, elements(&blk["body"], c, f))
}

fn app_html(blk: &Value, c: &Ctx, f: &Figs, num: usize) -> String {
    let title = blk["title"].as_str().filter(|t| !t.trim().is_empty()).map(|t| mk(t.trim().trim_end_matches(':').trim_end(), c)).unwrap_or_else(|| format!("Application {num}"));
    f.cours.set(false);
    let mut out = format!(r#"<section class="app" data-app="{num}"><h4>{title}&#8239;:</h4> <div class="enonce"><div>"#);
    out.push_str(&elements(&blk["enonce"], c, f));
    let but = text_of(blk, "but");
    if !but.is_empty() {
        let _ = write!(out, r#"<p class="ar but-ar" lang="ar" dir="rtl"><b>المطلوب</b>&zwnj;{}</p>"#, mk(but, c));
    }
    out.push_str("</div></div>");
    if let Some(items) = blk["prelim"]["items"].as_array().filter(|a| !a.is_empty()) {
        let label = text_of(&blk["prelim"], "label");
        out.push_str(r#"<div class="prelim">"#);
        if !label.is_empty() {
            let _ = write!(out, "<b>{}\u{202f}:</b>", mk(label, c));
        }
        for it in items {
            let _ = write!(out, "<span>{}</span>", mk(it.as_str().unwrap_or(""), c));
        }
        out.push_str("</div>");
    }
    let steps = blk["etapes"].as_array().map(Vec::as_slice).unwrap_or_default();
    if steps.is_empty() {
        f.cours.set(true);
        out.push_str("</section>");
        return out;
    }
    let sol = c.solution();
    let sansq = steps.iter().all(|s| s["q"].as_u64().unwrap_or(0) == 0);
    let _ = write!(
        out,
        r#"<button type="button" class="crayon" aria-expanded="false" aria-controls="xp-cor-{num}" aria-label="Voir la solution" title="Voir la solution"><span class="tri" aria-hidden="true"></span><em>Solution</em><span class="ar" lang="ar" dir="rtl">الحل</span></button><div class="solution{}" id="xp-cor-{num}" hidden><ol class="etapes">"#,
        if sansq { " sansq" } else { "" }
    );
    let mut prev_q: Option<u64> = None;
    for (k, st) in steps.iter().enumerate() {
        let q = st["q"].as_u64().unwrap_or(0);
        let first_of_q = prev_q != Some(q);
        let neuf = first_of_q && k > 0 && !sansq;
        let label = if first_of_q && q > 0 { format!("<b>{q}.</b>") } else { String::new() };
        let _ = write!(out, r#"<li class="etape{}" data-q="{q}"><span class="q">{label}</span><div>"#, if neuf { " neuf" } else { "" });
        out.push_str(&elements(&st["body"], &sol, f));
        if k + 1 == steps.len() {
            out.push_str(r#"<span class="cqfd" aria-hidden="true">□</span><p class="score" hidden><button type="button" class="refaire">Refaire les trous</button></p>"#);
        }
        out.push_str("</div></li>");
        prev_q = Some(q);
    }
    out.push_str("</ol></div></section>");
    f.cours.set(true);
    out
}

/* ── Page ───────────────────────────────────────────────────────────────── */

fn plan_html(sections: &[Value]) -> String {
    let mut out = String::from(r#"<ol class="plan">"#);
    for (i, s) in sections.iter().enumerate() {
        let k = sec_key(s, i);
        let _ = write!(
            out,
            r#"<li><button type="button" data-xp-go="{k}"><span>{}</span><small data-prog="{k}"></small></button></li>"#,
            mk(text_of(s, "court"), &Ctx::plain())
        );
    }
    out.push_str("</ol>");
    out
}

fn sec_key(s: &Value, i: usize) -> String {
    let id = text_of(s, "id");
    let clean: String = id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    if clean.is_empty() { section_letter(i).to_ascii_lowercase() } else { clean }
}

/// Données lues par le runtime : lexique, mots de consigne, trous déjà révélés.
fn data_json(doc: &Value, page: &ExpressPage, sh: &str) -> String {
    let lex: Map<String, Value> = doc["lexique"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    let k = e["key"].as_str()?;
                    Some((k.to_string(), json!([text_of(e, "term"), text_of(e, "arabic"), text_of(e, "definition"), text_of(e, "definitionAr")])))
                })
                .collect()
        })
        .unwrap_or_default();
    let prefix = format!("b:{sh}:");
    let revealed: Vec<&str> = page
        .revealed
        .iter()
        .filter(|b| b.starts_with(&prefix))
        .filter_map(|b| b.splitn(4, ':').nth(3))
        .collect();
    let data = json!({
        "sheet": sh,
        "title": text_of(&doc["header"], "title"),
        "lex": lex,
        "mots": doc.get("consignes").cloned().unwrap_or_else(|| json!({})),
        "consignes": format!("{}public/data/consignes.json", page.root_prefix),
        "tikz": format!("{}vendor/mathix-tikz/mathix-tikz.js?v={TIKZ_V}", page.root_prefix),
        "revealed": revealed,
        "preview": page.preview,
    });
    data.to_string().replace("</", "<\\/")
}

fn accueil_html(doc: &Value, f: &Figs) -> String {
    let c = Ctx::plain();
    let h = &doc["header"];
    let a = &doc["accueil"];
    let title = text_of(h, "title");
    let sub = h["subtitle"].as_str().unwrap_or("Révision express");
    let ar_line: Vec<&str> = [text_of(h, "titleAr"), text_of(h, "subtitleAr")].into_iter().filter(|s| !s.is_empty()).collect();
    let mut out = format!(
        r#"<section class="chap vue" id="xp-accueil" data-k="" data-court="" data-sync="acc"><header class="une"><h1 tabindex="-1">{}</h1><p class="sous">{}</p>{}</header>"#,
        mk(title, &c),
        mk(sub, &c),
        ar_badge(&ar_line.join(" · "), "p", &c)
    );
    // Introduction et portrait du savant côte à côte : le portrait accompagne
    // le texte qui le présente, la citation s'ouvre sous l'ensemble.
    let intro: Vec<&str> = a["intro"].as_array().map(|v| v.iter().filter_map(Value::as_str).filter(|t| !t.trim().is_empty()).collect()).unwrap_or_default();
    let p = &a["portrait"];
    let name = text_of(p, "name");
    let q = text_of(p, "quote");
    if !intro.is_empty() || !name.is_empty() {
        let seul = if intro.is_empty() { " seul" } else if name.is_empty() { " sans-portrait" } else { "" };
        let _ = write!(out, r#"<div class="savant{seul}">"#);
        if !name.is_empty() {
            let img = text_of(p, "src");
            let img_html = if img.is_empty() {
                format!(r#"<span class="initiale" aria-hidden="true">{}</span>"#, esc(&name.chars().next().map(String::from).unwrap_or_default()))
            } else {
                format!(
                    r#"<img src="{}" alt="{}" loading="lazy" decoding="async">"#,
                    esc_attr(&resolve_media_src(img, &f.chapter_dir(), f.page.root_prefix)),
                    esc_attr(text_of(p, "alt"))
                )
            };
            let caption = format!(r#"<span class="nom">{}<small>{}</small></span>"#, esc(name), esc(text_of(p, "dates")));
            if q.is_empty() {
                let _ = write!(out, r#"<figure class="gauss"><span class="cliche">{img_html}</span>{caption}</figure>"#);
            } else {
                let _ = write!(
                    out,
                    r#"<button type="button" class="gauss" aria-expanded="false" aria-controls="xp-quote"><span class="cliche">{img_html}</span>{caption}<span class="cite-ind">Citation</span></button>"#
                );
            }
        }
        if !intro.is_empty() {
            out.push_str(r#"<div class="intro">"#);
            for t in &intro {
                let _ = write!(out, "<p>{}</p>", mk(t, &c));
            }
            out.push_str("</div>");
        }
        out.push_str("</div>");
        if !q.is_empty() {
            let _ = write!(out, r#"<blockquote id="xp-quote" hidden>{}</blockquote>"#, mk(q, &c));
        }
    }
    if a["figure"].is_object() {
        out.push_str(&fig_box(&a["figure"], f, " heros"));
    }
    out.push_str("</section>");
    out
}

fn bilan_html(s: &Value) -> String {
    let items = s["bilan"].as_array().map(Vec::as_slice).unwrap_or_default();
    if items.is_empty() {
        return String::new();
    }
    let c = Ctx::plain();
    let mut out = String::from(
        r#"<section class="bilan"><h3><span>Auto-évaluation <em class="maitrise" hidden>tout est acquis</em></span><span class="ar badge" lang="ar" dir="rtl">أقيّم نفسي</span></h3>"#
    );
    for it in items {
        let _ = write!(out, r#"<label><input type="checkbox" class="eval-check">{CASE}<span class="txt">{}</span></label>"#, mk(it.as_str().unwrap_or(""), &c));
    }
    out.push_str("</section>");
    out
}

/// Page complète d'une fiche express.
pub fn render_express_view(doc: &Value, page: &ExpressPage) -> String {
    let named = express::assign_blank_ids(doc);
    let doc = named.as_ref();
    let sh = json_engine::pedagogy::sheet_hash(page.path);
    let f = Figs::new(page);
    let sections = doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
    let title = text_of(&doc["header"], "title");

    let mut body = accueil_html(doc, &f);
    let mut g = 0usize;
    let mut app_num = 0usize;
    for (i, s) in sections.iter().enumerate() {
        let k = sec_key(s, i);
        let c0 = Ctx::plain();
        let _ = write!(
            body,
            r#"<section class="chap" id="xp-s-{k}" data-k="{k}" data-court="{}" data-sync="s-{i}" aria-labelledby="xp-t-{k}"><header class="ouverture"><h2 id="xp-t-{k}" tabindex="-1">{}</h2>{}</header>"#,
            esc_attr(text_of(s, "court")),
            mk(text_of(s, "title"), &c0),
            ar_badge(text_of(s, "titleAr"), "p", &c0)
        );
        // Une ancienne fiche écrit parfois dans `depart` le texte d'ouverture de la section :
        // il se lit comme un paragraphe. Le couple « départ / objectif » n'est plus affiché.
        let ouvre = text_of(s, "depart");
        if !ouvre.trim().is_empty() && text_of(s, "objectif").trim().is_empty() {
            let _ = write!(body, r#"<p class="chapeau">{}</p>"#, mk(ouvre, &c0));
        }
        let mut in_apps = false;
        for (bi, blk) in s["blocks"].as_array().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
            g += 1;
            let sync = |h: String| if page.preview { with_sync(h, &format!("b-{i}-{bi}")) } else { h };
            let c = Ctx { trous: blk["trous"].as_object(), bid_prefix: Some(format!("b:{sh}:{g}:")) };
            let ty = blk["type"].as_str().unwrap_or("");
            if ty == "application" && !in_apps {
                body.push_str(r#"<div class="exercices">"#);
                in_apps = true;
            } else if ty != "application" && in_apps {
                body.push_str("</div>");
                in_apps = false;
            }
            match ty {
                "idee" => body.push_str(&sync(idee_html(blk, &c, &f))),
                "cadre" => body.push_str(&sync(cadre_html(blk, &c, &f))),
                "application" => {
                    app_num += 1;
                    body.push_str(&sync(app_html(blk, &c, &f, app_num)));
                }
                _ => {}
            }
        }
        if in_apps {
            body.push_str("</div>");
        }
        body.push_str(&bilan_html(s));
        body.push_str("</section>");
    }

    // pages statiques (/fiches/…) : préfixe « / », le lien revient dans l'app
    let back = format!("{}#/eleve/{}", if page.root_prefix == "/" { "/" } else { "" }, esc_attr(page.class_id));
    let pct = page.pct;
    let plan = plan_html(sections);
    format!(
        r##"<main class="xp{pv_cls}" id="xp" data-sheet="{sh}" data-stage="{stage}" style="--rev-pct:{pct}">
<header class="barre"><a class="retour" href="{back}" aria-label="Retour au programme" title="Retour au programme">{back_ic}</a><p class="titre-b"><button type="button" class="marque" data-xp-go="">{title_html}</button><span id="ou" class="ou"></span></p><span class="barre-d"><span id="les-pct" class="pct" title="{tip}" aria-label="{tip}">{pct}%</span><button type="button" class="sommaire" data-xp-menu aria-haspopup="dialog" aria-label="Sommaire" title="Sommaire">{list_ic}</button><button type="button" class="plus" popovertarget="xp-options" aria-haspopup="menu" aria-expanded="false" aria-label="Options de la fiche" title="Options">{dots_ic}</button></span></header>
<nav class="cote" aria-label="Sommaire"><p>Sommaire</p>{plan}</nav>
{body}
<dialog class="xp-menu" aria-label="Sommaire"><button type="button" class="rond ferme-d" aria-label="Fermer">{close_ic}</button><p>Sommaire</p>{plan}</dialog>
{options}
<div class="bulle xp-picker" hidden role="group" aria-label="Aide à la réponse"></div>
<div class="bulle def xp-def" hidden role="tooltip"></div>
<script type="application/json" class="xp-data">{data}</script>
</main>"##,
        stage = esc_attr(page.stage),
        pv_cls = if page.preview { " xp--apercu" } else { "" },
        tip = esc_attr(page.pct_tip),
        back_ic = ic(P_PREV, ""),
        title_html = esc(title),
        close_ic = ic(P_CLOSE, ""),
        dots_ic = ic(P_DOTS, "pts"),
        list_ic = ic(P_LIST, ""),
        options = options_html(),
        data = data_json(doc, page, &sh),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page<'a>() -> ExpressPage<'a> {
        ExpressPage {
            class_id: "2eme-bac-sc-ex",
            chapter_id: "complexes",
            path: "data/2eme-bac-sc-ex/complexes/revisions/f.json",
            root_prefix: "",
            revealed: vec![],
            figures: BTreeMap::new(),
            pct: 0,
            pct_tip: "",
            stage: "",
            preview: false,
        }
    }

    #[test]
    fn markup_splits_math_around_blanks_and_keeps_macros() {
        let c = Ctx::plain();
        let h = mk(r"Soit $z=\blank[k]{x+iy}$, \mot{ecrire}{écrire} ~ \textbf{gras} : \blank[t]{unique}", &c);
        assert!(h.contains(r#"data-tex="z=""#), "{h}");
        assert!(h.contains(r#"data-id="k" data-ans="x+iy" data-tex="1""#), "{h}");
        assert!(h.contains(r#"data-id="t" data-ans="unique""#) && !h.contains(r#"data-ans="unique" data-tex"#), "{h}");
        assert!(h.contains(r#"class="mot-ar" role="button" tabindex="0" data-m="ecrire">écrire</span>"#), "{h}");
        assert!(h.contains("<b>gras</b>") && h.contains('\u{202f}'), "{h}");
    }

    #[test]
    fn trou_dans_un_groupe_garde_la_formule_entiere() {
        assert!(blank_nested(r"\boxed{x=\blank{2}}", 10));
        assert!(blank_nested(r"\left(\blank{a}\right)", 6));
        assert!(!blank_nested(r"x=\blank{2}", 2));
        assert!(blank_nested(r"\begin{array}{c}1&\blank{2}\end{array}", 20));
        assert!(!blank_nested(r"\frac{1}{2}=\blank{a}", 12));
    }

    #[test]
    fn course_blanks_carry_progress_ids_and_solution_blanks_do_not() {
        let doc = json!({ "format": "express", "header": { "title": "T" }, "sections": [{ "id": "a", "title": "Q ?", "court": "Q", "blocks": [
            { "type": "idee", "title": "I", "body": ["\\blank[c1]{1}"] },
            { "type": "application", "enonce": ["E"], "etapes": [{ "q": 1, "body": [{ "t": "calc", "rows": [["", "x", "=", "\\blank[s1]{2}", "car"]] }] }],
              "trous": { "s1": { "choix": ["3"], "erreurs": { "3": "non" } } } }
        ] }] });
        let html = render_express_view(&doc, &page());
        let sh = json_engine::pedagogy::sheet_hash(page().path);
        assert!(html.contains(&format!(r#"data-bid="b:{sh}:1:c1""#)), "{html}");
        assert!(html.contains(r#"data-id="s1""#) && !html.contains(&format!("b:{sh}:2:s1")));
        assert!(html.contains("data-mode=\"choix\"") && html.contains("data-choices=\"[&quot;2&quot;,&quot;3&quot;]\""));
        assert!(html.contains(r#"<span class="n">car</span>"#));
        assert!(html.contains("Application 1") && html.contains(r#"data-xp-go="a""#));
    }

    #[test]
    fn formules_nommees_numerotees_et_encadrees() {
        let doc = json!({ "format": "express", "header": { "title": "T" }, "sections": [
            { "id": "a", "title": "A", "depart": "Ouverture seule.", "blocks": [{ "type": "idee", "body": [
                { "t": "eq", "label": "module", "text": "$|z|$", "encadre": true },
                { "t": "lignes", "items": [{ "label": "$z$ réel", "text": "$z=\\bar z$" }] }
            ] }, { "type": "application", "enonce": ["E"], "etapes": [{ "q": 1, "body": [{ "t": "eq", "text": "$1$" }] }] }] },
            { "id": "b", "title": "B", "depart": "Texte masqué.", "objectif": "But masqué.", "blocks": [] }
        ] });
        let html = render_express_view(&doc, &page());
        assert!(html.contains("<p class=\"nom-f\">Module\u{202f}:</p><div class=\"eq encadre\">"), "{html}");
        assert!(html.contains(r#"<span class="no">(1)</span>"#) && html.contains(r#"<span class="no">(2)</span>"#));
        assert!(!html.contains("(3)"), "une formule de solution n'est pas numérotée");
        assert!(html.contains("Ouverture seule.") && !html.contains("Texte masqué.") && !html.contains("But masqué."));
        assert_eq!(longueur_visible(r"\frac{x-iy}{2}"), 6);
    }

    #[test]
    fn tikz_figure_resolves_file_from_manifest_convention_or_inline_code() {
        let mut p = page();
        p.figures.insert("hero".into(), "figures/heros.tikz".into());
        let f = Figs::new(&p);
        let a = figure_html(&json!({ "kind": "tikz", "ref": "hero", "width": "320", "aspect": "4/3" }), &f);
        assert!(a.contains(r#"data-src="public/data/2eme-bac-sc-ex/complexes/figures/heros.tikz""#), "{a}");
        assert!(a.contains("width:320px") && a.contains("aspect-ratio:4/3"), "{a}");
        let b = figure_html(&json!({ "ref": "milieu" }), &f);
        assert!(b.contains("figures/milieu.tikz"), "{b}");
        let c = figure_html(&json!({ "kind": "tikz", "code": "\\draw (0,0) -- (1,\"1\");\n% fin" }), &f);
        assert!(c.contains(r#"data-code="\draw (0,0) -- (1,&quot;1&quot;);&#10;% fin""#) && !c.contains("data-src"), "{c}");
        // ancien nom de moteur et ancienne extension : la référence suffit
        p.figures.insert("vieux".into(), "figures/vieux.js".into());
        let f = Figs::new(&p);
        let d = figure_html(&json!({ "kind": "ancien", "ref": "vieux" }), &f);
        assert!(d.contains(r#"data-kind="tikz""#) && d.contains("figures/vieux.tikz"), "{d}");
        let m = figure_html(&json!({ "kind": "media", "src": "img/a.png", "align": "right" }), &f);
        assert!(m.contains("fig--right") && m.contains("<img src=\"public/data/2eme-bac-sc-ex/complexes/img/a.png\""), "{m}");
    }
}
