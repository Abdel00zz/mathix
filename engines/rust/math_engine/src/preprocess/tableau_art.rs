//! Tableaux dessinés à la main dans `array`.

use super::*;

/// Parse un tableau de référence `\begin{array|tabular}{|c|...}\hline...\end{array|tabular}`.
pub fn parse_art_table(tex: &str) -> Option<Value> {
    let repaired = crate::normalize::repair_hline_runs(tex);
    let mut s = repaired.trim();
    let mut stretch: Option<f64> = None;
    if let Some(rest) = s.strip_prefix("\\def\\arraystretch{") {
        let close = rest.find('}')?;
        stretch = rest[..close].trim().parse::<f64>().ok().filter(|v| *v > 0.3 && *v < 4.0);
        s = rest[close + 1..].trim_start();
    }
    let (env, after_begin) = if let Some(r) = s.strip_prefix("\\begin{array}{") {
        ("array", r)
    } else {
        let r = s.strip_prefix("\\begin{tabular}{")?;
        ("tabular", r)
    };
    // Fin du spec de colonnes : accolade fermante de même niveau (`p{3cm}`, `@{\quad}`).
    let spec_end = {
        let mut depth = 1i32;
        let mut end = None;
        for (k, ch) in after_begin.char_indices() {
            match ch {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(k);
                        break;
                    }
                }
                _ => {}
            }
        }
        end?
    };
    let col_spec = &after_begin[..spec_end];
    let rest = &after_begin[spec_end + 1..];
    let end_tag = format!("\\end{{{env}}}");
    let body = rest.strip_suffix(&end_tag)?;

    if !body.contains("\\hline") {
        return None;
    }
    if body.contains("\\multicolumn")
        || body.contains("\\multirow")
        || body.contains("\\begin{array")
        || body.contains("\\begin{tabular")
        || body.contains("\\begin{cases")
        || body.contains("\\begin{pmatrix")
        || body.contains("\\begin{bmatrix")
    {
        return None;
    }

    // Colonnes et filets verticaux, comme LaTeX : `vrules[k]` compte les `|` sur la
    // frontière k (0 = bord gauche, n = bord droit). `p{..}`, `m{..}`, `b{..}` sont des
    // colonnes alignées à gauche ; `@{..}`, `>{..}`, `<{..}` n'ajoutent pas de colonne.
    let mut aligns: Vec<String> = Vec::new();
    let mut vrules: Vec<u8> = vec![0];
    {
        let spec: Vec<char> = col_spec.chars().collect();
        let mut k = 0;
        let skip_group = |k: &mut usize| {
            while *k < spec.len() && spec[*k].is_whitespace() {
                *k += 1;
            }
            if *k < spec.len() && spec[*k] == '{' {
                let mut d = 0i32;
                while *k < spec.len() {
                    if spec[*k] == '{' {
                        d += 1;
                    } else if spec[*k] == '}' {
                        d -= 1;
                        if d == 0 {
                            *k += 1;
                            break;
                        }
                    }
                    *k += 1;
                }
            }
        };
        while k < spec.len() {
            let ch = spec[k];
            k += 1;
            match ch {
                '|' => {
                    if let Some(last) = vrules.last_mut() {
                        *last = last.saturating_add(1);
                    }
                }
                'l' | 'c' | 'r' => {
                    aligns.push(ch.to_string());
                    vrules.push(0);
                }
                'p' | 'm' | 'b' | 'X' => {
                    skip_group(&mut k);
                    aligns.push("l".into());
                    vrules.push(0);
                }
                '@' | '>' | '<' | '!' => skip_group(&mut k),
                _ => {}
            }
        }
    }
    if aligns.len() < 2 {
        return None;
    }

    // Découpe sur `\\` hors accolades
    let mut raw_rows: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let bytes = body.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'{' {
            depth += 1;
            cur.push('{');
            i += 1;
            continue;
        }
        if b == b'}' {
            depth = (depth - 1).max(0);
            cur.push('}');
            i += 1;
            continue;
        }
        if depth == 0 && b == b'\\' && bytes.get(i + 1) == Some(&b'\\') {
            raw_rows.push(std::mem::take(&mut cur));
            i += 2;
            let after = &body[i..];
            let ws = after.len() - after.trim_start().len();
            if after[ws..].starts_with('[')
                && let Some(close) = after[ws..].find(']') {
                    i += ws + close + 1;
                }
            continue;
        }
        let ch = body[i..].chars().next().unwrap();
        cur.push(ch);
        i += ch.len_utf8();
    }
    if !cur.trim().is_empty() {
        raw_rows.push(cur);
    }

    let mut rows: Vec<Vec<String>> = Vec::new();
    // Filets horizontaux, comme LaTeX : `hrules[r]` compte les `\hline` posés au-dessus
    // de la ligne r ; la dernière entrée est le filet du bas.
    let mut hrules: Vec<u8> = Vec::new();
    let mut pending: u8 = 0;

    for raw_line in raw_rows.iter() {
        let mut line = raw_line.trim();
        while let Some(rest) = line.strip_prefix("\\hline") {
            pending = pending.saturating_add(1);
            line = rest.trim_start();
        }
        let mut trailing: u8 = 0;
        while let Some(rest) = line.strip_suffix("\\hline") {
            trailing = trailing.saturating_add(1);
            line = rest.trim_end();
        }
        let line = line.trim();
        if line.is_empty() {
            pending = pending.saturating_add(trailing);
            continue;
        }
        hrules.push(pending.min(2));
        pending = trailing;

        // Découpe sur `&` hors accolades
        let mut cells: Vec<String> = Vec::new();
        let mut cell = String::new();
        let mut d = 0i32;
        let lb = line.as_bytes();
        let mut j = 0;
        while j < lb.len() {
            let b = lb[j];
            if b == b'\\' && j + 1 < lb.len() {
                cell.push('\\');
                let next_ch = line[j + 1..].chars().next().unwrap();
                cell.push(next_ch);
                j += 1 + next_ch.len_utf8();
                continue;
            }
            if b == b'{' {
                d += 1;
            } else if b == b'}' {
                d = (d - 1).max(0);
            } else if b == b'&' && d == 0 {
                cells.push(cell.trim().to_string());
                cell.clear();
                j += 1;
                continue;
            }
            let ch = line[j..].chars().next().unwrap();
            cell.push(ch);
            j += ch.len_utf8();
        }
        cells.push(cell.trim().to_string());
        rows.push(cells);
    }

    hrules.push(pending.min(2));
    if rows.len() < 2 {
        return None;
    }
    let has_double_rule_after_first = hrules.get(1).copied().unwrap_or(0) >= 2;
    // Ligne d'en-tête isolée par un filet, corps sans filet intérieur.
    let header_ruled_off = rows.len() > 2
        && hrules.get(1).copied().unwrap_or(0) > 0
        && hrules[2..rows.len()].iter().all(|&h| h == 0);

    let first_looks_header = has_double_rule_after_first
        || header_ruled_off
        || rows[0].iter().all(|c| {
            contains_any_cmd(c, &["textbf", "text", "mathrm"])
        })
        || matches!(
            rows[0].first().map(|s| s.trim()).unwrap_or(""),
            "x" | "t" | "n" | "\\theta" | "\\alpha"
        );

    Some(json!({
        "aligns": aligns,
        "hasHeader": first_looks_header,
        "rows": rows,
        "vrules": vrules,
        "hrules": hrules,
        "stretch": stretch,
    }))
}

/* ── Découpe de liste LaTeX autour de figures ancrées sur une question ────── */
