//! Lignes de calcul écrites sans `$`.

use super::*;

pub(super) const SKIP_LINE_CMDS: &[&str] = &[
    "method", "conclusion", "rappel", "tip", "astuce", "objectif", "savant", "histoire",
    "step", "etape", "st", "item", "par", "textbf", "textit", "emph", "qst", "question",
];

pub(super) const PAR_PREFIX_CMDS: &[&str] = &[
    "method", "conclusion", "rappel", "tip", "astuce", "objectif",
];

pub(super) const FRENCH_PROSE_WORDS: &[&str] = &[
    "La", "Le", "Les", "Un", "Une", "Des", "Pour", "Donc", "On", "Or", "Soit", "Soient",
    "Sur", "En", "De", "Par", "Puisque", "Quand", "Tableau", "Calculons", "Factorisons",
    "Posons", "Étudions", "Etudions", "Ainsi", "Alors", "Avec", "Dans", "Comme", "Cette",
    "Ces", "Mais", "Car", "Si", "Est", "Sont", "Fonction", "Droite", "Point",
];

pub(super) const BARE_MATH_CMDS: &[&str] = &[
    "iff", "implies", "Rightarrow", "Leftrightarrow", "dfrac", "frac", "lim", "displaystyle",
    "sqrt", "pm", "cdot", "times", "to", "rightarrow", "infty", "le", "leq", "ge", "geq",
    "ne", "neq", "approx", "sim", "quad", "qquad", "left", "right",
];

pub(super) fn leading_cmd(s: &str) -> Option<&str> {
    if !s.starts_with('\\') {
        return None;
    }
    let bytes = s.as_bytes();
    let mut end = 1;
    while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
        end += 1;
    }
    if end > 1 {
        Some(&s[1..end])
    } else {
        None
    }
}

pub(super) fn strip_latex_cmds(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            let mut end = i + 1;
            while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
                end += 1;
            }
            if end > i + 1 {
                out.push(' ');
                i = end;
                continue;
            }
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub(super) fn has_french_accent(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            'à' | 'â' | 'ä' | 'é' | 'è' | 'ê' | 'ë' | 'î' | 'ï' | 'ô' | 'ö' | 'ù' | 'û' | 'ü' | 'ç'
            | 'À' | 'Â' | 'Ä' | 'É' | 'È' | 'Ê' | 'Ë' | 'Î' | 'Ï' | 'Ô' | 'Ö' | 'Ù' | 'Û' | 'Ü' | 'Ç'
        )
    })
}

pub(super) fn contains_prose_word(without_cmds: &str) -> bool {
    if without_cmds.contains("D'où") || without_cmds.contains("d'où") {
        return true;
    }
    for tok in without_cmds.split(|c: char| !c.is_alphabetic()) {
        if !tok.is_empty() && FRENCH_PROSE_WORDS.contains(&tok) {
            return true;
        }
    }
    false
}

pub(super) fn contains_any_cmd(s: &str, cmds: &[&str]) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            let mut end = i + 1;
            while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
                end += 1;
            }
            if end > i + 1 {
                let cmd = &s[i + 1..end];
                if cmds.contains(&cmd) {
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

pub(super) fn is_bare_math_line(trimmed: &str) -> bool {
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.contains('$') || trimmed.contains("\\(") || trimmed.contains("\\[") {
        return false;
    }
    if trimmed.starts_with("\\begin{") || trimmed.starts_with("\\end{") {
        return false;
    }
    if let Some(cmd) = leading_cmd(trimmed)
        && SKIP_LINE_CMDS.contains(&cmd) {
            return false;
        }
    if contains_any_cmd(trimmed, WRAP_COMMANDS) {
        return false;
    }
    let without_cmds = strip_latex_cmds(trimmed);
    if has_french_accent(&without_cmds) || contains_prose_word(&without_cmds) {
        return false;
    }
    if contains_any_cmd(trimmed, BARE_MATH_CMDS) {
        return true;
    }
    let allowed = trimmed.chars().all(|c| {
        c.is_ascii_alphanumeric()
            || matches!(
                c,
                '_' | '(' | ')' | '[' | ']' | ' ' | '\t' | '\'' | '+' | '-' | '*' | '/' | '^'
                | '.' | ',' | '=' | '<' | '>' | '|' | '{' | '}'
            )
    });
    if !allowed {
        return false;
    }
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b')' | b']' | b'}' | b'\'') {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && matches!(bytes[j], b'=' | b'<' | b'>') {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// Enveloppe en `$$...$$` les lignes autonomes d'équations sans délimiteurs `$`.
pub fn normalize_bare_math_lines(raw: &str) -> String {
    if !raw.contains('\n') {
        return raw.to_string();
    }
    let mut env_depth: i32 = 0;
    let mut in_display = false;
    let mut out: Vec<String> = Vec::new();

    for (idx, line) in raw.split('\n').enumerate() {
        let trimmed = line.trim();
        if env_depth == 0 && !in_display {
            if idx > 0 && leading_cmd(trimmed).map(|c| PAR_PREFIX_CMDS.contains(&c)).unwrap_or(false) {
                out.push(format!("\\par {trimmed}"));
            } else if is_bare_math_line(trimmed) {
                out.push(format!("$${trimmed}$$"));
            } else {
                out.push(line.to_string());
            }
        } else {
            out.push(line.to_string());
        }

        let dd_count = line.matches("$$").count();
        if dd_count % 2 == 1 {
            in_display = !in_display;
        }
        let begins = line.matches("\\begin{").count() as i32;
        let ends = line.matches("\\end{").count() as i32;
        env_depth = (env_depth + begins - ends).max(0);
    }

    out.join("\n")
}
