//! Ce que contient une case : flèche, double barre, signe, valeur.

pub(super) fn is_ascii_alpha(b: u8) -> bool {
    b.is_ascii_alphabetic()
}

pub(super) fn find_arrow_at(s: &str, pos: usize) -> Option<(&'static str, usize)> {
    let bytes = s.as_bytes();
    if pos >= bytes.len() || bytes[pos] != b'\\' {
        return None;
    }
    let start = pos + 1;
    let mut end = start;
    while end < bytes.len() && is_ascii_alpha(bytes[end]) {
        end += 1;
    }
    if end == start {
        return None;
    }
    let cmd = &s[start..end];
    let dir = match cmd {
        "nearrow" | "fleupB" | "fleup" | "croiss" => "up",
        "searrow" | "fledownB" | "fledown" | "decroiss" => "down",
        "rightarrow" | "longrightarrow" | "fleconst" => "flat",
        _ => return None,
    };
    Some((dir, end - pos))
}

pub(super) fn arrow_of(s: &str) -> Option<&'static str> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some((dir, _)) = find_arrow_at(s, i) {
            return Some(dir);
        }
        i += 1;
    }
    None
}

pub(super) fn find_all_arrows(s: &str) -> Vec<(&'static str, usize, usize)> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some((dir, len)) = find_arrow_at(s, i) {
            out.push((dir, i, i + len));
            i += len;
        } else {
            i += 1;
        }
    }
    out
}

pub(super) fn strip_arrows(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some((_, len)) = find_arrow_at(s, i) {
            out.push(' ');
            i += len;
        } else {
            let ch = s[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out.trim().to_string()
}

pub(super) fn find_dbar_at(s: &str, pos: usize) -> Option<usize> {
    let rest = &s[pos..];
    if rest.starts_with("||") || rest.starts_with("\\|") {
        return Some(2);
    }
    if rest.starts_with('\\') {
        let bytes = rest.as_bytes();
        let mut end = 1;
        while end < bytes.len() && is_ascii_alpha(bytes[end]) {
            end += 1;
        }
        if end > 1 {
            let cmd = &rest[1..end];
            if matches!(cmd, "parallel" | "dbar" | "interdit" | "Vert") {
                return Some(end);
            }
        }
    }
    None
}

pub(super) fn find_first_dbar(s: &str) -> Option<(usize, usize)> {
    let mut i = 0;
    while i < s.len() {
        if let Some(len) = find_dbar_at(s, i) {
            return Some((i, len));
        }
        let ch = s[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }
    None
}

pub(super) fn has_dbar(s: &str) -> bool {
    find_first_dbar(s).is_some()
}

pub(super) fn strip_dbars(s: &str, replacement: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if let Some(len) = find_dbar_at(s, i) {
            out.push_str(replacement);
            i += len;
        } else {
            let ch = s[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

pub(super) fn is_dbar_only(s: &str) -> bool {
    !s.is_empty() && has_dbar(s) && strip_dbars(s, "").trim().is_empty()
}

pub(super) fn trim_edge_spaces(s: &str) -> String {
    let mut slice = s.trim();
    loop {
        let before = slice;
        slice = slice.trim_start();
        if let Some(rest) = slice.strip_prefix("\\qquad")
            && !rest.as_bytes().first().copied().map(is_ascii_alpha).unwrap_or(false) {
                slice = rest;
                continue;
            }
        if let Some(rest) = slice.strip_prefix("\\quad")
            && !rest.as_bytes().first().copied().map(is_ascii_alpha).unwrap_or(false) {
                slice = rest;
                continue;
            }
        if slice.len() >= 2 && slice.starts_with('\\') {
            let b = slice.as_bytes()[1];
            if matches!(b, b';' | b',' | b':' | b'!' | b' ') {
                slice = &slice[2..];
                continue;
            }
        }
        if slice == before {
            break;
        }
    }
    loop {
        let before = slice;
        slice = slice.trim_end();
        if let Some(rest) = slice.strip_suffix("\\qquad") {
            slice = rest;
            continue;
        }
        if let Some(rest) = slice.strip_suffix("\\quad") {
            slice = rest;
            continue;
        }
        if slice.len() >= 2 {
            let bytes = slice.as_bytes();
            let last = bytes[bytes.len() - 1];
            let prev = bytes[bytes.len() - 2];
            if prev == b'\\' && matches!(last, b';' | b',' | b':' | b'!' | b' ') {
                slice = &slice[..slice.len() - 2];
                continue;
            }
        }
        if slice == before {
            break;
        }
    }
    slice.trim().to_string()
}

pub(super) fn skip_brace_group(s: &str, pos: usize) -> Option<usize> {
    if s.as_bytes().get(pos) != Some(&b'{') {
        return None;
    }
    let mut i = pos + 1;
    while i < s.len() {
        if s.as_bytes()[i] == b'}' {
            return Some(i + 1);
        }
        let ch = s[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }
    None
}

pub(super) fn clean_cell(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && is_ascii_alpha(bytes[end]) {
                end += 1;
            }
            let cmd = &raw[start..end];
            if matches!(cmd, "tvstrut" | "tsstrut" | "strut" | "hline" | "hdashline") {
                out.push(' ');
                i = end;
                continue;
            }
            if cmd == "cline"
                && let Some(after) = skip_brace_group(raw, end) {
                    out.push(' ');
                    i = after;
                    continue;
                }
            if cmd == "rule" {
                let mut cur = end;
                if bytes.get(cur) == Some(&b'[')
                    && let Some(rel) = raw[cur + 1..].find(']') {
                        cur = cur + 1 + rel + 1;
                    }
                if let Some(a1) = skip_brace_group(raw, cur)
                    && let Some(a2) = skip_brace_group(raw, a1) {
                        out.push(' ');
                        i = a2;
                        continue;
                    }
            }
        }
        let ch = raw[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out.trim().to_string()
}

pub(super) fn unwrap_blank(s: &str) -> (&str, bool) {
    for prefix in ["\\blank{", "\\blanck{", "\\balck{"] {
        if let Some(rest) = s.strip_prefix(prefix)
            && let Some(inner) = rest.strip_suffix('}') {
                return (inner.trim(), true);
            }
    }
    (s, false)
}

pub(super) fn sign_of(s: &str) -> Option<&'static str> {
    let (inner, _) = unwrap_blank(s);
    match inner {
        "+" | "\\plus" => Some("+"),
        "-" | "\\moins" | "−" => Some("-"),
        _ => None,
    }
}

pub(super) fn is_zero(s: &str) -> bool {
    let (inner, _) = unwrap_blank(s);
    inner == "0" || inner == "\\zero"
}

pub(super) fn is_bar(s: &str) -> bool {
    matches!(s, "|" | "\\vert" | "\\mid" | "t")
}

pub(super) fn replace_zero_cmd(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if s[i..].starts_with("\\zero")
            && !bytes.get(i + 5).copied().map(is_ascii_alpha).unwrap_or(false)
        {
            out.push('0');
            i += 5;
        } else {
            let ch = s[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

pub fn to_display_tex(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && is_ascii_alpha(bytes[end]) {
                end += 1;
            }
            match &s[start..end] {
                "plus" => {
                    out.push('+');
                    i = end;
                    continue;
                }
                "moins" => {
                    out.push('-');
                    i = end;
                    continue;
                }
                "zero" => {
                    out.push('0');
                    i = end;
                    continue;
                }
                _ => {}
            }
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out.trim().to_string()
}

pub(super) fn match_dimen_prefix(s: &str) -> usize {
    let trimmed_start = s.len() - s.trim_start().len();
    let rest = &s[trimmed_start..];
    if !rest.starts_with('[') {
        return 0;
    }
    let Some(close) = rest.find(']') else {
        return 0;
    };
    let inner = rest[1..close].trim();
    let inner = inner.strip_prefix('-').unwrap_or(inner);
    let mut num_end = 0;
    for (idx, b) in inner.bytes().enumerate() {
        if b.is_ascii_digit() || b == b'.' {
            num_end = idx + 1;
        } else {
            break;
        }
    }
    if num_end == 0 {
        return 0;
    }
    let unit = inner[num_end..].trim();
    if matches!(unit, "pt" | "em" | "ex" | "mm" | "cm" | "in" | "mu" | "px" | "bp") {
        trimmed_start + close + 1
    } else {
        0
    }
}

pub(super) fn split_rows(body: &str) -> Vec<&str> {
    let mut rows = Vec::new();
    let bytes = body.as_bytes();
    let mut depth: i32 = 0;
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'\\' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'\\' && depth == 0 {
                rows.push(&body[start..i]);
                i += 2;
                i += match_dimen_prefix(&body[i..]);
                start = i;
                continue;
            }
            i += 1;
            if i < bytes.len() && is_ascii_alpha(bytes[i]) {
                while i < bytes.len() && is_ascii_alpha(bytes[i]) {
                    i += 1;
                }
            } else if i < bytes.len() {
                let ch = body[i..].chars().next().unwrap();
                i += ch.len_utf8();
            }
            continue;
        }
        if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth -= 1;
        }
        let ch = body[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }
    rows.push(&body[start..]);
    rows
}

pub(super) fn split_cells(row: &str) -> Vec<&str> {
    let mut cells = Vec::new();
    let bytes = row.as_bytes();
    let mut depth: i32 = 0;
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'\\' {
            i += 1;
            if i < bytes.len() && is_ascii_alpha(bytes[i]) {
                while i < bytes.len() && is_ascii_alpha(bytes[i]) {
                    i += 1;
                }
            } else if i < bytes.len() {
                let ch = row[i..].chars().next().unwrap();
                i += ch.len_utf8();
            }
            continue;
        }
        if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth -= 1;
        } else if c == b'&' && depth == 0 {
            cells.push(&row[start..i]);
            start = i + 1;
        }
        let ch = row[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }
    cells.push(&row[start..]);
    cells
}
