//! Images et figures placées près du texte.

use super::*;

pub fn resolve_media_src(src: &str, base_dir: &str, root_prefix: &str) -> String {
    let s = src.trim();
    if s.is_empty() {
        return String::new();
    }
    let lower = s.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("data:") || lower.starts_with("blob:") {
        return s.to_string();
    }
    if lower.starts_with("/api/") {
        return s.to_string();
    }
    if lower.starts_with("api/") {
        return format!("/{s}");
    }
    let is_root_rel = s.starts_with('/');
    let clean = s.trim_start_matches('/');
    if clean.starts_with("public/") {
        return format!("{root_prefix}{clean}");
    }
    if !is_root_rel && !base_dir.is_empty() && !clean.starts_with("data/") && !clean.starts_with("images/") {
        let dir = base_dir.trim_matches('/').trim_start_matches("public/");
        return format!("{root_prefix}public/{dir}/{clean}");
    }
    format!("{root_prefix}public/{clean}")
}

/// Un média montre quelque chose : un fichier (`src`) ou le code d'une figure écrit sur place (`code`).
pub fn has_media_src(v: &Value) -> bool {
    ["src", "code"].iter().any(|k| v.get(k).and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty()))
}

/// Un média dessiné par un moteur : code écrit sur place, ou fichier `.tikz` ou `.py`.
pub fn is_drawn(v: &Value) -> bool {
    let src = v["src"].as_str().unwrap_or("").trim().split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
    v["code"].as_str().is_some_and(|c| !c.trim().is_empty()) || src.ends_with(".tikz") || src.ends_with(".py")
}

/// Largeur sur hauteur du cadre `%! vue x0:x1 y0:y1` d'un code : la page garde la place avant que la figure n'arrive.
fn aspect_du_code(code: &str) -> Option<f64> {
    let vue = code.lines().find_map(|l| l.trim().strip_prefix("%!")?.trim().strip_prefix("vue ").map(str::to_owned))?;
    let mut cotes = vue.split_whitespace().map(|c| {
        let (a, b) = c.split_once(':')?;
        Some(b.parse::<f64>().ok()? - a.parse::<f64>().ok()?)
    });
    let (w, h) = (cotes.next()??, cotes.next()??);
    (w > 0.0 && h > 0.0).then(|| (w / h * 1000.0).round() / 1000.0)
}

/// Une figure posée dans un texte : `\\begin{tikzpicture}…` (mise de côté par le moteur de texte) ou `\\image[width=60%]{….tikz}`.
/// `None` : une image ordinaire.
pub(super) fn figure_du_texte(src: &str, raw: &str) -> Option<String> {
    let mut m = json!({ "src": src });
    if let Some(code) = math_engine::preprocess::code_de_cote(src) {
        m = json!({ "code": code });
    } else if !is_drawn(&m) {
        return None;
    }
    if let Some(options) = raw.split_once('[').and_then(|(avant, r)| (!avant.contains('{')).then(|| r.split(']').next()).flatten()) {
        for (k, v) in options.split(',').filter_map(|o| o.split_once('=')) {
            if ["width", "align", "aspect"].contains(&k.trim()) {
                m[k.trim()] = v.trim().parse::<f64>().map_or_else(|_| json!(v.trim()), |n| json!(n));
            }
        }
    }
    Some(wrap_with_media(&m, "", "default", "default", "", "/"))
}

pub(super) fn merge_media_defaults(parent: &serde_json::Map<String, Value>, child: &Value) -> Value {
    let Some(child_obj) = child.as_object() else {
        return child.clone();
    };
    let mut out = child_obj.clone();
    for key in ["position", "align", "anchor", "width", "maxWidth", "height", "maxHeight", "fit", "objectFit", "zoomable", "lazy", "border", "shadow", "rounded"] {
        if !out.contains_key(key)
            && let Some(val) = parent.get(key) {
                out.insert(key.to_string(), val.clone());
            }
    }
    for nested_key in ["style", "captionStyle"] {
        if let Some(p_map) = parent.get(nested_key).and_then(Value::as_object) {
            let mut merged = p_map.clone();
            if let Some(c_map) = out.get(nested_key).and_then(Value::as_object) {
                for (k, v) in c_map {
                    merged.insert(k.clone(), v.clone());
                }
            }
            out.insert(nested_key.to_string(), Value::Object(merged));
        }
    }
    Value::Object(out)
}

pub fn media_images(media: &Value) -> Vec<Value> {
    if let Some(arr) = media.as_array() {
        return arr.iter().filter(|it| has_media_src(it)).cloned().collect();
    }
    let Some(obj) = media.as_object() else { return Vec::new() };
    let mut list = Vec::new();
    if let Some(arr) = obj.get("images").and_then(Value::as_array) {
        for item in arr {
            if has_media_src(item) {
                list.push(merge_media_defaults(obj, item));
            }
        }
    }
    if has_media_src(media) {
        let mut first = obj.clone();
        first.remove("additionalImages");
        first.remove("images");
        list.push(Value::Object(first));
    }
    if let Some(arr) = obj.get("additionalImages").and_then(Value::as_array) {
        for item in arr {
            if has_media_src(item) {
                list.push(item.clone());
            }
        }
    }
    list
}

pub(super) fn effective_anchor<'a>(img: &'a Value, kind: &str) -> &'a str {
    if let Some(a) = img.get("anchor").and_then(Value::as_str) {
        return a;
    }
    if kind == "application" {
        if img.get("position").and_then(Value::as_str).unwrap_or("top") == "bottom" {
            return "content";
        }
        return "lead";
    }
    "content"
}

pub fn media_from_images(images: &[Value]) -> Value {
    let clean: Vec<Value> = images
        .iter()
        .filter(|img| has_media_src(img))
        .cloned()
        .collect();
    if clean.is_empty() {
        return Value::Null;
    }
    let mut first = clean[0].clone();
    if clean.len() > 1
        && let Some(m) = first.as_object_mut() {
            m.insert("additionalImages".into(), Value::Array(clean[1..].to_vec()));
        }
    first
}

pub fn media_by_anchor(media: &Value, anchor: &str, kind: &str) -> Value {
    let imgs: Vec<Value> = media_images(media)
        .into_iter()
        .filter(|img| effective_anchor(img, kind) == anchor)
        .collect();
    media_from_images(&imgs)
}

pub fn without_anchor(media: &Value, anchor: &str) -> Value {
    let imgs: Vec<Value> = media_images(media)
        .into_iter()
        .filter(|img| img.get("anchor").and_then(Value::as_str).unwrap_or("content") != anchor)
        .collect();
    media_from_images(&imgs)
}

/// Longueur CSS saisie dans le Studio, réduite à une forme sûre : un nombre suivi
/// d'une unité connue (`px` par défaut), ou `auto`. Tout le reste (« 50%;color:red »,
/// expressions, texte libre) est ignoré plutôt que recopié dans l'attribut `style`.
pub(super) fn css_len(val: &Value) -> Option<String> {
    match val {
        Value::Number(n) => n.as_f64().filter(|v| v.is_finite() && *v > 0.0).map(|v| format!("{}px", trim_num(v))),
        Value::String(s) => sanitize_css_len(s),
        _ => None,
    }
}

pub(super) fn trim_num(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn sanitize_css_len(raw: &str) -> Option<String> {
    let t: String = raw.trim().to_ascii_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    if t.is_empty() {
        return None;
    }
    if t == "auto" {
        return Some(t);
    }
    let split = t.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(t.len());
    let (num, unit) = t.split_at(split);
    let v: f64 = num.replace(',', ".").parse().ok()?;
    if !v.is_finite() || v <= 0.0 {
        return None;
    }
    let unit = match unit {
        "" => "px",
        "px" | "%" | "rem" | "em" | "vw" | "vh" | "ch" | "cm" | "mm" => unit,
        _ => return None,
    };
    Some(format!("{}{unit}", trim_num(v)))
}

/// Ajustement intelligent demandé dans le Studio (case « Ajuster au contenu »).
pub(super) fn is_auto_fit(item: &Value) -> bool {
    item.get("autoFit").and_then(Value::as_bool) == Some(true)
}

/// Marqueurs lus par le moteur d'ajustement de l'hôte (assets/js/media-fit.js) :
/// la largeur ou la hauteur saisies deviennent des plafonds, non des tailles fixes.
pub(super) fn fit_attrs(item: &Value) -> String {
    if !is_auto_fit(item) {
        return String::new();
    }
    let mut out = String::from(r#" data-fit="auto""#);
    if let Some(w) = css_len(&item["width"]).filter(|w| w.ends_with("px") || w.ends_with('%')) {
        out.push_str(&format!(r#" data-fit-max="{}""#, esc_attr(&w)));
    }
    if let Some(h) = css_len(&item["height"]).or_else(|| css_len(&item["maxHeight"])).filter(|h| h.ends_with("px")) {
        out.push_str(&format!(r#" data-fit-max-h="{}""#, esc_attr(&h)));
    }
    out
}

pub(super) fn media_shadow_class(item: &Value) -> &'static str {
    let raw = item
        .get("style")
        .and_then(|s| s.get("shadow"))
        .or_else(|| item.get("shadow"));
    match raw {
        Some(Value::Bool(false)) => " no-shadow",
        Some(Value::Bool(true)) => " shadow-md",
        Some(Value::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "none" | "false" | "0" => " no-shadow",
            "sm" | "small" => " shadow-sm",
            "md" | "medium" | "true" => " shadow-md",
            "lg" | "large" => " shadow-lg",
            _ => "",
        },
        _ => "",
    }
}

pub(super) fn media_align_class(item: &Value) -> &'static str {
    let raw = item
        .get("align")
        .and_then(Value::as_str)
        .or_else(|| item.get("style").and_then(|s| s.get("align")).and_then(Value::as_str))
        .unwrap_or("");
    match raw.trim().to_ascii_lowercase().as_str() {
        "left" | "start" => " align-left",
        "right" | "end" => " align-right",
        "center" | "centre" => " align-center",
        _ => "",
    }
}

pub(super) fn is_standalone_content(content_html: &str) -> bool {
    let trimmed = content_html.trim();
    trimmed.is_empty() || trimmed == "<span></span>"
}

/// Figure dessinée par un moteur, dans un exercice ou un quiz : TikZ (`src` en `.tikz`) ou scène Manim (`.py`), ou leur code
/// écrit sur place (`code`, TikZ sauf `"kind": "manim"`) ; fixe, ou racontée (`recit`), avec sa question au-dessus. Le dessin est posé par `montrerFigures` (runtime.js).
fn figure_dessinee(item: &Value, src: &str, alt: &str, root_prefix: &str) -> String {
    // Le code écrit sur place passe avant un fichier, comme dans une fiche.
    let code = item["code"].as_str().filter(|c| !c.trim().is_empty());
    let scene = code.map_or_else(|| src.ends_with(".py"), |_| item["kind"].as_str() == Some("manim"));
    let recit = item["recit"].as_bool() == Some(true);
    let source = code.map_or_else(|| format!(r#"data-src="{}""#, esc_attr(src)), |c| format!(r#"data-code="{}""#, esc_attr(c).replace('\n', "&#10;")));
    let aspect = item["aspect"].as_f64().or_else(|| code.and_then(aspect_du_code)).filter(|a| (0.2..=5.0).contains(a)).map(|a| format!(r#" style="aspect-ratio:{a}""#)).unwrap_or_default();
    let cap = item
        .get("caption")
        .and_then(Value::as_str)
        .filter(|c| !c.trim().is_empty())
        .map(|c| format!(r#"<figcaption class="media-fig__cap">{}</figcaption>"#, render_math_inline(c)))
        .unwrap_or_default();
    let (avant, apres) = if recit { (cap.as_str(), "") } else { ("", cap.as_str()) };
    let nom = src.rsplit('/').next().unwrap_or("");
    format!(
        r#"<figure class="media-fig media-fig--tikz{}">{avant}<div class="fig-box" data-kind="{}" data-fig="{}" {source} data-moteur="{}"><div class="stage"{aspect}><div class="xp-tikz" role="img" aria-label="{}"></div></div><div class="pied"></div></div>{apres}</figure>"#,
        if recit { " is-recit" } else { "" },
        if scene { "manim" } else { "tikz" },
        esc_attr(nom.rsplit_once('.').map_or(nom, |x| x.0)),
        esc_attr(&crate::views::express::tikz_url(root_prefix)),
        esc_attr(alt)
    )
}

pub(super) fn render_figure_html(item: &Value, surface: &str, base_dir: &str, root_prefix: &str) -> String {
    let src_raw = item.get("src").and_then(Value::as_str).unwrap_or("");
    let src = resolve_media_src(src_raw, base_dir, root_prefix);
    // Texte alternatif : la description saisie, sinon la légende, sinon un mot générique.
    let alt_owned = item
        .get("alt")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .map(str::to_string)
        .or_else(|| {
            item.get("caption")
                .and_then(Value::as_str)
                .map(|c| c.replace(['$', '\\', '{', '}'], " ").split_whitespace().collect::<Vec<_>>().join(" "))
                .filter(|c| !c.is_empty())
        })
        .unwrap_or_else(|| "Illustration".to_string());
    let alt = alt_owned.as_str();
    let src_path = src_raw.trim().split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
    if is_drawn(item) {
        return figure_dessinee(item, &src, alt, root_prefix);
    }
    let zoomable = item.get("zoomable").and_then(Value::as_bool).unwrap_or(true);
    let border_opt = item["style"]["border"].as_bool().or_else(|| item["border"].as_bool());
    let round_opt = item["style"]["rounded"].as_bool().or_else(|| item["rounded"].as_bool());
    let shadow_cls = media_shadow_class(item);
    let is_svg = src_path.ends_with(".svg") || src_path.starts_with("data:image/svg");
    // Photo (portrait, document) : jamais fondue dans le papier ni inversée en sombre.
    let is_photo = item.get("kind").and_then(Value::as_str) == Some("photo")
        || [".jpg", ".jpeg", ".webp", ".avif", ".heic"].iter().any(|ext| src_path.ends_with(ext))
        || src_path.starts_with("data:image/jpeg")
        || src_path.starts_with("data:image/webp");

    let mut frame_cls = String::from("media-fig__frame");
    match border_opt {
        Some(false) => frame_cls.push_str(" no-border"),
        Some(true) => frame_cls.push_str(" has-border"),
        None => {}
    }
    match round_opt {
        Some(false) => frame_cls.push_str(" no-round"),
        Some(true) => frame_cls.push_str(" is-round"),
        None => {}
    }
    if !shadow_cls.is_empty() {
        frame_cls.push_str(shadow_cls);
    }
    if is_svg {
        frame_cls.push_str(" is-svg");
    }
    if is_photo {
        frame_cls.push_str(" is-photo");
    }
    if zoomable {
        frame_cls.push_str(" is-zoomable");
    }

    let mut frame_style = String::new();
    if let (Some(nw), Some(nh)) = (item["naturalWidth"].as_u64(), item["naturalHeight"].as_u64())
        && nw > 0 && nh > 0 {
            frame_style = format!(r#" style="aspect-ratio:{nw} / {nh}""#);
        }

    let mut img_styles: Vec<String> = Vec::new();
    // En ajustement intelligent, la hauteur est calculée d'après le texte voisin.
    if !is_auto_fit(item) {
        if let Some(h) = css_len(&item["height"]) {
            img_styles.push(format!("height:{}", esc_attr(&h)));
        }
        if let Some(mh) = css_len(&item["maxHeight"]) {
            img_styles.push(format!("max-height:{}", esc_attr(&mh)));
        }
    }
    if let Some(fit) = item
        .get("fit")
        .or_else(|| item.get("objectFit"))
        .or_else(|| item.get("style").and_then(|s| s.get("fit").or_else(|| s.get("objectFit"))))
        .and_then(Value::as_str)
    {
        match fit.trim().to_ascii_lowercase().as_str() {
            "contain" | "cover" | "fill" | "scale-down" | "none" => {
                img_styles.push(format!("object-fit:{}", fit.trim().to_ascii_lowercase()));
            }
            _ => {}
        }
    }
    let img_style = if img_styles.is_empty() {
        String::new()
    } else {
        format!(r#" style="{}""#, img_styles.join(";"))
    };
    let loading = if item["lazy"].as_bool() == Some(false) { "eager" } else { "lazy" };

    let zoom_attrs = if zoomable {
        let cap_raw = item.get("caption").and_then(Value::as_str).unwrap_or("");
        format!(
            r#" {} data-src="{}" data-alt="{}" data-cap="{}""#,
            crate::actions::data_action(crate::actions::Action::MediaZoom),
            esc_attr(&src),
            esc_attr(alt),
            esc_attr(cap_raw)
        )
    } else {
        String::new()
    };

    let zoom_badge = if zoomable {
        format!(r#"<span class="media-fig__zoom no-print">{}</span>"#, icon("expand", 12, ""))
    } else {
        String::new()
    };

    let cap_html = match item.get("caption").and_then(Value::as_str) {
        Some(c) if !c.trim().is_empty() => {
            let mut cap_cls = String::from("media-fig__cap");
            let align = item["captionStyle"]["align"]
                .as_str()
                .or_else(|| item["captionAlign"].as_str())
                .unwrap_or("");
            match align.trim().to_ascii_lowercase().as_str() {
                "left" | "start" => cap_cls.push_str(" align-left"),
                "center" | "centre" => cap_cls.push_str(" align-center"),
                "right" | "end" => cap_cls.push_str(" align-right"),
                _ => {}
            }
            if let Some(sz) = item["captionStyle"]["size"].as_str() {
                match sz.trim().to_ascii_lowercase().as_str() {
                    "xs" => cap_cls.push_str(" size-xs"),
                    "sm" => cap_cls.push_str(" size-sm"),
                    "md" => cap_cls.push_str(" size-md"),
                    "lg" => cap_cls.push_str(" size-lg"),
                    _ => {}
                }
            }
            if item["captionStyle"]["italic"].as_bool() == Some(true) {
                cap_cls.push_str(" is-italic");
            }
            format!(r#"<figcaption class="{cap_cls}">{}</figcaption>"#, render_math_inline(c))
        }
        _ => String::new(),
    };

    let fig_cls = match surface {
        "revision" => "media-fig media-fig--rev",
        "quiz" => "media-fig media-fig--quiz",
        "exercise" => "media-fig media-fig--exo",
        _ => "media-fig",
    };
    format!(
        r#"<figure class="{fig_cls}"><div class="{frame_cls}"{frame_style}{zoom_attrs}><img class="media-fig__img" src="{}" alt="{}" loading="{loading}" decoding="async" referrerpolicy="no-referrer"{img_style} onerror="this.closest('figure').hidden=true" />{zoom_badge}</div>{cap_html}</figure>"#,
        esc_attr(&src),
        esc_attr(alt)
    )
}

pub(super) fn width_css(item: &Value) -> Option<String> {
    css_len(&item["width"])
}

pub(super) fn stack_fig_style(item: &Value) -> String {
    let w = width_css(item);
    let mw = css_len(&item["maxWidth"]);
    match (w, mw) {
        (Some(w_val), Some(mw_val)) => {
            format!(r#" style="width:{};max-width:{}""#, esc_attr(&w_val), esc_attr(&mw_val))
        }
        (Some(w_val), None) => format!(r#" style="max-width:{}""#, esc_attr(&w_val)),
        (None, Some(mw_val)) => format!(r#" style="max-width:{}""#, esc_attr(&mw_val)),
        (None, None) => String::new(),
    }
}

pub fn wrap_with_media(
    media: &Value,
    content_html: &str,
    surface: &str,
    variant: &str,
    base_dir: &str,
    root_prefix: &str,
) -> String {
    let images = media_images(media);
    if images.is_empty() {
        return content_html.to_string();
    }
    let is_compact = variant != "default";
    let compact_cls = if is_compact { " is-compact" } else { "" };
    let standalone = is_standalone_content(content_html);

    if images.len() > 1 {
        if standalone {
            let align_cls = media_align_class(&images[0]);
            let inner: String = images
                .iter()
                .map(|it| {
                    let st = width_css(it).map(|w| format!(r#" style="width:{}""#, esc_attr(&w))).unwrap_or_default();
                    format!(r#"<div class="media-item"{st}>{}</div>"#, render_figure_html(it, surface, base_dir, root_prefix))
                })
                .collect();
            return format!(r#"<div class="media-gallery media-gallery--solo"><div class="media-row{align_cls}">{inner}</div></div>"#);
        }
        let mut top = Vec::new();
        let mut bottom = Vec::new();
        let mut left = Vec::new();
        let mut right = Vec::new();
        let mut f_left = Vec::new();
        let mut f_right = Vec::new();
        for img in &images {
            match img.get("position").and_then(Value::as_str).unwrap_or("top") {
                "bottom" | "center" => bottom.push(img),
                "left" | "inline" => left.push(img),
                "right" | "inline-right" => right.push(img),
                "float-left" => f_left.push(img),
                "float-right" => f_right.push(img),
                _ => top.push(img),
            }
        }
        let make_row = |items: &[&Value]| -> String {
            if items.is_empty() { return String::new(); }
            let row_align = media_align_class(items[0]);
            let inner: String = items.iter().map(|it| {
                let st = width_css(it).map(|w| format!(r#" style="width:{}""#, esc_attr(&w))).unwrap_or_default();
                format!(r#"<div class="media-item"{st}>{}</div>"#, render_figure_html(it, surface, base_dir, root_prefix))
            }).collect();
            format!(r#"<div class="media-row{row_align}">{inner}</div>"#)
        };
        let mut out = String::from(r#"<div class="media-gallery">"#);
        out.push_str(&make_row(&top));
        out.push_str(&format!(
            r#"<div class="media-grid{}{}{compact_cls}">"#,
            if left.is_empty() { "" } else { " has-left" },
            if right.is_empty() { "" } else { " has-right" }
        ));
        if !left.is_empty() {
            out.push_str(r#"<div class="media-col">"#);
            for it in &left { out.push_str(&render_figure_html(it, surface, base_dir, root_prefix)); }
            out.push_str("</div>");
        }
        out.push_str(r#"<div class="media-body">"#);
        for (side, items) in [("left", &f_left), ("right", &f_right)] {
            if !items.is_empty() {
                let st = width_css(items[0]).map(|w| format!(r#" style="width:{}""#, esc_attr(&w))).unwrap_or_default();
                let fa = if items.len() == 1 { fit_attrs(items[0]) } else { String::new() };
                out.push_str(&format!(r#"<div class="media-float media-float--{side}{compact_cls}"{st}{fa}>"#));
                for it in items { out.push_str(&render_figure_html(it, surface, base_dir, root_prefix)); }
                out.push_str("</div>");
            }
        }
        out.push_str(content_html);
        out.push_str("</div>");
        if !right.is_empty() {
            out.push_str(r#"<div class="media-col">"#);
            for it in &right { out.push_str(&render_figure_html(it, surface, base_dir, root_prefix)); }
            out.push_str("</div>");
        }
        out.push_str("</div>");
        out.push_str(&make_row(&bottom));
        out.push_str("</div>");
        return out;
    }

    let item = &images[0];
    let pos = item.get("position").and_then(Value::as_str).unwrap_or("top");
    let w_css = width_css(item);
    let fa = fit_attrs(item);
    let fig = render_figure_html(item, surface, base_dir, root_prefix);
    let align_cls = media_align_class(item);

    if standalone {
        let st = stack_fig_style(item);
        return format!(
            r#"<div class="media-stack media-stack--solo"><div class="media-stack__fig{align_cls}{}"{st}>{fig}</div></div>"#,
            if is_compact { " is-compact" } else { "" }
        );
    }

    if pos == "left" || pos == "right" {
        let st = w_css.map(|w| format!(r#" style="--media-w:{}""#, esc_attr(&w))).unwrap_or_default();
        let fig_box = format!(r#"<div class="media-side__fig"{fa}>{fig}</div>"#);
        let body_box = format!(r#"<div class="media-body">{content_html}</div>"#);
        return if pos == "left" {
            format!(r#"<div class="media-side media-side--left{compact_cls}"{st}>{fig_box}{body_box}</div>"#)
        } else {
            format!(r#"<div class="media-side media-side--right{compact_cls}"{st}>{body_box}{fig_box}</div>"#)
        };
    }
    if pos == "float-left" || pos == "float-right" {
        let side = if pos == "float-left" { "left" } else { "right" };
        let st = w_css.map(|w| format!(r#" style="width:{}""#, esc_attr(&w))).unwrap_or_default();
        return format!(r#"<div class="media-flow"><div class="media-float media-float--{side}{compact_cls}"{st}{fa}>{fig}</div>{content_html}</div>"#);
    }
    if pos == "inline" || pos == "inline-right" {
        let st = w_css.map(|w| format!(r#" style="width:{}""#, esc_attr(&w))).unwrap_or_default();
        let rev = if pos == "inline-right" { " is-rev" } else { "" };
        return format!(r#"<div class="media-inline{rev}"><div class="media-inline__fig"{st}{fa}>{fig}</div><div class="media-body">{content_html}</div></div>"#);
    }
    let st = stack_fig_style(item);
    let fig_wrap = format!(
        r#"<div class="media-stack__fig{align_cls}{}"{st}{fa}>{fig}</div>"#,
        if is_compact && pos == "top" { " is-compact" } else { "" }
    );
    if pos == "top" {
        format!(r#"<div class="media-stack">{fig_wrap}{content_html}</div>"#)
    } else {
        format!(r#"<div class="media-stack">{content_html}{fig_wrap}</div>"#)
    }
}

pub fn render_content_with_item_figures(
    content: &str,
    item_media: &Value,
    surface: &str,
    variant: &str,
    base_dir: &str,
    root_prefix: &str,
) -> String {
    let figures: Vec<Value> = media_images(item_media)
        .into_iter()
        .filter(|img| {
            img.get("anchor").and_then(Value::as_str) == Some("item")
                && img.get("targetItem").and_then(Value::as_u64).unwrap_or(0) > 0
        })
        .collect();
    if figures.is_empty() {
        return render_math(content);
    }
    let sliced = math_engine::preprocess::slice_for_figures(content, &figures);
    let mut out = String::new();
    if let Some(slices) = sliced.get("slices").and_then(Value::as_array) {
        for slice in slices {
            if let Some(sc) = slice.get("content").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                let ls = slice.get("listStart").and_then(Value::as_u64).unwrap_or(0) as usize;
                out.push_str(&format!("<div>{}</div>", render_math_opts(sc, false, ls, 0)));
            }
            if let Some(figs) = slice.get("figuresAfter").and_then(Value::as_array)
                && !figs.is_empty() {
                    let m = media_from_images(figs);
                    out.push_str(&wrap_with_media(&m, "<span></span>", surface, variant, base_dir, root_prefix));
                }
        }
    }
    if let Some(unplaced) = sliced.get("unplaced").and_then(Value::as_array)
        && !unplaced.is_empty() {
            let m = media_from_images(unplaced);
            out.push_str(&wrap_with_media(&m, "<span></span>", surface, variant, base_dir, root_prefix));
        }
    out
}

#[cfg(test)]
mod media_tests {
    use super::*;

    #[test]
    fn tikz_file_becomes_a_figure_fixed_or_told() {
        let m = json!({ "src": "data/2eme-bac-sc-ex/suites/figures/ex_aire.tikz", "position": "right", "width": "40%", "aspect": 1.5, "alt": "Des \"aires\"", "caption": "Figure $1$" });
        let html = wrap_with_media(&m, "<p>texte</p>", "default", "exercise", "data/2eme-bac-sc-ex/suites/exercises", "");
        assert!(html.contains("media-side--right") && html.contains("--media-w:40%"), "{html}");
        assert!(html.contains(r#"data-src="public/data/2eme-bac-sc-ex/suites/figures/ex_aire.tikz""#) && html.contains(r#"data-fig="ex_aire""#), "{html}");
        assert!(html.contains("aspect-ratio:1.5") && html.contains("mathix-tikz.js?v=") && html.contains("Des &quot;aires&quot;"), "{html}");
        assert!(!html.contains("<img") && !html.contains("is-recit"), "{html}");
        assert!(html.find("fig-box") < html.find("figcaption"), "légende dessous : {html}");
        let r = wrap_with_media(&json!({ "src": "figures/a.tikz", "recit": true, "caption": "Que voit-on ?" }), "", "quiz", "default", "", "");
        assert!(r.contains("is-recit") && r.find("figcaption") < r.find("fig-box"), "la question est au-dessus : {r}");
        let s = wrap_with_media(&json!({ "src": "figures/a.py", "caption": "Lire le signe" }), "", "quiz", "default", "", "");
        assert!(s.contains(r#"data-kind="manim" data-fig="a""#) && s.contains("figures/a.py"), "{s}");
    }

    #[test]
    fn tikz_code_written_in_the_media_or_in_the_text() {
        let code = "%! vue -1:3 0:2\n\\draw (0,0) -- (1,\"1\");";
        let html = wrap_with_media(&json!([{ "code": code, "alt": "Un segment" }, { "src": "/a.png" }]), "<p>t</p>", "default", "exercise", "", "../");
        assert!(html.contains(r#"data-kind="tikz""#) && html.contains("&#10;\\draw (0,0) -- (1,&quot;1&quot;);") && html.contains("aspect-ratio:2"), "{html}");
        assert!(html.contains("../vendor/mathix-tikz") && html.contains("<img"), "{html}");
        let t = render_math("Voir :\n\\begin{enumerate}\n\\item La figure \\begin{tikzpicture}\n\\draw (0,0) -- (1,1);\n\\end{tikzpicture}\n\\item $x$\n\\end{enumerate}");
        assert!(t.contains("\\begin{tikzpicture}&#10;\\draw (0,0) -- (1,1);&#10;\\end{tikzpicture}") && t.contains(r#"data-moteur="/vendor/"#), "{t}");
        assert!(t.contains("<li") && !t.contains("<img"), "{t}");
        let i = render_math(r"\image[width=60%, align=center]{data/c/figures/a.tikz}");
        assert!(i.contains(r#"data-src="/public/data/c/figures/a.tikz""#) && i.contains("max-width:60%"), "{i}");
        assert!(render_math(r"\image{/images/a.png}").contains("<img"));
    }

    #[test]
    fn sanitizes_css_lengths() {
        assert_eq!(sanitize_css_len("65%").as_deref(), Some("65%"));
        assert_eq!(sanitize_css_len(" 65 % ").as_deref(), Some("65%"));
        assert_eq!(sanitize_css_len("360").as_deref(), Some("360px"));
        assert_eq!(sanitize_css_len("12,5rem").as_deref(), Some("12.5rem"));
        assert_eq!(sanitize_css_len("auto").as_deref(), Some("auto"));
        assert_eq!(sanitize_css_len("100px;background:url(x)"), None);
        assert_eq!(sanitize_css_len("-20px"), None);
        assert_eq!(sanitize_css_len(""), None);
        assert_eq!(css_len(&json!(240.0)).as_deref(), Some("240px"));
        assert_eq!(css_len(&json!(0)), None);
    }

    #[test]
    fn auto_fit_marks_wrappers_and_caps_from_studio_sizes() {
        let item = json!({ "src": "/a.png", "position": "float-right", "width": "40%", "height": 300, "autoFit": true });
        assert_eq!(fit_attrs(&item), r#" data-fit="auto" data-fit-max="40%" data-fit-max-h="300px""#);
        let m = json!([item]);
        let html = wrap_with_media(&m, "<p>Texte assez long pour l'habillage.</p>", "lesson", "", "", "");
        assert!(html.contains(r#"media-float--right"#) && html.contains(r#"style="width:40%" data-fit="auto""#), "{html}");
        // Hauteur fixe ignorée : le moteur JS choisit la taille.
        assert!(!html.contains("max-height:300px"), "{html}");

        for (pos, cls) in [("left", "media-side__fig"), ("right", "media-side__fig"), ("inline", "media-inline__fig"), ("bottom", "media-stack__fig")] {
            let m = json!([{ "src": "/a.png", "position": pos, "autoFit": true }]);
            let html = wrap_with_media(&m, "<p>Du texte.</p>", "lesson", "", "", "");
            assert!(html.contains(&format!(r#"<div class="{cls}"#)) && html.contains(r#"data-fit="auto""#), "{pos}: {html}");
        }
        let off = json!([{ "src": "/a.png", "position": "left" }]);
        assert!(!wrap_with_media(&off, "<p>x</p>", "lesson", "", "", "").contains("data-fit"));
    }

    #[test]
    fn alt_falls_back_to_plain_caption_text() {
        let item = json!({ "src": "/a.png", "caption": "Courbe de $f$ sur \\mathbb{R}" });
        let html = render_figure_html(&item, "lesson", "", "");
        assert!(html.contains(r#"alt="Courbe de f sur mathbb R""#), "{html}");
        let bare = json!({ "src": "/a.png" });
        assert!(render_figure_html(&bare, "lesson", "", "").contains(r#"alt="Illustration""#));
    }

    #[test]
    fn art_table_draws_rules_where_latex_does() {
        let tex = r"\def\arraystretch{1.5}\begin{array}{|c|ccc|}\hline x & 0 & 1 & 2 \\ \hline f(x) & 1 & \frac12 \\ \hline\end{array}";
        let html = try_render_art_table(tex).expect("table");
        assert!(html.contains(r#"style="--art-stretch:1.50""#), "{html}");
        // `x` en tête de première colonne : ligne d'en-tête, filet au-dessus.
        assert!(html.contains(r#"<thead><tr class="ht1"><th class="align-c vl1 vr1" scope="col">"#), "{html}");
        // Pas de filet entre les colonnes de valeurs ; filet au bord droit.
        assert!(html.contains(r#"<th class="align-c" scope="col">"#) && html.contains(r#"<th class="align-c vr1" scope="col">"#), "{html}");
        // Dernière ligne : filet au-dessus et en dessous ; ligne courte complétée.
        assert!(html.contains(r#"<tr class="ht1 hb1"><td class="align-c vl1 vr1">"#), "{html}");
        assert!(html.contains(r#"<td class="align-c vr1"></td></tr>"#), "missing cell padded: {html}");
        // Style texte, comme LaTeX : aucune bascule forcée en \displaystyle.
        assert!(!html.contains("displaystyle"), "{html}");
    }

    #[test]
    fn normalizes_array_and_images_wrapper_with_defaults() {
        let arr = json!([
            { "src": "/data/a.svg", "position": "bottom" },
            { "src": "  " },
            { "src": "/data/b.png", "position": "bottom" }
        ]);
        assert_eq!(media_images(&arr).len(), 2);

        let wrapped = json!({
            "position": "bottom",
            "align": "center",
            "style": { "border": false, "shadow": false },
            "captionStyle": { "align": "center", "size": "md" },
            "images": [
                { "src": "/data/1.svg", "caption": "Fig 1" },
                { "src": "/data/2.svg", "style": { "border": true } }
            ]
        });
        let imgs = media_images(&wrapped);
        assert_eq!(imgs.len(), 2);
        assert_eq!(imgs[0]["position"], "bottom");
        assert_eq!(imgs[0]["style"]["border"], false);
        assert_eq!(imgs[0]["captionStyle"]["size"], "md");
        assert_eq!(imgs[1]["style"]["border"], true);
        assert_eq!(imgs[1]["style"]["shadow"], false);
    }

    #[test]
    fn wires_revision_svg_style_and_caption_size() {
        let m = json!({
            "src": "/data/2eme-bac-sc-math/limites-continuite/revisions/figures/continuite-trois-types.svg",
            "position": "bottom",
            "width": "100%",
            "lazy": false,
            "style": { "border": false, "shadow": false, "rounded": true },
            "caption": "Trois façons de perdre la continuité.",
            "captionStyle": { "align": "center", "size": "md" }
        });
        let html = wrap_with_media(&m, "<p>Intro</p>", "revision", "default", "", "");
        assert!(html.contains(r#"class="media-fig media-fig--rev""#));
        assert!(html.contains("no-border"));
        assert!(html.contains("no-shadow"));
        assert!(html.contains("is-round"));
        assert!(html.contains("is-svg"));
        assert!(html.contains(r#"loading="eager""#));
        assert!(html.contains(r#"style="max-width:100%""#));
        assert!(html.contains(r#"class="media-fig__cap align-center size-md""#));
    }

    #[test]
    fn wires_shadow_variants_top_level_fallbacks_and_align() {
        let m = json!({
            "src": "/data/2eme-bac-sc-ex/pictures/ex_4_courbe.png",
            "position": "float-right",
            "width": "43%",
            "style": { "shadow": "md", "rounded": true, "border": true }
        });
        let html = wrap_with_media(&m, "<p>Question</p>", "exercise", "default", "", "");
        assert!(html.contains("media-float--right"));
        assert!(html.contains("has-border"));
        assert!(html.contains("shadow-md"));
        assert!(html.contains("is-round"));
        assert!(!html.contains("is-svg"));

        let top_level = json!({
            "src": "/data/a.png",
            "position": "center",
            "align": "right",
            "width": "60%",
            "maxWidth": "520px",
            "shadow": true,
            "border": true,
            "rounded": false,
            "fit": "cover",
            "maxHeight": 320
        });
        let html2 = wrap_with_media(&top_level, "<p>Texte</p>", "default", "default", "", "");
        assert!(html2.contains("media-stack__fig align-right"));
        assert!(html2.contains(r#"style="width:60%;max-width:520px""#));
        assert!(html2.contains("has-border"));
        assert!(html2.contains("no-round"));
        assert!(html2.contains("shadow-md"));
        assert!(html2.contains("max-height:320px;object-fit:cover"));
    }

    #[test]
    fn collapses_standalone_empty_content_without_ghost_columns() {
        let m = json!({
            "src": "/data/diag.svg",
            "position": "float-right",
            "width": "40%"
        });
        let html = wrap_with_media(&m, "", "revision", "default", "", "");
        assert!(html.contains("media-stack--solo"));
        assert!(!html.contains("media-float"));
        assert!(!html.contains("media-side"));

        let html_span = wrap_with_media(&m, "<span></span>", "revision", "default", "", "");
        assert!(html_span.contains("media-stack--solo"));
    }

    #[test]
    fn resolves_cloud_api_media_urls_without_public_prefix() {
        assert_eq!(
            resolve_media_src("/api/media?id=abc123-courbe.png", "data/2eme-bac-sc-math/suites", "../"),
            "/api/media?id=abc123-courbe.png"
        );
        assert_eq!(
            resolve_media_src("api/media?id=xyz999.webp", "", ""),
            "/api/media?id=xyz999.webp"
        );
        let m = json!({
            "src": "/api/media?id=abc123-courbe.png",
            "position": "bottom",
            "caption": "Courbe de ln"
        });
        let html = wrap_with_media(&m, "<p>Cours</p>", "revision", "default", "data/2eme-bac-sc-math/suites", "../");
        assert!(html.contains(r#"src="/api/media?id=abc123-courbe.png""#));
        assert!(html.contains("Courbe de ln"));
    }
}
