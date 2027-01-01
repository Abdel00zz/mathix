//! Textes : écriture d'une valeur selon un format, et méthodes des chaînes, comme en Python.
use super::interprete::{Args, Machine, Res};
use super::valeurs::{Valeur, dico, liste, par_trois, reel, texte, tuple};
use std::rc::Rc;

pub const METHODES: &[&str] = &["join", "split", "rsplit", "splitlines", "strip", "lstrip", "rstrip", "upper", "lower", "title", "capitalize", "swapcase", "casefold", "replace", "startswith", "endswith", "find", "rfind", "index", "rindex", "count", "isdigit", "isnumeric", "isdecimal", "isalpha", "isalnum", "isupper", "islower", "isspace", "isidentifier", "zfill", "ljust", "rjust", "center", "format", "partition", "rpartition", "removeprefix", "removesuffix", "translate", "maketrans", "encode", "expandtabs"];

/// Exposant écrit comme en Python : « 1.50e+07 ».
fn scientifique(x: f64, p: usize) -> (String, i32) {
    let s = format!("{x:.p$e}");
    let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
    (m.into(), e.parse().unwrap_or(0))
}
fn avec_exposant(m: &str, e: i32) -> String { format!("{m}e{}{:02}", if e < 0 { "-" } else { "+" }, e.abs()) }
fn court(s: &str) -> &str { if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { s } }
fn general(x: f64, p: usize, diese: bool, point: bool) -> String {
    let p = p.max(1);
    let (m, e) = scientifique(x, p - 1);
    let net = |s: &str| if diese { s.to_string() } else { court(s).to_string() };
    if e >= -4 && e < p as i32 { let s = net(&format!("{x:.*}", usize::try_from(p as i32 - 1 - e).unwrap_or(0))); return if point && !s.contains('.') { s + ".0" } else { s }; }
    avec_exposant(&net(&m), e)
}

/// Mini-langage de Python : `>8.2f`, `,`, `+.3e`, `08b`, `*^10`, `.1%`…
pub fn formate(v: &Valeur, f: &str) -> Result<String, String> {
    if f.is_empty() { return Ok(v.montre()); }
    let faux = || format!("Le format « {f} » n'est pas pris en charge.");
    let c: Vec<char> = f.chars().collect();
    let (mut k, mut plein, mut aligne, mut choisi) = (0, ' ', None, false);
    let est = |k: usize| c.get(k).is_some_and(|c| "<>^=".contains(*c));
    if est(1) { (plein, aligne, k, choisi) = (c[0], Some(c[1]), 2, true); } else if est(0) { (aligne, k) = (Some(c[0]), 1); }
    let mut signe = '-';
    if let Some(s) = c.get(k).filter(|s| "+- ".contains(**s)) { signe = *s; k += 1; }
    let diese = c.get(k) == Some(&'#');
    k += usize::from(diese);
    if c.get(k) == Some(&'0') { if !choisi { plein = '0'; } aligne = aligne.or(Some('=')); k += 1; }
    let entier = |k: &mut usize| { let d = *k; while c.get(*k).is_some_and(char::is_ascii_digit) { *k += 1; } c[d..*k].iter().collect::<String>().parse::<usize>().ok() };
    let large = entier(&mut k).unwrap_or(0).min(500);
    let groupe = c.get(k).filter(|x| **x == ',' || **x == '_').map(char::to_string);
    k += usize::from(groupe.is_some());
    let precision = if c.get(k) == Some(&'.') { k += 1; Some(entier(&mut k).ok_or_else(faux)?.min(400)) } else { None };
    let genre = c.get(k).copied();
    if k + usize::from(genre.is_some()) != c.len() { return Err(faux()); }

    // Un nombre complexe s'écrit en deux morceaux de même format.
    if let Valeur::Complexe(a, b) = v && genre != Some('s') {
        let g: String = precision.map_or(String::new(), |p| format!(".{p}")) + &genre.map_or(String::new(), |g| g.to_string());
        let s = if g.is_empty() { v.montre() } else { format!("{}{}j", formate(&Valeur::Reel(*a), &g)?, formate(&Valeur::Reel(*b), &format!("+{g}"))?) };
        return Ok(cadre(s, plein, aligne.unwrap_or('>'), large));
    }
    let x = v.nombre();
    let est_entier = matches!(v, Valeur::Ent(_) | Valeur::Bool(_) | Valeur::Grand(_));
    let nombre = x.is_some() && !matches!(genre, Some('s')) && !(genre.is_none() && matches!(v, Valeur::Bool(_)));
    let mut s = match (genre, x) {
        (Some('f' | 'F'), Some(x)) => { let p = precision.unwrap_or(6); if x.is_finite() { format!("{x:.p$}") } else { reel(x) } }
        (Some('%'), Some(x)) => format!("{:.*}%", precision.unwrap_or(6), 100.0 * x),
        (Some(g @ ('e' | 'E')), Some(x)) => { let (m, e) = scientifique(x, precision.unwrap_or(6)); let s = avec_exposant(&m, e); if g == 'E' { s.to_uppercase() } else { s } }
        (Some(g @ ('g' | 'G')), Some(x)) => { let s = if x.is_finite() { general(x, precision.unwrap_or(6), diese, false) } else { reel(x) }; if g == 'G' { s.to_uppercase() } else { s } }
        (Some('d' | 'n'), _) if est_entier => match v { Valeur::Bool(b) => u8::from(*b).to_string(), v => v.montre() },
        (Some(g @ ('b' | 'o' | 'x' | 'X')), _) if v.entier().is_some() => {
            let n = v.entier().unwrap_or(0);
            let (u, moins) = (n.unsigned_abs(), if n < 0 { "-" } else { "" });
            let (tete, s) = match g { 'b' => ("0b", format!("{u:b}")), 'o' => ("0o", format!("{u:o}")), 'x' => ("0x", format!("{u:x}")), _ => ("0X", format!("{u:X}")) };
            format!("{moins}{}{s}", if diese { tete } else { "" })
        }
        (Some('c'), _) if v.entier().is_some() => u32::try_from(v.entier().unwrap_or(0)).ok().and_then(char::from_u32).map_or(String::new(), String::from),
        (Some('d'), Some(_)) => return Err("Le format « d » attend un entier : employez « .0f » pour un nombre à virgule.".into()),
        (None, Some(x)) if !est_entier => match precision { Some(p) => general(x, p, diese, true), None => v.montre() },
        (None | Some('s'), _) => { let s = v.montre(); match precision { Some(p) if !est_entier => s.chars().take(p).collect(), _ => s } }
        _ => return Err(faux()),
    };
    if let Some(g) = groupe { let (a, b) = match s.find(['.', 'e', '%']) { Some(i) => s.split_at(i), None => (&*s, "") }; s = format!("{}{b}", par_trois(a, &g)); }
    if nombre && !s.starts_with('-') && signe != '-' { s.insert(0, signe); }
    Ok(cadre(s, plein, aligne.unwrap_or(if nombre { '>' } else { '<' }), large))
}
fn cadre(s: String, plein: char, aligne: char, large: usize) -> String {
    let n = large.saturating_sub(s.chars().count());
    if n == 0 { return s; }
    let r = |n: usize| plein.to_string().repeat(n);
    match aligne {
        '<' => s + &r(n),
        '^' => format!("{}{s}{}", r(n / 2), r(n - n / 2)),
        '=' => { let k = usize::from(s.starts_with(['-', '+', ' '])); format!("{}{}{}", &s[..k], r(n), &s[k..]) }
        _ => r(n) + &s,
    }
}

/// « "%.2f et %d" % (x, n) », l'ancienne écriture des formats.
pub fn pourcent(s: &str, v: &Valeur) -> Result<Valeur, String> {
    let l = match v { Valeur::Tuple(l) => (**l).clone(), v => vec![v.clone()] };
    let (mut r, mut k) = (String::with_capacity(s.len()), 0);
    let mut c = s.chars().peekable();
    while let Some(x) = c.next() {
        if x != '%' { r.push(x); continue; }
        if c.peek() == Some(&'%') { c.next(); r.push('%'); continue; }
        let mut nom = None;
        if c.peek() == Some(&'(') { c.next(); nom = Some(c.by_ref().take_while(|x| *x != ')').collect::<String>()); }
        let mut f = String::new();
        let mut etoile = false;
        while let Some(x) = c.peek().filter(|x| "0123456789.+- #*".contains(**x)) { if *x == '*' { etoile = true; } else { f.push(*x); } c.next(); }
        let Some(g) = c.next() else { return Err("Format incomplet après « % ».".into()) };
        if etoile { return Err("« * » n'est pas pris en charge dans ce format.".into()); }
        let v = match nom {
            Some(n) => match v { Valeur::Dict(d) => d.borrow().lit(&texte(&n)).cloned().ok_or_else(|| format!("La clé « {n} » n'existe pas."))?, _ => return Err("Ce format attend un dictionnaire.".into()) },
            None => { k += 1; l.get(k - 1).cloned().ok_or("Il manque une valeur pour ce format.")? }
        };
        // Ici, un texte se range à droite et « - » le range à gauche.
        let (gauche, f) = (f.contains('-'), f.replace('-', ""));
        let f = if gauche { format!("<{f}") } else if matches!(g, 's' | 'r') && f.starts_with(|c: char| c.is_ascii_digit()) { format!(">{f}") } else { f };
        r.push_str(&match g {
            'r' => formate(&texte(v.repr()), &f)?,
            's' => formate(&texte(v.montre()), &f)?,
            'd' | 'i' | 'u' => { let x = v.nombre().ok_or_else(|| format!("Un nombre est attendu, pas {}.", v.genre()))?; formate(&if let Valeur::Reel(_) = v { Valeur::Ent(x as i64) } else { v }, &(f + "d"))? }
            g => formate(&v, &format!("{f}{g}"))?,
        });
    }
    if k < l.len() && k > 0 { return Err("Il y a plus de valeurs que de formats.".into()); }
    Ok(texte(r))
}

impl Machine {
    /// Texte d'une valeur selon un format ; un objet de l'auteur peut définir `__format__`.
    pub fn mis_en_forme(&mut self, v: &Valeur, f: &str) -> Res<String> {
        if let Some(r) = self.speciale(v, "__format__", vec![texte(f)])? { return Ok(self.chaine(&r)?.to_string()); }
        if f.is_empty() || matches!(v, Valeur::Instance(_)) { let s = self.ecrit(v)?; return if f.is_empty() { Ok(s) } else { formate(&texte(s), f).or_else(|m| self.faute(m)) }; }
        formate(v, f).or_else(|m| self.faute(m))
    }
    /// `"{0} {nom:.2f} {x.y[1]!r}".format(…)`.
    fn compose_texte(&mut self, s: &str, l: &[Valeur], n: &[(Rc<str>, Valeur)], k: &mut usize) -> Res<String> {
        let mut r = String::new();
        let mut reste = s;
        while let Some(i) = reste.find(['{', '}']) {
            r.push_str(&reste[..i]);
            let c = &reste[i..=i];
            if reste[i + 1..].starts_with(c) { r.push_str(c); reste = &reste[i + 2..]; continue; }
            if c == "}" { return self.faute("Une accolade fermante est de trop dans format."); }
            let mut fond = 0;
            let Some(f) = reste[i..].char_indices().find(|(_, c)| { match c { '{' => fond += 1, '}' => fond -= 1, _ => {} } fond == 0 }).map(|x| x.0) else { return self.faute("Accolade non fermée dans format.") };
            let dedans = &reste[i + 1..i + f];
            let (nom, fmt) = dedans.split_once(':').unwrap_or((dedans, ""));
            let (nom, conversion) = nom.split_once('!').unwrap_or((nom, ""));
            let fin = nom.find(['.', '[']).unwrap_or(nom.len());
            let (tete, mut suite) = nom.split_at(fin);
            let v = if tete.is_empty() { *k += 1; l.get(*k - 1).cloned() } else if let Ok(j) = tete.parse::<usize>() { l.get(j).cloned() } else { n.iter().find(|x| &*x.0 == tete).map(|x| x.1.clone()) };
            let Some(mut v) = v else { return self.faute(format!("Il manque la valeur « {tete} » pour format.")) };
            while !suite.is_empty() {
                if let Some(s) = suite.strip_prefix('.') { let f = s.find(['.', '[']).unwrap_or(s.len()); v = self.attribut(&v, &s[..f].into())?; suite = &s[f..]; }
                else { let Some(f) = suite.find(']') else { return self.faute("Crochet non fermé dans format.") }; let k = &suite[1..f]; let k = k.parse().map_or_else(|_| texte(k), Valeur::Ent); v = self.indice(&v, &k)?; suite = &suite[f + 1..]; }
            }
            let v = match conversion { "r" | "a" => texte(self.represente(&v)?), "s" => texte(self.ecrit(&v)?), _ => v };
            let fmt = if fmt.contains('{') { self.compose_texte(fmt, l, n, k)? } else { fmt.to_string() };
            r.push_str(&self.mis_en_forme(&v, &fmt)?);
            reste = &reste[i + f + 1..];
        }
        r.push_str(reste);
        Ok(r)
    }
    pub fn methode_texte(&mut self, s: &Rc<str>, n: &str, a: &mut Args) -> Res<Valeur> {
        self.pas(s.len() as u64 / 4)?;
        if n == "format" { let (l, m) = (std::mem::take(&mut a.p), std::mem::take(&mut a.n)); return self.compose_texte(s, &l, &m, &mut 0).map(texte); }
        if n == "join" { let v = a.prend("iterable").unwrap_or(Valeur::Rien); let mut r = String::new(); for (k, x) in self.elements(&v)?.iter().enumerate() { if k > 0 { r.push_str(s); } let Valeur::Texte(x) = x else { return self.faute(format!("join attend des textes, pas {} : écrivez str(…).", x.genre())) }; r.push_str(x); if r.len() > 2_000_000 { return self.faute("Texte trop long."); } } return Ok(texte(r)); }
        let (nommes, l) = (std::mem::take(&mut a.n), std::mem::take(&mut a.p));
        let arg = |k: usize, nom: &str| l.get(k).cloned().or_else(|| nommes.iter().find(|x| &*x.0 == nom).map(|x| x.1.clone()));
        let mot = |m: &Machine, k: usize| -> Res<Rc<str>> { match l.get(k) { Some(v) => m.chaine(v), None => m.faute(format!("Un texte est attendu par « {n} ».")) } };
        let signes = |m: &Machine| -> Res<Option<Rc<str>>> { match l.first() { None | Some(Valeur::Rien) => Ok(None), Some(v) => m.chaine(v).map(Some) } };
        let lettres = |f: fn(char) -> bool| Valeur::Bool(!s.is_empty() && s.chars().all(f));
        let rang = |i: usize| s[..i].chars().count() as i64;
        Ok(match n {
            "split" | "rsplit" => {
                let max = match arg(1, "maxsplit") { Some(v) => usize::try_from(self.entier(&v)?).unwrap_or(usize::MAX), None => usize::MAX };
                let mut r: Vec<&str> = match arg(0, "sep") {
                    None | Some(Valeur::Rien) => if max == usize::MAX { s.split_whitespace().collect() } else { let mut r = Vec::new(); let mut t = s.trim(); while r.len() < max && let Some(i) = t.find(char::is_whitespace) { r.push(&t[..i]); t = t[i..].trim_start(); } if !t.is_empty() { r.push(t); } r },
                    Some(v) => { let m = self.chaine(&v)?; if m.is_empty() { return self.faute("Un séparateur vide ne coupe rien."); } let cle = &*m; return Ok(liste(if n == "split" { s.splitn(max.saturating_add(1), cle).map(texte).collect() } else { let mut r: Vec<Valeur> = s.rsplitn(max.saturating_add(1), cle).map(texte).collect(); r.reverse(); r })); }
                };
                r.shrink_to_fit();
                liste(r.into_iter().map(texte).collect())
            }
            "splitlines" => liste(s.lines().map(texte).collect()),
            "strip" | "lstrip" | "rstrip" => { let c = signes(self)?; let f = |x: char| c.as_ref().map_or(x.is_whitespace(), |c| c.contains(x)); texte(match n { "strip" => s.trim_matches(f), "lstrip" => s.trim_start_matches(f), _ => s.trim_end_matches(f) }) }
            "upper" => texte(s.to_uppercase()), "lower" | "casefold" => texte(s.to_lowercase()),
            "capitalize" => { let mut c = s.chars(); texte(c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase())) }
            "title" => { let mut debut = true; texte(s.chars().flat_map(|c| { let r: Vec<char> = if debut { c.to_uppercase().collect() } else { c.to_lowercase().collect() }; debut = !c.is_alphabetic(); r }).collect::<String>()) }
            "swapcase" => texte(s.chars().flat_map(|c| if c.is_uppercase() { c.to_lowercase().collect::<Vec<_>>() } else { c.to_uppercase().collect() }).collect::<String>()),
            "replace" => { let (x, y) = (mot(self, 0)?, mot(self, 1)?); let k = match arg(2, "count") { Some(v) => usize::try_from(self.entier(&v)?).unwrap_or(usize::MAX), None => usize::MAX }; if x.is_empty() && s.len() * y.len() > 1_000_000 { return self.faute("Texte trop long."); } texte(s.replacen(&*x, &y, k)) }
            "startswith" | "endswith" => { let l = match l.first() { Some(Valeur::Tuple(l)) => (**l).clone(), Some(v) => vec![v.clone()], None => Vec::new() }; let mut r = false; for v in &l { let x = self.chaine(v)?; r |= if n == "startswith" { s.starts_with(&*x) } else { s.ends_with(&*x) }; } Valeur::Bool(r) }
            "find" | "index" => { let d = match arg(1, "start") { Some(v) => { let k = self.compte(&v, usize::MAX >> 1)?; s.char_indices().nth(k).map_or(s.len(), |x| x.0) } None => 0 }; match s[d..].find(&*mot(self, 0)?) { Some(i) => Valeur::Ent(rang(d + i)), None if n == "find" => Valeur::Ent(-1), None => return self.faute("Cette valeur n'est pas dans le texte.") } }
            "rfind" | "rindex" => match s.rfind(&*mot(self, 0)?) { Some(i) => Valeur::Ent(rang(i)), None if n == "rfind" => Valeur::Ent(-1), None => return self.faute("Cette valeur n'est pas dans le texte.") },
            "count" => { let m = mot(self, 0)?; Valeur::Ent(s.matches(&*m).count() as i64) }
            "isdigit" | "isnumeric" | "isdecimal" => lettres(|c| c.is_numeric()), "isalpha" => lettres(char::is_alphabetic), "isalnum" => lettres(char::is_alphanumeric), "isspace" => lettres(char::is_whitespace),
            "isidentifier" => lettres(|c| c.is_alphanumeric() || c == '_'),
            "isupper" => Valeur::Bool(s.chars().any(char::is_uppercase) && !s.chars().any(char::is_lowercase)), "islower" => Valeur::Bool(s.chars().any(char::is_lowercase) && !s.chars().any(char::is_uppercase)),
            "zfill" => { let k = self.compte(l.first().unwrap_or(&Valeur::Rien), 1000)?; texte(cadre(s.to_string(), '0', '=', k)) }
            "ljust" | "rjust" | "center" => { let k = self.compte(l.first().unwrap_or(&Valeur::Rien), 1000)?; let c = match l.get(1) { Some(v) => self.chaine(v)?.chars().next().unwrap_or(' '), None => ' ' }; texte(cadre(s.to_string(), c, match n { "ljust" => '<', "rjust" => '>', _ => '^' }, k)) }
            "partition" => { let m = mot(self, 0)?; match s.split_once(&*m) { Some((x, y)) => tuple(vec![texte(x), Valeur::Texte(m), texte(y)]), None => tuple(vec![Valeur::Texte(s.clone()), texte(""), texte("")]) } }
            "rpartition" => { let m = mot(self, 0)?; match s.rsplit_once(&*m) { Some((x, y)) => tuple(vec![texte(x), Valeur::Texte(m), texte(y)]), None => tuple(vec![texte(""), texte(""), Valeur::Texte(s.clone())]) } }
            "removeprefix" => { let m = mot(self, 0)?; texte(s.strip_prefix(&*m).unwrap_or(s)) }
            "removesuffix" => { let m = mot(self, 0)?; texte(s.strip_suffix(&*m).unwrap_or(s)) }
            "maketrans" => { let (y, z) = (mot(self, 0)?, l.get(1).map(|v| self.chaine(v)).transpose()?); dico(s.chars().zip(y.chars()).map(|(x, y)| (Valeur::Ent(i64::from(u32::from(x))), texte(y.to_string()))).chain(z.iter().flat_map(|z| z.chars().map(|c| (Valeur::Ent(i64::from(u32::from(c))), Valeur::Rien)))).collect()) }
            "translate" => { let Some(Valeur::Dict(d)) = l.first() else { return self.faute("translate attend un dictionnaire.") }; let d = d.borrow(); let mut r = String::new(); for c in s.chars() { match d.lit(&Valeur::Ent(i64::from(u32::from(c)))) { None => r.push(c), Some(Valeur::Rien) => {} Some(v) => r.push_str(&match v.entier() { Some(k) => char::from_u32(k as u32).map_or(String::new(), String::from), None => v.montre() }) } } texte(r) }
            "encode" => liste(s.bytes().map(|b| Valeur::Ent(i64::from(b))).collect()),
            "expandtabs" => texte(s.replace('\t', "        ")),
            _ => return self.faute(format!("« {n} » n'existe pas pour un texte.")),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_format_ecrit_comme_python() {
        let f = |v: Valeur, f: &str| formate(&v, f).unwrap_or_else(|e| e);
        let r = Valeur::Reel;
        for (v, s, attendu) in [(r(3.14159), "8.2f", "    3.14"), (r(1e6), ",.0f", "1,000,000"), (Valeur::Ent(7), ">03d", "007"), (r(0.5), ".0%", "50%"), (Valeur::Ent(5), "04b", "0101"), (r(-3.5), "08.2f", "-0003.50"), (texte("a"), "*^5", "**a**"), (Valeur::Ent(255), "#x", "0xff"),
            (r(1234.5678), ".3g", "1.23e+03"), (r(0.0001234), "g", "0.0001234"), (r(100000.0), "g", "100000"), (r(1e7), "g", "1e+07"), (r(2.0), "+.1f", "+2.0"), (r(1234567.891), "_.2f", "1_234_567.89"), (r(12345.678), "e", "1.234568e+04"), (texte("abcdef"), ".3", "abc"), (r(3.0), ".3", "3.0"), (Valeur::Ent(1234567), ",", "1,234,567"), (Valeur::Complexe(1.0, -2.0), ".1f", "1.0-2.0j"), (Valeur::Ent(-5), "=+6d", "-    5")] {
            assert_eq!(f(v, s), attendu, "{s}");
        }
        let p = |s: &str, v: Valeur| pourcent(s, &v).map(|v| v.montre()).unwrap_or_else(|e| e);
        assert_eq!(p("%.2f et %d%%", tuple(vec![r(3.14159), Valeur::Ent(4)])), "3.14 et 4%");
        assert_eq!(p("%5s|%-5s|%05d", tuple(vec![texte("a"), texte("b"), Valeur::Ent(42)])), "    a|b    |00042");
        assert_eq!(p("%s", tuple(vec![])), "Il manque une valeur pour ce format.");
    }
}
