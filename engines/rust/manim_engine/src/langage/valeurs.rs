//! Valeurs que manipule une scène, et leur calcul : nombres, textes, listes et tableaux numpy.
use super::syntaxe::Fonction;
use crate::couleurs::Couleur;
use crate::scene::allures::Allure;
use crate::scene::anime::Anim;
use crate::scene::objet::Id;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Variables d'un bloc, puis celles qui l'entourent.
pub struct Portee { pub vars: RefCell<HashMap<Rc<str>, Valeur>>, pub parent: Option<Rc<Portee>> }
impl Portee {
    pub fn new(parent: Option<Rc<Portee>>) -> Rc<Portee> { Rc::new(Portee { vars: RefCell::default(), parent }) }
    pub fn lit(&self, n: &str) -> Option<Valeur> { let v = self.vars.borrow().get(n).cloned(); v.or_else(|| self.parent.as_ref()?.lit(n)) }
    pub fn pose(&self, n: Rc<str>, v: Valeur) { self.vars.borrow_mut().insert(n, v); }
}
/// Classe écrite par l'auteur : ses méthodes, ses valeurs, et ce dont elle hérite.
pub struct Classe { pub nom: Rc<str>, pub parents: Vec<Parent>, pub methodes: HashMap<Rc<str>, Rc<Cloture>>, pub valeurs: HashMap<Rc<str>, Valeur> }
pub enum Parent { Sienne(Rc<Classe>), Moteur(Rc<str>) }
impl Classe {
    /// Méthode d'une classe ou de ses parents, avec la classe qui la définit.
    pub fn cherche(self: &Rc<Classe>, n: &str) -> Option<(Rc<Classe>, Rc<Cloture>)> { self.methodes.get(n).map(|m| (self.clone(), m.clone())).or_else(|| self.herite(n)) }
    pub fn herite(&self, n: &str) -> Option<(Rc<Classe>, Rc<Cloture>)> { self.parents.iter().find_map(|p| if let Parent::Sienne(c) = p { c.cherche(n) } else { None }) }
    pub fn valeur(&self, n: &str) -> Option<Valeur> { self.valeurs.get(n).cloned().or_else(|| self.parents.iter().find_map(|p| if let Parent::Sienne(c) = p { c.valeur(n) } else { None })) }
    /// Classe du moteur dont elle descend.
    pub fn racine(&self) -> Option<Rc<str>> { self.parents.iter().find_map(|p| match p { Parent::Sienne(c) => c.racine(), Parent::Moteur(n) => (!matches!(&**n, "object" | "ABC")).then(|| n.clone()) }) }
    pub fn descend(&self, n: &str) -> bool { &*self.nom == n || self.parents.iter().any(|p| match p { Parent::Sienne(c) => c.descend(n), Parent::Moteur(m) => &**m == n }) }
    pub fn est_scene(&self) -> bool { self.racine().is_some_and(|n| n.ends_with("Scene")) }
}
pub struct Cloture { pub f: Rc<Fonction>, pub portee: Rc<Portee>, pub defauts: Vec<Option<Valeur>>, pub methode: bool }

/// `objet.animate…` : une copie reçoit les changements, l'animation y mène.
pub struct Animateur { pub objet: Id, pub cible: Id, pub options: Vec<(Rc<str>, Valeur)> }

#[derive(Clone)]
pub enum Valeur {
    Rien,
    Bool(bool),
    Ent(i64),
    Reel(f64),
    Complexe(f64, f64),
    Texte(Rc<str>),
    Couleur(Couleur),
    Liste(Rc<RefCell<Vec<Valeur>>>),
    Tuple(Rc<Vec<Valeur>>),
    /// Tableau numpy à une dimension.
    Vecteur(Rc<Vec<f64>>),
    Dict(Rc<RefCell<Vec<(Valeur, Valeur)>>>),
    Objet(Id),
    Animateur(Rc<Animateur>),
    Anim(Rc<Anim>),
    Fonction(Rc<Cloture>),
    /// Fonction ou classe fournie par le moteur.
    Interne(Rc<str>),
    Methode(Rc<(Valeur, Rc<str>)>),
    Module(&'static str),
    /// Expression ou égalité de sympy, calculée exactement.
    Exact(crate::objets::exact::Exact),
    Scene,
    Camera,
    Allure(Allure),
    Tranche(Rc<[Option<i64>; 3]>),
    Classe(Rc<Classe>),
    /// Variable partagée par `nonlocal` ou `global` : sa valeur vit dans le monde, et remonte le temps avec lui.
    Case(usize),
}
use Valeur::*;

pub fn liste(v: Vec<Valeur>) -> Valeur { Liste(Rc::new(RefCell::new(v))) }
pub fn vecteur(v: impl Into<Vec<f64>>) -> Valeur { Vecteur(Rc::new(v.into())) }
pub fn texte(s: impl AsRef<str>) -> Valeur { Texte(s.as_ref().into()) }

impl Valeur {
    pub fn genre(&self) -> &'static str {
        match self {
            Rien => "None", Bool(_) => "un booléen", Ent(_) | Reel(_) => "un nombre", Complexe(..) => "un nombre complexe", Texte(_) => "un texte", Couleur(_) => "une couleur",
            Liste(_) => "une liste", Tuple(_) => "un tuple", Vecteur(_) => "un vecteur", Dict(_) => "un dictionnaire", Objet(_) => "un objet", Animateur(_) | Anim(_) => "une animation",
            Fonction(_) | Interne(_) | Methode(_) => "une fonction", Module(_) => "une bibliothèque", Exact(_) => "une expression", Scene => "la scène", Camera => "la caméra", Allure(_) => "une allure", Tranche(_) => "une tranche", Classe(_) => "une classe", Case(_) => "une variable",
        }
    }
    pub fn nombre(&self) -> Option<f64> { match self { Ent(n) => Some(*n as f64), Reel(x) => Some(*x), Bool(b) => Some(f64::from(u8::from(*b))), Vecteur(v) if v.len() == 1 => Some(v[0]), Exact(x) if x.1.is_none() && x.0.constante() => x.0.valeur(), _ => None } }
    pub fn vrai(&self) -> bool {
        match self { Rien => false, Bool(b) => *b, Ent(n) => *n != 0, Reel(x) => *x != 0.0, Texte(s) => !s.is_empty(), Liste(l) => !l.borrow().is_empty(), Tuple(l) => !l.is_empty(), Dict(d) => !d.borrow().is_empty(), _ => true }
    }
    /// Suite de nombres, pour un vecteur, une liste ou un tuple.
    pub fn nombres(&self) -> Option<Vec<f64>> {
        match self { Vecteur(v) => Some((**v).clone()), Liste(l) => l.borrow().iter().map(Valeur::nombre).collect(), Tuple(l) => l.iter().map(Valeur::nombre).collect(), _ => None }
    }
    pub fn egal(&self, b: &Valeur) -> bool {
        match (self, b) {
            (Rien, Rien) | (Scene, Scene) => true,
            (Texte(a), Texte(b)) => a == b,
            (Objet(a), Objet(b)) => a == b,
            (Couleur(a), Couleur(b)) => a == b,
            (Complexe(a, c), Complexe(x, y)) => a == x && c == y,
            (Interne(a), Interne(b)) => a == b,
            (Exact(a), Exact(b)) => a == b,
            (Dict(a), Dict(b)) => Rc::ptr_eq(a, b),
            (Liste(a), Liste(b)) => { let (a, b) = (a.borrow(), b.borrow()); a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.egal(y)) }
            (Tuple(a), Tuple(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.egal(y)),
            (Vecteur(a), Vecteur(b)) => a == b,
            _ => matches!((self.nombre(), b.nombre()), (Some(x), Some(y)) if x == y),
        }
    }
    /// Écriture d'une valeur, comme `str` en Python.
    pub fn montre(&self) -> String {
        match self {
            Rien => "None".into(), Bool(b) => if *b { "True" } else { "False" }.into(), Ent(n) => n.to_string(), Reel(x) => reel(*x), Texte(s) => s.to_string(),
            Complexe(a, b) => format!("({}{}{}j)", reel(*a), if *b < 0.0 { "" } else { "+" }, reel(*b)),
            Liste(l) => format!("[{}]", l.borrow().iter().map(Valeur::montre).collect::<Vec<_>>().join(", ")),
            Tuple(l) => format!("({})", l.iter().map(Valeur::montre).collect::<Vec<_>>().join(", ")),
            Vecteur(l) => format!("[{}]", l.iter().map(|x| reel(*x)).collect::<Vec<_>>().join(" ")),
            Exact(x) => crate::objets::exact::python(x),
            _ => self.genre().into(),
        }
    }
}
fn reel(x: f64) -> String { if x.fract() == 0.0 && x.abs() < 1e16 { format!("{x:.1}") } else { x.to_string() } }

/// Écrit une valeur selon un format de `f"{x:.2f}"`.
pub fn formate(v: &Valeur, f: &str) -> Result<String, String> {
    if f.is_empty() { return Ok(v.montre()); }
    let faux = || format!("format « {f} » non pris en charge");
    let (mut r, mut signe, mut zero) = (f, false, false);
    let mut aligne = None;
    if let Some(c) = r.chars().next().filter(|c| "<>^".contains(*c)) { aligne = Some(c); r = &r[1..]; }
    if let Some(s) = r.strip_prefix('+') { signe = true; r = s; }
    if let Some(s) = r.strip_prefix('0').filter(|s| s.starts_with(|c: char| c.is_ascii_digit())) { zero = true; r = s; }
    let n = r.bytes().take_while(u8::is_ascii_digit).count();
    let large: usize = r[..n].parse().unwrap_or(0);
    r = &r[n..];
    let groupe = if let Some(s) = r.strip_prefix(',') { r = s; true } else { false };
    let precision = if let Some(s) = r.strip_prefix('.') { let n = s.bytes().take_while(u8::is_ascii_digit).count(); let p: usize = s[..n].parse().map_err(|_| faux())?; r = &s[n..]; Some(p.min(17)) } else { None };
    let mut s = match (r, v.nombre()) {
        ("f" | "F", Some(x)) => format!("{x:.*}", precision.unwrap_or(6)),
        ("%", Some(x)) => format!("{:.*}%", precision.unwrap_or(6), 100.0 * x),
        ("e", Some(x)) => format!("{x:.*e}", precision.unwrap_or(6)),
        ("d", Some(x)) if x.fract() == 0.0 => format!("{x:.0}"),
        ("g", Some(x)) => format!("{x}"),
        ("" | "s", _) => match (precision, v.nombre()) { (Some(p), Some(x)) => format!("{x:.p$}"), (Some(p), None) => v.montre().chars().take(p).collect(), _ => v.montre() },
        _ => return Err(faux()),
    };
    if groupe { let (a, b) = s.split_once('.').map_or((s.clone(), String::new()), |(a, b)| (a.into(), format!(".{b}"))); s = format!("{}{b}", par_trois(&a, ",")); }
    if signe && !s.starts_with('-') { s.insert(0, '+'); }
    let manque = large.min(200).saturating_sub(s.chars().count());
    Ok(if zero { let k = usize::from(s.starts_with(['-', '+'])); format!("{}{}{}", &s[..k], "0".repeat(manque), &s[k..]) }
        else if aligne == Some('^') { format!("{}{s}{}", " ".repeat(manque / 2), " ".repeat(manque - manque / 2)) }
        else if aligne == Some('<') || (aligne.is_none() && v.nombre().is_none()) { format!("{s}{}", " ".repeat(manque)) }
        else { format!("{}{s}", " ".repeat(manque)) })
}
pub fn par_trois(s: &str, sep: &str) -> String {
    let (signe, c) = s.strip_prefix('-').map_or(("", s), |c| ("-", c));
    let n = c.len();
    let mut r = String::from(signe);
    for (i, x) in c.chars().enumerate() { if i > 0 && (n - i) % 3 == 0 { r.push_str(sep); } r.push(x); }
    r
}

fn sur_reels(op: &str, a: f64, b: f64) -> Result<f64, String> {
    Ok(match op {
        "+" => a + b, "-" => a - b, "*" => a * b,
        "/" => { if b == 0.0 { return Err("Division par zéro.".into()); } a / b }
        "//" => { if b == 0.0 { return Err("Division par zéro.".into()); } (a / b).floor() }
        "%" => { if b == 0.0 { return Err("Division par zéro.".into()); } a - b * (a / b).floor() }
        "**" => a.powf(b),
        _ => return Err(format!("Opération « {op} » non prise en charge.")),
    })
}

pub fn calcule(op: &'static str, a: &Valeur, b: &Valeur) -> Result<Valeur, String> {
    if let (Ent(x), Ent(y)) = (a, b) {
        let r = match op {
            "+" => x.checked_add(*y), "-" => x.checked_sub(*y), "*" => x.checked_mul(*y),
            "//" if *y != 0 => Some((*x as f64 / *y as f64).floor() as i64), "%" if *y != 0 => Some(x.rem_euclid(*y) + if *y < 0 && x.rem_euclid(*y) != 0 { *y } else { 0 }),
            "**" if *y >= 0 => u32::try_from(*y).ok().and_then(|y| x.checked_pow(y)),
            _ => None,
        };
        if let Some(r) = r { return Ok(Ent(r)); }
    }
    if let Some(r) = crate::objets::exact::opere(op, a, b) { return r; }
    if let (Some(x), Some(y)) = (a.nombre(), b.nombre()) { return sur_reels(op, x, y).map(Reel); }
    match (op, a, b) {
        ("+", Texte(x), Texte(y)) => return Ok(texte(format!("{x}{y}"))),
        ("*", Texte(x), Ent(n)) | ("*", Ent(n), Texte(x)) => { let n = usize::try_from(*n).unwrap_or(0); if n * x.len() > 100_000 { return Err("Texte trop long.".into()); } return Ok(texte(x.repeat(n))); }
        ("+", Liste(x), Liste(y)) => return Ok(liste(x.borrow().iter().chain(y.borrow().iter()).cloned().collect())),
        ("+", Tuple(x), Tuple(y)) => return Ok(Tuple(Rc::new(x.iter().chain(y.iter()).cloned().collect()))),
        ("*", Liste(x), Ent(n)) | ("*", Ent(n), Liste(x)) => { let x = x.borrow(); let n = usize::try_from(*n).unwrap_or(0); if n * x.len() > 100_000 { return Err("Liste trop longue.".into()); } return Ok(liste((0..n).flat_map(|_| x.iter().cloned()).collect())); }
        ("@", x, y) => return produit(x, y),
        _ => {}
    }
    let complexe = |v: &Valeur| match v { Complexe(a, b) => Some((*a, *b)), v => v.nombre().map(|x| (x, 0.0)) };
    if matches!(a, Complexe(..)) || matches!(b, Complexe(..)) {
        if let (Some((a, b)), Some((c, d))) = (complexe(a), complexe(b)) {
            return Ok(match op {
                "+" => Complexe(a + c, b + d), "-" => Complexe(a - c, b - d), "*" => Complexe(a * c - b * d, a * d + b * c),
                "/" => { let n = c * c + d * d; if n == 0.0 { return Err("Division par zéro.".into()); } Complexe((a * c + b * d) / n, (b * c - a * d) / n) }
                "**" => { if a == 0.0 && b == 0.0 { return Ok(Complexe(0.0, 0.0)); } let (l, t) = (a.hypot(b).ln(), b.atan2(a)); let (r, s) = ((c * l - d * t).exp(), c * t + d * l); Complexe(r * s.cos(), r * s.sin()) }
                _ => return Err(format!("Opération « {op} » impossible sur des complexes.")),
            });
        }
    }
    // Tableaux : terme à terme, un nombre s'applique à tous.
    let suite = |v: &Valeur| match v { Vecteur(v) => Some((**v).clone()), Liste(_) | Tuple(_) => v.nombres(), v => v.nombre().map(|x| vec![x]) };
    if matches!(a, Vecteur(_)) || matches!(b, Vecteur(_)) {
        if let (Some(x), Some(y)) = (suite(a), suite(b)) {
            let n = x.len().max(y.len());
            if (x.len() == n || x.len() == 1) && (y.len() == n || y.len() == 1) { return (0..n).map(|i| sur_reels(op, x[i.min(x.len() - 1)], y[i.min(y.len() - 1)])).collect::<Result<Vec<_>, _>>().map(vecteur); }
            return Err(format!("Ces deux vecteurs n'ont pas la même taille ({} et {}).", x.len(), y.len()));
        }
    }
    Err(format!("« {op} » ne s'applique pas à {} et {}.", a.genre(), b.genre()))
}

/// Produit scalaire, ou matrice par vecteur ou matrice.
pub fn produit(a: &Valeur, b: &Valeur) -> Result<Valeur, String> {
    if let (Some(x), Some(y)) = (a.nombres(), b.nombres()) { if x.len() == y.len() { return Ok(Reel(x.iter().zip(&y).map(|(a, b)| a * b).sum())); } return Err("Tailles incompatibles.".into()); }
    let m = matrice(a).ok_or("Une matrice est attendue.")?;
    if let Some(v) = b.nombres() { if m[0].len() != v.len() { return Err("Tailles incompatibles.".into()); } return Ok(vecteur(m.iter().map(|l| l.iter().zip(&v).map(|(a, b)| a * b).sum()).collect::<Vec<f64>>())); }
    let n = matrice(b).ok_or("Une matrice est attendue.")?;
    if m[0].len() != n.len() { return Err("Tailles incompatibles.".into()); }
    Ok(liste(m.iter().map(|l| vecteur((0..n[0].len()).map(|j| l.iter().zip(&n).map(|(a, r)| a * r[j]).sum()).collect::<Vec<f64>>())).collect()))
}
pub fn matrice(v: &Valeur) -> Option<Vec<Vec<f64>>> {
    let l: Vec<Valeur> = match v { Liste(l) => l.borrow().clone(), Tuple(l) => (**l).clone(), _ => return None };
    let m: Option<Vec<Vec<f64>>> = l.iter().map(Valeur::nombres).collect();
    m.filter(|m| !m.is_empty() && !m[0].is_empty() && m.iter().all(|l| l.len() == m[0].len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calcule_comme_python() {
        let c = |op, a: Valeur, b: Valeur| calcule(op, &a, &b).map(|v| v.montre()).unwrap_or_else(|e| e);
        assert_eq!(c("/", Ent(7), Ent(2)), "3.5");
        assert_eq!(c("//", Ent(-7), Ent(2)), "-4");
        assert_eq!([c("%", Ent(-7), Ent(3)), c("%", Ent(7), Ent(-3)), c("%", Reel(-0.5), Ent(2))], ["2", "-2", "1.5"]);
        assert_eq!(c("**", Ent(2), Ent(-1)), "0.5");
        assert_eq!(c("**", Ent(10), Ent(30)), "1000000000000000000000000000000");
        assert_eq!(c("*", vecteur([1.0, 2.0, 3.0]), Ent(2)), "[2.0 4.0 6.0]");
        assert_eq!(c("+", vecteur([1.0, 2.0]), vecteur([1.0, 2.0, 3.0])), "Ces deux vecteurs n'ont pas la même taille (2 et 3).");
        assert_eq!(c("/", Ent(1), Ent(0)), "Division par zéro.");
        assert_eq!(c("*", Complexe(0.0, 1.0), Complexe(0.0, 1.0)), "(-1.0+0.0j)");
        assert_eq!(c("+", texte("a"), Ent(1)), "« + » ne s'applique pas à un texte et un nombre.");
        assert!(Bool(true).egal(&Ent(1)) && !texte("1").egal(&Ent(1)));
    }

    #[test]
    fn formate_comme_python() {
        for (v, f, s) in [(Reel(3.14159), ".2f", "3.14"), (Ent(5), "03d", "005"), (Reel(-1.5), "+.1f", "-1.5"), (Reel(0.256), ".1%", "25.6%"), (Ent(1234567), ",", "1,234,567"), (texte("ab"), ">4", "  ab"), (Reel(-3.0), "06.1f", "-003.0")] {
            assert_eq!(formate(&v, f).unwrap(), s, "{f}");
        }
        assert!(formate(&texte("a"), ".2f").is_err());
    }
}
