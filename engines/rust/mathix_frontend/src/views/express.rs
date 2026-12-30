//! Rendu élève des fiches « Révision express » (`"format": "express"`).
//!
//! La leçon se lit comme une page de livre, d'un seul tenant : formules et figures
//! numérotées à la suite, trous à toucher ou à choisir, une solution par étapes repliée
//! sous chaque application, sommaire replié derrière une icône de la barre. Le HTML produit ici est statique ; `assets/js/express/runtime.js` lui donne vie (trous, corrections, bulles,
//! figures). Format : `doc/guides/FORMAT_EXPRESS.md`.

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use json_engine::express::{self, read_group, scan_blanks, section_letter, BlankRef};
use json_engine::express_types;
use math_engine::mesure::{largeur_texte, mesure, mesure_simple, morceaux, Boite};
use serde_json::{json, Map, Value};

use crate::html::{attente, esc, esc_attr, Lieu};
use crate::views::indice;
use crate::math_html::{french_spacing, prepare_tex, resolve_media_src, sanitize_css_len, tex_slot, try_render_tkztab};

/// Version de vendor/mathix-tikz : dans l'URL, pour qu'un navigateur ne garde jamais une ancienne
/// réponse (/vendor/ est servi « immutable », y compris une erreur 404).
pub(crate) const TIKZ_V: &str = "3.15.0";

pub(crate) fn tikz_url(root_prefix: &str) -> String {
    format!("{root_prefix}vendor/mathix-tikz/mathix-tikz.js?v={TIKZ_V}")
}

/// Ce que la vue doit savoir de la fiche ouverte, en plus du document.
pub struct ExpressPage<'a> {
    pub class_id: &'a str,
    pub chapter_id: &'a str,
    pub path: &'a str,
    pub root_prefix: &'a str,
    /// Identifiants de progression (`b:<hash>:<bloc>:<nom>`) déjà révélés.
    pub revealed: Vec<String>,
    /// Figures déclarées dans le manifeste du chapitre : id → chemin du fichier `.tikz` ou `.py`.
    pub figures: BTreeMap<String, String>,
    pub pct: u64,
    pub pct_tip: &'a str,
    pub stage: &'a str,
    /// Aperçu du Studio : ni progression ni mémoire élève, ancres `data-sync` pour l'éditeur.
    pub preview: bool,
    /// Indices ouverts (`ExerciseState::open_hints`).
    pub indices: BTreeSet<String>,
    /// Numéro du chapitre dans sa classe (0 : pas de numéro, ex. mise à niveau).
    pub chapter_num: usize,
    /// Image SVG d'une scène Manim, pour une page statique ; l'application n'en a pas besoin.
    pub planche: Option<Planche<'a>>,
}
/// Dessine un instant (en secondes) d'une scène Manim, donnée par son code ou, s'il est vide, par l'adresse de
/// son fichier ; sans instant, la dernière image.
pub type Planche<'a> = &'a dyn Fn(&str, &str, Option<f64>) -> Option<String>;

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
const P_LIST: &str = "M9.5 6.5H20M9.5 12H20M9.5 17.5H20M4.6 6.5h.01M4.6 12h.01M4.6 17.5h.01";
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
const STYLO: &str = r#"<span class="crayon-ic" aria-hidden="true"><svg class="stylo" viewBox="0 0 80 46" width="80" height="46" focusable="false"><path class="parafe-lueur" pathLength="1" d="M5 34.5c7-9 13-11 14-6s-7 10-3 11 10-11 15-10-1 9 4 9 6-2 11.5-2"/><path class="parafe" pathLength="1" d="M5 34.5c7-9 13-11 14-6s-7 10-3 11 10-11 15-10-1 9 4 9 6-2 11.5-2"/><g class="eclats"><circle class="etincelle e1" cx="46.5" cy="36.5" r="1.4"/><circle class="etincelle e2" cx="44" cy="39" r="1.05"/><circle class="etincelle e3" cx="49.5" cy="39.2" r="1.15"/></g><g class="plume"><path class="corps" d="M47 36.5l2.6-8.3L69 7.5a3.1 3.1 0 0 1 4.5-.1l.3.3a3.1 3.1 0 0 1 0 4.4L54.6 33z"/><path class="bague" d="M49.6 28.2l5 4.8M65.4 11.3l4.9 4.8"/><path class="mine" d="M47 36.5l1.1-3.5 2.3 1.95z"/></g></svg><svg class="ferme" viewBox="0 0 24 24" width="18" height="18" focusable="false"><path class="croix-a" pathLength="1" d="M6.5 6.5l11 11"/><path class="croix-b" pathLength="1" d="M17.5 6.5l-11 11"/></svg></span>"#;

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
    /// Colonnes des calculs d'une correction, communes aux calculs d'une même question.
    colonnes: Option<&'a Colonnes>,
}

impl Ctx<'_> {
    fn plain() -> Ctx<'static> {
        Ctx { trous: None, bid_prefix: None, colonnes: None }
    }
    fn solution<'b>(&'b self, colonnes: Option<&'b Colonnes>) -> Ctx<'b> {
        Ctx { trous: self.trous, bid_prefix: None, colonnes }
    }
}

/// Le signe KaTeX est composé à 1,02 em du texte (express.css).
const KATEX: f32 = 1.02;

/// Place d'un trou, en em : celle de sa plus longue réponse possible, leurres compris. La
/// ligne ne bouge donc pas quand l'élève répond, et la longueur ne trahit pas la bonne réponse.
fn boite_trou(reponse: &str, choix: &[&str], math: bool) -> Boite {
    let mut b = Boite { w: 0.0, h: 0.0, d: 0.0 };
    for r in std::iter::once(reponse).chain(choix.iter().copied()) {
        let x = if math { mesure_simple(r, true) } else { Boite { w: largeur_balisee(r), h: 0.75, d: 0.25 } };
        b = Boite { w: b.w.max(x.w), h: b.h.max(x.h), d: b.d.max(x.d) };
    }
    Boite { w: (b.w + 0.7).clamp(2.2, 16.0), ..b }
}

/// Largeur d'un texte balisé (`$…$` compris), en em.
fn largeur_balisee(s: &str) -> f32 {
    s.split('$').enumerate().map(|(i, p)| if i % 2 == 1 { mesure_simple(p, false).w * KATEX } else { largeur_texte(p) }).sum()
}

/// Leurres d'un trou. Un trou se révèle au toucher ; seul `"mode": "choix"` lui fait proposer une liste.
fn choix_du_trou<'a>(c: &Ctx<'a>, id: &str) -> Vec<&'a str> {
    c.trous
        .and_then(|t| t.get(id))
        .filter(|m| m["mode"].as_str() == Some("choix"))
        .and_then(|m| m["choix"].as_array())
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// Largeur d'un trou pris dans une fraction, une racine… (`[data-xps]`, express.css).
const TROU_IMBRIQUE: f32 = 2.8;

/// Boîte d'une formule telle qu'elle s'affiche, trous vides compris.
fn boite(tex: &str, grand: bool, c: &Ctx) -> Boite {
    let tex = &*fractions_en_exposant(tex);
    let imbriques: Vec<String> = scan_blanks(tex).into_iter().filter(|b| blank_nested(tex, b.start)).filter_map(|b| b.id).collect();
    let b = mesure(tex, grand, &|id, rep| {
        let t = boite_trou(rep.trim(), &choix_du_trou(c, id), true);
        let w = if imbriques.iter().any(|x| x == id) { TROU_IMBRIQUE.max(t.w - 0.7) } else { t.w + 0.16 };
        Some(Boite { w: w / KATEX, ..t })
    });
    Boite { w: b.w * KATEX, h: b.h * KATEX, d: b.d * KATEX }
}

/// Un trou : un cadre bleu pâle qui révèle la réponse (`clic`) ou qui ouvre des choix (`choix`).
fn blank_html(b: &BlankRef, c: &Ctx, math: bool) -> String {
    let id = b.id.clone().unwrap_or_default();
    let meta = c.trous.and_then(|t| t.get(&id)).unwrap_or(&Value::Null);
    let choix = choix_du_trou(c, &id);
    let place = boite_trou(b.answer.trim(), &choix, math);
    let haut = place.haut();
    let mut style = format!("--l:{:.2}", place.w);
    if haut > 1.55 {
        let _ = write!(style, ";--h:{haut:.2}");
    }
    let cls = if haut > 1.55 { " haut" } else { "" };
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
        format!(r#"<button type="button" class="blank-input{cls}" style="{style}" data-mode="clic" aria-label="Trou : toucher pour voir la réponse" title="Voir la réponse"{attrs}>···</button>"#)
    } else {
        let mut all = vec![b.answer.trim()];
        all.extend(choix);
        let list = serde_json::to_string(&all).unwrap_or_default();
        format!(
            r#"<button type="button" class="blank-input{cls}" style="{style}" data-mode="choix" aria-label="Trou : choisir la réponse" title="Choisir" aria-haspopup="true" aria-expanded="false" data-choices="{}"{attrs}>···</button>"#,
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
/// Entoure chaque `\frac` d'un groupe `{\textstyle …}`.
fn fractions_en_texte(tex: &str) -> String {
    let mut out = String::with_capacity(tex.len() + 16);
    let mut i = 0;
    while let Some(p) = tex[i..].find("\\frac") {
        let d = i + p;
        let mut fin = d + 5;
        for _ in 0..2 {
            fin += tex[fin..].len() - tex[fin..].trim_start().len();
            fin = match tex[fin..].chars().next() {
                Some('{') => read_group(tex, fin).map_or(tex.len(), |(_, e)| e),
                Some('\\') => fin + 1 + tex[fin + 1..].bytes().take_while(u8::is_ascii_alphabetic).count().max(1),
                Some(c) => fin + c.len_utf8(),
                None => fin,
            }
            .min(tex.len());
        }
        let _ = write!(out, "{}{{\\textstyle{}}}", &tex[i..d], &tex[d..fin]);
        i = fin;
    }
    out.push_str(&tex[i..]);
    out
}

/// Dans un exposant, une fraction ordinaire devient illisible : elle prend la taille du texte.
fn fractions_en_exposant(tex: &str) -> Cow<'_, str> {
    if !tex.contains('^') || !tex.contains("frac") {
        return Cow::Borrowed(tex);
    }
    let mut out = String::with_capacity(tex.len() + 24);
    let mut i = 0;
    while let Some(p) = tex[i..].find("^{") {
        let ouvre = i + p + 1;
        let Some((dedans, fin)) = read_group(tex, ouvre) else { break };
        out.push_str(&tex[i..ouvre]);
        if dedans.contains("\\textstyle") || !dedans.contains("frac") {
            let _ = write!(out, "{{{dedans}}}");
        } else {
            let net = dedans.replace("\\dfrac", "\\frac").replace("\\tfrac", "\\frac");
            let _ = write!(out, "{{{}}}", fractions_en_texte(&net));
        }
        i = fin;
    }
    out.push_str(&tex[i..]);
    Cow::Owned(out)
}

/// Un opérateur au bord d'un morceau garde ses espaces, comme dans la formule entière.
fn bord(piece: &str, avant: bool) -> bool {
    let t = piece.trim();
    if t.is_empty() || t.starts_with("{}") && avant || t.ends_with("{}") && !avant {
        return false;
    }
    let signe = if avant {
        if t.starts_with('\\') { &t[..1 + t[1..].bytes().take_while(u8::is_ascii_alphabetic).count()] } else { &t[..t.chars().next().map_or(0, char::len_utf8)] }
    } else {
        let k = t.rfind('\\').filter(|k| t[k + 1..].bytes().all(|b| b.is_ascii_alphabetic()) && k + 1 < t.len());
        k.map_or_else(|| &t[t.char_indices().last().map_or(0, |(k, _)| k)..], |k| &t[k..])
    };
    matches!(signe, "=" | "+" | "-" | "<" | ">" | "\\times" | "\\cdot" | "\\pm" | "\\in" | "\\notin" | "\\iff" | "\\le" | "\\leq" | "\\ge" | "\\geq" | "\\lt" | "\\gt" | "\\equiv" | "\\ne" | "\\neq" | "\\to" | "\\implies" | "\\approx" | "\\Rightarrow" | "\\Longleftrightarrow" | "\\Leftrightarrow" | "\\cup" | "\\cap" | "\\subset")
}

/// Morceau de formule posé entre deux trous (`apres` : un trou le précède, `avant` : un trou le suit).
fn piece_html(piece: &str, pre: &str, apres: bool, avant: bool) -> String {
    let a = if apres && bord(piece, true) { "{}" } else { "" };
    let b = if avant && bord(piece, false) { "{}" } else { "" };
    tex_slot(&format!("{pre}{a}{piece}{b}"), false)
}

fn math_html(tex: &str, c: &Ctx, pre: &str) -> String {
    let tex = &*fractions_en_exposant(tex);
    let blanks = scan_blanks(tex);
    if blanks.is_empty() {
        if tex.trim().is_empty() {
            return String::new();
        }
        return tex_slot(&format!("{pre}{tex}"), false);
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
            out.push_str(&piece_html(piece, pre, last > 0, true));
        }
        out.push_str(&blank_html(b, c, true));
        last = b.end;
    }
    let tail = &tex[last..];
    if !tail.trim().is_empty() {
        out.push_str(&piece_html(tail, pre, true, false));
    }
    out
}

/// Largeur au-delà de laquelle une formule au fil du texte peut se couper, en em.
const COURTE: f32 = 11.0;
/// Hauteur au-delà de laquelle une formule écarte les lignes du paragraphe, en em.
const HAUTE: f32 = 1.75;
/// Ligne d'un téléphone, en em : un cadre ou un tableau plus large prend sa propre ligne.
const LIGNE: f32 = 17.0;

/// Formule au fil du texte. Courte, elle reste d'un seul tenant avec la ponctuation qui la suit ;
/// haute, elle se compose un peu plus petit ; insécable et large, elle prend sa ligne.
fn math_en_ligne(tex: &str, c: &Ctx, ponct: &str) -> String {
    let b = boite(tex, false, c);
    let seule = b.w > LIGNE && (tex.contains("\\boxed") || tex.contains("\\begin"));
    if b.w > COURTE && !seule {
        let mut m = morceaux(tex, COURTE, &|t| boite(t, false, c).w);
        // Un premier membre très court (`u` dans `u=…`) reste avec le suivant s'ils tiennent en ligne.
        if m.len() > 1 && boite(&m[0], false, c).w < 3.5 && boite(&m[1], false, c).w < LIGNE - 3.5 {
            let suite = m.remove(1);
            let _ = write!(m[0], " {suite}");
        }
        if m.len() > 1 || boite(&m[0], false, c).w <= LIGNE {
            let n = m.len();
            return m
                .iter()
                .enumerate()
                .map(|(k, t)| {
                    let x = boite(t, false, c);
                    let cls = if x.haut() > HAUTE { " haute" } else { "" };
                    let libre = if x.w > LIGNE { "" } else { "court" };
                    format!(r#"<span class="{libre}{cls}">{}{}</span>"#, math_html(t, c, if k == 0 { "" } else { "{}" }), if k + 1 == n { ponct } else { "" })
                })
                .collect();
        }
    }
    let h = math_html(tex, c, "");
    if h.is_empty() {
        return ponct.to_string();
    }
    if seule {
        return format!(r#"<span class="seule"><span style="--w:{:.1}">{h}{ponct}</span></span>"#, b.w + 0.3);
    }
    let haute = if b.haut() > HAUTE { " haute" } else { "" };
    match (b.w <= COURTE, haute) {
        (true, _) => format!(r#"<span class="court{haute}">{h}{ponct}</span>"#),
        (false, "") => format!("{h}{ponct}"),
        _ => format!(r#"<span class="haute">{h}{ponct}</span>"#),
    }
}

/// Classe d'un paragraphe : `aere` quand une formule haute demande des lignes plus écartées.
fn aere(html: &str) -> &'static str {
    if html.contains(r#"haute">"#) || html.contains(r#"blank-input haut""#) { " aere" } else { "" }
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

/// Formule centrée en morceaux insécables : trop longue, elle passe à la ligne devant un signe
/// de relation (devant un `+` ou un `-` si un membre est encore trop long), jamais au hasard.
fn formule_coupable(tex: &str, c: &Ctx) -> String {
    let mut tex = tex.trim();
    while let Some(t) = tex.strip_prefix("\\displaystyle") {
        tex = t.trim_start();
    }
    let m = morceaux(tex, MEMBRE, &|t| boite(t, true, c).w);
    if m.len() < 2 {
        return format!(r#"<span class="seg">{}</span>"#, math_html(tex, c, "\\displaystyle "));
    }
    m.iter()
        .enumerate()
        .map(|(k, t)| format!(r#"<span class="seg">{}</span>"#, math_html(t, c, if k == 0 { "\\displaystyle " } else { "\\displaystyle {}" })))
        .collect()
}

/// Membre d'égalité qui tient sur un téléphone, en em.
const MEMBRE: f32 = 13.0;

/// Largeur d'un passage de texte, en em : ses mots, plus ses trous.
fn largeur_phrase(p: &str, c: &Ctx) -> f32 {
    let trous: f32 = scan_blanks(p).iter().map(|b| boite_trou(b.answer.trim(), &choix_du_trou(c, b.id.as_deref().unwrap_or("")), false).w + 0.7).sum();
    let mut net = p.to_string();
    while let Some(k) = net.find("\\blank") {
        let Some((_, fin)) = net[k..].find('{').and_then(|o| read_group(&net, k + o)) else { break };
        net.replace_range(k..fin, "");
    }
    trous + largeur_texte(&net)
}

/// Largeurs d'une formule centrée : d'un seul tenant, puis celle de son plus long morceau.
fn largeurs(text: &str, c: &Ctx) -> (f32, f32) {
    let (mut tout, mut max) = (0.0f32, 0.0f32);
    for (i, p) in text.split('$').enumerate() {
        if i % 2 == 0 {
            tout += largeur_phrase(p, c);
            continue;
        }
        tout += boite(p, true, c).w;
        for m in morceaux(p, MEMBRE, &|t| boite(t, true, c).w) {
            max = max.max(boite(&m, true, c).w + 0.28);
        }
    }
    (tout, max.min(tout))
}

/// Texte d'une formule centrée : les fractions gardent leur grande taille.
fn mk_display(s: &str, c: &Ctx) -> String {
    mk_avec(s, c, "\\displaystyle ")
}

/// La ponctuation collée à ce qui précède : elle est lue, et `i` avance.
fn ponctuation(s: &str, i: &mut usize) -> String {
    let ponct = &s[*i..*i + s[*i..].bytes().take_while(|b| matches!(b, b'.' | b',' | b')')).count()];
    *i += ponct.len();
    // « : ; ? ! » : l'espace fine ne suffit pas à les retenir en fin de ligne (Safari).
    let suite = s[*i..].trim_start_matches([' ', '~', '\u{a0}', '\u{202f}']);
    match suite.chars().next() {
        Some(p @ (':' | ';' | '?' | '!' | '»')) => {
            *i = s.len() - suite.len() + p.len_utf8();
            format!("{ponct}\u{202f}{p}")
        }
        _ => ponct.to_string(),
    }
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
                    let tex = &s[i + 1..end];
                    i = end + 1;
                    if pre.is_empty() {
                        let ponct = ponctuation(s, &mut i);
                        out.push_str(&math_en_ligne(tex, c, &ponct));
                    } else {
                        out.push_str(&formule_coupable(tex, c));
                    }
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
                            let trou = blank_html(&b, c, false);
                            i += b.end;
                            // Le signe qui suit un trou ne commence jamais une ligne.
                            let large = boite_trou(b.answer.trim(), &choix_du_trou(c, b.id.as_deref().unwrap_or("")), false).w;
                            let ponct = if pre.is_empty() && large < LIGNE { ponctuation(s, &mut i) } else { String::new() };
                            if ponct.is_empty() { out.push_str(&trou) } else { let _ = write!(out, r#"<span class="court">{trou}{ponct}</span>"#); }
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
                    "rouge" | "bleu" => {
                        if let Some((txt, end)) = read_group(s, after) {
                            flush_text(&mut buf, &mut out);
                            let cls = if name == "rouge" { "note-r" } else { "note-b" };
                            let _ = write!(out, r#"<span class="{cls}">{}</span>"#, mk(&txt, c));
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
    figures: Cell<usize>,
    indices: Cell<usize>,
}

impl<'a> Figs<'a> {
    fn new(page: &'a ExpressPage<'a>) -> Self {
        Figs { page, figures: Cell::new(0), indices: Cell::new(0) }
    }
    /// « Figure 3 » : une figure nommée dans la fiche est numérotée. Son nom sert au Studio (catalogue, recherche) ;
    /// l'élève lit le numéro seul, la phrase de la figure et le texte disent le reste.
    fn legende(&self, tag: &str, nom: &str) -> String {
        if nom.trim().is_empty() {
            return String::new();
        }
        self.figures.set(self.figures.get() + 1);
        format!(r#"<{tag} class="legende"><b>Figure {}</b></{tag}>"#, self.figures.get())
    }
    fn chapter_dir(&self) -> String {
        format!("data/{}/{}", self.page.class_id, self.page.chapter_id)
    }
    /// Fichier d'une figure : `src`, sinon le chemin du manifeste, sinon `figures/<ref>`. Il finit par `ext` (`.tikz`
    /// ou `.py`), car un même nom peut désigner un dessin et une scène. Un manifeste publié avant le passage à TikZ
    /// donne encore un chemin en `.js`.
    fn fichier_url(&self, r: &str, src: &str, ext: &str) -> String {
        let juste = |p: &str| match p.strip_suffix(".js") {
            Some(b) if ext == ".tikz" => Some(format!("{b}{ext}")),
            _ => p.ends_with(ext).then(|| p.to_string()),
        };
        let rel = juste(src.trim()).or_else(|| juste(self.page.figures.get(r)?)).unwrap_or_else(|| format!("figures/{r}{ext}"));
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
    if kind == "tikz" || kind == "manim" {
        if framed == Some(false) {
            stage_style.push_str("border:0;");
        }
        let code = text_of(it, "code");
        // Le code écrit dans la fiche passe avant le fichier du chapitre.
        let src = if code.trim().is_empty() { f.fichier_url(r, text_of(it, "src"), if kind == "manim" { ".py" } else { ".tikz" }) } else { String::new() };
        // Une scène Manim a le cadre de Manim, sauf indication contraire ; une page statique en porte déjà une image.
        let (mut instant, mut planche) = (String::new(), String::new());
        if kind == "manim" {
            if !stage_style.contains("aspect-ratio") {
                stage_style.push_str("aspect-ratio:16/9;");
            }
            let t = it["instant"].as_f64().or_else(|| text_of(it, "instant").trim().replace(',', ".").parse().ok()).filter(|t| *t >= 0.0);
            instant = t.map(|t| format!(r#" data-instant="{t}""#)).unwrap_or_default();
            planche = f.page.planche.and_then(|p| p(code, &src, t)).map(|svg| format!(r#"<div class="xp-planche">{svg}</div>"#)).unwrap_or_default();
        }
        let source = if src.is_empty() { format!(r#"data-code="{}""#, esc_attr(code).replace('\n', "&#10;")) } else { format!(r#"data-src="{}""#, esc_attr(&src)) };
        // Figure racontée : la page connaît d'avance sa carte et ses proportions, rien ne bouge quand elle arrive.
        let recit = if it["recit"].as_bool() == Some(true) { " recit" } else { "" };
        format!(
            r#"<div class="fig-box{extra_cls}{recit}" data-kind="{kind}" data-fig="{}" {source}{instant}{}><div class="stage"{}><div class="xp-tikz" role="img" aria-label="{}">{planche}</div></div><div class="pied"></div>{legend}</div>"#,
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

/* ── Genres : le badge et la couleur d'un bloc ──────────────────────────── */

/// Mots qui annoncent la nature d'un passage, et la famille de couleur de leur badge :
/// `def` (définition), `prop` (propriété, théorème), `met` (comment faire), `ex` (un cas), `ret` (à garder), `att` (piège).
const GENRES: [(&str, &str); 27] = [
    ("definitions", "def"), ("definition", "def"),
    ("proprietes", "prop"), ("propriete", "prop"),
    ("theoreme", "prop"), ("proposition", "prop"), ("corollaire", "prop"), ("regle", "prop"), ("consequence", "prop"),
    ("la methode pas a pas", "met"), ("methode", "met"), ("principe", "met"), ("astuce", "met"), ("cela permet de", "met"),
    ("exemples", "ex"), ("exemple", "ex"), ("a retenir", "ret"), ("remarques", "rem"), ("remarque", "rem"), ("intuition", "rem"),
    ("cas particuliers", "ret"), ("cas particulier", "ret"), ("attention", "att"), ("piege", "att"), ("erreur frequente", "att"),
    ("demonstration", "neu"), ("preuve", "neu"),
];

fn sans_accent(ch: char) -> char {
    match ch.to_lowercase().next().unwrap_or(ch) {
        'à' | 'â' => 'a',
        'é' | 'è' | 'ê' => 'e',
        'î' => 'i',
        'ô' => 'o',
        '\u{a0}' | '\u{202f}' => ' ',
        c => c,
    }
}

/// Titre qui commence par un genre : sa famille, le mot tel qu'il est écrit, puis le reste.
/// « Méthode : résoudre… » en a un ; « Méthode du pivot » n'en a pas, c'est un vrai titre.
fn genre(titre: &str) -> Option<(&'static str, &str, &str)> {
    let t = titre.trim();
    GENRES.iter().find_map(|(mot, famille)| {
        let n = mot.chars().count();
        if !t.chars().map(sans_accent).take(n).eq(mot.chars()) {
            return None;
        }
        let fin = t.char_indices().nth(n).map_or(t.len(), |(i, _)| i);
        let suite = t[fin..].trim_start_matches([' ', '\u{a0}', '\u{202f}']);
        let reste = suite.trim_start_matches([':', '.']);
        (suite.is_empty() || reste.len() < suite.len()).then(|| (*famille, &t[..fin], reste.trim()))
    })
}

/// La phrase qui suit un badge prend sa majuscule.
fn majuscule(s: &str) -> String {
    let mut lettres = s.chars();
    match lettres.next() {
        Some(a) if a.is_lowercase() => a.to_uppercase().chain(lettres).collect(),
        _ => s.to_string(),
    }
}

/// Compteurs de numérotation continue sur toute la fiche (Définition 1, Propriété 1, Théorème 1…).
#[derive(Default)]
struct Compteurs {
    def: usize,
    prop: usize,
    thm: usize,
    propo: usize,
    coro: usize,
}

impl Compteurs {
    fn suivant(&mut self, famille: &str, mot: &str) -> Option<usize> {
        let cle: String = mot.chars().map(sans_accent).collect();
        let c = match (famille, cle.as_str()) {
            ("def", "definition" | "definitions") => &mut self.def,
            ("prop", "propriete" | "proprietes") => &mut self.prop,
            ("prop", "theoreme") => &mut self.thm,
            ("prop", "proposition") => &mut self.propo,
            ("prop", "corollaire") => &mut self.coro,
            _ => return None,
        };
        *c += 1;
        Some(*c)
    }
}

/// En-tête d'un bloc et classe de sa section : un genre devient un badge, tout autre titre reste un titre.
/// `rang` place un titre dans la page : `(2, "1.")` sous le paragraphe A., `(3, "a.")` sous le 1.
fn entete(titre: &str, ar: &str, c: &Ctx, (niveau, rang): (u8, &str), compteurs: &mut Compteurs, autre: impl Fn(&str) -> (bool, String)) -> (String, String) {
    if titre.trim().is_empty() && ar.trim().is_empty() {
        return (String::new(), String::new());
    }
    let badge = ar_badge(ar, "p", c);
    match genre(titre) {
        Some((famille, mot, "")) => {
            let label = match compteurs.suivant(famille, mot) {
                Some(n) => format!(r#"{} <span class="nb">{n}</span>"#, esc(&majuscule(mot))),
                None => esc(&majuscule(mot)),
            };
            (
                format!(" note {famille}"),
                format!(r#"<header class="titre"><h3 class="et {famille}">{label}</h3>{badge}</header>"#),
            )
        }
        Some((famille, mot, reste)) => {
            let label = match compteurs.suivant(famille, mot) {
                Some(n) => format!(r#"{} <span class="nb">{n}</span>"#, esc(&majuscule(mot))),
                None => esc(&majuscule(mot)),
            };
            (
                String::new(),
                format!(r#"<header class="titre n3"><h3><span class="et {famille}">{label}</span> {}</h3>{badge}</header>"#, mk(&majuscule(reste), c)),
            )
        }
        None => {
            let (question, h3) = autre(titre);
            let qst = if question { " est-qst" } else { "" };
            let num = if rang.is_empty() { String::new() } else { format!(r#"<span class="num">{rang}</span> "#) };
            // Le sous-sous-paragraphe d'une idée est un h4.
            let h = if niveau == 3 { 4 } else { 3 };
            (String::new(), format!(r#"<header class="titre n{niveau}{qst}"><h{h}>{num}<span class="t">{h3}</span></h{h}>{badge}</header>"#))
        }
    }
}

/* ── Éléments ───────────────────────────────────────────────────────────── */

/// Nom d'une formule, sans ses deux-points.
fn nom_formule(v: &Value) -> &str {
    text_of(v, "label").trim().trim_end_matches(':').trim_end()
}

/// Mots qui mènent droit à la formule : « OABC est un parallélogramme si » se lit d'une traite.
const LIAISONS: [&str; 22] = [
    "le", "la", "si", "est", "sont", "vaut", "valent", "donne", "donnent", "donc", "alors", "que", "car", "par", "avec", "pour", "de", "à", "et", "ou", "où", "quand",
];

/// Phrase d'annonce, avec ses deux-points : ils séparent la condition ou le nom de ce qui est encadré.
fn annonce(nom: &str) -> String {
    let dernier = nom.rsplit(|c: char| c.is_whitespace() || c == '\u{a0}' || c == '\u{202f}').next().unwrap_or("");
    let ponctue = nom.contains(" :") || nom.contains("\u{a0}:") || nom.contains("\u{202f}:") || nom.ends_with(['?', '!', '…']);
    if ponctue || LIAISONS.contains(&dernier) { nom.to_string() } else { format!("{nom}\u{202f}:") }
}

/// Formule et la phrase qui l'annonce, sans numéro. Nommée, elle est encadrée au bout de sa phrase,
/// sur la même ligne si la place suffit (voir `lignes_html`) ; sans nom, elle est centrée.
/// `"encadre": true` signale les formules essentielles de la leçon.
fn formule_html(v: &Value, c: &Ctx) -> String {
    let (nom, text) = (nom_formule(v), text_of(v, "text"));
    // `$\boxed{…}$` : le cadre de la fiche, qui sait passer à la ligne, remplace celui de LaTeX.
    let dedans = formule_seule(text).and_then(sans_cadre).map(|t| format!("${t}$"));
    let encadre = v["encadre"].as_bool() == Some(true) || dedans.is_some();
    let text = dedans.as_deref().unwrap_or(text);
    let (tout, morceau) = largeurs(text, c);
    let marge = 0.2;
    let mut out = String::from(r#"<div class="formule"#);
    if !nom.is_empty() {
        out.push_str(" nommee");
    }
    out.push_str(if encadre { " cle\">" } else { "\">" });
    if let Some((famille, mot, "")) = genre(nom) {
        let _ = write!(out, r#"<p class="nom-f"><span class="et {famille}">{}</span></p>"#, esc(&majuscule(mot)));
    } else if !nom.is_empty() {
        let _ = write!(out, r#"<p class="nom-f">{}</p>"#, mk(&majuscule(&annonce(nom)), c));
    }
    let _ = write!(
        out,
        r#"<div class="eq" style="--w:{:.1};--m:{:.1}"><div><span>{}</span></div></div>"#,
        tout + marge,
        morceau + marge,
        mk_display(text, c)
    );
    out.push_str("</div>");
    out
}

/// Au-delà (en em), un nom est une phrase : sa formule le suit, sans colonne commune.
const NOM_COURT: f32 = 14.0;

/// Suite de formules. Nommées, elles deviennent des puces : un nom ou une phrase, puis sa formule
/// encadrée. Quand tous les noms sont courts, `--n` leur donne la même largeur et les cadres
/// s'alignent. Une puce sépare des idées : une formule nommée toute seule n'en a pas.
fn lignes_html(items: &[Value], c: &Ctx) -> String {
    if items.iter().all(|x| nom_formule(x).is_empty()) {
        return items.iter().map(|x| formule_html(x, c)).collect();
    }
    if let [seule] = items {
        return formule_html(seule, c);
    }
    let puces: String = items.iter().map(|x| format!("<li>{}</li>", formule_html(x, c))).collect();
    let large = items.iter().map(|x| largeur_note(&annonce(nom_formule(x)))).fold(0.0, f32::max);
    let colonne = if large <= NOM_COURT { format!(r#" style="--n:{:.1}""#, large + 0.5) } else { String::new() };
    format!(r#"<ul class="puces"{colonne}>{puces}</ul>"#)
}

fn calc_cell(cell: &Value, c: &Ctx) -> String {
    math_html(cell.as_str().unwrap_or(""), c, "\\displaystyle ")
}

/// Colonnes d'un calcul, en em : préfixe, membre de gauche, relation, membre de droite, note
/// (avec sa flèche),
/// et la plus large de ses lignes centrées.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Cols {
    i: f32,
    g: f32,
    r: f32,
    d: f32,
    n: f32,
    u: f32,
    /// Plus long morceau insécable d'un membre de droite trop long pour un téléphone.
    s: f32,
}

/// Colonnes de chaque calcul d'une correction, repérées par l'adresse de l'élément.
type Colonnes = BTreeMap<usize, Cols>;

impl Cols {
    fn unir(self, o: Cols) -> Cols {
        Cols { i: self.i.max(o.i), g: self.g.max(o.g), r: self.r.max(o.r), d: self.d.max(o.d), n: self.n.max(o.n), u: self.u.max(o.u), s: self.s.max(o.s) }
    }
    fn total(&self) -> f32 {
        (self.i + self.g + self.r + self.d).max(self.u)
    }
}

/// Un membre de droite plus long qu'une ligne de téléphone peut passer à la ligne à ses signes.
fn morceaux_calc(t: &str, c: &Ctx) -> Vec<String> {
    const LONG: f32 = 15.0;
    let large = |t: &str| boite(t, true, c).w;
    if large(t) <= LONG { vec![t.to_string()] } else { morceaux(t, MEMBRE, &large) }
}

fn mesure_calc(v: &Value, c: &Ctx) -> Cols {
    let mut m = Cols::default();
    for row in v["rows"].as_array().map(Vec::as_slice).unwrap_or_default() {
        if let Some(s) = row.as_str() {
            m.u = m.u.max(boite(s, true, c).w);
            continue;
        }
        let w = |k: usize| row[k].as_str().filter(|t| !t.trim().is_empty()).map(|t| boite(t, true, c).w);
        m = m.unir(Cols {
            i: w(0).map_or(0.0, |x| x + 0.8),
            g: w(1).unwrap_or(0.0),
            r: w(2).map_or(0.0, |x| x + 0.6),
            d: w(3).unwrap_or(0.0),
            n: row[4].as_str().filter(|t| !t.trim().is_empty()).map_or(0.0, |t| largeur_note(t) * 0.9 + 2.9),
            u: 0.0,
            s: row[3].as_str().map_or(0.0, |t| morceaux_calc(t, c).iter().map(|m| boite(m, true, c).w + 0.28).fold(0.0, f32::max)),
        });
    }
    Cols { d: m.d + 0.15, ..m }
}

/// Largeur d'une note : texte balisé dont les macros `\mot{clé}{texte}` ne montrent que le texte.
fn largeur_note(t: &str) -> f32 {
    let mut net = t.to_string();
    while let Some(p) = net.find("\\mot{").or_else(|| net.find("\\terme{")) {
        let Some((_, a)) = net[p..].find('{').and_then(|o| read_group(&net, p + o)) else { break };
        let Some((txt, b)) = read_group(&net, a) else { break };
        net.replace_range(p..b, &txt);
    }
    largeur_balisee(&net)
}

/// Les calculs d'une même question partagent l'axe de leurs signes `=` (ou `\iff`), sauf quand
/// leurs membres de gauche sont trop différents : les aligner creuserait un vide.
fn colonnes_de(steps: &[Value], c: &Ctx) -> Colonnes {
    const ECART: f32 = 4.0;
    let mut groupes: BTreeMap<(u64, bool), Vec<(usize, Cols)>> = BTreeMap::new();
    for st in steps {
        for e in st["body"].as_array().map(Vec::as_slice).unwrap_or_default().iter().filter(|e| e["t"] == "calc") {
            let fleche = e["rows"].as_array().and_then(|r| r.iter().find_map(|l| l[2].as_str())).is_some_and(|t| t.contains("iff") || t.contains("arrow"));
            groupes.entry((st["q"].as_u64().unwrap_or(0), fleche)).or_default().push((std::ptr::from_ref(e) as usize, mesure_calc(e, c)));
        }
    }
    let mut out = Colonnes::new();
    for g in groupes.into_values() {
        let large = g.iter().map(|(_, m)| m.g).fold(0.0, f32::max);
        let commun = g.iter().filter(|(_, m)| large - m.g <= ECART).fold(Cols::default(), |a, (_, m)| a.unir(*m));
        for (k, m) in g {
            // Un axe commun qui ferait déborder un calcul sur téléphone ne vaut pas la peine.
            let seul = large - m.g > ECART || (commun.total() > LIGNE && m.total() <= LIGNE);
            out.insert(k, if seul { m } else { commun });
        }
    }
    out
}

/// Palier pair, en em, au-dessus de `x` : la feuille de style a une règle par palier.
fn palier(x: f32) -> u32 {
    ((x / 2.0).ceil() as u32 * 2).clamp(8, 60)
}

fn calc_html(v: &Value, c: &Ctx) -> String {
    let m = c.colonnes.and_then(|t| t.get(&(std::ptr::from_ref(v) as usize)).copied()).unwrap_or_else(|| mesure_calc(v, c));
    let t = m.total();
    // Sans place pour ses deux membres, un calcul passe le membre de droite sous celui de gauche.
    let pile = (m.i + m.g).max(m.i + 1.2 + m.r + m.s).max(m.u);
    let mut cls = String::new();
    if m.n > 0.0 {
        let _ = write!(cls, " n{}", palier(t + m.n));
    }
    if m.g > 0.0 && pile < t * 0.92 {
        let _ = write!(cls, " p{}", palier(t * 0.86));
    }
    let mut out = format!(
        r#"<div class="calc"><div class="eqs{cls}" style="--i:{:.2};--g:{:.2};--r:{:.2};--d:{:.2};--n:{:.2};--t:{t:.2};--p:{pile:.2}">"#,
        m.i, m.g, m.r, m.d, m.n
    );
    for row in v["rows"].as_array().map(Vec::as_slice).unwrap_or_default() {
        if let Some(s) = row.as_str() {
            let _ = write!(out, r#"<div class="l"><span class="u">{}</span></div>"#, math_html(s, c, "\\displaystyle "));
            continue;
        }
        let cells = row.as_array().map(Vec::as_slice).unwrap_or_default();
        let get = |k: usize| cells.get(k).unwrap_or(&Value::Null);
        out.push_str(r#"<div class="l">"#);
        for (k, cls) in ["i", "g", "r", "d"].iter().enumerate() {
            if k == 3
                && let Some(t) = get(3).as_str()
                && morceaux_calc(t, c).len() > 1
            {
                let _ = write!(out, r#"<span class="d long">{}</span>"#, formule_coupable(t, c));
                continue;
            }
            let _ = write!(out, r#"<span class="{cls}">{}</span>"#, calc_cell(get(k), c));
        }
        if let Some(n) = get(4).as_str().filter(|n| !n.trim().is_empty()) {
            let _ = write!(out, r#"<span class="n">{}</span>"#, mk(n, c));
        }
        out.push_str("</div>");
    }
    out.push_str("</div></div>");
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
        other => {
            let corps = element(other, c, f);
            let aide = text_of(other, "indice");
            if aide.trim().is_empty() {
                return format!("<li><div>{corps}</div></li>");
            }
            f.indices.set(f.indices.get() + 1);
            let id = format!("xp-indice-{}", f.indices.get());
            let ouvert = f.page.indices.contains(&id);
            format!(
                r#"<li><div class="aidee"><div>{corps}</div>{}{}</div></li>"#,
                indice::bouton(&id, ouvert),
                indice::carte(&id, ouvert, &mk(aide, c))
            )
        }
    }
}

/// Contenu d'une formule entièrement prise dans `\boxed{…}`.
fn sans_cadre(tex: &str) -> Option<&str> {
    let mut t = tex.trim();
    for p in ["\\displaystyle", "\\large", "\\Large"] {
        t = t.strip_prefix(p).unwrap_or(t).trim_start();
    }
    let ouvre = t.strip_prefix("\\boxed").map(|r| t.len() - r.trim_start().len())?;
    let (_, fin) = read_group(t, ouvre)?;
    t[fin..].trim().trim_end_matches('.').is_empty().then(|| &t[ouvre + 1..fin - 1])
}

/// Un résultat réduit à une formule se compose en grand et ne se coupe qu'à ses relations.
fn formule_seule(p: &str) -> Option<&str> {
    let t = p.trim().strip_prefix('$')?;
    (math_end(p.trim(), 0) == Some(p.trim().len() - 1)).then(|| t.strip_suffix('$')).flatten()
}
/// Un paragraphe ou une formule qui n'est qu'un diagramme (`tikzcd`, `\\xymatrix`, `tikzpicture`),
/// entre `$…$` ou non : le moteur de figures le dessine.
fn schema_seul(p: &str) -> Option<&str> {
    let t = p.trim();
    let t = formule_seule(t).or_else(|| t.strip_prefix("\\[").and_then(|t| t.strip_suffix("\\]"))).unwrap_or(t).trim();
    let env = ["tikzcd", "tikzpicture"].iter().any(|e| t.starts_with(&format!("\\begin{{{e}}}")) && t.ends_with(&format!("\\end{{{e}}}")));
    (env || t.starts_with("\\xymatrix") && t.ends_with('}')).then_some(t)
}

fn mk_resultat(p: &str, c: &Ctx) -> String {
    formule_seule(p).map_or_else(|| mk(p, c), |t| formule_coupable(t, c))
}
fn largeur_resultat(p: &str, c: &Ctx) -> f32 {
    formule_seule(p).map_or(0.0, |_| largeurs(p.trim(), c).1)
}

fn paragraphe(s: &str, c: &Ctx) -> String {
    let t = s.trim_start();
    // « \textbf{Exemple.} Pour… » : le mot devient un badge, la phrase commence après lui.
    if t.starts_with("\\textbf{")
        && let Some((gras, fin)) = read_group(t, "\\textbf".len())
        && let Some((famille, mot, "")) = genre(&gras)
    {
        let reste = t[fin..].trim_start_matches([':', '.', ' ', '\u{a0}', '\u{202f}']);
        let h = mk(&majuscule(reste), c);
        return format!(r#"<p class="avec-et{}"><b class="et {famille}">{}</b>{}{h}</p>"#, aere(&h), esc(&majuscule(mot)), if h.is_empty() { "" } else { " " });
    }
    let h = mk(s, c);
    let cls = aere(&h);
    if cls.is_empty() { format!("<p>{h}</p>") } else { format!(r#"<p class="{}">{h}</p>"#, cls.trim()) }
}

fn element(v: &Value, c: &Ctx, f: &Figs) -> String {
    if let Some(s) = v.as_str() {
        return paragraphe(s, c);
    }
    let items = || v["items"].as_array().map(Vec::as_slice).unwrap_or_default();
    match v["t"].as_str().unwrap_or("p") {
        "p" | "eq" if schema_seul(text_of(v, "text")).is_some() => figure_html(&json!({ "kind": "tikz", "frame": false, "alt": text_of(v, "alt"), "width": v["width"], "aspect": v["aspect"], "code": schema_seul(text_of(v, "text")) }), f),
        "p" => paragraphe(text_of(v, "text"), c),
        "eq" => lignes_html(std::slice::from_ref(v), c),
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
        "lignes" => lignes_html(items(), c),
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
            let max = parts.iter().filter_map(Value::as_str).map(|p| if p.contains("\\mot") { 0.0 } else { largeur_resultat(p, c) }).fold(0.0, f32::max);
            let mut out = format!(r#"<p class="resultat" style="--w:{:.1}">"#, max + 0.4);
            for (k, p) in parts.iter().enumerate() {
                if k > 0
                    && let Some(m) = mots.get(k - 1).and_then(Value::as_str)
                {
                    let _ = write!(out, r#"<span class="mot">{}</span>"#, mk(m, c));
                }
                let _ = write!(out, r#"<span class="part">{}</span>"#, mk_resultat(p.as_str().unwrap_or(""), c));
            }
            out.push_str("</p>");
            out
        }
        "reflexe" => {
            let title = v["title"].as_str().filter(|t| !t.trim().is_empty()).unwrap_or("À retenir");
            let h = mk(text_of(v, "text"), c);
            let famille = genre(title).map_or("ret", |g| g.0);
            format!(r#"<p class="reflexe avec-et{}"><b class="et {famille}">{}</b> {h}</p>"#, aere(&h), mk(title, c))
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

/// « va-t-il », « est-elle », « peut-on » : un verbe et son sujet ne se séparent pas en fin de
/// ligne. Un signe de liaison invisible suit chacun de leurs traits d'union, hors des formules.
fn inversion_liee(s: &str) -> String {
    const SUJETS: [&str; 9] = ["t", "il", "elle", "on", "ils", "elles", "ce", "je", "nous"];
    s.split('$')
        .enumerate()
        .map(|(i, p)| {
            if i % 2 == 1 || !p.contains('-') {
                return p.to_string();
            }
            let mut out = String::with_capacity(p.len() + 8);
            for (j, m) in p.split('-').enumerate() {
                if j > 0 {
                    out.push('-');
                    let mot = m.split(|c: char| !c.is_alphabetic()).next().unwrap_or("");
                    if SUJETS.contains(&mot) {
                        out.push('\u{2060}');
                    }
                }
                out.push_str(m);
            }
            out
        })
        .collect::<Vec<_>>()
        .join("$")
}

/// Titre en question : le mot visé, puis un « ? » dans sa pastille mauve.
fn qst_h3_inner(raw: &str, c: &Ctx) -> (bool, String) {
    let raw = &*inversion_liee(raw);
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

/// Place des titres d'une section : les sous-paragraphes sont numérotés 1. 2. 3., et ceux qui portent
/// `"niveau": 3` se rangent dessous, a. b. c. Un titre seul à son niveau ne prend pas de numéro.
fn rangs(blocs: &[Value]) -> Vec<(u8, String)> {
    let niveau = |b: &Value| {
        let titre = text_of(b, "title");
        let vrai = b["type"].as_str() == Some("idee") && !titre.trim().is_empty() && genre(titre).is_none();
        if !vrai { 0u8 } else if b["niveau"].as_u64() == Some(3) { 3 } else { 2 }
    };
    let n: Vec<u8> = blocs.iter().map(niveau).collect();
    let total = n.iter().filter(|&&x| x == 2).count();
    let (mut deux, mut trois) = (0usize, 0usize);
    n.iter()
        .enumerate()
        .map(|(i, &x)| match x {
            2 => {
                deux += 1;
                trois = 0;
                (2, if total > 1 { format!("{deux}.") } else { String::new() })
            }
            3 => {
                trois += 1;
                let suivant = n[i + 1..].iter().take_while(|&&y| y != 2).any(|&y| y == 3);
                (3, if trois > 1 || suivant { format!("{}.", char::from(b'a' + ((trois - 1) % 26) as u8)) } else { String::new() })
            }
            _ => (2, String::new()),
        })
        .collect()
}

fn idee_html(blk: &Value, c: &Ctx, f: &Figs, place: (u8, &str), compteurs: &mut Compteurs) -> String {
    let (cls, head) = entete(text_of(blk, "title"), text_of(blk, "titleAr"), c, place, compteurs, |t| qst_h3_inner(t, c));
    let cls = if head.is_empty() { " idee--intro" } else { &cls };
    format!(r#"<section class="idee{cls}">{head}{}</section>"#, elements(&blk["body"], c, f))
}

fn cadre_html(blk: &Value, c: &Ctx, f: &Figs, compteurs: &mut Compteurs) -> String {
    let (cls, head) = entete(text_of(blk, "title"), text_of(blk, "titleAr"), c, (3, ""), compteurs, |t| (false, mk(t, c)));
    format!(r#"<section class="cadre{cls}">{head}{}</section>"#, elements(&blk["body"], c, f))
}

/// Application ou suite de questions : un énoncé, puis la solution à ouvrir. `num` : le rang du bloc dans la
/// fiche (identifiants de la page) ; `rang` : le numéro lu, « Questions 1 », « Application 2 ».
fn app_html(blk: &Value, c: &Ctx, f: &Figs, num: usize, rang: usize) -> String {
    let mot = if blk["type"].as_str() == Some("questions") { "Questions" } else { "Application" };
    let title = blk["title"].as_str().filter(|t| !t.trim().is_empty()).map(|t| mk(t.trim().trim_end_matches(':').trim_end(), c)).unwrap_or_else(|| format!(r#"{mot} <span class="nb">{rang}</span>"#));
    let mut out = format!(r#"<section class="app" data-app="{num}"><h4 class="et app-n">{title}</h4><div class="enonce"><div>"#);
    out.push_str(&elements(&blk["enonce"], c, f));
    let but = text_of(blk, "but");
    if !but.is_empty() {
        let _ = write!(out, r#"<p class="ar but-ar" lang="ar" dir="rtl"><b>المطلوب</b> {}</p>"#, mk(but, c));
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
        out.push_str("</section>");
        return out;
    }
    let colonnes = colonnes_de(steps, &c.solution(None));
    let sol = c.solution(Some(&colonnes));
    let sansq = steps.iter().all(|s| s["q"].as_u64().unwrap_or(0) == 0);
    let _ = write!(
        out,
        r#"<button type="button" class="crayon" aria-expanded="false" aria-controls="xp-cor-{num}" aria-label="Voir la solution" title="Voir la solution">{STYLO}</button><div class="solution{}" id="xp-cor-{num}" hidden><ol class="etapes">"#,
        if sansq { " sansq" } else { "" }
    );
    let mut prev_q: Option<u64> = None;
    for (k, st) in steps.iter().enumerate() {
        let q = st["q"].as_u64().unwrap_or(0);
        let first_of_q = prev_q != Some(q);
        let neuf = first_of_q && k > 0 && !sansq;
        let label = if first_of_q && q > 0 { format!("<b>{q}.</b>") } else { String::new() };
        let _ = write!(out, r#"<li class="etape{}" data-q="{q}"><span class="q">{label}</span><div>"#, if neuf { " neuf" } else { "" });
        // Ce que l'on fait à cette étape, en quelques mots : « Développer », « Conclure »…
        let geste = text_of(st, "titre").trim();
        if !geste.is_empty() {
            let _ = write!(out, r#"<p class="geste">{}</p>"#, mk(geste, &sol));
        }
        let corps = elements(&st["body"], &sol, f);
        out.push_str(&corps);
        if k + 1 == steps.len() && out.contains("blank-input") {
            out.push_str(r#"<p class="score" hidden><button type="button" class="refaire">Refaire les trous</button></p>"#);
        }
        out.push_str("</div></li>");
        prev_q = Some(q);
    }
    out.push_str("</ol></div></section>");
    out
}

/* ── Page ───────────────────────────────────────────────────────────────── */

fn plan_html(sections: &[Value]) -> String {
    let mut out = String::from(r#"<ol class="plan">"#);
    for (i, s) in sections.iter().enumerate() {
        let k = sec_key(s, i);
        let _ = write!(
            out,
            r#"<li><button type="button" data-xp-go="{k}"><span><b class="let">{}.</b> {}</span><small data-prog="{k}"></small></button></li>"#,
            section_letter(i),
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
        "tikz": tikz_url(page.root_prefix),
        "revealed": revealed,
        "preview": page.preview,
    });
    data.to_string().replace("</", "<\\/")
}

fn is_express_label(s: &str) -> bool {
    let t = s.trim();
    t.eq_ignore_ascii_case("révision express")
        || t.eq_ignore_ascii_case("revision express")
        || t == "مراجعة سريعة"
}

fn accueil_html(doc: &Value, f: &Figs, num: usize) -> String {
    let c = Ctx::plain();
    let h = &doc["header"];
    let a = &doc["accueil"];
    let title = text_of(h, "title");
    let sub = h["subtitle"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !is_express_label(s))
        .unwrap_or("");
    let sub_ar = text_of(h, "subtitleAr").trim();
    let sub_ar = if is_express_label(sub_ar) { "" } else { sub_ar };
    let ar_line: Vec<&str> = [text_of(h, "titleAr").trim(), sub_ar].into_iter().filter(|s| !s.is_empty()).collect();
    let mut out = format!(
        r#"<section class="chap vue" id="xp-accueil" data-k="" data-court="" data-sync="acc"><header class="une"><div class="une-t"><h1 tabindex="-1">{}</h1>{}{}</div>{}</header>"#,
        // « y a-t-il » reste sur une ligne.
        mk(&title.replace("-t-", "\u{2060}-\u{2060}t\u{2060}-\u{2060}"), &c),
        if sub.trim().is_empty() { String::new() } else { format!(r#"<p class="sous">{}</p>"#, mk(sub, &c)) },
        ar_badge(&ar_line.join(" · "), "p", &c),
        if num == 0 { String::new() } else { format!(r#"<span class="une-n" aria-label="Chapitre {num}"><small aria-hidden="true">Chapitre</small><b aria-hidden="true">{num}</b></span>"#) }
    );
    // Introduction et image côte à côte : une photo en couleur (technologie, ciel, sport…)
    // ou, plus rarement, le portrait gris d'un savant (sans `photo`). L'image accompagne
    // le texte qui le présente, la citation s'ouvre sous l'ensemble.
    let intro: Vec<&str> = a["intro"].as_array().map(|v| v.iter().filter_map(Value::as_str).filter(|t| !t.trim().is_empty()).collect()).unwrap_or_default();
    let p = &a["portrait"];
    let name = text_of(p, "name");
    let q = text_of(p, "quote");
    let photo = p["photo"] == true;
    let (cadre, taille) = if photo { ("gauss photo", r#"width="640" height="480""#) } else { ("gauss", r#"width="480" height="600""#) };
    if !intro.is_empty() || !name.is_empty() {
        let seul = if intro.is_empty() { " seul" } else if name.is_empty() { " sans-portrait" } else { "" };
        let _ = write!(out, r#"<div class="savant{seul}">"#);
        if !name.is_empty() {
            let img = text_of(p, "src");
            let img_html = if img.is_empty() {
                format!(r#"<span class="initiale" aria-hidden="true">{}</span>"#, esc(&name.chars().next().map(String::from).unwrap_or_default()))
            } else {
                format!(
                    r#"<img src="{}" alt="{}" {taille} decoding="async">"#,
                    esc_attr(&resolve_media_src(img, &f.chapter_dir(), f.page.root_prefix)),
                    esc_attr(text_of(p, "alt"))
                )
            };
            let caption = format!(r#"<span class="nom">{}<small>{}</small></span>"#, esc(name), esc(text_of(p, "dates")));
            if q.is_empty() {
                let _ = write!(out, r#"<figure class="{cadre}"><span class="cliche">{img_html}</span>{caption}</figure>"#);
            } else {
                let _ = write!(
                    out,
                    r#"<button type="button" class="{cadre}" aria-expanded="false" aria-controls="xp-quote"><span class="cliche">{img_html}</span>{caption}<span class="cite-ind">Citation</span></button>"#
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

/// Auto-évaluation : une case par savoir-faire et, à côté, le paragraphe à relire quand la case
/// reste vide. Le bouton est hors de l'étiquette : l'ouvrir ne coche rien.
fn bilan_html(s: &Value, sections: &[Value]) -> String {
    let items = s["bilan"].as_array().map(Vec::as_slice).unwrap_or_default();
    if items.is_empty() {
        return String::new();
    }
    let c = Ctx::plain();
    let mut out = String::from(
        r#"<section class="bilan"><h3><span>Auto-évaluation <em class="maitrise" hidden>tout est acquis</em></span><span class="ar badge" lang="ar" dir="rtl">أقيّم نفسي</span></h3>"#
    );
    for it in items {
        let (phrase, lien) = express::bilan_lien(it.as_str().unwrap_or(""));
        let _ = write!(out, r#"<div class="acquis"><label><input type="checkbox" class="eval-check">{CASE}<span class="txt">{}</span></label>"#, mk(phrase, &c));
        if let Some(i) = lien.and_then(|id| sections.iter().position(|x| text_of(x, "id") == id)) {
            let _ = write!(
                out,
                r#"<button type="button" class="revoir" data-xp-go="{}">Revoir {}</button>"#,
                sec_key(&sections[i], i),
                section_letter(i)
            );
        }
        out.push_str("</div>");
    }
    out.push_str("</section>");
    out
}

/// Largeur d'un titre dans la police Marcellus, en cadratins (1 = la taille du texte).
/// Le style s'en sert pour garder les titres « A. » sur une seule ligne quand c'est possible.
fn largeur_titre(titre: &str) -> f64 {
    math_engine::analyze::plain_title(titre)
        .chars()
        .map(|c| match c {
            '’' | '\'' | ',' | '.' | ':' | ';' => 0.21,
            'i' | 'j' | 'l' | 'î' | 'ï' | 'I' | 'J' => 0.25,
            ' ' | '(' | ')' | '[' | ']' | '1' | '|' => 0.3,
            'f' | 'r' | 's' | 't' | '-' => 0.37,
            'w' | 'A' | 'C' | 'D' | 'G' | 'H' | 'N' | 'U' | 'V' | 'X' => 0.71,
            'm' | 'O' | 'Q' | '0' => 0.84,
            'M' | 'W' => 1.02,
            c if c.is_ascii_lowercase() || c.is_ascii_uppercase() || c.is_ascii_digit() => 0.55,
            // Accents, signes et lettres de formules.
            _ => 0.6,
        })
        .sum()
}

/// Page complète d'une fiche express.
pub fn render_express_view(doc: &Value, page: &ExpressPage) -> String {
    let named = express::assign_blank_ids(doc);
    let doc = named.as_ref();
    let sh = json_engine::pedagogy::sheet_hash(page.path);
    let f = Figs::new(page);
    let sections = doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
    let title = text_of(&doc["header"], "title");

    let mut body = accueil_html(doc, &f, page.chapter_num);
    let mut g = 0usize;
    let (mut app_num, mut applications, mut questions) = (0usize, 0usize, 0usize);
    let mut compteurs = Compteurs::default();
    for (i, s) in sections.iter().enumerate() {
        let k = sec_key(s, i);
        let c0 = Ctx::plain();
        let lg = largeur_titre(text_of(s, "title")).max(4.0);
        // Trop long pour une ligne de téléphone : deux lignes, à la taille normale.
        let long = if lg > 17.6 { " data-long" } else { "" };
        let _ = write!(
            body,
            r#"<section class="chap" id="xp-s-{k}" data-k="{k}" data-court="{}" data-sync="s-{i}" aria-labelledby="xp-t-{k}"><header class="ouverture"><h2 id="xp-t-{k}" tabindex="-1" style="--lg:{lg:.1}"{long}><span class="let">{}.</span> <span class="t">{}</span></h2>{}</header>"#,
            esc_attr(text_of(s, "court")),
            section_letter(i),
            qst_h3_inner(text_of(s, "title"), &c0).1,
            ar_badge(text_of(s, "titleAr"), "p", &c0)
        );
        // Une ancienne fiche écrit parfois dans `depart` le texte d'ouverture de la section :
        // il se lit comme un paragraphe. Le couple « départ / objectif » n'est plus affiché.
        let ouvre = text_of(s, "depart");
        if !ouvre.trim().is_empty() && text_of(s, "objectif").trim().is_empty() {
            let _ = write!(body, r#"<p class="chapeau">{}</p>"#, mk(ouvre, &c0));
        }
        let mut in_apps = false;
        let rangs = rangs(s["blocks"].as_array().map(Vec::as_slice).unwrap_or_default());
        for (bi, blk) in s["blocks"].as_array().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
            g += 1;
            let sync = |h: String| if page.preview { with_sync(h, &format!("b-{i}-{bi}")) } else { h };
            let c = Ctx { trous: blk["trous"].as_object(), bid_prefix: Some(format!("b:{sh}:{}:", express::rang(blk, g))), colonnes: None };
            let ty = blk["type"].as_str().unwrap_or("");
            let travail = express_types::a_solution(ty);
            if travail && !in_apps {
                body.push_str(r#"<div class="exercices">"#);
                in_apps = true;
            } else if !travail && in_apps {
                body.push_str("</div>");
                in_apps = false;
            }
            match ty {
                "idee" => body.push_str(&sync(idee_html(blk, &c, &f, (rangs[bi].0, &rangs[bi].1), &mut compteurs))),
                "cadre" => body.push_str(&sync(cadre_html(blk, &c, &f, &mut compteurs))),
                _ if travail => {
                    app_num += 1;
                    let rang = if ty == "questions" { &mut questions } else { &mut applications };
                    *rang += 1;
                    body.push_str(&sync(app_html(blk, &c, &f, app_num, *rang)));
                }
                _ => {}
            }
        }
        if in_apps {
            body.push_str("</div>");
        }
        body.push_str(&bilan_html(s, sections));
        body.push_str("</section>");
    }

    // pages statiques (/fiches/…) : préfixe « / », le lien revient dans l'app
    // un problème revient à l'onglet « Problèmes », une fiche au programme
    let probleme = page.chapter_id == "problemes";
    let back = format!("{}#/eleve/{}{}", if page.root_prefix == "/" { "/" } else { "" }, esc_attr(page.class_id), if probleme { "?tab=problemes" } else { "" });
    let retour = if probleme { "Retour aux problèmes" } else { "Retour au programme" };
    let pct = page.pct;
    let plan = plan_html(sections);
    // Une fiche à figures s'ouvre quand elles sont prêtes : le voile couvre la préparation (runtime.js).
    let tikz = body.contains(r#"data-kind="tikz""#);
    let voile = if page.preview || !(tikz || body.contains(r#"data-kind="manim""#)) {
        String::new()
    } else {
        let moteur = if tikz { format!(r#"<link rel="modulepreload" href="{}">"#, esc_attr(&tikz_url(page.root_prefix))) } else { String::new() };
        format!(r#"<div class="mx-voile" role="status" aria-live="polite">{moteur}{}</div>"#, attente(Lieu::Fiche, "Chargement de la fiche…"))
    };
    format!(
        r##"{voile}<main class="xp{pv_cls}" id="xp" data-sheet="{sh}" data-stage="{stage}" style="--rev-pct:{pct}">
<header class="barre"><a class="retour" href="{back}" aria-label="{retour}" title="{retour}">{back_ic}</a><p class="titre-b"><button type="button" class="marque" data-xp-go="">{title_html}</button><span id="ou" class="ou"></span></p><span class="barre-d"><span id="les-pct" class="pct" title="{tip}" aria-label="{tip}">{pct}%</span><button type="button" class="sommaire" data-xp-menu aria-haspopup="dialog" aria-label="Sommaire" title="Sommaire">{list_ic}</button><button type="button" class="plus" popovertarget="xp-options" aria-haspopup="menu" aria-expanded="false" aria-label="Options de la fiche" title="Options">{dots_ic}</button></span></header>
{body}
<dialog class="xp-menu" aria-label="Sommaire"><button type="button" class="rond ferme-d" aria-label="Fermer">{close_ic}</button><p>Sommaire</p>{plan}</dialog>
{options}
<div class="bulle xp-picker" popover="manual" hidden role="group" aria-label="Aide à la réponse"></div>
<div class="bulle def xp-def" popover="manual" hidden role="tooltip"></div>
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
            indices: BTreeSet::new(),
            chapter_num: 0,
            planche: None,
        }
    }

    #[test]
    fn bilan_offers_the_paragraph_to_read_again_outside_the_checkbox_label() {
        let doc = serde_json::json!({ "format": "express", "header": { "title": "Suites" }, "sections": [
            { "id": "a", "title": "Suites", "blocks": [] },
            { "id": "k", "title": "Critères de convergence", "blocks": [], "bilan": [r"Je sais encadrer $u_n$. \voir{k}", "Je sais conclure."] }
        ] });
        let h = render_express_view(&doc, &page());
        assert!(h.contains(r#"</span></label><button type="button" class="revoir" data-xp-go="k">Revoir B</button></div>"#), "{h}");
        assert_eq!(h.matches("class=\"eval-check\"").count(), 2);
        assert_eq!(h.matches("class=\"revoir\"").count(), 1);
        assert!(!h.contains("voir{"));
    }

    #[test]
    fn markup_splits_math_around_blanks_and_keeps_macros() {
        let c = Ctx::plain();
        let h = mk(r"Soit $z=\blank[k]{x+iy}$, \mot{ecrire}{écrire} ~ \textbf{gras} : \blank[t]{unique}", &c);
        assert!(h.contains(r#"data-tex="z={}""#), "{h}");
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
              "trous": { "s1": { "mode": "choix", "choix": ["3"], "erreurs": { "3": "non" } } } }
        ] }] });
        let html = render_express_view(&doc, &page());
        let sh = json_engine::pedagogy::sheet_hash(page().path);
        assert!(html.contains(&format!(r#"data-bid="b:{sh}:1:c1""#)), "{html}");
        assert!(html.contains(r#"data-id="s1""#) && !html.contains(&format!("b:{sh}:2:s1")));
        assert!(html.contains("data-mode=\"choix\"") && html.contains("data-choices=\"[&quot;2&quot;,&quot;3&quot;]\""));
        assert!(html.contains(r#"<span class="n">car</span>"#));
        assert!(html.contains(r#"Application <span class="nb">1</span>"#) && html.contains(r#"data-xp-go="a""#));
    }

    #[test]
    fn la_ponctuation_reste_avec_le_trou() {
        let c = Ctx { trous: None, bid_prefix: None, colonnes: None };
        let h = mk(r"est \blank[a]{positif}. Donc \blank[b]{vrai} ; et \blank[c]{non} fini", &c);
        assert_eq!(h.matches(r#"<span class="court">"#).count(), 2, "{h}");
        assert!(h.contains(".</span> Donc") && h.contains("\u{202f};</span> et"), "{h}");
    }

    #[test]
    fn un_trou_revele_la_reponse_au_toucher() {
        let trous = json!({ "a": { "choix": ["3"] } });
        let c = Ctx { trous: trous.as_object(), bid_prefix: None, colonnes: None };
        let h = mk(r"vaut \blank[a]{2}", &c);
        assert!(h.contains(r#"data-mode="clic""#) && h.contains(">···</button>") && !h.contains("data-choices"), "{h}");
    }

    #[test]
    fn sous_paragraphes_numerotes_sur_deux_niveaux() {
        let i = |t: &str| json!({ "type": "idee", "title": t });
        let s = |t: &str| json!({ "type": "idee", "title": t, "niveau": 3 });
        let r = |b: &[Value]| rangs(b).into_iter().map(|(n, x)| format!("{n}{x}")).collect::<Vec<_>>();
        assert_eq!(r(&[i(""), i("Un ?"), s("Aa ?"), i("Exemple"), s("Bb ?"), i("Deux ?"), s("Seul ?"), json!({ "type": "application" })]), ["2", "21.", "3a.", "2", "3b.", "22.", "3", "2"]);
        assert_eq!(r(&[i("Seul ?")]), ["2"], "un titre seul ne prend pas de numéro");
        let doc = json!({ "format": "express", "header": { "title": "T" }, "sections": [{ "id": "a", "title": "Q ?", "blocks": [i("Un"), i("Deux"), s("Sous")] }] });
        let html = render_express_view(&doc, &page());
        assert!(html.contains(r#"<header class="titre n2"><h3><span class="num">1.</span> <span class="t">Un</span></h3>"#), "{html}");
        assert!(html.contains(r#"<header class="titre n3"><h4><span class="t">Sous</span></h4>"#), "{html}");
    }

    #[test]
    fn les_questions_se_numerotent_d_une_partie_a_l_autre() {
        let q = |titre: &str| json!({ "type": "questions", "title": titre, "enonce": [{ "t": "ol", "items": [{ "text": "Calculer.", "indice": "Une piste." }, "Conclure."] }], "etapes": [{ "q": 1, "titre": "Faire", "body": ["\\blank[z]{1}"] }] });
        let doc = json!({ "format": "express", "header": { "title": "T" }, "sections": [
            { "id": "a", "title": "A ?", "blocks": [q(""), { "type": "application", "enonce": ["E"], "etapes": [] }, q("")] },
            { "id": "b", "title": "B ?", "blocks": [q(""), q("Pour finir")] }] });
        let html = render_express_view(&doc, &page());
        for n in 1..=3 {
            assert_eq!(html.matches(&format!(r#"<h4 class="et app-n">Questions <span class="nb">{n}</span></h4>"#)).count(), 1, "{html}");
        }
        assert!(html.contains(r#"Application <span class="nb">1</span>"#) && html.contains(r#"<h4 class="et app-n">Pour finir</h4>"#), "{html}");
        assert!(!html.contains(r#"Questions <span class="nb">4</span>"#));
        // Chacune a son bouton « ? » et sa solution, avec des identifiants différents.
        for n in 1..=4 {
            assert!(html.contains(&indice::bouton(&format!("xp-indice-{n}"), false)), "indice {n}");
        }
        assert!(html.contains(r#"id="xp-cor-1""#) && html.contains(r#"id="xp-cor-5""#));
    }

    #[test]
    fn un_probleme_a_ses_indices_et_revient_a_son_onglet() {
        let doc = json!({ "format": "express", "header": { "title": "T", "subtitle": "" }, "sections": [{ "id": "a", "title": "A ?", "blocks": [
            { "type": "application", "title": "Questions", "enonce": [{ "t": "ol", "items": ["Seule.", { "text": "Calculer $x$.", "indice": "Penser à $x^2$." }] }],
              "etapes": [{ "q": 1, "body": ["R"] }] }] }] });
        let mut p = page();
        p.chapter_id = "problemes";
        let html = render_express_view(&doc, &p);
        // Le même bouton « ? » et la même carte que dans les exercices, fermés d'abord.
        assert_eq!(html.matches(&indice::bouton("xp-indice-1", false)).count(), 1, "{html}");
        assert!(html.contains(r#"<div class="exo-hint" id="xp-indice-1" hidden>"#), "{html}");
        p.indices.insert("xp-indice-1".into());
        assert!(render_express_view(&doc, &p).contains(r#"<div class="exo-hint" id="xp-indice-1">"#));
        assert!(html.contains("Penser à ") && !html.contains(r#"<p class="sous">"#), "{html}");
        assert!(html.contains("?tab=problemes") && html.contains("Retour aux problèmes"), "{html}");
        assert!(render_express_view(&doc, &page()).contains("Retour au programme"));
    }

    #[test]
    fn paragraphes_lettres_et_formules_sans_numero() {
        let doc = json!({ "format": "express", "header": { "title": "T" }, "sections": [
            { "id": "a", "title": "A", "depart": "Ouverture seule.", "blocks": [{ "type": "idee", "body": [
                { "t": "eq", "label": "module", "text": "$|z|$", "encadre": true },
                { "t": "lignes", "items": [{ "label": "$z$ réel", "text": "$z=\\bar z$", "encadre": true }, { "label": "$z$ nul", "text": "$z=0$" }] }
            ] }, { "type": "application", "enonce": ["E"], "etapes": [{ "q": 1, "titre": "Remplacer $x$", "body": [{ "t": "eq", "text": "$1$" }] }] }] },
            { "id": "b", "title": "Comment calculer ?", "court": "Calculer", "depart": "Texte masqué.", "objectif": "But masqué.", "blocks": [] }
        ] });
        let html = render_express_view(&doc, &page());
        // Seule, une formule nommée n'a pas de puce ; à plusieurs, une puce par idée.
        assert!(html.contains("<div class=\"formule nommee cle\"><p class=\"nom-f\">Module\u{202f}:</p><div class=\"eq\" style=\"--w:"), "{html}");
        assert!(html.contains(r#"<ul class="puces" style="--n:"#) && html.contains(r#"<li><div class="formule nommee cle"><p class="nom-f">"#) && html.matches("<li><div class=\"formule nommee").count() == 2, "{html}");
        assert_eq!(annonce("$f''\\ge0$ sur $I$"), "$f''\\ge0$ sur $I$\u{202f}:");
        assert_eq!(annonce("$OABC$ est un parallélogramme si"), "$OABC$ est un parallélogramme si");
        assert_eq!(annonce("Somme : un réel"), "Somme : un réel");
        let phrases = json!([{ "label": "$OABC$ est un parallélogramme si", "text": "$1$" }, { "label": "Somme", "text": "$2$" }]);
        assert!(lignes_html(phrases.as_array().expect("liste"), &Ctx::plain()).starts_with(r#"<ul class="puces"><li>"#), "une phrase ne crée pas de colonne");
        assert!(largeur_phrase(r"\blank[c]{cercle} de centre donné", &Ctx::plain()) > largeur_texte(" de centre donné") + 2.0, "le texte après un trou compte");
        assert!(!html.contains(r#"class="no""#) && !html.contains("(1)"), "les formules ne sont pas numérotées");
        assert!(html.contains(r#"<span class="let">A.</span>"#) && html.contains(r#"<span class="let">B.</span> <span class="t"><span class="q-corps">"#), "{html}");
        assert!(html.contains(r#"<b class="let">B.</b> Calculer</span>"#), "{html}");
        assert!(html.contains(r#"<p class="geste">Remplacer "#), "{html}");
        assert!(html.contains("Ouverture seule.") && !html.contains("Texte masqué.") && !html.contains("But masqué."));
    }

    #[test]
    fn un_titre_en_question_finit_par_sa_pastille() {
        let doc = json!({ "format": "express", "header": { "title": "T" }, "sections": [{ "id": "a", "title": "Où est $z$ ?", "blocks": [
            { "type": "idee", "title": "Une question ?", "reponse": "Ancien champ." }, { "type": "idee", "title": "Pas une question" }
        ] }] });
        let html = render_express_view(&doc, &page());
        assert_eq!(html.matches(r#"<span class="q-pt">?</span>"#).count(), 2, "{html}");
        assert!(!html.contains("Ancien champ."), "un titre se suffit : rien ne s'ajoute dessous");
    }

    #[test]
    fn genres_donnent_un_badge_et_une_couleur() {
        assert_eq!(genre("Définition"), Some(("def", "Définition", "")));
        assert_eq!(genre("Propriété"), Some(("prop", "Propriété", "")));
        assert_eq!(genre("Théorème"), Some(("prop", "Théorème", "")));
        assert_eq!(genre("À retenir :"), Some(("ret", "À retenir", "")));
        assert_eq!(genre("Méthode\u{a0}: résoudre $z=1$"), Some(("met", "Méthode", "résoudre $z=1$")));
        assert_eq!(genre("Méthode du pivot"), None);
        assert_eq!(genre("Exemples de suites"), None);
        assert_eq!(genre(""), None);
        let c = Ctx::plain();
        assert!(paragraphe(r"\textbf{Exemple.} pour $z=1$", &c).starts_with(r#"<p class="avec-et"><b class="et ex">Exemple</b> Pour "#));
        assert!(paragraphe(r"\textbf{Hérédité.} Supposons", &c).contains("<b>Hérédité.</b>"));
        let p = page();
        let f = Figs::new(&p);
        let mut cpt = Compteurs::default();
        let h = cadre_html(&json!({ "title": "Attention", "body": ["Ne pas diviser."] }), &c, &f, &mut cpt);
        assert!(h.starts_with(r#"<section class="cadre note att"><header class="titre"><h3 class="et att">Attention</h3>"#), "{h}");
        let d1 = idee_html(&json!({ "title": "Définition", "body": ["a"] }), &c, &f, (2, ""), &mut cpt);
        let d2 = idee_html(&json!({ "title": "Définition", "body": ["b"] }), &c, &f, (2, ""), &mut cpt);
        let p1 = cadre_html(&json!({ "title": "Propriété", "body": ["c"] }), &c, &f, &mut cpt);
        assert!(d1.contains(r#"<h3 class="et def">Définition <span class="nb">1</span></h3>"#), "{d1}");
        assert!(d2.contains(r#"<h3 class="et def">Définition <span class="nb">2</span></h3>"#), "{d2}");
        assert!(p1.contains(r#"<h3 class="et prop">Propriété <span class="nb">1</span></h3>"#), "{p1}");
        assert!(idee_html(&json!({ "body": ["x"] }), &c, &f, (2, ""), &mut cpt).starts_with(r#"<section class="idee idee--intro"><p>"#));
    }

    #[test]
    fn la_ponctuation_haute_reste_avec_sa_formule() {
        let h = mk("dans $z$ : mêmes règles, $z$ ? Oui", &Ctx::plain());
        assert_eq!(h.matches("\u{202f}:</span> mêmes").count(), 1, "{h}");
        assert_eq!(h.matches("\u{202f}?</span> Oui").count(), 1, "{h}");
    }

    #[test]
    fn tikz_figure_resolves_file_from_manifest_convention_or_inline_code() {
        let mut p = page();
        p.figures.insert("hero".into(), "figures/heros.tikz".into());
        let f = Figs::new(&p);
        let a = figure_html(&json!({ "kind": "tikz", "ref": "hero", "width": "320", "aspect": "4/3" }), &f);
        assert!(a.contains(r#"data-src="public/data/2eme-bac-sc-ex/complexes/figures/heros.tikz""#), "{a}");
        assert!(a.contains("width:320px") && a.contains("aspect-ratio:4/3"), "{a}");
        assert!(!a.contains("recit"));
        let r = figure_html(&json!({ "kind": "tikz", "ref": "hero", "recit": true, "aspect": 1.25 }), &f);
        assert!(r.contains(r#"class="fig-box recit""#) && r.contains("aspect-ratio:1.25"), "{r}");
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

    /// Une scène Manim prend la place d'une figure : même boîte, son code, et une image déjà prête dans une page statique.
    #[test]
    fn scene_manim_dans_la_boite_d_une_figure() {
        let mut p = page();
        let v = json!({ "t": "figure", "kind": "manim", "code": "from manim import *\nclass S(Scene):\n    pass", "alt": "Un cercle", "recit": true, "instant": 2.5, "legend": "Un cercle" });
        let a = figure_html(&v, &Figs::new(&p));
        assert!(a.contains(r#"class="fig-box recit" data-kind="manim""#) && a.contains(r#"data-instant="2.5""#), "{a}");
        assert!(a.contains("import *&#10;class S(Scene):") && a.contains("aspect-ratio:16/9") && !a.contains("data-src"), "{a}");
        assert!(a.contains(r#"role="img" aria-label="Un cercle"></div>"#), "{a}");
        p.planche = Some(&|code, src, t| (code.contains("class S") || src.ends_with("figures/s.py")).then(|| format!("<svg data-t=\"{}\"></svg>", t.unwrap_or(-1.0))));
        let b = figure_html(&v, &Figs::new(&p));
        assert!(b.contains(r#"<div class="xp-planche"><svg data-t="2.5"></svg></div>"#), "{b}");
        // Par son nom, la scène vient du fichier `.py` du chapitre, même si le manifeste connaît un dessin de ce nom.
        p.figures.insert("s".into(), "figures/s.tikz".into());
        let c = figure_html(&json!({ "kind": "manim", "ref": "s" }), &Figs::new(&p));
        assert!(c.contains("figures/s.py\"") && !c.contains("data-code") && c.contains(r#"data-t="-1""#), "{c}");
        // Sans figure TikZ, la page garde son voile mais ne demande pas le moteur TikZ.
        let h = render_express_view(&json!({ "format": "express", "header": { "title": "T" }, "sections": [{ "id": "a", "title": "A", "blocks": [{ "type": "idee", "body": [v] }] }] }), &p);
        assert!(h.contains("mx-voile") && !h.contains("modulepreload"), "{h}");
    }

    /// Un diagramme écrit comme une formule est dessiné, sans cadre ; une vraie formule reste une formule.
    #[test]
    fn diagramme_seul_devient_une_figure() {
        let p = page();
        let (f, c) = (Figs::new(&p), Ctx::plain());
        for t in [r#"\begin{tikzcd}A\arrow[r,"f"]&B\end{tikzcd}"#, r"$\xymatrix{A \ar[r] & B}$", r"\[\begin{tikzpicture}\draw (0,0)--(1,1);\end{tikzpicture}\]"] {
            let h = element(&json!({ "t": "eq", "text": t, "alt": "Une flèche", "aspect": 2 }), &c, &f);
            assert!(h.contains(r#"data-kind="tikz""#) && h.contains("data-code=") && h.contains("aspect-ratio:2"), "{h}");
        }
        assert!(schema_seul(r"$x^2+1$").is_none());
        assert!(schema_seul(r"Voici \begin{tikzcd}A\end{tikzcd}").is_none(), "du texte autour : paragraphe");
    }

    /// Dans un titre, le verbe reste avec son sujet ; les autres traits d'union restent libres.
    #[test]
    fn le_verbe_reste_avec_son_sujet() {
        assert_eq!(inversion_liee("Pourquoi n’y en a-t-il pas d’autres ?"), "Pourquoi n’y en a-\u{2060}t-\u{2060}il pas d’autres ?");
        assert_eq!(inversion_liee("Peut-on lire $a-il$ ?"), "Peut-\u{2060}on lire $a-il$ ?");
        assert_eq!(inversion_liee("Qu’est-ce qu’un sous-anneau ?"), "Qu’est-\u{2060}ce qu’un sous-anneau ?");
    }
}
