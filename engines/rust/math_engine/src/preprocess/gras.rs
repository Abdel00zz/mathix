//! Mises en gras écrites dans une formule.

use super::*;

pub(super) const MATH_BOLD_CMDS: &[&str] = &[
    "R", "N", "Z", "Q", "C", "K", "mathbb", "dfrac", "frac", "lim", "infty", "setminus",
    "alpha", "beta", "gamma", "delta", "Delta", "theta", "pi", "lambda", "sqrt", "cup",
    "cap", "in", "notin", "subset", "subseteq", "le", "leq", "ge", "geq", "ne", "neq",
    "pm", "mp", "times", "cdot", "to", "rightarrow", "iff", "Leftrightarrow", "Rightarrow",
    "approx", "sim", "vec", "overrightarrow", "overline", "displaystyle", "left", "right",
];

pub(super) fn is_ascii_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

pub(super) fn contains_math_for_bold(inner: &str) -> bool {
    let without_cmds = strip_latex_cmds(inner);
    if has_french_accent(&without_cmds) || contains_prose_word(&without_cmds) {
        return false;
    }
    let prose_words = without_cmds
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| w.chars().count() >= 3)
        .count();
    if prose_words >= 2 {
        return false;
    }
    if inner.bytes().any(|b| matches!(b, b'_' | b'^' | b'=' | b'<' | b'>')) {
        return true;
    }
    let bytes = inner.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
                end += 1;
            }
            if end > start {
                let cmd = &inner[start..end];
                if MATH_BOLD_CMDS.contains(&cmd)
                    || (cmd.starts_with("interval") && cmd.len() <= 10)
                {
                    return true;
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    false
}

pub(super) fn strip_displaystyle(inner: &str) -> (bool, String) {
    let mut found = false;
    let mut out = String::with_capacity(inner.len());
    let bytes = inner.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if inner[i..].starts_with("\\displaystyle")
            && !bytes.get(i + 13).copied().map(is_ascii_word).unwrap_or(false)
        {
            found = true;
            i += 13;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            continue;
        }
        let ch = inner[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    (found, out.trim().to_string())
}

/// Convertit `\textbf{...}` contenant des expressions mathématiques en `\boldsymbol{...}`.
pub fn sanitize_math_bold(tex: &str) -> String {
    if !tex.contains("\\textbf") {
        return tex.to_string();
    }
    let mut out = String::with_capacity(tex.len() + 16);
    let bytes = tex.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if tex[i..].starts_with("\\textbf") {
            let mut j = i + 7;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if bytes.get(j) == Some(&b'{') {
                let mut depth = 0i32;
                let mut k = j;
                while k < bytes.len() {
                    if bytes[k] == b'\\' {
                        k += 1;
                        if k < bytes.len() {
                            let ch = tex[k..].chars().next().unwrap();
                            k += ch.len_utf8();
                        }
                        continue;
                    }
                    if bytes[k] == b'{' {
                        depth += 1;
                    } else if bytes[k] == b'}' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    let ch = tex[k..].chars().next().unwrap();
                    k += ch.len_utf8();
                }
                if k < bytes.len() {
                    let inner = &tex[j + 1..k];
                    if contains_math_for_bold(inner) {
                        let (has_display, cleaned) = strip_displaystyle(inner);
                        if has_display {
                            out.push_str("\\displaystyle ");
                        }
                        out.push_str("\\boldsymbol{");
                        out.push_str(&cleaned);
                        out.push('}');
                        i = k + 1;
                        continue;
                    }
                }
            }
        }
        let ch = tex[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}
