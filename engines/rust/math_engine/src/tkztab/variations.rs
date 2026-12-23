//! Ligne de variations : valeurs, flèches, zones interdites.

use super::*;

pub(super) fn row_level_of(r: usize, k: usize) -> Option<&'static str> {
    if k <= 1 {
        None
    } else if r == 0 {
        Some("top")
    } else if r == k - 1 {
        Some("bot")
    } else {
        Some("mid")
    }
}

pub(super) fn extract_row_arrows_in_order(bnd_row: &[String], itv_row: &[String]) -> Vec<&'static str> {
    let mut out = Vec::new();
    for i in 0..bnd_row.len() {
        for (dir, _, _) in find_all_arrows(&bnd_row[i]) {
            out.push(dir);
        }
        if i < itv_row.len() {
            for (dir, _, _) in find_all_arrows(&itv_row[i]) {
                out.push(dir);
            }
        }
    }
    out
}

pub(super) struct NodeEntry {
    pub(super) side: &'static str,
    pub(super) tex: String,
    pub(super) row_level: Option<&'static str>,
}

pub(super) fn build_var_row(group: &[ProjectedRow], forbidden_cols: &BTreeSet<usize>) -> Value {
    let n = group[0].bnd.len();
    let k = group.len();
    let mut arrows: Vec<Option<&'static str>> = vec![None; n.saturating_sub(1)];
    let mut bnds: Vec<Vec<String>> = group.iter().map(|p| p.bnd.clone()).collect();

    // 1. flèches dans les intervalles
    for p in group {
        for (i, s) in p.itv.iter().enumerate() {
            if arrows[i].is_none()
                && let Some(a) = arrow_of(s) {
                    arrows[i] = Some(a);
                }
        }
    }

    // 2. doubles barres accolées à une flèche aux bords extérieurs
    if n > 2 {
        for row in &mut bnds {
            for edge in [0usize, n - 1] {
                let s = row[edge].clone();
                if !s.is_empty() && has_dbar(&s) && arrow_of(&s).is_some() {
                    row[edge] = trim_edge_spaces(&strip_dbars(&s, " "));
                    let nb = if edge == 0 { 1 } else { n - 2 };
                    if !has_dbar(&row[nb]) {
                        row[nb] = join_str(&row[nb], "||");
                    }
                }
            }
        }
    }

    // 3. ligne portant n-1 flèches décalées
    if n > 1 {
        for (r, row) in bnds.iter_mut().enumerate() {
            if !row.iter().any(|c| arrow_of(c).is_some()) {
                continue;
            }
            let seq = extract_row_arrows_in_order(row, &group[r].itv);
            if seq.len() == n - 1 {
                for (idx, a) in seq.into_iter().enumerate() {
                    if arrows[idx].is_none() {
                        arrows[idx] = Some(a);
                    }
                }
                for cell in row.iter_mut() {
                    *cell = strip_arrows(cell);
                }
            }
        }
    }

    // 4. valeurs non-flèches et doubles barres posées dans les intervalles -> borne voisine
    for (r, p) in group.iter().enumerate() {
        for (col, s) in p.itv.iter().enumerate() {
            let rem = strip_arrows(s);
            if rem.is_empty() {
                continue;
            }
            let has_group_val = |c: usize| bnds.iter().any(|row| !strip_arrows(&row[c]).is_empty());
            if is_dbar_only(&rem) {
                let target = if col > 0 { col } else { col + 1 };
                bnds[r][target] = join_str(&bnds[r][target], &rem);
            } else if has_dbar(&bnds[r][col]) {
                bnds[r][col] = join_str(&bnds[r][col], &rem);
            } else if col + 1 < n
                && bnds[r][col + 1].is_empty()
                && !(has_group_val(col + 1) && !has_group_val(col))
            {
                bnds[r][col + 1] = rem;
            } else {
                bnds[r][col] = join_str(&bnds[r][col], &rem);
            }
        }
    }

    // 5. flèches égarées sur une valeur de x -> intervalle voisin
    for row in &mut bnds {
        for i in 0..n {
            let s = row[i].clone();
            if arrow_of(&s).is_none() {
                continue;
            }
            for (a, start, end) in find_all_arrows(&s) {
                let has_before = !strip_arrows(&s[..start]).is_empty();
                let has_after = !strip_arrows(&s[end..]).is_empty();
                let mut target: isize = if has_before && !has_after {
                    i as isize
                } else if !has_before && has_after {
                    (i as isize) - 1
                } else if i + 1 < n && arrows[i].is_none() {
                    i as isize
                } else {
                    (i as isize) - 1
                };
                if target < 0 {
                    target = 0;
                }
                if target > (n as isize) - 2 {
                    target = (n as isize) - 2;
                }
                if target >= 0 && (target as usize) < arrows.len() && arrows[target as usize].is_none() {
                    arrows[target as usize] = Some(a);
                }
            }
            row[i] = strip_arrows(&s);
        }
    }

    // 6. nœuds
    let mut uses_mid = false;
    let mut nodes: Vec<Value> = Vec::with_capacity(n);
    for i in 0..n {
        let mut entries: Vec<NodeEntry> = Vec::new();
        let mut forbidden = false;
        for (r, row) in bnds.iter().enumerate() {
            let s = &row[i];
            if s.is_empty() {
                continue;
            }
            let row_level = row_level_of(r, k);
            if let Some((idx, len)) = find_first_dbar(s) {
                forbidden = true;
                let left = trim_edge_spaces(&strip_dbars(&s[..idx], ""));
                let right = trim_edge_spaces(&strip_dbars(&s[idx + len..], ""));
                if !left.is_empty() {
                    entries.push(NodeEntry { side: "left", tex: left, row_level });
                }
                if !right.is_empty() {
                    entries.push(NodeEntry { side: "right", tex: right, row_level });
                }
            } else {
                entries.push(NodeEntry { side: "any", tex: s.clone(), row_level });
            }
        }

        if !forbidden && entries.is_empty() && i > 0 && i + 1 < n && forbidden_cols.contains(&i) {
            forbidden = true;
        }

        let la = if i > 0 { arrows[i - 1] } else { None };
        let ra = if i + 1 < n { arrows[i] } else { None };
        let from_left = match la {
            Some("up") => Some("top"),
            Some("down") => Some("bot"),
            Some("flat") => Some("mid"),
            _ => None,
        };
        let from_right = match ra {
            Some("up") => Some("bot"),
            Some("down") => Some("top"),
            Some("flat") => Some("mid"),
            _ => None,
        };
        let first_row_level = entries.iter().find_map(|e| e.row_level);

        if forbidden {
            let left_level = from_left
                .or_else(|| entries.iter().find(|e| e.side != "right").and_then(|e| e.row_level))
                .unwrap_or("mid");
            let right_level = from_right
                .or_else(|| entries.iter().find(|e| e.side != "left").and_then(|e| e.row_level))
                .unwrap_or("mid");
            let mut left_tex = String::new();
            let mut right_tex = String::new();
            for e in &entries {
                if e.side == "left" {
                    left_tex = join_str(&left_tex, &e.tex);
                } else if e.side == "right" {
                    right_tex = join_str(&right_tex, &e.tex);
                } else {
                    let to_left = i > 0 && (e.row_level.is_none() || e.row_level == Some(left_level));
                    let to_right = i + 1 < n && (e.row_level.is_none() || e.row_level == Some(right_level));
                    if to_left && left_tex.is_empty() {
                        left_tex = e.tex.clone();
                    }
                    if to_right && right_tex.is_empty() {
                        right_tex = e.tex.clone();
                    }
                    if !to_left && !to_right {
                        if left_tex.is_empty() && i > 0 {
                            left_tex = e.tex.clone();
                        } else {
                            right_tex = join_str(&right_tex, &e.tex);
                        }
                    }
                }
            }
            if i == 0 && right_tex.is_empty() && !left_tex.is_empty() {
                right_tex = std::mem::take(&mut left_tex);
            } else if i + 1 == n && left_tex.is_empty() && !right_tex.is_empty() {
                left_tex = std::mem::take(&mut right_tex);
            }
            if left_level == "mid" || right_level == "mid" {
                uses_mid = true;
            }
            nodes.push(json!({
                "forbidden": true,
                "left": { "tex": left_tex, "level": left_level },
                "right": { "tex": right_tex, "level": right_level },
            }));
            continue;
        }

        let level = match (from_left, from_right) {
            (Some(fl), Some(fr)) => {
                if fl == fr {
                    fl
                } else {
                    first_row_level.unwrap_or("mid")
                }
            }
            (Some(fl), None) => fl,
            (None, Some(fr)) => fr,
            (None, None) => first_row_level.unwrap_or("mid"),
        };
        if level == "mid" {
            uses_mid = true;
        }
        let tex: String = entries
            .iter()
            .map(|e| e.tex.as_str())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let side = json!({ "tex": tex, "level": level });
        nodes.push(json!({
            "forbidden": false,
            "left": side,
            "right": side,
        }));
    }

    let label = group
        .iter()
        .find(|p| !p.label.is_empty())
        .map(|p| p.label.clone())
        .unwrap_or_default();
    let arrows_json: Vec<Value> = arrows
        .into_iter()
        .map(|a| match a {
            Some(s) => Value::String(s.to_string()),
            None => Value::Null,
        })
        .collect();

    json!({
        "type": "var",
        "label": label,
        "nodes": nodes,
        "arrows": arrows_json,
        "levels": if uses_mid { 3 } else { 2 },
    })
}
