//! Tableaux de signes, de variations et de valeurs, en HTML.

use super::*;

pub(super) fn to_display_tex(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            let mut end = i + 1;
            while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
                end += 1;
            }
            match &s[i + 1..end] {
                "plus" => { out.push('+'); i = end; continue; }
                "moins" => { out.push('-'); i = end; continue; }
                "zero" => { out.push('0'); i = end; continue; }
                _ => {}
            }
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out.trim().to_string()
}

pub(super) fn tkz_arrow_y(levels: u64, pos: &str) -> u32 {
    match (levels, pos) {
        (3, "top") => 18,
        (3, "bot") => 82,
        (3, _) => 50,
        (_, "top") => 24,
        (_, "bot") => 76,
        _ => 50,
    }
}

pub(super) fn render_tkz_arrow(from: &str, to: &str, levels: u64) -> String {
    let seq = TKZ_SEQ.fetch_add(1, Ordering::Relaxed);
    let id = format!("tkz-tip-{seq}");
    let y1 = tkz_arrow_y(levels, from);
    let y2 = tkz_arrow_y(levels, to);
    format!(
        r#"<svg class="tkz-arrow" aria-hidden="true" focusable="false"><defs><marker id="{id}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" markerUnits="userSpaceOnUse" orient="auto"><path d="M0,0.6 L10,5 L0,9.4 L2.6,5 Z" class="tkz-arrow-tip"/></marker></defs><line x1="9%" x2="91%" y1="{y1}%" y2="{y2}%" class="tkz-arrow-line" marker-end="url(#{id})"/></svg>"#
    )
}

pub(super) fn render_tkz_stack(side: &Value, levels: u64, align: &str) -> String {
    let slots: &[&str] = if levels == 3 { &["top", "mid", "bot"] } else { &["top", "bot"] };
    let tex = side.get("tex").and_then(Value::as_str).unwrap_or("");
    let lv = side.get("level").and_then(Value::as_str).unwrap_or("");
    let mut out = format!(r#"<div class="tkz-stack tkz-stack--{align}">"#);
    for slot in slots {
        out.push_str(&format!(r#"<div class="tkz-slot tkz-slot--{slot}">"#));
        if !tex.is_empty() && lv == *slot {
            out.push_str(&tex_slot(&to_display_tex(tex), false));
        }
        out.push_str("</div>");
    }
    out.push_str("</div>");
    out
}

pub fn try_render_tkztab(tex: &str) -> Option<String> {
    let model = math_engine::tkztab::parse_tkztab(tex)?;
    let rows = model.get("rows")?.as_array()?;
    let has_var = rows.iter().any(|r| r.get("type").and_then(Value::as_str) == Some("var"));
    let aria = if has_var { "Tableau de variations" } else { "Tableau de signes" };

    let mut out = format!(
        r#"<div class="tkz-tab-scroll"><table class="tkz-tab" aria-label="{aria}"><tbody>"#
    );

    // X row
    out.push_str(r#"<tr class="tkz-row tkz-row--x"><th class="tkz-label" scope="row">"#);
    if let Some(xl) = model.get("xLabel").and_then(Value::as_str).filter(|s| !s.is_empty()) {
        out.push_str(&tex_slot(&to_display_tex(xl), false));
    }
    out.push_str("</th>");
    let x_vals = model.get("xValues").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let xn = x_vals.len();
    for (i, v) in x_vals.iter().enumerate() {
        let mut cls = String::from("tkz-b");
        if i == 0 { cls.push_str(" tkz-b--first"); }
        if i + 1 == xn { cls.push_str(" tkz-b--last"); }
        out.push_str(&format!(r#"<td class="{cls}">"#));
        out.push_str(&tex_slot(&to_display_tex(v.as_str().unwrap_or("")), false));
        out.push_str("</td>");
        if i + 1 < xn {
            out.push_str(r#"<td class="tkz-i"></td>"#);
        }
    }
    out.push_str("</tr>");

    // Body rows
    for row in rows {
        let rtype = row.get("type").and_then(Value::as_str).unwrap_or("");
        let label = row.get("label").and_then(Value::as_str).unwrap_or("");
        if rtype == "var" {
            let levels = row.get("levels").and_then(Value::as_u64).unwrap_or(2);
            let nodes = row.get("nodes").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
            let arrows = row.get("arrows").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
            let n = nodes.len();
            out.push_str(&format!(r#"<tr class="tkz-row tkz-row--var tkz-row--lv{levels}"><th class="tkz-label" scope="row">"#));
            if !label.is_empty() {
                out.push_str(&tex_slot(&to_display_tex(label), false));
            }
            out.push_str("</th>");
            for (i, node) in nodes.iter().enumerate() {
                let mut cls = String::from("tkz-b");
                if i == 0 { cls.push_str(" tkz-b--first"); }
                if i + 1 == n { cls.push_str(" tkz-b--last"); }
                let forbidden = node.get("forbidden").and_then(Value::as_bool).unwrap_or(false);
                out.push_str(&format!(r#"<td class="{cls}"><div class="tkz-var-b{}">"#, if forbidden { " tkz-var-b--forbidden" } else { "" }));
                if forbidden {
                    if i > 0 {
                        out.push_str(&render_tkz_stack(&node["left"], levels, "right"));
                    }
                    out.push_str(r#"<div class="tkz-dbar"></div>"#);
                    if i + 1 < n {
                        out.push_str(&render_tkz_stack(&node["right"], levels, "left"));
                    }
                } else {
                    out.push_str(&render_tkz_stack(&node["left"], levels, "center"));
                }
                out.push_str("</div></td>");
                if i + 1 < n {
                    out.push_str(r#"<td class="tkz-i"><div class="tkz-var-i">"#);
                    let dir = arrows.get(i).and_then(Value::as_str).unwrap_or("");
                    if !dir.is_empty() {
                        let from = node["right"]["level"].as_str().unwrap_or("mid");
                        let to = nodes[i + 1]["left"]["level"].as_str().unwrap_or("mid");
                        out.push_str(&render_tkz_arrow(from, to, levels));
                    }
                    out.push_str("</div></td>");
                }
            }
            out.push_str("</tr>");
        } else {
            let marks = row.get("marks").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
            let intervals = row.get("intervals").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
            let interval_signs = row.get("intervalSigns").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
            let n = marks.len();
            out.push_str(r#"<tr class="tkz-row tkz-row--sign"><th class="tkz-label" scope="row">"#);
            if !label.is_empty() {
                out.push_str(&tex_slot(&to_display_tex(label), false));
            }
            out.push_str("</th>");
            for (i, mark) in marks.iter().enumerate() {
                let kind = mark.get("kind").and_then(Value::as_str).unwrap_or("empty");
                let mut cls = format!("tkz-b tkz-mark--{kind}");
                if i == 0 { cls.push_str(" tkz-b--first"); }
                if i + 1 == n { cls.push_str(" tkz-b--last"); }
                out.push_str(&format!(r#"<td class="{cls}">"#));
                if kind == "zero" {
                    out.push_str(r#"<span class="tkz-zero">"#);
                    out.push_str(&tex_slot(&to_display_tex(mark.get("tex").and_then(Value::as_str).unwrap_or("0")), false));
                    out.push_str("</span>");
                } else if kind == "text" {
                    out.push_str(&tex_slot(&to_display_tex(mark.get("tex").and_then(Value::as_str).unwrap_or("")), false));
                }
                out.push_str("</td>");
                if i + 1 < n {
                    let content = intervals.get(i).and_then(Value::as_str).unwrap_or("");
                    let is_sign = interval_signs.get(i).and_then(Value::as_bool).unwrap_or(false);
                    out.push_str(&format!(r#"<td class="tkz-i{}">"#, if is_sign && !content.is_empty() { " tkz-i--sign" } else { "" }));
                    if !content.is_empty() {
                        out.push_str(&tex_slot(&to_display_tex(content), false));
                    }
                    out.push_str("</td>");
                }
            }
            out.push_str("</tr>");
        }
    }

    out.push_str("</tbody></table></div>");
    Some(out)
}

pub fn try_render_art_table(tex: &str) -> Option<String> {
    let parsed = math_engine::preprocess::parse_art_table(tex)?;
    let aligns: Vec<&str> = parsed
        .get("aligns")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|v| v.as_str().unwrap_or("c")).collect())
        .unwrap_or_default();
    let rule_list = |key: &str| -> Vec<u64> {
        parsed
            .get(key)
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|v| v.as_u64().unwrap_or(0).min(2)).collect())
            .unwrap_or_default()
    };
    let vrules = rule_list("vrules");
    let hrules = rule_list("hrules");
    let has_header = parsed.get("hasHeader").and_then(Value::as_bool).unwrap_or(false);
    let rows = parsed.get("rows")?.as_array()?;
    let ncols = aligns.len().max(rows.iter().filter_map(Value::as_array).map(Vec::len).max().unwrap_or(0));
    let nrows = rows.len();

    // Composition fidèle à LaTeX : un filet exactement où la source en pose un
    // (`|` du préambule, `\hline`, doublés compris), cellules en style texte
    // (aucun \displaystyle imposé), interligne réglé par \arraystretch.
    let style = parsed
        .get("stretch")
        .and_then(Value::as_f64)
        .map(|v| format!(r#" style="--art-stretch:{v:.2}""#))
        .unwrap_or_default();
    let mut out = format!(r#"<div class="art-table-scroll"><div class="art-table-frame"{style}><table class="art-table">"#);
    let row_html = |r: usize, tag: &str, cells: &[Value]| -> String {
        let mut cls: Vec<String> = Vec::new();
        if let Some(&h) = hrules.get(r)
            && h > 0 {
                cls.push(format!("ht{h}"));
            }
        if r + 1 == nrows
            && let Some(&h) = hrules.get(nrows)
                && h > 0 {
                    cls.push(format!("hb{h}"));
                }
        let mut html = if cls.is_empty() { "<tr>".to_string() } else { format!(r#"<tr class="{}">"#, cls.join(" ")) };
        for ci in 0..ncols {
            let cell = cells.get(ci).and_then(Value::as_str).unwrap_or("").trim();
            let mut c_cls = vec![format!("align-{}", aligns.get(ci).copied().unwrap_or("c"))];
            if ci == 0
                && let Some(&v) = vrules.first()
                    && v > 0 {
                        c_cls.push(format!("vl{v}"));
                    }
            if let Some(&v) = vrules.get(ci + 1)
                && v > 0 {
                    c_cls.push(format!("vr{v}"));
                }
            let scope = if tag == "th" { r#" scope="col""# } else { "" };
            let inner = if cell.is_empty() { String::new() } else { tex_slot(cell, false) };
            html.push_str(&format!(r#"<{tag} class="{}"{scope}>{inner}</{tag}>"#, c_cls.join(" ")));
        }
        html.push_str("</tr>");
        html
    };

    let empty: Vec<Value> = Vec::new();
    if has_header && !rows.is_empty() {
        out.push_str("<thead>");
        out.push_str(&row_html(0, "th", rows[0].as_array().unwrap_or(&empty)));
        out.push_str("</thead>");
    }
    out.push_str("<tbody>");
    for (r, row) in rows.iter().enumerate().skip(if has_header { 1 } else { 0 }) {
        out.push_str(&row_html(r, "td", row.as_array().unwrap_or(&empty)));
    }
    out.push_str("</tbody></table></div></div>");
    Some(out)
}
