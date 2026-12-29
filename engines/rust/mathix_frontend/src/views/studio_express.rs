//! Studio : éditeur des fiches « Révision express » (`"format": "express"`).
//!
//! Chaque champ porte un pointeur JSON (`data-ptr`) et un format de saisie (`data-fmt`) ;
//! deux actions suffisent ([`Action::StudioXpSet`], [`Action::StudioXpArr`]), la logique
//! d'édition vit dans `json_engine::express_edit`. Les figures se règlent ici : sorte
//! (image ou TikZ), figure du chapitre, code TikZ ou fichier image, largeur, alignement,
//! habillage, proportions, cadre. Le code TikZ vit dans le dossier du chapitre
//! (`public/data/<classe>/<chapitre>/figures/<id>.tikz`, déclaré au manifeste) ou dans la fiche.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use json_engine::express::{self, block_texts, scan_blanks, section_letter};
use json_engine::express_edit::{self, FigureSite};
use json_engine::express_types::{self, BLOCS};
use serde_json::Value;

use crate::actions::{data_action, Action};
use crate::html::{esc, esc_attr, icon};
use crate::math_html::resolve_media_src;
use crate::views::express::{render_express_view, ExpressPage, TIKZ_V};

use super::studio::{render_command_bar, StudioState};
use super::studio_contenu::{champs, choix_des_trous};

/// Ce que l'éditeur sait du chapitre de la fiche ouverte.
#[derive(Debug, Clone, Default)]
pub struct XpStudioCtx {
    pub class_id: String,
    pub chapter_id: String,
    /// Figures déclarées au manifeste du chapitre : id → (titre, chemin du fichier TikZ).
    pub figures: BTreeMap<String, (String, String)>,
    /// Scènes déclarées au même endroit : id → (titre, chemin du fichier `.py`). Un dessin peut porter le même nom.
    pub scenes: BTreeMap<String, (String, String)>,
    /// Manifeste du chapitre reçu (sinon on ne signale pas les références inconnues).
    pub manifest_loaded: bool,
    /// Dictionnaire partagé des mots de consigne (`data/consignes.json`).
    pub consignes: Option<Value>,
    /// Indices ouverts dans l'aperçu.
    pub indices: BTreeSet<String>,
}

impl XpStudioCtx {
    /// `data/<classe>/<chapitre>/…` → classe et chapitre.
    pub fn from_path(path: &str) -> Option<Self> {
        let mut it = path.trim_start_matches('/').split('/');
        (it.next()? == "data").then_some(())?;
        let (class_id, chapter_id) = (it.next()?.to_string(), it.next()?.to_string());
        Some(Self { class_id, chapter_id, ..Self::default() })
    }

    pub fn manifest_path(&self) -> String {
        json_engine::routing::figures_du_chapitre(&self.class_id, &self.chapter_id)
    }

    pub fn read_manifest(&mut self, man: Option<&Value>) {
        self.manifest_loaded = man.is_some();
        (self.scenes, self.figures) = man
            .and_then(|m| m["figures"].as_array())
            .into_iter()
            .flatten()
            .filter_map(|f| {
                let path = f["path"].as_str().unwrap_or("").to_string();
                Some((f["id"].as_str()?.to_string(), (f["title"].as_str().unwrap_or("").to_string(), path)))
            })
            .partition(|(_, (_, path))| path.ends_with(".py"));
    }

    /// Figures du chapitre d'une sorte : les dessins (`tikz`) ou les scènes (`manim`).
    fn du_chapitre(&self, sorte: &str) -> &BTreeMap<String, (String, String)> {
        if sorte == "manim" { &self.scenes } else { &self.figures }
    }

    /// Lint du format + figures absentes du manifeste.
    pub fn lint(&self, doc: &Value) -> Vec<String> {
        let mut msgs = express::lint(doc, self.consignes.as_ref());
        if self.manifest_loaded {
            let mut seen = BTreeSet::new();
            for s in express_edit::figures(doc) {
                if s.kind != "media" && !s.target.is_empty() && !self.du_chapitre(&s.kind).contains_key(&s.target) && seen.insert((s.kind.clone(), s.target.clone())) {
                    msgs.push(format!("Figure « {} » absente du manifeste du chapitre.", s.target));
                }
            }
        }
        msgs
    }
}

/* ---------- petites briques de formulaire ---------- */

fn set_attrs(ptr: &str, fmt: &str) -> String {
    format!(r#"{} data-ptr="{}" data-fmt="{fmt}""#, data_action(Action::StudioXpSet), esc_attr(ptr))
}

pub(super) fn arr_attrs(ptr: &str, op: &str, idx: usize, tpl: &str) -> String {
    format!(
        r#"{} data-ptr="{}" data-op="{op}" data-idx="{idx}" data-tpl="{tpl}""#,
        data_action(Action::StudioXpArr),
        esc_attr(ptr)
    )
}

/// Bouton qui ouvre l'atelier TikZ (`assets/js/express/atelier-tikz.js`) pour ajouter une
/// figure au pointeur `ptr` ; rien n'est ajouté avant la validation dans la fenêtre.
pub(super) fn atelier_attrs(ptr: &str, tpl: &str) -> String {
    format!(r#"data-atelier="insere" aria-haspopup="dialog" data-ptr="{}" data-tpl="{tpl}""#, esc_attr(ptr))
}

/// Ce que l'atelier doit savoir : le moteur, et les figures du chapitre avec leur fichier (`src` : tel qu'un média l'écrit).
pub(super) fn atelier_data(st: &StudioState, ctx: &XpStudioCtx, root_prefix: &str) -> String {
    let dir = format!("data/{}/{}", ctx.class_id, ctx.chapter_id);
    let figures: Vec<Value> = ctx
        .figures
        .iter()
        .map(|(id, (title, path))| {
            let rel = if path.is_empty() { format!("figures/{id}.tikz") } else { path.strip_suffix(".js").map(|b| format!("{b}.tikz")).unwrap_or_else(|| path.clone()) };
            serde_json::json!({ "id": id, "titre": title, "url": resolve_media_src(&rel, &dir, root_prefix), "src": if rel.starts_with("data/") { rel.clone() } else { format!("{dir}/{rel}") } })
        })
        .collect();
    let scenes: Vec<Value> = ctx.scenes.iter().map(|(id, (title, path))| serde_json::json!({ "id": id, "titre": title, "url": resolve_media_src(path, &dir, root_prefix) })).collect();
    let data = serde_json::json!({
        "scenes": scenes,
        "moteur": format!("{root_prefix}vendor/mathix-tikz/mathix-tikz.js?v={TIKZ_V}"),
        "fiche": st.current_path.as_deref().unwrap_or(""),
        "figures": figures,
    });
    format!(r#"<script type="application/json" id="st-tikz">{}</script>"#, data.to_string().replace("</", "<\\/"))
}

/// Identifiant DOM de la zone d'erreur d'un champ.
pub fn err_id(ptr: &str) -> String {
    let mut s = String::from("st-xp-e");
    for c in ptr.chars() {
        s.push(if c.is_ascii_alphanumeric() { c } else { '_' });
    }
    s
}

pub(super) fn err_slot(ptr: &str) -> String {
    format!(r#"<small class="st-xp-err" id="{}" role="alert"></small>"#, err_id(ptr))
}

pub(super) fn txt<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

pub(super) fn input(label: &str, ptr: &str, val: &str, fmt: &str, ar: bool, ph: &str) -> String {
    let (cls, dir) = if ar { (r#" class="st-inp-ar ar-auto""#, r#" dir="rtl" lang="ar""#) } else { ("", "") };
    format!(
        r#"<label class="fld{}">{}<input type="text"{cls}{dir} {} value="{}" placeholder="{}" /></label>"#,
        if ar { " fld--ar" } else { "" },
        esc(label),
        set_attrs(ptr, fmt),
        esc_attr(val),
        esc_attr(ph)
    )
}

pub(super) fn area(label: &str, ptr: &str, val: &str, fmt: &str, rows: usize, ph: &str) -> String {
    format!(
        r#"<label class="fld">{}<textarea class="st-xp-ta" rows="{rows}" {} placeholder="{}" spellcheck="false">{}</textarea></label>"#,
        esc(label),
        set_attrs(ptr, fmt),
        esc_attr(ph),
        esc(val)
    )
}

pub(super) fn select(label: &str, ptr: &str, cur: &str, fmt: &str, opts: &[(&str, &str)]) -> String {
    let o: String = opts
        .iter()
        .map(|(v, l)| format!(r#"<option value="{}"{}>{}</option>"#, esc_attr(v), if *v == cur { " selected" } else { "" }, esc(l)))
        .collect();
    format!(r#"<label class="fld">{}<select {} data-rr="1">{o}</select></label>"#, esc(label), set_attrs(ptr, fmt))
}

/// Une liste de textes sur des lignes ; `None` si un élément n'est pas un texte.
fn as_lines(v: &Value) -> Option<String> {
    match v {
        Value::Null => Some(String::new()),
        Value::String(s) => Some(s.clone()),
        Value::Array(a) => a.iter().map(|x| x.as_str().filter(|s| !s.contains('\n')).map(str::to_string)).collect::<Option<Vec<_>>>().map(|l| l.join("\n")),
        _ => None,
    }
}

/// Champ « une ligne par élément », ou JSON si la liste contient autre chose que du texte.
pub(super) fn lines_field(label: &str, ptr: &str, v: &Value, rows: usize, ph: &str) -> String {
    match as_lines(v) {
        Some(s) => area(label, ptr, &s, "lines", rows, ph),
        None => {
            let raw = serde_json::to_string_pretty(v).unwrap_or_default();
            format!("{}{}", area(&format!("{label} (JSON)"), ptr, &raw, "json", rows.max(4), ""), err_slot(ptr))
        }
    }
}

pub(super) fn json_field(label: &str, ptr: &str, v: &Value, fmt: &str, max_rows: usize) -> String {
    let raw = serde_json::to_string_pretty(v).unwrap_or_default();
    let rows = raw.lines().count().clamp(3, max_rows);
    format!(
        r#"<label class="fld st-xp-json">{}<textarea class="st-json-ta" rows="{rows}" {} spellcheck="false">{}</textarea></label>{}"#,
        esc(label),
        set_attrs(ptr, fmt),
        esc(&raw),
        err_slot(ptr)
    )
}

fn ib(attrs: &str, ico: &str, title: &str, disabled: bool, danger: bool) -> String {
    format!(
        r#"<button type="button" class="ib{}" {attrs} title="{t}" aria-label="{t}"{}>{}</button>"#,
        if danger { " st-ib-danger" } else { "" },
        if disabled { " disabled" } else { "" },
        icon(ico, 13, ""),
        t = esc_attr(title)
    )
}

/// Monter / descendre / supprimer un élément de liste.
pub(super) fn list_acts(list_ptr: &str, idx: usize, len: usize, what: &str, del_ok: bool) -> String {
    format!(
        r#"<div class="st-row-acts"><div class="st-pos-pill">{}{}</div>{}</div>"#,
        ib(&arr_attrs(list_ptr, "up", idx, ""), "chevron-up", &format!("Monter {what}"), idx == 0, false),
        ib(&arr_attrs(list_ptr, "down", idx, ""), "chevron-down", &format!("Descendre {what}"), idx + 1 >= len, false),
        ib(&arr_attrs(list_ptr, "del", idx, ""), "trash", &format!("Supprimer {what}"), !del_ok, true),
    )
}

/* ---------- figures ---------- */

const ALIGN: &[(&str, &str)] = &[("", "Centrée"), ("left", "À gauche"), ("right", "À droite")];
const FLOAT: &[(&str, &str)] = &[("", "Aucun (bloc seul)"), ("left", "Texte à droite"), ("right", "Texte à gauche")];
const TRI: &[(&str, &str)] = &[("", "Par défaut"), ("true", "Oui"), ("false", "Non")];
const FIT: &[(&str, &str)] = &[("", "Entière (contain)"), ("cover", "Remplir (cover)")];

pub(super) fn len_str(v: &Value) -> String {
    match v {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        _ => String::new(),
    }
}

/// Schéma de mise en page : où la figure se place dans la colonne de texte.
fn placement_sketch(row: &Value, item: &Value) -> String {
    let align = row["align"].as_str().unwrap_or("");
    let float = row["float"].as_str().unwrap_or("");
    let w = match &item["width"] {
        Value::Number(n) => format!("{}%", ((n.as_f64().unwrap_or(520.0) / 6.8).clamp(12.0, 100.0)).round()),
        Value::String(s) if s.ends_with('%') => s.clone(),
        _ => if float.is_empty() { "62%".into() } else { "42%".into() },
    };
    format!(
        r#"<div class="st-xp-pos" data-align="{}" data-float="{}" aria-hidden="true"><i class="st-xp-pos__fig" style="width:{}"></i><b></b><b></b><b></b><b></b></div>"#,
        esc_attr(align),
        esc_attr(float),
        esc_attr(&w)
    )
}

/// Pointeur de la liste parente et indice (`/a/b/3` → (`/a/b`, 3)).
fn parent_idx(ptr: &str) -> Option<(&str, usize)> {
    let (p, i) = ptr.rsplit_once('/')?;
    Some((p, i.parse().ok()?))
}

/// Carte d'une figure. `row` porte l'alignement, l'habillage et la légende (la figure
/// elle-même, ou la rangée qui la contient).
fn fig_card(site: &FigureSite, doc: &Value, ctx: &XpStudioCtx, root_prefix: &str) -> String {
    let f = doc.pointer(&site.ptr).unwrap_or(&Value::Null);
    let p = |k: &str| format!("{}/{k}", site.ptr);
    let in_row = site.ptr.contains("/items/");
    let row_ptr = if in_row { site.ptr.rsplit_once("/items/").map(|x| x.0).unwrap_or(&site.ptr) } else { &site.ptr };
    let row = doc.pointer(row_ptr).unwrap_or(&Value::Null);
    let is_tikz = site.kind == "tikz";
    let is_scene = site.kind == "manim";
    // La figure d'ouverture est toujours centrée sous le titre, sans légende.
    let hero = site.ptr == "/accueil/figure";

    let kind_btn = |k: &str, label: &str| {
        format!(
            r#"<button type="button" class="st-seg__b{}" {} data-val="{k}" data-rr="1" aria-pressed="{}">{label}</button>"#,
            if site.kind == k { " is-on" } else { "" },
            set_attrs(&p("kind"), "str"),
            site.kind == k
        )
    };
    let del = if site.ptr == "/accueil/figure" {
        format!(
            r#"<button type="button" class="ib st-ib-danger" {} data-val="" data-rr="1" title="Retirer la figure" aria-label="Retirer la figure">{}</button>"#,
            set_attrs(&site.ptr, "del"),
            icon("trash", 13, "")
        )
    } else if let Some((lp, i)) = parent_idx(&site.ptr).filter(|_| in_row) {
        ib(&arr_attrs(lp, "del", i, ""), "trash", "Retirer la figure", false, true)
    } else {
        String::new()
    };

    // Fichiers du chapitre : les dessins pour une figure TikZ, les scènes pour Manim.
    let cur = txt(f, "ref");
    let du_chapitre = |label: &str| {
        let mut opts: Vec<(String, String)> = vec![(String::new(), "— choisir une figure du chapitre —".into())];
        for (id, (title, _)) in ctx.du_chapitre(&site.kind) {
            opts.push((id.clone(), if title.is_empty() { id.clone() } else { format!("{id} — {title}") }));
        }
        if !cur.is_empty() && !ctx.du_chapitre(&site.kind).contains_key(cur) {
            opts.push((cur.to_string(), format!("{cur} (absent du manifeste)")));
        }
        let o: Vec<(&str, &str)> = opts.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        select(label, &p("ref"), cur, "opt", &o)
    };
    let atelier = format!(
        r#"<button type="button" class="btn sm st-xp-atl" data-atelier="modifie" aria-haspopup="dialog" data-ptr="{}" data-ref="{}" data-code="{}" data-alt="{}" data-sorte="{}">{} Aperçu et code</button>"#,
        esc_attr(&site.ptr),
        esc_attr(cur),
        esc_attr(txt(f, "code")).replace('\n', "&#10;"),
        esc_attr(txt(f, "alt")),
        esc_attr(&site.kind),
        icon("eye", 13, "")
    );
    let source = if is_tikz {
        let path = ctx.figures.get(cur).map(|x| x.1.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| format!("data/{}/{}/figures/{cur}.tikz", ctx.class_id, ctx.chapter_id));
        let code = txt(f, "code");
        let hint = if !code.trim().is_empty() {
            r#"<p class="st-xp-hint">Le code ci-dessous est utilisé, à la place du fichier du chapitre.</p>"#.to_string()
        } else if cur.is_empty() {
            String::new()
        } else {
            format!(r#"<p class="st-xp-hint">Fichier : <code>public/{}</code></p>"#, esc(&path))
        };
        format!(
            "{atelier}{}{hint}{}",
            du_chapitre("Figure TikZ du chapitre"),
            area("Code TikZ (facultatif)", &p("code"), code, "opt", if code.is_empty() { 3 } else { 12 }, "%! curseur a = 1 [0:3:0.1] {$a$}\n\\draw[blue] (0,0) circle (\\a);")
        )
    } else if is_scene {
        format!(
            "{atelier}{}{}{}",
            du_chapitre("Scène du chapitre (fichier .py)"),
            area("Scène Manim (Python)", &p("code"), txt(f, "code"), "opt", if txt(f, "code").is_empty() { 3 } else { 12 }, "from manim import *"),
            input("Image pour le papier (secondes)", &p("instant"), &len_str(&f["instant"]), "opt", false, "12,5 ; vide : la dernière image")
        )
    } else {
        let src = txt(f, "src");
        let thumb = if src.is_empty() {
            String::new()
        } else {
            let url = resolve_media_src(src, &format!("data/{}/{}", ctx.class_id, ctx.chapter_id), root_prefix);
            format!(r#"<img class="st-xp-thumb" src="{}" alt="" loading="lazy" />"#, esc_attr(&url))
        };
        format!(
            r#"<div class="st-xp-src">{thumb}{}<button type="button" class="btn sm" {}>{} Médiathèque</button></div>"#,
            input("Image (chemin ou URL)", &p("src"), src, "opt", false, "figures/plan.png ou https://…"),
            data_action(Action::StudioMediaModal),
            icon("image", 13, "")
        )
    };

    let cap = if hero {
        r#"<p class="st-xp-hint">Figure d'ouverture : centrée sous le titre, sans légende.</p>"#.to_string()
    } else if in_row {
        input("Légende sous l'image", &p("legend"), txt(f, "legend"), "opt", false, "")
    } else {
        input("Légende", &p("caption"), txt(f, "caption"), "opt", false, "Une phrase sous la figure")
    };
    let row_fields = if in_row || hero {
        String::new()
    } else {
        format!(
            "{}{}",
            select("Alignement", &p("align"), txt(f, "align"), "opt", ALIGN),
            select("Habillage", &p("float"), txt(f, "float"), "opt", FLOAT)
        )
    };
    let media_fields = if is_tikz || is_scene {
        String::new()
    } else {
        format!(
            "{}{}",
            select("Zoom au toucher", &p("zoomable"), &len_str(&f["zoomable"]), "tri", TRI),
            select("Cadrage", &p("fit"), txt(f, "fit"), "opt", FIT)
        )
    };
    format!(
        r#"<div class="st-xp-fig" data-kind="{kind}">
  <div class="st-xp-fig__hd"><span class="st-xp-fig__t">{ico} {title}</span><div class="st-seg" role="group" aria-label="Sorte de figure">{b1}{b2}{b3}</div>{del}</div>
  <div class="st-xp-fig__body">
    <div class="st-xp-fig__src">{source}{alt}{cap}</div>
    <div class="st-xp-fig__place">
      {sketch}
      <div class="st-grid2">{width}{aspect}{row_fields}{frame}{media_fields}</div>
      {e_w}{e_a}
    </div>
  </div>
</div>"#,
        kind = esc_attr(&site.kind),
        ico = icon(if is_tikz || is_scene { "chart" } else { "image" }, 14, ""),
        title = if is_tikz { "Figure interactive (TikZ)" } else if is_scene { "Scène Manim" } else { "Image" },
        b1 = kind_btn("tikz", "TikZ"),
        b2 = kind_btn("manim", "Manim"),
        b3 = kind_btn("media", "Image"),
        alt = input("Texte alternatif (lecteurs d'écran)", &p("alt"), txt(f, "alt"), "opt", false, "Ce que montre la figure"),
        sketch = placement_sketch(if in_row { row } else { f }, f),
        width = input("Largeur", &p("width"), &len_str(&f["width"]), "len", false, "520 (px) ou 80%"),
        aspect = input("Proportions", &p("aspect"), &len_str(&f["aspect"]), "aspect", false, if is_tikz || is_scene { "1, 4/3, 16:9" } else { "auto, 4/3…" }),
        frame = select("Cadre", &p("frame"), &len_str(&f["frame"]), "tri", TRI),
        e_w = err_slot(&p("width")),
        e_a = err_slot(&p("aspect")),
    )
}

/// Réglages d'une rangée de figures (`items[]`) : alignement, habillage, légende commune.
fn row_card(row_ptr: &str, doc: &Value) -> String {
    let r = doc.pointer(row_ptr).unwrap_or(&Value::Null);
    let p = |k: &str| format!("{row_ptr}/{k}");
    format!(
        r#"<div class="st-xp-row"><div class="st-xp-fig__hd"><span class="st-xp-fig__t">{} Rangée de figures</span><button type="button" class="btn sm" {}>{} Ajouter à la rangée</button></div><div class="st-grid2">{}{}{}</div></div>"#,
        icon("grid", 14, ""),
        atelier_attrs(&p("items"), "accueil-tikz"),
        icon("plus", 13, ""),
        select("Alignement", &p("align"), txt(r, "align"), "opt", ALIGN),
        select("Habillage", &p("float"), txt(r, "float"), "opt", FLOAT),
        input("Légende commune", &p("caption"), txt(r, "caption"), "opt", false, ""),
    )
}

fn figures_of(doc: &Value, at: Option<(usize, usize)>, sites: &[FigureSite], ctx: &XpStudioCtx, root_prefix: &str) -> String {
    let mut out = String::new();
    let mut rows = BTreeSet::new();
    for s in sites.iter().filter(|s| s.at == at) {
        if let Some((row, _)) = s.ptr.rsplit_once("/items/") {
            if rows.insert(row.to_string()) {
                out.push_str(&row_card(row, doc));
            }
        }
        out.push_str(&fig_card(s, doc, ctx, root_prefix));
    }
    out
}

/* ---------- blocs ---------- */

/// Ce qui entoure un élément : la fiche, ses figures et le chapitre.
pub(super) struct Place<'a> {
    pub doc: &'a Value,
    pub sites: &'a [FigureSite],
    pub ctx: &'a XpStudioCtx,
    pub root_prefix: &'a str,
}

/// Réglages de la figure (ou de la rangée de figures) écrite au pointeur `ptr`.
pub(super) fn figure_card(ptr: &str, p: &Place) -> String {
    let rang = format!("{ptr}/items/");
    let mut out = if p.doc.pointer(&format!("{ptr}/items")).is_some() { row_card(ptr, p.doc) } else { String::new() };
    for s in p.sites.iter().filter(|s| s.ptr == ptr || s.ptr.starts_with(&rang)) {
        out.push_str(&fig_card(s, p.doc, p.ctx, p.root_prefix));
    }
    out
}

/// Rang d'un bloc de questions dans la fiche : le numéro que lit l'élève.
fn numero_des_questions(doc: &Value, si: usize, bi: usize) -> usize {
    let secs = doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
    secs.iter()
        .take(si + 1)
        .enumerate()
        .flat_map(|(i, s)| s["blocks"].as_array().into_iter().flatten().take(if i == si { bi + 1 } else { usize::MAX }))
        .filter(|b| b["type"] == "questions")
        .count()
}

fn blanks_chips(blk: &Value) -> String {
    let mut chips = String::new();
    for (text, sol) in block_texts(blk) {
        for b in scan_blanks(text) {
            let id = b.id.unwrap_or_default();
            let _ = write!(
                chips,
                r#"<span class="st-xp-chip{}" title="{}"><b>{}</b>{}</span>"#,
                if sol { " is-sol" } else { "" },
                if sol { "Trou de la correction" } else { "Trou du cours (compte dans la progression)" },
                esc(&id),
                esc(&b.answer)
            );
        }
    }
    if chips.is_empty() {
        r#"<p class="st-xp-hint">Aucun trou : <code>\blank{réponse}</code> ou <code>\blank[nom]{réponse}</code>.</p>"#.into()
    } else {
        format!(r#"<div class="st-xp-chips" aria-label="Trous du bloc">{chips}</div>"#)
    }
}

fn block_card(named: &Value, si: usize, bi: usize, n: usize, p: &Place) -> String {
    let ptr = format!("/sections/{si}/blocks/{bi}");
    let blk = p.doc.pointer(&ptr).unwrap_or(&Value::Null);
    let ty = txt(blk, "type");
    let list = format!("/sections/{si}/blocks");
    let tpl = if ty.is_empty() { "idee" } else { ty };
    format!(
        r#"<div class="st-blk st-xp-blk" data-sync="b-{si}-{bi}" data-type="{ty_a}">
  <div class="st-blk__hd">
    <span class="st-blk__group-pill"><select class="st-blk__type" aria-label="Type du bloc" {type_attrs} data-rr="1">{type_opts}</select><span class="st-blk__num">{num}</span></span>
    <input class="st-blk__title" type="text" aria-label="Titre du bloc" {title_attrs} value="{title}" placeholder="{ph}" />
    {acts}
    {ins}
  </div>
  {champs}
  {chips}
  <details class="st-xp-more"><summary>Titre arabe</summary>{title_ar}</details>
  {choix}
  <details class="st-xp-more"><summary>Code JSON du bloc</summary>{body}</details>
</div>"#,
        ty_a = esc_attr(ty),
        type_attrs = set_attrs(&format!("{ptr}/type"), "type"),
        type_opts = BLOCS
            .iter()
            .map(|s| format!(r#"<option value="{}"{}>{}</option>"#, s.id, if s.id == ty { " selected" } else { "" }, s.nom))
            .collect::<String>(),
        num = if ty == "questions" { format!("Questions {}", numero_des_questions(p.doc, si, bi)) } else { format!("#{}", bi + 1) },
        title_attrs = set_attrs(&format!("{ptr}/title"), "opt"),
        title = esc_attr(txt(blk, "title")),
        ph = if ty == "questions" { "Titre à la place de « Questions n »…" } else if ty == "application" { "Titre du bloc (facultatif)…" } else { "Titre du bloc…" },
        acts = list_acts(&list, bi, n, "le bloc", true),
        ins = ib(&arr_attrs(&list, "ins", bi, tpl), "plus", "Insérer un bloc du même type juste après", false, false),
        champs = express_types::bloc(ty).map(|s| champs(s, blk, &ptr, p)).unwrap_or_default(),
        title_ar = input("Titre arabe", &format!("{ptr}/titleAr"), txt(blk, "titleAr"), "opt", true, "العنوان بالعربية"),
        chips = blanks_chips(named.pointer(&ptr).unwrap_or(blk)),
        choix = choix_des_trous(blk, &ptr),
        body = json_field("Tout le bloc, réglages des trous compris", &ptr, &express_edit::block_body(blk), "body", 26),
    )
}

/* ---------- sections ---------- */

fn section_card(named: &Value, si: usize, n: usize, place: &Place) -> String {
    let ptr = format!("/sections/{si}");
    let s = place.doc.pointer(&ptr).unwrap_or(&Value::Null);
    let p = |k: &str| format!("{ptr}/{k}");
    let blocks = s["blocks"].as_array().map(Vec::as_slice).unwrap_or_default();
    let b_html: String = (0..blocks.len()).map(|bi| block_card(named, si, bi, blocks.len(), place)).collect();
    let add = |tpl: &str, label: &str| format!(r#"<button type="button" class="btn sm" {}>{} {label}</button>"#, arr_attrs(&p("blocks"), "add", 0, tpl), icon("plus", 13, ""));
    format!(
        r#"<div class="st-sec st-xp-sec" id="st-sec-{si}" data-sync="s-{si}">
  <div class="st-sec__hd">
    <span class="st-sec__ltr">{letter}.</span>
    <input class="st-sec__title" type="text" {court_attrs} value="{court}" placeholder="Nom court (barre, sommaire)…" />
    <span class="badge">{nb} blocs</span>
    {acts}
  </div>
  <div class="st-xp-sec__fields">
    {title}{title_ar}
    {bilan}
    <details class="st-xp-more"><summary>Identifiant de section</summary>{id}</details>
  </div>
  <div class="st-blocks">{b_html}</div>
  <div class="st-add-bar">{ajouts}</div>
</div>"#,
        letter = section_letter(si),
        court_attrs = set_attrs(&p("court"), "opt"),
        court = esc_attr(txt(s, "court")),
        nb = blocks.len(),
        acts = list_acts("/sections", si, n, "la section", n > 1),
        title = input("Titre du paragraphe (un nom ou un verbe à l’infinitif)", &p("title"), txt(s, "title"), "str", false, "Théorème des valeurs intermédiaires"),
        title_ar = input("Titre en arabe", &p("titleAr"), txt(s, "titleAr"), "opt", true, "مبرهنة القيم الوسيطية"),
        bilan = lines_field("Auto-évaluation (une phrase « Je sais … » par ligne, puis \\voir{a} pour le paragraphe à relire)", &p("bilan"), &s["bilan"], 3, "Je sais … \\voir{a}"),
        id = input("Identifiant (lettre, unique)", &p("id"), txt(s, "id"), "str", false, "a"),
        ajouts = BLOCS.iter().map(|b| add(b.id, b.nom)).collect::<String>(),
    )
}

/* ---------- lint, figures du chapitre ---------- */

/// Contenu de la carte « Vérification » (remplacé après chaque modification).
pub fn lint_html(msgs: &[String]) -> String {
    if msgs.is_empty() {
        return format!(r#"<p class="st-xp-ok">{} Aucune remarque : la fiche est prête.</p>"#, icon("check", 14, ""));
    }
    let items: String = msgs.iter().map(|m| format!("<li>{}</li>", esc(m))).collect();
    format!(r#"<p class="st-xp-warn">{} {} remarque{}</p><ul class="st-xp-lint__list">{items}</ul>"#, icon("warning", 14, ""), msgs.len(), if msgs.len() > 1 { "s" } else { "" })
}

fn chapter_figures(doc: &Value, ctx: &XpStudioCtx) -> String {
    let used: BTreeSet<(String, String)> = express_edit::figures(doc).into_iter().map(|s| (s.kind, s.target)).collect();
    let dir = format!("public/data/{}/{}/figures/", ctx.class_id, ctx.chapter_id);
    let rows: String = ["tikz", "manim"]
        .iter()
        .flat_map(|k| ctx.du_chapitre(k).iter().map(move |x| (*k, x)))
        .map(|(sorte, (id, (title, path)))| {
            format!(
                r#"<tr><td><code>{}</code></td><td>{}</td><td><code>{}</code></td><td>{}</td><td><button type="button" class="btn sm" data-atelier="voir" aria-haspopup="dialog" data-ref="{}" data-sorte="{sorte}" aria-label="Aperçu et code de {}">Voir</button></td></tr>"#,
                esc(id),
                esc(title),
                esc(path),
                if used.contains(&(sorte.to_string(), id.clone())) { r#"<span class="st-xp-used">utilisée</span>"# } else { r#"<span class="st-xp-unused">libre</span>"# },
                esc_attr(id),
                esc_attr(id)
            )
        })
        .collect();
    let table = if rows.is_empty() {
        if ctx.manifest_loaded {
            r#"<p class="st-xp-hint">Aucune figure déclarée dans le manifeste du chapitre.</p>"#.to_string()
        } else {
            r#"<p class="st-xp-hint">Manifeste du chapitre en cours de chargement…</p>"#.to_string()
        }
    } else {
        format!(r#"<table class="st-xp-table"><thead><tr><th>id</th><th>Titre</th><th>Fichier</th><th></th><th></th></tr></thead><tbody>{rows}</tbody></table>"#)
    };
    format!(
        r#"{table}<p class="st-xp-hint">Un dessin TikZ ou une scène Manim s'écrit dans la fiche, ou dans un fichier <code>{0}&lt;id&gt;.tikz</code> ou <code>{0}&lt;id&gt;.py</code> (voir <code>doc/guides/FORMAT_EXPRESS.md</code>, § 4). Le manifeste du chapitre le déclare dans <code>figures[]</code>.</p>"#,
        esc(&dir)
    )
}

/* ---------- éditeur complet ---------- */

pub fn render_express_fields(doc: &Value, st: &StudioState, ctx: &XpStudioCtx, root_prefix: &str) -> String {
    let named = express::assign_blank_ids(doc);
    let named = named.as_ref();
    let sites = express_edit::figures(doc);
    let sections = doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
    let n_blocks: usize = sections.iter().map(|s| s["blocks"].as_array().map(Vec::len).unwrap_or(0)).sum();
    let n_blanks = express::all_blanks(named).len();
    let cmdbar = render_command_bar(st, "", &format!("Express · {} sect. · {n_blocks} blocs · {n_blanks} trous · {} fig.", sections.len(), sites.len()));
    let h = &doc["header"];
    let a = &doc["accueil"];

    let acc_fig = if a["figure"].is_object() {
        figures_of(doc, None, &sites, ctx, root_prefix)
    } else {
        format!(
            r#"<div class="st-xp-addfig"><span class="st-xp-hint">Figure d'ouverture :</span><button type="button" class="btn sm" {}>{} Figure TikZ</button><button type="button" class="btn sm" {} data-val="accueil-media" data-rr="1">{} Image</button></div>"#,
            atelier_attrs("/accueil/figure", "accueil-tikz"),
            icon("plus", 13, ""),
            set_attrs("/accueil/figure", "tpl"),
            icon("plus", 13, ""),
        )
    };
    let portrait = if a["portrait"].is_object() {
        let p = |k: &str| format!("/accueil/portrait/{k}");
        let po = &a["portrait"];
        format!(
            r#"<details class="st-xp-more" open><summary>Image de l’introduction</summary><div class="st-grid2">{}{}{}{}{}</div>{}</details>"#,
            select("Genre", &p("photo"), if po["photo"] == true { "true" } else { "" }, "tri", &[("true", "Photo (en couleur)"), ("", "Portrait d’un savant")]),
            input("Légende ou nom", &p("name"), txt(po, "name"), "opt", false, "Satellite GPS"),
            input("Crédit ou dates", &p("dates"), txt(po, "dates"), "opt", false, "NASA"),
            input("Image", &p("src"), txt(po, "src"), "opt", false, "https://…"),
            input("Texte alternatif", &p("alt"), txt(po, "alt"), "opt", false, ""),
            input("Citation", &p("quote"), txt(po, "quote"), "opt", false, "« … »"),
        )
    } else {
        format!(
            r#"<button type="button" class="btn sm" {} data-val="portrait" data-rr="1">{} Image de l’introduction</button>"#,
            set_attrs("/accueil/portrait", "tpl"),
            icon("plus", 13, "")
        )
    };
    let place = Place { doc, sites: &sites, ctx, root_prefix };
    let secs: String = (0..sections.len()).map(|si| section_card(named, si, sections.len(), &place)).collect();
    let n_lex = doc["lexique"].as_array().map(Vec::len).unwrap_or(0);
    let n_mots = doc["consignes"].as_object().map(|o| o.len()).unwrap_or(0);

    format!(
        r#"<div class="st-ed-body st-xp-ed">{atelier}
  {cmdbar}
  <div class="st-card st-xp-lint"><div class="st-card__hd"><span>Vérification</span></div><div id="st-xp-lint">{lint}</div></div>
  <div class="st-card"><div class="st-card__hd"><span>En-tête</span></div>
    <div class="st-grid2">{t}{tar}{sub}{subar}</div>
  </div>
  <div class="st-card" data-sync="acc"><div class="st-card__hd"><span>Accueil</span></div>
    {intro}{acc_fig}{portrait}
  </div>
  <details class="st-card st-xp-fold"><summary class="st-card__hd"><span>Figures du chapitre ({nfig})</span></summary>{chfig}</details>
  <details class="st-card st-xp-fold"><summary class="st-card__hd"><span>Lexique ({n_lex} termes) — <code>\terme{{clé}}{{texte}}</code></span></summary>{lex}</details>
  <details class="st-card st-xp-fold"><summary class="st-card__hd"><span>Mots de consigne propres à la fiche ({n_mots}) — <code>\mot{{clé}}{{texte}}</code></span></summary><p class="st-xp-hint">Les mots courants viennent du dictionnaire partagé <code>public/data/consignes.json</code> ; n'ajoutez ici que les mots propres au chapitre.</p>{mots}</details>
  <div class="st-sections">{secs}</div>
  <button type="button" class="btn" style="justify-content:center" {add_sec}>{ico_p} Ajouter une section</button>
</div>"#,
        atelier = atelier_data(st, ctx, root_prefix),
        lint = lint_html(&ctx.lint(doc)),
        t = input("Titre", "/header/title", txt(h, "title"), "str", false, "Nombres complexes"),
        tar = input("Titre arabe", "/header/titleAr", txt(h, "titleAr"), "opt", true, "الأعداد العقدية"),
        sub = input("Sous-titre", "/header/subtitle", txt(h, "subtitle"), "opt", false, ""),
        subar = input("Sous-titre arabe", "/header/subtitleAr", txt(h, "subtitleAr"), "opt", true, ""),
        intro = lines_field("Introduction (un paragraphe par ligne)", "/accueil/intro", &a["intro"], 4, "Pourquoi ce chapitre compte…"),
        nfig = ctx.figures.len() + ctx.scenes.len(),
        chfig = chapter_figures(doc, ctx),
        lex = json_field("Lexique (JSON : key, term, arabic, definition, definitionAr)", "/lexique", &doc["lexique"], "json", 24),
        mots = json_field("Mots de consigne (JSON)", "/consignes", &doc["consignes"], "json", 16),
        add_sec = arr_attrs("/sections", "add", 0, "section"),
        ico_p = icon("plus", 14, ""),
    )
}

/// Aperçu élève dans le Studio : la vraie page express, en mode aperçu.
pub fn render_express_preview(doc: &Value, path: &str, ctx: &XpStudioCtx, root_prefix: &str) -> String {
    let page = ExpressPage {
        class_id: &ctx.class_id,
        chapter_id: &ctx.chapter_id,
        path,
        root_prefix,
        revealed: Vec::new(),
        figures: ctx.scenes.iter().chain(&ctx.figures).filter(|(_, (_, p))| !p.is_empty()).map(|(id, (_, p))| (id.clone(), p.clone())).collect(),
        pct: 0,
        pct_tip: "Aperçu",
        stage: "",
        preview: true,
        indices: ctx.indices.clone(),
        chapter_num: 0,
        planche: None,
    };
    render_express_view(doc, &page)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ctx() -> XpStudioCtx {
        let mut c = XpStudioCtx::from_path("data/2eme-bac-sc-ex/complexes/revisions/f.json").unwrap();
        c.read_manifest(Some(&json!({ "figures": [{ "id": "hero", "path": "data/2eme-bac-sc-ex/complexes/figures/hero.tikz", "title": "Héros" }] })));
        c
    }

    fn doc() -> Value {
        let mut d = json_engine::express_edit::template("fiche", &json!({})).unwrap();
        d["accueil"]["figure"] = json!({ "kind": "tikz", "ref": "hero", "width": 420, "align": "left" });
        d["sections"][0]["blocks"][0]["body"] = json!(["a \\blank[k]{x}", { "t": "figure", "items": [{ "ref": "nope" }, { "kind": "media", "src": "p.png" }] }]);
        d
    }

    #[test]
    fn ctx_reads_path_and_manifest() {
        let c = ctx();
        assert_eq!((c.class_id.as_str(), c.chapter_id.as_str()), ("2eme-bac-sc-ex", "complexes"));
        assert_eq!(c.manifest_path(), "data/2eme-bac-sc-ex/complexes/manifest.json");
        assert!(XpStudioCtx::from_path("autre/x.json").is_none());
        let msgs = c.lint(&doc());
        assert!(msgs.iter().any(|m| m.contains("« nope » absente du manifeste")), "{msgs:?}");
        assert!(!msgs.iter().any(|m| m.contains("« hero »")));
    }

    #[test]
    fn editor_exposes_pointers_and_figure_settings() {
        let st = StudioState::default();
        let html = render_express_fields(&doc(), &st, &ctx(), "../");
        for needle in [
            r#"data-ptr="/header/title""#,
            r#"data-ptr="/accueil/figure/width""#,
            r#"value="420""#,
            r#"data-ptr="/sections/0/blocks/0/body/1/align""#,
            r#"data-ptr="/sections/0/blocks/0/body/1/items/1/src""#,
            r#"data-ptr="/sections/0/blocks/0/body/1/items/0/ref""#,
            "nope (absent du manifeste)",
            "Rangée de figures",
            r#"data-sync="b-0-0""#,
            r#"<b>k</b>x"#,
            "data-fmt=\"body\"",
            r#"data-atelier="modifie" aria-haspopup="dialog" data-ptr="/accueil/figure" data-ref="hero" data-code="""#,
            r#"data-atelier="modifie" aria-haspopup="dialog" data-ptr="/sections/0/blocks/0/body/1/items/0" data-ref="nope""#,
            r#"data-atelier="insere" aria-haspopup="dialog" data-ptr="/sections/0/blocks/0/body" data-tpl="figure-tikz""#,
            r#"data-atelier="insere" aria-haspopup="dialog" data-ptr="/sections/0/blocks/0/body/1/items" data-tpl="accueil-tikz""#,
            r#"data-atelier="voir" aria-haspopup="dialog" data-ref="hero""#,
        ] {
            assert!(html.contains(needle), "absent : {needle}");
        }
        assert!(!html.contains("\"type\": \"idee\""), "le JSON du bloc n'inclut ni type ni titre");
        // Données de l'atelier : JSON lisible, fichier de la figure et moteur à la bonne version.
        let brut = html.split(r#"id="st-tikz">"#).nth(1).and_then(|s| s.split("</script>").next()).unwrap();
        let v: Value = serde_json::from_str(brut).unwrap();
        assert_eq!(v["figures"][0], json!({ "id": "hero", "titre": "Héros", "src": "data/2eme-bac-sc-ex/complexes/figures/hero.tikz", "url": "../public/data/2eme-bac-sc-ex/complexes/figures/hero.tikz" }));
        assert_eq!(v["moteur"], format!("../vendor/mathix-tikz/mathix-tikz.js?v={TIKZ_V}"));
        // Sans figure d'ouverture, le bouton ouvre l'atelier au lieu d'ajouter une figure vide.
        let mut d = doc();
        d["accueil"].as_object_mut().unwrap().remove("figure");
        d["sections"][0]["blocks"][0]["body"][1] = json!({ "t": "figure", "code": "% \"a\" <b>\n\\draw (0,0);" });
        let html = render_express_fields(&d, &st, &ctx(), "");
        assert!(html.contains(r#"data-atelier="insere" aria-haspopup="dialog" data-ptr="/accueil/figure""#));
        assert!(html.contains("&#10;\\draw (0,0);"), "les retours à la ligne du code restent dans l'attribut");
    }

    /// Une scène et un dessin peuvent porter le même nom : chacun garde son fichier, son choix et son atelier.
    #[test]
    fn scene_et_dessin_de_meme_nom() {
        let mut c = ctx();
        let f = |ext: &str| json!({ "id": "hero", "path": format!("data/2eme-bac-sc-ex/complexes/figures/hero.{ext}"), "title": ext });
        c.read_manifest(Some(&json!({ "figures": [f("tikz"), f("py")] })));
        let mut d = doc();
        d["sections"][0]["blocks"][0]["body"][1] = json!({ "t": "figure", "kind": "manim", "ref": "hero" });
        assert!(!c.lint(&d).iter().any(|m| m.contains("absente du manifeste")));
        let html = render_express_fields(&d, &StudioState::default(), &c, "");
        assert!(html.contains(r#"data-ptr="/sections/0/blocks/0/body/1" data-ref="hero" data-code="" data-alt="" data-sorte="manim""#));
        assert!(html.contains(r#"data-atelier="voir" aria-haspopup="dialog" data-ref="hero" data-sorte="manim""#));
        let brut = html.split(r#"id="st-tikz">"#).nth(1).and_then(|s| s.split("</script>").next()).unwrap();
        let v: Value = serde_json::from_str(brut).unwrap();
        let url = |k: &str| v[k][0]["url"].as_str().unwrap().rsplit('/').next().unwrap().to_string();
        assert_eq!((url("figures"), url("scenes")), ("hero.tikz".into(), "hero.py".into()));
        c.read_manifest(Some(&json!({ "figures": [f("tikz")] })));
        assert!(c.lint(&d).iter().any(|m| m.contains("« hero » absente du manifeste")));
    }

    /// Une suite de questions se remplit ligne par ligne : question, indice, étapes ; son numéro se calcule.
    #[test]
    fn une_suite_de_questions_a_ses_champs_et_son_numero() {
        let mut d = doc();
        d["sections"][0]["blocks"] = json!([
            { "type": "questions", "enonce": [{ "t": "ol", "items": [{ "text": "Calculer $f_1$.", "indice": "Remplacer $n$." }, "Et $f_2$ ?"] }], "etapes": [{ "q": 1, "titre": "Remplacer", "body": ["$f_1=4$"] }] },
            { "type": "questions", "enonce": ["Conclure."], "etapes": [] }
        ]);
        let html = render_express_fields(&d, &StudioState::default(), &ctx(), "");
        for ptr in ["enonce/0/items/0/text", "enonce/0/items/0", "enonce/0/items/1", "etapes/0/q", "etapes/0/titre", "etapes/0/body/0"] {
            assert!(html.contains(&format!(r#"data-ptr="/sections/0/blocks/0/{ptr}""#)), "absent : {ptr}");
        }
        assert!(html.contains("Questions 1") && html.contains("Questions 2"));
        assert!(html.contains(r#"data-tpl="etape""#) && html.contains(r#"data-tpl="questions""#));
    }

    #[test]
    fn preview_is_marked_and_anchored() {
        let html = render_express_preview(&doc(), "data/2eme-bac-sc-ex/complexes/revisions/f.json", &ctx(), "../");
        assert!(html.contains("xp--apercu"));
        assert!(html.contains(r#""preview":true"#));
        assert!(html.contains(r#"data-sync="b-0-0""#));
        assert!(html.contains("public/data/2eme-bac-sc-ex/complexes/figures/hero.tikz"));
    }
}
