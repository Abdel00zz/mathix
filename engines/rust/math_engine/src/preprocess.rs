//! `math_engine::preprocess` — pré-traitement LaTeX, tableaux artistiques et découpe de listes :
//! - `sanitize_math_bold`       : convertit `\textbf{...}` mathématique en `\boldsymbol{...}`
//! - `normalize_bare_math_lines`: enveloppe les lignes d'équations autonomes en `$$...$$`
//! - `prepass_text_macros`      : déballe les macros texte enveloppantes avant segmentation
//! - `parse_art_table`          : parse les tableaux de référence `\begin{array|tabular}`
//! - `figures_de_cote`          : protège le code TikZ écrit au milieu d'un texte
//! - `slice_for_figures`        : découpe une liste LaTeX autour des figures ancrées sur un item

use serde_json::{json, Value};

mod figures;
mod gras;
mod lignes_nues;
mod tableau_art;
mod questions;
pub use figures::*;
pub use gras::*;
pub use lignes_nues::*;
pub use tableau_art::*;
pub use questions::*;

const WRAP_COMMANDS: &[&str] = &[
    "qst", "mathqst", "objectif", "savant", "histoire", "motivation", "defi", "question",
    "qpart", "itemsize", "method", "conclusion", "tip", "astuce", "rappel", "step", "etape", "st",
    "blank", "blanck", "balck", "reveal", "hide",
    "hl", "highlight", "hlyellow", "hlred", "hlblue", "hlgreen", "hlorange", "hlpurple",
    "hlpink", "hlcyan", "hlgray",
    "textbf", "strong", "textit", "emph", "texttt", "textrm", "textsf", "textsc", "text",
    "textsuperscript", "underline", "overline", "sout", "uwave",
    "red", "blue", "green", "orange", "purple", "cyan", "gray",
    "fbox", "boxed", "result", "encadre", "calcbtn",
    "term", "concept", "keyword", "semref", "ref", "eqref", "cite",
    "large", "huge", "small", "tiny",
];

fn bare_text_token(cmd: &str) -> Option<&'static str> {
    match cmd {
        "par" | "smallskip" | "medskip" | "bigskip" | "newpar" => Some("%%PAR%%"),
        "noindent" | "centering" => Some(""),
        "og" => Some("«"),
        "fg" => Some("»"),
        "method" => Some("%%BADGE:method%%"),
        "rappel" => Some("%%BADGE:rappel%%"),
        "tip" | "astuce" => Some("%%BADGE:tip%%"),
        "conclusion" => Some("%%BADGE:conclusion%%"),
        "objectif" => Some("%%BADGE:objectif%%"),
        "savant" => Some("%%BADGE:savant%%"),
        "histoire" => Some("%%BADGE:histoire%%"),
        _ => None,
    }
}

fn find_matching_env_end(s: &str, start_idx: usize, env_name: &str) -> Option<usize> {
    let open_tag = format!("\\begin{{{env_name}}}");
    let close_tag = format!("\\end{{{env_name}}}");
    let mut depth = 0i32;
    let mut k = start_idx;
    while k < s.len() {
        let rest = &s[k..];
        if rest.starts_with(&open_tag) {
            depth += 1;
            k += open_tag.len();
        } else if rest.starts_with(&close_tag) {
            depth -= 1;
            k += close_tag.len();
            if depth == 0 {
                return Some(k);
            }
        } else {
            let ch = rest.chars().next().unwrap();
            k += ch.len_utf8();
        }
    }
    None
}

fn match_glued_layout(cmd: &str) -> Option<(&'static str, usize)> {
    const PREFIXES: &[&str] = &[
        "smallskip", "medskip", "bigskip", "noindent", "centering", "newpar",
    ];
    for &p in PREFIXES {
        if let Some(rest) = cmd.strip_prefix(p)
            && let Some(ch) = rest.chars().next()
                && ch.is_uppercase() {
                    return Some((p, p.len()));
                }
    }
    None
}

fn find_unescaped_dollar(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == b'$' {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn prepass_inner(raw: &str, depth: usize) -> String {
    if depth > 24 {
        return raw.to_string();
    }
    let mut out = String::with_capacity(raw.len() + 32);
    let mut i = 0;
    let guard = raw.len() * 2 + 16;
    let mut steps = 0;

    let raw_bytes = raw.as_bytes();
    while i < raw.len() && steps < guard {
        steps += 1;
        // Voie rapide : rien ne commence avant le prochain `$` ou `\` (ASCII, frontière
        // de caractère sûre) ; le texte ordinaire est recopié d'un bloc.
        if raw_bytes[i] != b'$' && raw_bytes[i] != b'\\' {
            let n = raw_bytes[i..].iter().position(|&b| b == b'$' || b == b'\\').unwrap_or(raw.len() - i);
            out.push_str(&raw[i..i + n]);
            i += n;
            continue;
        }
        let rest = &raw[i..];

        // 1. spans mathématiques
        if rest.starts_with("$$") {
            let len = rest[2..].find("$$").map(|e| e + 4).unwrap_or(2);
            out.push_str(&rest[..len]);
            i += len;
            continue;
        }
        if rest.starts_with("\\[") {
            let len = rest[2..].find("\\]").map(|e| e + 4).unwrap_or(2);
            out.push_str(&rest[..len]);
            i += len;
            continue;
        }
        if rest.starts_with('$') {
            let len = find_unescaped_dollar(&rest[1..]).map(|e| e + 2).unwrap_or(1);
            out.push_str(&rest[..len]);
            i += len;
            continue;
        }
        if rest.starts_with("\\(") {
            let len = rest[2..].find("\\)").map(|e| e + 4).unwrap_or(2);
            out.push_str(&rest[..len]);
            i += len;
            continue;
        }

        // 2. environnements \begin{env}...\end{env}
        if let Some(after) = rest.strip_prefix("\\begin{")
            && let Some(close) = after.find('}') {
                let env_name = &after[..close];
                if !env_name.is_empty()
                    && env_name.bytes().all(|b| b.is_ascii_alphabetic() || b == b'_' || b == b'*')
                {
                    if let Some(end_pos) = find_matching_env_end(raw, i, env_name) {
                        out.push_str(&raw[i..end_pos]);
                        i = end_pos;
                        continue;
                    }
                    let tag_len = 7 + close + 1;
                    out.push_str(&rest[..tag_len]);
                    i += tag_len;
                    continue;
                }
            }

        // 3. commandes LaTeX
        if rest.starts_with("\\\\") {
            out.push_str("%%BR%%");
            i += 2;
            continue;
        }
        if rest.starts_with("\\%") {
            out.push('%');
            i += 2;
            continue;
        }
        if rest.starts_with('\\') {
            let bytes = rest.as_bytes();
            let mut end = 1;
            while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
                end += 1;
            }
            if end > 1 {
                let cmd = &rest[1..end];
                if WRAP_COMMANDS.contains(&cmd) {
                    let mut j = i + end;
                    while j < raw.len() && raw.as_bytes()[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if raw.as_bytes().get(j) == Some(&b'{') {
                        let mut bdepth = 0i32;
                        let mut k = j;
                        while k < raw.len() {
                            let b = raw.as_bytes()[k];
                            if b == b'\\' {
                                k += 1;
                                if k < raw.len() {
                                    let ch = raw[k..].chars().next().unwrap();
                                    k += ch.len_utf8();
                                }
                                continue;
                            }
                            if b == b'{' {
                                bdepth += 1;
                            } else if b == b'}' {
                                bdepth -= 1;
                                if bdepth == 0 {
                                    break;
                                }
                            }
                            let ch = raw[k..].chars().next().unwrap();
                            k += ch.len_utf8();
                        }
                        if k < raw.len() {
                            let inner = &raw[j + 1..k];
                            out.push_str("%%OPEN:");
                            out.push_str(cmd);
                            out.push_str("%%");
                            out.push_str(&prepass_inner(&normalize_bare_math_lines(inner), depth + 1));
                            out.push_str("%%CLOSE:");
                            out.push_str(cmd);
                            out.push_str("%%");
                            i = k + 1;
                            continue;
                        }
                    }
                    if let Some(tok) = bare_text_token(cmd) {
                        out.push_str(tok);
                        i += end;
                        continue;
                    }
                    out.push_str(&rest[..end]);
                    i += end;
                    continue;
                }
                if let Some(tok) = bare_text_token(cmd) {
                    out.push_str(tok);
                    i += end;
                    continue;
                }
                if let Some((prefix, plen)) = match_glued_layout(cmd) {
                    if let Some(tok) = bare_text_token(prefix) {
                        out.push_str(tok);
                    }
                    i += 1 + plen;
                    continue;
                }
                out.push_str(&rest[..end]);
                i += end;
                continue;
            }
        }

        let ch = rest.chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    if steps >= guard && i < raw.len() {
        out.push_str(&raw[i..]);
    }
    out
}

/// Pré-passe complète : normalisation des lignes d'équations + déballage des macros texte.
pub fn prepass_text_macros(input: &str) -> String {
    let raw = normalize_bare_math_lines(&figures_de_cote(input));
    prepass_inner(&raw, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_math_textbf_to_boldsymbol() {
        let out = sanitize_math_bold(r"Soit \textbf{\displaystyle f(x) = x^2} et \textbf{Bonjour}.");
        assert_eq!(out, r"Soit \displaystyle \boldsymbol{f(x) = x^2} et \textbf{Bonjour}.");
    }

    #[test]
    fn normalizes_bare_math_lines_and_keeps_prose() {
        let src = "Calculons la dérivée :\nf'(x) = 2x + 1\n\\conclusion On conclut.";
        let out = normalize_bare_math_lines(src);
        assert!(out.contains("$$f'(x) = 2x + 1$$"));
        assert!(out.contains("\\par \\conclusion On conclut."));
        assert!(out.starts_with("Calculons la dérivée :"));
    }

    #[test]
    fn prepasses_text_macros_without_touching_math() {
        let out = prepass_text_macros(r"\textbf{Soit} $x \in \R$ \medskipAvec \\ suite");
        assert_eq!(out, "%%OPEN:textbf%%Soit%%CLOSE:textbf%% $x \\in \\R$ %%PAR%%Avec %%BR%% suite");

        let mixed = prepass_text_macros("Cas 1 :\nPar \\textbf{$9$ et $11$ :} ok");
        assert!(!mixed.contains("$$"), "prose line with \\textbf must not be wrapped in $$");
        assert!(mixed.contains("%%OPEN:textbf%%$9$ et $11$ :%%CLOSE:textbf%%"));
    }

    #[test]
    fn parses_reference_art_table() {
        let tex = r"\begin{array}{|c|c|}\hline x & f(x) \\ \hline\hline 0 & 1 \\ \hline \end{array}";
        let tbl = parse_art_table(tex).expect("should parse table");
        assert_eq!(tbl["hasHeader"], true);
        assert_eq!(tbl["rows"].as_array().unwrap().len(), 2);
        assert_eq!(tbl["vrules"], json!([1, 1, 1]));
        assert_eq!(tbl["hrules"], json!([1, 2, 1]), "top, double after header, bottom");
    }

    #[test]
    fn art_table_keeps_latex_rules_exactly() {
        // `|c|ccc|` : filets au bord et après la 1re colonne seulement.
        let tex = r"\def\arraystretch{1.6}\begin{array}{|c|ccc|}\hline x & 0 & 1 & 2 \\ \hline f(x) & 1 & \frac12 & 0 \\ \hline\end{array}";
        let tbl = parse_art_table(tex).expect("table");
        assert_eq!(tbl["vrules"], json!([1, 1, 0, 0, 1]));
        assert_eq!(tbl["hrules"], json!([1, 1, 1]));
        assert_eq!(tbl["stretch"], json!(1.6));

        // En-tête isolé par un filet, corps sans filet intérieur : c'est un en-tête.
        let tex = r"\begin{array}{|c|c|c|}\hline f(x) & f'(x) & D \\ \hline a & 0 & \mathbb{R} \\ x^n & nx^{n-1} & \mathbb{R} \\ \hline\end{array}";
        let tbl = parse_art_table(tex).expect("table");
        assert_eq!(tbl["hasHeader"], true);
        assert_eq!(tbl["hrules"], json!([1, 1, 0, 1]));

        // Coquille `\\ \\hline` (saut de ligne + mot « hline ») : lue comme `\\ \hline`.
        let tex = r"\begin{array}{c|c}\text{a} & \text{b}\\ \\hline x^n & 1\\ y & 2\end{array}";
        let tbl = parse_art_table(tex).expect("table");
        assert_eq!(tbl["rows"][1][0], "x^n", "no stray 'hline' text: {tbl}");
        assert_eq!(tbl["hrules"], json!([0, 1, 0, 0]));
        assert_eq!(crate::normalize::repair_hline_runs(r"a\\\\hline b"), r"a\\\hline b");
        assert_eq!(crate::normalize::repair_hline_runs(r"a\\\hline b \hline"), r"a\\\hline b \hline", "valid input untouched");

        // Colonnes `p{..}` et `@{..}` : une colonne à gauche, aucune pour `@`.
        let tex = r"\begin{tabular}{|p{3cm}@{\quad}c|}\hline a & b \\ c & d \\ \hline\end{tabular}";
        let tbl = parse_art_table(tex).expect("table");
        assert_eq!(tbl["aligns"], json!(["l", "c"]));
        assert_eq!(tbl["vrules"], json!([1, 0, 1]));
    }

    #[test]
    fn slices_enumerate_for_item_figures() {
        let src = r"\begin{enumerate}\item Q1\item Q2\item Q3\end{enumerate}";
        let figs = vec![json!({ "src": "/images/a.png", "targetItem": 2, "position": "bottom" })];
        let res = slice_for_figures(src, &figs);
        assert_eq!(res["slices"].as_array().unwrap().len(), 2);
        assert_eq!(res["slices"][1]["listStart"], 2);
        assert_eq!(res["unplaced"].as_array().unwrap().len(), 0);
    }
}
