//! `math_engine::tkztab` — parseur complet de tableaux de signes et de variations
//! LaTeX (`\begin{array}...\end{array}`) pour le rendu SVG/DOM natif `tkz-tab`.

use serde_json::{json, Value};
use std::collections::BTreeSet;

mod cellules;
mod variations;
pub use cellules::*;
use variations::*;

struct RawRow {
    hline_before: bool,
    label: String,
    cells: Vec<String>,
}

fn strip_leading_rule(s: &str) -> Option<&str> {
    let trimmed = s.trim_start();
    if let Some(rest) = trimmed.strip_prefix("\\hline")
        && !rest.as_bytes().first().copied().map(is_ascii_alpha).unwrap_or(false) {
            return Some(rest);
        }
    if let Some(rest) = trimmed.strip_prefix("\\hdashline")
        && !rest.as_bytes().first().copied().map(is_ascii_alpha).unwrap_or(false) {
            return Some(rest);
        }
    if let Some(rest) = trimmed.strip_prefix("\\cline{")
        && let Some(close) = rest.find('}') {
            return Some(&rest[close + 1..]);
        }
    None
}

fn read_rows(body: &str) -> Vec<RawRow> {
    let mut out = Vec::new();
    let mut pending_hline = false;
    for chunk in split_rows(body) {
        let mut rest = chunk;
        let mut hline = pending_hline;
        while let Some(next) = strip_leading_rule(rest) {
            hline = true;
            rest = next;
        }
        if rest.trim().is_empty() {
            pending_hline = hline;
            continue;
        }
        pending_hline = false;
        let cleaned: Vec<String> = split_cells(rest).into_iter().map(clean_cell).collect();
        let label = cleaned.first().cloned().unwrap_or_default();
        let cells = if cleaned.len() > 1 { cleaned[1..].to_vec() } else { Vec::new() };
        out.push(RawRow { hline_before: hline, label, cells });
    }
    out
}

fn extract_array_body(tex: &str) -> Option<&str> {
    let mut s = tex.trim();
    loop {
        s = s.trim_start();
        if let Some(rest) = s.strip_prefix("\\def\\arraystretch") {
            let rest = rest.trim_start();
            let after = skip_brace_group(rest, 0)?;
            s = &rest[after..];
            continue;
        }
        if let Some(rest) = s.strip_prefix("\\renewcommand") {
            let mut cur = rest.trim_start();
            if let Some(r) = cur.strip_prefix("{\\arraystretch}") {
                cur = r.trim_start();
            } else {
                let r = cur.strip_prefix("\\arraystretch")?;
                cur = r.trim_start();
            }
            let after = skip_brace_group(cur, 0)?;
            s = &cur[after..];
            continue;
        }
        break;
    }
    let after_begin = s.strip_prefix("\\begin{array}")?;
    let spec_end = skip_brace_group(after_begin, 0)?;
    let rest = &after_begin[spec_end..];
    let body = rest.trim_end().strip_suffix("\\end{array}")?;
    Some(body)
}

fn join_str(a: &str, b: &str) -> String {
    if !a.is_empty() && !b.is_empty() {
        format!("{a} {b}")
    } else if !a.is_empty() {
        a.to_string()
    } else {
        b.to_string()
    }
}

struct ProjectedRow {
    label: String,
    bnd: Vec<String>,
    itv: Vec<String>,
}

fn project(row: &RawRow, value_cols: &[usize]) -> ProjectedRow {
    let n = value_cols.len();
    let mut bnd = vec![String::new(); n];
    let mut itv = vec![String::new(); n.saturating_sub(1)];
    for (c, cell) in row.cells.iter().enumerate() {
        if cell.is_empty() {
            continue;
        }
        if c <= value_cols[0] {
            bnd[0] = join_str(&bnd[0], cell);
            continue;
        }
        if c >= value_cols[n - 1] {
            bnd[n - 1] = join_str(&bnd[n - 1], cell);
            continue;
        }
        let mut placed = false;
        for i in 0..(n - 1) {
            if c == value_cols[i] {
                bnd[i] = join_str(&bnd[i], cell);
                placed = true;
                break;
            }
            if c > value_cols[i] && c < value_cols[i + 1] {
                itv[i] = join_str(&itv[i], cell);
                placed = true;
                break;
            }
        }
        if !placed {
            bnd[n - 1] = join_str(&bnd[n - 1], cell);
        }
    }
    ProjectedRow {
        label: row.label.clone(),
        bnd,
        itv,
    }
}

fn is_mark_like(s: &str) -> bool {
    s.is_empty() || is_dbar_only(s) || is_bar(s) || is_zero(s)
}

fn mark_of(s: &str) -> Value {
    if s.is_empty() {
        return json!({ "kind": "none" });
    }
    if is_dbar_only(s) {
        return json!({ "kind": "dbar" });
    }
    if is_bar(s) {
        return json!({ "kind": "bar" });
    }
    if is_zero(s) {
        let (_, blank) = unwrap_blank(s);
        let tex = if blank { replace_zero_cmd(s) } else { "0".to_string() };
        return json!({ "kind": "zero", "tex": tex });
    }
    json!({ "kind": "text", "tex": s })
}

fn build_sign_row(p: &ProjectedRow) -> (Value, bool, Vec<usize>) {
    let mut bnd = p.bnd.clone();
    let mut itv = p.itv.clone();
    let n = bnd.len();

    let all_intervals_empty = itv.iter().all(|s| s.is_empty());
    if all_intervals_empty && bnd.iter().any(|s| !is_mark_like(s)) {
        for i in 0..n {
            if is_mark_like(&bnd[i]) {
                continue;
            }
            let target = if i + 1 < n { i } else { i.saturating_sub(1) };
            if target < itv.len() && itv[target].is_empty() {
                itv[target] = std::mem::take(&mut bnd[i]);
            }
        }
    }

    if n > 1 && !is_mark_like(&bnd[0]) && itv[0].is_empty() {
        itv[0] = std::mem::take(&mut bnd[0]);
    }
    if n > 1 && !is_mark_like(&bnd[n - 1]) && itv[n - 2].is_empty() {
        itv[n - 2] = std::mem::take(&mut bnd[n - 1]);
    }

    for i in 0..n {
        if sign_of(&bnd[i]).is_none() {
            continue;
        }
        if i + 1 < n && itv[i].is_empty() {
            itv[i] = std::mem::take(&mut bnd[i]);
        } else if i > 0 && itv[i - 1].is_empty() {
            itv[i - 1] = std::mem::take(&mut bnd[i]);
        } else if i > 0 && i + 1 < n && !itv[i - 1].is_empty() && !itv[i].is_empty() {
            bnd[i].clear();
        }
    }

    let mut forbidden = Vec::new();
    let marks: Vec<Value> = bnd
        .iter()
        .enumerate()
        .map(|(i, cell)| {
            let m = mark_of(cell);
            let kind = m.get("kind").and_then(Value::as_str).unwrap_or("none");
            if kind == "dbar" {
                forbidden.push(i);
            }
            if kind == "none" && i > 0 && i + 1 < n {
                json!({ "kind": "bar" })
            } else {
                m
            }
        })
        .collect();

    let interval_signs: Vec<bool> = itv.iter().map(|s| sign_of(s).is_some()).collect();
    let has_sign = interval_signs.iter().any(|&b| b);
    let row = json!({
        "type": "sign",
        "label": p.label,
        "marks": marks,
        "intervals": itv,
        "intervalSigns": interval_signs,
    });
    (row, has_sign, forbidden)
}

fn group_has_arrow(rows: &[&RawRow]) -> bool {
    rows.iter().any(|r| r.cells.iter().any(|c| arrow_of(c).is_some()))
}

/// Reconnaît un tableau de signes/variations ; renvoie `None` sinon (→ KaTeX).
pub fn parse_tkztab(tex: &str) -> Option<Value> {
    let body = extract_array_body(tex)?;
    if body.contains("\\begin{array}") {
        return None;
    }

    let rows = read_rows(body);
    if rows.len() < 2 {
        return None;
    }

    let x_row = &rows[0];
    let value_cols: Vec<usize> = x_row
        .cells
        .iter()
        .enumerate()
        .filter_map(|(idx, c)| if !c.is_empty() { Some(idx) } else { None })
        .collect();
    if value_cols.len() < 2 {
        return None;
    }

    let has_interval_columns = value_cols
        .windows(2)
        .any(|w| w[1].saturating_sub(w[0]) > 1);
    let body_refs: Vec<&RawRow> = rows[1..].iter().collect();
    let body_has_arrow = group_has_arrow(&body_refs);
    if !has_interval_columns && !body_has_arrow {
        return None;
    }
    if x_row.cells.iter().any(|c| arrow_of(c).is_some() || sign_of(c).is_some()) {
        return None;
    }

    // Regroupement des lignes de variations sans \hline
    let mut groups: Vec<Vec<&RawRow>> = Vec::new();
    for row in &rows[1..] {
        let mut pushed_to_current = false;
        if let Some(current) = groups.last_mut()
            && !row.hline_before {
                let labelled = current.iter().filter(|r| !r.label.is_empty()).count()
                    + usize::from(!row.label.is_empty());
                let current_is_sign = current.len() == 1
                    && !current[0].label.is_empty()
                    && !group_has_arrow(current)
                    && current[0].cells.iter().any(|c| sign_of(c).is_some());
                let row_is_sign = !row.label.is_empty()
                    && row.cells.iter().any(|c| sign_of(c).is_some())
                    && !group_has_arrow(&[row]);
                if labelled <= 1 && !current_is_sign && !row_is_sign {
                    current.push(row);
                    pushed_to_current = true;
                }
            }
        if !pushed_to_current {
            groups.push(vec![row]);
        }
    }

    let mut final_groups: Vec<Vec<&RawRow>> = Vec::new();
    for g in groups {
        if g.len() > 1 && !group_has_arrow(&g) {
            for r in g {
                final_groups.push(vec![r]);
            }
        } else {
            final_groups.push(g);
        }
    }

    let x_values: Vec<String> = value_cols.iter().map(|&c| x_row.cells[c].clone()).collect();
    let mut model_rows: Vec<Value> = Vec::new();
    let mut saw_signal = false;
    let mut forbidden_cols: BTreeSet<usize> = BTreeSet::new();

    for g in final_groups {
        let projected: Vec<ProjectedRow> = g.iter().map(|r| project(r, &value_cols)).collect();
        if group_has_arrow(&g) {
            saw_signal = true;
            model_rows.push(build_var_row(&projected, &forbidden_cols));
        } else {
            let (row_val, has_sign, forb) = build_sign_row(&projected[0]);
            if has_sign {
                saw_signal = true;
            }
            for idx in forb {
                forbidden_cols.insert(idx);
            }
            model_rows.push(row_val);
        }
    }

    if !saw_signal {
        return None;
    }

    Some(json!({
        "xLabel": x_row.label,
        "xValues": x_values,
        "rows": model_rows,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sign_and_variation_table() {
        let tex = r"\begin{array}{c|ccccc}
x & -\infty & & 0 & & +\infty \\ \hline
f'(x) & & + & 0 & - & \\ \hline
f(x) & -\infty & \nearrow & 1 & \searrow & -\infty
\end{array}";
        let model = parse_tkztab(tex).expect("should parse tkz-tab");
        assert_eq!(model["xLabel"], "x");
        assert_eq!(model["xValues"].as_array().unwrap().len(), 3);
        assert_eq!(model["rows"][0]["type"], "sign");
        assert_eq!(model["rows"][0]["marks"][1]["kind"], "zero");
        assert_eq!(model["rows"][0]["intervals"][0], "+");
        assert_eq!(model["rows"][1]["type"], "var");
        assert_eq!(model["rows"][1]["arrows"][0], "up");
        assert_eq!(model["rows"][1]["arrows"][1], "down");
    }

    #[test]
    fn rejects_plain_matrix_array() {
        let tex = r"\begin{array}{cc} 1 & 2 \\ 3 & 4 \end{array}";
        assert!(parse_tkztab(tex).is_none());
    }
}
