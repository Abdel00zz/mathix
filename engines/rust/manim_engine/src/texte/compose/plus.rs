//! Commandes TeX moins courantes : flèches étirées, arcs et crochets couchés, traits de biffure, tailles,
//! chimie, unités, accents de texte, et les signes Unicode écrits directement dans une formule.
use super::*;
use crate::scene::geometrie::P3;

/// Le signe d'un clavier, et la commande qui le dessine.
const CLAVIER: &[(char, &str)] = &[('≠', "\\neq"), ('∉', "\\notin"), ('ℝ', "\\mathbb{R}"), ('ℕ', "\\mathbb{N}"), ('ℤ', "\\mathbb{Z}"), ('ℚ', "\\mathbb{Q}"), ('ℂ', "\\mathbb{C}"), ('ℙ', "\\mathbb{P}"), ('∑', "\\sum"), ('∏', "\\prod"), ('∬', "\\iint"), ('∭', "\\iiint"), ('∮', "\\oint"),
    ('‖', "\\Vert"), ('⟂', "\\perp"), ('•', "\\bullet"), ('●', "\\mdblkcircle"), ('○', "\\bigcirc"), ('♥', "\\varheartsuit"), ('½', "\\frac12"), ('¼', "\\frac14"), ('¾', "\\frac34"), ('⅓', "\\frac13"), ('⅔', "\\frac23"), ('⇔', "\\Leftrightarrow"), ('⟶', "\\longrightarrow"), ('⟹', "\\Longrightarrow"), ('⟺', "\\Longleftrightarrow"),
    ('≔', "\\coloneqq"), ('≜', "\\triangleq"), ('⊄', "\\not\\subset"), ('∌', "\\not\\ni"), ('⋯', "\\cdots"), ('⋮', "\\vdots"), ('⋱', "\\ddots"), ('©', "\\copyright"), ('′', "\\prime"), ('ı', "\\imath"), ('∆', "\\Delta"), ('Ω', "\\Omega"), ('µ', "\\mu"), ('ℓ', "\\ell"), ('⊥', "\\perp"), ('⌀', "\\varnothing"), ('◯', "\\bigcirc"), ('▪', "\\blacksquare")];
const HAUTS: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ⁿⁱ";
const BAS: &str = "₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎";
const SIMPLES: &str = "0123456789+-=()ni";

pub(super) fn clavier(c: char) -> Option<&'static str> { CLAVIER.iter().find(|x| x.0 == c).map(|x| x.1) }
/// Un chiffre en exposant ou en indice : vers le haut ou non, et le signe ordinaire.
pub(super) fn exposant(c: char) -> Option<(bool, &'static str)> {
    let (haut, i) = HAUTS.chars().position(|x| x == c).map(|i| (true, i)).or_else(|| BAS.chars().position(|x| x == c).map(|i| (false, i)))?;
    Some((haut, &SIMPLES[i..=i]))
}
/// Le même signe dans un texte ordinaire : composé comme une petite formule.
pub(super) fn dans_un_texte(c: char, f: u8) -> Option<Boite> {
    if let Some((haut, s)) = exposant(c) {
        let mut b = Boite::default();
        let x = signe(f, s.chars().next()? as u32, 0.66).or_else(|| signe(MAIN, s.chars().next()? as u32, 0.66))?;
        let w = x.w;
        b.pose(x, 0.02, if haut { 0.36 } else { -0.15 });
        b.w = w + 0.05;
        return Some(b);
    }
    let partie = Cell::new(0);
    Lecteur { s: clavier(c)?, i: 0, police: Police::Math, partie: &partie, couleur: None, niveau: 1, taille: 1.0 }.liste(Style::T, Fin::Tout).ok()
}

/// Bande d'épaisseur `e` le long d'une ligne de points, fermée : elle se remplit comme une lettre.
fn bande(l: &[[f64; 2]], e: f64) -> Vec<P3> {
    let n = l.len();
    let cote = |s: f64| -> Vec<[f64; 2]> {
        (0..n).map(|i| {
            let (a, b) = (l[i.saturating_sub(1)], l[(i + 1).min(n - 1)]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let d = dx.hypot(dy).max(1e-9);
            [l[i][0] - s * dy / d * e / 2.0, l[i][1] + s * dx / d * e / 2.0]
        }).collect()
    };
    let mut t = cote(1.0);
    let mut r = cote(-1.0);
    r.reverse();
    t.extend(r);
    ferme(&t)
}
/// Contour fermé fait de segments.
fn ferme(l: &[[f64; 2]]) -> Vec<P3> {
    let mut r = Vec::with_capacity(4 * l.len());
    for (i, a) in l.iter().enumerate() {
        let b = l[(i + 1) % l.len()];
        let m = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, 0.0];
        r.extend([m(0.0), m(1.0 / 3.0), m(2.0 / 3.0), m(1.0)]);
    }
    r
}
/// Arc couché de largeur `w` et de hauteur `h`.
fn arc(w: f64, h: f64, e: f64) -> Vec<P3> { bande(&(0..=24).map(|i| { let t = i as f64 / 24.0; [w * t, 4.0 * h * t * (1.0 - t)] }).collect::<Vec<_>>(), e) }

/// Flèche de la largeur voulue : les bouts gardent leur dessin, un trait les relie.
fn etiree(nom: &str, w: f64, k: f64) -> Boite {
    // (bout gauche, bout droit, double)
    let (g, d, double) = match nom {
        "leftarrow" => (Some(0x2190), None, false), "leftrightarrow" => (Some(0x2190), Some(0x2192), false), "Rightarrow" => (None, Some(0x21d2), true), "Leftarrow" => (Some(0x21d0), None, true),
        "Leftrightarrow" => (Some(0x21d0), Some(0x21d2), true), "mapsto" => (None, Some(0x2192), false), "hookrightarrow" => (Some(0x21aa), Some(0x2192), false), "hookleftarrow" => (Some(0x2190), Some(0x21a9), false),
        "rightharpoonup" => (None, Some(0x21c0), false), "leftharpoonup" => (Some(0x21bc), None, false), "twoheadrightarrow" => (None, Some(0x21a0), false), _ => (None, Some(0x2192), false),
    };
    let s = |c: u32| signe(MAIN, c, k).or_else(|| signe(AMS, c, k)).unwrap_or_default();
    let (g, d) = (g.map(s), d.map(s));
    let mini = g.iter().chain(&d).fold(0.0, |m: f64, b| m.max(b.w));
    let w = w.max(mini);
    let mut b = Boite::default();
    let (x0, x1) = (if g.is_some() { 0.3 * k } else { 0.05 * k }, w - if d.is_some() { 0.3 * k } else { 0.05 * k });
    for y in if double { &[0.133, 0.327][..] } else { &[0.23][..] } { b.pieces.push(Piece { forme: Forme::Regle((x1 - x0) / k, 0.04), x: x0, y: y * k, k, partie: 0, couleur: None }); }
    if nom == "mapsto" { b.pieces.push(Piece { forme: Forme::Regle(0.04, 0.29), x: 0.05 * k, y: 0.105 * k, k, partie: 0, couleur: None }); }
    if let Some(g) = g { b.pose(g, 0.0, 0.0); }
    if let Some(d) = d { let x = w - d.w; b.pose(d, x, 0.0); }
    b.w = w;
    (b.h, b.d) = (0.511 * k, 0.0);
    b
}

/// Une formule de chimie, réécrite en TeX : `H2O`, `SO4^2-`, `2H2 + O2 -> 2H2O`.
fn chimie(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let (mut r, mut i, mut avant) = (String::new(), 0, ' ');
    while i < c.len() {
        let suite: String = c[i..].iter().take(4).collect();
        if let Some((n, t)) = [("<=>", "\\rightleftharpoons"), ("<->", "\\leftrightarrow"), ("->", "\\longrightarrow"), ("<-", "\\longleftarrow")].iter().find(|x| suite.starts_with(x.0)) { r.push_str(&format!(" {t} ")); i += n.len(); avant = ' '; continue; }
        match c[i] {
            x if x.is_ascii_digit() && (avant.is_alphabetic() || matches!(avant, ')' | ']')) => { r.push_str("_{"); while i < c.len() && c[i].is_ascii_digit() { r.push(c[i]); i += 1; } r.push('}'); avant = '0'; continue; }
            '^' | '_' => {
                r.push(c[i]);
                r.push('{');
                i += 1;
                if c.get(i) == Some(&'{') { i += 1; while i < c.len() && c[i] != '}' { r.push(c[i]); i += 1; } i += 1; } else { while i < c.len() && (c[i].is_ascii_digit() || matches!(c[i], '+' | '-')) { r.push(c[i]); i += 1; } }
                r.push('}');
                avant = '0';
                continue;
            }
            // Une charge collée à la lettre : « Na+ ».
            x @ ('+' | '-') if avant != ' ' && c.get(i + 1).is_none_or(|y| matches!(y, ' ' | ')' | ']')) => { r.push_str(&format!("^{{{x}}}")); }
            ' ' => { r.push_str("\\;"); avant = ' '; i += 1; continue; }
            x if x.is_alphabetic() => { r.push_str(&format!("\\mathrm{{{x}}}")); }
            x => r.push(x),
        }
        avant = c[i];
        i += 1;
    }
    r
}
/// Unités de siunitx : `\metre\per\second\squared` ou « m/s ».
fn unites(s: &str) -> String {
    const U: &[(&str, &str)] = &[("kilo", "k"), ("centi", "c"), ("milli", "m"), ("micro", "\\mu "), ("nano", "n"), ("mega", "M"), ("giga", "G"), ("metre", "m"), ("meter", "m"), ("gram", "g"), ("second", "s"), ("ampere", "A"), ("kelvin", "K"), ("mole", "mol"), ("newton", "N"), ("joule", "J"), ("watt", "W"), ("volt", "V"), ("ohm", "\\Omega "), ("hertz", "Hz"),
        ("pascal", "Pa"), ("litre", "L"), ("liter", "L"), ("hour", "h"), ("minute", "min"), ("day", "d"), ("coulomb", "C"), ("radian", "rad"), ("percent", "\\%"), ("degree", "^\\circ "), ("celsius", "{}^\\circ C"), ("squared", "^2"), ("cubed", "^3"), ("per", "/")];
    let mut r = String::new();
    let mut s = s;
    while let Some(i) = s.find('\\') {
        r.push_str(&s[..i]);
        let n = s[i + 1..].bytes().take_while(u8::is_ascii_alphabetic).count();
        let nom = &s[i + 1..i + 1 + n];
        match U.iter().find(|x| x.0 == nom) { Some(x) => r.push_str(x.1), None => { r.push('\\'); r.push_str(nom); } }
        s = &s[i + 1 + n..];
    }
    r.push_str(s);
    r
}

/// Accent écrit à la main dans un texte : « \'e », « \c c ».
pub(super) fn accent(nom: &str, g: &str, f: u8) -> Res<Boite> {
    let lettre = g.trim_start_matches('\\').chars().next().unwrap_or('e');
    let rang = "aeiouyAEIOUY".chars().position(|x| x == lettre);
    let c = match nom { "c" => Some(if lettre == 'C' { 'Ç' } else { 'ç' }), _ => rang.and_then(|i| (match nom { "`" => "àèìòùỳÀÈÌÒÙỲ", "'" => "áéíóúýÁÉÍÓÚÝ", "^" => "âêîôûŷÂÊÎÔÛŶ", _ => "äëïöüÿÄËÏÖÜŸ" }).chars().nth(i)) };
    lettre_texte(c.unwrap_or(lettre), f)
}

impl<'a> Lecteur<'a> {
    /// Compose un texte TeX écrit par le moteur, à la place d'une commande.
    fn recompose(&self, tex: &str, st: Style, police: Police) -> Res<Boite> {
        if self.niveau > 40 { return Err("formule trop imbriquée".into()); }
        Lecteur { s: tex, i: 0, police, partie: self.partie, couleur: self.couleur.clone(), niveau: self.niveau + 1, taille: 1.0 }.liste(st, Fin::Tout)
    }
    pub(super) fn touche(&self, tex: &'static str, st: Style) -> Res<(Classe, Boite, bool)> { Lecteur { s: tex, i: 0, police: self.police, partie: self.partie, couleur: self.couleur.clone(), niveau: self.niveau + 1, taille: 1.0 }.atome(st) }
    fn trace(&self, l: Vec<P3>, x: f64, y: f64) -> Piece { self.dessin(Forme::Trace(Rc::new(l)), x, y) }

    /// Une étiquette posée sur l'atome, ou dessous, comme pour une accolade.
    fn etiquette(&mut self, b: Boite, bas: bool, st: Style) -> Res<(Classe, Boite, bool)> {
        let (mut sup, mut sub) = (None, None);
        self.blancs();
        if bas && self.voir() == Some('_') { self.i += 1; sub = Some(self.groupe(st.sub())?); } else if !bas && self.voir() == Some('^') { self.i += 1; sup = Some(self.groupe(st.sup())?); }
        Ok((Op, bornes(b, sup, sub, st.k()), true))
    }

    pub(super) fn autre(&mut self, nom: &str, st: Style) -> Res<Option<(Classe, Boite, bool)>> {
        let k = st.k();
        let simple = |b: Boite| Ok(Some((Ord, b, false)));
        let nu = |f: u8, c: u32| signe(f, c, k).unwrap_or_default();
        match nom {
            "cdots" | "dotsi" => Ok(Some((Interne, self.marque(nu(MAIN, 0x22ef)), false))),
            "vdots" => simple(self.marque(nu(MAIN, 0x22ee))),
            "iddots" | "adots" => {
                let mut b = Boite { w: 1.282 * k, ..Boite::default() };
                for j in 0..3 { let mut p = nu(MAIN, '.' as u32); p.w = 0.0; b.pose(p, (0.2 + 0.33 * f64::from(j)) * k, (0.12 + 0.3 * f64::from(j)) * k); }
                b.h = 0.823 * k;
                Ok(Some((Interne, self.marque(b), false)))
            }
            "coloneqq" | "coloneq" | "eqqcolon" => {
                let (mut p, e) = (nu(MAIN, ':' as u32), nu(MAIN, '=' as u32));
                for q in &mut p.pieces { q.y += 0.035 * k; }
                let mut b = Boite::default();
                let (x, y) = if nom == "eqqcolon" { (e, p) } else { (p, e) };
                b.suit(x);
                b.w -= 0.05 * k;
                b.suit(y);
                Ok(Some((Rel, self.marque(b), false)))
            }
            "colon" => Ok(Some((Ponct, self.marque(nu(MAIN, ':' as u32)), false))),
            "imath" => simple(self.marque(nu(ITALIQUE, 0x131))),
            "jmath" => simple(self.marque(nu(ITALIQUE, 0x237))),
            "ulcorner" | "llcorner" => Ok(Some((Ouvre, self.marque(nu(AMS, if nom == "ulcorner" { 0x250c } else { 0x2514 })), false))),
            "urcorner" | "lrcorner" => Ok(Some((Ferme, self.marque(nu(AMS, if nom == "urcorner" { 0x2510 } else { 0x2518 })), false))),
            "copyright" => {
                let mut b = nu(MAIN, 0x25ef);
                let c = signe(MAIN, 'c' as u32, 0.75 * k).unwrap_or_default();
                let (w, x, y) = (b.w, (b.w - c.w) / 2.0, AXE * k - c.h / 2.0);
                b.pose(c, x, y);
                b.w = w;
                simple(self.marque(b))
            }
            "euro" => simple(self.marque(mise(lettre_texte('€', MAIN)?, k))),
            // Pleins, parce que la police n'a que le contour.
            "mdblkcircle" => { let mut b = nu(MAIN, 0x2219); let n = 1.9; for p in &mut b.pieces { p.k *= n; p.y = AXE * k - n * AXE * k; } b.w *= n; (b.h, b.d) = (AXE * k + 0.37 * k, 0.12 * k); simple(self.marque(b)) }
            "varheartsuit" => { let mut b = nu(MAIN, 0x2661); if let Some(g) = glyphes::glyphe(MAIN, 0x2661) { let l = glyphes::contour(&g); if let Some(s) = crate::scene::geometrie::sous_chemins(&l).first() { b.pieces = vec![Piece { k, ..self.trace(l[s.clone()].to_vec(), 0.0, 0.0) }]; } } simple(self.marque(b)) }
            "varlimsup" | "varliminf" => {
                let (_, x, _) = self.operateur("lim", st, true)?;
                let e = REGLE[st.i()] * k;
                let b = if nom == "varliminf" { souligne(x, e) } else { let mut b = x; let y = b.h + 3.0 * e; let p = self.dessin(Forme::Regle(b.w, e), 0.0, y); b.pieces.push(p); b.h = y + 2.0 * e; b };
                Ok(Some((Op, self.marque(b), true)))
            }
            "injlim" => self.operateur("inj lim", st, true).map(Some),
            "projlim" => self.operateur("proj lim", st, true).map(Some),
            "oiint" | "oiiint" => {
                let (_, mut b, _) = self.touche(if nom == "oiint" { "\\iint" } else { "\\iiint" }, st)?;
                let (rx, ry, y) = (0.36 * b.w, 0.17 * if st.grand() { 1.35 } else { 1.0 } * k, AXE * k);
                let l: Vec<[f64; 2]> = (0..=40).map(|i| { let t = f64::from(i) / 40.0 * std::f64::consts::TAU; [rx * t.cos(), ry * t.sin()] }).collect();
                let p = self.trace(bande(&l, 0.045 * k), b.w / 2.0, y);
                b.pieces.push(p);
                Ok(Some((Op, b, false)))
            }
            "dddot" | "ddddot" => {
                let mut b = self.groupe(st.serre())?;
                let n = if nom == "dddot" { 3 } else { 4 };
                let (w, y) = (b.w, b.h - b.h.min(OEIL * k));
                let point = nu(MAIN, 0x2d9);
                let pas = 0.19 * k;
                let x0 = (w - b.italique - point.w - pas * f64::from(n - 1)) / 2.0 + b.biais;
                for j in 0..n { b.pose(self.marque(point.clone()), x0 + pas * f64::from(j), y); }
                b.w = w;
                simple(b)
            }
            "underrightarrow" | "underleftarrow" | "underleftrightarrow" => {
                let mut b = self.groupe(st)?;
                let l = b.w.max(0.888 * k);
                let y = -b.d - 0.22 * k;
                let p = Piece { k, ..self.dessin(Forme::Fleche(l / k, match nom { "underleftarrow" => -1, "underleftrightarrow" => 0, _ => 1 }), (b.w - l) / 2.0, y) };
                b.pieces.push(p);
                b.d += 0.38 * k;
                b.seul = false;
                simple(b)
            }
            "overbracket" | "underbracket" | "overparen" | "wideparen" | "overarc" | "underparen" | "underarc" | "overgroup" => {
                let bas = nom.starts_with("under");
                let mut b = self.groupe(if nom.ends_with("bracket") { Style::D } else { st.serre() })?;
                let (w, e) = (b.w.max(0.3 * k), 0.045 * k);
                let h = if nom.ends_with("bracket") { 0.16 * k } else { (0.12 * w).clamp(0.1 * k, 0.3 * k) };
                let mut l = if nom.ends_with("bracket") { ferme(&[[0.0, 0.0], [0.0, h], [w, h], [w, 0.0], [w - e, 0.0], [w - e, h - e], [e, h - e], [e, 0.0]]) } else { arc(w, h, e) };
                if bas { for q in &mut l { q[1] = -q[1]; } }
                let y = if bas { -b.d - 0.1 * k } else { b.h + 0.08 * k };
                let p = self.trace(l, (b.w - w) / 2.0, y);
                b.pieces.push(p);
                if bas { b.d += 0.12 * k + h } else { b.h += 0.12 * k + h }
                b.seul = false;
                if nom.ends_with("bracket") { self.etiquette(b, bas, st).map(Some) } else { simple(b) }
            }
            "genfrac" => {
                let (g, d) = (self.brut()?, self.brut()?);
                let e = self.brut()?;
                let s = match self.brut()?.trim() { "0" => Style::D, "1" => Style::T, "2" => Style(4), "3" => Style(6), _ => st };
                let n = self.groupe(s.num())?;
                let partie = self.partie.get();
                let x = self.groupe(s.den())?;
                let sans = !e.trim().is_empty() && dimension(e) == 0.0;
                let mut b = self.fraction(n, x, s, sans, partie);
                // La fraction sans barre arrive entre parenthèses : on garde celles que l'auteur demande.
                if sans { let bord = delimiteur("(", if s.grand() { 2.39 } else { 1.01 } * s.k(), s.k())?; let nb = bord.pieces.len(); b.pieces.drain(..nb); b.pieces.truncate(b.pieces.len() - nb); for p in &mut b.pieces { p.x -= bord.w; } b.w -= 2.0 * bord.w; }
                if g.trim().is_empty() && d.trim().is_empty() { return simple(b); }
                Ok(Some((Interne, self.encadre(if g.trim().is_empty() { "." } else { g.trim() }, if d.trim().is_empty() { "." } else { d.trim() }, b, s.k(), partie, partie)?, false)))
            }
            "substack" => { let g = self.brut()?; let (b, _) = self.sous(g, self.police)?.tableau("subarray", Style(st.0.max(4)))?; simple(b) }
            "sideset" => {
                let (g, d) = (self.brut()?, self.brut()?);
                let (c, x, l) = { self.blancs(); self.atome(st)? };
                let strut = Boite { h: x.h, d: x.d, ..Boite::default() };
                let g = self.sous(g, self.police)?.scripts(strut.clone(), st, false)?;
                let d = self.sous(d, self.police)?.scripts(strut, st, false)?;
                let mut b = g;
                b.suit(x);
                b.suit(d);
                Ok(Some((c, b, l)))
            }
            "prescript" => {
                let (h, b) = (self.brut()?, self.brut()?);
                let vide = Boite { h: 0.68 * k, ..Boite::default() };
                let tex = format!("^{{{h}}}_{{{b}}}");
                let mut g = Lecteur { s: &tex, i: 0, police: self.police, partie: self.partie, couleur: self.couleur.clone(), niveau: self.niveau + 1, taille: 1.0 }.scripts(vide, st, false)?;
                let x = self.groupe(st)?;
                g.suit(x);
                simple(g)
            }
            "cancel" | "bcancel" | "xcancel" | "sout" => {
                let mut b = self.groupe(st)?;
                let (w, h, d, m, e) = (b.w, b.h, b.d, 0.08 * k, 0.05 * k);
                let mut l = Vec::new();
                if nom == "sout" { l.push([[-m, 0.28 * k], [w + m, 0.28 * k]]); }
                if matches!(nom, "cancel" | "xcancel") { l.push([[-m, -d - m], [w + m, h + m]]); }
                if matches!(nom, "bcancel" | "xcancel") { l.push([[-m, h + m], [w + m, -d - m]]); }
                for t in l { let p = self.trace(bande(&t, e), 0.0, 0.0); b.pieces.push(p); }
                b.seul = false;
                simple(b)
            }
            "phantom" | "hphantom" | "vphantom" | "smash" => {
                self.option();
                let mut b = self.groupe(st)?;
                if nom != "smash" { b.pieces.clear(); }
                if matches!(nom, "hphantom" | "smash") { (b.h, b.d) = (0.0, 0.0); }
                if nom == "vphantom" { b.w = 0.0; }
                b.seul = false;
                simple(b)
            }
            "mathstrut" => simple(Boite { h: 0.75 * k, d: 0.25 * k, ..Boite::default() }),
            "strut" => simple(Boite { h: 0.7 * k, d: 0.3 * k, ..Boite::default() }),
            "raisebox" => { let h = dimension(self.brut()?) * k; let g = self.brut()?; let x = self.prose(g, Police::Droit, k)?; let mut b = Boite { w: x.w, ..Boite::default() }; b.pose(x, 0.0, h); simple(b) }
            "rule" => { let y = self.option().map_or(0.0, dimension) * k; let (w, h) = (dimension(self.brut()?) * k, dimension(self.brut()?) * k); let p = self.dessin(Forme::Regle(w, h), 0.0, y); simple(Boite { w, h: h + y, d: -y.min(0.0), pieces: vec![p], ..Boite::default() }) }
            "mathtt" | "texttt" | "mathfrak" | "frak" | "mathnormal" | "pmb" | "mathbfit" | "mathsfit" | "mathup" => {
                let p = match nom { "mathtt" | "texttt" => Police::Machine, "mathfrak" | "frak" => Police::Gothique, "mathnormal" => Police::Math, "pmb" | "mathbfit" => Police::Gras, "mathsfit" => Police::Sans, _ => Police::Droit };
                let g = self.brut()?;
                if nom == "texttt" { return self.prose(g, p, k).and_then(simple); }
                self.sous(g, p)?.liste(st, Fin::Tout).and_then(simple)
            }
            "it" | "cal" | "scr" | "sf" | "tt" | "sl" | "mit" => { self.police = match nom { "cal" | "scr" => Police::Ronde, "sf" => Police::Sans, "tt" => Police::Machine, "mit" => Police::Math, _ => Police::Penchee }; simple(Boite::default()) }
            "textsc" => { let g = self.brut()?; self.capitales(g, k).and_then(simple) }
            "mathord" => { let b = self.groupe(st)?; simple(b) }
            "mathopen" => Ok(Some((Ouvre, self.groupe(st)?, false))),
            "mathclose" => Ok(Some((Ferme, self.groupe(st)?, false))),
            "mathpunct" => Ok(Some((Ponct, self.groupe(st)?, false))),
            "mathinner" => Ok(Some((Interne, self.groupe(st)?, false))),
            "pod" => { let g = self.brut()?; simple(self.recompose(&format!("\\quad({g})"), st, self.police)?) }
            "colorbox" | "fcolorbox" => {
                let bord = if nom == "fcolorbox" { Some(self.brut()?) } else { None };
                let fond = self.brut()?;
                let g = self.brut()?;
                let x = self.prose(g, Police::Droit, k)?;
                let m = 0.3 * k;
                let (w, h, d) = (x.w + 2.0 * m, x.h + m, x.d + m);
                let mut b = Boite { w, h, d, ..Boite::default() };
                let e = 0.04 * k;
                if let Some(c) = bord { b.pieces.push(Piece { couleur: Some(c.into()), ..self.dessin(Forme::Regle(w + 2.0 * e, h + d + 2.0 * e), -e, -d - e) }); }
                b.pieces.push(Piece { couleur: Some(fond.into()), ..self.dessin(Forme::Regle(w, h + d), 0.0, -d) });
                b.pose(x, m, 0.0);
                simple(b)
            }
            "tag" => { let etoile = self.reste().starts_with('*'); if etoile { self.i += 1; } let g = self.brut()?; let mut b = Boite { w: 2.0 * k, ..Boite::default() }; let x = self.prose(g, Police::Droit, k)?; if etoile { b.suit(x); } else { b.suit(self.marque(nu(MAIN, '(' as u32))); b.suit(x); b.suit(self.marque(nu(MAIN, ')' as u32))); } simple(b) }
            "ce" | "cf" => { let g = self.brut()?; simple(self.recompose(&chimie(g), st, Police::Droit)?) }
            "num" => { let g = self.brut()?; simple(self.recompose(&g.replace(',', "{,}"), st, Police::Droit)?) }
            "si" | "unit" => { let g = self.brut()?; simple(self.recompose(&unites(g), st, Police::Droit)?) }
            "SI" | "qty" => { let (n, u) = (self.brut()?, self.brut()?); simple(self.recompose(&format!("{}\\,{}", n.replace(',', "{,}"), unites(u)), st, Police::Droit)?) }
            "ang" => { let g = self.brut()?; simple(self.recompose(&format!("{g}^\\circ"), st, Police::Droit)?) }
            "bigsqcup" | "bigodot" | "biguplus" => {
                let c = match nom { "bigsqcup" => 0x2a06, "bigodot" => 0x2a00, _ => 0x2a04 };
                let u = signe(GRANDE + if st.grand() { 2 } else { 1 }, c, k).unwrap_or_default();
                let y = AXE * k - (u.h - u.d) / 2.0;
                let mut b = Boite { w: u.w, h: f64::MIN, d: f64::MIN, ..Boite::default() };
                b.pose(u, 0.0, y);
                b.seul = true;
                Ok(Some((Op, self.marque(b), true)))
            }
            "LaTeX" | "TeX" => {
                let mut b = Boite::default();
                if nom == "LaTeX" { b.suit(nu(MAIN, 'L' as u32)); let a = signe(MAIN, 'A' as u32, 0.7 * k).unwrap_or_default(); let w = b.w; b.pose(a.clone(), w - 0.36 * k, 0.21 * k); b.w = w - 0.36 * k + a.w - 0.15 * k; }
                b.suit(nu(MAIN, 'T' as u32));
                b.w -= 0.1667 * k;
                let e = nu(MAIN, 'E' as u32);
                let w = b.w;
                b.pose(e.clone(), w, -0.22 * k);
                b.w = w + e.w - 0.125 * k;
                b.suit(nu(MAIN, 'X' as u32));
                simple(self.marque(b))
            }
            n if n.starts_with('x') && matches!(&n[1..], "rightarrow" | "leftarrow" | "leftrightarrow" | "Rightarrow" | "Leftarrow" | "Leftrightarrow" | "mapsto" | "hookrightarrow" | "hookleftarrow" | "rightharpoonup" | "leftharpoonup" | "twoheadrightarrow") => {
                let sous = self.option().map(|o| self.sous(o, self.police)?.liste(st.sub(), Fin::Tout)).transpose()?;
                let sur = self.groupe(st.sup())?;
                let w = sur.w.max(sous.as_ref().map_or(0.0, |b| b.w)) + 0.8 * k;
                let mut b = self.marque(etiree(&n[1..], w, k));
                let (w, axe, jeu) = (b.w, 0.23 * k, if n[1..].starts_with(|c: char| c.is_uppercase()) { 0.27 } else { 0.16 } * k);
                let (x, y) = ((w - sur.w) / 2.0, axe + jeu + sur.d);
                if sur.w > 0.0 { b.pose(sur, x, y); }
                if let Some(s) = sous { let (x, y) = ((w - s.w) / 2.0, axe - jeu - s.h); b.pose(s, x, y); }
                b.w = w;
                Ok(Some((Rel, b, false)))
            }
            _ => Ok(None),
        }
    }

    /// Petites capitales : les minuscules deviennent des capitales réduites.
    fn capitales(&self, g: &str, k: f64) -> Res<Boite> {
        let mut b = Boite::default();
        for c in g.chars() { let petite = c.is_lowercase(); let c = c.to_uppercase().next().unwrap_or(c); b.suit(mise(lettre_texte(c, MAIN)?, if petite { 0.78 } else { 1.0 })); }
        Ok(self.marque(mise(b, k)))
    }

    /// Contenu d'une case de `tabular`, où l'on écrit du texte et non une formule.
    pub(super) fn cellule(&mut self) -> Res<Boite> {
        let r = self.reste();
        let (mut p, mut dollar, mut saute, mut fin) = (0, false, false, r.len());
        for (i, c) in r.char_indices() {
            if saute { saute = false; continue; }
            match c {
                '{' => p += 1, '}' => p -= 1, '$' => dollar = !dollar,
                '&' if p == 0 && !dollar => { fin = i; break; }
                '\\' => { if p == 0 && !dollar && (r[i..].starts_with("\\\\") || r[i..].starts_with("\\end") || r[i..].starts_with("\\hline") || r[i..].starts_with("\\cline")) { fin = i; break; } saute = true; }
                _ => {}
            }
        }
        self.i += fin;
        self.prose(r[..fin].trim(), Police::Droit, 1.0)
    }
}

/// L'habit d'une lettre dans un texte : sa police, sa taille, sa hauteur sur la ligne, ses traits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habit { pub police: u8, pub gras: bool, pub penche: bool, pub taille: f64, pub leve: f64, pub souligne: bool, pub barre: bool }
impl Habit {
    pub const SIMPLE: Self = Self { police: SANS, gras: false, penche: false, taille: 1.0, leve: 0.0, souligne: false, barre: false };
    /// La police réelle, et s'il faut pencher ses lettres soi-même.
    fn choix(&self) -> (u8, bool) {
        match (self.police, self.gras, self.penche) {
            (SANS, true, p) => (SANS_GRASSE, p), (SANS, _, true) => (SANS_PENCHEE, false),
            (MAIN, true, p) => (GRASSE, p), (MAIN, _, true) => (ITALIQUE, false),
            (f, _, p) => (f, p),
        }
    }
}
/// Une ligne de texte, chaque lettre avec son habit. Rend la boîte et, pour chaque pièce, le rang de sa lettre ;
/// les soulignements viennent à la fin.
pub fn ligne(l: &[(char, Habit)]) -> Res<(Boite, Vec<usize>)> {
    let (mut b, mut rangs) = (Boite::default(), Vec::new());
    let mut bords = Vec::with_capacity(l.len());
    for (k, (c, h)) in l.iter().enumerate() {
        let (f, penche) = h.choix();
        let g = lettre_texte(*c, f)?;
        let debut = b.w;
        for mut p in g.pieces {
            if penche && let Forme::Signe(f, c, _) = p.forme && let Some(g) = glyphes::glyphe(f, c) { p.forme = Forme::Trace(Rc::new(glyphes::contour(&g).iter().map(|q| [q[0] + 0.21 * q[1], q[1], 0.0]).collect())); }
            b.pieces.push(Piece { x: debut + p.x * h.taille, y: p.y * h.taille + h.leve, k: p.k * h.taille, ..p });
            rangs.push(k);
        }
        b.w += g.w * h.taille;
        b.h = b.h.max(g.h * h.taille + h.leve);
        b.d = b.d.max(g.d * h.taille - h.leve);
        bords.push((debut, b.w));
    }
    for (vu, y) in [(l.iter().map(|x| x.1.souligne).collect::<Vec<_>>(), -0.15), (l.iter().map(|x| x.1.barre).collect(), 0.2)] {
        let mut k = 0;
        while k < l.len() {
            if !vu[k] { k += 1; continue; }
            let fin = k + vu[k..].iter().take_while(|x| **x).count();
            let (x0, x1, h) = (bords[k].0, bords[fin - 1].1, l[k].1);
            if x1 > x0 { b.pieces.push(Piece { forme: Forme::Regle((x1 - x0) / h.taille, 0.05), x: x0, y: y * h.taille + h.leve, k: h.taille, partie: 0, couleur: None }); rangs.push(k); }
            k = fin;
        }
    }
    Ok((b, rangs))
}
