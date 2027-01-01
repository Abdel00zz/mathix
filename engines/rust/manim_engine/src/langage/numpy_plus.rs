//! La suite de numpy : sommes à indices nommés, grilles ouvertes, rangs, ensembles, et les formes « np.add.at ».
use super::interprete::{Args, Machine, Res};
use super::numpy::{en_bool, grille, module, nombres, rend, type_de};
use super::python::{du, natives};
use super::tableau::{self, Forme, Tableau, Type};
use super::valeurs::{Native, Valeur, calcule, liste, tuple};
use std::rc::Rc;

/// Opérations qui ont leurs formes `reduce`, `accumulate`, `outer`, `at` et `reduceat`.
const UFUNCS: &[&str] = &["add", "subtract", "multiply", "maximum", "minimum", "divide", "logical_or", "logical_and"];

pub static PLUS: &[Native] = natives![
    "einsum" => somme_nommee,
    "take_along_axis" => |m, a| {
        let (t, k) = (du(m, a, "arr")?, du(m, a, "indices")?);
        let axe = du(m, a, "axis")?;
        let axe = m.entier(&axe)?;
        let (t, k) = (grille(m, &t)?, grille(m, &k)?);
        let (d, e) = (t.forme.liste(), k.forme.liste());
        let n = d.len() as i64;
        let axe = if axe < 0 { axe + n } else { axe };
        if d.len() != e.len() || !(0..n).contains(&axe) { return m.faute("Le tableau et ses rangs ont le même nombre de dimensions."); }
        let axe = axe as usize;
        if (0..d.len()).any(|j| j != axe && d[j] != e[j] && d[j] != 1 && e[j] != 1) { return m.faute(format!("Des rangs de forme {} ne vont pas avec un tableau {}.", k.forme.montre(), t.forme.montre())); }
        let large: Vec<usize> = (0..d.len()).map(|j| if j == axe { e[j] } else { d[j].max(e[j]) }).collect();
        let f = Forme::new(&large).or_else(|x| m.faute(x))?;
        m.pas(f.nb() as u64 / 4)?;
        let (v, w, r) = (t.nombres(), if t.genre == Type::Complexe { 2 } else { 1 }, k.nombres());
        let (p, q) = (pas_de(&d), pas_de(&e));
        let mut s = Vec::with_capacity(f.nb() * w);
        for i in 0..f.nb() {
            let (mut i, mut ou, mut lu) = (i, 0, 0);
            for j in (0..large.len()).rev() { let x = i % large[j]; i /= large[j]; if j != axe && d[j] > 1 { ou += x * p[j]; } if e[j] > 1 { lu += x * q[j]; } }
            let c = r[lu] as i64;
            let c = if c < 0 { c + d[axe] as i64 } else { c };
            if c < 0 || c >= d[axe] as i64 { return m.faute(format!("L'indice {c} n'existe pas : il y a {} éléments.", d[axe])); }
            let ou = (ou + c as usize * p[axe]) * w;
            s.extend_from_slice(&v[ou..ou + w]);
        }
        Ok(Valeur::Tableau(Tableau::new(f, t.genre, s)))
    },
    "unravel_index" => |m, a| {
        let (k, f) = (du(m, a, "indices")?, du(m, a, "shape")?);
        let d = m.elements(&f)?.iter().map(|x| m.entier(x)).collect::<Res<Vec<_>>>()?;
        let k = grille(m, &k)?;
        let n: i64 = d.iter().product();
        if k.nombres().iter().any(|x| *x < 0.0 || *x >= n as f64) { return m.faute(format!("Un de ces rangs sort d'un tableau de {n} cases.")); }
        let mut suite = 1;
        let mut r: Vec<Valeur> = Vec::new();
        for n in d.iter().rev() { let s = suite; r.push(rend(Tableau::new(k.forme, Type::Ent, k.nombres().iter().map(|x| ((*x as i64 / s) % n.max(&1)) as f64).collect()))); suite *= n; }
        r.reverse();
        Ok(tuple(r))
    },
    "ndindex" => |m, a| {
        let l = if a.p.len() == 1 && a.p[0].entier().is_none() { m.elements(&a.p[0].clone())? } else { std::mem::take(&mut a.p) };
        a.p.clear();
        let d = l.iter().map(|x| m.compte(x, 1_000_000)).collect::<Res<Vec<_>>>()?;
        let n: usize = d.iter().product();
        if n > 1_000_000 { return m.faute("np.ndindex compte un million de rangs au plus."); }
        m.pas(n as u64)?;
        Ok(liste((0..n).map(|k| { let mut k = k; let mut r: Vec<Valeur> = d.iter().rev().map(|x| { let v = k % x; k /= x; Valeur::Ent(v as i64) }).collect(); r.reverse(); tuple(r) }).collect()))
    },
    "ndenumerate" => |m, a| {
        let v = du(m, a, "arr")?;
        let t = grille(m, &v)?;
        let d = t.forme.liste();
        m.pas(t.forme.nb() as u64)?;
        let plat = t.range(&[-1]).or_else(|e| m.faute(e))?;
        Ok(liste((0..t.forme.nb()).map(|k| { let x = plat.element(k); let mut k = k; let mut r: Vec<Valeur> = d.iter().rev().map(|x| { let v = k % x; k /= x; Valeur::Ent(v as i64) }).collect(); r.reverse(); tuple(vec![tuple(r), x]) }).collect()))
    },
    "unwrap" => |m, a| {
        let v = du(m, a, "p")?;
        let (t, saut, tour) = (grille(m, &v)?, a.prend("discont"), m.arg_nombre(a, "period", std::f64::consts::TAU)?);
        let _ = saut;
        let d = t.forme.liste();
        let mut l = t.nombres();
        // Chaque suite se déroule selon la dernière dimension.
        for c in l.chunks_mut(d.last().copied().unwrap_or(1).max(1)) { let mut ajout = 0.0; for k in 1..c.len() { let ecart = c[k] + ajout - c[k - 1]; ajout -= tour * (ecart / tour).round(); c[k] += ajout; } }
        Ok(Valeur::Tableau(Tableau::new(t.forme, Type::Reel, l)))
    },
    "errstate" => |_, a| { *a = Args::default(); Ok(Valeur::Module("contextlib")) },
    "printoptions" => |_, a| { *a = Args::default(); Ok(Valeur::Module("contextlib")) },
    "complex64" => |m, a| { let v = du(m, a, "x")?; let t = grille(m, &v)?; Ok(rend(t.converti(Type::Complexe))) },
    "concat" => |m, a| appelle(m, "concatenate", a),
    "split" => |m, a| coupe(m, a, None), "array_split" => |m, a| coupe(m, a, None), "vsplit" => |m, a| coupe(m, a, Some(0)), "hsplit" => |m, a| coupe(m, a, Some(1)),
    "vecdot" => |m, a| { let (x, y) = (du(m, a, "x1")?, du(m, a, "x2")?); let p = calcule("*", &x, &y).or_else(|e| m.faute(e))?; appelle(m, "sum", &mut Args { p: vec![p], n: vec![("axis".into(), Valeur::Ent(-1))] }) },
    "logaddexp" => |m, a| { let (x, y) = (du(m, a, "x1")?, du(m, a, "x2")?); let (g, p) = (appelle(m, "maximum", &mut Args::place(vec![x.clone(), y.clone()]))?, appelle(m, "minimum", &mut Args::place(vec![x, y]))?); let e = calcule("-", &p, &g).or_else(|e| m.faute(e))?; let e = appelle(m, "exp", &mut Args::place(vec![e]))?; let e = appelle(m, "log1p", &mut Args::place(vec![e]))?; calcule("+", &g, &e).or_else(|e| m.faute(e)) },
    "isin" => |m, a| { let (x, l) = (du(m, a, "element")?, du(m, a, "test_elements")?); let inverse = m.arg_vrai(a, "invert", false); let (t, l) = (grille(m, &x)?, distincts(m, &l)?); Ok(en_bool(rend(Tableau::new(t.forme, Type::Bool, t.nombres().iter().map(|x| f64::from(u8::from(l.binary_search_by(|y| y.total_cmp(x)).is_ok() != inverse))).collect())))) },
    "union1d" => |m, a| ensemble(m, a, |_, _| true),
    "intersect1d" => |m, a| ensemble(m, a, |x, y| x && y),
    "setdiff1d" => |m, a| ensemble(m, a, |x, y| x && !y),
    "setxor1d" => |m, a| ensemble(m, a, |x, y| x != y),
    "cov" => |m, a| {
        let v = du(m, a, "m")?;
        let t = grille(m, &v)?;
        let (n, l) = match t.forme.liste()[..] { [n] => (1, n), [p, n] => (p, n), _ => return m.faute("Une ligne par grandeur est attendue.") };
        if l < 2 { return m.faute("Il faut deux mesures au moins."); }
        let x = t.nombres();
        let c: Vec<Vec<f64>> = (0..n).map(|i| { let s = &x[i * l..(i + 1) * l]; let m = s.iter().sum::<f64>() / l as f64; s.iter().map(|x| x - m).collect() }).collect();
        let r: Vec<f64> = (0..n * n).map(|k| c[k / n].iter().zip(&c[k % n]).map(|(x, y)| x * y).sum::<f64>() / (l - 1) as f64).collect();
        Ok(if t.forme.rang() == 1 { Valeur::Reel(r[0]) } else { Valeur::Tableau(Tableau::new(Forme::new(&[n, n]).or_else(|e| m.faute(e))?, Type::Reel, r)) })
    },
    "piecewise" => |m, a| {
        let (x, cas, f) = (du(m, a, "x")?, du(m, a, "condlist")?, du(m, a, "funclist")?);
        let (t, cas, f) = (grille(m, &x)?, m.elements(&cas)?, m.elements(&f)?);
        if f.len() != cas.len() && f.len() != cas.len() + 1 { return m.faute("np.piecewise attend une fonction par condition, et une de plus pour le reste."); }
        let mut r = vec![0.0; t.forme.nb()];
        let mut libre = vec![true; r.len()];
        let mut pose = |m: &mut Machine, f: &Valeur, ou: &dyn Fn(usize, bool) -> bool, libre: &mut Vec<bool>| -> Res<()> {
            let v = if f.nombre().is_some() { f.clone() } else { m.rappelle(f, vec![Valeur::Tableau(t.clone())])? };
            let v = grille(m, &v)?;
            let v = tableau::etends(&v, t.forme).or_else(|e| m.faute(e))?.nombres();
            for k in 0..r.len() { if ou(k, libre[k]) { r[k] = v[k]; libre[k] = false; } }
            Ok(())
        };
        for (c, f) in cas.iter().zip(&f) { let c = nombres(m, c)?; if c.len() != t.forme.nb() { return m.faute("Chaque condition a la forme de x."); } pose(m, f, &|k, _| c[k] != 0.0, &mut libre)?; }
        if f.len() > cas.len() { let reste = libre.clone(); pose(m, &f[cas.len()], &|k, _| reste[k], &mut libre)?; }
        Ok(Valeur::Tableau(Tableau::new(t.forme, Type::Reel, r)))
    },
    "hanning" => |m, a| fenetre(m, a, |c| 0.5 - 0.5 * c),
    "hamming" => |m, a| fenetre(m, a, |c| 0.54 - 0.46 * c),
    "blackman" => |m, a| fenetre(m, a, |c| 0.42 - 0.5 * c + 0.08 * (2.0 * c * c - 1.0)),
    // Les cases d'un tableau d'octets, lues par quatre comme un seul entier, et l'inverse.
    "ndarray.view" => |m, a| {
        let (v, d) = (du(m, a, "a")?, a.prend("dtype"));
        let t = grille(m, &v)?;
        let Some(Valeur::Native(n)) = &d else { return Ok(v) };
        let (n, f) = (n.nom, t.forme.liste());
        let l = t.nombres();
        let large = f.last().copied().unwrap_or(1);
        if n == "uint32" && large % 4 == 0 && large > 0 && l.iter().all(|x| (0.0..256.0).contains(x)) {
            let mut f = f; if let Some(x) = f.last_mut() { *x /= 4; }
            return Ok(Valeur::Tableau(Tableau::new(Forme::new(&f).or_else(|e| m.faute(e))?, Type::Ent, l.chunks_exact(4).map(|c| c[0] + 256.0 * (c[1] + 256.0 * (c[2] + 256.0 * c[3]))).collect())));
        }
        if n == "uint8" && !f.is_empty() && l.iter().any(|x| *x > 255.0) {
            let mut f = f; if let Some(x) = f.last_mut() { *x *= 4; }
            return Ok(Valeur::Tableau(Tableau::new(Forme::new(&f).or_else(|e| m.faute(e))?, Type::Ent, l.iter().flat_map(|x| (*x as u32).to_le_bytes().map(f64::from)).collect())));
        }
        type_de(m, d).map(|g| Valeur::Tableau(t.converti(g.unwrap_or(t.genre))))
    },
];

static MGRID: Native = Native { nom: "mgrid", f: |m, _| m.faute("np.mgrid se lit avec des crochets : np.mgrid[0:3, 0:4]."), reelle: None };
static OGRID: Native = Native { nom: "ogrid", f: |m, _| m.faute("np.ogrid se lit avec des crochets : np.ogrid[:3, :4]."), reelle: None };
static R_: Native = Native { nom: "r_", f: |m, _| m.faute("np.r_ se lit avec des crochets : np.r_[0:3, 5]."), reelle: None };
static C_: Native = Native { nom: "c_", f: |m, _| m.faute("np.c_ se lit avec des crochets : np.c_[x, y]."), reelle: None };
static FORME: Native = Native { nom: "ufunc.forme", f: ufunc, reelle: None };

pub fn cherche(n: &str) -> Option<Valeur> {
    match n {
        "mgrid" => Some(Valeur::Native(&MGRID)), "ogrid" => Some(Valeur::Native(&OGRID)), "r_" => Some(Valeur::Native(&R_)), "c_" => Some(Valeur::Native(&C_)),
        "ufunc" => Some(Valeur::Interne("ufunc".into())),
        _ => PLUS.iter().find(|x| x.nom == n).map(Valeur::Native),
    }
}
/// « np.add.at », « np.maximum.accumulate »… : la forme `n` de l'opération `op`.
pub fn forme_de(op: &'static str, n: &str) -> Option<Valeur> {
    (UFUNCS.contains(&op) && matches!(n, "at" | "reduce" | "accumulate" | "outer" | "reduceat")).then(|| Valeur::Liee(Rc::new((Valeur::Native(&FORME), vec![Valeur::Texte(op.into()), Valeur::Texte(n.into())], Vec::new()))))
}
fn appelle(m: &mut Machine, n: &'static str, a: &mut Args) -> Res<Valeur> { match module("np", n) { Some(Valeur::Native(f)) => (f.f)(m, a), _ => m.faute(format!("« np.{n} » n'existe pas.")) } }
fn pas_de(d: &[usize]) -> Vec<usize> { let mut p = vec![1; d.len()]; for k in (0..d.len().saturating_sub(1)).rev() { p[k] = p[k + 1] * d[k + 1]; } p }

fn ufunc(m: &mut Machine, a: &mut Args) -> Res<Valeur> {
    let (Valeur::Texte(op), Valeur::Texte(forme)) = (du(m, a, "op")?, du(m, a, "forme")?) else { return m.faute("Une opération est attendue.") };
    let fait: fn(f64, f64) -> f64 = match &*op { "add" => |x, y| x + y, "subtract" => |x, y| x - y, "multiply" => |x, y| x * y, "divide" => |x, y| x / y, "maximum" => f64::max, "minimum" => f64::min, "logical_or" => |x, y| f64::from(u8::from(x != 0.0 || y != 0.0)), _ => |x, y| f64::from(u8::from(x != 0.0 && y != 0.0)) };
    match &*forme {
        "at" => {
            let (cible, rangs) = (du(m, a, "a")?, du(m, a, "indices")?);
            let b = a.prend("b").unwrap_or(Valeur::Ent(1));
            let Valeur::Tableau(t) = &cible else { return m.faute("Un tableau est attendu.") };
            let (cases, forme) = t.cases_de(&rangs).or_else(|e| m.faute(e))?;
            m.pas(cases.len() as u64 / 8)?;
            let b = grille(m, &b)?;
            let b = tableau::etends(&b, forme).or_else(|e| m.faute(e))?.nombres();
            if t.genre == Type::Complexe { return m.faute("Des nombres réels sont attendus."); }
            tableau::note(t);
            t.sur_place(&cases, |k, x| fait(x, b[k]));
            Ok(Valeur::Rien)
        }
        "outer" => { let (x, y) = (du(m, a, "a")?, du(m, a, "b")?); let (x, y) = (grille(m, &x)?, grille(m, &y)?); let f = Forme::new(&[x.forme.liste(), y.forme.liste()].concat()).or_else(|e| m.faute(e))?; m.pas(f.nb() as u64 / 8)?; let (u, v) = (x.nombres(), y.nombres()); let g = if &*op == "divide" { Type::Reel } else { x.genre.max(y.genre) }; if g == Type::Complexe { return m.faute("Des nombres réels sont attendus."); } Ok(Valeur::Tableau(Tableau::new(f, g, u.iter().flat_map(|x| v.iter().map(move |y| fait(*x, *y))).collect()))) }
        "reduce" => { let n = match &*op { "add" => "sum", "multiply" => "prod", "maximum" => "max", "minimum" => "min", "logical_or" => "any", "logical_and" => "all", _ => return m.faute("Cette opération ne se réduit pas.") }; if a.p.len() < 2 && !a.n.iter().any(|x| &*x.0 == "axis") { a.n.push(("axis".into(), Valeur::Ent(0))); } appelle(m, n, a) }
        "accumulate" if &*op == "add" || &*op == "multiply" => { if a.p.len() < 2 && !a.n.iter().any(|x| &*x.0 == "axis") { a.n.push(("axis".into(), Valeur::Ent(0))); } appelle(m, if &*op == "add" { "cumsum" } else { "cumprod" }, a) }
        // Selon la première dimension : par lignes entières.
        "accumulate" => {
            let v = du(m, a, "array")?;
            let axe = a.prend("axis").map_or(Ok(0), |v| m.entier(&v))?;
            let t = grille(m, &v)?;
            let (d, r) = (t.forme.liste(), t.forme.rang() as i64);
            let axe = if axe < 0 { axe + r } else { axe };
            if !(0..r).contains(&axe) || t.genre == Type::Complexe { return m.faute("Ce tableau n'a pas cette dimension."); }
            let p = pas_de(&d)[axe as usize];
            let mut l = t.nombres();
            m.pas(l.len() as u64 / 8)?;
            for k in 0..l.len() { if (k / p) % d[axe as usize] > 0 { l[k] = fait(l[k - p], l[k]); } }
            Ok(Valeur::Tableau(Tableau::new(t.forme, t.genre, l)))
        }
        _ => {
            let (v, k) = (du(m, a, "array")?, du(m, a, "indices")?);
            let (t, k) = (grille(m, &v)?, nombres(m, &k)?);
            let d = t.forme.liste();
            if d.is_empty() || t.genre == Type::Complexe || k.iter().any(|x| *x < 0.0 || *x as usize >= d[0]) { return m.faute("Ces rangs sortent du tableau."); }
            let large: usize = d[1..].iter().product();
            let l = t.nombres();
            m.pas(l.len() as u64 / 8)?;
            let mut r = Vec::with_capacity(k.len() * large);
            for (j, x) in k.iter().enumerate() {
                let debut = *x as usize;
                let fin = k.get(j + 1).map_or(d[0], |y| *y as usize).max(debut + 1);
                for c in 0..large { r.push((debut + 1..fin).fold(l[debut * large + c], |s, i| fait(s, l[i * large + c]))); }
            }
            let f = Forme::new(&[&[k.len()], &d[1..]].concat()).or_else(|e| m.faute(e))?;
            Ok(Valeur::Tableau(Tableau::new(f, t.genre, r)))
        }
    }
}

/// `np.einsum("ij,jk->ik", a, b)` : une lettre par dimension, une somme sur celles qui ne sortent pas.
fn somme_nommee(m: &mut Machine, a: &mut Args) -> Res<Valeur> {
    let Valeur::Texte(ecrit) = du(m, a, "subscripts")? else { return m.faute("np.einsum attend d'abord un texte, comme \"ij,jk->ik\".") };
    a.nomme("optimize");
    let ecrit: String = ecrit.chars().filter(|c| !c.is_whitespace()).collect();
    let (entrees, sortie) = match ecrit.split_once("->") { Some((x, y)) => (x.to_string(), Some(y.to_string())), None => (ecrit.clone(), None) };
    let mots: Vec<Vec<char>> = entrees.split(',').map(|s| s.chars().collect()).collect();
    let l = std::mem::take(&mut a.p);
    if l.len() != mots.len() || !(1..=4).contains(&l.len()) { return m.faute(format!("« {ecrit} » annonce {} tableaux, il y en a {}.", mots.len(), l.len())); }
    let t = l.iter().map(|v| grille(m, v)).collect::<Res<Vec<_>>>()?;
    if t.iter().any(|t| t.genre == Type::Complexe) { return m.faute("np.einsum attend ici des nombres réels."); }
    if ecrit.contains('.') { return m.faute("np.einsum ne lit pas « ... » : nommez chaque dimension."); }
    // La taille de chaque lettre, les lettres du résultat d'abord.
    let mut tailles: Vec<(char, usize)> = Vec::new();
    for (mot, t) in mots.iter().zip(&t) {
        let d = t.forme.liste();
        if d.len() != mot.len() { return m.faute(format!("« {} » ne décrit pas un tableau de forme {}.", mot.iter().collect::<String>(), t.forme.montre())); }
        for (c, n) in mot.iter().zip(d) { match tailles.iter_mut().find(|x| x.0 == *c) { Some(x) if x.1 == n || n == 1 => {} Some(x) if x.1 == 1 => x.1 = n, Some(x) => return m.faute(format!("La lettre « {c} » vaut {} puis {n}.", x.1)), None => tailles.push((*c, n)) } }
    }
    let sortie: Vec<char> = match sortie { Some(s) => s.chars().collect(), None => { let mut l: Vec<char> = tailles.iter().map(|x| x.0).filter(|c| mots.iter().flatten().filter(|d| *d == c).count() == 1).collect(); l.sort_unstable(); l } };
    let mut ordre = Vec::new();
    for c in &sortie { match tailles.iter().find(|x| x.0 == *c) { Some(x) if !ordre.contains(x) => ordre.push(*x), _ => return m.faute(format!("La lettre « {c} » du résultat n'est pas dans les tableaux.")) } }
    let dehors = ordre.len();
    ordre.extend(tailles.iter().filter(|x| !sortie.contains(&x.0)));
    let f = Forme::new(&ordre[..dehors].iter().map(|x| x.1).collect::<Vec<_>>()).or_else(|e| m.faute(e))?;
    let dedans: usize = ordre[dehors..].iter().map(|x| x.1).product();
    m.pas((f.nb().saturating_mul(dedans).saturating_mul(t.len())) as u64 / 8)?;
    let pas: Vec<Vec<usize>> = mots.iter().zip(&t).map(|(mot, t)| { let d = t.forme.liste(); let p = pas_de(&d); ordre.iter().map(|(c, _)| mot.iter().enumerate().filter(|(k, x)| *x == c && d[*k] > 1).map(|(k, _)| p[k]).sum()).collect() }).collect();
    let v: Vec<Vec<f64>> = t.iter().map(|t| t.nombres()).collect();
    let mut r = vec![0.0; f.nb()];
    // La dernière lettre se parcourt d'un trait ; un compteur suit les autres, avec le rang lu dans chaque tableau.
    let contracte = ordre.len() > dehors;
    let n = ordre.pop().map_or(1, |x| x.1);
    let p: Vec<usize> = pas.iter().map(|l| l.get(ordre.len()).copied().unwrap_or(0)).collect();
    let (mut i, mut ou) = (vec![0usize; ordre.len()], vec![0usize; v.len()]);
    let mut suivant = |ou: &mut [usize]| for k in (0..ordre.len()).rev() {
        i[k] += 1;
        for (o, p) in ou.iter_mut().zip(&pas) { *o += p[k]; }
        if i[k] < ordre[k].1 { break; }
        i[k] = 0;
        for (o, p) in ou.iter_mut().zip(&pas) { *o -= p[k] * ordre[k].1; }
    };
    let terme = |ou: &[usize], j: usize| v.iter().zip(ou).zip(&p).map(|((v, o), p)| v[o + j * p]).product::<f64>();
    if n == 0 || r.is_empty() { /* rien à additionner */ } else if contracte {
        for x in &mut r { for _ in 0..dedans / n {
            *x += match (&v[..], &ou[..], &p[..]) {
                ([a, b], [i, j], [p, q]) => (0..n).map(|k| a[i + k * p] * b[j + k * q]).sum::<f64>(),
                _ => (0..n).map(|j| terme(&ou, j)).sum::<f64>(),
            };
            suivant(&mut ou);
        } }
    } else { for l in r.chunks_exact_mut(n) {
        match (&v[..], &ou[..], &p[..]) {
            ([a, b], [i, j], [p, q]) => for (k, x) in l.iter_mut().enumerate() { *x = a[i + k * p] * b[j + k * q]; },
            _ => for (j, x) in l.iter_mut().enumerate() { *x = terme(&ou, j); },
        }
        suivant(&mut ou);
    } }
    let g = t.iter().map(|t| t.genre).max().unwrap_or(Type::Reel).max(Type::Ent);
    Ok(rend(Tableau::new(f, g, r)))
}
/// Coupe un tableau en parts : un nombre de parts, ou les rangs où couper.
fn coupe(m: &mut Machine, a: &mut Args, axe: Option<i64>) -> Res<Valeur> {
    let (v, k) = (du(m, a, "ary")?, du(m, a, "indices_or_sections")?);
    let t = grille(m, &v)?;
    let x = match (axe, a.prend("axis")) { (Some(1), _) if t.forme.rang() == 1 => 0, (Some(x), _) => x, (_, Some(v)) => m.entier(&v)?, _ => 0 };
    let rang = t.forme.rang() as i64;
    let x = if x < 0 { x + rang } else { x };
    if !(0..rang).contains(&x) { return m.faute(format!("Ce tableau n'a pas de dimension {x}.")); }
    let n = t.forme.liste()[x as usize] as i64;
    let mut bornes = vec![0];
    match k.entier() {
        Some(k) if k > 0 && k <= 100_000 => for i in 1..=k { bornes.push(i * (n / k) + i.min(n % k)); },
        Some(_) => return m.faute("Un nombre de parts est positif."),
        None => { for i in m.elements(&k)? { let i = m.entier(&i)?; bornes.push(if i < 0 { (i + n).max(0) } else { i.min(n) }); } bornes.push(n); }
    }
    let mut r = Vec::with_capacity(bornes.len());
    for b in bornes.windows(2) {
        let mut l = vec![Valeur::Tranche(Rc::new([None; 3])); x as usize];
        l.push(Valeur::Tranche(Rc::new([Some(b[0]), Some(b[1].max(b[0])), None])));
        r.push(t.indice(&tuple(l)).or_else(|e| m.faute(e))?);
    }
    Ok(liste(r))
}
/// Les nombres distincts, rangés.
fn distincts(m: &mut Machine, v: &Valeur) -> Res<Vec<f64>> { let v = if let Valeur::Ensemble(_) = v { liste(m.elements(v)?) } else { v.clone() }; let mut l = nombres(m, &v)?; l.sort_by(f64::total_cmp); l.dedup(); Ok(l) }
fn ensemble(m: &mut Machine, a: &mut Args, garde: fn(bool, bool) -> bool) -> Res<Valeur> {
    let (x, y) = (du(m, a, "ar1")?, du(m, a, "ar2")?);
    let g = grille(m, &x)?.genre.max(grille(m, &y)?.genre);
    let (x, y) = (distincts(m, &x)?, distincts(m, &y)?);
    let mut l = [&x[..], &y[..]].concat();
    l.sort_by(f64::total_cmp);
    l.dedup();
    let dans = |l: &[f64], v: &f64| l.binary_search_by(|x| x.total_cmp(v)).is_ok();
    l.retain(|v| garde(dans(&x, v), dans(&y, v)));
    Ok(Valeur::Tableau(Tableau::new(Forme::suite(l.len()), g, l)))
}
fn fenetre(m: &mut Machine, a: &mut Args, f: fn(f64) -> f64) -> Res<Valeur> { let v = du(m, a, "M")?; let n = m.compte(&v, 1_000_000)?; Ok(Valeur::Tableau(Tableau::suite((0..n).map(|k| if n == 1 { 1.0 } else { f((std::f64::consts::TAU * k as f64 / (n - 1) as f64).cos()) }).collect()))) }

/// `np.mgrid[…]`, `np.ogrid[…]`, `np.r_[…]`, `np.c_[…]`.
pub fn par_tranches(m: &mut Machine, n: &'static str, k: &Valeur) -> Res<Valeur> {
    let fine = |v: &Valeur| matches!(v, Valeur::Tuple(l) if matches!(&l[..], [Valeur::Interne(n), ..] if &**n == "tranche"));
    let l: Vec<Valeur> = match k { Valeur::Tuple(l) if !fine(k) => l.to_vec(), k => vec![k.clone()] };
    if n == "c_" { return appelle(m, "column_stack", &mut Args::place(vec![tuple(l)])); }
    let mut suites = Vec::new();
    for v in &l {
        suites.push(match v {
            Valeur::Tranche(t) => {
                let (d, f, p) = (t[0].unwrap_or(0), t[1], t[2].unwrap_or(1));
                let Some(f) = f else { return m.faute("Cette tranche n'a pas de fin.") };
                if p == 0 { return m.faute("Le pas d'une tranche ne peut pas être nul."); }
                let n = ((f - d + p - p.signum()) / p).max(0) as usize;
                (Type::Ent, (0..n.min(tableau::CASES_MAX)).map(|k| (d + k as i64 * p) as f64).collect::<Vec<_>>())
            }
            Valeur::Tuple(t) if fine(v) => {
                let lit = |v: &Valeur, x: f64| if matches!(v, Valeur::Rien) { x } else { v.nombre().unwrap_or(x) };
                let (d, f) = (lit(&t[1], 0.0), lit(&t[2], f64::NAN));
                if f.is_nan() { return m.faute("Cette tranche n'a pas de fin."); }
                // Un pas « 5j » compte les points, bornes comprises.
                (Type::Reel, if let Valeur::Complexe(_, n) = t[3] { let n = (n.abs() as usize).min(tableau::CASES_MAX); (0..n).map(|k| if n == 1 { d } else { d + (f - d) * k as f64 / (n - 1) as f64 }).collect() } else {
                    let p = lit(&t[3], 1.0);
                    if p == 0.0 { return m.faute("Le pas d'une tranche ne peut pas être nul."); }
                    (0..(((f - d) / p).ceil().max(0.0) as usize).min(tableau::CASES_MAX)).map(|k| d + k as f64 * p).collect()
                })
            }
            v if n == "r_" => { let t = grille(m, v)?; (t.genre, t.nombres()) }
            v => return m.faute(format!("Une tranche est attendue, comme 0:3, pas {}.", v.genre())),
        });
    }
    if n == "r_" { let g = suites.iter().map(|x| x.0).max().unwrap_or(Type::Reel); let l: Vec<f64> = suites.into_iter().flat_map(|x| x.1).collect(); let f = Forme::new(&[l.len()]).or_else(|e| m.faute(e))?; return Ok(Valeur::Tableau(Tableau::new(f, g, l))); }
    let d: Vec<usize> = suites.iter().map(|x| x.1.len()).collect();
    if n == "ogrid" {
        let mut r = Vec::new();
        for (k, (g, x)) in suites.into_iter().enumerate() { let mut f = vec![1; d.len()]; f[k] = d[k]; r.push(Valeur::Tableau(Tableau::new(Forme::new(&f).or_else(|e| m.faute(e))?, g, x))); }
        return Ok(if r.len() == 1 { r.remove(0) } else { tuple(r) });
    }
    let nb: usize = d.iter().product();
    let g = suites.iter().map(|x| x.0).max().unwrap_or(Type::Reel);
    let f = Forme::new(&if d.len() == 1 { d.clone() } else { [&[d.len()], &d[..]].concat() }).or_else(|e| m.faute(e))?;
    m.pas(f.nb() as u64 / 8)?;
    let p = pas_de(&d);
    Ok(Valeur::Tableau(Tableau::new(f, g, suites.iter().enumerate().flat_map(|(a, (_, x))| { let (p, d) = (p[a], d[a]); (0..nb).map(move |k| x[(k / p) % d]) }).collect())))
}
