//! Pure-Rust high-performance bilingual FR -> AR interactive lexicon engine.
//!
//! Replaces the client-side JavaScript `TreeWalker` + dynamic multi-branch `RegExp`
//! pass by compiling a sheet's `lexique` JSON directly inside `mathix_frontend`
//! (WASM32) and highlighting matching prose spans at render time while strictly
//! preserving HTML tags, KaTeX math blocks, revealable `\blank{}` spans, and UI
//! controls.

use std::collections::{HashMap, HashSet};
use serde_json::Value;

use crate::html::esc_attr;

#[derive(Debug, Clone)]
struct LexRule {
    folded_key: String,
    arabic: String,
}

/// Pre-compiled, longest-match-first bilingual lexicon. Rules are indexed by their
/// first two folded bytes (one hash lookup per word start, then only the few rules
/// sharing that prefix are compared); one-byte keys live in a separate table.
#[derive(Debug, Clone)]
pub struct CompiledLexicon {
    rules: Vec<LexRule>,
    /// Préfixe de deux octets → règles (plus longues d'abord).
    pair_buckets: HashMap<u16, Vec<usize>>,
    /// Clés d'un seul octet, indexées par cet octet.
    single: HashMap<u8, usize>,
}

impl CompiledLexicon {
    /// Compiles a revision document's `lexique` (or `glossary`) array into a fast
    /// lookup structure. Returns `None` when the document has no valid entries.
    pub fn from_doc(doc: &Value) -> Option<Self> {
        let arr = doc
            .get("lexique")
            .or_else(|| doc.get("glossary"))
            .and_then(Value::as_array)?;
        if arr.is_empty() {
            return None;
        }

        let mut seen = HashSet::new();
        let mut rules: Vec<LexRule> = Vec::new();

        for item in arr {
            let term = item["term"]
                .as_str()
                .or_else(|| item["fr"].as_str())
                .unwrap_or("")
                .trim();
            let arabic = item["ar"]
                .as_str()
                .or_else(|| item["arabic"].as_str())
                .unwrap_or("")
                .trim();
            if term.is_empty() || arabic.is_empty() {
                continue;
            }

            let mut candidates: Vec<&str> = Vec::with_capacity(4);
            candidates.push(term);
            if let Some(variants) = item["variants"].as_array() {
                for v in variants {
                    if let Some(vs) = v.as_str() {
                        let trimmed = vs.trim();
                        if !trimmed.is_empty() {
                            candidates.push(trimmed);
                        }
                    }
                }
            }

            for cand in candidates {
                let key = fold_lexicon_key(cand);
                if !key.is_empty() && seen.insert(key.clone()) {
                    rules.push(LexRule {
                        folded_key: key,
                        arabic: arabic.to_string(),
                    });
                }
            }
        }

        if rules.is_empty() {
            return None;
        }

        // Longest phrases always win over shorter sub-terms.
        rules.sort_by(|a, b| {
            b.folded_key
                .len()
                .cmp(&a.folded_key.len())
                .then_with(|| a.folded_key.cmp(&b.folded_key))
        });

        let mut pair_buckets: HashMap<u16, Vec<usize>> = HashMap::new();
        let mut single: HashMap<u8, usize> = HashMap::new();
        for (idx, rule) in rules.iter().enumerate() {
            match *rule.folded_key.as_bytes() {
                [a, b, ..] => pair_buckets.entry(u16::from_be_bytes([a, b])).or_default().push(idx),
                [a] => {
                    single.entry(a).or_insert(idx);
                }
                [] => {}
            }
        }

        Some(Self {
            rules,
            pair_buckets,
            single,
        })
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// Highlights matching lexicon terms inside an already-rendered HTML fragment.
    ///
    /// Skips HTML tags, comments, KaTeX math wrappers, revealable blanks, buttons,
    /// links, captions, and already-highlighted `.lexicon-term` nodes.
    pub fn highlight_html(&self, html: &str) -> String {
        if html.is_empty() || self.rules.is_empty() {
            return html.to_string();
        }

        let bytes = html.as_bytes();
        let len = bytes.len();
        let mut out = String::with_capacity(len + (len / 6));
        let mut pos = 0usize;
        let mut exclude_depth = 0usize;

        while pos < len {
            if bytes[pos] == b'<' {
                // HTML comment <!-- ... -->
                if html[pos..].starts_with("<!--") {
                    let end = html[pos + 4..]
                        .find("-->")
                        .map(|i| pos + 4 + i + 3)
                        .unwrap_or(len);
                    out.push_str(&html[pos..end]);
                    pos = end;
                    continue;
                }

                // Scan until closing '>' respecting quoted attribute values
                let end = find_tag_end(bytes, pos);
                let tag = &html[pos..end];
                out.push_str(tag);

                update_exclude_depth(tag, &mut exclude_depth);
                pos = end;
            } else {
                // Text node up to next '<'
                let next_lt = html[pos..]
                    .find('<')
                    .map(|i| pos + i)
                    .unwrap_or(len);
                let text_slice = &html[pos..next_lt];
                if exclude_depth > 0 || text_slice.trim().is_empty() {
                    out.push_str(text_slice);
                } else {
                    self.highlight_text_segment(text_slice, &mut out);
                }
                pos = next_lt;
            }
        }

        out
    }

    fn highlight_text_segment(&self, raw_html_text: &str, out: &mut String) {
        let norm = normalize_html_text_segment(raw_html_text);
        if norm.folded.is_empty() {
            out.push_str(raw_html_text);
            return;
        }

        let f_bytes = norm.folded.as_bytes();
        let f_len = f_bytes.len();
        let mut matches: Vec<(usize, usize, usize)> = Vec::new(); // (raw_start, raw_end, rule_idx)

        let mut i = 0usize;
        while i < f_len {
            // Only attempt match at word-boundary starts
            let ch_before = char_before(&norm.folded, i);
            let can_start = ch_before.map(|c| !is_word_char(c)).unwrap_or(true);
            if can_start {
                let bucket: &[usize] = match f_bytes.get(i + 1) {
                    Some(&b) => self
                        .pair_buckets
                        .get(&u16::from_be_bytes([f_bytes[i], b]))
                        .map_or(&[][..], Vec::as_slice),
                    None => &[],
                };
                let single = self.single.get(&f_bytes[i]).copied();

                let mut matched_rule: Option<(usize, usize)> = None;
                for &rule_idx in bucket.iter().chain(single.as_ref()) {
                    let key = &self.rules[rule_idx].folded_key;
                    let k_bytes = key.as_bytes();
                    let k_len = k_bytes.len();
                    if i + k_len > f_len {
                        continue;
                    }
                    if &f_bytes[i..i + k_len] != k_bytes {
                        continue;
                    }
                    let ch_after = char_at(&norm.folded, i + k_len);
                    if ch_after.map(is_word_char).unwrap_or(false) {
                        continue;
                    }
                    matched_rule = Some((rule_idx, k_len));
                    break;
                }

                if let Some((rule_idx, k_len)) = matched_rule {
                    let raw_start = norm.starts[i];
                    let raw_end = norm.ends[i + k_len - 1];
                    matches.push((raw_start, raw_end, rule_idx));
                    i += k_len;
                    continue;
                }
            }

            // Advance by one UTF-8 character
            let step = norm.folded[i..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
            i += step;
        }

        if matches.is_empty() {
            out.push_str(raw_html_text);
            return;
        }

        let mut cursor = 0usize;
        for (raw_start, raw_end, rule_idx) in matches {
            if raw_start < cursor || raw_end > raw_html_text.len() {
                continue;
            }
            out.push_str(&raw_html_text[cursor..raw_start]);
            let raw_display = &raw_html_text[raw_start..raw_end];
            let plain_display = decode_basic_entities(raw_display);
            let arabic = &self.rules[rule_idx].arabic;

            out.push_str(r#"<span class="lexicon-term" data-lexicon-term="1" data-lex-fr=""#);
            out.push_str(&esc_attr(&plain_display));
            out.push_str(r#"" data-lex-ar=""#);
            out.push_str(&esc_attr(arabic));
            out.push_str(r#"" role="button" tabindex="0" aria-pressed="false" aria-label="Traduire « "#);
            out.push_str(&esc_attr(&plain_display));
            out.push_str(r#" » en arabe" title="Cliquer pour voir la traduction en arabe">"#);
            out.push_str(raw_display);
            out.push_str("</span>");

            cursor = raw_end;
        }
        out.push_str(&raw_html_text[cursor..]);
    }
}

struct NormalizedSegment {
    folded: String,
    starts: Vec<usize>,
    ends: Vec<usize>,
}

/// Normalizes a raw HTML text node (decoding common entities like `&#39;`, `&apos;`,
/// `&rsquo;`, `&nbsp;`) into a lowercase, accent/ligature-folded, whitespace-collapsed
/// string while tracking exact byte offsets back into `raw`.
fn normalize_html_text_segment(raw: &str) -> NormalizedSegment {
    let mut folded = String::with_capacity(raw.len());
    let mut starts: Vec<usize> = Vec::with_capacity(raw.len());
    let mut ends: Vec<usize> = Vec::with_capacity(raw.len());

    let bytes = raw.as_bytes();
    let len = bytes.len();
    let mut pos = 0usize;
    let mut prev_space = false;

    while pos < len {
        let (ch, next_pos) = if bytes[pos] == b'&' {
            if let Some((decoded_ch, ent_len)) = decode_entity_at(&raw[pos..]) {
                (decoded_ch, pos + ent_len)
            } else {
                ('&', pos + 1)
            }
        } else {
            let c = raw[pos..].chars().next().unwrap();
            (c, pos + c.len_utf8())
        };

        if ch.is_whitespace() || ch == '\u{00A0}' {
            if !prev_space && !folded.is_empty() {
                folded.push(' ');
                starts.push(pos);
                ends.push(next_pos);
                prev_space = true;
            } else if prev_space
                && let Some(last_end) = ends.last_mut() {
                    *last_end = next_pos;
                }
            pos = next_pos;
            continue;
        }

        prev_space = false;
        // Repli direct dans `folded` (aucune allocation par caractère) ; chaque octet
        // ajouté renvoie à la plage du caractère source.
        let before = folded.len();
        fold_char_into(ch, &mut folded);
        for _ in before..folded.len() {
            starts.push(pos);
            ends.push(next_pos);
        }
        pos = next_pos;
    }

    NormalizedSegment {
        folded,
        starts,
        ends,
    }
}

/// Folds a lexicon term or variant into canonical matching form (lowercase,
/// accents/ligatures/apostrophes/dashes normalized, whitespace collapsed).
pub fn fold_lexicon_key(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = true;
    for ch in input.chars() {
        if ch.is_whitespace() || ch == '\u{00A0}' {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
            continue;
        }
        prev_space = false;
        fold_char_into(ch, &mut out);
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn fold_char_into(ch: char, out: &mut String) {
    match ch {
        'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' | 'À' | 'Â' | 'Ä' | 'Á' | 'Ã' | 'Å' => out.push('a'),
        'ç' | 'Ç' => out.push('c'),
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => out.push('e'),
        'î' | 'ï' | 'í' | 'ì' | 'Î' | 'Ï' | 'Í' | 'Ì' => out.push('i'),
        'ñ' | 'Ñ' => out.push('n'),
        'ô' | 'ö' | 'ó' | 'ò' | 'õ' | 'Ô' | 'Ö' | 'Ó' | 'Ò' | 'Õ' => out.push('o'),
        'ù' | 'û' | 'ü' | 'ú' | 'Ù' | 'Û' | 'Ü' | 'Ú' => out.push('u'),
        'ÿ' | 'ý' | 'Ÿ' | 'Ý' => out.push('y'),
        'œ' | 'Œ' => out.push_str("oe"),
        'æ' | 'Æ' => out.push_str("ae"),
        '’' | '‘' | '‛' | '`' | '´' => out.push('\''),
        '‐' | '‑' | '‒' | '–' | '—' | '−' => out.push('-'),
        // Strip Unicode combining marks (e.g. decomposed NFD accents)
        c if is_combining_mark(c) => {}
        c => {
            for lc in c.to_lowercase() {
                out.push(lc);
            }
        }
    }
}

fn is_combining_mark(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0xFE20..=0xFE2F)
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric()
}

fn char_before(s: &str, byte_idx: usize) -> Option<char> {
    if byte_idx == 0 {
        None
    } else {
        s[..byte_idx].chars().next_back()
    }
}

fn char_at(s: &str, byte_idx: usize) -> Option<char> {
    if byte_idx >= s.len() {
        None
    } else {
        s[byte_idx..].chars().next()
    }
}

fn decode_entity_at(s: &str) -> Option<(char, usize)> {
    let semi = s.find(';')?;
    if semi == 0 || semi > 10 {
        return None;
    }
    let body = &s[1..semi];
    let ch = match body {
        "apos" | "#39" | "#x27" | "#X27" | "rsquo" | "lsquo" => '\'',
        "nbsp" | "#160" | "#xA0" | "#xa0" => '\u{00A0}',
        "amp" => '&',
        "quot" => '"',
        "lt" => '<',
        "gt" => '>',
        "ndash" => '–',
        "mdash" => '—',
        "laquo" => '«',
        "raquo" => '»',
        _ if body.starts_with("#x") || body.starts_with("#X") => {
            let code = u32::from_str_radix(&body[2..], 16).ok()?;
            char::from_u32(code)?
        }
        _ if body.starts_with('#') => {
            let code = body[1..].parse::<u32>().ok()?;
            char::from_u32(code)?
        }
        _ => return None,
    };
    Some((ch, semi + 1))
}

fn decode_basic_entities(raw: &str) -> String {
    if !raw.contains('&') {
        return raw.to_string();
    }
    let mut out = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut pos = 0usize;
    while pos < bytes.len() {
        if bytes[pos] == b'&'
            && let Some((ch, ent_len)) = decode_entity_at(&raw[pos..]) {
                out.push(ch);
                pos += ent_len;
                continue;
            }
        let c = raw[pos..].chars().next().unwrap();
        out.push(c);
        pos += c.len_utf8();
    }
    out
}

fn find_tag_end(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
        } else if b == b'>' {
            return i + 1;
        }
        i += 1;
    }
    bytes.len()
}

/// Nom de balise en minuscules ; le HTML généré l'est déjà : aucune allocation alors.
fn lower_tag_name(name: &str) -> std::borrow::Cow<'_, str> {
    if name.bytes().any(|b| b.is_ascii_uppercase()) {
        std::borrow::Cow::Owned(name.to_ascii_lowercase())
    } else {
        std::borrow::Cow::Borrowed(name)
    }
}

fn is_void_tag(name: &str) -> bool {
    matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input"
            | "link" | "meta" | "param" | "source" | "track" | "wbr"
    )
}

fn is_excluded_tag_name(name: &str) -> bool {
    matches!(
        name,
        "button" | "a" | "input" | "textarea" | "select" | "code" | "pre"
            | "script" | "style" | "svg" | "math" | "summary" | "figcaption"
    )
}

fn is_excluded_class(cls: &str) -> bool {
    matches!(
        cls,
        "math-tex"
            | "math-inline-rendered"
            | "math-display-shell"
            | "katex"
            | "math-blank"
            | "lex-item"
            | "lexicon-term"
            | "revision-purpose-badge"
            | "blk-tools"
            | "app-sol-summary"
            | "blk-focus-row"
    )
}

fn tag_has_excluded_attrs(attrs: &str) -> bool {
    if attrs.contains("data-lexicon-term=")
        || attrs.contains(r#"role="button""#)
        || attrs.contains("role='button'")
    {
        return true;
    }
    // Parse class="..." or class='...' using UTF-8-safe byte scanning
    let bytes = attrs.as_bytes();
    let mut i = 0usize;
    while i + 6 < bytes.len() {
        if bytes[i..].starts_with(b"class=")
            && (i == 0 || bytes[i - 1].is_ascii_whitespace())
        {
            let q = bytes[i + 6];
            if q == b'"' || q == b'\'' {
                let start = i + 7;
                if let Some(rel_end) = bytes[start..].iter().position(|&b| b == q) {
                    let class_val = &attrs[start..start + rel_end];
                    if class_val.split_whitespace().any(is_excluded_class) {
                        return true;
                    }
                    i = start + rel_end + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    false
}

fn update_exclude_depth(tag: &str, exclude_depth: &mut usize) {
    let inner = tag
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .unwrap_or("")
        .trim();
    if inner.is_empty() || inner.starts_with('!') || inner.starts_with('?') {
        return;
    }

    if let Some(rest) = inner.strip_prefix('/') {
        // Hors zone exclue, une balise fermante ne change rien : pas de travail inutile.
        if *exclude_depth > 0 {
            let name = lower_tag_name(rest.split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or(""));
            if !is_void_tag(&name) {
                *exclude_depth -= 1;
            }
        }
        return;
    }

    let self_closing = inner.ends_with('/');
    let mut parts = inner.splitn(2, |c: char| c.is_whitespace() || c == '/');
    let name = lower_tag_name(parts.next().unwrap_or(""));
    let attrs = parts.next().unwrap_or("");

    if self_closing || is_void_tag(&name) {
        return;
    }

    if *exclude_depth > 0 {
        *exclude_depth += 1;
    } else if is_excluded_tag_name(&name) || tag_has_excluded_attrs(attrs) {
        *exclude_depth = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_doc() -> Value {
        json!({
            "lexique": [
                { "term": "Intégrale", "arabic": "التكامل", "variants": ["intégrales"] },
                { "term": "Intégration par parties", "arabic": "المكاملة بالأجزاء", "variants": ["intégrations par parties"] },
                { "term": "Bornes", "arabic": "محدّات التكامل", "variants": ["borne"] },
                { "term": "Bornée", "arabic": "محدودة" },
                { "term": "Aire", "arabic": "مساحة", "variants": ["aires"] },
                { "term": "Unité d'aire", "arabic": "وحدة المساحة", "variants": ["unités d'aire", "u.a"] },
                { "term": "S'annule", "arabic": "ينعدم", "variants": ["s'annulent"] },
                { "term": "Justifier", "arabic": "تبرير / تعليل" },
                { "term": "Calculer", "arabic": "حساب" }
            ]
        })
    }

    #[test]
    fn highlights_longest_phrase_first_and_respects_entities() {
        let lex = CompiledLexicon::from_doc(&sample_doc()).unwrap();
        let html = r#"<p>Calculer l&#39;intégrale en unités d&#39;aire par intégration par parties.</p>"#;
        let out = lex.highlight_html(html);
        assert!(out.contains(r#"data-lex-fr="Calculer" data-lex-ar="حساب""#));
        assert!(out.contains(r#"data-lex-fr="intégrale" data-lex-ar="التكامل""#));
        assert!(out.contains(r#"data-lex-fr="unités d&#39;aire" data-lex-ar="وحدة المساحة""#));
        assert!(out.contains(r#"data-lex-fr="intégration par parties" data-lex-ar="المكاملة بالأجزاء""#));
    }

    #[test]
    fn respects_word_boundaries_and_distinguishes_borne_vs_bornee() {
        let lex = CompiledLexicon::from_doc(&sample_doc()).unwrap();
        let html = r#"<p>La fonction est bornée et on échange les bornes ; elle se calcule vite.</p>"#;
        let out = lex.highlight_html(html);
        assert!(out.contains(r#"data-lex-fr="bornée" data-lex-ar="محدودة""#));
        assert!(out.contains(r#"data-lex-fr="bornes" data-lex-ar="محدّات التكامل""#));
        // "calcule" must NOT match "Calculer"
        assert!(!out.contains(r#"data-lex-fr="calcule""#));
    }

    #[test]
    fn skips_katex_math_blanks_and_buttons() {
        let lex = CompiledLexicon::from_doc(&sample_doc()).unwrap();
        let html = r#"<p>Justifier que <span class="math-tex">aire</span> et <span class="math-blank"><span>borne</span></span> et <button>Calculer</button> qui s&#39;annule.</p>"#;
        let out = lex.highlight_html(html);
        assert!(out.contains(r#"data-lex-fr="Justifier" data-lex-ar="تبرير / تعليل""#));
        assert!(out.contains(r#"data-lex-fr="s&#39;annule" data-lex-ar="ينعدم""#));
        assert!(out.contains(r#"<span class="math-tex">aire</span>"#));
        assert!(out.contains(r#"<span class="math-blank"><span>borne</span></span>"#));
        assert!(out.contains(r#"<button>Calculer</button>"#));
    }

    #[test]
    fn handles_utf8_french_attributes_and_multibyte_prose_without_panicking() {
        let lex = CompiledLexicon::from_doc(&sample_doc()).unwrap();
        let html = r#"<div data-label="Définition — Intégrale…" title="Énoncé « clé »" class="bx"><p>« Calculer l’intégrale » — aire ≈ 2 u.a • bornes.</p></div>"#;
        let out = lex.highlight_html(html);
        assert!(out.contains(r#"data-lex-fr="Calculer""#));
        assert!(out.contains(r#"data-lex-fr="intégrale""#));
        assert!(out.contains(r#"data-lex-fr="aire""#));
        assert!(out.contains(r#"data-lex-fr="bornes""#));
    }
}
