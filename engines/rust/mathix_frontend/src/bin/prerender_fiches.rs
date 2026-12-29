//! Native build-time static HTML generator for Mathix revision fiches.
//!
//! Uses typed `models::{RootManifest, ClassManifest}`, auto-escaping `maud::html!`,
//! and `mathix_frontend::views::revision::render_revision_static_article` directly
//! in native code to emit SEO-indexable HTML5 pages under `public/fiches/`, a directory
//! index at `public/fiches/index.html`, a shared lightweight KaTeX/blank hydration script
//! at `public/fiches/hydrate.js`, and `public/sitemap.xml`.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use maud::{html, PreEscaped, DOCTYPE};
use serde_json::{json, Map, Value};

use mathix_frontend::html::{esc, format_class_name, icon};
use mathix_frontend::math_html::render_inline_title;
use mathix_frontend::models::{parse_json_stripped, ClassManifest, RootManifest};
use mathix_frontend::views::express::{render_express_view, ExpressPage};
use mathix_frontend::views::revision::{render_revision_static_article, StaticRevisionOutput};

const SITE_ORIGIN: &str = "https://mathix-eight.vercel.app";

struct GeneratedFiche {
    class_id: String,
    class_title: String,
    chapter_title: String,
    rel_url: String,
    spa_href: String,
    plain_title: String,
    display_title_html: String,
    excerpt: String,
    minutes: u64,
}

/// L'image d'une scène Manim inscrite dans la page : lisible avant le film, sans script, et sur le papier.
/// `src` : adresse de la scène quand son code n'est pas dans la fiche (`/public/data/…/figures/x.py`).
fn planche_manim(public_dir: &Path, code: &str, src: &str, instant: Option<f64>) -> Option<String> {
    let lu;
    let code = if code.trim().is_empty() {
        lu = fs::read_to_string(public_dir.join(src.strip_prefix("/public/")?)).map_err(|e| eprintln!("  ! {src} : {e}")).ok()?;
        &lu
    } else {
        code
    };
    let image = || {
        let mut film = manim_engine::Film::ouvre(code, manim_engine::couleurs::Theme::Clair)?;
        let t = instant.unwrap_or(film.duree);
        Ok::<_, manim_engine::Erreur>(manim_engine::rendu::svg::svg(film.pose(t, 1280.0)?))
    };
    image().map_err(|e| eprintln!("  ! scène Manim sans image : {e}")).ok()
}

fn find_repo_root() -> PathBuf {
    if let Ok(root) = env::var("MATHIX_ROOT") {
        let p = PathBuf::from(root);
        if p.join("public/data/manifest.json").is_file() {
            return p;
        }
    }
    if let Ok(cwd) = env::current_dir() {
        for ancestor in cwd.ancestors() {
            if ancestor.join("public/data/manifest.json").is_file() {
                return ancestor.to_path_buf();
            }
        }
    }
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for ancestor in manifest_dir.ancestors() {
        if ancestor.join("public/data/manifest.json").is_file() {
            return ancestor.to_path_buf();
        }
    }
    panic!("Impossible de localiser public/data/manifest.json");
}

fn sanitize_slug(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "fiche".to_string()
    } else {
        out
    }
}

fn slug_from_path(rel_path: &str) -> String {
    let stem = Path::new(rel_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("fiche");
    sanitize_slug(stem)
}

fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for &b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

fn escape_json_ld_script(json_str: &str) -> String {
    json_str.replace("</", "<\\/")
}

const ANTI_FOUC_JS: &str = r#"(function(){try{var p=JSON.parse(localStorage.getItem('mathplus:profile')||'{}');if(p&&(p.theme==='light'||p.theme==='dark')){document.documentElement.dataset.theme=p.theme;}if(p&&p.paletteVer===2&&p.palette==='quizlet'&&p.paletteBase){delete document.documentElement.dataset.palette;}else if(p&&p.paletteVer===2&&p.palette&&p.palette!=='quizlet'&&p.palette!=='botanique'){document.documentElement.dataset.palette=p.palette;}}catch(e){}})();"#;

const STATIC_CSS: &str = r#"
  body.static-fiche-body{margin:0;min-height:100vh;background:var(--les-paper,#f6f8fc);color:var(--les-text,#252831)}
  .static-fiche-main{max-width:57.5rem;margin:0 auto;padding:0 clamp(14px,3.2vw,32px) 72px}
  .static-top{position:sticky;top:env(safe-area-inset-top,0px);z-index:30;display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;padding:12px clamp(14px,3.2vw,32px);margin:0 calc(-1 * clamp(14px,3.2vw,32px)) 20px;background:var(--les-paper,#f6f8fc);border-bottom:1px solid var(--les-edge,#e3e6ed)}
  .static-crumb{display:flex;align-items:center;gap:6px;flex-wrap:wrap;font:500 13px/1.35 "Figtree","Plus Jakarta Sans",system-ui,sans-serif;color:var(--les-muted,#555968);min-width:0}
  .static-crumb a{color:inherit;text-decoration:none;font-weight:600}
  .static-crumb a:hover{color:var(--les-violet,#302dab);text-decoration:underline}
  .static-crumb__sep{opacity:.5}
  .static-actions{display:flex;align-items:center;gap:8px;flex-wrap:wrap;flex-wrap:balance}
  .static-cta{white-space:nowrap;text-decoration:none}
  .static-toc-panel{margin:0 0 2rem;padding:1rem 1.25rem;border-radius:14px;border:1px solid var(--les-edge,#e3e6ed);background:var(--les-surface,#fff)}
  .static-toc-panel summary{cursor:pointer;font:680 0.9rem/1.3 "Figtree","Plus Jakarta Sans",system-ui,sans-serif;color:var(--les-ink,#191b22);list-style:none;display:flex;align-items:center;justify-content:space-between;min-block-size:40px}
  .static-toc-panel summary::-webkit-details-marker{display:none}
  .static-toc-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(220px,1fr));gap:10px;margin-top:14px}
  .static-toc-link{display:flex;align-items:baseline;gap:8px;min-block-size:40px;padding:9px 12px;border-radius:10px;border:1px solid var(--les-edge,#e3e6ed);text-decoration:none;color:var(--les-ink,#191b22);font:500 0.88rem/1.35 "Figtree","Plus Jakarta Sans",system-ui,sans-serif;background:var(--les-paper,#f6f8fc)}
  .static-toc-link:hover{border-color:var(--les-violet,#302dab);color:var(--les-violet,#302dab)}
  .static-toc-link b{color:var(--les-violet,#302dab);font:700 1.02rem/1 "Cormorant Garamond","Newsreader",Georgia,serif;font-style:normal}
  .static-eyebrow{display:flex;align-items:center;justify-content:center;gap:8px;flex-wrap:wrap;font:690 0.74rem/1.35 "Figtree","Plus Jakarta Sans",system-ui,sans-serif;color:var(--les-violet,#302dab);margin-bottom:0.85rem;text-transform:uppercase;letter-spacing:.115em;text-box:trim-both cap alphabetic}
  .static-footer{margin-top:3.5rem;padding-top:1.75rem;border-top:1px solid var(--les-edge,#e3e6ed);display:flex;flex-direction:column;gap:14px}
  .static-footer__row{display:flex;flex-wrap:wrap;flex-wrap:balance;gap:10px;align-items:center}
  .static-index-wrap{max-width:1080px;margin:0 auto;padding:24px 16px 72px}
  .static-index-hero{margin:16px 0 30px;padding:24px;border-radius:18px;border:1px solid var(--les-edge,#e3e6ed);background:var(--les-surface,#fff)}
  .static-index-hero h1{margin:0 0 8px;font:460 clamp(28px,4vw,40px)/1.12 "Fraunces",Georgia,serif;letter-spacing:-.035em;color:var(--les-ink,#191b22)}
  .static-index-hero p{margin:0;color:var(--les-muted,#555968);line-height:1.65;max-width:66ch}
  .static-class-sec{margin-bottom:32px}
  .static-class-sec h2{margin:0 0 14px;font:460 24px/1.2 "Fraunces",Georgia,serif;letter-spacing:-.025em;color:var(--les-ink,#191b22);display:flex;align-items:baseline;gap:10px;flex-wrap:wrap}
  .static-class-count{font-family:"Figtree","Plus Jakarta Sans",system-ui,sans-serif;font-variant-numeric:tabular-nums;font-size:12px;color:var(--les-muted,#555968)}
  .static-fiche-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(270px,1fr));gap:12px}
  .static-fiche-card{display:flex;flex-direction:column;gap:6px;padding:16px 18px;border-radius:18px;border:1px solid var(--les-edge,#e3e6ed);background:var(--les-surface,#fff);text-decoration:none;color:var(--les-ink,#191b22);transition:border-color .16s ease,transform .16s ease}
  .static-fiche-card:hover{border-color:var(--les-violet,#302dab);transform:translateY(-1px)}
  .static-fiche-card__chap{font:690 11.5px/1.3 "Figtree","Plus Jakarta Sans",system-ui,sans-serif;text-transform:uppercase;letter-spacing:.1em;color:var(--les-violet,#302dab)}
  .static-fiche-card__title{font:520 16px/1.35 "Fraunces",Georgia,serif}
  .static-fiche-card__meta{font:500 12.5px/1.3 "Figtree","Plus Jakarta Sans",system-ui,sans-serif;color:var(--les-muted,#555968);margin-top:auto;padding-top:4px}
  @media (max-width:640px){
    .static-top{padding:10px 12px;margin:0 -12px 14px}
    .static-fiche-main{padding:0 12px 48px}
    .static-actions .btn{font-size:12.5px;padding:6px 10px}
    .static-fiche-grid{grid-template-columns:1fr}
  }
"#;

fn build_hydrate_js() -> String {
    let mut macros_map = Map::new();
    for (k, v) in math_engine::macros::MACROS {
        macros_map.insert((*k).to_string(), Value::String((*v).to_string()));
    }
    let macros_json =
        serde_json::to_string(&Value::Object(macros_map)).unwrap_or_else(|_| "{}".to_string());
    format!(
        r#"(function () {{
  'use strict';
  var MACROS = {macros_json};
  window.MATHIX_MACROS = MACROS;

  function hydrateMath() {{
    if (typeof window.katex === 'undefined') return;
    var slots = document.querySelectorAll('.math-tex[data-tex]');
    for (var i = 0; i < slots.length; i++) {{
      var el = slots[i];
      if (el.dataset.rendered === '1') continue;
      var tex = el.dataset.tex || '';
      var displayMode = el.dataset.display === '1';
      try {{
        el.innerHTML = window.katex.renderToString(tex, {{
          displayMode: displayMode,
          output: 'htmlAndMathml',
          throwOnError: false,
          strict: false,
          trust: true,
          macros: MACROS
        }});
      }} catch (e) {{
        el.textContent = tex;
      }}
      el.dataset.rendered = '1';
      if (displayMode) {{
        var kd = el.querySelector('.katex-display');
        if (kd && kd.scrollWidth > kd.clientWidth + 2) {{
          kd.setAttribute('tabindex', '0');
          kd.setAttribute('role', 'region');
          kd.setAttribute('aria-label', 'Formule mathématique');
        }}
      }}
    }}
  }}

  function wireInteractiveBlanks() {{
    var initBlanks = document.querySelectorAll('.math-blank');
    for (var j = 0; j < initBlanks.length; j++) {{
      var isRev = initBlanks[j].classList.contains('revealed');
      initBlanks[j].setAttribute('aria-expanded', String(isRev));
    }}
    document.addEventListener('click', function (ev) {{
      var t = ev.target;
      if (!(t instanceof Element)) return;
      var blank = t.closest('.math-blank');
      if (blank) {{
        var revealed = blank.classList.toggle('revealed');
        blank.setAttribute('aria-pressed', String(revealed));
        blank.setAttribute('aria-expanded', String(revealed));
        return;
      }}
      var lex = t.closest('.lexicon-term');
      if (lex) {{
        var open = lex.getAttribute('aria-pressed') !== 'true';
        lex.setAttribute('aria-pressed', String(open));
        lex.classList.toggle('is-open', open);
      }}
    }});
    document.addEventListener('keydown', function (ev) {{
      if (ev.key !== 'Enter' && ev.key !== ' ') return;
      var active = document.activeElement;
      if (active instanceof Element && active.classList.contains('math-blank')) {{
        ev.preventDefault();
        var revealed = active.classList.toggle('revealed');
        active.setAttribute('aria-pressed', String(revealed));
        active.setAttribute('aria-expanded', String(revealed));
      }}
    }});
  }}

  function wirePrintLifecycle() {{
    var savedDetails = [];
    window.addEventListener('beforeprint', function () {{
      savedDetails = [];
      var list = document.querySelectorAll('#les details');
      for (var i = 0; i < list.length; i++) {{
        savedDetails.push([list[i], list[i].open]);
        list[i].open = true;
      }}
    }});
    window.addEventListener('afterprint', function () {{
      for (var i = 0; i < savedDetails.length; i++) {{
        savedDetails[i][0].open = savedDetails[i][1];
      }}
      savedDetails = [];
    }});
  }}

  function wireToolbar() {{
    var main = document.getElementById('les');
    var btnAll = document.getElementById('sf-toggle-all');
    if (btnAll && main) {{
      var allOpen = true;
      btnAll.addEventListener('click', function () {{
        allOpen = !allOpen;
        var list = main.querySelectorAll('details.blk, details.app-sol:not([data-bulk-exclude="1"])');
        for (var i = 0; i < list.length; i++) list[i].open = allOpen;
        btnAll.textContent = allOpen ? 'Tout replier' : 'Tout déplier';
      }});
    }}
    var btnBlanks = document.getElementById('sf-toggle-blanks');
    if (btnBlanks && main) {{
      var allRevealed = false;
      btnBlanks.addEventListener('click', function () {{
        allRevealed = !allRevealed;
        main.classList.toggle('reveal-all-blanks', allRevealed);
        var blanks = main.querySelectorAll('.math-blank');
        for (var i = 0; i < blanks.length; i++) {{
          blanks[i].classList.toggle('revealed', allRevealed);
          blanks[i].setAttribute('aria-pressed', String(allRevealed));
          blanks[i].setAttribute('aria-expanded', String(allRevealed));
        }}
        btnBlanks.textContent = allRevealed ? 'Masquer les blancs' : 'Révéler les blancs';
      }});
    }}
    var btnTheme = document.getElementById('sf-theme');
    if (btnTheme) {{
      btnTheme.addEventListener('click', function () {{
        var cur = document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light';
        var next = cur === 'dark' ? 'light' : 'dark';
        document.documentElement.dataset.theme = next;
        try {{
          var p = JSON.parse(localStorage.getItem('mathplus:profile') || '{{}}');
          p.theme = next;
          localStorage.setItem('mathplus:profile', JSON.stringify(p));
        }} catch (e) {{}}
      }});
    }}
    var btnPrint = document.getElementById('sf-print');
    if (btnPrint) {{
      btnPrint.addEventListener('click', function () {{ window.print(); }});
    }}
  }}

  function boot() {{
    hydrateMath();
    wireInteractiveBlanks();
    wireToolbar();
    wirePrintLifecycle();
  }}

  if (document.readyState === 'loading') {{
    document.addEventListener('DOMContentLoaded', boot);
  }} else {{
    boot();
  }}
}})();
"#
    )
}

/// Figures TikZ déclarées dans le manifeste du chapitre : id → chemin du fichier.
fn chapter_figures(public_dir: &Path, class_id: &str, chapter_id: &str) -> std::collections::BTreeMap<String, String> {
    let file = public_dir.join(format!("data/{class_id}/{chapter_id}/manifest.json"));
    fs::read_to_string(file)
        .ok()
        .and_then(|raw| parse_json_stripped::<Value>(&raw).ok())
        .and_then(|m| m["figures"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|f| Some((f["id"].as_str()?.to_string(), f["path"].as_str()?.to_string())))
        .collect()
}

/// Page statique d'une révision express : la page de l'app, montée par un script autonome
/// (sans moteur) ; le contenu complet est dans le HTML pour l'indexation.
fn render_express_html_page(fiche: &GeneratedFiche, body: &str) -> String {
    let canonical = format!("{SITE_ORIGIN}{}", fiche.rel_url);
    let page_title = format!("{} — {} | Mathix", fiche.plain_title, fiche.class_title);
    let meta_desc = if fiche.excerpt.is_empty() {
        format!("Révision ({}) : {} — Mathix. Cours à trous, figures interactives et applications corrigées.", fiche.class_title, fiche.plain_title)
    } else {
        fiche.excerpt.clone()
    };
    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "LearningResource",
        "name": fiche.plain_title,
        "description": meta_desc,
        "inLanguage": "fr",
        "educationalLevel": fiche.class_title,
        "learningResourceType": "Fiche de révision",
        "timeRequired": format!("PT{}M", fiche.minutes.max(1)),
        "url": canonical,
        "isPartOf": { "@type": "WebSite", "name": "Mathix", "url": format!("{SITE_ORIGIN}/") }
    });
    let json_ld_raw = escape_json_ld_script(&serde_json::to_string(&json_ld).unwrap_or_default());
    html! {
        (DOCTYPE)
        html lang="fr" data-palette="manuscrit" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
                meta name="referrer" content="strict-origin-when-cross-origin";
                title { (page_title) }
                meta name="description" content=(meta_desc);
                link rel="canonical" href=(canonical);
                meta property="og:type" content="article";
                meta property="og:locale" content="fr_FR";
                meta property="og:site_name" content="Mathix";
                meta property="og:title" content=(page_title);
                meta property="og:description" content=(meta_desc);
                meta property="og:url" content=(canonical);
                meta property="og:image" content=(format!("{SITE_ORIGIN}/public/logo.png"));
                link rel="icon" type="image/png" sizes="192x192" href="/public/icon-192.png";
                script type="application/ld+json" { (PreEscaped(&json_ld_raw)) }
                // Le texte arrive tout de suite dans sa police : il ne change pas de place après coup.
                link rel="preload" href="/assets/fonts/lm-roman-regular.woff2" as="font" type="font/woff2" crossorigin;
                link rel="preload" href="/assets/fonts/lm-roman-bold.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href="/vendor/katex/katex.min.css";
                link rel="stylesheet" href="/assets/min/app.min.css";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Belleza&family=Charis+SIL:ital,wght@0,400;0,700;1,400;1,700&family=Cormorant+Garamond:ital,wght@0,500;0,600;0,700;1,500;1,600&family=Figtree:ital,wght@0,400..700;1,400..700&family=Fraunces:ital,opsz,wght@0,9..144,400..800;1,9..144,400..600&family=Marcellus&family=Newsreader:ital,opsz,wght@0,6..72,400..700;1,6..72,400..600&family=Plus+Jakarta+Sans:wght@400..700&family=Source+Sans+3:ital,wght@0,400..700;1,400..700&family=IBM+Plex+Sans+Arabic:wght@400;500;600&family=Amiri:ital,wght@0,400;0,700;1,400&family=IBM+Plex+Mono:wght@500;600&display=swap";
                style { (PreEscaped(".static-xp #xp .pct{display:none}")) }
            }
            body class="static-xp" data-v="revision" data-has-sb="0" {
                (PreEscaped(body))
                script src="/vendor/katex/katex.min.js" defer {}
                script src="/fiches/hydrate.js" defer {}
                script type="module" src="/assets/min/express-static.min.js" {}
            }
        }
    }
    .into_string()
}

fn render_fiche_html_page(fiche: &GeneratedFiche, rendered: &StaticRevisionOutput) -> String {
    let canonical = format!("{SITE_ORIGIN}{}", fiche.rel_url);
    let og_image = format!("{SITE_ORIGIN}/public/logo.png");
    let page_title = format!("{} — {} | Mathix", fiche.plain_title, fiche.class_title);
    let meta_desc = if fiche.excerpt.is_empty() {
        format!(
            "Fiche de mathématiques ({}) : {} — Mathix. Cours structuré, formules LaTeX et exercices d’application.",
            fiche.class_title, fiche.plain_title
        )
    } else {
        fiche.excerpt.clone()
    };

    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "LearningResource",
        "name": fiche.plain_title,
        "description": meta_desc,
        "inLanguage": "fr",
        "educationalLevel": fiche.class_title,
        "learningResourceType": if rendered.is_problem { "Problème de synthèse" } else { "Fiche de cours" },
        "timeRequired": format!("PT{}M", rendered.minutes.max(1)),
        "url": canonical,
        "isPartOf": {
            "@type": "WebSite",
            "name": "Mathix",
            "url": format!("{SITE_ORIGIN}/")
        }
    });
    let json_ld_raw = escape_json_ld_script(&serde_json::to_string(&json_ld).unwrap_or_default());

    let paper_attr = "plain";
    let page_cls = if rendered.is_problem {
        "page-main page-main--lesson is-problem-sheet static-fiche-main"
    } else {
        "page-main page-main--lesson static-fiche-main"
    };
    let class_anchor = format!("/fiches/index.html#cls-{}", fiche.class_id);
    let chap_html = render_inline_title(&fiche.chapter_title);
    let ico_theme = icon("moon", 14, "");

    html! {
        (DOCTYPE)
        html lang="fr" data-palette="manuscrit" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
                meta name="referrer" content="strict-origin-when-cross-origin";
                meta name="color-scheme" content="light dark";
                title { (page_title) }
                meta name="description" content=(meta_desc);
                link rel="canonical" href=(canonical);
                meta property="og:type" content="article";
                meta property="og:locale" content="fr_FR";
                meta property="og:site_name" content="Mathix";
                meta property="og:title" content=(page_title);
                meta property="og:description" content=(meta_desc);
                meta property="og:url" content=(canonical);
                meta property="og:image" content=(og_image);
                meta name="twitter:card" content="summary";
                meta name="twitter:title" content=(page_title);
                meta name="twitter:description" content=(meta_desc);
                link rel="icon" type="image/png" sizes="192x192" href="/public/icon-192.png";
                script type="application/ld+json" { (PreEscaped(&json_ld_raw)) }
                script { (PreEscaped(ANTI_FOUC_JS)) }
                link rel="preload" href="/assets/fonts/lm-roman-regular.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href="/vendor/katex/katex.min.css";
                link rel="stylesheet" href="/assets/min/app.min.css";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Belleza&family=Charis+SIL:ital,wght@0,400;0,700;1,400;1,700&family=Cormorant+Garamond:ital,wght@0,500;0,600;0,700;1,500;1,600&family=Figtree:ital,wght@0,400..700;1,400..700&family=Fraunces:ital,opsz,wght@0,9..144,400..800;1,9..144,400..600&family=Marcellus&family=Newsreader:ital,opsz,wght@0,6..72,400..700;1,6..72,400..600&family=Plus+Jakarta+Sans:wght@400..700&family=Source+Sans+3:ital,wght@0,400..700;1,400..700&family=IBM+Plex+Sans+Arabic:wght@400;500;600&family=Amiri:ital,wght@0,400;0,700;1,400&family=IBM+Plex+Mono:wght@500;600&display=swap";
                style { (PreEscaped(STATIC_CSS)) }
            }
            body class="static-fiche-body" data-v="revision" data-has-sb="0" {
                a class="skip-link" href="#les" { "Aller au contenu principal" }
                div class="paint" aria-hidden="true" {}
                div class="sheet" aria-hidden="true" {}
                main
                    class=(page_cls)
                    id="les"
                    data-paper=(paper_attr)
                    data-lex-ready=[rendered.has_lexicon.then_some("1")]
                {
                    header class="static-top no-print" {
                        nav class="static-crumb" aria-label="Fil d’Ariane" {
                            a href="/" { "Mathix" }
                            span class="static-crumb__sep" aria-hidden="true" { "/" }
                            a href="/fiches/index.html" { "Fiches" }
                            span class="static-crumb__sep" aria-hidden="true" { "/" }
                            a href=(class_anchor) { (&fiche.class_title) }
                            span class="static-crumb__sep" aria-hidden="true" { "/" }
                            span { (PreEscaped(&chap_html)) }
                        }
                        div class="static-actions" {
                            @if rendered.has_collapsible {
                                button type="button" class="btn sm" id="sf-toggle-all" { "Tout replier" }
                            }
                            @if rendered.has_blanks {
                                button type="button" class="btn sm" id="sf-toggle-blanks" { "Révéler les blancs" }
                            }
                            button type="button" class="btn sm" id="sf-theme" aria-label="Changer de thème" {
                                (PreEscaped(&ico_theme))
                            }
                            a class="btn sm primary static-cta" href=(&fiche.spa_href) {
                                "Ouvrir en mode interactif"
                            }
                        }
                    }

                    article class="static-fiche-article" {
                        header class="revision-hero" {
                            div class="static-eyebrow" {
                                span { (&fiche.class_title) }
                                span aria-hidden="true" { "·" }
                                span { (PreEscaped(&chap_html)) }
                                span aria-hidden="true" { "·" }
                                span { "~" (rendered.minutes) " min de lecture" }
                            }
                            h1 class="revision-hero-title" data-plain-title=(&fiche.plain_title) {
                                (PreEscaped(&rendered.hero_title_html))
                            }
                            (PreEscaped(&rendered.subtitle_html))
                        }

                        @if !rendered.toc_items_html.is_empty() {
                            details class="static-toc-panel no-print" {
                                summary {
                                    span { "Sommaire de la fiche" }
                                    span { "▾" }
                                }
                                nav class="static-toc-grid" aria-label="Sommaire" {
                                    (PreEscaped(&rendered.toc_items_html))
                                }
                            }
                        }
                        (PreEscaped(&rendered.sections_html))
                        (PreEscaped(&rendered.lexique_html))
                    }

                    footer class="static-footer no-print" {
                        div class="static-footer__row" {
                            a class="btn primary static-cta" href=(&fiche.spa_href) {
                                "Ouvrir en mode interactif"
                            }
                            a class="btn" href="/fiches/index.html" { "Toutes les fiches" }
                            button type="button" class="btn" id="sf-print" { "Imprimer / PDF" }
                        }
                        p class="les-footer__meta" {
                            (&fiche.class_title) " · ~" (rendered.minutes) " min de lecture · Mathix"
                        }
                    }
                }
                script src="/vendor/katex/katex.min.js" defer {}
                script src="/fiches/hydrate.js" defer {}
            }
        }
    }
    .into_string()
}

fn render_index_page(fiches: &[GeneratedFiche], class_order: &[(String, String)]) -> String {
    let total = fiches.len();
    let canonical = format!("{SITE_ORIGIN}/fiches/index.html");
    let og_image = format!("{SITE_ORIGIN}/public/logo.png");
    let desc = format!(
        "Catalogue complet des {total} fiches de cours de mathématiques de Mathix (Tronc Commun, 1re Bac, 2e Bac Sciences Expérimentales et Sciences Mathématiques)."
    );
    let ico_theme = icon("moon", 14, "");

    html! {
        (DOCTYPE)
        html lang="fr" data-palette="manuscrit" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
                meta name="referrer" content="strict-origin-when-cross-origin";
                meta name="color-scheme" content="light dark";
                title { "Fiches de cours de mathématiques — Catalogue complet | Mathix" }
                meta name="description" content=(desc);
                link rel="canonical" href=(canonical);
                meta property="og:type" content="website";
                meta property="og:locale" content="fr_FR";
                meta property="og:site_name" content="Mathix";
                meta property="og:title" content="Fiches de cours de mathématiques | Mathix";
                meta property="og:description" content=(desc);
                meta property="og:url" content=(canonical);
                meta property="og:image" content=(og_image);
                link rel="icon" type="image/png" sizes="192x192" href="/public/icon-192.png";
                script { (PreEscaped(ANTI_FOUC_JS)) }
                link rel="preload" href="/assets/fonts/lm-roman-regular.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href="/vendor/katex/katex.min.css";
                link rel="stylesheet" href="/assets/min/app.min.css";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Belleza&family=Charis+SIL:ital,wght@0,400;0,700;1,400;1,700&family=Cormorant+Garamond:ital,wght@0,500;0,600;0,700;1,500;1,600&family=Figtree:ital,wght@0,400..700;1,400..700&family=Fraunces:ital,opsz,wght@0,9..144,400..800;1,9..144,400..600&family=Marcellus&family=Newsreader:ital,opsz,wght@0,6..72,400..700;1,6..72,400..600&family=Plus+Jakarta+Sans:wght@400..700&family=Source+Sans+3:ital,wght@0,400..700;1,400..700&family=IBM+Plex+Sans+Arabic:wght@400;500;600&family=Amiri:ital,wght@0,400;0,700;1,400&family=IBM+Plex+Mono:wght@500;600&display=swap";
                style { (PreEscaped(STATIC_CSS)) }
            }
            body class="static-fiche-body" data-v="dashboard" data-has-sb="0" {
                a class="skip-link" href="#fiches-catalog" { "Aller au catalogue" }
                div class="paint" aria-hidden="true" {}
                div class="sheet" aria-hidden="true" {}
                main class="static-index-wrap" id="fiches-catalog" {
                    header class="static-top no-print" {
                        nav class="static-crumb" aria-label="Fil d’Ariane" {
                            a href="/" { "Mathix" }
                            span class="static-crumb__sep" aria-hidden="true" { "/" }
                            span { "Fiches de cours" }
                        }
                        div class="static-actions" {
                            button type="button" class="btn sm" id="sf-theme" aria-label="Changer de thème" {
                                (PreEscaped(&ico_theme))
                            }
                            a class="btn sm primary static-cta" href="/" {
                                "Ouvrir l’application Mathix"
                            }
                        }
                    }

                    section class="static-index-hero" {
                        h1 { "Fiches de cours de mathématiques" }
                        p {
                            (total) " fiches de révision pré-générées et indexables : définitions, théorèmes, méthodes, tableaux de variations, blancs interactifs et lexique bilingue."
                        }
                    }

                    @for (class_id, class_title) in class_order {
                        @let items: Vec<&GeneratedFiche> = fiches.iter().filter(|f| f.class_id == *class_id).collect();
                        @if !items.is_empty() {
                            @let sec_id = format!("cls-{class_id}");
                            @let plural = if items.len() > 1 { "fiches" } else { "fiche" };
                            section class="static-class-sec" id=(sec_id) {
                                h2 {
                                    span { (class_title) }
                                    span class="static-class-count" { (items.len()) " " (plural) }
                                }
                                div class="static-fiche-grid" {
                                    @for f in &items {
                                        a class="static-fiche-card" href=(&f.rel_url) {
                                            span class="static-fiche-card__chap" {
                                                (PreEscaped(render_inline_title(&f.chapter_title)))
                                            }
                                            span class="static-fiche-card__title" {
                                                (PreEscaped(&f.display_title_html))
                                            }
                                            span class="static-fiche-card__meta" {
                                                "~" (f.minutes) " min de lecture"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                script src="/vendor/katex/katex.min.js" defer {}
                script src="/fiches/hydrate.js" defer {}
            }
        }
    }
    .into_string()
}

fn render_sitemap_xml(fiches: &[GeneratedFiche], lastmod: &str) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    xml.push_str(&format!(
        "  <url><loc>{SITE_ORIGIN}/</loc><lastmod>{lastmod}</lastmod><priority>1.0</priority></url>\n"
    ));
    xml.push_str(&format!(
        "  <url><loc>{SITE_ORIGIN}/fiches/index.html</loc><lastmod>{lastmod}</lastmod><priority>0.9</priority></url>\n"
    ));
    for f in fiches {
        xml.push_str(&format!(
            "  <url><loc>{SITE_ORIGIN}{}</loc><lastmod>{lastmod}</lastmod><priority>0.8</priority></url>\n",
            esc(&f.rel_url)
        ));
    }
    xml.push_str("</urlset>\n");
    xml
}

fn main() {
    let root = find_repo_root();
    let public_dir = root.join("public");
    let manifest_path = public_dir.join("data/manifest.json");
    let manifest_str = fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("Impossible de lire {}: {e}", manifest_path.display()));
    let manifest: RootManifest = parse_json_stripped(&manifest_str)
        .unwrap_or_else(|e| panic!("JSON invalide dans manifest.json: {e}"));

    let lastmod = if manifest.meta.last_updated.is_empty() {
        "2026-04-01".to_string()
    } else {
        manifest.meta.last_updated.clone()
    };

    let fiches_dir = public_dir.join("fiches");
    if fiches_dir.exists() {
        fs::remove_dir_all(&fiches_dir)
            .unwrap_or_else(|e| panic!("Impossible de nettoyer {}: {e}", fiches_dir.display()));
    }
    fs::create_dir_all(&fiches_dir)
        .unwrap_or_else(|e| panic!("Impossible de créer {}: {e}", fiches_dir.display()));

    let mut generated: Vec<GeneratedFiche> = Vec::new();
    let mut class_order: Vec<(String, String)> = Vec::new();
    let mut used_urls: BTreeSet<String> = BTreeSet::new();

    for cls in &manifest.classes {
        let class_id = cls.id.trim();
        let cls_rel = cls.path.trim().trim_start_matches('/');
        if class_id.is_empty() || cls_rel.is_empty() {
            continue;
        }
        let class_title = if cls.title.trim().is_empty() {
            format_class_name(class_id)
        } else {
            cls.title.clone()
        };
        class_order.push((class_id.to_string(), class_title.clone()));

        let cls_file = public_dir.join(cls_rel);
        let Ok(cls_raw) = fs::read_to_string(&cls_file) else {
            eprintln!("! Classe ignorée (introuvable): {}", cls_file.display());
            continue;
        };
        let Ok(cls_doc) = parse_json_stripped::<ClassManifest>(&cls_raw) else {
            eprintln!("! Classe ignorée (JSON invalide): {}", cls_file.display());
            continue;
        };

        let mut num_chap = 0usize;
        for ch in &cls_doc.chapters {
            let this_num = if ch.pinned { 0 } else { num_chap += 1; num_chap };
            let chapter_id = ch.id.trim();
            let chapter_title = if ch.title.trim().is_empty() {
                chapter_id
            } else {
                ch.title.as_str()
            };
            if chapter_id.is_empty() {
                continue;
            }
            for rev in &ch.revisions {
                let rev_path = rev.path.trim().trim_start_matches('/');
                if rev_path.is_empty() {
                    continue;
                }
                let rev_file = public_dir.join(rev_path);
                let Ok(rev_raw) = fs::read_to_string(&rev_file) else {
                    eprintln!("! Fiche introuvable: {}", rev_file.display());
                    continue;
                };
                let Ok(rev_doc) = parse_json_stripped::<Value>(&rev_raw) else {
                    eprintln!("! Fiche JSON invalide: {}", rev_file.display());
                    continue;
                };

                let base_slug = slug_from_path(rev_path);
                let mut slug = base_slug.clone();
                let mut dup = 2usize;
                let mut rel_url = format!("/fiches/{class_id}/{chapter_id}/{slug}.html");
                while !used_urls.insert(rel_url.clone()) {
                    slug = format!("{base_slug}-{dup}");
                    dup += 1;
                    rel_url = format!("/fiches/{class_id}/{chapter_id}/{slug}.html");
                }

                let rendered = render_revision_static_article(
                    &rev_doc,
                    class_id,
                    chapter_id,
                    rev_path,
                    "/",
                );

                let spa_href = format!(
                    "/#/eleve/{}/{}/{}/{}",
                    encode_uri_component(class_id),
                    "revision",
                    encode_uri_component(chapter_id),
                    encode_uri_component(rev_path),
                );

                let fiche = GeneratedFiche {
                    class_id: class_id.to_string(),
                    class_title: class_title.clone(),
                    chapter_title: chapter_title.to_string(),
                    rel_url: rel_url.clone(),
                    spa_href,
                    plain_title: rendered.plain_title.clone(),
                    display_title_html: render_inline_title(&rendered.display_title),
                    excerpt: rendered.excerpt.clone(),
                    minutes: rendered.minutes,
                };

                let html = if json_engine::express::is_express(&rev_doc) {
                    // Révision express : même rendu que l'app (sections, trous, figures TikZ).
                    let figures = chapter_figures(&public_dir, class_id, chapter_id);
                    let page = ExpressPage {
                        class_id,
                        chapter_id,
                        path: rev_path,
                        root_prefix: "/",
                        revealed: Vec::new(),
                        figures,
                        pct: 0,
                        pct_tip: "",
                        stage: "",
                        preview: false,
                        indices: BTreeSet::new(),
                        chapter_num: this_num,
                        planche: Some(&|code, src, t| planche_manim(&public_dir, code, src, t)),
                    };
                    render_express_html_page(&fiche, &render_express_view(&rev_doc, &page))
                } else {
                    render_fiche_html_page(&fiche, &rendered)
                };
                let out_path = fiches_dir
                    .join(class_id)
                    .join(chapter_id)
                    .join(format!("{slug}.html"));
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent).unwrap_or_else(|e| {
                        panic!("Impossible de créer {}: {e}", parent.display())
                    });
                }
                fs::write(&out_path, html).unwrap_or_else(|e| {
                    panic!("Impossible d’écrire {}: {e}", out_path.display())
                });

                generated.push(fiche);
            }
        }
    }

    fs::write(fiches_dir.join("hydrate.js"), build_hydrate_js())
        .expect("Impossible d'écrire public/fiches/hydrate.js");
    fs::write(
        fiches_dir.join("index.html"),
        render_index_page(&generated, &class_order),
    )
    .expect("Impossible d'écrire public/fiches/index.html");
    fs::write(
        public_dir.join("sitemap.xml"),
        render_sitemap_xml(&generated, &lastmod),
    )
    .expect("Impossible d'écrire public/sitemap.xml");

    println!(
        "✓ {} fiches HTML statiques pré-générées dans public/fiches/ (+ index.html, hydrate.js, public/sitemap.xml)",
        generated.len()
    );
}
