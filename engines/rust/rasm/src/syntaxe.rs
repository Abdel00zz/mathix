//! Des jetons à l'arbre. Une instruction par ligne ; un bloc est en retrait sous sa ligne.

use crate::arbre::{Aspect, Cible, E, Exp, Geste, I, Instr, Rythme, Tour};
use crate::avis::{Avis, ECRITURE, LIMITE, Lieu, cle, suggestion};
use crate::mots::{J, Jeton, Ligne};

type R<T> = Result<T, Avis>;

pub const VERBES: [(&str, &str); 14] = [
    ("trace", "trace"), ("montre", "montre"), ("affiche", "montre"), ("place", "place"), ("ecris", "ecris"), ("pousse", "pousse"), ("cache", "cache"), ("efface", "cache"),
    ("souligne", "souligne"), ("entoure", "entoure"), ("signale", "signale"), ("colore", "colore"), ("transforme", "transforme"), ("bouge", "bouge"),
];
/// Les mots qui ouvrent une ligne.
pub const MOTS_CLES: [&str; 35] = [
    "titre", "vue", "repère", "curseur", "choix", "bascule", "mobile", "étape", "bilan", "affiche", "mission", "guide", "style", "pour", "si", "sinon", "outil", "donne", "tikz",
    "trace", "montre", "place", "écris", "pousse", "cache", "efface", "souligne", "entoure", "signale", "colore", "transforme", "bouge", "avance", "zoome", "attends",
];
pub const COULEURS: [(&str, &str); 11] = [
    ("noir", "black"), ("bleu", "blue"), ("gris", "gray"), ("rouge", "red"), ("vert", "green"), ("orange", "orange"), ("violet", "violet"), ("blanc", "white"), ("marron", "brown"), ("rose", "pink"), ("turquoise", "teal"),
];
/// « bleue », « bleus » et « bleu » sont la même couleur.
pub fn couleur(m: &str) -> Option<&'static str> {
    let k = cle(m);
    let k = if matches!(k.as_str(), "gris" | "grise" | "grises") { "gris" } else { k.trim_end_matches('s') };
    COULEURS.iter().find(|(n, _)| k == *n || k == format!("{n}e") || (*n == "blanc" && k == "blanche") || (*n == "violet" && k == "violette")).map(|x| x.1)
}
fn allure(m: &str) -> Option<&'static str> {
    Some(match cle(m).as_str() {
        "rebond" | "rebondissant" => "rebond",
        "elastique" => "elastique",
        "lineaire" | "regulier" | "continu" => "lineaire",
        "douceur" | "doux" => "lisse",
        "lance" => "lance",
        "pose" => "pose",
        _ => return None,
    })
}
/// `(AB)` : deux noms de points accolés.
pub fn points_colles(m: &str) -> Vec<String> {
    let mut r: Vec<String> = Vec::new();
    for c in m.chars() {
        if c.is_uppercase() {
            r.push(c.to_string());
        } else if (c.is_ascii_digit() || c == '\'' || c == '_') && !r.is_empty() {
            if let Some(d) = r.last_mut() { d.push(c); }
        } else {
            return Vec::new();
        }
    }
    r
}

pub struct Lecteur<'a> {
    pub j: &'a [Jeton],
    pub i: usize,
    ligne: u32,
    fond: usize,
}

impl<'a> Lecteur<'a> {
    pub fn new(j: &'a [Jeton], ligne: u32) -> Self {
        Lecteur { j, i: 0, ligne, fond: 0 }
    }
    fn vu(&self, k: usize) -> Option<&'a J> {
        self.j.get(self.i + k).map(|j| &j.j)
    }
    fn lieu(&self) -> Lieu {
        self.j.get(self.i).map(|j| j.lieu).unwrap_or_else(|| self.j.last().map_or(Lieu { ligne: self.ligne, col: 1, fin: 2 }, |j| Lieu { ligne: j.lieu.ligne, col: j.lieu.fin, fin: j.lieu.fin + 1 }))
    }
    fn depuis(&self, i: usize) -> Lieu {
        let a = self.j.get(i).map_or_else(|| self.lieu(), |j| j.lieu);
        let b = self.j.get(self.i.saturating_sub(1).max(i)).map_or(a, |j| j.lieu);
        Lieu { ligne: a.ligne, col: a.col, fin: if a.ligne == b.ligne { b.fin } else { a.fin } }
    }
    pub fn fini(&self) -> bool {
        self.i >= self.j.len()
    }
    fn dit(j: Option<&J>) -> String {
        match j {
            None => "la fin de la ligne".into(),
            Some(J::Mot(m)) => format!("« {m} »"),
            Some(J::Nb(x)) => format!("« {x} »"),
            Some(J::Txt(_)) => "un texte".into(),
            Some(J::Op(o)) => format!("« {o} »"),
        }
    }
    pub fn faute<T>(&self, texte: impl Into<String>, aide: impl Into<String>) -> R<T> {
        let l = self.lieu();
        Err(Avis { code: ECRITURE, grave: true, ligne: l.ligne, col: l.col, fin: l.fin, texte: texte.into(), aide: aide.into() })
    }
    fn op(&mut self, o: &str) -> bool {
        let ok = matches!(self.vu(0), Some(J::Op(x)) if *x == o);
        self.i += usize::from(ok);
        ok
    }
    fn exige(&mut self, o: &str, aide: &str) -> R<()> {
        if self.op(o) { Ok(()) } else { self.faute(format!("Ici, « {o} » est attendu, pas {}.", Self::dit(self.vu(0))), aide) }
    }
    fn mot_est(&self, k: usize, m: &str) -> bool {
        matches!(self.vu(k), Some(J::Mot(x)) if cle(x) == m)
    }
    fn mot(&mut self, m: &str) -> bool {
        let ok = self.mot_est(0, m);
        self.i += usize::from(ok);
        ok
    }
    fn mots(&mut self, l: &[&str]) -> bool {
        let ok = l.iter().enumerate().all(|(k, m)| if *m == "-" { matches!(self.vu(k), Some(J::Op("-"))) } else { self.mot_est(k, m) });
        if ok { self.i += l.len(); }
        ok
    }
    fn nom(&mut self) -> R<(String, Lieu)> {
        let l = self.lieu();
        if let Some(J::Mot(m)) = self.vu(0) {
            self.i += 1;
            return Ok((m.clone(), l));
        }
        self.faute(format!("Un nom est attendu, pas {}.", Self::dit(self.vu(0))), "")
    }
    fn texte(&mut self) -> Option<String> {
        if let Some(J::Txt(t)) = self.vu(0) {
            self.i += 1;
            return Some(t.clone());
        }
        None
    }
    fn exige_texte(&mut self, exemple: &str) -> R<String> {
        self.texte().map_or_else(|| self.faute(format!("Un texte entre guillemets est attendu, pas {}.", Self::dit(self.vu(0))), format!("Par exemple : {exemple}")), Ok)
    }

    /* ---------- expressions ---------- */
    pub fn exp(&mut self) -> R<Exp> {
        self.fond += 1;
        if self.fond > 60 {
            let l = self.lieu();
            return Err(Avis { code: LIMITE, grave: true, ligne: l.ligne, col: l.col, fin: l.fin, texte: "Ce calcul a trop de parenthèses emboîtées.".into(), aide: "Donnez un nom à une partie du calcul.".into() });
        }
        let r = self.ou();
        self.fond -= 1;
        r
    }
    fn binaire(&mut self, l: &[(&str, &'static str)], suivant: fn(&mut Self) -> R<Exp>) -> R<Exp> {
        let d = self.i;
        let mut a = suivant(self)?;
        while let Some(o) = l.iter().find(|(o, _)| match self.vu(0) { Some(J::Op(x)) => x == o, Some(J::Mot(m)) => cle(m) == *o, _ => false }) {
            self.i += 1;
            let b = suivant(self)?;
            a = Exp { e: E::Bin(o.1, a.into(), b.into()), lieu: self.depuis(d) };
        }
        Ok(a)
    }
    fn ou(&mut self) -> R<Exp> {
        self.binaire(&[("ou", "||")], Self::et)
    }
    fn et(&mut self) -> R<Exp> {
        self.binaire(&[("et", "&&")], Self::compare)
    }
    fn compare(&mut self) -> R<Exp> {
        self.binaire(&[("<", "<"), (">", ">"), ("<=", "<="), (">=", ">="), ("==", "=="), ("!=", "!=")], Self::plage)
    }
    fn plage(&mut self) -> R<Exp> {
        let d = self.i;
        let a = self.somme()?;
        if self.op("..") {
            let b = self.somme()?;
            return Ok(Exp { e: E::Plage(a.into(), b.into()), lieu: self.depuis(d) });
        }
        Ok(a)
    }
    fn somme(&mut self) -> R<Exp> {
        self.binaire(&[("+", "+"), ("-", "-")], Self::produit)
    }
    fn produit(&mut self) -> R<Exp> {
        self.binaire(&[("*", "*"), ("/", "/")], Self::signe)
    }
    fn signe(&mut self) -> R<Exp> {
        let d = self.i;
        if self.op("-") {
            let a = self.signe()?;
            return Ok(Exp { e: E::Moins(a.into()), lieu: self.depuis(d) });
        }
        if self.op("+") { return self.signe(); }
        self.accole()
    }
    /// `2x`, `3(x+1)` : un nombre collé à ce qu'il multiplie.
    fn accole(&mut self) -> R<Exp> {
        let d = self.i;
        let a = self.puissance()?;
        let nombre = self.i > d && matches!(self.j[self.i - 1].j, J::Nb(_)) && self.i == d + 1;
        let colle = self.j.get(self.i).is_some_and(|j| self.i > 0 && j.lieu.ligne == self.j[self.i - 1].lieu.ligne && j.lieu.col == self.j[self.i - 1].lieu.fin);
        if nombre && colle && matches!(self.vu(0), Some(J::Mot(_) | J::Op("("))) {
            let b = self.puissance()?;
            return Ok(Exp { e: E::Bin("*", a.into(), b.into()), lieu: self.depuis(d) });
        }
        Ok(a)
    }
    fn puissance(&mut self) -> R<Exp> {
        let d = self.i;
        let a = self.suffixe()?;
        if self.op("^") {
            let b = self.signe()?;
            return Ok(Exp { e: E::Bin("^", a.into(), b.into()), lieu: self.depuis(d) });
        }
        Ok(a)
    }
    fn suffixe(&mut self) -> R<Exp> {
        let d = self.i;
        let mut a = self.atome()?;
        loop {
            if self.op("°") {
                a = Exp { e: E::Degre(a.into()), lieu: self.depuis(d) };
            } else if matches!(self.vu(0), Some(J::Op("."))) && (self.mot_est(1, "x") || self.mot_est(1, "y")) {
                self.i += 1;
                let (n, _) = self.nom()?;
                a = Exp { e: E::Champ(a.into(), cle(&n)), lieu: self.depuis(d) };
            } else {
                return Ok(a);
            }
        }
    }
    fn tour(&mut self) -> R<Tour> {
        let (v, _) = self.nom()?;
        if !(self.mot("de") || self.op("=")) { return self.faute("« de » est attendu.", format!("Par exemple : pour {v} de 1 à 5")); }
        let p = self.somme()?;
        if !(self.mot("a") || self.op("..")) { return self.faute("« à » est attendu.", format!("Par exemple : pour {v} de 1 à 5")); }
        let q = self.somme()?;
        let pas = if self.mot("pas") { Some(self.somme()?) } else { None };
        Ok(Tour { v, de: p, a: q, pas })
    }
    fn arguments(&mut self) -> R<(Vec<Exp>, Vec<(String, Exp)>)> {
        let (mut a, mut n) = (Vec::new(), Vec::new());
        if self.op(")") { return Ok((a, n)); }
        loop {
            if let (Some(J::Mot(m)), Some(J::Op("="))) = (self.vu(0), self.vu(1)) {
                let m = m.clone();
                self.i += 2;
                n.push((cle(&m), self.exp()?));
            } else {
                a.push(self.exp()?);
            }
            if self.op(")") { return Ok((a, n)); }
            if !self.op(",") { return self.faute(format!("Dans cette parenthèse, « , » ou « ) » est attendu, pas {}.", Self::dit(self.vu(0))), ""); }
        }
    }
    fn atome(&mut self) -> R<Exp> {
        let d = self.i;
        let e = match self.vu(0) {
            Some(J::Nb(x)) => { self.i += 1; E::Nb(*x) }
            Some(J::Txt(t)) => { self.i += 1; E::Txt(t.clone()) }
            Some(J::Mot(m)) => {
                self.i += 1;
                if self.op("(") {
                    let (a, n) = self.arguments()?;
                    E::Appel(m.clone(), a, n)
                } else if self.op("[") {
                    let k = self.exp()?;
                    self.exige("]", "")?;
                    E::Indice(m.clone(), k.into())
                } else {
                    E::Nom(m.clone())
                }
            }
            /* [A1 B1], [A1 B1), (A1 B1) : deux noms séparés par un blanc */
            Some(J::Op(o @ ("(" | "["))) if matches!((self.vu(1), self.vu(2), self.vu(3)), (Some(J::Mot(_)), Some(J::Mot(b)), Some(J::Op("]" | ")"))) if b != "pour") => {
                let ouvre = *o;
                self.i += 1;
                let mut l = Vec::new();
                for _ in 0..2 { let k = self.i; if let Some(J::Mot(m)) = self.vu(0) { let e = E::Nom(m.clone()); self.i += 1; l.push(Exp { e, lieu: self.depuis(k) }); } }
                let ferme = if self.op("]") { "]" } else { self.i += 1; ")" };
                let f = match (ouvre, ferme) { ("[", "]") => "segment", ("[", _) => "demi_droite", ("(", ")") => "droite", _ => return self.faute("Ces parenthèses ne se répondent pas.", "[AB] : segment ; (AB) : droite ; [AB) : demi-droite") };
                E::Appel(f.into(), l, Vec::new())
            }
            Some(J::Op("(")) => {
                if let (Some(J::Mot(m)), Some(J::Op(")"))) = (self.vu(1), self.vu(2)) {
                    if points_colles(m).len() == 2 {
                        self.i += 3;
                        return Ok(Exp { e: E::Droite(m.clone()), lieu: self.depuis(d) });
                    }
                }
                self.i += 1;
                let a = self.exp()?;
                if self.op(",") || self.op(";") {
                    let b = self.exp()?;
                    self.exige(")", "Un point s’écrit (x, y).")?;
                    E::Couple(a.into(), b.into())
                } else {
                    self.exige(")", "Une parenthèse n’est pas fermée.")?;
                    return Ok(Exp { e: a.e, lieu: self.depuis(d) });
                }
            }
            Some(J::Op("[")) => {
                if let (Some(J::Mot(m)), Some(J::Op(")"))) = (self.vu(1), self.vu(2)) {
                    if points_colles(m).len() == 2 {
                        self.i += 3;
                        return Ok(Exp { e: E::Demi(m.clone()), lieu: self.depuis(d) });
                    }
                }
                self.i += 1;
                let mut l = Vec::new();
                if self.op("]") { return Ok(Exp { e: E::Liste(l), lieu: self.depuis(d) }); }
                loop {
                    l.push(self.exp()?);
                    if l.len() == 1 && self.mot("pour") {
                        let t = self.tour()?;
                        self.exige("]", "")?;
                        return Ok(Exp { e: E::Chaque(l.remove(0).into(), t.into()), lieu: self.depuis(d) });
                    }
                    if self.op("]") { break E::Liste(l); }
                    if !self.op(",") { return self.faute(format!("Dans cette liste, « , » ou « ] » est attendu, pas {}.", Self::dit(self.vu(0))), ""); }
                }
            }
            j => return self.faute(format!("Une valeur est attendue, pas {}.", Self::dit(j)), ""),
        };
        Ok(Exp { e, lieu: self.depuis(d) })
    }
    fn liste(&mut self) -> R<Vec<Exp>> {
        let mut l = vec![self.exp()?];
        while self.op(",") { l.push(self.exp()?); }
        Ok(l)
    }

    /* ---------- aspect et rythme ---------- */
    fn teinte(&mut self) -> Option<String> {
        let Some(J::Mot(m)) = self.vu(0) else { return None };
        let c = couleur(m)?;
        self.i += 1;
        Some(if self.mot("clair") || self.mot("claire") { format!("{c}!35") } else if self.mot("pale") { format!("{c}!14") } else if self.mot("fonce") || self.mot("foncee") { format!("{c}!70!black") } else { c.into() })
    }
    fn position(&mut self) -> Option<&'static str> {
        const L: [(&[&str], &str); 12] = [
            (&["en", "haut", "a", "droite"], "above right"), (&["en", "haut", "a", "gauche"], "above left"), (&["en", "bas", "a", "droite"], "below right"), (&["en", "bas", "a", "gauche"], "below left"),
            (&["au", "-", "dessus"], "above"), (&["au", "-", "dessous"], "below"), (&["en", "-", "dessous"], "below"), (&["en", "haut"], "above"), (&["en", "bas"], "below"), (&["en", "dessous"], "below"),
            (&["a", "droite"], "right"), (&["a", "gauche"], "left"),
        ];
        L.iter().find(|(m, _)| self.mots(m)).map(|x| x.1)
    }
    /// Un mot d'aspect ou de rythme ; faux si la suite n'en est pas un.
    fn detail(&mut self, a: &mut Aspect, r: &mut Rythme) -> R<bool> {
        if let Some(p) = self.position() { a.position = Some(p); return Ok(true); }
        if self.mots(&["en", "cascade"]) { r.cascade = true; return Ok(true); }
        let i = self.i;
        let en = self.mot("en") || self.mots(&["a", "vitesse"]) || self.mot("avec");
        if let Some(c) = self.teinte() { a.couleur = Some(c); return Ok(true); }
        if let Some(J::Mot(m)) = self.vu(0) {
            if en { if let Some(x) = allure(m) { self.i += 1; r.allure = Some(x); return Ok(true); } }
            if en && cle(m) == "constante" { self.i += 1; r.allure = Some("lineaire"); return Ok(true); }
            let tres = cle(m) == "tres";
            let m = if tres { match self.vu(1) { Some(J::Mot(x)) => x, _ => m } } else { m };
            let k = cle(m);
            let fait = match k.trim_end_matches('s') {
                "epai" | "epaisse" => { a.trait_ = Some(if tres { "ultra thick" } else { "very thick" }); true }
                "gra" => { a.trait_ = Some("very thick"); true }
                "fin" | "fine" => { a.trait_ = Some(if tres { "very thin" } else { "thin" }); true }
                "pointille" => { a.tirets = Some("densely dotted"); true }
                "tiret" => { a.tirets = Some("dashed"); true }
                "plein" | "pleine" => { a.tirets = Some("solid"); true }
                "rempli" | "remplie" => { self.i += 1; self.mot("en"); let c = self.teinte(); a.rempli = Some(c); return Ok(true); }
                "flechee" | "fleche" => { a.fleche = Some("->"); true }
                "double" | "bifleche" | "biflechee" => { a.fleche = Some("<->"); true }
                "nomme" | "nommee" | "note" | "notee" => {
                    self.i += 1;
                    let l = self.lieu();
                    a.nom = Some((self.exige_texte("nommé \"$M'$\"")?, l));
                    return Ok(true);
                }
                _ => false,
            };
            if fait { self.i += 1 + usize::from(tres); return Ok(true); }
            if k == "sans" && self.mot_est(1, "nom") { self.i += 2; a.sans_nom = true; return Ok(true); }
            if k == "pendant" {
                self.i += 1;
                return self.duree().map(|d| { r.duree = Some(d); true });
            }
        }
        if matches!(self.vu(0), Some(J::Nb(_))) && self.mot_est(1, "s") { return self.duree().map(|d| { r.duree = Some(d); true }); }
        self.i = i;
        Ok(false)
    }
    fn duree(&mut self) -> R<f64> {
        let Some(J::Nb(x)) = self.vu(0) else { return self.faute("Une durée est attendue.", "Par exemple : pendant 1.5 s") };
        if !(0.05..=30.0).contains(x) { return self.faute("Une durée va de 0.05 à 30 secondes.", ""); }
        self.i += 1;
        let _ = self.mot("s") || self.mot("secondes") || self.mot("seconde");
        Ok(*x)
    }
    fn aspect(&mut self, a: &mut Aspect, r: &mut Rythme) -> R<()> {
        while !self.fini() {
            if self.op(",") { continue; }
            if !self.detail(a, r)? { break; }
        }
        Ok(())
    }
    pub fn fin(&mut self) -> R<()> {
        if self.fini() { return Ok(()); }
        let aide = match self.vu(0) {
            Some(J::Mot(m)) => suggestion(m, COULEURS.iter().map(|c| c.0).chain(["épais", "fin", "pointillés", "tirets", "rempli", "nommé", "pendant", "cascade", "sans nom", "au-dessus", "pour", "si"].into_iter())),
            _ => String::new(),
        };
        if let (Some(J::Mot(en)), Some(J::Mot(m))) = (self.vu(0), self.vu(1)) && en == "en" {
            let m = m.clone();
            let k = cle(&m);
            let aide = match COULEURS.iter().find(|x| x.1 == k) {
                Some(x) => format!("Écrivez « en {} ».", x.0),
                None => format!("Les couleurs : {}.", COULEURS.iter().map(|x| x.0).collect::<Vec<_>>().join(", ")),
            };
            self.i += 1;
            return self.faute(format!("Je ne connais pas « en {m} »."), aide);
        }
        self.faute(format!("La ligne devrait s’arrêter avant {}.", Self::dit(self.vu(0))), aide)
    }

    /// La ligne définit un nom : « A = », « A, B = », « P[2] = ». « trace [AB] » n'en définit pas.
    fn definit(&self) -> bool {
        match self.vu(1) {
            Some(J::Op("=" | ",")) => true,
            Some(J::Op("[")) => {
                let mut n = 0;
                for (k, j) in self.j[self.i..].iter().enumerate().skip(1) {
                    match j.j { J::Op("[") => n += 1, J::Op("]") => { n -= 1; if n == 0 { return matches!(self.vu(k + 1), Some(J::Op("=" | ","))) && (matches!(self.vu(k + 1), Some(J::Op("="))) || self.j.iter().any(|j| j.j == J::Op("="))); } } _ => {} }
                }
                false
            }
            _ => false,
        }
    }

    /* ---------- gestes ---------- */
    fn geste(&mut self, r: &mut Rythme) -> R<Option<Geste>> {
        let Some(J::Mot(m)) = self.vu(0) else { return Ok(None) };
        let k = cle(m);
        /* « a vers 5 » */
        if self.mot_est(1, "vers") {
            let l = self.lieu();
            let n = m.clone();
            self.i += 2;
            let v = self.exp()?;
            self.aspect(&mut Aspect::default(), r)?;
            return Ok(Some(Geste::Vers(n, l, v)));
        }
        if self.definit() { return Ok(None); }
        let g = match k.as_str() {
            "attends" => { self.i += 1; return Ok(Some(Geste::Attends(self.duree()?))); }
            "avance" => {
                self.i += 1;
                let s = self.exp()?;
                if !(self.mot("a") || self.mot("jusqu'a")) { return self.faute("« à » est attendu.", "Par exemple : avance S à 3"); }
                Geste::Avance(s, self.exp()?)
            }
            "zoome" => {
                self.i += 1;
                if !self.mot("sur") { return self.faute("« sur » est attendu.", "Par exemple : zoome sur A fois 3, puis « dézoome »"); }
                let p = self.exp()?;
                if !self.mot("foi") && !self.mot("fois") { return self.faute("« fois » est attendu.", "Par exemple : zoome sur A fois 3"); }
                Geste::Zoome(Some((p, self.exp()?)))
            }
            "dezoome" => { self.i += 1; Geste::Zoome(None) }
            _ => {
                let Some((_, v)) = VERBES.iter().find(|(n, _)| *n == k) else { return Ok(None) };
                self.i += 1;
                match *v {
                    "transforme" => {
                        let a = self.exp()?;
                        if !self.mot("en") { return self.faute("« en » est attendu.", "Par exemple : transforme F en G"); }
                        Geste::Transforme(a, self.exp()?)
                    }
                    "bouge" => {
                        let a = self.exp()?;
                        if !self.mot("vers") { return self.faute("« vers » est attendu.", "Par exemple : bouge A vers (3, 2)"); }
                        Geste::Bouge(a, self.exp()?)
                    }
                    v => {
                        let mut a = Aspect::default();
                        let mut l = self.liste()?;
                        if let ([Exp { e: E::Txt(_), lieu }], true) = (l.as_slice(), !self.fini()) {
                            /* écris "…" en (2, 1) | au-dessus de A | en bleu */
                            let (lieu, i) = (*lieu, self.i);
                            a.position = self.position();
                            let ici = if a.position.is_some() { self.mot("de") } else { self.mot("en") && !matches!(self.vu(0), Some(J::Mot(m)) if couleur(m).is_some() || allure(m).is_some() || cle(m) == "cascade") };
                            if ici {
                                let p = self.exp()?;
                                let t = l.remove(0);
                                l.push(Exp { e: E::Appel("texte".into(), vec![t, p], vec![]), lieu });
                            } else if a.position.is_none() {
                                self.i = i;
                            }
                        }
                        self.aspect(&mut a, r)?;
                        return Ok(Some(Geste::Sur(v, l, a)));
                    }
                }
            }
        };
        self.aspect(&mut Aspect::default(), r)?;
        Ok(Some(g))
    }
    fn cible(&mut self) -> R<Cible> {
        let (nom, lieu) = self.nom()?;
        let indice = if self.op("[") { let k = self.exp()?; self.exige("]", "")?; Some(k) } else { None };
        Ok(Cible { nom, indice, lieu })
    }
    fn plage_seule(&mut self) -> R<Exp> {
        let e = self.exp()?;
        if matches!(e.e, E::Plage(..)) { return Ok(e); }
        Err(Avis { code: ECRITURE, grave: true, ligne: e.lieu.ligne, col: e.lieu.col, fin: e.lieu.fin, texte: "Un intervalle est attendu.".into(), aide: "Par exemple : -2..5".into() })
    }
}

/* ---------- instructions ---------- */
struct Blocs<'a> {
    l: &'a [Ligne],
    i: usize,
    avis: &'a mut Vec<Avis>,
}

/// Lit tout le programme. Une ligne fautive est signalée, et la lecture continue.
pub fn programme(l: &[Ligne], avis: &mut Vec<Avis>) -> Vec<Instr> {
    let mut b = Blocs { l, i: 0, avis };
    b.suite(0, 0)
}

impl Blocs<'_> {
    /// Les instructions d'un bloc : toutes les lignes dont le retrait est au moins `mini`.
    fn suite(&mut self, mini: usize, fond: usize) -> Vec<Instr> {
        let mut r: Vec<Instr> = Vec::new();
        while let Some(l) = self.l.get(self.i) {
            if l.retrait < mini { break; }
            if l.brut.is_some() { self.i += 1; continue; }
            let i = self.i;
            match self.instruction(fond) {
                Ok(Some(x)) => r.push(x),
                Ok(None) => {}
                Err(a) => self.avis.push(a),
            }
            if self.i == i { self.i += 1; }
        }
        r
    }
    fn bloc(&mut self, retrait: usize, fond: usize, lieu: Lieu) -> R<Vec<Instr>> {
        if fond > 12 { return Err(Avis { code: LIMITE, grave: true, ligne: lieu.ligne, col: lieu.col, fin: lieu.fin, texte: "Trop de blocs emboîtés.".into(), aide: "Utilisez un outil pour ranger une partie du code.".into() }); }
        match self.l.get(self.i) {
            Some(l) if l.retrait > retrait => Ok(self.suite(retrait + 1, fond + 1)),
            _ => Ok(Vec::new()),
        }
    }
    fn instruction(&mut self, fond: usize) -> R<Option<Instr>> {
        let l = &self.l[self.i];
        let mut q = Lecteur::new(&l.jetons, l.no);
        self.i += 1;
        let lieu = q.lieu();
        let k = match q.vu(0) { Some(J::Mot(m)) => cle(m), _ => String::new() };
        let suite_def = q.definit();
        let fait = |i| Ok(Some(Instr { i, lieu }));
        /* deux points en fin de ligne : un bloc suit */
        let ouvre = |q: &mut Lecteur| -> R<()> { if q.op(":") { q.fin() } else { q.faute("« : » est attendu à la fin de cette ligne.", "Le bloc s’écrit dessous, en retrait.") } };
        if !suite_def || matches!(k.as_str(), "vue" | "repere") {
            match k.as_str() {
                "titre" => { q.i += 1; let t = q.exige_texte("titre \"Le théorème de Thalès\"")?; q.fin()?; return fait(I::Titre(t)); }
                "vue" => { q.i += 1; let x = q.plage_seule()?; q.exige(",", "Par exemple : vue -1..6, -1..4")?; let y = q.plage_seule()?; q.fin()?; return fait(I::Vue(x, y)); }
                "repere" => {
                    q.i += 1;
                    let x = q.plage_seule()?;
                    q.exige(",", "Par exemple : repère -1..6, -1..4")?;
                    let y = q.plage_seule()?;
                    let (mut grille, mut valeurs, mut pas, mut noms) = (true, true, None, Vec::new());
                    while !q.fini() {
                        if q.op(",") { continue; }
                        if q.mots(&["sans", "grille"]) { grille = false; } else if q.mots(&["sans", "valeurs"]) { valeurs = false; } else if q.mot("pas") { pas = Some(q.exp()?); } else if let Some(t) = q.texte() { noms.push(t); } else { return q.faute("Cette précision n’est pas comprise.", "On peut écrire : sans grille, sans valeurs, pas 2, \"$t$\", \"$v$\""); }
                    }
                    return fait(I::Repere { x, y, grille, valeurs, pas, noms });
                }
                "curseur" => {
                    q.i += 1;
                    let nom = q.cible()?;
                    let ex = "Par exemple : curseur a = 1 de 0 à 5 pas 0.1";
                    q.exige("=", ex)?;
                    let v = q.exp()?;
                    if !q.mot("de") { return q.faute("« de » est attendu.", ex); }
                    let de = q.somme()?;
                    if !(q.mot("a") || q.op("..")) { return q.faute("« à » est attendu.", ex); }
                    let a = q.somme()?;
                    let pas = if q.mot("pas") { Some(q.somme()?) } else { None };
                    let texte = q.texte();
                    q.fin()?;
                    return fait(I::Curseur { nom, v, de, a, pas, texte });
                }
                "choix" => {
                    q.i += 1;
                    let nom = q.cible()?;
                    let ex = "Par exemple : choix m = 1 \"somme\", \"produit\"";
                    q.exige("=", ex)?;
                    let v = q.exp()?;
                    let mut noms = vec![q.exige_texte(ex)?];
                    while q.op(",") { noms.push(q.exige_texte(ex)?); }
                    q.fin()?;
                    return fait(I::Choix { nom, v, noms });
                }
                "bascule" => { q.i += 1; let nom = q.cible()?; q.exige("=", "Par exemple : bascule h = 0 \"Montrer la hauteur\"")?; let v = q.exp()?; let texte = q.exige_texte("bascule h = 0 \"Montrer la hauteur\"")?; q.fin()?; return fait(I::Bascule { nom, v, texte }); }
                "mobile" => {
                    q.i += 1;
                    let nom = q.cible()?;
                    q.exige("=", "Par exemple : mobile M = (2, 1)")?;
                    let v = q.exp()?;
                    let (mut sur, mut dans, mut pas) = (None, None, None);
                    loop {
                        if q.op(",") { continue; }
                        if q.mot("sur") { sur = Some(q.exp()?); } else if q.mot("dans") { let x = q.plage_seule()?; q.exige(",", "Par exemple : dans 0..5, 0..3")?; dans = Some((x, q.plage_seule()?)); } else if q.mot("pas") { pas = Some(q.exp()?); } else { break; }
                    }
                    let mut aspect = Aspect::default();
                    q.aspect(&mut aspect, &mut Rythme::default())?;
                    q.fin()?;
                    return fait(I::Mobile { nom, v, sur, dans, pas, aspect });
                }
                "etape" | "bilan" => {
                    q.i += 1;
                    let texte = q.exige_texte("étape \"On trace la hauteur.\" :")?;
                    if !q.fini() { ouvre(&mut q)?; }
                    let corps = self.bloc(l.retrait, fond, lieu)?;
                    return fait(I::Etape { texte, bilan: k == "bilan", corps });
                }
                "affiche" if matches!(q.vu(1), Some(J::Txt(_))) => { q.i += 1; let t = q.exige_texte("")?; let si = if q.mot("si") { Some(q.exp()?) } else { None }; q.fin()?; return fait(I::Affiche(t, si)); }
                "mission" => { q.i += 1; let t = q.exige_texte("mission \"Rendez l’aire maximale.\" : a > 4")?; q.exige(":", "Après « : », écrivez la condition à atteindre.")?; let c = q.exp()?; q.fin()?; return fait(I::Mission(t, c)); }
                "guide" => { q.i += 1; let mut n = vec![q.nom()?.0]; while q.op(",") { n.push(q.nom()?.0); } q.exige(":", "Par exemple : guide M : \"Déplacez $M$.\"")?; let t = q.exige_texte("guide M : \"Déplacez $M$.\"")?; q.fin()?; return fait(I::Guide(n, t)); }
                "style" => { q.i += 1; let e = q.liste()?; let mut a = Aspect::default(); q.op(":"); q.aspect(&mut a, &mut Rythme::default())?; q.fin()?; return fait(I::Style(e, a)); }
                "pour" => { q.i += 1; let t = q.tour()?; ouvre(&mut q)?; let c = self.bloc(l.retrait, fond, lieu)?; return fait(I::Pour(t, c)); }
                "si" => {
                    q.i += 1;
                    let c = q.exp()?;
                    ouvre(&mut q)?;
                    let oui = self.bloc(l.retrait, fond, lieu)?;
                    let mut non = Vec::new();
                    if let Some(s) = self.l.get(self.i).filter(|s| s.retrait == l.retrait && matches!(s.jetons.first().map(|j| &j.j), Some(J::Mot(m)) if cle(m) == "sinon")) {
                        let mut q = Lecteur::new(&s.jetons, s.no);
                        q.i = 1;
                        ouvre(&mut q)?;
                        self.i += 1;
                        non = self.bloc(l.retrait, fond, lieu)?;
                    }
                    return fait(I::Si(c, oui, non));
                }
                "sinon" => return q.faute("« sinon » vient juste après un bloc « si ».", ""),
                "outil" => {
                    q.i += 1;
                    let (nom, _) = q.nom()?;
                    q.exige("(", "Par exemple : outil etoile(A, r) :")?;
                    let mut params = Vec::new();
                    while !q.op(")") { params.push(q.nom()?.0); if !q.op(",") && !matches!(q.vu(0), Some(J::Op(")"))) { return q.faute("« , » ou « ) » est attendu.", ""); } }
                    ouvre(&mut q)?;
                    let corps = self.bloc(l.retrait, fond, lieu)?;
                    return fait(I::Outil { nom, params, corps });
                }
                "donne" => { q.i += 1; let e = q.exp()?; q.fin()?; return fait(I::Donne(e)); }
                "tikz" => {
                    q.i += 1;
                    ouvre(&mut q)?;
                    let mut t = Vec::new();
                    while let Some(Ligne { brut: Some(b), no, .. }) = self.l.get(self.i) { t.push((*no, b.clone())); self.i += 1; }
                    return fait(I::Tikz(t));
                }
                _ => {}
            }
        }
        /* « trace d = droite(A, B) » : nommer et tracer d'un coup */
        let nomme = matches!(q.vu(1), Some(J::Mot(_))) && l.jetons.iter().enumerate().skip(2).find(|(_, j)| !matches!(j.j, J::Mot(_) | J::Op(","))).is_some_and(|(_, j)| j.j == J::Op("="));
        /* gestes séparés par « ; » : ils jouent ensemble */
        let mut ry = Rythme::default();
        if !nomme && let Some(g) = q.geste(&mut ry)? {
            let mut gs = vec![g];
            while q.op(";") { match q.geste(&mut ry)? { Some(g) => gs.push(g), None => return q.faute("Un geste est attendu après « ; ».", "Par exemple : trace AB ; place M") } }
            q.fin()?;
            return fait(I::Gestes(gs, ry));
        }
        /* f(x) = … */
        if let (Some(J::Mot(f)), Some(J::Op("("))) = (q.vu(0), q.vu(1)) {
            let mut j = 2;
            let mut p = Vec::new();
            while let Some(J::Mot(m)) = q.vu(j) { p.push(m.clone()); j += 1; if matches!(q.vu(j), Some(J::Op(","))) { j += 1; } else { break; } }
            if !p.is_empty() && matches!(q.vu(j), Some(J::Op(")"))) && matches!(q.vu(j + 1), Some(J::Op("="))) {
                q.i += j + 2;
                let corps = q.exp()?;
                q.fin()?;
                return fait(I::Fonction { nom: f.clone(), params: p, corps });
            }
        }
        let mut montre = None;
        if nomme && let Some((_, v)) = VERBES.iter().find(|(n, _)| *n == k) {
            q.i += 1;
            montre = Some(*v);
        }
        if !matches!(q.vu(0), Some(J::Mot(_))) { return q.faute(format!("Une ligne ne commence pas par {}.", Lecteur::dit(q.vu(0))), "Elle commence par un nom (A = …) ou par un verbe (trace, place, écris…)."); }
        if !q.definit() {
            let m = match q.vu(0) { Some(J::Mot(m)) => m.clone(), _ => String::new() };
            let aide = suggestion(&m, MOTS_CLES.iter().copied());
            return q.faute(format!("« {m} » n’est pas une instruction."), if aide.is_empty() { "Une ligne définit (A = …), agit (trace, place, écris…) ou règle (curseur, vue, étape…).".into() } else { aide });
        }
        let mut cibles = vec![q.cible()?];
        while q.op(",") { cibles.push(q.cible()?); }
        q.exige("=", "Par exemple : A = (2, 1)")?;
        let v = q.exp()?;
        let (mut aspect, mut ry) = (Aspect::default(), Rythme::default());
        q.aspect(&mut aspect, &mut ry)?;
        q.fin()?;
        fait(I::Def { cibles, v, aspect, montre: montre.map(|m| (m, ry)) })
    }
}
