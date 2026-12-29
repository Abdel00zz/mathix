//! Complete LaTeX-to-HTML, tkz-tab SVG, art-table, structured-solution, and media compiler.
//! Calls `math_engine` directly in-process inside WebAssembly.

use std::sync::atomic::{AtomicU64, Ordering};
use serde_json::{json, Value};

use crate::html::{esc, esc_attr, icon};

mod tableaux;
mod images;
pub use tableaux::*;
pub use images::*;

static TKZ_SEQ: AtomicU64 = AtomicU64::new(1);

pub(crate) fn prepare_tex(tex: &str) -> String {
    let tex = &math_engine::latex::moderniser(&math_engine::normalize::repair_hline_runs(tex)).into_owned();
    let unwrapped = math_engine::structure::unwrap_boxed_blanks(tex);
    let (repaired, _) = math_engine::normalize::repair_line_break_brackets(&unwrapped);
    let spaced = space_stacked_cases(&repaired);
    math_engine::preprocess::sanitize_math_bold(&coller_signe_intervalle(&spaced))
}

/// `]-\infty\,;2[` : KaTeX lit le crochet ouvrant tourné « ] » comme une fermeture et prend le
/// signe qui suit pour une soustraction (« ] − ∞ »). Le signe est alors mis entre accolades.
/// Un « ] » n'ouvre un intervalle qu'en tête, après un signe ou « \in », et suivi d'un « ; » puis d'un crochet.
fn coller_signe_intervalle(tex: &str) -> std::borrow::Cow<'_, str> {
    if !tex.contains("]-") && !tex.contains("]+") {
        return std::borrow::Cow::Borrowed(tex);
    }
    let mut out = String::with_capacity(tex.len() + 8);
    let mut reste = tex;
    while let Some(p) = reste.find(']') {
        let (avant, apres) = reste.split_at(p + 1);
        out.push_str(avant);
        reste = apres;
        // Avant un crochet ouvrant : rien, une ponctuation, ou « \in », « \cup »… Sinon, il ferme.
        let gauche = avant[..avant.len() - 1].trim_end();
        let debut = gauche.is_empty() && out.len() == avant.len()
            || gauche.ends_with(['=', '(', ',', '{', ':', '&', ';'])
            || [r"\in", r"\notin", r"\cup", r"\cap", r"\setminus", r"\subset", r"\times", r"\quad"].iter().any(|m| gauche.ends_with(m));
        let signe = reste.chars().next().filter(|c| matches!(c, '-' | '+'));
        if let (Some(c), true) = (signe, debut) {
            let ouvre = reste.split_once(';').is_some_and(|(g, d)| {
                !g.contains(['[', ']', '=', '$']) && !g.contains("\\{") && d.find(['[', ']']).is_some_and(|k| !d[..k].contains([';', '=']))
            });
            if ouvre {
                out.push('{');
                out.push(c);
                out.push('}');
                reste = &reste[1..];
            }
        }
    }
    out.push_str(reste);
    std::borrow::Cow::Owned(out)
}

/// Accolade `cases` dont les lignes portent des fractions en style display (`\dfrac`,
/// `\displaystyle`, ou `dcases`) : KaTeX serre alors les lignes au point que le dénominateur
/// d'une ligne touche le numérateur de la suivante. On écarte les lignes de premier niveau
/// d'un `\\[0.5em]`, sans toucher un espacement déjà écrit ni les environnements imbriqués.
fn space_stacked_cases(tex: &str) -> std::borrow::Cow<'_, str> {
    const ENVS: [&str; 3] = ["cases", "dcases", "rcases"];
    const GAP: &str = "[0.5em]";
    if !ENVS.iter().any(|e| tex.contains(&format!("\\begin{{{e}}}"))) {
        return std::borrow::Cow::Borrowed(tex);
    }
    let b = tex.as_bytes();
    let mut out = String::with_capacity(tex.len() + 32);
    let mut i = 0;
    let mut changed = false;
    while i < b.len() {
        let rest = &tex[i..];
        let Some((pos, env)) = ENVS
            .iter()
            .filter_map(|e| rest.find(&format!("\\begin{{{e}}}")).map(|p| (p, *e)))
            .min_by_key(|(p, _)| *p)
        else {
            out.push_str(rest);
            break;
        };
        let start = i + pos + format!("\\begin{{{env}}}").len();
        out.push_str(&tex[i..start]);
        let end_tag = format!("\\end{{{env}}}");
        let (mut j, mut depth, mut brace) = (start, 0i32, 0i32);
        let mut seps = Vec::new();
        let mut body_end = None;
        while j < b.len() {
            if b[j..].starts_with(b"\\begin{") {
                depth += 1;
                j += 6; // « \begin », l'accolade est comptée ensuite
                continue;
            }
            if b[j..].starts_with(b"\\end{") {
                if depth == 0 && brace == 0 && b[j..].starts_with(end_tag.as_bytes()) {
                    body_end = Some(j);
                    break;
                }
                depth -= 1;
                j += 4; // « \end »
                continue;
            }
            match b[j] {
                b'\\' => {
                    if b.get(j + 1) == Some(&b'\\') && depth == 0 && brace == 0 {
                        seps.push(j);
                    }
                    j += 2;
                    continue;
                }
                b'{' => brace += 1,
                b'}' => brace -= 1,
                _ => {}
            }
            j += 1;
        }
        let Some(end) = body_end else {
            out.push_str(&tex[start..]);
            break;
        };
        let body = &tex[start..end];
        let tall = env == "dcases" || body.contains("\\dfrac") || body.contains("\\displaystyle");
        let mut last = start;
        if tall {
            for &sp in &seps {
                let mut k = sp + 2;
                while b.get(k) == Some(&b' ') {
                    k += 1;
                }
                if b.get(k) == Some(&b'[') {
                    continue;
                }
                out.push_str(&tex[last..sp + 2]);
                out.push_str(GAP);
                last = sp + 2;
                changed = true;
            }
        }
        out.push_str(&tex[last..end]);
        i = end;
    }
    if changed { std::borrow::Cow::Owned(out) } else { std::borrow::Cow::Borrowed(tex) }
}

/// Emits a KaTeX placeholder hydrated synchronously by wasm-host.js with `window.katex.renderToString`.
pub fn tex_slot(tex: &str, display: bool) -> String {
    let safe = prepare_tex(tex);
    if display {
        format!(
            r#"<div class="math-tex" data-tex="{}" data-display="1"></div>"#,
            esc_attr(&safe)
        )
    } else {
        format!(
            r#"<span class="math-tex" data-tex="{}" data-display="0"></span>"#,
            esc_attr(&safe)
        )
    }
}

pub fn has_math_syntax(raw: &str) -> bool {
    if raw.contains('$') || raw.contains(r"\(") || raw.contains(r"\[") {
        return true;
    }
    let bytes = raw.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b'\\' && i + 2 < bytes.len()
            && bytes[i + 1].is_ascii_alphabetic()
            && bytes[i + 2].is_ascii_alphabetic()
        {
            return true;
        }
    }
    false
}

pub fn render_inline_title(raw: &str) -> String {
    if raw.is_empty() {
        return String::new();
    }
    if has_math_syntax(raw) {
        render_math_opts(raw, true, 0, 0)
    } else {
        esc(raw)
    }
}

pub fn render_math(content: &str) -> String {
    render_math_opts(content, false, 0, 0)
}

pub fn render_math_inline(content: &str) -> String {
    render_math_opts(content, true, 0, 0)
}

fn label_badge(text: &str, ink: &str) -> String {
    format!(
        r#"<span class="bt" style="--k:{ink}; display:inline-flex; margin:0 6px 0 0; vertical-align:1px">{text}</span>"#
    )
}

/// Largeur visuelle approximative d'une formule, en « atomes » (symboles imprimés) :
/// les commandes de mise en forme, accolades, indices et espaces ne comptent pas.
pub fn tex_visual_len(tex: &str) -> usize {
    const SILENT: &[&str] = &[
        "left", "right", "big", "Big", "bigl", "bigr", "Bigl", "Bigr", "mathrm", "mathbf", "mathit", "mathbb",
        "mathcal", "text", "textrm", "operatorname", "displaystyle", "textstyle", "limits", "nolimits", "vec",
        "overrightarrow", "overline", "hat", "bar", "tilde", "dot", "boldsymbol", "color", "mathsf",
    ];
    let mut n = 0usize;
    let mut chars = tex.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let mut name = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_alphabetic() {
                        name.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if name.is_empty() {
                    // \, \; \! \{ … : un symbole ou une espace fine.
                    if let Some(d) = chars.next()
                        && matches!(d, '{' | '}' | '|' | '%' | '#' | '&' | '_') {
                            n += 1;
                        }
                } else if !SILENT.contains(&name.as_str()) {
                    n += if matches!(name.as_str(), "ln" | "log" | "lim" | "exp" | "sin" | "cos" | "tan") { 2 } else { 1 };
                }
            }
            '{' | '}' | '^' | '_' | ' ' | '~' => {}
            _ => n += 1,
        }
    }
    n
}

/// Une formule en ligne courte ne se coupe jamais (comme une boîte TeX) ; une longue
/// garde ses points de coupure après les relations et opérateurs.
const NOWRAP_MAX_ATOMS: usize = 20;

fn inline_math_is_short(tex: &str) -> bool {
    !tex.contains("\\\\") && !tex.contains("\\begin") && tex_visual_len(tex) <= NOWRAP_MAX_ATOMS
}

/// Typographie française (babel-french) : espace fine insécable avant « : ; ! ? »
/// et à l'intérieur des guillemets, pour qu'aucun signe ne parte seul à la ligne.
pub fn french_spacing(escaped: &str) -> String {
    if !escaped.contains([':', ';', '!', '?', '\u{ab}', '\u{bb}']) {
        return escaped.to_string();
    }
    let mut out = String::with_capacity(escaped.len() + 8);
    let chars: Vec<char> = escaped.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if (c == ' ' || c == '\u{a0}') && matches!(next, Some(':' | ';' | '!' | '?' | '\u{bb}')) {
            out.push('\u{202f}');
        } else if c == '\u{ab}' && matches!(next, Some(' ' | '\u{a0}')) {
            out.push(c);
            out.push('\u{202f}');
            i += 1;
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

fn process_text_macros(escaped: &str) -> String {
    if !escaped.contains('\\') {
        return escaped.to_string();
    }
    let mut out = String::with_capacity(escaped.len() + 32);
    let bytes = escaped.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                out.push_str("<br>");
                i += 2;
                continue;
            }
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
                end += 1;
            }
            let cmd = &escaped[start..end];
            let repl: Option<String> = match cmd {
                "objectif" => Some(label_badge("Objectif", "var(--accent)")),
                "method" => Some(label_badge("Méthode", "var(--am)")),
                "conclusion" => Some(label_badge("Conclusion", "var(--g)")),
                "tip" | "astuce" => Some(label_badge("Astuce", "var(--v)")),
                "savant" => Some(label_badge("Savant", "var(--g)")),
                "histoire" => Some(label_badge("Histoire", "var(--v)")),
                "rappel" => Some(label_badge("Rappel", "var(--am)")),
                "qquad" => Some("&emsp;&emsp;".into()),
                "quad" => Some("&emsp;".into()),
                "smallskip" | "medskip" | "mediumskip" | "bigskip" | "noindent" | "centering" | "newpar" | "par" => {
                    Some(r#"<span style="display:block; height:0.4rem"></span>"#.into())
                }
                "vskip" => {
                    let mut j = end;
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() { j += 1; }
                    while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'.') { j += 1; }
                    for unit in ["pt", "em", "mm"] {
                        if escaped[j..].starts_with(unit) { j += unit.len(); break; }
                    }
                    end = j;
                    Some(r#"<span style="display:block; height:0.4rem"></span>"#.into())
                }
                "og" => Some("«".into()),
                "fg" => Some("»".into()),
                _ => None,
            };
            if let Some(r) = repl {
                out.push_str(&r);
                i = end;
                continue;
            }
        }
        let ch = escaped[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

struct WrapSpec {
    tag: &'static str,
    cls: &'static str,
    prefix: Option<(&'static str, &'static str)>,
    style: Option<&'static str>,
}

fn wrap_spec(name: &str) -> Option<WrapSpec> {
    let s = match name {
        "qst" | "question" => WrapSpec { tag: "strong", cls: "math-qst", prefix: None, style: None },
        "mathqst" => WrapSpec { tag: "span", cls: "math-mathqst", prefix: None, style: None },
        "objectif" => WrapSpec { tag: "span", cls: "ru", prefix: None, style: None },
        "savant" => WrapSpec { tag: "span", cls: "math-savant", prefix: None, style: None },
        "histoire" => WrapSpec { tag: "span", cls: "math-history", prefix: None, style: None },
        "motivation" => WrapSpec { tag: "span", cls: "math-motivation", prefix: None, style: None },
        "defi" => WrapSpec { tag: "strong", cls: "math-defi", prefix: None, style: None },
        "qpart" => WrapSpec { tag: "span", cls: "ex-sub-num", prefix: None, style: None },
        "itemsize" => WrapSpec { tag: "span", cls: "math-itemsize", prefix: None, style: None },
        "method" => WrapSpec { tag: "span", cls: "", prefix: Some(("Méthode — ", "var(--am)")), style: None },
        "conclusion" => WrapSpec { tag: "span", cls: "", prefix: Some(("Conclusion — ", "var(--g)")), style: None },
        "tip" | "astuce" => WrapSpec { tag: "span", cls: "", prefix: Some(("Astuce — ", "var(--v)")), style: None },
        "rappel" => WrapSpec { tag: "span", cls: "", prefix: Some(("Rappel — ", "var(--am)")), style: None },
        "step" => WrapSpec { tag: "div", cls: "method-step", prefix: None, style: None },
        "etape" => WrapSpec { tag: "span", cls: "app-step-ttl", prefix: None, style: None },
        "st" => WrapSpec { tag: "span", cls: "math-st", prefix: None, style: None },
        "blank" | "blanck" | "balck" | "reveal" | "hide" => WrapSpec { tag: "span", cls: "math-blank", prefix: None, style: None },
        "hl" | "highlight" => WrapSpec { tag: "span", cls: "math-highlight", prefix: None, style: None },
        "hlyellow" => WrapSpec { tag: "span", cls: "math-highlight math-hl-yellow", prefix: None, style: None },
        "hlred" => WrapSpec { tag: "span", cls: "math-highlight math-hl-red", prefix: None, style: None },
        "hlblue" => WrapSpec { tag: "span", cls: "math-highlight math-hl-blue", prefix: None, style: None },
        "hlgreen" => WrapSpec { tag: "span", cls: "math-highlight math-hl-green", prefix: None, style: None },
        "hlorange" => WrapSpec { tag: "span", cls: "math-highlight math-hl-orange", prefix: None, style: None },
        "hlpurple" => WrapSpec { tag: "span", cls: "math-highlight math-hl-purple", prefix: None, style: None },
        "hlpink" => WrapSpec { tag: "span", cls: "math-highlight math-hl-pink", prefix: None, style: None },
        "hlcyan" => WrapSpec { tag: "span", cls: "math-highlight math-hl-cyan", prefix: None, style: None },
        "hlgray" => WrapSpec { tag: "span", cls: "math-highlight math-hl-gray", prefix: None, style: None },
        "textbf" | "strong" => WrapSpec { tag: "strong", cls: "", prefix: None, style: None },
        "textit" | "emph" => WrapSpec { tag: "em", cls: "", prefix: None, style: None },
        "texttt" => WrapSpec { tag: "code", cls: "", prefix: None, style: None },
        "textrm" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("font-family:var(--serif)") },
        "textsf" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("font-family:var(--sans)") },
        "textsc" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("font-variant-caps:small-caps") },
        "text" => WrapSpec { tag: "span", cls: "", prefix: None, style: None },
        "textsuperscript" => WrapSpec { tag: "sup", cls: "", prefix: None, style: None },
        "underline" => WrapSpec { tag: "u", cls: "", prefix: None, style: None },
        "overline" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("text-decoration:overline") },
        "sout" => WrapSpec { tag: "s", cls: "", prefix: None, style: None },
        "uwave" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("text-decoration:underline wavy") },
        "red" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("color:var(--r)") },
        "blue" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("color:var(--bl)") },
        "green" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("color:var(--g)") },
        "orange" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("color:var(--am)") },
        "purple" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("color:var(--v)") },
        "cyan" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("color:#0891b2") },
        "gray" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("color:var(--muted)") },
        "fbox" | "boxed" | "encadre" => WrapSpec { tag: "span", cls: "math-boxed", prefix: None, style: None },
        "result" => WrapSpec { tag: "div", cls: "math-result", prefix: None, style: None },
        "calcbtn" => WrapSpec { tag: "kbd", cls: "calc-btn", prefix: None, style: None },
        "term" | "concept" | "keyword" => WrapSpec { tag: "span", cls: "keyword", prefix: None, style: None },
        "semref" => WrapSpec { tag: "span", cls: "math-semref", prefix: None, style: None },
        "ref" | "eqref" | "cite" => WrapSpec { tag: "span", cls: "math-ref", prefix: None, style: None },
        "large" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("font-size:1.15em") },
        "huge" => WrapSpec { tag: "div", cls: "", prefix: None, style: Some("font-size:1.3em;font-weight:600") },
        "small" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("font-size:0.88em") },
        "tiny" => WrapSpec { tag: "span", cls: "", prefix: None, style: Some("font-size:0.78em") },
        _ => return None,
    };
    Some(s)
}

fn badge_html(name: &str) -> Option<String> {
    match name {
        "method" => Some(label_badge("Méthode", "var(--am)")),
        "rappel" => Some(label_badge("Rappel", "var(--am)")),
        "tip" => Some(label_badge("Astuce", "var(--v)")),
        "conclusion" => Some(label_badge("Conclusion", "var(--g)")),
        "objectif" => Some(label_badge("Objectif", "var(--v)")),
        "savant" => Some(label_badge("Savant", "var(--g)")),
        "histoire" => Some(label_badge("Histoire", "var(--v)")),
        _ => None,
    }
}

/// Depth-aware splitting of `\item` inside `enumerate` / `itemize`.
pub fn split_top_level_items(body: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut depth: usize = 0;
    let bytes = body.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let rest = &body[i..];
        if rest.starts_with(r"\begin{enumerate}") {
            depth += 1;
            cur.push_str(r"\begin{enumerate}");
            i += r"\begin{enumerate}".len();
            continue;
        }
        if rest.starts_with(r"\begin{itemize}") {
            depth += 1;
            cur.push_str(r"\begin{itemize}");
            i += r"\begin{itemize}".len();
            continue;
        }
        if rest.starts_with(r"\end{enumerate}") {
            depth = depth.saturating_sub(1);
            cur.push_str(r"\end{enumerate}");
            i += r"\end{enumerate}".len();
            continue;
        }
        if rest.starts_with(r"\end{itemize}") {
            depth = depth.saturating_sub(1);
            cur.push_str(r"\end{itemize}");
            i += r"\end{itemize}".len();
            continue;
        }
        if depth == 0 && rest.starts_with(r"\item") {
            let next_ch = rest.as_bytes().get(5).copied();
            if !next_ch.map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
                if !cur.trim().is_empty() {
                    items.push(cur.trim().to_string());
                }
                cur.clear();
                i += 5;
                // Optional [label]
                let mut j = i;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'['
                    && let Some(rel) = body[j..].find(']') {
                        i = j + rel + 1;
                    }
                continue;
            }
        }
        let ch = rest.chars().next().unwrap();
        cur.push(ch);
        i += ch.len_utf8();
    }
    if !cur.trim().is_empty() {
        items.push(cur.trim().to_string());
    }
    items
}

fn parse_leading_setcounter(s: &str) -> (Option<usize>, &str) {
    let trimmed = s.trim_start();
    if let Some(after) = trimmed.strip_prefix(r"\setcounter{enumi}{")
        && let Some(close) = after.find('}')
            && let Ok(n) = after[..close].trim().parse::<usize>() {
                return (Some(n), &after[close + 1..]);
            }
    (None, s)
}

fn strip_leading_opt_bracket(s: &str) -> &str {
    let trimmed = s.trim_start();
    if trimmed.starts_with('[')
        && let Some(close) = trimmed.find(']') {
            return &trimmed[close + 1..];
        }
    s
}

fn render_environment(seg: &Value, list_start: usize, list_depth: usize) -> String {
    let name = seg.get("env").and_then(Value::as_str).unwrap_or("").trim();
    let raw = seg.get("raw").and_then(Value::as_str).unwrap_or("");
    let inner = match (raw.find('}'), raw.rfind(r"\end")) {
        (Some(a), Some(b)) if b > a => &raw[a + 1..b],
        _ => "",
    };

    if name == "itemize" || name == "enumerate" {
        let is_ordered = name == "enumerate";
        let body_no_opt = strip_leading_opt_bracket(inner);
        let (sc_val, body) = parse_leading_setcounter(body_no_opt);
        let base_start = if is_ordered && list_start == 0 {
            sc_val.unwrap_or(0)
        } else {
            list_start
        };
        let mut ul_cls = format!(
            "math-list {}",
            if is_ordered { "math-list--ordered" } else { "math-list--unordered" }
        );
        if list_depth > 0 {
            ul_cls.push_str(" math-list--nested");
        }
        let mut out = format!(r#"<ul class="{ul_cls}">"#);
        let mut idx = base_start;
        let next_depth = list_depth + usize::from(is_ordered);
        for item in split_top_level_items(body) {
            if item.is_empty() {
                continue;
            }
            idx += 1;
            if idx - base_start > 40 {
                break;
            }
            let marker_cls = if is_ordered {
                "math-list-marker math-list-marker--num"
            } else {
                "math-list-marker math-list-marker--bullet"
            };
            let marker_txt = if is_ordered {
                if list_depth > 0 && (1..=26).contains(&idx) {
                    format!("{})", (b'a' + (idx as u8 - 1)) as char)
                } else {
                    idx.to_string()
                }
            } else {
                "•".into()
            };
            out.push_str(&format!(
                r#"<li class="math-list-item"><span class="{marker_cls}">{marker_txt}</span><span class="math-list-content">{}</span></li>"#,
                render_math_opts(&item, false, 0, next_depth)
            ));
        }
        out.push_str("</ul>");
        return out;
    }

    if name == "center" || name == "flushleft" || name == "flushright" {
        let align = match name {
            "flushleft" => "left",
            "flushright" => "right",
            _ => "center",
        };
        return format!(r#"<div style="text-align:{align}">{}</div>"#, render_math(inner));
    }
    if name == "quote" {
        return format!(r#"<blockquote class="math-quote">{}</blockquote>"#, render_math(inner));
    }
    if name == "verbatim" {
        return format!(r#"<pre class="math-verbatim">{}</pre>"#, esc(inner.trim()));
    }
    if name == "columns" || name == "colonnes" {
        let mut out = String::from(r#"<div class="math-columns">"#);
        for part in inner.split(r"\column").flat_map(|p| p.split(r"\col")) {
            let trimmed = part.trim();
            if !trimmed.is_empty() {
                out.push_str(&format!("<div>{}</div>", render_math(trimmed)));
            }
        }
        out.push_str("</div>");
        return out;
    }

    let semantic: Option<(&str, &str)> = match name {
        "definition" => Some(("Définition", "b")),
        "theorem" => Some(("Théorème", "b")),
        "proposition" => Some(("Proposition", "b")),
        "lemma" => Some(("Lemme", "b")),
        "corollary" => Some(("Corollaire", "b")),
        "property" => Some(("Propriété", "b")),
        "method" => Some(("Méthode", "b")),
        "proof" => Some(("Démonstration", "u")),
        "example" => Some(("Exemple", "e")),
        "remark" => Some(("Remarque", "r")),
        "warning" => Some(("Attention", "a")),
        "application" => Some(("Application", "e")),
        "note" => Some(("Note", "r")),
        _ => None,
    };
    if let Some((lbl, kind)) = semantic {
        return format!(
            r#"<div class="blk" data-k="{kind}" data-t="{name}"><div class="bh"><span class="bt">{lbl}</span></div><div class="bx">{}</div></div>"#,
            render_math(inner.trim())
        );
    }

    let mut latex = raw.to_string();
    if name == "align" || name == "align*" {
        latex = latex
            .replace(r"\begin{align*}", r"\begin{aligned}")
            .replace(r"\begin{align}", r"\begin{aligned}")
            .replace(r"\end{align*}", r"\end{aligned}")
            .replace(r"\end{align}", r"\end{aligned}");
    } else if name == "tabular" {
        latex = latex
            .replace(r"\begin{tabular}", r"\begin{array}")
            .replace(r"\end{tabular}", r"\end{array}");
    }

    if name == "array" || name == "tabular" {
        if let Some(tkz_html) = try_render_tkztab(raw) {
            return format!(
                r#"<div class="math-display-shell math-display-shell--tkz"><div class="math-display-node math-display-rendered">{tkz_html}</div></div>"#
            );
        }
        if let Some(art_html) = try_render_art_table(raw) {
            return format!(
                r#"<div class="math-display-shell math-display-shell--table"><div class="math-display-node math-display-rendered">{art_html}</div></div>"#
            );
        }
    }

    format!(
        r#"<div class="math-display-shell"><div class="math-display-node math-display-rendered">{}</div></div>"#,
        tex_slot(&format!(r"\def\arraystretch{{1.45}} {latex}"), true)
    )
}

/// Tokenizes `%%OPEN:x%%`, `%%CLOSE%%`, `%%CLOSE:x%%`, `%%PAR%%`, `%%BR%%`, `%%BADGE:x%%`.
fn split_wrap_tokens(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut last = 0;
    while i + 3 < bytes.len() {
        if bytes[i] == b'%' && bytes[i + 1] == b'%'
            && let Some(rel) = s[i + 2..].find("%%") {
                let end = i + 2 + rel + 2;
                let inner = &s[i + 2..i + 2 + rel];
                let valid = inner == "PAR"
                    || inner == "BR"
                    || inner == "CLOSE"
                    || inner.starts_with("OPEN:")
                    || inner.starts_with("CLOSE:")
                    || inner.starts_with("BADGE:");
                if valid {
                    if i > last {
                        out.push(&s[last..i]);
                    }
                    out.push(&s[i..end]);
                    i = end;
                    last = end;
                    continue;
                }
            }
        i += 1;
    }
    if last < s.len() {
        out.push(&s[last..]);
    }
    out
}

pub fn render_math_opts(content: &str, inline: bool, list_start: usize, list_depth: usize) -> String {
    let prepassed = math_engine::preprocess::prepass_text_macros(content);
    let (segments, _, _) = math_engine::analyze::analyze(&prepassed);

    let root_tag = if inline { "span" } else { "div" };
    let root_cls = if inline { "math-renderer math-inline" } else { "math-renderer" };
    let mut out = format!(r#"<{root_tag} class="{root_cls}">"#);

    let mut stack: Vec<(String, &'static str)> = Vec::new();
    let mut text_buf = String::new();
    let mut used_list_start = false;

    let flush_text = |text_buf: &mut String, out: &mut String, stack: &mut Vec<(String, &'static str)>| {
        if text_buf.is_empty() {
            return;
        }
        let buf = std::mem::take(text_buf);
        let tokens = split_wrap_tokens(&buf);
        let mut prev_was_par = false;
        for tok in tokens {
            if tok.is_empty() {
                continue;
            }
            if let Some(name) = tok.strip_prefix("%%OPEN:").and_then(|s| s.strip_suffix("%%")) {
                prev_was_par = false;
                if let Some(spec) = wrap_spec(name) {
                    if let Some((lbl, col)) = spec.prefix {
                        out.push_str(&format!(r#"<strong style="color:{col}">{lbl}</strong>"#));
                    }
                    out.push('<');
                    out.push_str(spec.tag);
                    if !spec.cls.is_empty() {
                        out.push_str(&format!(r#" class="{}""#, spec.cls));
                    }
                    if let Some(st) = spec.style {
                        out.push_str(&format!(r#" style="{st}""#));
                    }
                    if spec.cls == "math-blank" {
                        out.push_str(r#" role="button" tabindex="0" aria-pressed="false" aria-label="Réponse à révéler""#);
                    }
                    out.push('>');
                    stack.push((name.to_string(), spec.tag));
                }
            } else if tok == "%%CLOSE%%" {
                prev_was_par = false;
                if let Some((_, tag)) = stack.pop() {
                    out.push_str(&format!("</{tag}>"));
                }
            } else if let Some(target) = tok.strip_prefix("%%CLOSE:").and_then(|s| s.strip_suffix("%%")) {
                prev_was_par = false;
                if let Some(pos) = stack.iter().rposition(|(n, _)| n == target) {
                    while stack.len() > pos {
                        let (_, tag) = stack.pop().unwrap();
                        out.push_str(&format!("</{tag}>"));
                    }
                }
            } else if tok == "%%PAR%%" {
                if !prev_was_par {
                    out.push_str(r#"<span style="display:block; height:0.55rem"></span>"#);
                    prev_was_par = true;
                }
            } else if tok == "%%BR%%" {
                prev_was_par = false;
                out.push_str("<br>");
            } else if let Some(bname) = tok.strip_prefix("%%BADGE:").and_then(|s| s.strip_suffix("%%")) {
                prev_was_par = false;
                if let Some(bh) = badge_html(bname) {
                    out.push_str(&bh);
                }
            } else {
                prev_was_par = false;
                let escaped = french_spacing(&esc(tok));
                out.push_str(&process_text_macros(&escaped));
            }
        }
    };

    for seg in &segments {
        let stype = seg.get("type").and_then(Value::as_str).unwrap_or("");
        match stype {
            "text" | "display-error" => {
                text_buf.push_str(seg.get("raw").and_then(Value::as_str).unwrap_or(""));
            }
            "inline" => {
                flush_text(&mut text_buf, &mut out, &mut stack);
                let raw_inline = seg
                    .get("inner")
                    .and_then(Value::as_str)
                    .unwrap_or_else(|| {
                        seg.get("raw")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .trim_matches('$')
                    });
                let inspected = math_engine::structure::inspect_display_formula(raw_inline);
                let is_boxed = inspected.get("isBoxed").and_then(Value::as_bool).unwrap_or(false);
                if is_boxed {
                    let inner_b = inspected.get("inner").and_then(Value::as_str).unwrap_or(raw_inline);
                    out.push_str(r#"<span class="math-inline-node math-inline-rendered math-boxed-pill">"#);
                    out.push_str(&tex_slot(&format!(r"\displaystyle {inner_b}"), false));
                    out.push_str("</span>");
                } else {
                    out.push_str(if inline_math_is_short(raw_inline) {
                        r#"<span class="math-inline-node math-inline-rendered math-nowrap">"#
                    } else {
                        r#"<span class="math-inline-node math-inline-rendered">"#
                    });
                    out.push_str(&tex_slot(raw_inline, false));
                    out.push_str("</span>");
                }
            }
            "display" => {
                flush_text(&mut text_buf, &mut out, &mut stack);
                let inner_tex = seg.get("inner").and_then(Value::as_str).unwrap_or("").trim();
                if let Some(tkz_html) = try_render_tkztab(inner_tex) {
                    out.push_str(&format!(
                        r#"<div class="math-display-shell math-display-shell--tkz"><div class="math-display-node math-display-rendered">{tkz_html}</div></div>"#
                    ));
                } else if let Some(art_html) = try_render_art_table(inner_tex) {
                    out.push_str(&format!(
                        r#"<div class="math-display-shell math-display-shell--table"><div class="math-display-node math-display-rendered">{art_html}</div></div>"#
                    ));
                } else {
                    let inspected = math_engine::structure::inspect_display_formula(inner_tex);
                    let is_boxed = inspected.get("isBoxed").and_then(Value::as_bool).unwrap_or(false);
                    let is_wide = inspected["metrics"]["isWide"].as_bool().unwrap_or(false);
                    let inner_clean = inspected.get("inner").and_then(Value::as_str).unwrap_or(inner_tex);
                    let wide_attr = if is_wide { r#" data-wide="1""# } else { "" };
                    if is_boxed {
                        out.push_str(&format!(
                            r#"<div class="math-display-shell math-display-shell--boxed"><div class="math-display-node math-display-rendered result-box is-boxed-formula"{wide_attr}>{}</div></div>"#,
                            tex_slot(&format!(r"\def\arraystretch{{1.2}} \displaystyle {inner_clean}"), true)
                        ));
                    } else {
                        out.push_str(&format!(
                            r#"<div class="math-display-shell"><div class="math-display-node math-display-rendered"{wide_attr}>{}</div></div>"#,
                            tex_slot(&format!(r"\def\arraystretch{{1.2}} {inner_clean}"), true)
                        ));
                    }
                }
            }
            "environment" => {
                flush_text(&mut text_buf, &mut out, &mut stack);
                let env_name = seg.get("env").and_then(Value::as_str).unwrap_or("").trim();
                let start_offset = if !used_list_start { list_start } else { 0 };
                if env_name == "itemize" || env_name == "enumerate" {
                    used_list_start = true;
                }
                out.push_str(&render_environment(seg, start_offset, list_depth));
            }
            "image" => {
                flush_text(&mut text_buf, &mut out, &mut stack);
                let src = seg.get("src").and_then(Value::as_str).unwrap_or("");
                if let Some(figure) = figure_du_texte(src, seg.get("raw").and_then(Value::as_str).unwrap_or("")) {
                    out.push_str(&figure);
                    continue;
                }
                out.push_str(&format!(
                    r#"<figure class="math-figure"><img src="{}" alt="" loading="lazy" onerror="this.style.display='none'"></figure>"#,
                    esc_attr(src)
                ));
            }
            _ => {
                text_buf.push_str(seg.get("raw").and_then(Value::as_str).unwrap_or(""));
            }
        }
    }
    flush_text(&mut text_buf, &mut out, &mut stack);

    while let Some((_, tag)) = stack.pop() {
        out.push_str(&format!("</{tag}>"));
    }
    out.push_str(&format!("</{root_tag}>"));
    out
}

pub fn render_structured_solution(correction_latex: &str) -> String {
    let steps = math_engine::structure::split_solution_steps(correction_latex);
    let mut out = String::new();
    for step in steps {
        match math_engine::structure::etape_title(&step) {
            Some((title, _)) => out.push_str(&format!(
                r#"<div class="step app-step" data-title="{}">{}</div>"#,
                crate::html::esc(title),
                render_math(&step)
            )),
            None => out.push_str(&format!(r#"<div class="step app-step">{}</div>"#, render_math(&step))),
        }
    }
    out
}

/* ── Media Rendering (port of media.js) ──────────────────────────────────── */

/// Expose all 209 KaTeX macros from `math_engine` for `wasm-host.js`.
pub fn katex_macros_json() -> Value {
    let mut map = serde_json::Map::new();
    for (k, v) in math_engine::macros::MACROS {
        map.insert((*k).to_string(), json!(*v));
    }
    Value::Object(map)
}

#[cfg(test)]
mod typo_tests {
    #[test]
    fn short_inline_math_is_unbreakable_and_french_spacing() {
        assert!(super::tex_visual_len(r"(\forall x \in ]0;+\infty[)") <= super::NOWRAP_MAX_ATOMS);
        assert!(super::tex_visual_len(r"(\forall x \in ]0;+\infty[)\ f(x) - x = -\frac{x g(x)}{x - \ln x}") > super::NOWRAP_MAX_ATOMS);
        let html = super::render_math(r"Soit $g$ définie sur $]0;+\infty[$ par :");
        assert!(html.contains("math-nowrap"), "{html}");
        assert!(html.contains("par\u{202f}:"), "{html}");
        assert_eq!(super::french_spacing("« oui » ; non ?"), "«\u{202f}oui\u{202f}»\u{202f}; non\u{202f}?");
        assert_eq!(super::french_spacing("a&amp;b"), "a&amp;b");
    }
}

#[cfg(test)]
mod cases_spacing_tests {
    use super::coller_signe_intervalle;
    use super::space_stacked_cases;

    #[test]
    fn le_signe_colle_au_crochet_ouvrant() {
        for (de, vers) in [
            (r"]-\infty\,;2[", r"]{-}\infty\,;2["),
            (r"x\in]-\pi;\pi]", r"x\in]{-}\pi;\pi]"),
            (r"]-\infty;-1]\cup[1;+\infty[", r"]{-}\infty;-1]\cup[1;+\infty["),
            (r"[0;1[\cup]+1;2]", r"[0;1[\cup]{+}1;2]"),
        ] {
            assert_eq!(coller_signe_intervalle(de), vers);
            assert_eq!(coller_signe_intervalle(vers), vers, "deux passages donnent le même texte");
        }
        for fixe in [r"\left]-\infty\,;2\right[", r"[F(x)]-[G(x)]", r"[f(b)]-2", r"[0;3]-\{1;2\}", r"u[1]-x;y[2]=1", r"\left[x\right]-1;[2]"] {
            assert_eq!(coller_signe_intervalle(fixe), fixe);
        }
    }

    #[test]
    fn stacked_fractions_in_cases_get_row_spacing() {
        let tex = r"f(x)=\begin{cases} \dfrac{a}{b} & \text{si } x<1 \\ \dfrac{c}{\sqrt{d}+1} & \text{si } x\geq1 \end{cases}";
        let out = space_stacked_cases(tex);
        assert_eq!(out.matches(r"\\[0.5em]").count(), 1, "{out}");
        assert!(out.ends_with(r"\end{cases}"), "{out}");
        // Idempotent : un espacement déjà écrit est respecté.
        assert_eq!(space_stacked_cases(&out), out);
    }

    #[test]
    fn plain_cases_and_nested_rows_are_untouched() {
        let small = r"\begin{cases} x+y=1 \\ \frac12 x=3 \end{cases}";
        assert_eq!(space_stacked_cases(small), small, "text-style fractions stay tight");
        let nested = r"\begin{cases} \dfrac{1}{2} & \text{si } \begin{aligned} a \\ b \end{aligned} \\ 0 & \text{sinon} \end{cases}";
        let out = space_stacked_cases(nested);
        assert_eq!(out.matches(r"\\[0.5em]").count(), 1, "only the top-level row break: {out}");
        assert!(out.contains(r"a \\ b"), "{out}");
        let with_gap = r"\begin{cases} \dfrac{1}{2} \\[4pt] 0 \end{cases}";
        assert_eq!(space_stacked_cases(with_gap), with_gap);
        let accents = r"g(x)=\begin{cases} \dfrac{é}{2} \\ 1 \end{cases} \text{fin é}";
        assert!(space_stacked_cases(accents).contains(r"\\[0.5em]"));
    }
}
