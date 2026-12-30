//! `sympy` et `scipy` d'une scène : le calcul exact et les équations différentielles de la crate `calcul`.
//! Une dérivée, une primitive ou une trajectoire montrée dans un film est donc calculée, jamais recopiée à la main.
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::valeurs::{Valeur, liste, texte, vecteur};
use calcul::commande::execute;
use calcul::expr::{self, E, Nom};
use calcul::nombre::Q;
use calcul::{ecriture, limite, numerique, resous};
use std::cell::RefCell;
use std::rc::Rc;

/// Une expression, ou une égalité quand le second membre est donné.
pub type Exact = Rc<(E, Option<E>)>;
pub const SYMPY: &[&str] = &["symbols", "Symbol", "Rational", "Integer", "sympify", "Eq", "diff", "integrate", "limit", "series", "solve", "simplify", "expand", "factor", "trigsimp", "cancel", "together", "latex", "lambdify", "N", "sqrt", "exp", "log", "ln", "Abs", "sign", "floor",
    "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "pi", "E", "I", "oo"];
pub const SCIPY: &[&str] = &["integrate", "optimize", "quad", "solve_ivp", "odeint", "brentq", "bisect", "newton", "fsolve"];
/// Ce qu'on demande à une expression : `f.diff(x)`, `f.subs(x, 2)`…
const METHODES: &[&str] = &["diff", "integrate", "limit", "series", "simplify", "expand", "factor", "trigsimp", "cancel", "together", "subs", "evalf", "n", "removeO", "doit", "has"];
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
    Some(match n { "pi" => exact(E::Pi), "E" => exact(E::Exp), "I" => exact(E::I), "oo" => exact(E::Inf(true)), "integrate" | "optimize" if !sympy => Valeur::Module("scipy"), _ => Valeur::Methode(Rc::new((Valeur::Module(m), n.into()))) })
}
fn fonction(n: &str) -> Option<Nom> {
    Some(match n { "sin" => Nom::Sin, "cos" => Nom::Cos, "tan" => Nom::Tan, "asin" => Nom::Asin, "acos" => Nom::Acos, "atan" => Nom::Atan, "sinh" => Nom::Sinh, "cosh" => Nom::Cosh, "tanh" => Nom::Tanh, "ln" | "log" => Nom::Ln, "Abs" => Nom::Abs, "sign" => Nom::Signe, "floor" => Nom::Entiere, _ => return None })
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
                Ok(if let [x] = noms[..] { exact(expr::v(x)) } else { Valeur::Tuple(Rc::new(noms.into_iter().map(|x| exact(expr::v(x))).collect())) })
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
                let paires: Vec<(Valeur, Valeur)> = match (&v, w) { (_, Some(w)) => vec![(v, w)], (Valeur::Dict(d), _) => d.borrow().clone(), _ => { let mut r = vec![]; for p in self.elements(&v)? { let p = self.elements(&p)?; if p.len() != 2 { return self.faute("subs attend des couples (inconnue, valeur)."); } r.push((p[0].clone(), p[1].clone())); } r } };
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
            return Ok(Valeur::Dict(Rc::new(RefCell::new(r.into_iter().map(|(x, s)| (exact(expr::v(&x)), exact(s))).collect()))));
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
        let f = a.prend("fun").or_else(|| a.nomme("func")).or_else(|| a.nomme("f")).unwrap_or(Valeur::Rien);
        let apres = match a.nomme("args") { Some(v @ (Valeur::Tuple(_) | Valeur::Liste(_))) => self.elements(&v)?, Some(v) => vec![v], None => vec![] };
        // La précision du moteur est plus fine que celle qu'on règle d'habitude.
        for k in ["epsabs", "epsrel", "limit", "xtol", "rtol", "atol", "ftol", "maxiter", "method", "max_step", "first_step", "vectorized", "fprime", "full_output", "hmax", "mxstep"] { a.nomme(k); }
        let nombre = |v: Valeur| v.nombre().unwrap_or(f64::NAN);
        match n {
            "quad" => {
                let (x, y) = self.deux_bornes(a)?;
                match self.numerique(&f, &apres, |g| numerique::integrale(&mut |t| nombre(g(vec![Valeur::Reel(t)])), x, y, 1e-11))? { Some((v, e)) => Ok(Valeur::Tuple(Rc::new(vec![Valeur::Reel(v), Valeur::Reel(e)]))), None => self.faute("Cette intégrale ne converge pas.") }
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
                let colonnes = |y: &[Vec<f64>]| liste((0..k).map(|j| vecteur(y.iter().map(|l| l[j]).collect::<Vec<_>>())).collect());
                if n == "odeint" { return Ok(liste(r.y.into_iter().map(vecteur).collect())); }
                let mut d = vec![(texte("t"), vecteur(r.t)), (texte("y"), colonnes(&r.y)), (texte("success"), Valeur::Bool(fini))];
                if let Some((t, y, p)) = suivi { d.push((texte("sol"), Valeur::Methode(Rc::new((Valeur::Tuple(Rc::new(vec![vecteur(t), liste(y.into_iter().map(vecteur).collect()), liste(p.into_iter().map(vecteur).collect())])), "__suit__".into()))))); }
                Ok(Valeur::Dict(Rc::new(RefCell::new(d))))
            }
            _ => self.faute(format!("scipy.{n} n'est pas pris en charge.")),
        }
    }
    fn deux_bornes(&mut self, a: &mut Args) -> Res<(f64, f64)> {
        let (x, y) = (a.prend("a").unwrap_or(Valeur::Rien), a.prend("b").unwrap_or(Valeur::Rien));
        let lit = |m: &Machine, v: &Valeur| match v { Valeur::Exact(e) if matches!(e.0, E::Inf(_)) => Ok(if e.0 == E::Inf(true) { f64::INFINITY } else { f64::NEG_INFINITY }), v => match v.nombre() { Some(x) if !x.is_nan() => Ok(x), _ => m.faute("Deux bornes sont attendues.") } };
        Ok((lit(self, &x)?, lit(self, &y)?))
    }
    /// `sol.sol(t)` : entre deux instants calculés, une cubique qui a les bonnes valeurs et les bonnes pentes.
    fn entre_les_pas(&mut self, l: &[Valeur], a: &mut Args) -> Res<Valeur> {
        let v = a.prend("t").unwrap_or(Valeur::Rien);
        let (Valeur::Vecteur(t), Valeur::Liste(y), Valeur::Liste(d)) = (&l[0], &l[1], &l[2]) else { return Ok(Valeur::Rien) };
        let (y, d) = (y.borrow(), d.borrow());
        let ligne = |l: &Valeur, j: usize| if let Valeur::Vecteur(v) = l { v[j] } else { f64::NAN };
        let k = if let Some(Valeur::Vecteur(v)) = y.first() { v.len() } else { 0 };
        let sens = if t[t.len() - 1] < t[0] { -1.0 } else { 1.0 };
        let en = |x: f64, j: usize| {
            let i = t.partition_point(|u| (u - x) * sens <= 0.0).clamp(1, (t.len() - 1).max(1));
            if t.len() < 2 { return ligne(&y[0], j); }
            let h = t[i] - t[i - 1]; let s = ((x - t[i - 1]) / h).clamp(0.0, 1.0); let u = 1.0 - s;
            u * u * (1.0 + 2.0 * s) * ligne(&y[i - 1], j) + s * s * (3.0 - 2.0 * s) * ligne(&y[i], j) + h * s * u * (u * ligne(&d[i - 1], j) - s * ligne(&d[i], j))
        };
        if let Some(x) = v.nombre() { return Ok(vecteur((0..k).map(|j| en(x, j)).collect::<Vec<_>>())); }
        let Some(x) = v.nombres() else { return self.faute("Un instant est attendu.") };
        Ok(liste((0..k).map(|j| vecteur(x.iter().map(|x| en(*x, j)).collect::<Vec<_>>())).collect()))
    }
    fn lambdifie(&mut self, a: &mut Args) -> Res<Valeur> {
        let (x, f) = (a.prend("args").unwrap_or(Valeur::Rien), a.prend("expr").unwrap_or(Valeur::Rien));
        a.prend("modules"); a.n.clear();
        let noms = if matches!(x, Valeur::Liste(_) | Valeur::Tuple(_)) { self.elements(&x)? } else { vec![x] };
        let noms = noms.iter().map(|v| self.inconnue(v)).collect::<Res<Vec<_>>>()?;
        for e in if matches!(f, Valeur::Liste(_) | Valeur::Tuple(_)) { self.elements(&f)? } else { vec![f.clone()] } {
            if let Some(s) = self.expression(&e)?.variables().iter().find(|s| !noms.iter().any(|n| n.as_str() == &***s)) { return self.faute(format!("« {s} » n'a pas de valeur : ajoutez-la aux inconnues de lambdify.")); }
        }
        Ok(Valeur::Methode(Rc::new((Valeur::Tuple(Rc::new(vec![texte(noms.join(" ")), f])), "__exact__".into()))))
    }
}
