//! Découpe d'un énoncé en questions, pour placer chaque figure près de la sienne.

use super::*;

pub(super) struct ListItemSpan {
    pub(super) start: usize,
    pub(super) end: usize,
}

pub(super) struct ListSpan {
    pub(super) open: String,
    pub(super) close_start: usize,
    pub(super) close_end: usize,
    pub(super) items: Vec<ListItemSpan>,
}

pub(super) fn find_top_level_lists(content: &str) -> Vec<ListSpan> {
    let mut lists: Vec<ListSpan> = Vec::new();
    let mut stack: Vec<ListSpan> = Vec::new();
    let mut i = 0;

    while i < content.len() {
        let rest = &content[i..];
        let open_len = if rest.starts_with("\\begin{enumerate}") {
            Some(17)
        } else if rest.starts_with("\\begin{itemize}") {
            Some(15)
        } else {
            None
        };
        if let Some(base_len) = open_len {
            let mut end = i + base_len;
            if content.as_bytes().get(end) == Some(&b'[')
                && let Some(rel) = content[end + 1..].find(']') {
                    end = end + 1 + rel + 1;
                }
            stack.push(ListSpan {
                open: content[i..end].to_string(),
                close_start: content.len(),
                close_end: content.len(),
                items: Vec::new(),
            });
            i = end;
            continue;
        }

        let close_len = if rest.starts_with("\\end{enumerate}") {
            Some(15)
        } else if rest.starts_with("\\end{itemize}") {
            Some(13)
        } else {
            None
        };
        if let Some(clen) = close_len {
            if let Some(mut span) = stack.pop() {
                span.close_start = i;
                span.close_end = i + clen;
                if stack.is_empty() {
                    lists.push(span);
                }
            }
            i += clen;
            continue;
        }

        if rest.starts_with("\\item")
            && !rest.as_bytes().get(5).copied().map(|b| b.is_ascii_alphabetic()).unwrap_or(false)
        {
            if stack.len() == 1
                && let Some(owner) = stack.last_mut() {
                    if let Some(prev) = owner.items.last_mut() {
                        prev.end = i;
                    }
                    owner.items.push(ListItemSpan {
                        start: i,
                        end: content.len(),
                    });
                }
            i += 5;
            continue;
        }

        let ch = rest.chars().next().unwrap();
        i += ch.len_utf8();
    }

    // Si une liste top-level n'était pas fermée, la conserver
    for span in stack.into_iter().take(1) {
        lists.push(span);
    }

    for list in &mut lists {
        for item in &mut list.items {
            if item.end == content.len() && list.close_start < content.len() {
                item.end = list.close_start;
            }
        }
    }
    lists
}

pub(super) fn split_at_question(content: &str, question_index: usize, relation: &str) -> Option<(String, String, usize)> {
    let lists = find_top_level_lists(content);
    let mut remaining = question_index;
    for list in lists {
        if remaining > list.items.len() {
            remaining -= list.items.len();
            continue;
        }
        if remaining == 0 {
            return None;
        }
        let item = list.items.get(remaining - 1)?;
        let close_tag = &content[list.close_start..list.close_end];
        if close_tag.is_empty() {
            return None;
        }
        if relation == "before" {
            let before = format!("{}{}", &content[..item.start], close_tag);
            let after = format!("{}{}", list.open, &content[item.start..]);
            return Some((before, after, remaining - 1));
        }
        let closes_here = item.end >= list.close_start;
        let tail = &content[if closes_here { list.close_end } else { item.end }..];
        let before = format!("{}{}", &content[..item.end], close_tag);
        let after = if closes_here {
            tail.to_string()
        } else {
            format!("{}{}", list.open, tail)
        };
        return Some((before, after, if closes_here { 0 } else { remaining }));
    }
    None
}

pub(super) fn drop_empty_lists(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let env = if rest.starts_with("\\begin{enumerate}") {
            Some(("enumerate", 17))
        } else if rest.starts_with("\\begin{itemize}") {
            Some(("itemize", 15))
        } else {
            None
        };
        if let Some((name, base_len)) = env {
            let mut cur = i + base_len;
            while cur < s.len() && matches!(s.as_bytes()[cur], b' ' | b'\t' | b'\r') {
                cur += 1;
            }
            if s.as_bytes().get(cur) == Some(&b'[')
                && let Some(rel) = s[cur + 1..].find(']') {
                    cur = cur + 1 + rel + 1;
                }
            while cur < s.len() && matches!(s.as_bytes()[cur], b' ' | b'\t' | b'\r') {
                cur += 1;
            }
            let close_tag = format!("\\end{{{name}}}");
            if s[cur..].starts_with(&close_tag) {
                i = cur + close_tag.len();
                continue;
            }
        }
        let ch = rest.chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out.trim().to_string()
}

pub fn slice_for_figures(content: &str, figures: &[Value]) -> Value {
    let mut ordered: Vec<Value> = figures
        .iter()
        .filter(|f| {
            f.get("src")
                .and_then(Value::as_str)
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false)
        })
        .cloned()
        .collect();
    ordered.sort_by_key(|f| f.get("targetItem").and_then(Value::as_i64).unwrap_or(1));

    let mut slices: Vec<(String, usize, Vec<Value>)> = Vec::new();
    let mut unplaced: Vec<Value> = Vec::new();
    let mut remaining = content.to_string();
    let mut emitted: usize = 0;

    for fig in ordered {
        let target = fig.get("targetItem").and_then(Value::as_i64).unwrap_or(1).max(1) as usize;
        let local = target as isize - emitted as isize;
        let pos = fig.get("position").and_then(Value::as_str).unwrap_or("top");
        let relation = if pos == "bottom" { "after" } else { "before" };

        if local <= 0 {
            if let Some(last) = slices.last_mut() {
                last.2.push(fig);
            } else {
                unplaced.push(fig);
            }
            continue;
        }
        match split_at_question(&remaining, local as usize, relation) {
            Some((before, after, list_start)) => {
                slices.push((drop_empty_lists(&before), emitted, vec![fig]));
                remaining = after;
                emitted += list_start;
            }
            None => unplaced.push(fig),
        }
    }
    slices.push((drop_empty_lists(&remaining), emitted, Vec::new()));

    let slices_json: Vec<Value> = slices
        .into_iter()
        .map(|(c, ls, figs)| {
            json!({
                "content": c,
                "listStart": ls,
                "figuresAfter": figs,
            })
        })
        .collect();

    json!({
        "ok": true,
        "engine": "math",
        "slices": slices_json,
        "unplaced": unplaced,
    })
}
