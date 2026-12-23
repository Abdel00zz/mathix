//! LaTeX courant que KaTeX ne connaît pas, réécrit en commandes qu'il connaît : unités (`siunitx`),
//! systèmes (`systeme`), dérivées (`physics`, `derivative`), tableaux, divisions posées (`polynom`,
//! `xlop`), environnements d'`amsmath` et de `mathtools`, TeX d'origine.
//! Les commandes sans calcul (`\NN`, `\vv`…) sont dans le registre `macros`.

use std::borrow::Cow;

mod tableaux;
mod unites;
mod systemes;
mod divisions;
use tableaux::*;
pub use unites::*;
use systemes::*;
use divisions::*;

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
