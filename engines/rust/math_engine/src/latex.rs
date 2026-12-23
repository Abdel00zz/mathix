//! LaTeX courant que KaTeX ne connaît pas, réécrit en commandes qu'il connaît : unités (`siunitx`),
//! systèmes (`systeme`), dérivées (`physics`, `derivative`), tableaux, divisions posées (`polynom`,
//! `xlop`), environnements d'`amsmath` et de `mathtools`, TeX d'origine.
//! Les commandes sans calcul (`\NN`, `\vv`…) sont dans le registre `macros`.

use std::borrow::Cow;

/// Commandes et environnements réécrits ici : une formule qui n'en contient aucun n'est pas touchée.
const COMMANDES: &[&str] = &[
    "num", "ang", "qty", "SI", "unit", "si", "pu", "ce", "systeme", "dv", "odv", "pdv", "eval", "sideset", "prescript", "ding", "label", "ref", "eqref",
    "DeclareMathOperator", "newcommand", "renewcommand", "intertext", "shortintertext", "polylongdiv", "opdiv", "matrix", "pmatrix", "cases", "displaylines",
    "root", "buildrel", "begin", "abs", "norm", "set", "mathds", "mathbbm", "mathbb", "smashoperator", "tensor", "parbox", "vspace", "hfill",
    "scalebox", "resizebox", "rotatebox", "enclose", "cline", "cmidrule", "cdashline",
];
const ENVIRONNEMENTS: &[&str] = &["array", "tabular", "cases*", "dcases*", "multline", "multline*", "flalign", "flalign*", "eqnarray", "eqnarray*"];

fn commande(s: &str, i: usize) -> Option<&str> {
    let r = s.get(i..)?.strip_prefix('\\')?;
    let n = r.bytes().take_while(u8::is_ascii_alphabetic).count();
    (n > 0).then(|| &r[..n])
}

/// Position après le groupe `ouvre…ferme` qui commence en `i` (blancs permis avant), et son contenu.
fn groupe(s: &str, i: usize, ouvre: u8, ferme: u8) -> Option<(&str, usize)> {
    let b = s.as_bytes();
    let mut k = i;
    while b.get(k).is_some_and(u8::is_ascii_whitespace) {
        k += 1;
    }
    if b.get(k) != Some(&ouvre) {
        return None;
    }
    let (debut, mut p) = (k + 1, 0i32);
    while k < b.len() {
        match b[k] {
            b'\\' => k += 1,
            b'{' if ouvre != b'{' => p += 1,
            b'}' if ouvre != b'{' => p -= 1,
            c if c == ouvre => p += 1,
            c if c == ferme && p <= 1 => return Some((s.get(debut..k)?, k + 1)),
            c if c == ferme => p -= 1,
            _ => {}
        }
        k += 1;
    }
    None
}
fn arg(s: &str, i: usize) -> Option<(&str, usize)> {
    groupe(s, i, b'{', b'}')
}
fn opt(s: &str, i: usize) -> (Option<&str>, usize) {
    groupe(s, i, b'[', b']').map_or((None, i), |(o, f)| (Some(o), f))
}

/// Découpe hors des accolades et des environnements.
fn decoupe<'a>(s: &'a str, sep: &str) -> Vec<&'a str> {
    let (b, mut r, mut p, mut d, mut i) = (s.as_bytes(), Vec::new(), 0i32, 0usize, 0usize);
    while i < b.len() {
        if p == 0 && s.is_char_boundary(i) && s[i..].starts_with(sep) {
            r.push(&s[d..i]);
            i += sep.len();
            d = i;
            continue;
        }
        match b[i] {
            b'\\' => match commande(s, i) {
                Some(n) => {
                    p += i32::from(n == "begin") - i32::from(n == "end");
                    i += n.len();
                }
                None => i += 1,
            },
            b'{' => p += 1,
            b'}' => p -= 1,
            _ => {}
        }
        i += 1;
    }
    r.push(s.get(d..).unwrap_or(""));
    r
}

/// Réécrit `tex`. Une commande mal formée reste telle quelle : KaTeX la signalera.
pub fn moderniser(tex: &str) -> Cow<'_, str> {
    if !tex.contains('\\') {
        return Cow::Borrowed(tex);
    }
    let concerne = |i: usize| {
        commande(tex, i).is_some_and(|n| {
            COMMANDES.contains(&n) && (n != "begin" || arg(tex, i + 6).is_some_and(|(e, _)| ENVIRONNEMENTS.contains(&e)))
        })
    };
    if !tex.match_indices('\\').any(|(i, _)| concerne(i)) {
        return Cow::Borrowed(tex);
    }
    Cow::Owned(passe(tex, 0))
}

fn passe(s: &str, prof: u8) -> String {
    let mut out = String::with_capacity(s.len() + 32);
    let mut i = 0;
    while let Some(k) = s[i..].find('\\').map(|k| k + i) {
        out.push_str(&s[i..k]);
        let Some(n) = commande(s, k) else {
            // `\\`, `\{`, `\,`… : la barre et son caractère passent ensemble.
            let fin = k + 1 + s[k + 1..].chars().next().map_or(0, char::len_utf8);
            out.push_str(&s[k..fin]);
            i = fin;
            continue;
        };
        let apres = k + 1 + n.len();
        match if prof < 12 { reecrit(s, n, apres) } else { None } {
            Some((t, fin)) => {
                out.push_str(&passe(&t, prof + 1));
                i = fin;
            }
            None => {
                out.push_str(&s[k..apres]);
                i = apres;
            }
        }
    }
    out.push_str(&s[i..]);
    out
}

fn reecrit(s: &str, n: &str, i: usize) -> Option<(String, usize)> {
    match n {
        "num" => {
            let (x, f) = arg(s, opt(s, i).1)?;
            Some((nombre(x), f))
        }
        "ang" => {
            // siunitx : \\ang{30}, \\ang{12;30;5}. `\\ang{u,v}` reste le produit scalaire ⟨u, v⟩.
            let (x, f) = arg(s, opt(s, i).1)?;
            let p: Vec<&str> = x.split(';').map(str::trim).collect();
            let chiffres = |q: &&str| q.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | '+'));
            if p.len() > 3 || !p.iter().all(chiffres) || p.iter().all(|q| q.is_empty()) || x.matches(',').count() > p.len() {
                return None;
            }
            let signes = ["^{\\circ}", "'", "''"];
            let t: String = p.iter().zip(signes).filter(|(q, _)| !q.is_empty()).map(|(q, g)| format!("{}{g}", nombre(q))).collect();
            Some((format!("{{{t}}}"), f))
        }
        "qty" | "SI" => {
            let (x, f) = arg(s, opt(s, i).1)?;
            let (u, f) = arg(s, opt(s, f).1)?;
            Some((avec_unite(x, u), f))
        }
        "unit" | "si" => {
            // `\si` est aussi la lettre σ du registre : sans accolade, on n'y touche pas.
            let (u, f) = arg(s, opt(s, i).1).filter(|(u, _)| !u.trim().is_empty())?;
            Some((unite(u), f))
        }
        "pu" => {
            let (x, f) = arg(s, i)?;
            let (v, u) = x.trim().split_once(' ')?;
            Some((avec_unite(v, u), f))
        }
        "ce" => {
            let (x, f) = arg(s, i)?;
            Some((chimie(x), f))
        }
        "systeme" => {
            let (_, j) = opt(s, i);
            let (x, f) = arg(s, j)?;
            Some((systeme(x), f))
        }
        "dv" | "odv" | "pdv" => {
            let (o, j) = opt(s, i);
            let d = if n == "pdv" { "\\partial " } else { "\\mathrm{d}" };
            let e = o.filter(|o| !o.trim().is_empty()).map(|o| format!("^{{{o}}}")).unwrap_or_default();
            let (a, f) = arg(s, j)?;
            let Some((x, f)) = arg(s, f) else {
                return Some((format!("\\frac{{{d}{e}}}{{{d}{a}{e}}}"), f));
            };
            if n == "pdv"
                && let Some((y, f)) = arg(s, f)
            {
                return Some((format!("\\frac{{\\partial^2 {a}}}{{\\partial {x}\\,\\partial {y}}}"), f));
            }
            Some((format!("\\frac{{{d}{e}{a}}}{{{d}{x}{e}}}"), f))
        }
        "eval" => {
            let (x, f) = arg(s, i)?;
            Some((format!("\\left.{x}\\right|"), f))
        }
        "abs" | "norm" | "set" => {
            // Forme étoilée de `mathtools` : `\abs*{x}`.
            let (x, f) = arg(s, s[i..].starts_with('*').then_some(i + 1)?)?;
            let (g, d) = match n {
                "abs" => ("\\lvert", "\\rvert"),
                "norm" => ("\\lVert", "\\rVert"),
                _ => ("\\{", "\\}"),
            };
            Some((format!("\\left{g} {x} \\right{d}"), f))
        }
        "sideset" => {
            let (a, f) = arg(s, i)?;
            let (b, f) = arg(s, f)?;
            let f = f + s[f..].len() - s[f..].trim_start().len();
            let op = commande(s, f)?;
            Some((format!("{{}}{a}\\{op}{b}"), f + 1 + op.len()))
        }
        "prescript" => {
            let (a, f) = arg(s, i)?;
            let (b, f) = arg(s, f)?;
            let (x, f) = arg(s, f)?;
            let part = |c: char, t: &str| if t.trim().is_empty() { String::new() } else { format!("{c}{{{t}}}") };
            Some((format!("{{}}{}{}{{{x}}}", part('^', a), part('_', b)), f))
        }
        "mathds" | "mathbbm" | "mathbb" => {
            // Fonction indicatrice : le « 1 » double n'existe pas dans les polices de KaTeX.
            let (x, f) = arg(s, i)?;
            match (x.trim(), n) {
                ("1", _) => Some(("\\mathrm{1\\hspace{-.27em}l}".into(), f)),
                (_, "mathbb") => None,
                _ => Some((format!("\\mathbb{{{x}}}"), f)),
            }
        }
        "smashoperator" => arg(s, opt(s, i).1).map(|(x, f)| (x.to_string(), f)),
        "tensor" => {
            let (x, f) = arg(s, i)?;
            let (y, f) = arg(s, f)?;
            Some((format!("{{{x}}}{y}"), f))
        }
        "parbox" => {
            let (_, f) = arg(s, opt(s, i).1)?;
            arg(s, f).map(|(x, f)| (format!("\\text{{{x}}}"), f))
        }
        // Une page web n'agrandit ni n'incline un bout de formule : son contenu reste.
        "scalebox" | "rotatebox" => arg(s, opt(s, arg(s, i)?.1).1).map(|(x, f)| (x.to_string(), f)),
        "resizebox" => arg(s, arg(s, arg(s, i)?.1)?.1).map(|(x, f)| (x.to_string(), f)),
        "enclose" => {
            let (forme, f) = arg(s, i)?;
            let (x, f) = arg(s, f)?;
            let c = if forme.contains("strike") { "cancel" } else if forme.contains("top") { "overline" } else if forme.contains("bottom") { "underline" } else { "boxed" };
            Some((format!("\\{c}{{{x}}}"), f))
        }
        "cline" | "cmidrule" | "cdashline" => arg(s, opt(s, i).1).map(|(_, f)| (String::new(), f)),
        "vspace" => arg(s, i + usize::from(s[i..].starts_with('*'))).map(|(_, f)| (String::new(), f)),
        "hfill" => Some(("\\quad ".into(), i)),
        "ding" => {
            let (x, f) = arg(s, i)?;
            Some((String::from(match x.trim() { "51" | "52" => "\\checkmark", "55" | "56" => "\\times", "72" | "73" => "\\bigstar", _ => "\\bullet" }), f))
        }
        "label" => arg(s, i).map(|(_, f)| (String::new(), f)),
        "ref" => arg(s, i).map(|(x, f)| (format!("\\text{{{x}}}"), f)),
        "eqref" => arg(s, i).map(|(x, f)| (format!("\\text{{({x})}}"), f)),
        "DeclareMathOperator" => {
            let etoile = s[i..].starts_with('*');
            let (nom, f) = arg(s, i + usize::from(etoile))?;
            let (x, f) = arg(s, f)?;
            Some((format!("\\def{}{{\\operatorname{}{{{x}}}}}", nom.trim(), if etoile { "*" } else { "" }), f))
        }
        "newcommand" | "renewcommand" => {
            // KaTeX refuse de redéfinir ou de définir selon le cas ; `\def` accepte les deux.
            let i = i + usize::from(s[i..].starts_with('*'));
            let (nom, f) = arg(s, i).or_else(|| {
                let f = i + s[i..].len() - s[i..].trim_start().len();
                commande(s, f).map(|c| (&s[f..f + 1 + c.len()], f + 1 + c.len()))
            })?;
            let (k, f) = opt(s, f);
            let k: u8 = k.map_or(Some(0), |k| k.trim().parse().ok())?;
            if opt(s, f).0.is_some() || k > 9 {
                return None;
            }
            let (x, f) = arg(s, f)?;
            let args: String = (1..=k).map(|j| format!("#{j}")).collect();
            Some((format!("\\def{}{args}{{{x}}}", nom.trim()), f))
        }
        "intertext" | "shortintertext" => {
            let (x, f) = arg(s, i)?;
            Some((format!("\\mathrlap{{\\text{{{x}}}}}\\\\ "), f))
        }
        "polylongdiv" => {
            let (a, f) = arg(s, opt(s, i).1)?;
            let (b, f) = arg(s, f)?;
            Some((division_polynomes(a, b)?, f))
        }
        "opdiv" => {
            let (a, f) = arg(s, opt(s, i).1)?;
            let (b, f) = arg(s, f)?;
            Some((division_entiers(a, b)?, f))
        }
        "matrix" | "pmatrix" | "cases" | "displaylines" => {
            let (x, f) = arg(s, i)?;
            let env = if n == "displaylines" { "gathered" } else { n };
            Some((format!("\\begin{{{env}}}{}\\end{{{env}}}", x.replace("\\cr", "\\\\ ").trim_end().trim_end_matches("\\\\")), f))
        }
        "root" => {
            let k = s[i..].find("\\of")? + i;
            let f = k + 3;
            let (x, fin) = arg(s, f).or_else(|| {
                let d = f + s[f..].len() - s[f..].trim_start().len();
                let l = commande(s, d).map_or_else(|| s[d..].chars().next().map(char::len_utf8), |c| Some(c.len() + 1))?;
                Some((&s[d..d + l], d + l))
            })?;
            Some((format!("\\sqrt[{}]{{{x}}}", s[i..k].trim()), fin))
        }
        "buildrel" => {
            let k = s[i..].find("\\over")? + i;
            let d = k + 5 + s[k + 5..].len() - s[k + 5..].trim_start().len();
            let l = commande(s, d).map_or_else(|| s[d..].chars().next().map(char::len_utf8), |c| Some(c.len() + 1))?;
            Some((format!("\\stackrel{{{}}}{{{}}}", s[i..k].trim(), &s[d..d + l]), d + l))
        }
        "begin" => environnement(s, i),
        _ => None,
    }
}

/* ── Environnements ─────────────────────────────────────────────────────── */

fn environnement(s: &str, i: usize) -> Option<(String, usize)> {
    let (nom, mut j) = arg(s, i)?;
    if !ENVIRONNEMENTS.contains(&nom) {
        return None;
    }
    // Fin de cet environnement, en sautant ceux du même nom qu'il contient.
    let (ouvre, ferme) = (format!("\\begin{{{nom}}}"), format!("\\end{{{nom}}}"));
    let (mut p, mut k) = (1, j);
    let fin = loop {
        let f = s[k..].find(&ferme)? + k;
        p += s[k..f].matches(&ouvre).count();
        p -= 1;
        k = f + ferme.len();
        if p == 0 {
            break f;
        }
    };
    let env = |n: &str, c: &str| Some((format!("\\begin{{{n}}}{c}\\end{{{n}}}"), k));
    match nom {
        "array" => {
            let (pos, a) = opt(s, j);
            let (spec, a) = arg(s, a)?;
            let (net, corps) = (colonnes(spec), &s[a..fin]);
            let neuf = lignes_de_tableau(corps, net.chars().filter(|c| c.is_alphabetic()).count());
            if net == spec.replace(' ', "") && neuf == corps {
                return None;
            }
            Some((format!("\\begin{{array}}{}{{{net}}}{neuf}\\end{{array}}", pos.map(|p| format!("[{p}]")).unwrap_or_default()), k))
        }
        "tabular" => {
            j = opt(s, j).1;
            let (spec, a) = arg(s, j)?;
            let net = colonnes(spec);
            let corps = lignes_de_tableau(&s[a..fin], net.chars().filter(|c| c.is_alphabetic()).count());
            env("array", &format!("{{{net}}}{}", cellules(&corps, |_, x| texte(x))))
        }
        "cases*" | "dcases*" => env(nom.trim_end_matches('*'), &cellules(&s[j..fin], |c, x| if c == 1 { texte(x) } else { x.to_string() })),
        "multline" | "multline*" => env("gathered", &s[j..fin]),
        "flalign" | "flalign*" => env("aligned", s[j..fin].trim().trim_end_matches('&')),
        _ => {
            // eqnarray : `a &=& b` devient `a &= b`.
            let l: Vec<String> = decoupe(&s[j..fin], "\\\\").iter().map(|l| decoupe(l, "&").iter().enumerate().map(|(c, x)| if c == 1 { format!("&{x}") } else { (*x).to_string() }).collect()).collect();
            env("aligned", &l.join("\\\\"))
        }
    }
}

/// Cellule de texte ; vide ou déjà réduite à un filet, elle ne change pas.
fn texte(x: &str) -> String {
    let t = x.trim();
    let (mut tete, mut reste) = (String::new(), t);
    while let Some((f, r)) = ["\\hline", "\\hdashline"].iter().find_map(|f| reste.strip_prefix(f).map(|r| (f, r))) {
        tete.push_str(f);
        tete.push(' ');
        reste = r.trim_start();
    }
    if reste.is_empty() { tete } else { format!("{tete}\\text{{{reste}}}") }
}

fn cellules(corps: &str, f: impl Fn(usize, &str) -> String) -> String {
    decoupe(corps, "\\\\")
        .iter()
        .map(|l| {
            // `\\[4pt]` : l'espacement appartient à la ligne précédente.
            let (o, d) = opt(l, 0);
            let tete = o.filter(|o| o.ends_with("pt") || o.ends_with("em") || o.ends_with("mm") || o.ends_with("ex")).map(|o| format!("[{o}]"));
            let l = if tete.is_some() { &l[d..] } else { l };
            format!("{}{}", tete.unwrap_or_default(), decoupe(l, "&").iter().enumerate().map(|(c, x)| f(c, x)).collect::<Vec<_>>().join(" & "))
        })
        .collect::<Vec<_>>()
        .join("\\\\")
}

/// Colonnes d'un tableau réduites à `l c r | :` : `*{3}{c}` se développe, `p{3cm}` devient `l`.
fn colonnes(spec: &str) -> String {
    let (b, mut r, mut i) = (spec.as_bytes(), String::new(), 0);
    while i < b.len() {
        match b[i] {
            c @ (b'l' | b'c' | b'r' | b'|' | b':') => r.push(char::from(c)),
            b'S' => r.push('r'),
            b'X' | b'L' => r.push('l'),
            b'C' => r.push('c'),
            b'*' => {
                if let Some((n, f)) = arg(spec, i + 1)
                    && let Some((x, f)) = arg(spec, f)
                {
                    r.push_str(&colonnes(x).repeat(n.trim().parse::<usize>().unwrap_or(1).min(40)));
                    i = f;
                    continue;
                }
            }
            c @ (b'p' | b'm' | b'b' | b'@' | b'!' | b'>' | b'<') => {
                if b"pmb".contains(&c) {
                    r.push('l');
                }
                if let Some((_, f)) = arg(spec, i + 1) {
                    i = f;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
    r
}

/// Filets de `booktabs`, `\cline`, `\multicolumn` : ce que KaTeX sait dessiner s'en approche au mieux.
fn lignes_de_tableau(corps: &str, n: usize) -> String {
    let mut out = String::with_capacity(corps.len());
    let mut i = 0;
    while let Some(k) = corps[i..].find('\\').map(|k| k + i) {
        out.push_str(&corps[i..k]);
        let Some(c) = commande(corps, k) else {
            let fin = k + 1 + corps[k + 1..].chars().next().map_or(0, char::len_utf8);
            out.push_str(&corps[k..fin]);
            i = fin;
            continue;
        };
        let a = k + 1 + c.len();
        let fini = match c {
            "toprule" | "midrule" | "bottomrule" => Some(("\\hline ".to_string(), opt(corps, a).1)),
            "cline" | "cmidrule" | "cdashline" => arg(corps, opt(corps, a).1).map(|(x, f)| {
                let entier = x.trim().split_once('-').is_some_and(|(d, e)| d.trim() == "1" && e.trim().parse() == Ok(n));
                (String::from(match (entier, c) { (true, "cdashline") => "\\hdashline ", (true, _) => "\\hline ", _ => "" }), f)
            }),
            "multicolumn" => (|| {
                let (k, f) = arg(corps, a)?;
                let (_, f) = arg(corps, f)?;
                let (x, f) = arg(corps, f)?;
                Some((format!("{x}{}", " & ".repeat(k.trim().parse::<usize>().ok()?.clamp(1, 40) - 1)), f))
            })(),
            _ => None,
        };
        let (t, f) = fini.unwrap_or_else(|| (corps[k..a].to_string(), a));
        out.push_str(&t);
        i = f;
    }
    out.push_str(&corps[i..]);
    out
}

/* ── Nombres et unités ──────────────────────────────────────────────────── */

/// `12345.67` → `12\,345{,}67` ; `3e-4` → `3\times10^{-4}`.
pub fn nombre(x: &str) -> String {
    let x = x.trim().replace("{,}", ",");
    let (m, e) = x.split_once(['e', 'E']).map_or((x.as_str(), None), |(m, e)| (m, Some(e.trim())));
    if !m.chars().all(|c| c.is_ascii_digit() || " .,+-~".contains(c)) || e.is_some_and(|e| e.trim_start_matches(['+', '-']).parse::<u32>().is_err()) {
        return x.clone(); // une variable ou un calcul : tel quel
    }
    let m: String = m.chars().filter(|c| !c.is_whitespace() && *c != '~').collect();
    let (signe, m) = m.strip_prefix(['-', '+']).map_or(("", m.as_str()), |r| (&m[..1], r));
    let (ent, dec) = m.split_once(['.', ',']).unwrap_or((m, ""));
    let paquets = |s: &str, droite: bool| {
        if s.len() < 5 {
            return s.to_string();
        }
        let t = if droite { (3 - s.len() % 3) % 3 } else { 0 };
        s.char_indices().fold(String::new(), |mut o, (i, c)| {
            if i > 0 && (i + t) % 3 == 0 {
                o.push_str("\\,");
            }
            o.push(c);
            o
        })
    };
    let mut o = format!("{signe}{}", paquets(ent, true));
    if !dec.is_empty() {
        o.push_str(if ent.is_empty() { "0{,}" } else { "{,}" });
        o.push_str(&paquets(dec, false));
    }
    match e {
        Some(e) if o.is_empty() || o == "-" => format!("{o}10^{{{}}}", e.trim_start_matches('+')),
        Some(e) => format!("{o}\\times10^{{{}}}", e.trim_start_matches('+')),
        None => o,
    }
}

fn avec_unite(x: &str, u: &str) -> String {
    let t = u.trim();
    // Les degrés d'un angle touchent leur nombre.
    let espace = if matches!(t, "\\degree" | "\\arcminute" | "\\arcsecond") { "" } else { "\\," };
    format!("{}{espace}{}", nombre(x), unite(u))
}

const UNITES: &[(&str, &str)] = &[
    ("metre", "m"), ("meter", "m"), ("gram", "g"), ("second", "s"), ("minute", "min"), ("hour", "h"), ("day", "j"), ("litre", "L"), ("liter", "L"),
    ("newton", "N"), ("joule", "J"), ("watt", "W"), ("volt", "V"), ("ampere", "A"), ("ohm", "\\Omega"), ("kelvin", "K"), ("hertz", "Hz"), ("pascal", "Pa"),
    ("mole", "mol"), ("coulomb", "C"), ("farad", "F"), ("henry", "H"), ("tesla", "T"), ("weber", "Wb"), ("radian", "rad"), ("bar", "bar"), ("tonne", "t"),
    ("hectare", "ha"), ("electronvolt", "eV"), ("percent", "\\%"), ("degreeCelsius", "{}^\\circ C"), ("celsius", "{}^\\circ C"), ("degree", "^\\circ"),
    ("arcminute", "'"), ("arcsecond", "''"), ("euro", "\\text{€}"), ("dirham", "DH"),
    ("kg", "kg"), ("km", "km"), ("cm", "cm"), ("mm", "mm"), ("m", "m"), ("s", "s"), ("g", "g"), ("kmh", "km/h"),
];
const PREFIXES: &[(&str, &str)] = &[
    ("kilo", "k"), ("hecto", "h"), ("deca", "da"), ("deci", "d"), ("centi", "c"), ("milli", "m"), ("micro", "\\mu "), ("nano", "n"), ("pico", "p"), ("mega", "M"), ("giga", "G"), ("tera", "T"),
];

/// `\kilo\metre\per\hour\squared` ou `km.h^{-2}` : une unité en lettres droites.
fn unite(u: &str) -> String {
    let u = u.trim();
    if !u.contains('\\') {
        let mut o = String::new();
        let mut p = 0;
        for c in u.chars() {
            match c {
                '{' => p += 1,
                '}' => p -= 1,
                _ => {}
            }
            o.push_str(&match c {
                '.' | ' ' | '~' | '*' if p == 0 => "{\\cdot}".to_string(),
                '°' => "{}^\\circ ".to_string(),
                '%' => "\\%".to_string(),
                c => c.to_string(),
            });
        }
        return format!("\\mathrm{{{o}}}");
    }
    let (mut l, mut i): (Vec<(String, i32)>, usize) = (Vec::new(), 0);
    let (mut prefixe, mut par, mut avant) = (String::new(), false, 1i32);
    while i < u.len() {
        let Some(n) = commande(u, i) else {
            i += u[i..].chars().next().map_or(1, char::len_utf8);
            continue;
        };
        i += 1 + n.len();
        match n {
            "per" => par = true,
            "square" => avant = 2,
            "cubic" => avant = 3,
            "squared" | "cubed" | "tothe" => {
                let e = if n == "tothe" { arg(u, i).map(|(x, f)| { i = f; x.trim().parse().unwrap_or(1) }).unwrap_or(1) } else { 2 + i32::from(n == "cubed") };
                if let Some(d) = l.last_mut() {
                    d.1 *= e;
                }
            }
            _ => {
                if let Some((_, p)) = PREFIXES.iter().find(|x| x.0 == n) {
                    prefixe = (*p).to_string();
                } else {
                    let s = UNITES.iter().find(|x| x.0 == n).map_or(n, |x| x.1);
                    l.push((format!("{prefixe}{s}"), if par { -avant } else { avant }));
                    (prefixe, par, avant) = (String::new(), false, 1);
                }
            }
        }
    }
    let o: Vec<String> = l.iter().map(|(s, e)| if *e == 1 { s.clone() } else { format!("{s}^{{{e}}}") }).collect();
    format!("\\mathrm{{{}}}", o.join("{\\cdot}"))
}

/// Formules chimiques courantes de `mhchem` : `H2O`, `SO4^2-`, `2H2 + O2 -> 2H2O`.
fn chimie(x: &str) -> String {
    let c: Vec<char> = x.trim().chars().collect();
    let (mut o, mut i, mut apres) = (String::from("\\mathrm{"), 0, false);
    while i < c.len() {
        let suite: String = c[i..].iter().take(3).collect();
        if let Some((n, t)) = [("<=>", "\\rightleftharpoons"), ("<->", "\\leftrightarrow"), ("->", "\\longrightarrow"), ("<-", "\\longleftarrow")].iter().find(|(m, _)| suite.starts_with(m)).map(|(m, t)| (m.len(), t)) {
            o.push_str(&format!("\\;{t}\\;"));
            (i, apres) = (i + n, false);
            continue;
        }
        match c[i] {
            d if d.is_ascii_digit() && apres => {
                let n = c[i..].iter().take_while(|d| d.is_ascii_digit()).count();
                o.push_str(&format!("_{{{}}}", c[i..i + n].iter().collect::<String>()));
                i += n;
                continue;
            }
            '^' => {
                let brut: String = c[i + 1..].iter().take_while(|d| d.is_ascii_digit() || "+-{}".contains(**d)).collect();
                o.push_str(&format!("^{{{}}}", brut.replace(['{', '}'], "")));
                i += 1 + brut.chars().count();
                continue;
            }
            '+' | '-' if apres && c.get(i + 1).is_none_or(|d| d.is_whitespace()) && !c.get(i.wrapping_sub(1)).is_some_and(|d| d.is_whitespace()) => o.push_str(&format!("^{{{}}}", c[i])),
            ' ' => {}
            d => o.push(d),
        }
        apres = c[i].is_alphabetic() || ")]}".contains(c[i]);
        i += 1;
    }
    o.push('}');
    o
}

/* ── Systèmes ───────────────────────────────────────────────────────────── */

const RELATIONS: [&str; 9] = ["\\leqslant", "\\geqslant", "\\leq", "\\geq", "\\neq", "\\le", "\\ge", "=", "<"];

fn relation(s: &str) -> Option<(usize, &'static str)> {
    let mut p = 0;
    for (i, c) in s.char_indices() {
        match c {
            '{' => p += 1,
            '}' => p -= 1,
            _ if p == 0 => {
                if c == '>' {
                    return Some((i, ">"));
                }
                if let Some(r) = RELATIONS.iter().find(|r| s[i..].starts_with(**r)) {
                    return Some((i, r));
                }
            }
            _ => {}
        }
    }
    None
}

/// Termes d'un membre, chacun avec son signe : `2x-3y` → `("", "2x"), ("-", "3y")`.
fn termes(s: &str) -> Vec<(&str, &str)> {
    let (mut r, mut p, mut d, mut signe) = (Vec::new(), 0, 0, "");
    for (i, c) in s.char_indices() {
        match c {
            '{' | '(' | '[' => p += 1,
            '}' | ')' | ']' => p -= 1,
            '+' | '-' if p == 0 && !s[..i].trim_end().ends_with(['^', '_']) => {
                if !s[d..i].trim().is_empty() {
                    r.push((signe, s[d..i].trim()));
                }
                signe = &s[i..=i];
                d = i + 1;
            }
            _ => {}
        }
    }
    if !s[d..].trim().is_empty() {
        r.push((signe, s[d..].trim()));
    }
    r
}

/// `\systeme{2x+y=5, x-3z=1}` : les inconnues s'alignent en colonnes, comme avec le paquet `systeme`.
fn systeme(x: &str) -> String {
    let lignes: Vec<&str> = decoupe(x, "\\\\").into_iter().flat_map(|l| decoupe(l, ",")).map(str::trim).filter(|l| !l.is_empty()).collect();
    let simple = || {
        let l: Vec<String> = lignes.iter().map(|l| relation(l).map_or_else(|| (*l).to_string(), |(i, _)| format!("{}&{}", &l[..i], &l[i..]))).collect();
        format!("\\left\\{{\\begin{{aligned}}{}\\end{{aligned}}\\right.", l.join("\\\\"))
    };
    let mut inconnues: Vec<&str> = Vec::new();
    let mut tout = Vec::new();
    for l in &lignes {
        let Some((i, r)) = relation(l) else { return simple() };
        let t = termes(&l[..i]);
        let mut ligne = Vec::new();
        for (s, t) in t {
            // Un terme linéaire finit par son inconnue, avec un indice au besoin.
            let base = t.rfind('_').filter(|k| *k > 0).unwrap_or(t.len());
            let Some(k) = t[..base].char_indices().next_back().filter(|(_, c)| c.is_ascii_alphabetic()).map(|(k, _)| k) else { return simple() };
            let v = &t[k..];
            if t[..k].contains("\\") && t[..k].rfind('\\').is_some_and(|b| t[b + 1..k].bytes().all(|c| c.is_ascii_alphabetic())) || ligne.iter().any(|(_, _, w)| *w == v) {
                return simple(); // `\sin x`, `\alpha`, ou deux fois la même inconnue
            }
            if !inconnues.contains(&v) {
                inconnues.push(v);
            }
            ligne.push((s, t, v));
        }
        tout.push((ligne, r, l[i + r.len()..].trim()));
    }
    if inconnues.len() < 2 || lignes.len() < 2 {
        return simple();
    }
    inconnues.sort_unstable();
    let l: Vec<String> = tout
        .iter()
        .map(|(ligne, r, d)| {
            let mut premier = true;
            let mut o: Vec<String> = Vec::new();
            for (c, v) in inconnues.iter().enumerate() {
                let terme = ligne.iter().find(|x| x.2 == *v);
                let (s, t) = terme.map_or(("", ""), |x| (x.0, x.1));
                let s = if premier && s == "+" { "" } else { s };
                if c == 0 {
                    o.push(format!("{s}{t}"));
                } else {
                    o.push(if premier || t.is_empty() { String::new() } else { format!("{{}}{}{{}}", if s.is_empty() { "+" } else { s }) });
                    o.push(if premier { format!("{s}{t}") } else { t.to_string() });
                }
                premier &= terme.is_none();
            }
            format!("{} & {{}}{r}{{}} & {d}", o.join(" & "))
        })
        .collect();
    format!("\\left\\{{\\begin{{alignedat}}{{{}}}{}\\end{{alignedat}}\\right.", inconnues.len() + 1, l.join("\\\\"))
}

/* ── Divisions posées, à la française ───────────────────────────────────── */

/// À gauche les restes, à droite le diviseur puis le quotient sous son filet ; le trait vertical
/// se compose ligne par ligne, sur toute la hauteur.
fn potence(gauche: &[String], diviseur: &str, quotient: &str) -> String {
    const BARRE: &str = "\\;\\smash{\\rule[-.62em]{.045em}{1.72em}}\\;\\,";
    let l: Vec<String> = gauche
        .iter()
        .enumerate()
        .map(|(i, g)| match i {
            0 => format!("{g}&{BARRE}{diviseur}"),
            1 => format!("{g}&{BARRE}\\overline{{\\,{quotient}\\,}}"),
            _ => format!("{g}&{BARRE}"),
        })
        .collect();
    format!("\\begin{{alignedat}}{{14}}{}\\end{{alignedat}}", l.join("\\\\"))
}

/// `\opdiv{745}{6}` : les restes successifs à gauche, le quotient sous le diviseur.
fn division_entiers(a: &str, b: &str) -> Option<String> {
    let (n, d): (u64, u64) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    if d == 0 {
        return None;
    }
    let ch = n.to_string();
    let (mut r, mut l, mut commence) = (0u64, vec![ch.clone()], false);
    for (i, c) in ch.bytes().enumerate() {
        r = r * 10 + u64::from(c - b'0');
        if r < d && !commence {
            continue;
        }
        if commence {
            // On abaisse un chiffre : le reste précédent le prend à sa droite.
            *l.last_mut()? = decale(&r.to_string(), i + 1, ch.len());
        }
        commence = true;
        r %= d;
        l.push(decale(&r.to_string(), i + 1, ch.len()));
    }
    if !commence {
        l.push(decale(&r.to_string(), ch.len(), ch.len()));
    }
    Some(potence(&l, b.trim(), &(n / d).to_string()))
}
/// Cale à droite un nombre pour que son dernier chiffre tombe sous le rang `fin` des `n` chiffres.
fn decale(x: &str, fin: usize, n: usize) -> String {
    if fin < n { format!("{x}\\phantom{{{}}}", "0".repeat(n - fin)) } else { x.to_string() }
}

fn pgcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs().max(1) } else { pgcd(b, a % b) }
}
#[derive(Clone, Copy, PartialEq)]
struct Frac(i128, i128);
impl Frac {
    fn new(a: i128, b: i128) -> Self {
        let g = pgcd(a, b) * b.signum();
        Self(a / g, b / g)
    }
    fn moins_fois(self, q: Self, d: Self) -> Option<Self> {
        let (n, m) = (q.0.checked_mul(d.0)?, q.1.checked_mul(d.1)?);
        Some(Self::new(self.0.checked_mul(m)?.checked_sub(n.checked_mul(self.1)?)?, self.1.checked_mul(m)?))
    }
}

/// Polynôme à coefficients entiers ou fractionnaires, du degré 0 au plus haut ; sa variable.
fn polynome(s: &str) -> Option<(Vec<Frac>, char)> {
    let mut var = None;
    let mut p = vec![Frac(0, 1); 1];
    for (signe, t) in termes(s) {
        let (c, d) = match t.find(|c: char| c.is_ascii_alphabetic()) {
            None => (t, 0),
            Some(k) if !t[..k].contains('\\') => {
                let v = t[k..].chars().next()?;
                if *var.get_or_insert(v) != v {
                    return None;
                }
                let e = t[k + 1..].trim();
                (t[..k].trim(), if e.is_empty() { 1 } else { e.strip_prefix('^')?.trim_matches(['{', '}', ' ']).parse::<usize>().ok()? })
            }
            Some(_) => return None,
        };
        if d > 12 {
            return None;
        }
        let (a, b) = c.split_once('/').unwrap_or((c, "1"));
        let n: i128 = if a.is_empty() { 1 } else { a.trim().parse().ok()? };
        let m: i128 = b.trim().parse().ok().filter(|m| *m != 0)?;
        let f = Frac::new(if signe == "-" { -n } else { n }, m);
        if p.len() <= d {
            p.resize(d + 1, Frac(0, 1));
        }
        p[d] = Frac::new(p[d].0 * f.1 + f.0 * p[d].1, p[d].1 * f.1);
    }
    while p.len() > 1 && p.last() == Some(&Frac(0, 1)) {
        p.pop();
    }
    Some((p, var.unwrap_or('x')))
}

fn terme(c: Frac, d: usize, v: char, tete: bool) -> String {
    let s = if c.0 < 0 { "-" } else if tete { "" } else { "+" };
    let n = c.0.abs();
    let k = if c.1 == 1 { if n == 1 && d > 0 { String::new() } else { n.to_string() } } else { format!("\\tfrac{{{n}}}{{{}}}", c.1) };
    let x = match d {
        0 => String::new(),
        1 => v.to_string(),
        _ => format!("{v}^{{{d}}}"),
    };
    if tete { format!("{s}{k}{x}") } else { format!("{{}}{s}{k}{x}") }
}
fn ecrit(p: &[Frac], v: char) -> String {
    let l: Vec<String> = p.iter().enumerate().rev().filter(|(_, c)| c.0 != 0).enumerate().map(|(i, (d, c))| terme(*c, d, v, i == 0)).collect();
    if l.is_empty() { "0".into() } else { l.concat() }
}

/// `\polylongdiv{x^3-2x+1}{x-1}` : la division euclidienne, posée et calculée, un degré par colonne.
fn division_polynomes(a: &str, b: &str) -> Option<String> {
    let ((mut r, v), (d, w)) = (polynome(a)?, polynome(b)?);
    if d == [Frac(0, 1)] || (v != w && r.len() > 1 && d.len() > 1) {
        return None;
    }
    let v = if d.len() > 1 { w } else { v };
    let n = r.len();
    // Une ligne : les coefficients d'un polynôme (et ses parenthèses s'il est retranché), rangés par degré.
    let ligne = |p: &[Frac], bas: usize, moins: bool| {
        let haut = p.iter().rposition(|c| c.0 != 0).unwrap_or(0);
        let c: Vec<String> = (0..n)
            .rev()
            .map(|k| {
                let c = p.get(k).copied().unwrap_or(Frac(0, 1));
                let t = if k > haut || (c.0 == 0 && !(haut == 0 && k == 0 && p.iter().all(|c| c.0 == 0))) { String::new() } else { terme(c, k, v, k == haut) };
                match (moins, k == haut, k == bas) {
                    (true, true, true) => format!("-({t})"),
                    (true, true, false) => format!("-({t}"),
                    (true, false, true) => format!("{t})"),
                    _ => t,
                }
            })
            .collect();
        c.join("&")
    };
    let mut l = vec![ligne(&r, 0, false)];
    let mut q = vec![Frac(0, 1); n.saturating_sub(d.len()) + 1];
    let tete = *d.last()?;
    while r.len() >= d.len() && r != [Frac(0, 1)] {
        let k = r.len() - d.len();
        let c = r[r.len() - 1];
        let c = Frac::new(c.0.checked_mul(tete.1)?, c.1.checked_mul(tete.0)?);
        q[k] = c;
        let mut m = vec![Frac(0, 1); k];
        for x in &d {
            m.push(Frac(0, 1).moins_fois(Frac(-c.0, c.1), *x)?);
        }
        let bas = m.iter().position(|c| c.0 != 0).unwrap_or(0);
        l.push(ligne(&m, bas, true));
        for (j, x) in d.iter().enumerate() {
            r[k + j] = r[k + j].moins_fois(c, *x)?;
        }
        while r.len() > 1 && r.last() == Some(&Frac(0, 1)) {
            r.pop();
        }
        l.push(ligne(&r, 0, false));
    }
    let gauche: Vec<String> = l.iter().map(|l| l.replace('&', "&&")).collect();
    Some(potence(&gauche, &ecrit(&d, v), &ecrit(&q, v)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(s: &str) -> String {
        moderniser(s).into_owned()
    }

    #[test]
    fn angles() {
        assert_eq!(moderniser("\\ang{30}"), "{30^{\\circ}}");
        assert_eq!(moderniser("\\ang{12;30}"), "{12^{\\circ}30'}");
        assert_eq!(moderniser("\\ang{u,v}"), "\\ang{u,v}");
    }
    #[test]
    fn une_formule_ordinaire_ne_change_pas() {
        for s in [r"\frac{1}{2}", r"\begin{array}{r|l}a&b\\\hline c&d\end{array}", r"\si+\sigma", r"\abs{x}\\[4pt]\{x\}", r"\begin{cases}1&x\\2\end{cases}", "é = \\text{où}"] {
            assert!(matches!(moderniser(s), Cow::Borrowed(_)) || m(s) == s, "{s} → {}", m(s));
        }
    }

    #[test]
    fn nombres_et_unites() {
        assert_eq!(m(r"\num{12345.678}"), r"12\,345{,}678");
        assert_eq!(m(r"\num{1234}"), "1234");
        assert_eq!(m(r"\num{-0,00012}"), r"-0{,}000\,12");
        assert_eq!(m(r"\num{3e-4}"), r"3\times10^{-4}");
        assert_eq!(m(r"\num{n+1}"), "n+1");
        assert_eq!(m(r"\qty{3.5}{\kilo\metre\per\hour}"), r"3{,}5\,\mathrm{km{\cdot}h^{-1}}");
        assert_eq!(m(r"\SI{9.8}{m.s^{-2}}"), r"9{,}8\,\mathrm{m{\cdot}s^{-2}}");
        assert_eq!(m(r"\qty{30}{\degree}"), r"30\mathrm{^\circ}");
        assert_eq!(m(r"\unit{\metre\squared}"), r"\mathrm{m^{2}}");
        assert_eq!(m(r"\ce{SO4^2-}"), r"\mathrm{SO_{4}^{2-}}");
        assert_eq!(m(r"\ce{2H2 + O2 -> 2H2O}"), r"\mathrm{2H_{2}+O_{2}\;\longrightarrow\;2H_{2}O}");
    }

    #[test]
    fn un_systeme_aligne_ses_inconnues() {
        assert_eq!(m(r"\systeme{2x+y=5,x-3z=1}"), r"\left\{\begin{alignedat}{4}2x & {}+{} & y &  &  & {}={} & 5\\x &  &  & {}-{} & 3z & {}={} & 1\end{alignedat}\right.");
        assert_eq!(m(r"\systeme{x^2+y=1,x=2}"), r"\left\{\begin{aligned}x^2+y&=1\\x&=2\end{aligned}\right.");
        assert!(m(r"\systeme{x_1+x_2=3,x_1-x_2=1}").contains(r"x_1 & {}-{} & x_2"));
    }

    #[test]
    fn derivees_et_tableaux() {
        assert_eq!(m(r"\dv[2]{f}{x}"), r"\frac{\mathrm{d}^{2}f}{\mathrm{d}x^{2}}");
        assert_eq!(m(r"\pdv{f}{x}{y}"), r"\frac{\partial^2 f}{\partial x\,\partial y}");
        assert_eq!(m(r"\begin{array}{*{3}{c}|p{2cm}}1\end{array}"), r"\begin{array}{ccc|l}1\end{array}");
        assert_eq!(m(r"\begin{tabular}{c|c}\toprule a & $x$\\b & \end{tabular}"), r"\begin{array}{c|c}\hline \text{a} & \text{$x$}\\\text{b} & \end{array}");
        assert_eq!(m(r"\begin{cases*}1& si $x>0$\\0& sinon\end{cases*}"), r"\begin{cases}1 & \text{si $x>0$}\\0 & \text{sinon}\end{cases}");
        assert_eq!(m(r"\begin{eqnarray*}a&=&b\\c&=&d\end{eqnarray*}"), r"\begin{aligned}a&=b\\c&=d\end{aligned}");
        assert_eq!(m(r"\DeclareMathOperator{\Ker}{Ker}\Ker f"), r"\def\Ker{\operatorname{Ker}}\Ker f");
        assert_eq!(m(r"\newcommand{\foo}[1]{#1^2}\foo{x}"), r"\def\foo#1{#1^2}\foo{x}");
        assert_eq!(m(r"\root 3 \of x"), r"\sqrt[3]{x}");
        assert_eq!(m(r"\pmatrix{a&b\cr c&d}"), r"\begin{pmatrix}a&b\\  c&d\end{pmatrix}");
    }

    #[test]
    fn divisions_posees() {
        let d = m(r"\polylongdiv{x^3-2x+1}{x-1}");
        assert!(d.contains(r"\overline{\,x^{2}{}+x{}-1\,}"), "{d}");
        assert!(d.contains(r"-(x^{3}&&{}-x^{2})&&&&"), "{d}");
        assert!(m(r"\polylongdiv{2x^2+1}{2x+4}").contains(r"\overline{\,x{}-2\,}"));
        assert!(m(r"\polylongdiv{x^2}{2x}").contains(r"\overline{\,\tfrac{1}{2}x\,}"));
        assert_eq!(m(r"\polylongdiv{x}{0}"), r"\polylongdiv{x}{0}");
        let e = m(r"\opdiv{745}{6}");
        assert!(e.contains(r"\overline{\,124\,}"), "{e}");
        assert!(e.contains(r"14\phantom{0}&") && e.contains(r"\\25&") && e.contains(r"\\1&"), "{e}");
        assert_eq!(m(r"\opdiv{1}{0}"), r"\opdiv{1}{0}");
    }

    #[test]
    fn une_commande_inachevee_ne_plante_pas() {
        for s in [r"\num{", r"\qty{3}", r"\systeme", r"\begin{tabular}{c", r"\begin{array}{c}é", r"\sideset{_1}{^2}", r"\root 3", "\\", r"\dv", r"\opdiv{é}{2}", r"\ce{é^", r"\num{é,é}", r"\systeme{é=1,}", r"\polylongdiv{é}{x}"] {
            let _ = m(s);
        }
    }
}
