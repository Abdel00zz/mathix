//! `sympy` et `scipy` d'une scène : le calcul exact et les équations différentielles de la crate `calcul`.
//! Une dérivée, une primitive ou une trajectoire montrée dans un film est donc calculée, jamais recopiée à la main.
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::python::du;
use crate::langage::tableau::Tableau;
use crate::langage::valeurs::{Valeur, dico, liste, matrice, texte, tuple, vecteur};
use calcul::commande::execute;
use calcul::expr::{self, E, Nom};
use calcul::nombre::Q;
use calcul::{ecriture, limite, numerique, resous};
use std::rc::Rc;

/// Une expression, ou une égalité quand le second membre est donné.
pub type Exact = Rc<(E, Option<E>)>;
pub const SYMPY: &[&str] = &["symbols", "Symbol", "Rational", "Integer", "sympify", "Eq", "diff", "integrate", "limit", "series", "solve", "simplify", "expand", "factor", "trigsimp", "cancel", "together", "latex", "lambdify", "N", "sqrt", "exp", "log", "ln", "Abs", "sign", "floor",
    "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "pi", "E", "I", "oo"];
pub const SCIPY: &[&str] = &["integrate", "optimize", "quad", "solve_ivp", "odeint", "brentq", "bisect", "newton", "fsolve", "interpolate", "special", "stats", "norm", "CubicSpline", "make_interp_spline", "interp1d", "minimize_scalar", "root_scalar", "gamma", "erf", "erfc", "factorial", "comb", "binom", "pdf", "cdf", "linregress"];
/// Ce qu'on demande à une expression : `f.diff(x)`, `f.subs(x, 2)`…
const METHODES: &[&str] = &["diff", "integrate", "limit", "series", "simplify", "expand", "factor", "trigsimp", "cancel", "together", "subs", "evalf", "n", "removeO", "doit", "has", "limit_denominator"];
/// Travail permis à une question : quelques secondes sur un téléphone lent.
const EFFORT: u32 = 20_000_000;

pub fn exact(e: E) -> Valeur { Valeur::Exact(Rc::new((e, None))) }
/// Écriture de Python : `x**2`, `oo`.
pub fn python(x: &Exact) -> String {
    let t = |e: &E| match e { E::Inf(p) => if *p { "oo".into() } else { "-oo".into() }, e => ecriture::texte(e).replace('^', "**") };
    match &x.1 { None => t(&x.0), Some(d) => format!("Eq({}, {})", t(&x.0), t(d)) }
}
pub fn latex(v: &Valeur) -> Option<String> {
    Some(match v {
        Valeur::Exact(x) => match &x.1 { None => ecriture::latex(&x.0), Some(d) => format!("{} = {}", ecriture::latex(&x.0), ecriture::latex(d)) },
        Valeur::Liste(l) => format!("\\left[{}\\right]", l.borrow().iter().map(latex).collect::<Option<Vec<_>>>()?.join(" ;\\ ")),
        Valeur::Tuple(l) => format!("\\left({}\\right)", l.iter().map(latex).collect::<Option<Vec<_>>>()?.join(" ;\\ ")),
        v => ecriture::latex(&de(v)?),
    })
}
/// Un nombre devient exact : 0.5 vaut 1/2. Un résultat de mesure, trop long pour être voulu, reste une valeur approchée.
pub fn de(v: &Valeur) -> Option<E> {
    match v {
        Valeur::Exact(x) if x.1.is_none() => Some(x.0.clone()),
        Valeur::Ent(k) => Some(expr::n(*k)),
        Valeur::Complexe(a, b) => Some(expr::plus(&de(&Valeur::Reel(*a))?, &expr::fois(&de(&Valeur::Reel(*b))?, &E::I))),
        v => { let x = v.nombre()?; if x.is_infinite() { return Some(E::Inf(x > 0.0)); } let s = x.to_string(); Some(if s.len() <= 9 { Q::lit(&s).map_or(E::R(x), E::N) } else { E::R(x) }) }
    }
}
/// `a + b`, `x**2`… dès que l'un des deux est une expression.
pub fn opere(op: &str, a: &Valeur, b: &Valeur) -> Option<Result<Valeur, String>> {
    if !matches!(a, Valeur::Exact(_)) && !matches!(b, Valeur::Exact(_)) { return None; }
    let (x, y) = (de(a)?, de(b)?);
    expr::ouvre(EFFORT);
    let r = match op {
        "+" => expr::plus(&x, &y), "-" => expr::moins(&x, &y), "*" => expr::fois(&x, &y), "**" => expr::puissance(&x, &y),
        "/" => if y.est_zero() { return Some(Err("Division par zéro.".into())); } else { expr::sur(&x, &y) },
        "//" => expr::fonction(Nom::Entiere, &expr::sur(&x, &y)),
        _ => return Some(Err(format!("« {op} » ne s'applique pas à une expression."))),
    };
    Some(if expr::epuise() { Err("Ce calcul est trop long.".into()) } else { Ok(exact(r)) })
}
/// Une fonction du module, ou rien si le nom n'existe pas.
pub fn module(m: &'static str, n: &str) -> Option<Valeur> {
    let sympy = m == "sympy";
    if !(if sympy { SYMPY } else { SCIPY }).contains(&n) { return None; }
    Some(match n { "pi" => exact(E::Pi), "E" => exact(E::Exp), "I" => exact(E::I), "oo" => exact(E::Inf(true)), "integrate" | "optimize" | "interpolate" | "special" | "stats" | "norm" if !sympy => Valeur::Module("scipy"), _ => Valeur::Methode(Rc::new((Valeur::Module(m), n.into()))) })
}
fn fonction(n: &str) -> Option<Nom> {
    Some(match n { "sin" => Nom::Sin, "cos" => Nom::Cos, "tan" => Nom::Tan, "asin" => Nom::Asin, "acos" => Nom::Acos, "atan" => Nom::Atan, "sinh" => Nom::Sinh, "cosh" => Nom::Cosh, "tanh" => Nom::Tanh, "ln" | "log" => Nom::Ln, "Abs" => Nom::Abs, "sign" => Nom::Signe, "floor" => Nom::Entiere, _ => return None })
}

/// Pentes d'une courbe cubique lisse en ses points : un système à trois diagonales.
fn pentes_de(x: &[f64], y: &[f64], bord: &str) -> Vec<f64> {
    let n = x.len();
    let h: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
    let d: Vec<f64> = y.windows(2).zip(&h).map(|(w, h)| (w[1] - w[0]) / h).collect();
    if n == 2 { return vec![d[0]; 2]; }
    // Chaque ligne : avant, ici, après, second membre.
    let mut l: Vec<[f64; 4]> = vec![[0.0; 4]; n];
    for i in 1..n - 1 { l[i] = [h[i], 2.0 * (h[i - 1] + h[i]), h[i - 1], 3.0 * (h[i] * d[i - 1] + h[i - 1] * d[i])]; }
    let z = n - 1;
    match bord {
        "natural" => { l[0] = [0.0, 2.0, 1.0, 3.0 * d[0]]; l[z] = [1.0, 2.0, 0.0, 3.0 * d[z - 1]]; }
        "clamped" => { l[0] = [0.0, 1.0, 0.0, 0.0]; l[z] = [0.0, 1.0, 0.0, 0.0]; }
        _ if n == 3 => { l[0] = [0.0, 1.0, 1.0, 2.0 * d[0]]; l[z] = [1.0, 1.0, 0.0, 2.0 * d[1]]; }
        _ => {
            let (s, t) = (h[0] + h[1], h[z - 1] + h[z - 2]);
            l[0] = [0.0, h[1], s, ((h[0] + 2.0 * s) * h[1] * d[0] + h[0] * h[0] * d[1]) / s];
            l[z] = [t, h[z - 2], 0.0, (h[z - 1] * h[z - 1] * d[z - 2] + (2.0 * t + h[z - 1]) * h[z - 2] * d[z - 1]) / t];
        }
    }
    for i in 1..n { let k = l[i][0] / l[i - 1][1]; l[i][1] -= k * l[i - 1][2]; l[i][3] -= k * l[i - 1][3]; }
    let mut r = vec![0.0; n];
    for i in (0..n).rev() { r[i] = (l[i][3] - if i < z { l[i][2] * r[i + 1] } else { 0.0 }) / l[i][1]; }
    r
}

impl Machine {
    fn expression(&self, v: &Valeur) -> Res<E> {
        match v {
            Valeur::Texte(s) => calcul::lecture::lit(&s.replace("**", "^"), &vec![]).or_else(|e| self.faute(e)),
            Valeur::Exact(x) if x.1.is_some() => self.faute("Une expression est attendue, pas une égalité."),
            v => match de(v) { Some(e) => Ok(e), None => self.faute(format!("Une expression est attendue, pas {}.", v.genre())) },
        }
    }
    fn inconnue(&self, v: &Valeur) -> Res<String> { match v { Valeur::Exact(x) if x.1.is_none() && let E::V(s) = &x.0 => Ok(s.to_string()), Valeur::Texte(s) => Ok(s.to_string()), _ => self.faute("Une inconnue est attendue, par exemple x = symbols(\"x\").") } }
    /// Une question au calcul exact, payée sur le budget de la scène.
    fn question(&mut self, m: &str, a: Vec<E>) -> Res<E> {
        self.pas(2_000)?;
        expr::ouvre(EFFORT);
        let r = execute(m, a.into_iter().map(|e| (e, None)).collect());
        if expr::epuise() { return self.faute("Ce calcul est trop long."); }
        match r { Ok(r) => match r.expr { Some(e) => Ok(e), None => self.faute("Ce calcul n'a pas de résultat unique.") }, Err(e) => self.faute(e) }
    }
    /// L'inconnue donnée, ou la seule de l'expression.
    fn sur_quoi(&self, e: &E, v: Option<Valeur>) -> Res<String> {
        if let Some(v) = v { return self.inconnue(&v); }
        match &e.variables()[..] { [s] => Ok(s.to_string()), [] => Ok("x".into()), _ => self.faute("Précisez l'inconnue : l'expression en contient plusieurs.") }
    }

    pub fn sympy(&mut self, n: &str, a: &mut Args) -> Res<Valeur> {
        if let Some(f) = fonction(n) {
            let v = a.prend("x").unwrap_or(Valeur::Rien);
            let e = self.expression(&v)?;
            let r = expr::fonction(f, &e);
            return Ok(exact(match a.prend("base") { Some(b) if n == "log" => expr::sur(&r, &expr::fonction(Nom::Ln, &self.expression(&b)?)), _ => r }));
        }
        if n == "lambdify" { return self.lambdifie(a); }
        let v = a.prend("expr").or_else(|| a.nomme("f")).unwrap_or(Valeur::Rien);
        match n {
            // Les hypothèses (positive=True, real=True) ne changent rien : les inconnues sont réelles.
            "symbols" | "Symbol" => {
                a.n.clear();
                let s = self.chaine(&v)?;
                let noms: Vec<&str> = s.split([' ', ',']).filter(|x| !x.is_empty()).collect();
                if noms.is_empty() || noms.iter().any(|s| !s.starts_with(char::is_alphabetic) || !s.chars().all(|c| c.is_alphanumeric() || c == '_')) { return self.faute(format!("« {s} » n'est pas un nom d'inconnue.")); }
                Ok(if let [x] = noms[..] { exact(expr::v(x)) } else { tuple(noms.into_iter().map(|x| exact(expr::v(x))).collect()) })
            }
            "Rational" => { let (p, q) = (self.expression(&v)?, match a.prend("q") { Some(q) => self.expression(&q)?, None => expr::n(1) }); if q.est_zero() { return self.faute("Division par zéro."); } Ok(exact(expr::sur(&p, &q))) }
            "Integer" | "sympify" => Ok(exact(self.expression(&v)?)),
            "sqrt" => { let e = self.expression(&v)?; Ok(exact(expr::racine(&e))) }
            "exp" => { let e = self.expression(&v)?; Ok(exact(expr::exp(&e))) }
            "Eq" => { let d = a.prend("rhs").unwrap_or(Valeur::Ent(0)); Ok(Valeur::Exact(Rc::new((self.expression(&v)?, Some(self.expression(&d)?))))) }
            "latex" => { a.n.clear(); match latex(&v) { Some(s) => Ok(texte(s)), None => self.faute(format!("latex attend une expression, pas {}.", v.genre())) } }
            "solve" => self.resout(&v, a),
            _ => { let e = self.expression(&v)?; self.demande(&e, if n == "N" { "evalf" } else { n }, a) }
        }
    }
    /// `f.diff(x)` et `diff(f, x)` : la même chose.
    pub fn demande(&mut self, e: &E, n: &str, a: &mut Args) -> Res<Valeur> {
        let un = |e: E| Ok(exact(e));
        match n {
            "simplify" | "trigsimp" | "cancel" | "together" => un(self.question("simplifie", vec![e.clone()])?),
            "expand" => un(self.question("developpe", vec![e.clone()])?),
            "factor" => un(self.question("factorise", vec![e.clone()])?),
            "removeO" | "doit" => un(e.clone()),
            "limit_denominator" => {
                let m = match a.prend("max_denominator") { Some(v) => self.entier(&v)?.max(1), None => 1_000_000 };
                let Some(x) = e.valeur() else { return self.faute("Cette expression n'a pas de valeur numérique.") };
                // Fractions continues : la fraction la plus proche dont le dénominateur ne dépasse pas `m`.
                let (mut p, mut q, mut r) = ([0i64, 1], [1i64, 0], x);
                loop {
                    let k = r.floor();
                    let (n, d) = (k as i64 * p[1] + p[0], (k as i64).saturating_mul(q[1]).saturating_add(q[0]));
                    if d > m {
                        let k = (m - q[0]) / q[1];
                        let (n, d) = (p[0] + k * p[1], q[0] + k * q[1]);
                        if (x - n as f64 / d as f64).abs() < (x - p[1] as f64 / q[1] as f64).abs() { (p[1], q[1]) = (n, d); }
                        break;
                    }
                    (p, q) = ([p[1], n], [q[1], d]);
                    if (r - k).abs() < 1e-12 || (x - n as f64 / d as f64).abs() < 1e-16 * x.abs() { break; }
                    r = 1.0 / (r - k);
                }
                un(expr::sur(&expr::n(p[1]), &expr::n(q[1])))
            }
            "evalf" | "n" => { a.p.clear(); if !e.constante() { return un(e.clone()); } match e.valeur() { Some(x) => Ok(Valeur::Reel(x)), None => self.faute("Cette expression n'a pas de valeur numérique.") } }
            "has" => { let x = a.prend("x").unwrap_or(Valeur::Rien); Ok(Valeur::Bool(e.contient(&self.inconnue(&x)?))) }
            "diff" => {
                // diff(f, x, 2), diff(f, x, x), diff(f, x, y)
                let l = std::mem::take(&mut a.p);
                if l.is_empty() { let x = self.sur_quoi(e, None)?; return un(self.question("derive", vec![e.clone(), expr::v(&x)])?); }
                let (mut r, mut i) = (e.clone(), 0);
                while i < l.len() {
                    let x = self.inconnue(&l[i])?;
                    let k = l.get(i + 1).and_then(|v| if let Valeur::Ent(k) = v { Some(*k) } else { None });
                    i += if k.is_some() { 2 } else { 1 };
                    r = self.question("derive", vec![r, expr::v(&x), expr::n(k.unwrap_or(1))])?;
                }
                un(r)
            }
            "integrate" => {
                let l = std::mem::take(&mut a.p);
                if l.is_empty() { let x = self.sur_quoi(e, None)?; return un(self.question("primitive", vec![e.clone(), expr::v(&x)])?); }
                let mut r = e.clone();
                for v in &l {
                    r = if matches!(v, Valeur::Tuple(_)) {
                        let b = self.elements(v)?;
                        if b.len() != 3 { return self.faute("Des bornes s'écrivent (x, a, b)."); }
                        self.question("integre", vec![r, expr::v(&self.inconnue(&b[0])?), self.expression(&b[1])?, self.expression(&b[2])?])?
                    } else { self.question("primitive", vec![r, expr::v(&self.inconnue(v)?)])? };
                }
                un(r)
            }
            "limit" => {
                let v = a.prend("z"); let x = self.sur_quoi(e, v)?;
                let p = a.prend("z0").unwrap_or(Valeur::Ent(0)); let p = self.expression(&p)?;
                // Comme sympy : la limite à droite, sauf « dir='-' » ou « dir='+-' ».
                let dir = match a.prend("dir") { Some(d) => self.chaine(&d)?, None => "+".into() };
                if &*dir == "+-" { return un(self.question("limite", vec![e.clone(), expr::v(&x), p])?); }
                self.pas(2_000)?;
                expr::ouvre(EFFORT);
                let l = limite::limite(e, &x, &p, (!matches!(p, E::Inf(_))).then_some(&*dir != "-"));
                match l.valeur() { Some(r) if !r.indefini() => un(r), _ => self.faute("Cette limite n'existe pas, ou n'a pas été trouvée.") }
            }
            "series" => {
                let v = a.prend("x"); let x = self.sur_quoi(e, v)?;
                let p = a.prend("x0").unwrap_or(Valeur::Ent(0)); let k = a.prend("n").unwrap_or(Valeur::Ent(6)); let k = self.compte(&k, 21)?;
                if k == 0 { return un(expr::n(0)); }
                un(self.question("taylor", vec![e.clone(), expr::v(&x), self.expression(&p)?, expr::n(k as i64 - 1)])?)
            }
            "subs" => {
                let (v, w) = (a.prend("old").unwrap_or(Valeur::Rien), a.prend("new"));
                let paires: Vec<(Valeur, Valeur)> = match (&v, w) { (_, Some(w)) => vec![(v, w)], (Valeur::Dict(d), _) => d.borrow().paires(), _ => { let mut r = vec![]; for p in self.elements(&v)? { let p = self.elements(&p)?; if p.len() != 2 { return self.faute("subs attend des couples (inconnue, valeur)."); } r.push((p[0].clone(), p[1].clone())); } r } };
                let mut r = e.clone();
                expr::ouvre(EFFORT);
                for (x, y) in paires { let (x, y) = (self.expression(&x)?, self.expression(&y)?); r = if let E::V(s) = &x { r.remplace(&**s, &y) } else { r.change(&x, &y) }; }
                if r.indefini() { return self.faute("Cette expression n'est pas définie pour cette valeur."); }
                un(r)
            }
            _ => self.faute(format!("« {n} » n'est pas pris en charge pour une expression.")),
        }
    }
    pub fn attribut_exact(&mut self, x: &Exact, n: &Rc<str>) -> Res<Valeur> {
        match (&**n, &x.1) {
            ("lhs", Some(_)) => Ok(exact(x.0.clone())),
            ("rhs", Some(d)) => Ok(exact(d.clone())),
            ("numerator" | "p" | "denominator" | "q", None) if let Some(q) = x.0.rationnel() => { let e = if matches!(&**n, "numerator" | "p") { &q.n } else { &q.d }; Ok(e.en_i64().map_or_else(|| Valeur::Grand(Rc::new(e.clone())), Valeur::Ent)) }
            ("name", _) => Ok(texte(python(x))),
            ("free_symbols", _) => Ok(liste(x.0.variables().iter().map(|s| exact(expr::v(s))).collect())),
            (n, None) if METHODES.contains(&n) => Ok(Valeur::Methode(Rc::new((Valeur::Exact(x.clone()), n.into())))),
            _ => self.faute(format!("« {n} » n'est pas pris en charge pour une expression.")),
        }
    }
    fn resout(&mut self, v: &Valeur, a: &mut Args) -> Res<Valeur> {
        let cotes = |m: &Machine, v: &Valeur| -> Res<(E, E)> { match v { Valeur::Exact(x) if let Some(d) = &x.1 => Ok((x.0.clone(), d.clone())), v => Ok((m.expression(v)?, expr::n(0))) } };
        let quoi = a.prend("symbols");
        a.n.clear();
        self.pas(5_000)?;
        // Un système linéaire, une inconnue éliminée à chaque équation : le résultat est un dictionnaire, comme dans sympy.
        if matches!(v, Valeur::Liste(_) | Valeur::Tuple(_)) {
            let mut eq = Vec::new();
            for x in self.elements(v)? { let (g, d) = cotes(self, &x)?; eq.push(expr::moins(&g, &d)); }
            let mut noms = Vec::new();
            match quoi { Some(q @ (Valeur::Liste(_) | Valeur::Tuple(_))) => for x in self.elements(&q)? { noms.push(self.inconnue(&x)?); }, Some(q) => noms.push(self.inconnue(&q)?), None => for e in &eq { for s in e.variables() { if !noms.iter().any(|x| **x == *s) { noms.push(s.to_string()); } } } }
            expr::ouvre(EFFORT);
            let mut r: Vec<(String, E)> = Vec::new();
            while !eq.is_empty() {
                let e = calcul::forme::simplifie(&eq.remove(0));
                if e.est_zero() { continue; }
                let choix = noms.iter().filter(|x| !r.iter().any(|y| y.0 == **x)).find_map(|x| { let c = calcul::poly::coefficients(&e, x)?; (c.len() == 2 && !noms.iter().any(|y| c[1].contient(y))).then(|| (x.clone(), calcul::forme::simplifie(&expr::oppose(&expr::sur(&c[0], &c[1]))))) });
                let Some((x, s)) = choix else { return if e.constante() { Ok(liste(vec![])) } else { self.faute("Seuls les systèmes linéaires sont pris en charge.") } };
                for e in &mut eq { *e = e.remplace(&x, &s); }
                for y in &mut r { y.1 = calcul::forme::simplifie(&y.1.remplace(&x, &s)); }
                r.push((x, s));
            }
            if expr::epuise() { return self.faute("Ce calcul est trop long."); }
            return Ok(dico(r.into_iter().map(|(x, s)| (exact(expr::v(&x)), exact(s))).collect()));
        }
        let (g, d) = cotes(self, v)?;
        let x = self.sur_quoi(&expr::moins(&g, &d), quoi)?;
        expr::ouvre(EFFORT);
        let r = resous::resous(&g, &d, &x);
        if expr::epuise() { return self.faute("Ce calcul est trop long."); }
        if r.toutes { return Ok(liste(vec![])); }
        if r.solutions.is_empty() && !r.exact { return self.faute("Aucune solution trouvée entre −1000 et 1000, sans preuve qu'il n'y en a pas."); }
        // Une équation trigonométrique en a une infinité : comme sympy, celles d'une période.
        Ok(liste(r.solutions.iter().zip(&r.periodes).map(|(s, p)| exact(if p.is_some() { s.remplace("k", &expr::n(0)) } else { s.clone() })).collect()))
    }
    /// La fonction que rend lambdify : rapide, valable aussi pour un tableau numpy.
    pub fn compose_exact(&mut self, l: &[Valeur], n: &str, a: &mut Args) -> Res<Valeur> {
        if n == "__suit__" { return self.entre_les_pas(l, a); }
        if n == "__spline" { return self.suit_spline(l, a); }
        let (Valeur::Texte(noms), e) = (&l[0], &l[1]) else { return Ok(Valeur::Rien) };
        if let Valeur::Liste(_) | Valeur::Tuple(_) = e { let e = self.elements(e)?; let mut r = Vec::new(); for x in e { r.push(self.compose_exact(&[l[0].clone(), x], n, &mut Args::place(a.p.clone()))?); } let r = liste(r); return Ok(r.nombres().map_or(r, vecteur)); }
        let e = self.expression(e)?;
        let noms: Vec<&str> = noms.split(' ').collect();
        if a.p.len() != noms.len() { return self.faute(format!("Cette fonction attend {} valeur{}.", noms.len(), if noms.len() > 1 { "s" } else { "" })); }
        let l: Vec<Vec<f64>> = a.p.iter().map(|v| match v.nombre() { Some(x) => Ok(vec![x]), None => v.nombres().map_or_else(|| self.faute(format!("Un nombre est attendu, pas {}.", v.genre())), Ok) }).collect::<Res<_>>()?;
        let k = l.iter().map(Vec::len).max().unwrap_or(1);
        self.pas(k as u64)?;
        let un = |i: usize| e.evalue(&|s| noms.iter().position(|n| *n == s).and_then(|j| l[j].get(i.min(l[j].len().saturating_sub(1))).copied()));
        Ok(if a.p.iter().all(|v| v.nombre().is_some()) { Valeur::Reel(un(0)) } else { vecteur((0..k).map(un).collect::<Vec<_>>()) })
    }

    /* ---------- scipy ---------- */
    /// Appelle une fonction de la scène depuis un calcul numérique ; la première faute arrête tout.
    fn numerique<T>(&mut self, f: &Valeur, apres: &[Valeur], va: impl FnOnce(&mut dyn FnMut(Vec<Valeur>) -> Valeur) -> T) -> Res<T> {
        let mut faute = None;
        let r = va(&mut |mut v| { if faute.is_some() { return Valeur::Reel(f64::NAN); } v.extend_from_slice(apres); match self.rappelle(f, v) { Ok(v) => v, Err(e) => { faute = Some(e); Valeur::Reel(f64::NAN) } } });
        match faute { Some(e) => Err(e), None => Ok(r) }
    }
    pub fn scipy(&mut self, n: &str, a: &mut Args) -> Res<Valeur> {
        match n {
            "CubicSpline" | "make_interp_spline" | "interp1d" => return self.spline(n, a),
            "gamma" | "erf" | "erfc" | "factorial" => { a.nomme("exact"); let v = du(self, a, "x")?; let f = crate::langage::python::module("math", if n == "factorial" { "gamma" } else { n }).unwrap_or(Valeur::Rien); let plus = f64::from(u8::from(n == "factorial")); return self.partout(&v, |m, x| { let v = m.rappelle(&f, vec![Valeur::Reel(x + plus)])?; m.nombre(&v) }); }
            "comb" | "binom" => { for k in ["exact", "repetition"] { a.nomme(k); } let (n, k) = (self.place_nombre(a, "N", 0.0)?, self.place_nombre(a, "k", 0.0)?); return Ok(Valeur::Reel(if k < 0.0 || k > n { 0.0 } else { (1..=k.min(n - k).min(10_000.0) as u32).fold(1.0, |r, i| r * (n - k.min(n - k) + f64::from(i)) / f64::from(i)).round() })); }
            "pdf" | "cdf" => {
                let v = du(self, a, "x")?;
                let (c, s) = (self.place_nombre(a, "loc", 0.0)?, self.place_nombre(a, "scale", 1.0)?);
                let erf = crate::langage::python::module("math", "erf").unwrap_or(Valeur::Rien);
                return self.partout(&v, |m, x| { let u = (x - c) / s; if n == "pdf" { return Ok((-u * u / 2.0).exp() / (s * std::f64::consts::TAU.sqrt())); } let v = m.rappelle(&erf, vec![Valeur::Reel(u * std::f64::consts::FRAC_1_SQRT_2)])?; Ok((1.0 + m.nombre(&v)?) / 2.0) });
            }
            "linregress" => {
                let (x, y) = (du(self, a, "x")?, du(self, a, "y")?);
                let (Some(x), Some(y)) = (x.nombres(), y.nombres()) else { return self.faute("linregress attend deux listes de nombres.") };
                if x.len() != y.len() || x.len() < 2 { return self.faute("linregress attend deux listes de même longueur."); }
                let k = x.len() as f64;
                let (mx, my) = (x.iter().sum::<f64>() / k, y.iter().sum::<f64>() / k);
                let s = |a: &[f64], ma: f64, b: &[f64], mb: f64| a.iter().zip(b).map(|(p, q)| (p - ma) * (q - mb)).sum::<f64>();
                let (xx, xy, yy) = (s(&x, mx, &x, mx), s(&x, mx, &y, my), s(&y, my, &y, my));
                return Ok(dico(vec![(texte("slope"), Valeur::Reel(xy / xx)), (texte("intercept"), Valeur::Reel(my - xy / xx * mx)), (texte("rvalue"), Valeur::Reel(xy / (xx * yy).sqrt()))]));
            }
            "minimize_scalar" | "root_scalar" => {
                let f = a.prend("fun").or_else(|| a.nomme("f")).unwrap_or(Valeur::Rien);
                for k in ["method", "tol", "options", "xtol", "rtol"] { a.nomme(k); }
                let bornes = a.nomme("bounds").or_else(|| a.nomme("bracket")).and_then(|v| v.nombres()).filter(|l| l.len() >= 2);
                if n == "root_scalar" {
                    let r = match bornes { Some(l) => self.scipy("brentq", &mut Args::place(vec![f, Valeur::Reel(l[0]), Valeur::Reel(l[1])]))?, None => { let x = a.nomme("x0").unwrap_or(Valeur::Ent(0)); self.scipy("newton", &mut Args::place(vec![f, x]))? } };
                    return Ok(dico(vec![(texte("root"), r), (texte("converged"), Valeur::Bool(true))]));
                }
                let g = |m: &mut Self, x: f64| { let v = m.rappelle(&f, vec![Valeur::Reel(x)])?; m.nombre(&v) };
                let (mut x, mut y) = match bornes { Some(l) => (l[0].min(l[1]), l[0].max(l[1])), None => {
                    // On descend, à pas de plus en plus grands, jusqu'à ce que la fonction remonte.
                    let (mut p, mut q) = (0.0, 1.0);
                    if g(self, q)? > g(self, p)? { (p, q) = (q, p); }
                    let mut r = q + 1.618 * (q - p);
                    for _ in 0..60 { if g(self, r)? >= g(self, q)? { break; } (p, q) = (q, r); r = q + 1.618 * (q - p); }
                    (p.min(r), p.max(r))
                } };
                let k = 0.618_033_988_749_895;
                let (mut u, mut v) = (y - k * (y - x), x + k * (y - x));
                let (mut fu, mut fv) = (g(self, u)?, g(self, v)?);
                while y - x > 1e-9 * (1.0 + x.abs() + y.abs()) { if fu < fv { (y, v, fv) = (v, u, fu); u = y - k * (y - x); fu = g(self, u)?; } else { (x, u, fu) = (u, v, fv); v = x + k * (y - x); fv = g(self, v)?; } }
                let x = (x + y) / 2.0;
                let y = g(self, x)?;
                return Ok(dico(vec![(texte("x"), Valeur::Reel(x)), (texte("fun"), Valeur::Reel(y)), (texte("success"), Valeur::Bool(true))]));
            }
            _ => {}
        }
        let f = a.prend("fun").or_else(|| a.nomme("func")).or_else(|| a.nomme("f")).unwrap_or(Valeur::Rien);
        let apres = match a.nomme("args") { Some(v @ (Valeur::Tuple(_) | Valeur::Liste(_))) => self.elements(&v)?, Some(v) => vec![v], None => vec![] };
        // La précision du moteur est plus fine que celle qu'on règle d'habitude.
        for k in ["epsabs", "epsrel", "limit", "xtol", "rtol", "atol", "ftol", "maxiter", "method", "max_step", "first_step", "vectorized", "fprime", "full_output", "hmax", "mxstep"] { a.nomme(k); }
        let nombre = |v: Valeur| v.nombre().unwrap_or(f64::NAN);
        match n {
            "quad" => {
                let (x, y) = self.deux_bornes(a)?;
                match self.numerique(&f, &apres, |g| numerique::integrale(&mut |t| nombre(g(vec![Valeur::Reel(t)])), x, y, 1e-11))? { Some((v, e)) => Ok(tuple(vec![Valeur::Reel(v), Valeur::Reel(e)])), None => self.faute("Cette intégrale ne converge pas.") }
            }
            "brentq" | "bisect" => {
                let (x, y) = self.deux_bornes(a)?;
                match self.numerique(&f, &apres, |g| numerique::brent(&mut |t| nombre(g(vec![Valeur::Reel(t)])), x, y))? { Some(z) => Ok(Valeur::Reel(z)), None => self.faute(format!("La fonction doit changer de signe entre {x} et {y}.")) }
            }
            "newton" | "fsolve" => {
                let v = a.prend("x0").unwrap_or(Valeur::Ent(0)); let x0 = self.nombre(&v)?;
                let z = self.numerique(&f, &apres, |g| {
                    let (mut p, mut q) = (x0, x0 + 1e-4 * (1.0 + x0.abs())); let mut u = nombre(g(vec![Valeur::Reel(p)]));
                    for _ in 0..80 { let w = nombre(g(vec![Valeur::Reel(q)])); if !w.is_finite() { return None; } if w == 0.0 || (q - p).abs() < 1e-14 * (1.0 + q.abs()) { return (w.abs() < 1e-7).then_some(q); } if w == u { return None; } let s = q - w * (q - p) / (w - u); p = q; u = w; q = s; }
                    None
                })?;
                match z { Some(z) => Ok(if n == "fsolve" { vecteur([z]) } else { Valeur::Reel(z) }), None => self.faute(format!("Aucune solution trouvée à partir de {x0}.")) }
            }
            "solve_ivp" | "odeint" => {
                // odeint donne f(y, t) et une ligne par instant ; solve_ivp, f(t, y) et une ligne par grandeur.
                let ancien = n == "odeint" && a.nomme("tfirst").is_none_or(|v| !v.vrai());
                let (y0, quand) = if n == "odeint" { (a.prend("y0"), a.prend("t")) } else { let t = a.prend("t_span"); (a.prend("y0"), t) };
                let y0 = y0.unwrap_or(Valeur::Rien);
                let Some(y0) = y0.nombres().or_else(|| y0.nombre().map(|x| vec![x])).filter(|l| !l.is_empty() && l.len() <= 60 && l.iter().all(|x| x.is_finite())) else { return self.faute("L'état de départ y0 est une liste de nombres.") };
                let Some(quand) = quand.and_then(|v| v.nombres()).filter(|l| l.len() >= 2 && l.iter().all(|x| x.is_finite())) else { return self.faute("Les instants sont une liste de nombres, par exemple (0, 10).") };
                let (t0, t1) = (quand[0], quand[quand.len() - 1]);
                let grille = || (0..=600).map(|i| t0 + (t1 - t0) * f64::from(i) / 600.0).collect::<Vec<_>>();
                let sorties = if n == "odeint" { quand } else { match a.nomme("t_eval") { Some(v) if !matches!(v, Valeur::Rien) => match v.nombres() { Some(l) if !l.is_empty() => l, _ => return self.faute("t_eval est une liste d'instants.") }, _ => grille() } };
                if sorties.len() > 50_000 || sorties.windows(2).any(|w| (w[1] - w[0]) * (t1 - t0) < 0.0) { return self.faute("Les instants demandés doivent se suivre, 50 000 au plus."); }
                let dense = a.nomme("dense_output").is_some_and(|v| v.vrai());
                let k = y0.len();
                let (mut r, taille, suivi) = self.numerique(&f, &apres, |g| {
                    let mut taille = true;
                    let mut pente = |t: f64, y: &[f64], d: &mut [f64]| { let (t, y) = (Valeur::Reel(t), vecteur(y.to_vec())); let v = g(if ancien { vec![y, t] } else { vec![t, y] }); match v.nombres().or_else(|| v.nombre().map(|x| vec![x])) { Some(l) if l.len() == d.len() => d.copy_from_slice(&l), v => { if v.is_none_or(|l| l.len() != 1 || l[0].is_finite()) { taille = false; } d.fill(f64::NAN); } } };
                    let r = numerique::Dopri::new(&mut pente, 1e-9).suit(t0, &y0, &sorties);
                    let suivi = dense.then(|| { let s = numerique::Dopri::new(&mut pente, 1e-9).suit(t0, &y0, &grille()); let d: Vec<Vec<f64>> = s.t.iter().zip(&s.y).map(|(t, y)| { let mut d = vec![0.0; k]; pente(*t, y, &mut d); d }).collect(); (s.t, s.y, d) });
                    (r, taille, suivi)
                })?;
                if !taille { return self.faute(format!("La fonction doit rendre {k} dérivée{}, une par grandeur.", if k > 1 { "s" } else { "" })); }
                let fini = r.t.len() == sorties.len() && r.y.last().is_some_and(|y| y.iter().all(|x| x.is_finite()));
                if !fini { while r.y.last().is_some_and(|y| y.iter().any(|x| !x.is_finite())) { r.y.pop(); r.t.pop(); } let t = r.t.last().copied().unwrap_or(t0); self.avise(format!("La solution explose : elle s'arrête à t = {t:.3}.")); }
                let colonnes = |y: &[Vec<f64>]| Valeur::Tableau(Tableau::grille(&(0..k).map(|j| y.iter().map(|l| l[j]).collect()).collect::<Vec<Vec<f64>>>()));
                if n == "odeint" { return Ok(Valeur::Tableau(Tableau::grille(&r.y))); }
                let mut d = vec![(texte("t"), vecteur(r.t)), (texte("y"), colonnes(&r.y)), (texte("success"), Valeur::Bool(fini))];
                if let Some((t, y, p)) = suivi { d.push((texte("sol"), Valeur::Methode(Rc::new((tuple(vec![vecteur(t), Valeur::Tableau(Tableau::grille(&y)), Valeur::Tableau(Tableau::grille(&p))]), "__suit__".into()))))); }
                Ok(dico(d))
            }
            _ => self.faute(format!("scipy.{n} n'est pas pris en charge.")),
        }
    }
    /// `f` appliquée à un nombre, ou à chaque nombre d'une liste ou d'un tableau.
    fn partout(&mut self, v: &Valeur, mut f: impl FnMut(&mut Self, f64) -> Res<f64>) -> Res<Valeur> {
        if let Some(x) = v.nombre() { return Ok(Valeur::Reel(f(self, x)?)); }
        if let Valeur::Tableau(t) = v { let l = t.nombres().into_iter().map(|x| f(self, x)).collect::<Res<Vec<_>>>()?; return Ok(Valeur::Tableau(Tableau::new(t.forme, crate::langage::tableau::Type::Reel, l))); }
        let Some(l) = v.nombres() else { return self.faute("Un nombre ou une liste de nombres est attendu.") };
        Ok(vecteur(l.into_iter().map(|x| f(self, x)).collect::<Res<Vec<_>>>()?))
    }
    /// Courbe qui passe par des points donnés : cubique et lisse (« not-a-knot », « natural », « clamped »), ou droite
    /// d'un point au suivant.
    fn spline(&mut self, n: &str, a: &mut Args) -> Res<Valeur> {
        let (x, y) = (du(self, a, "x")?, du(self, a, "y")?);
        let genre = match a.nomme("kind") { Some(v) => v.nombre().map_or_else(|| self.chaine(&v).map(|s| s.to_string()), |k| Ok(if k < 2.0 { "linear" } else { "cubic" }.into()))?, None => if n == "interp1d" { "linear" } else { "cubic" }.to_string() };
        let bord = match a.nomme("bc_type") { Some(Valeur::Texte(s)) => s.to_string(), _ => "not-a-knot".into() };
        for k in ["k", "axis", "extrapolate", "bounds_error", "fill_value", "assume_sorted", "copy"] { a.prend(k); }
        let Some(x) = x.nombres() else { return self.faute("Les abscisses sont une liste de nombres.") };
        let (y, seule) = match y.nombres() { Some(l) => (l.into_iter().map(|v| vec![v]).collect::<Vec<_>>(), true), None => match matrice(&y) { Some(l) => (l, false), None => return self.faute("Les ordonnées sont une liste de nombres ou de points.") } };
        let k = x.len();
        if k < 2 || y.len() != k || x.windows(2).any(|w| w[1] <= w[0]) { return self.faute("Il faut autant d'ordonnées que d'abscisses, et des abscisses croissantes."); }
        let droite = genre == "linear" || genre == "nearest" || genre == "slinear";
        let pentes = if droite { Vec::new() } else {
            let r: Vec<Vec<f64>> = (0..y[0].len()).map(|j| pentes_de(&x, &y.iter().map(|l| l[j]).collect::<Vec<_>>(), &bord)).collect();
            (0..k).map(|i| r.iter().map(|l| l[i]).collect::<Vec<f64>>()).collect()
        };
        Ok(Valeur::Methode(Rc::new((tuple(vec![vecteur(x), Valeur::Tableau(Tableau::grille(&y)), if droite { Valeur::Rien } else { Valeur::Tableau(Tableau::grille(&pentes)) }, Valeur::Bool(seule)]), "__spline".into()))))
    }
    fn suit_spline(&mut self, l: &[Valeur], a: &mut Args) -> Res<Valeur> {
        let v = a.prend("x").unwrap_or(Valeur::Rien);
        let ordre = self.place_nombre(a, "nu", 0.0)? as u32;
        a.prend("extrapolate");
        let (Some(x), Some(y)) = (l[0].nombres(), matrice(&l[1])) else { return Ok(Valeur::Rien) };
        let pentes = matrice(&l[2]);
        let en = |t: f64, j: usize| {
            let i = x.partition_point(|u| *u <= t).clamp(1, x.len() - 1);
            let (h, s, p, q) = (x[i] - x[i - 1], t - x[i - 1], y[i - 1][j], y[i][j]);
            let d = (q - p) / h;
            let (u, v) = pentes.as_ref().map_or((d, d), |z| (z[i - 1][j], z[i][j]));
            let (c2, c3) = ((3.0 * d - 2.0 * u - v) / h, (u + v - 2.0 * d) / (h * h));
            match ordre { 0 => p + s * (u + s * (c2 + s * c3)), 1 => u + s * (2.0 * c2 + 3.0 * s * c3), 2 => 2.0 * c2 + 6.0 * s * c3, 3 => 6.0 * c3, _ => 0.0 }
        };
        if l[3].vrai() { return self.partout(&v, |_, t| Ok(en(t, 0))); }
        let k = y[0].len();
        if let Some(t) = v.nombre() { return Ok(vecteur((0..k).map(|j| en(t, j)).collect::<Vec<_>>())); }
        let Some(t) = v.nombres() else { return self.faute("Une abscisse est attendue.") };
        Ok(Valeur::Tableau(Tableau::grille(&t.iter().map(|t| (0..k).map(|j| en(*t, j)).collect()).collect::<Vec<Vec<f64>>>())))
    }
    fn deux_bornes(&mut self, a: &mut Args) -> Res<(f64, f64)> {
        let (x, y) = (a.prend("a").unwrap_or(Valeur::Rien), a.prend("b").unwrap_or(Valeur::Rien));
        let lit = |m: &Machine, v: &Valeur| match v { Valeur::Exact(e) if matches!(e.0, E::Inf(_)) => Ok(if e.0 == E::Inf(true) { f64::INFINITY } else { f64::NEG_INFINITY }), v => match v.nombre() { Some(x) if !x.is_nan() => Ok(x), _ => m.faute("Deux bornes sont attendues.") } };
        Ok((lit(self, &x)?, lit(self, &y)?))
    }
    /// `sol.sol(t)` : entre deux instants calculés, une cubique qui a les bonnes valeurs et les bonnes pentes.
    fn entre_les_pas(&mut self, l: &[Valeur], a: &mut Args) -> Res<Valeur> {
        let v = a.prend("t").unwrap_or(Valeur::Rien);
        let (Some(t), Some(y), Some(d)) = (l[0].nombres(), matrice(&l[1]), matrice(&l[2])) else { return Ok(Valeur::Rien) };
        let ligne = |l: &Vec<f64>, j: usize| l[j];
        let k = y[0].len();
        let sens = if t[t.len() - 1] < t[0] { -1.0 } else { 1.0 };
        let en = |x: f64, j: usize| {
            let i = t.partition_point(|u| (u - x) * sens <= 0.0).clamp(1, (t.len() - 1).max(1));
            if t.len() < 2 { return ligne(&y[0], j); }
            let h = t[i] - t[i - 1]; let s = ((x - t[i - 1]) / h).clamp(0.0, 1.0); let u = 1.0 - s;
            u * u * (1.0 + 2.0 * s) * ligne(&y[i - 1], j) + s * s * (3.0 - 2.0 * s) * ligne(&y[i], j) + h * s * u * (u * ligne(&d[i - 1], j) - s * ligne(&d[i], j))
        };
        if let Some(x) = v.nombre() { return Ok(vecteur((0..k).map(|j| en(x, j)).collect::<Vec<_>>())); }
        let Some(x) = v.nombres() else { return self.faute("Un instant est attendu.") };
        Ok(Valeur::Tableau(Tableau::grille(&(0..k).map(|j| x.iter().map(|x| en(*x, j)).collect()).collect::<Vec<Vec<f64>>>())))
    }
    fn lambdifie(&mut self, a: &mut Args) -> Res<Valeur> {
        let (x, f) = (a.prend("args").unwrap_or(Valeur::Rien), a.prend("expr").unwrap_or(Valeur::Rien));
        a.prend("modules"); a.n.clear();
        let noms = if matches!(x, Valeur::Liste(_) | Valeur::Tuple(_)) { self.elements(&x)? } else { vec![x] };
        let noms = noms.iter().map(|v| self.inconnue(v)).collect::<Res<Vec<_>>>()?;
        for e in if matches!(f, Valeur::Liste(_) | Valeur::Tuple(_)) { self.elements(&f)? } else { vec![f.clone()] } {
            if let Some(s) = self.expression(&e)?.variables().iter().find(|s| !noms.iter().any(|n| n.as_str() == &***s)) { return self.faute(format!("« {s} » n'a pas de valeur : ajoutez-la aux inconnues de lambdify.")); }
        }
        Ok(Valeur::Methode(Rc::new((tuple(vec![texte(noms.join(" ")), f]), "__exact__".into()))))
    }
}
