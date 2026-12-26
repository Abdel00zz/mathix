//! HTML escaping, URL encoding/decoding, SVG icons registry, and formatting helpers.

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn esc_attr(s: &str) -> String {
    esc(s)
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

pub fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3])
                && let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn fmt_time(secs: u64) -> String {
    let m = secs / 60;
    let s = secs % 60;
    format!("{m}:{s:02}")
}

/// Format horloge fixe : `MM:SS` sous 1 h, puis `H:MM:SS` au-delà.
pub fn fmt_clock(secs: u64) -> String {
    if secs >= 3600 {
        format!("{}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
    } else {
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }
}

/// Pastille de minuteur unifiée (.mx-timer) partagée par le Quiz, les Concours et les Épreuves.
pub fn render_timer_pill(
    id: &str,
    val_id: &str,
    value: &str,
    suffix: &str,
    state_cls: &str,
    aria_label: &str,
    extra_cls: &str,
) -> String {
    let extra = if extra_cls.is_empty() {
        String::new()
    } else {
        format!(" {extra_cls}")
    };
    let sub = if suffix.is_empty() {
        String::new()
    } else {
        format!(r##"<span class="mx-timer__sub" dir="ltr">{}</span>"##, esc(suffix))
    };
    format!(
        r##"<span class="mx-timer{extra}{state_cls}" id="{id}" role="timer" aria-label="{aria}" title="{aria}"><i class="mx-timer__dot" aria-hidden="true"></i><bdi id="{val_id}" class="mx-timer__val" dir="ltr">{val}</bdi>{sub}</span>"##,
        id = esc_attr(id),
        val_id = esc_attr(val_id),
        aria = esc_attr(aria_label),
        val = esc(value),
    )
}

pub fn fmt_pct(n: f64) -> String {
    format!("{}\u{00a0}%", n.round() as i64)
}

pub fn format_class_name(id: &str) -> String {
    match id {
        "tronc-commun-sc" => "Tronc Commun Scientifique".into(),
        "1ere-annee-college" => "1re année collégiale".into(),
        "2eme-annee-college" => "2e année collégiale".into(),
        "3eme-annee-college" => "3e année collégiale".into(),
        "1ere-bac-sc-ex" => "1re Bac Sciences Expérimentales".into(),
        "1ere-bac-sc-math" => "1re Bac Sciences Mathématiques".into(),
        "2eme-bac-sc-ex" => "2e Bac Sciences Expérimentales".into(),
        "2eme-bac-sc-math" => "2e Bac Sciences Mathématiques".into(),
        other => other.replace('-', " "),
    }
}

pub fn format_class_short(id: &str) -> String {
    match id {
        "tronc-commun-sc" => "Tronc Commun Sc.".into(),
        "1ere-annee-college" => "1re AC".into(),
        "2eme-annee-college" => "2e AC".into(),
        "3eme-annee-college" => "3e AC".into(),
        "1ere-bac-sc-ex" => "1re Bac Sc. Ex.".into(),
        "1ere-bac-sc-math" => "1re Bac Sc. Math".into(),
        "2eme-bac-sc-ex" => "2e Bac Sc. Ex.".into(),
        "2eme-bac-sc-math" => "2e Bac Sc. Math".into(),
        other => format_class_name(other),
    }
}

pub fn icon_path(name: &str) -> &'static str {
    match name {
        // ── Contrôles & flèches de précision ─────────────────────────────────
        "xmark" => r#"<g transform="scale(1.2)"><path d="M5.25 5.25l9.5 9.5M14.75 5.25l-9.5 9.5"/></g>"#,
        "chevron-down" => r#"<g transform="scale(1.2)"><path d="M5.5 8l4.5 4.5L14.5 8"/></g>"#,
        "chevron-up" => r#"<path d="M6 15l6-6 6 6"/>"#,
        "chevron-left" => r#"<path d="M14.5 6.5L9 12l5.5 5.5"/>"#,
        "chevron-right" => r#"<path d="M9.5 6.5L15 12l-5.5 5.5"/>"#,
        "arrow-up" => r#"<path d="M12 19V5M6 11l6-6 6 6"/>"#,
        "arrow-left" => r#"<path d="M19 12H5M11 6l-6 6 6 6"/>"#,
        "expand" => r#"<path d="M15 4h5v5M9 20H4v-5M20 4l-6.5 6.5M4 20l6.5-6.5"/>"#,
        "check" => r#"<path d="M4.5 12.75l4.75 4.75L19.5 7.25"/>"#,
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "menu" => r#"<path d="M4 7h16M4 12h12M4 17h16"/>"#,
        "more-vertical" => r#"<circle cx="12" cy="5.5" r="1.4" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.4" fill="currentColor" stroke="none"/><circle cx="12" cy="18.5" r="1.4" fill="currentColor" stroke="none"/>"#,

        // ── Barre latérale élève (trait fin) ──────────────────────────────────
        "panel-left-close" => r#"<rect x="3.25" y="4.25" width="17.5" height="15.5" rx="2.5"/><path d="M9.5 4.25v15.5"/><path d="M16 9.5L13.5 12l2.5 2.5"/>"#,
        "panel-left-open" => r#"<rect x="3.25" y="4.25" width="17.5" height="15.5" rx="2.5"/><path d="M9.5 4.25v15.5"/><path d="M13.5 9.5L16 12l-2.5 2.5"/>"#,
        "compass" => r#"<circle cx="12" cy="12" r="9"/><path d="M15.8 8.2l-2.15 5.45-5.45 2.15 2.15-5.45 5.45-2.15Z"/><circle cx="12" cy="12" r="1.05" fill="currentColor" stroke="none"/>"#,
        "question-circle" => r#"<g transform="scale(1.2)"><circle cx="10" cy="10" r="7.25"/><path d="M7.95 8.05a2.1 2.1 0 1 1 3.15 1.8c-.75.45-1.1.85-1.1 1.6M10 13.7v.05"/></g>"#,
        "settings" => r#"<circle cx="12" cy="12" r="3.25"/><path d="M19.35 14.9a1.6 1.6 0 0 0 .32 1.76l.05.05a1.88 1.88 0 1 1-2.66 2.66l-.05-.05a1.6 1.6 0 0 0-1.76-.32 1.6 1.6 0 0 0-.96 1.46v.08a1.88 1.88 0 1 1-3.76 0v-.08a1.6 1.6 0 0 0-1-1.46 1.6 1.6 0 0 0-1.76.32l-.05.05a1.88 1.88 0 1 1-2.66-2.66l.05-.05a1.6 1.6 0 0 0 .32-1.76 1.6 1.6 0 0 0-1.46-.96h-.08a1.88 1.88 0 1 1 0-3.76h.08a1.6 1.6 0 0 0 1.46-1 1.6 1.6 0 0 0-.32-1.76l-.05-.05a1.88 1.88 0 1 1 2.66-2.66l.05.05a1.6 1.6 0 0 0 1.76.32h.08a1.6 1.6 0 0 0 .92-1.46v-.08a1.88 1.88 0 1 1 3.76 0v.08a1.6 1.6 0 0 0 .96 1.46 1.6 1.6 0 0 0 1.76-.32l.05-.05a1.88 1.88 0 1 1 2.66 2.66l-.05.05a1.6 1.6 0 0 0-.32 1.76v.08a1.6 1.6 0 0 0 1.46.92h.08a1.88 1.88 0 1 1 0 3.76h-.08a1.6 1.6 0 0 0-1.46 1Z"/>"#,

        // ── Admin & navigation (trait fin) ─────────────────────
        "chart" => r#"<path d="M3.5 19.5h17"/><path d="M4.75 19.5v-5.5a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v5.5"/><path d="M9.75 19.5v-9.5a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v9.5"/><path d="M14.75 19.5v-14a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v14"/>"#,
        "target" => r#"<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="5.25"/><circle cx="12" cy="12" r="1.75" fill="currentColor" stroke="none"/>"#,
        "history" => r#"<path d="M4 9.5H7.75V5.75"/><path d="M4.5 9.5a8.25 8.25 0 1 1 .4 6.1"/><path d="M12.25 7.75v4.5l3.25 1.85"/>"#,
        "clock" => r#"<g transform="scale(1.2)"><circle cx="10" cy="11" r="6.25"/><path d="M10 7.75V11l2.1 1.5M8.25 2.75h3.5"/></g>"#,
        "edit" => r#"<g transform="scale(1.2)"><path d="M3.75 16.25l.85-3.5 8.35-8.35a1.55 1.55 0 0 1 2.2 0l.45.45a1.55 1.55 0 0 1 0 2.2L7.25 15.4zM11.4 5.95l2.65 2.65"/></g>"#,
        "database" => r#"<ellipse cx="12" cy="6" rx="7.75" ry="2.75"/><path d="M4.25 6v12c0 1.52 3.47 2.75 7.75 2.75s7.75-1.23 7.75-2.75V6"/><path d="M4.25 12c0 1.52 3.47 2.75 7.75 2.75s7.75-1.23 7.75-2.75"/>"#,
        "upload" => r#"<path d="M8 17.5H6.5a4 4 0 0 1-.4-7.98A5.5 5.5 0 0 1 16.85 8.1a3.75 3.75 0 0 1 .65 7.44H16"/><path d="M12 20v-7.5m0 0-2.75 2.75M12 12.5l2.75 2.75"/>"#,
        "users" => r#"<circle cx="9.25" cy="8.5" r="3.4"/><path d="M3 19.25c1.15-3 3.45-4.5 6.25-4.5s5.1 1.5 6.25 4.5"/><circle cx="16.75" cy="9.5" r="2.6"/><path d="M15.75 15.1c2.35.3 4.25 1.65 5.25 4.15"/>"#,
        "external" => r#"<path d="M14.5 4h5.5v5.5M11.5 12.5L20 4"/><path d="M17.5 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8.5a2 2 0 0 1 2-2h5"/>"#,
        "shield" => r#"<path d="M12 2.75l7.5 2.85v5.9c0 4.85-3.2 8.45-7.5 9.75-4.3-1.3-7.5-4.9-7.5-9.75V5.6L12 2.75Z"/><path d="M9.1 12.1l2.1 2.15 3.95-4.25"/>"#,
        "logout" => r#"<path d="M10.5 20.5H6a1.75 1.75 0 0 1-1.75-1.75V5.25A1.75 1.75 0 0 1 6 3.5h4.5"/><path d="M15.5 16l4-4-4-4M19.5 12h-9"/>"#,
        "sun" => r#"<circle cx="12" cy="12" r="4.35"/><path d="M12 2.25v2.2M12 19.55v2.2M4.93 4.93l1.56 1.56M17.51 17.51l1.56 1.56M2.25 12h2.2M19.55 12h2.2M4.93 19.07l1.56-1.56M17.51 6.49l1.56-1.56"/>"#,
        "moon" => r#"<circle cx="12" cy="12" r="8.75"/><path d="M12 3.25a8.75 8.75 0 0 1 0 17.5Z" fill="currentColor" stroke="none"/>"#,
        "globe" => r#"<circle cx="12" cy="12" r="8.75"/><ellipse cx="12" cy="12" rx="3.9" ry="8.75"/><path d="M3.6 9.25h16.8M3.6 14.75h16.8"/>"#,

        // ── Contenu, Studio, impression & état (trait fin) ─────────────
        "circle-check" => r#"<circle cx="12" cy="12" r="9"/><path d="M8.25 12.4l2.55 2.55L16.25 9.25"/>"#,
        "circle-xmark" => r#"<circle cx="12" cy="12" r="9"/><path d="M9 9l6 6M15 9l-6 6"/>"#,
        "book-open" => r#"<g transform="scale(1.2)"><path d="M10 5.7C8.3 4.6 6.2 4.1 3.7 4.2a.95.95 0 0 0-.95.95v9.1c0 .55.45.95 1 .95 2.45-.05 4.55.45 6.25 1.55 1.7-1.1 3.8-1.6 6.25-1.55a.95.95 0 0 0 1-.95v-9.1a.95.95 0 0 0-.95-.95C13.8 4.1 11.7 4.6 10 5.7zM10 5.7v11.05"/></g>"#,
        "print" => r#"<path d="M6.75 8.5V4a1 1 0 0 1 1-1h8.5a1 1 0 0 1 1 1v4.5"/><path d="M6.75 16.75H4.25a1.5 1.5 0 0 1-1.5-1.5v-5.25a1.5 1.5 0 0 1 1.5-1.5h15.5a1.5 1.5 0 0 1 1.5 1.5v5.25a1.5 1.5 0 0 1-1.5 1.5h-2.5"/><rect x="6.75" y="13.75" width="10.5" height="6.5" rx="1.25"/><path d="M9.5 16.5h5"/><circle cx="17.5" cy="11.25" r=".95" fill="currentColor" stroke="none"/>"#,
        "file" => r#"<g transform="scale(1.2)"><path d="M11.75 2.75H6.25a1.75 1.75 0 0 0-1.75 1.75v11a1.75 1.75 0 0 0 1.75 1.75h7.5a1.75 1.75 0 0 0 1.75-1.75v-9zM11.75 2.75v2.5a1.25 1.25 0 0 0 1.25 1.25h2.5M7.5 10.25h5M7.5 13.25h3"/></g>"#,
        "trash" => r#"<path d="M4.5 6.75h15M9.5 6.75V5c0-.7.55-1.25 1.25-1.25h2.5c.7 0 1.25.55 1.25 1.25v1.75M6.75 6.75l.95 13.5a1.5 1.5 0 0 0 1.5 1.25h5.6a1.5 1.5 0 0 0 1.5-1.25l.95-13.5M10 10.75v6.75M14 10.75v6.75"/>"#,
        "square-root" => r#"<path d="M3 13h2.5l2.2 6.5L12 4.25h9"/>"#,
        "calculator" => r#"<rect x="5" y="3.25" width="14" height="17.5" rx="2.25"/><rect x="7.75" y="6" width="8.5" height="3.25" rx=".8"/><path d="M8.5 12.75h.01M12 12.75h.01M15.5 12.75h.01M8.5 16.25h.01M12 16.25h.01M15.5 16.25h.01"/>"#,
        "eye" => r#"<path d="M2.25 12S5.9 5.75 12 5.75 21.75 12 21.75 12 18.1 18.25 12 18.25 2.25 12 2.25 12Z"/><circle cx="12" cy="12" r="3"/>"#,
        "eye-off" => r#"<path d="M3.2 3.2l17.6 17.6"/><path d="M10.4 5.9A9.7 9.7 0 0 1 12 5.75C18.1 5.75 21.75 12 21.75 12a16.8 16.8 0 0 1-3.15 3.85"/><path d="M14.1 14.1A2.85 2.85 0 0 1 9.9 9.9"/><path d="M6.4 7.7A16.5 16.5 0 0 0 2.25 12S5.9 18.25 12 18.25c1.55 0 2.95-.32 4.2-.85"/>"#,
        "save" => r#"<path d="M5.25 3.5h10.75L20.5 8v11.75a1 1 0 0 1-1 1h-14.25a1 1 0 0 1-1-1V4.5a1 1 0 0 1 1-1Z"/><path d="M8 3.5V8h7V3.5M8 20.75v-6.5h8v6.5"/>"#,
        "warning" => r#"<path d="M12 3.5L21.5 19.75H2.5L12 3.5Z"/><path d="M12 10v4.25"/><circle cx="12" cy="16.9" r=".95" fill="currentColor" stroke="none"/>"#,
        "list" => r#"<path d="M8.5 6.5h11.5M8.5 12h11.5M8.5 17.5h11.5"/><circle cx="4.5" cy="6.5" r="1" fill="currentColor" stroke="none"/><circle cx="4.5" cy="12" r="1" fill="currentColor" stroke="none"/><circle cx="4.5" cy="17.5" r="1" fill="currentColor" stroke="none"/>"#,
        "folder" => r#"<path d="M3.5 6.5A1.5 1.5 0 0 1 5 5h4.5l2 2.5H19a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 18Z"/>"#,
        "key" => r#"<circle cx="8.25" cy="15.5" r="4.25"/><path d="M11.35 12.4L20.5 3.25M17.25 6.5l2.75 2.75M14.75 9l2 2"/>"#,
        "refresh" => r#"<path d="M19.75 5.5v4.75H15"/><path d="M19.2 10.25a7.75 7.75 0 1 0 .55 3"/>"#,
        "info" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 11.25v4.75"/><circle cx="12" cy="8.2" r="1" fill="currentColor" stroke="none"/>"#,
        "lock" => r#"<rect x="4" y="10" width="16" height="11" rx="3.5"/><path d="M7.75 10V7a4.25 4.25 0 0 1 8.5 0v3"/><circle cx="12" cy="14.75" r="1.45" fill="currentColor" stroke="none"/><path d="M12 16v2.1"/>"#,
        "lock-open" => r#"<rect x="4" y="10" width="16" height="11" rx="3.5"/><path d="M7.75 10V6.85a4.25 4.25 0 0 1 7.95-2.1"/><circle cx="12" cy="14.75" r="1.45" fill="currentColor" stroke="none"/><path d="M12 16v2.1"/>"#,
        "image" => r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2.25"/><circle cx="9" cy="9.5" r="1.5"/><path d="M20.5 16l-5-5-9 8.5"/>"#,
        "copy" => r#"<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15H4a1.5 1.5 0 0 1-1.5-1.5v-9A1.5 1.5 0 0 1 4 3h9a1.5 1.5 0 0 1 1.5 1.5V5"/>"#,
        "sparkles" => r#"<path d="M12 3l1.75 4.95L18.75 9.7l-5 1.75L12 16.5l-1.75-5.05-5-1.75 5-1.75Z"/><path d="M18.5 15.5l.7 2.1 2.1.7-2.1.7-.7 2.1-.7-2.1-2.1-.7 2.1-.7Z"/>"#,
        "download" => r#"<path d="M12 3.75v10.75m0 0-3.75-3.75M12 14.5l3.75-3.75"/><path d="M4.25 17.5v1.75a1.5 1.5 0 0 0 1.5 1.5h12.5a1.5 1.5 0 0 0 1.5-1.5V17.5"/>"#,
        "sliders" => r#"<g transform="scale(1.2)"><path d="M3 6.5h6.25M13.25 6.5H17M3 13.5h3.75M10.75 13.5H17"/><circle cx="11.25" cy="6.5" r="2"/><circle cx="8.75" cy="13.5" r="2"/></g>"#,
        "monitor" => r#"<rect x="3.25" y="4.25" width="17.5" height="11.5" rx="2"/><path d="M8 19.75h8M12 15.75v4"/>"#,
        "grid" => r#"<rect x="3.75" y="3.75" width="7" height="7" rx="1.5"/><rect x="13.25" y="3.75" width="7" height="7" rx="1.5"/><rect x="3.75" y="13.25" width="7" height="7" rx="1.5"/><rect x="13.25" y="13.25" width="7" height="7" rx="1.5"/>"#,
        "search" => r#"<circle cx="10.75" cy="10.75" r="6.75"/><path d="M20 20l-4.4-4.4"/>"#,
        "graduation" => r#"<path d="M2.5 9.5L12 5l9.5 4.5L12 14 2.5 9.5Z"/><path d="M6 11.3v4.7c0 1.4 2.7 2.8 6 2.8s6-1.4 6-2.8v-4.7"/><path d="M21 10v5"/>"#,
        "bell" => r#"<path d="M6 9.5a6 6 0 0 1 12 0c0 5 2 6.5 2 6.5H4s2-1.5 2-6.5Z"/><path d="M9.8 19a2.4 2.4 0 0 0 4.4 0"/>"#,
        "trophy" => r#"<g transform="scale(1.2)"><path d="M6 3.25h8v4.5a4 4 0 0 1-8 0zM6 4.75H3.25v.9A2.85 2.85 0 0 0 6.1 8.5M14 4.75h2.75v.9A2.85 2.85 0 0 1 13.9 8.5M10 11.75v2.75M6.75 16.75h6.5a2.25 2.25 0 0 0-2.25-2.25H9a2.25 2.25 0 0 0-2.25 2.25z"/></g>"#,
        // ── Maquette : rubriques et activités de l'accueil ──
        "quiz" => r#"<g transform="scale(1.2)"><path d="M3 6.25l1.5 1.5 2.9-3.25M10.75 6.25h6.25M10.75 13.75h6.25"/><circle cx="5.1" cy="13.75" r="2"/></g>"#,
        "lightbulb" => r#"<g transform="scale(1.2)"><path d="M7.6 14.25c0-1.3-.65-1.95-1.35-2.75a4.95 4.95 0 1 1 7.5 0c-.7.8-1.35 1.45-1.35 2.75zM8.25 17h3.5"/></g>"#,
        "courbe" => r#"<g transform="scale(1.2)"><path d="M3.25 3.25v11.75a1.75 1.75 0 0 0 1.75 1.75h11.75M6.25 13.25c2.6 0 2.65-7 5.25-7s2.6 4 5.25 4"/></g>"#,
        "algebre" => r#"<g transform="scale(1.2)"><path d="M10 3L2.9 13.25 10 17l7.1-3.75zM10 3v14"/></g>"#,
        "hasard" => r#"<g transform="scale(1.2)"><rect x="3.25" y="3.25" width="13.5" height="13.5" rx="3"/><path stroke-width="2" d="M7 7v.01M10 10v.01M13 13v.01"/></g>"#,
        "arrow-right" => r#"<g transform="scale(1.2)"><path d="M4 10h12M11.5 5.5L16 10l-4.5 4.5"/></g>"#,
        "code" => r#"<path d="M8.5 8l-4 4 4 4M15.5 8l4 4-4 4M13.5 5l-3 14"/>"#,
        _ => r#"<circle cx="12" cy="12" r="9"/><path d="M9.4 9.5a2.65 2.65 0 0 1 5.15.85c0 1.45-1.95 1.95-2.55 2.95v.45"/><circle cx="12" cy="16.7" r="1.05" fill="currentColor" stroke="none"/>"#,
    }
}

pub fn icon(name: &str, size: u32, cls: &str) -> String {
    let p = icon_path(name);
    let cls_attr = if cls.is_empty() {
        r#" class="mx-ico""#.to_string()
    } else {
        format!(r#" class="mx-ico {}""#, esc_attr(cls))
    };
    format!(
        r#"<svg{cls_attr} xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" shape-rendering="geometricPrecision" width="{size}" height="{size}" aria-hidden="true" style="width:{size}px;height:{size}px">{p}</svg>"#
    )
}

/// Version des icônes (cache-bust partagé avec le manifeste et index.html).
pub const ICON_V: &str = "20261211";

/// Logo de l'app : l'icône officielle (public/icon-*.png), servie à la bonne
/// résolution selon la densité de l'écran (srcset), affichée à `px` pixels CSS.
pub fn brand_logo_html(px: u32, cls: &str) -> String {
    let extra = if cls.is_empty() { String::new() } else { format!(" {}", esc_attr(cls)) };
    let v = ICON_V;
    format!(
        r#"<img class="mx-logo{extra}" src="/public/icon-192.png?v={v}" srcset="/public/icon-192.png?v={v} 192w, /public/icon-384.png?v={v} 384w, /public/icon-512.png?v={v} 512w" sizes="{px}px" width="{px}" height="{px}" alt="Mathix" decoding="async" draggable="false">"#
    )
}

/// Logo gravé « Mathix » : trois calques teintés par masque (lettres, α rouge, point),
/// commun à la page de connexion et aux écrans de chargement.
pub const BRAND_GLYPH: &str = r#"<span class="mx-glyph" role="img" aria-label="Mathix"><i class="mx-glyph-ink"></i><i class="mx-glyph-alpha"></i><i class="mx-glyph-dot"></i></span>"#;

/// Calligraphie d'un écran d'attente : une par famille de pages, l'élève la reconnaît.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qalam {
    /// Classes et programme : « et dis : Seigneur, accrois mes connaissances ».
    TaHa,
    /// Révisions : « lis, au nom de ton Seigneur qui a créé ».
    Iqra,
    /// Exercices et épreuves : proverbe « cherchez le savoir du berceau à la tombe ».
    Ilm,
    /// Quiz : « sont-ils égaux, ceux qui savent et ceux qui ne savent pas ».
    Zumar,
}

impl Qalam {
    /// Nom du tracé (assets/js/qalam-traces.json), traduction et source affichées.
    const fn textes(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::TaHa => (
                "taha",
                "Say, <em>“My Lord, increase me in knowledge.”</em>",
                "<span>Surat Ta-Ha</span><i></i><span>Ayah 114</span>",
            ),
            Self::Iqra => (
                "iqra",
                "<em>“Read in the name of your Lord who created.”</em>",
                "<span>Surat Al-‘Alaq</span><i></i><span>Ayah 1</span>",
            ),
            Self::Ilm => (
                "ilm",
                "<em>Seek knowledge from the cradle to the grave.</em>",
                "<span>Arabic proverb</span>",
            ),
            Self::Zumar => (
                "zumar",
                "Say, <em>“Are those who know equal to those who do not know”</em>",
                "<span>Surat Az-Zumar</span><i></i><span>Ayah 9</span>",
            ),
        }
    }
}

/// Scène d'attente : la calligraphie est dessinée par assets/js/qalam-encre.js, le reste par
/// assets/css/qalam.css. Un lecteur d'écran n'entend que `label`.
pub fn attente(qalam: Qalam, label: &str) -> String {
    let (nom, sens, source) = qalam.textes();
    let mut rosace = String::new();
    for k in 0..8 {
        rosace.push_str(&format!(
            r#"<path transform="rotate({})" d="M0-49 13.5-35.5 5.6-16.3 0-10.7-5.6-16.3-13.5-35.5Z"/>"#,
            k * 45
        ));
    }
    let jauge: String = (0..7).map(|k| format!(r#"<i style="--k:{k}"></i>"#)).collect();
    format!(
        r#"<div class="mx-qalam" data-q="{nom}" aria-hidden="true"><div class="qm-papier"><i></i><i></i></div><div class="qm-scene"><svg class="qm-rosace" viewBox="-50 -50 100 100">{rosace}<path d="M0-7 7 0 0 7-7 0Z"/></svg><canvas class="qm-verset"></canvas><p class="qm-sens" lang="en" dir="ltr">{sens}</p><p class="qm-source" lang="en" dir="ltr">{source}</p></div><div class="qm-pied" dir="rtl"><div class="qm-jauge">{jauge}</div><p class="qm-etat" lang="ar">جارٍ التحميل</p></div></div><p class="sr-only">{}</p>"#,
        esc(label)
    )
}

/// Page intermédiaire affichée pendant qu'un document arrive. Une fiche, un quiz ou un exercice
/// l'a tout de suite ; une liste (`data-doux`) après un court délai, pour ne pas clignoter
/// quand elle est déjà en cache (assets/js/stage.js).
pub fn loader_page(qalam: Qalam, label: &str) -> String {
    format!(
        r#"<main class="page-main page-main--loading"><div class="mx-loader"{} role="status" aria-live="polite">{}</div></main>"#,
        if matches!(qalam, Qalam::TaHa) { " data-doux" } else { "" },
        attente(qalam, label)
    )
}

/// Conteneur typographique Mathix sans cadre (libre sur le fond peint Houdini paint(fleck)).
pub fn brand_art_badge(inner_html: &str, extra_cls: &str) -> String {
    let cls_attr = if extra_cls.is_empty() {
        "mx-art-badge".to_string()
    } else {
        format!("mx-art-badge {}", esc_attr(extra_cls))
    };
    format!(r##"<span class="{cls_attr}">{inner_html}</span>"##)
}

/// Sélecteur chromatique de langue (capsule liquide FR ↔ العربية sans icône planète)
/// réservé exclusivement à la page de connexion (`#/connexion`).
pub fn lang_selector_capsule(is_ar: bool) -> String {
    let lang_attr = if is_ar { "ar" } else { "fr" };
    let group_aria = if is_ar { "لغة المنصة" } else { "Langue de la plateforme" };
    let fr_cls = if !is_ar { " is-active" } else { "" };
    let ar_cls = if is_ar { " is-active" } else { "" };
    let act_set_lang = crate::actions::data_action(crate::actions::Action::SetLang);
    format!(
        r##"<div class="mx-lang-capsule" role="radiogroup" aria-label="{group_aria}" data-lang-capsule="1" data-lang="{lang_attr}" dir="ltr"><div class="mx-lang-rail"><span class="mx-lang-glider" aria-hidden="true"></span><button type="button" class="mx-lang-pill{fr_cls}" role="radio" aria-checked="{is_fr}" {act_set_lang} data-lang="fr" lang="fr">FR</button><button type="button" class="mx-lang-pill ar-auto{ar_cls}" role="radio" aria-checked="{is_ar}" {act_set_lang} data-lang="ar" lang="ar">العربية</button></div></div>"##,
        is_fr = !is_ar,
    )
}

/// Bouton moderne de bascule clair / sombre à morphing éclipse (lune ↔ soleil à 8 rayons)
/// couplé à la transition circulaire View Transition API depuis le centre du bouton.
pub fn theme_toggle_button(is_dark: bool, label: &str, id_attr: &str) -> String {
    let id_part = if id_attr.is_empty() {
        String::new()
    } else {
        format!(r##" id="{}""##, esc_attr(id_attr))
    };
    let lbl = esc_attr(label);
    let theme_icon = icon(if is_dark { "sun" } else { "moon" }, 18, "");
    let act_sb_theme = crate::actions::data_action(crate::actions::Action::SbTheme);
    format!(
        r##"<button type="button" class="hero-theme-btn"{id_part} {act_sb_theme} data-theme-toggle="1" data-dark="{is_dark}" aria-pressed="{is_dark}" aria-label="{lbl}" title="{lbl}"><span class="theme-icon" data-theme-icon="1">{theme_icon}</span></button>"##,
    )
}

/// Variante compacte (34px) du bouton éclipse pour les barres d’exercices et d’outils.
pub fn theme_toggle_button_compact(is_dark: bool, label: &str) -> String {
    let lbl = esc_attr(label);
    let theme_icon = icon(if is_dark { "sun" } else { "moon" }, 18, "");
    let act_toggle_theme = crate::actions::data_action(crate::actions::Action::ToggleTheme);
    format!(
        r##"<button type="button" class="hero-theme-btn hero-theme-btn--sm" {act_toggle_theme} data-theme-toggle="1" data-dark="{is_dark}" aria-pressed="{is_dark}" aria-label="{lbl}" title="{lbl}"><span class="theme-icon" data-theme-icon="1">{theme_icon}</span></button>"##,
    )
}

pub fn render_difficulty_stars(difficulty: Option<&str>, stars_opt: Option<u64>, label_opt: Option<&str>) -> String {
    let norm = |raw: &str| -> Option<(u64, &'static str)> {
        let d = raw.trim().to_lowercase();
        if d.is_empty() {
            return None;
        }
        if d.contains("difficile")
            || d.contains("hard")
            || d.contains("avanc")
            || d.contains("soutenu")
            || d.contains("exigeant")
            || d.contains("expert")
            || d.contains("olymp")
            || d.contains("concours")
            || d == "4"
            || d == "5"
        {
            Some((3, "Difficile"))
        } else if d.contains("moyen")
            || d.contains("medium")
            || d.contains("interm")
            || d.contains("standard")
            || d.contains("correct")
            || d == "2"
        {
            Some((2, "Moyen"))
        } else if d.contains("facile")
            || d.contains("easy")
            || d.contains("simple")
            || d.contains("base")
            || d.contains("debut")
            || d.contains("début")
            || d.contains("abord")
            || d.contains("access")
            || d == "1"
        {
            Some((1, "Facile"))
        } else if d == "3" {
            Some((3, "Difficile"))
        } else {
            None
        }
    };
    let (stars, label) = label_opt
        .and_then(norm)
        .or_else(|| difficulty.and_then(norm))
        .or_else(|| {
            stars_opt.filter(|&v| v > 0).map(|n| match n {
                1 | 2 => (1, "Facile"),
                3 => (2, "Moyen"),
                _ => (3, "Difficile"),
            })
        })
        .unwrap_or((0, ""));
    if stars == 0 {
        return String::new();
    }
    // Étoiles vectorielles : nettes à toute échelle, pleines ou au trait.
    let mut dots = String::new();
    for i in 1..=3 {
        dots.push_str(&format!(
            r#"<svg class="exo-star{}" viewBox="0 0 16 16" aria-hidden="true" focusable="false"><path d="M8 1.35l1.98 4.1 4.52.62-3.29 3.13.8 4.47L8 11.55l-4.01 2.12.8-4.47L1.5 6.07l4.52-.62z"/></svg>"#,
            if i <= stars { " is-on" } else { "" }
        ));
    }
    format!(
        r#"<span class="exo-stars" title="Difficulté : {}" aria-label="Difficulté : {}">{}</span>"#,
        esc_attr(label),
        esc_attr(label),
        dots
    )
}

pub fn dir_of_path(path: &str) -> String {
    let clean = path.trim_start_matches('/');
    match clean.rfind('/') {
        Some(idx) => clean[..idx].to_string(),
        None => String::new(),
    }
}

pub fn search_matches(text: &str, query: &str) -> bool {
    let q_norm = math_engine::answer::norm_answer(query);
    if q_norm.is_empty() {
        return true;
    }
    let hay = math_engine::answer::norm_answer(&math_engine::analyze::plain_title(text));
    q_norm.split_whitespace().all(|tok| hay.contains(tok))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_thin_line_svgs_without_tint_layer() {
        let names = [
            "panel-left-close", "panel-left-open", "compass", "question-circle", "settings", "sliders",
            "chart", "edit", "upload", "shield", "moon", "logout", "book-open", "quiz", "file", "trophy",
            "lightbulb", "courbe", "algebre", "hasard", "arrow-right", "chevron-down", "xmark",
        ];
        for name in names {
            let svg = icon(name, 20, "");
            assert!(svg.starts_with(r#"<svg class="mx-ico""#), "bad svg start for {name}");
            assert!(svg.ends_with("</svg>"), "bad svg end for {name}");
            assert!(svg.contains(r#"viewBox="0 0 24 24""#), "missing viewBox for {name}");
            assert!(!svg.contains("ico-duo"), "tint layer left in {name}");
            assert_ne!(icon_path(name), icon_path("?inconnu?"), "{name} falls back to the default icon");
        }
        // Les dessins repris de la maquette sont tracés sur une grille de 20 et agrandis.
        assert!(icon("quiz", 20, "").contains(r#"<g transform="scale(1.2)">"#));
        let extra_cls = icon("compass", 18, "custom-cls");
        assert!(extra_cls.contains(r#"class="mx-ico custom-cls""#));
    }

    #[test]
    fn la_page_d_attente_porte_son_dessin_et_un_texte_echappe() {
        let html = loader_page(Qalam::Iqra, "Chargement <fiche>…");
        assert!(html.contains(r#"class="mx-loader" role="status""#));
        assert!(html.contains(r#"data-q="iqra" aria-hidden="true""#) && html.contains("<canvas"));
        // Le texte dicté par le professeur, au signe près.
        assert!(html.contains("“Read in the name of your Lord who created.”"));
        // Seules les listes attendent un instant avant de montrer leur écran.
        assert!(!html.contains("data-doux"));
        assert!(loader_page(Qalam::TaHa, "Classes").contains(r#"class="mx-loader" data-doux role="status""#));
        let quiz = loader_page(Qalam::Zumar, "Quiz");
        assert!(quiz.contains("those who do not know”") && !quiz.contains('?'));
        assert!(html.contains("Chargement &lt;fiche&gt;…"));
    }
}
