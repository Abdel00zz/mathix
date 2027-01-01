//! Bibliothèque de Python : fonctions intégrées, `itertools`, `functools`, `collections`, `dataclasses`, `enum`,
//! `operator`, `copy`… et méthodes des listes, dictionnaires et ensembles.
use super::compile::B;
use super::dico::{Dico, Table, ordre_ensemble};
use super::interprete::{Args, Machine, Res, suite};
use super::numpy;
use super::valeurs::{Champ, Champs, Classe, Descripteur, Donnees, Instance, Iter, Iterateur, Liste, Native, Plage, Valeur, dico, entier, iter, liste, texte, tuple};
use crate::Erreur;
use calcul::nombre::Ent as Entier;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::rc::Rc;

macro_rules! natives { ($($n:literal => $f:expr),* $(,)?) => { &[$(Native { nom: $n, f: $f, reelle: None }),*] } }
pub(crate) use natives;

/// Argument obligatoire.
pub fn du(m: &Machine, a: &mut Args, n: &str) -> Res<Valeur> { match a.prend(n) { Some(v) => Ok(v), None => m.faute(format!("Il manque « {n} » dans cet appel.")) } }
fn vide(v: &Option<Valeur>) -> bool { matches!(v, None | Some(Valeur::Rien)) }
fn rend(b: bool) -> Res<Valeur> { Ok(Valeur::Bool(b)) }
const SUITE_MAX: usize = 1_000_000;

static BASE: &[Native] = natives![
    "range" => |m, a| { let l = std::mem::take(&mut a.p).iter().map(|v| m.entier(v)).collect::<Res<Vec<_>>>()?; let (debut, fin, pas) = match l[..] { [y] => (0, y, 1), [x, y] => (x, y, 1), [x, y, d] if d != 0 => (x, y, d), _ => return m.faute("range attend un à trois entiers.") }; Ok(Valeur::Plage(Rc::new(Plage { debut, fin, pas }))) },
    "len" => |m, a| { let v = du(m, a, "obj")?; Ok(Valeur::Ent(match &v { Valeur::Liste(l) => l.borrow().len(), Valeur::Tuple(l) => l.len(), Valeur::Dict(d) | Valeur::Ensemble(d) => d.borrow().len(), Valeur::Texte(s) => { m.pas(s.len() as u64 / 16)?; s.chars().count() } Valeur::Plage(p) => p.len(), Valeur::Tableau(t) if t.forme.rang() > 0 => t.len(), Valeur::Iter(_) => return m.faute("Une suite à parcourir n'a pas de longueur : passez par list(…)."), Valeur::Classe(c) => membres(c).len(), v => { if let Some(r) = m.speciale(v, "__len__", Vec::new())? { return Ok(r); } if let Valeur::Instance(i) = v && i.nuplet().is_none() { return m.faute(format!("Un objet {} n'a pas de longueur.", i.classe.nom)); } m.elements(v)?.len() } } as i64)) },
    "enumerate" => |m, a| { let v = du(m, a, "iterable")?; let d = a.prend("start").unwrap_or(Valeur::Ent(0)); Ok(iter(Iter::Enumere(m.parcours(&v)?, m.entier(&d)?))) },
    "zip" => |m, a| { let strict = a.nomme("strict").is_some_and(|v| v.vrai()); let l = std::mem::take(&mut a.p).iter().map(|v| m.parcours(v)).collect::<Res<Vec<_>>>()?; Ok(iter(Iter::Zip(l, strict))) },
    "map" => |m, a| { let f = du(m, a, "function")?; let l = std::mem::take(&mut a.p).iter().map(|v| m.parcours(v)).collect::<Res<Vec<_>>>()?; if l.is_empty() { return m.faute("map attend une fonction et au moins une suite."); } Ok(iter(Iter::Applique(f, l))) },
    "filter" => |m, a| { let f = du(m, a, "function")?; let v = du(m, a, "iterable")?; Ok(iter(Iter::Filtre(f, m.parcours(&v)?, true))) },
    "iter" => |m, a| { let v = du(m, a, "object")?; match a.prend("sentinel") { Some(s) => Ok(iter(Iter::Appel(v, s))), None => m.parcours(&v).map(Valeur::Iter) } },
    "next" => |m, a| { let v = du(m, a, "iterator")?; let d = a.prend("default"); if let Valeur::Iter(i) = &v { let produit = matches!(&*i.i.borrow(), Iter::Generateur(_)); return match m.suivant(i)? { Some(v) => Ok(v), None => match d { Some(d) => Ok(d), None => m.suite_finie(produit) } }; } match m.speciale(&v, "__next__", Vec::new()) { Ok(Some(r)) => Ok(r), Ok(None) => m.faute(format!("next attend une suite à parcourir, pas {}.", v.genre())), Err(e) => match d { Some(d) if &*m.nom_exception(&e) == "StopIteration" => Ok(d), _ => Err(e) } } },
    "reversed" => |m, a| { let v = du(m, a, "sequence")?; if let Some(r) = m.speciale(&v, "__reversed__", Vec::new())? { return Ok(r); } let mut e = m.elements(&v)?; e.reverse(); Ok(suite(e)) },
    "list" => |m, a| Ok(liste(match a.prend("iterable") { Some(v) => m.elements(&v)?, None => Vec::new() })),
    "tuple" => |m, a| Ok(tuple(match a.prend("iterable") { Some(v) => m.elements(&v)?, None => Vec::new() })),
    "set" => en_ensemble, "frozenset" => en_ensemble,
    "dict" => |m, a| { let mut t = paires(m, a.prend("iterable"))?; for (k, v) in std::mem::take(&mut a.n) { t.pose(Valeur::Texte(k), v); } Ok(Valeur::Dict(Dico::new(t))) },
    "int" => |m, a| {
        let v = a.prend("x").unwrap_or(Valeur::Ent(0));
        if let Some(r) = m.speciale(&v, "__int__", Vec::new())? { return Ok(r); }
        let Valeur::Texte(s) = &v else { return if matches!(v, Valeur::Grand(_)) { Ok(v) } else { let x = m.nombre(&v)?; Ok(if x.abs() < 9e18 { Valeur::Ent(x as i64) } else { entier(Entier::lit(&format!("{:.0}", x.abs().trunc()))) }) } };
        let base = a.prend("base").and_then(|v| v.entier()).unwrap_or(10);
        let net = s.trim().replace('_', "");
        let (moins, c) = net.strip_prefix('-').map_or((false, net.strip_prefix('+').unwrap_or(&net)), |c| (true, c));
        let c = match base { 2 => c.trim_start_matches("0b"), 16 => c.trim_start_matches("0x"), 8 => c.trim_start_matches("0o"), _ => c };
        if base == 10 && c.len() > 18 && c.bytes().all(|b| b.is_ascii_digit()) { let n = Entier::lit(c); return Ok(entier(if moins { n.oppose() } else { n })); }
        if !(2..=36).contains(&base) { return m.faute("La base va de 2 à 36."); }
        i64::from_str_radix(c, base as u32).map(|n| Valeur::Ent(if moins { -n } else { n })).or_else(|_| m.faute(format!("« {s} » n'est pas un entier.")))
    },
    "float" => |m, a| { let v = a.prend("x").unwrap_or(Valeur::Ent(0)); if let Some(r) = m.speciale(&v, "__float__", Vec::new())? { return Ok(r); } match &v { Valeur::Texte(s) => s.trim().replace('_', "").parse().map(Valeur::Reel).or_else(|_| m.faute(format!("« {s} » n'est pas un nombre."))), v => match v.nombre() { Some(x) => Ok(Valeur::Reel(x)), None => m.faute(format!("Un nombre est attendu, pas {}.", v.genre())) } } },
    "str" => |m, a| match a.prend("object") { Some(v) => m.ecrit(&v).map(texte), None => Ok(texte("")) },
    "repr" => |m, a| { let v = du(m, a, "obj")?; m.represente(&v).map(texte) },
    "bool" => |m, a| match a.prend("x") { Some(v) => m.verite(&v).map(Valeur::Bool), None => rend(false) },
    "complex" => |m, a| { let v = a.prend("real"); if let Some(Valeur::Texte(s)) = &v { let s = s.replace(' ', ""); let c = s.trim_matches(['(', ')']); let (r, i) = match c.strip_suffix('j') { Some(c) => { let k = c.rfind(['+', '-']).filter(|k| *k > 0).unwrap_or(0); (if k > 0 { c[..k].parse().ok() } else { Some(0.0) }, match &c[k..] { "" | "+" => Some(1.0), "-" => Some(-1.0), c => c.parse().ok() }) } None => (c.parse().ok(), Some(0.0)) }; return match (r, i) { (Some(r), Some(i)) => Ok(Valeur::Complexe(r, i)), _ => m.faute(format!("« {s} » n'est pas un nombre complexe.")) }; } if let Some(Valeur::Complexe(x, y)) = v { return Ok(Valeur::Complexe(x, y)); } let x = match v { Some(v) => m.nombre(&v)?, None => 0.0 }; Ok(Valeur::Complexe(x, m.place_nombre(a, "imag", 0.0)?)) },
    "abs" => |m, a| { let v = du(m, a, "x")?; if let Some(r) = m.speciale(&v, "__abs__", Vec::new())? { return Ok(r); } match &v { Valeur::Ent(k) => Ok(k.checked_abs().map_or_else(|| entier(Entier::from(*k).abs()), Valeur::Ent)), Valeur::Grand(n) => Ok(entier(n.abs())), Valeur::Reel(x) => Ok(Valeur::Reel(x.abs())), Valeur::Bool(b) => Ok(Valeur::Ent(i64::from(*b))), Valeur::Exact(x) if x.0.valeur().is_some_and(|v| v < 0.0) => m.oppose(&v), Valeur::Exact(x) if x.0.valeur().is_some() => Ok(v), _ => numpy::par_nom(m, "abs", v) } },
    "min" => |m, a| extreme(m, a, Ordering::Less), "max" => |m, a| extreme(m, a, Ordering::Greater),
    "sum" => |m, a| {
        let v = du(m, a, "iterable")?;
        let mut s = a.prend("start").unwrap_or(Valeur::Ent(0));
        let i = m.parcours(&v)?;
        // Les réels s'additionnent sans perdre leurs petits morceaux, comme en Python depuis la version 3.12.
        let mut perte = 0.0;
        while let Some(x) = m.suivant(&i)? {
            m.pas(1)?;
            match (&s, &x) {
                (Valeur::Reel(p), Valeur::Reel(_) | Valeur::Ent(_)) => { let (p, q) = (*p, x.nombre().unwrap_or(0.0)); let t = p + q; perte += if p.abs() >= q.abs() { (p - t) + q } else { (q - t) + p }; s = Valeur::Reel(t); }
                (Valeur::Ent(0), Valeur::Reel(y)) => s = Valeur::Reel(*y),
                _ => { if let (Valeur::Reel(p), false) = (&s, perte == 0.0) { s = Valeur::Reel(p + perte); perte = 0.0; } s = m.opere(B::Plus, &s, &x, false)?; }
            }
        }
        Ok(match s { Valeur::Reel(p) if perte.is_finite() => Valeur::Reel(p + perte), s => s })
    },
    "round" => |m, a| { let v = du(m, a, "number")?; let d = a.prend("ndigits"); if let Some(r) = m.speciale(&v, "__round__", d.iter().cloned().collect())? { return Ok(r); } if vide(&d) { return Ok(match v { Valeur::Ent(_) | Valeur::Grand(_) => v, v => Valeur::Ent(m.nombre(&v)?.round_ties_even() as i64) }); } let d = m.entier(&d.unwrap_or(Valeur::Rien))?; if matches!(v, Valeur::Tableau(_)) { return numpy::arrondi(m, &v, d); } let x = m.nombre(&v)?; Ok(match v { Valeur::Ent(_) if d >= 0 => v, Valeur::Ent(_) => { let k = 10f64.powi(-d as i32); Valeur::Ent(((x / k).round_ties_even() * k) as i64) } _ => Valeur::Reel(numpy::arrondi_juste(x, d as i32)) }) },
    "divmod" => |m, a| { let (x, y) = (du(m, a, "x")?, du(m, a, "y")?); Ok(tuple(vec![m.opere(B::Quotient, &x, &y, false)?, m.opere(B::Reste, &x, &y, false)?])) },
    "pow" => |m, a| {
        let (x, y) = (du(m, a, "base")?, du(m, a, "exp")?);
        let Some(z) = a.prend("mod").filter(|z| !matches!(z, Valeur::Rien)) else { return m.opere(B::Puissance, &x, &y, false) };
        let (mut b, mut n, q) = (m.entier(&x)?, m.entier(&y)?, m.entier(&z)?);
        if q == 0 { return m.faute("Division par zéro."); }
        if n < 0 { let (mut r, mut s) = ((q.abs(), b.rem_euclid(q.abs())), (0i64, 1i64)); while r.1 != 0 { let k = r.0 / r.1; r = (r.1, r.0 - k * r.1); s = (s.1, s.0 - k * s.1); } if r.0 != 1 { return m.faute("Cet entier n'a pas d'inverse pour ce module."); } b = s.0; n = -n; }
        let grand = i128::from(q);
        let (mut r, mut p) = (1i128.rem_euclid(grand), i128::from(b).rem_euclid(grand));
        while n > 0 { if n & 1 == 1 { r = (r * p).rem_euclid(grand); } p = (p * p).rem_euclid(grand); n >>= 1; }
        Ok(Valeur::Ent(r as i64))
    },
    "sorted" => |m, a| { let v = du(m, a, "iterable")?; let e = m.elements(&v)?; let (f, r) = (a.nomme("key"), a.nomme("reverse").is_some_and(|v| v.vrai())); Ok(liste(m.trie(e, f, r)?)) },
    "any" => |m, a| { let v = du(m, a, "iterable")?; let i = m.parcours(&v)?; while let Some(v) = m.suivant(&i)? { m.pas(1)?; if m.verite(&v)? { return rend(true); } } rend(false) },
    "all" => |m, a| { let v = du(m, a, "iterable")?; let i = m.parcours(&v)?; while let Some(v) = m.suivant(&i)? { m.pas(1)?; if !m.verite(&v)? { return rend(false); } } rend(true) },
    "print" => |m, a| { let sep = match a.nomme("sep") { Some(v) if !matches!(v, Valeur::Rien) => m.chaine(&v)?, _ => " ".into() }; let l = std::mem::take(&mut a.p).iter().map(|v| m.ecrit(v)).collect::<Res<Vec<_>>>()?; let fin = match a.nomme("end") { Some(Valeur::Texte(f)) => f, _ => "".into() }; a.n.clear(); m.imprime(&(l.join(&sep) + fin.trim_end_matches('\n'))); Ok(Valeur::Rien) },
    "isinstance" => |m, a| { let (v, c) = (du(m, a, "obj")?, du(m, a, "class_or_tuple")?); m.est_de(&v, &c).map(Valeur::Bool) },
    "issubclass" => |m, a| { let (v, c) = (du(m, a, "cls")?, du(m, a, "class_or_tuple")?); let l = if let Valeur::Tuple(l) = &c { (**l).clone() } else { vec![c] }; rend(l.iter().any(|c| match (&v, c) { (Valeur::Classe(x), Valeur::Classe(y)) => x.descend(y), (Valeur::Classe(x), Valeur::Interne(y)) => x.descend_de(y), (x, y) => x.meme(y) })) },
    "callable" => |m, a| { let v = du(m, a, "obj")?; rend(matches!(v, Valeur::Fonction(_) | Valeur::Interne(_) | Valeur::Native(_) | Valeur::Methode(_) | Valeur::Liee(_) | Valeur::Classe(_) | Valeur::Allure(_)) || m.a_methode(&v, "__call__")) },
    "type" => |m, a| {
        let v = du(m, a, "object")?;
        // « type(nom, parents, champs) » fabrique une classe.
        let (Valeur::Texte(n), Some(p), Some(Valeur::Dict(d))) = (&v, a.prend("bases"), a.prend("dict")) else { return Ok(m.type_de(&v)) };
        let l = d.borrow().paires().into_iter().map(|(k, v)| Ok((m.chaine(&k)?, v))).collect::<Res<Vec<_>>>()?;
        let p = m.elements(&p)?;
        m.classe(&Rc::new(super::compile::Code { nom: n.clone(), ..Default::default() }), p, super::valeurs::Champs::from(l))
    },
    "__absente" => |m, a| { let v = du(m, a, "name")?; m.faute(format!("La bibliothèque « {} » n'est pas disponible dans une scène.", v.montre())) },
    "hasattr" => |m, a| { let (v, n) = (du(m, a, "obj")?, du(m, a, "name")?); let n = m.chaine(&n)?; match m.attribut(&v, &n) { Ok(Valeur::Methode(_)) if let Valeur::Objet(i) = v => rend(m.sait_faire(i, &n)), Ok(_) => rend(true), Err(e) if m.sans_attribut(&e) => rend(false), Err(e) => Err(e) } },
    "getattr" => |m, a| { let (v, n) = (du(m, a, "obj")?, du(m, a, "name")?); let (n, d) = (m.chaine(&n)?, a.prend("default")); match m.attribut(&v, &n) { Ok(v) => Ok(v), Err(e) => match d { Some(d) if m.sans_attribut(&e) => Ok(d), _ => Err(e) } } },
    "setattr" => |m, a| { let (v, n, x) = (du(m, a, "obj")?, du(m, a, "name")?, du(m, a, "value")?); let n = m.chaine(&n)?; m.pose_attribut(&v, &n, x)?; Ok(Valeur::Rien) },
    "delattr" => |m, a| { let (v, n) = (du(m, a, "obj")?, du(m, a, "name")?); let n = m.chaine(&n)?; m.efface_attribut(&v, &n)?; Ok(Valeur::Rien) },
    "vars" => |m, a| { let v = du(m, a, "object")?; m.attribut(&v, &"__dict__".into()) },
    "format" => |m, a| { let v = du(m, a, "value")?; let f = match a.prend("format_spec") { Some(f) => m.chaine(&f)?, None => "".into() }; m.mis_en_forme(&v, &f).map(texte) },
    "bin" => |m, a| { let v = du(m, a, "x")?; m.entier(&v)?; super::textes::formate(&v, "#b").map(texte).or_else(|e| m.faute(e)) },
    "hex" => |m, a| { let v = du(m, a, "x")?; m.entier(&v)?; super::textes::formate(&v, "#x").map(texte).or_else(|e| m.faute(e)) },
    "oct" => |m, a| { let v = du(m, a, "x")?; m.entier(&v)?; super::textes::formate(&v, "#o").map(texte).or_else(|e| m.faute(e)) },
    "chr" => |m, a| { let v = du(m, a, "i")?; match u32::try_from(m.entier(&v)?).ok().and_then(char::from_u32) { Some(c) => Ok(texte(c.to_string())), None => m.faute("Ce nombre n'est pas le code d'une lettre.") } },
    "ord" => |m, a| { let v = du(m, a, "c")?; let s = m.chaine(&v)?; let mut c = s.chars(); match (c.next(), c.next()) { (Some(c), None) => Ok(Valeur::Ent(i64::from(u32::from(c)))), _ => m.faute("ord attend une seule lettre.") } },
    "hash" => |m, a| { let v = du(m, a, "object")?; if let Some(r) = m.speciale(&v, "__hash__", Vec::new())? { return Ok(r); } if !v.est_cle() { return m.cle_refusee(&v); } Ok(Valeur::Ent(v.entier().unwrap_or((v.empreinte() >> 2) as i64))) },
    "id" => |m, a| { let v = du(m, a, "object")?; Ok(Valeur::Ent(match &v { Valeur::Objet(i) => *i as i64, Valeur::Liste(l) => Rc::as_ptr(l) as usize as i64, Valeur::Instance(l) => Rc::as_ptr(l) as usize as i64, v => (v.empreinte() >> 2) as i64 })) },
    "slice" => |m, a| { let l = std::mem::take(&mut a.p).iter().map(|v| if let Valeur::Rien = v { Ok(None) } else { m.entier(v).map(Some) }).collect::<Res<Vec<_>>>()?; Ok(Valeur::Tranche(Rc::new(match l[..] { [y] => [None, y, None], [x, y] => [x, y, None], [x, y, z] => [x, y, z], _ => return m.faute("slice attend un à trois entiers.") }))) },
    "object" => |m, _| { let c = Rc::new(Classe { nom: "object".into(), lignee: Vec::new(), moteur: Vec::new(), valeurs: RefCell::default(), donnees: RefCell::new(None), annonces: Vec::new(), epoque: Cell::new(0) }); let _ = m; Ok(Valeur::Instance(Instance::new(c, Champs::default()))) },
    "property" => |m, a| { let f = du(m, a, "fget")?; Ok(Valeur::Descripteur(Rc::new(Descripteur::Propriete { lit: f, pose: a.prend("fset").filter(|v| !matches!(v, Valeur::Rien)), garde: false }))) },
    "classmethod" => |m, a| { let f = du(m, a, "function")?; Ok(Valeur::Descripteur(Rc::new(Descripteur::DeClasse(f)))) },
    "staticmethod" => |m, a| { let f = du(m, a, "function")?; Ok(Valeur::Descripteur(Rc::new(Descripteur::Statique(f)))) },
    "TypeVar" => |_, a| { *a = Args::default(); Ok(Valeur::Rien) },
    "input" => |m, _| m.faute("Une scène ne pose pas de question : écrivez la valeur dans le fichier."),
    "open" => |m, _| m.faute("Une scène n'a accès à aucun fichier."),
    "eval" => |m, a| { let v = du(m, a, "source")?; let s = m.chaine(&v)?; m.evalue_texte(&s) },
];

static ITERTOOLS: &[Native] = natives![
    "product" => |m, a| {
        let fois = a.nomme("repeat").and_then(|v| v.entier()).unwrap_or(1).clamp(0, 30) as usize;
        let l = std::mem::take(&mut a.p).iter().map(|v| m.elements(v)).collect::<Res<Vec<_>>>()?;
        let s: Vec<&Vec<Valeur>> = (0..fois).flat_map(|_| l.iter()).collect();
        let n = s.iter().try_fold(1usize, |n, e| n.checked_mul(e.len()).filter(|n| *n <= SUITE_MAX));
        let Some(n) = n else { return m.faute("Trop de combinaisons.") };
        m.pas((n * s.len()) as u64)?;
        Ok(suite((0..n).map(|k| { let mut k = k; let mut r = vec![Valeur::Rien; s.len()]; for (x, e) in r.iter_mut().zip(&s).rev() { *x = e[k % e.len()].clone(); k /= e.len(); } tuple(r) }).collect()))
    },
    "combinations" => |m, a| choix(m, a, 0), "combinations_with_replacement" => |m, a| choix(m, a, 1), "permutations" => |m, a| choix(m, a, 2),
    "chain" => |m, a| { let l = m.parcours(&tuple(std::mem::take(&mut a.p)))?; Ok(iter(Iter::Chaine(l, None))) },
    "chain.from_iterable" => |m, a| { let v = du(m, a, "iterable")?; Ok(iter(Iter::Chaine(m.parcours(&v)?, None))) },
    "cycle" => |m, a| { let v = du(m, a, "iterable")?; Ok(iter(Iter::Cycle(Some(m.parcours(&v)?), Vec::new(), 0))) },
    "count" => |_, a| Ok(iter(Iter::Compte(a.prend("start").unwrap_or(Valeur::Ent(0)), a.prend("step").unwrap_or(Valeur::Ent(1))))),
    "repeat" => |m, a| { let v = du(m, a, "object")?; let n = match a.prend("times") { Some(n) => Some(usize::try_from(m.entier(&n)?).unwrap_or(0)), None => None }; Ok(iter(Iter::Repete(v, n))) },
    "accumulate" => |m, a| { let v = du(m, a, "iterable")?; let f = a.prend("func").filter(|v| !matches!(v, Valeur::Rien)); let j = m.parcours(&v)?; Ok(match a.nomme("initial") { Some(x) => { let mut l = vec![x]; l.extend(m.elements(&Valeur::Iter(j))?); iter(Iter::Accumule(m.parcours(&liste(l))?, f, None)) } None => iter(Iter::Accumule(j, f, None)) }) },
    "islice" => |m, a| { let v = du(m, a, "iterable")?; let l = std::mem::take(&mut a.p).iter().map(|v| if let Valeur::Rien = v { Ok(None) } else { m.compte(v, usize::MAX >> 1).map(Some) }).collect::<Res<Vec<_>>>()?; let (x, y, z) = match l[..] { [y] => (None, y, None), [x, y] => (x, y, None), [x, y, z] => (x, y, z), _ => return m.faute("islice attend une suite et une à trois bornes.") }; Ok(iter(Iter::Tranche(m.parcours(&v)?, x.unwrap_or(0), y, z.unwrap_or(1).max(1), 0))) },
    "takewhile" => |m, a| { let (f, v) = (du(m, a, "predicate")?, du(m, a, "iterable")?); Ok(iter(Iter::TantQue(f, m.parcours(&v)?))) },
    "dropwhile" => |m, a| { let (f, v) = (du(m, a, "predicate")?, du(m, a, "iterable")?); Ok(iter(Iter::Des(f, m.parcours(&v)?, false))) },
    "filterfalse" => |m, a| { let (f, v) = (du(m, a, "predicate")?, du(m, a, "iterable")?); Ok(iter(Iter::Filtre(f, m.parcours(&v)?, false))) },
    "starmap" => |m, a| { let (f, v) = (du(m, a, "function")?, du(m, a, "iterable")?); let mut r = Vec::new(); for x in m.elements(&v)? { let l = m.elements(&x)?; r.push(m.rappelle(&f, l)?); } Ok(suite(r)) },
    "zip_longest" => |m, a| { let d = a.nomme("fillvalue").unwrap_or(Valeur::Rien); let l = std::mem::take(&mut a.p).iter().map(|v| m.elements(v)).collect::<Res<Vec<_>>>()?; let n = l.iter().map(Vec::len).max().unwrap_or(0); Ok(suite((0..n).map(|i| tuple(l.iter().map(|e| e.get(i).cloned().unwrap_or_else(|| d.clone())).collect())).collect())) },
    "pairwise" => |m, a| { let v = du(m, a, "iterable")?; Ok(suite(m.elements(&v)?.windows(2).map(|w| tuple(w.to_vec())).collect())) },
    "batched" => |m, a| { let (v, n) = (du(m, a, "iterable")?, du(m, a, "n")?); let n = m.compte(&n, SUITE_MAX)?.max(1); Ok(suite(m.elements(&v)?.chunks(n).map(|w| tuple(w.to_vec())).collect())) },
    "groupby" => |m, a| { let v = du(m, a, "iterable")?; let f = a.prend("key").filter(|v| !matches!(v, Valeur::Rien)); let mut r: Vec<(Valeur, Vec<Valeur>)> = Vec::new(); for x in m.elements(&v)? { let k = match &f { Some(f) => m.rappelle(f, vec![x.clone()])?, None => x.clone() }; match r.last_mut() { Some((c, l)) if c.egal(&k) => l.push(x), _ => r.push((k, vec![x])) } } Ok(suite(r.into_iter().map(|(k, l)| tuple(vec![k, suite(l)])).collect())) },
    "tee" => |m, a| { let v = du(m, a, "iterable")?; let n = a.prend("n").and_then(|v| v.entier()).unwrap_or(2).clamp(0, 100); let l = Rc::new(m.elements(&v)?); Ok(tuple((0..n).map(|_| iter(Iter::Valeurs(l.clone(), 0))).collect())) },
    "compress" => |m, a| { let (v, s) = (du(m, a, "data")?, du(m, a, "selectors")?); let (l, s) = (m.elements(&v)?, m.elements(&s)?); Ok(suite(l.into_iter().zip(s).filter(|x| x.1.vrai()).map(|x| x.0).collect())) },
];

static FUNCTOOLS: &[Native] = natives![
    "reduce" => |m, a| { let (f, v) = (du(m, a, "function")?, du(m, a, "iterable")?); let mut r = a.prend("initial"); let i = m.parcours(&v)?; while let Some(x) = m.suivant(&i)? { r = Some(match r { Some(r) => m.rappelle(&f, vec![r, x])?, None => x }); } match r { Some(r) => Ok(r), None => m.faute("Cette liste est vide.") } },
    "partial" => |m, a| {
        let f = du(m, a, "func")?;
        // Un « partial » de « partial » ne fait qu'une fonction, comme en Python.
        if let Valeur::Liee(l) = &f && !matches!(l.0, Valeur::Native(_)) { let mut p = l.1.clone(); p.append(&mut a.p); let mut n = l.2.clone(); for (k, v) in std::mem::take(&mut a.n) { match n.iter_mut().find(|x| x.0 == k) { Some(x) => x.1 = v, None => n.push((k, v)) } } return Ok(Valeur::Liee(Rc::new((l.0.clone(), p, n)))); }
        Ok(Valeur::Liee(Rc::new((f, std::mem::take(&mut a.p), std::mem::take(&mut a.n))))) },
    "lru_cache" => memoire, "cache" => memoire,
    "cached_property" => |m, a| { let f = du(m, a, "func")?; Ok(Valeur::Descripteur(Rc::new(Descripteur::Propriete { lit: f, pose: None, garde: true }))) },
    "wraps" => |m, a| { let f = du(m, a, "wrapped")?; *a = Args::default(); Ok(Valeur::Liee(Rc::new((native("wraps.pose"), vec![f], Vec::new())))) },
    "wraps.pose" => |m, a| { let (f, g) = (du(m, a, "wrapped")?, du(m, a, "wrapper")?); if let (Valeur::Fonction(f), Valeur::Fonction(g)) = (&f, &g) { let mut l = g.attributs.borrow_mut(); l.pose("__name__".into(), texte(&f.code.nom)); if let Some(s) = &f.code.doc { l.pose("__doc__".into(), Valeur::Texte(s.clone())); } } Ok(g) },
    "total_ordering" => |m, a| du(m, a, "cls"),
    "cmp_to_key" => |m, a| { let f = du(m, a, "mycmp")?; Ok(Valeur::Liee(Rc::new((native("cmp_to_key.cle"), vec![f], Vec::new())))) },
    "cmp_to_key.cle" => |m, a| { let (f, v) = (du(m, a, "f")?, du(m, a, "v")?); let c = Rc::new(Classe { nom: "K".into(), lignee: Vec::new(), moteur: Vec::new(), valeurs: RefCell::new(Champs::from(vec![("__lt__".into(), Valeur::Descripteur(Rc::new(Descripteur::Statique(Valeur::Liee(Rc::new((native("cmp_to_key.avant"), vec![f, v.clone()], Vec::new())))))))])), donnees: RefCell::new(None), annonces: Vec::new(), epoque: Cell::new(0) }); Ok(Valeur::Instance(Instance::new(c, Champs::from(vec![("v".into(), v)])))) },
    "cmp_to_key.avant" => |m, a| { let (f, v, w) = (du(m, a, "f")?, du(m, a, "v")?, du(m, a, "w")?); let w = if let Valeur::Instance(i) = &w { i.lit("v").unwrap_or(Valeur::Rien) } else { w }; let r = m.rappelle(&f, vec![v, w])?; rend(m.nombre(&r)? < 0.0) },
];

static COLLECTIONS: &[Native] = natives![
    "defaultdict" => |m, a| { let f = a.prend("default_factory").unwrap_or(Valeur::Rien); let mut t = paires(m, a.prend("iterable"))?; for (k, v) in std::mem::take(&mut a.n) { t.pose(Valeur::Texte(k), v); } Ok(Valeur::Dict(if let Valeur::Rien = f { Dico::new(t) } else { Dico::avec_defaut(t, f) })) },
    "Counter" => |m, a| { let d = Dico::avec_defaut(Table::default(), Valeur::Interne("Counter".into())); if let Some(v) = a.prend("iterable") { compte_dans(m, &d, &v, 1)?; } for (k, v) in std::mem::take(&mut a.n) { d.borrow_mut().pose(Valeur::Texte(k), v); } Ok(Valeur::Dict(d)) },
    "OrderedDict" => |m, a| { let mut t = paires(m, a.prend("iterable"))?; for (k, v) in std::mem::take(&mut a.n) { t.pose(Valeur::Texte(k), v); } Ok(Valeur::Dict(Dico::new(t))) },
    "deque" => |m, a| { let mut l = match a.prend("iterable") { Some(v) => m.elements(&v)?, None => Vec::new() }; let max = match a.prend("maxlen") { Some(v) if !matches!(v, Valeur::Rien) => m.compte(&v, SUITE_MAX)?, _ => usize::MAX }; if l.len() > max { l.drain(..l.len() - max); } Ok(Valeur::Liste(Liste::file(l, max))) },
    "namedtuple" => |m, a| {
        let (nom, l) = (du(m, a, "typename")?, du(m, a, "field_names")?);
        let l: Vec<Rc<str>> = if let Valeur::Texte(s) = &l { s.split([' ', ',']).filter(|x| !x.is_empty()).map(Rc::from).collect() } else { m.elements(&l)?.iter().map(|v| m.chaine(v)).collect::<Res<_>>()? };
        let d = match a.nomme("defaults") { Some(v) => m.elements(&v)?, None => Vec::new() };
        let vides = l.len().saturating_sub(d.len());
        let champs = l.into_iter().enumerate().map(|(k, nom)| Champ { nom, defaut: k.checked_sub(vides).and_then(|k| d.get(k).cloned()), fabrique: None, demande: true, compare: true }).collect();
        Ok(Valeur::Classe(Rc::new(Classe { nom: m.chaine(&nom)?, lignee: Vec::new(), moteur: vec!["NamedTuple".into()], valeurs: RefCell::default(), donnees: RefCell::new(Some(Rc::new(Donnees { champs, gele: true, ordre: true, nuplet: true }))), annonces: Vec::new(), epoque: Cell::new(0) })))
    },
];

static DATACLASSES: &[Native] = natives![
    "dataclass" => |m, a| {
        let l = |a: &mut Args, n: &str| a.nomme(n).is_some_and(|v| v.vrai());
        if a.p.is_empty() { return Ok(Valeur::Liee(Rc::new((native("dataclass"), Vec::new(), std::mem::take(&mut a.n))))); }
        let v = a.p.remove(0);
        let Valeur::Classe(c) = &v else { return m.faute("@dataclass se place devant une classe.") };
        let (gele, ordre) = (l(a, "frozen"), l(a, "order"));
        a.n.clear();
        pose_champs(m, c, gele, ordre, false)?;
        Ok(v)
    },
    "field" => |_, a| { let (d, f) = (a.nomme("default"), a.nomme("default_factory")); let init = a.nomme("init").unwrap_or(Valeur::Bool(true)); let compare = a.nomme("compare").unwrap_or(Valeur::Bool(true)); a.n.clear(); Ok(Valeur::Liee(Rc::new((native("field"), vec![d.unwrap_or(Valeur::Absent), f.unwrap_or(Valeur::Absent), init, compare], Vec::new())))) },
    "asdict" => |m, a| { let v = du(m, a, "obj")?; en_dict(m, &v) },
    "astuple" => |m, a| { let v = du(m, a, "obj")?; let Valeur::Instance(i) = &v else { return m.faute("Un objet de @dataclass est attendu.") }; let d = i.classe.donnees(); Ok(tuple(d.iter().flat_map(|d| d.champs.iter()).filter_map(|c| i.lit(&c.nom)).collect())) },
    "replace" => |m, a| { let v = du(m, a, "obj")?; remplace(m, &v, a) },
    "fields" => |m, a| { let v = du(m, a, "class_or_instance")?; let d = match &v { Valeur::Instance(i) => i.classe.donnees(), Valeur::Classe(c) => c.donnees(), _ => None }; let Some(d) = d else { return m.faute("Une classe de @dataclass est attendue.") }; Ok(tuple(d.champs.iter().map(|c| texte(&c.nom)).collect())) },
];

fn deux(m: &mut Machine, a: &mut Args, b: B) -> Res<Valeur> { let (x, y) = (du(m, a, "a")?, du(m, a, "b")?); m.opere(b, &x, &y, false) }
fn compare(m: &mut Machine, a: &mut Args, c: super::compile::C) -> Res<Valeur> { let (x, y) = (du(m, a, "a")?, du(m, a, "b")?); m.compare(c, &x, &y) }
static OPERATOR: &[Native] = natives![
    "add" => |m, a| deux(m, a, B::Plus), "sub" => |m, a| deux(m, a, B::Moins), "mul" => |m, a| deux(m, a, B::Fois), "truediv" => |m, a| deux(m, a, B::Sur), "floordiv" => |m, a| deux(m, a, B::Quotient), "mod" => |m, a| deux(m, a, B::Reste), "pow" => |m, a| deux(m, a, B::Puissance), "matmul" => |m, a| deux(m, a, B::Matrice),
    "and_" => |m, a| deux(m, a, B::Et), "or_" => |m, a| deux(m, a, B::Ou), "xor" => |m, a| deux(m, a, B::Xou),
    "lt" => |m, a| compare(m, a, super::compile::C::Inf), "le" => |m, a| compare(m, a, super::compile::C::InfEgal), "gt" => |m, a| compare(m, a, super::compile::C::Sup), "ge" => |m, a| compare(m, a, super::compile::C::SupEgal), "eq" => |m, a| compare(m, a, super::compile::C::Egal), "ne" => |m, a| compare(m, a, super::compile::C::Different),
    "neg" => |m, a| { let v = du(m, a, "a")?; m.oppose(&v) },
    "not_" => |m, a| { let v = du(m, a, "a")?; let b = m.verite(&v)?; rend(!b) },
    "itemgetter" => |_, a| Ok(Valeur::Liee(Rc::new((native("itemgetter.prend"), vec![tuple(std::mem::take(&mut a.p))], Vec::new())))),
    "itemgetter.prend" => |m, a| { let (k, v) = (du(m, a, "k")?, du(m, a, "v")?); let mut l = Vec::new(); for k in m.elements(&k)? { l.push(m.indice(&v, &k)?); } Ok(if l.len() == 1 { l.remove(0) } else { tuple(l) }) },
    "attrgetter" => |_, a| Ok(Valeur::Liee(Rc::new((native("attrgetter.prend"), vec![tuple(std::mem::take(&mut a.p))], Vec::new())))),
    "attrgetter.prend" => |m, a| { let (k, v) = (du(m, a, "k")?, du(m, a, "v")?); let mut l = Vec::new(); for k in m.elements(&k)? { let mut x = v.clone(); for n in m.chaine(&k)?.split('.') { x = m.attribut(&x, &n.into())?; } l.push(x); } Ok(if l.len() == 1 { l.remove(0) } else { tuple(l) }) },
    "methodcaller" => |m, a| { let n = du(m, a, "name")?; Ok(Valeur::Liee(Rc::new((native("methodcaller.appelle"), vec![n, tuple(std::mem::take(&mut a.p))], Vec::new())))) },
    "methodcaller.appelle" => |m, a| { let (n, l, v) = (du(m, a, "n")?, du(m, a, "l")?, du(m, a, "v")?); let n = m.chaine(&n)?; let l = m.elements(&l)?; let f = m.attribut(&v, &n)?; m.rappelle(&f, l) },
];

static DIVERS: &[Native] = natives![
    "abstractmethod" => |m, a| { let f = du(m, a, "funcobj")?; if let Valeur::Fonction(g) = &f { g.attributs.borrow_mut().pose("__isabstractmethod__".into(), Valeur::Bool(true)); } Ok(f) }, "contextmanager" => |m, a| du(m, a, "func"), "auto" => |_, _| Ok(Valeur::Interne("auto".into())), "unique" => |m, a| du(m, a, "enumeration"),
    "copy" => |m, a| { let v = du(m, a, "x")?; copie(m, &v, false) }, "deepcopy" => |m, a| { let v = du(m, a, "x")?; copie(m, &v, true) },
    "nullcontext" => |_, a| { *a = Args::default(); Ok(Valeur::Module("contextlib")) },
    "time" => |m, _| Ok(Valeur::Reel(m.temps)), "perf_counter" => |m, _| Ok(Valeur::Reel(m.temps)), "monotonic" => |m, _| Ok(Valeur::Reel(m.temps)), "sleep" => |_, a| { *a = Args::default(); Ok(Valeur::Rien) },
    "setrecursionlimit" => |_, a| { *a = Args::default(); Ok(Valeur::Rien) },
    "heappush" => |m, a| { let (l, v) = (du(m, a, "heap")?, du(m, a, "item")?); m.monte_tas(&l, v)?; Ok(Valeur::Rien) },
    "heappop" => |m, a| { let l = du(m, a, "heap")?; m.descend_tas(&l) },
    "heapify" => |m, a| { let l = du(m, a, "x")?; let e = m.elements(&l)?; let e = m.trie(e, None, false)?; if let Valeur::Liste(l) = &l { *l.borrow_mut() = e; } Ok(Valeur::Rien) },
    "nsmallest" => |m, a| plus_grands(m, a, false), "nlargest" => |m, a| plus_grands(m, a, true),
    "bisect" => |m, a| range_dans(m, a, true).map(|x| Valeur::Ent(x.0 as i64)), "bisect_right" => |m, a| range_dans(m, a, true).map(|x| Valeur::Ent(x.0 as i64)), "bisect_left" => |m, a| range_dans(m, a, false).map(|x| Valeur::Ent(x.0 as i64)),
    "insort" => |m, a| { let (k, l, v) = range_dans(m, a, true)?; if let Valeur::Liste(l) = &l { l.borrow_mut().insert(k, v); } Ok(Valeur::Rien) },
    "hsv_to_rgb" => |m, a| { let (h, s, v) = (m.place_nombre(a, "h", 0.0)?, m.place_nombre(a, "s", 0.0)?, m.place_nombre(a, "v", 0.0)?); let f = |n: f64| { let k = (n + h * 6.0).rem_euclid(6.0); Valeur::Reel(v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)) }; Ok(tuple(vec![f(5.0), f(3.0), f(1.0)])) },
    "hls_to_rgb" => |m, a| { let (h, l, s) = (m.place_nombre(a, "h", 0.0)?, m.place_nombre(a, "l", 0.0)?, m.place_nombre(a, "s", 0.0)?); let f = |n: f64| { let k = (n + h * 12.0).rem_euclid(12.0); Valeur::Reel(l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)) }; Ok(tuple(vec![f(0.0), f(8.0), f(4.0)])) },
    "rgb_to_hsv" => |m, a| { let (r, g, b) = (m.place_nombre(a, "r", 0.0)?, m.place_nombre(a, "g", 0.0)?, m.place_nombre(a, "b", 0.0)?); let (h, l) = (r.max(g).max(b), r.min(g).min(b)); let d = h - l; let t = if d == 0.0 { 0.0 } else if h == r { ((g - b) / d).rem_euclid(6.0) } else if h == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 }; Ok(tuple(vec![Valeur::Reel(t / 6.0), Valeur::Reel(if h == 0.0 { 0.0 } else { d / h }), Valeur::Reel(h)])) },
];

const MODULES: &[&str] = &["manim", "manimlib", "np", "np.linalg", "np.random", "np.fft", "np.testing", "np.typing", "math", "cmath", "random", "itertools", "functools", "collections", "dataclasses", "enum", "abc", "copy", "operator", "string", "statistics", "time", "sys", "colour", "colorsys", "contextlib", "heapq", "bisect", "fractions", "sympy", "scipy", "rate_functions", "config", "typing", "warnings", "logger"];
fn dans(l: &'static [Native], n: &str) -> Option<Valeur> { l.iter().find(|x| x.nom == n).map(Valeur::Native) }
/// Fonction intégrée de ce nom ; il doit exister.
pub fn native(n: &str) -> Valeur { [BASE, FUNCTOOLS, DATACLASSES, OPERATOR, ITERTOOLS].iter().find_map(|l| dans(l, n)).unwrap_or(Valeur::Rien) }
/// Noms de chaque bibliothèque, pour la référence du guide.
pub fn listes() -> Vec<(&'static str, Vec<&'static str>)> {
    let mut r: Vec<_> = [("Fonctions de Python", BASE), ("`itertools`", ITERTOOLS), ("`functools`", FUNCTOOLS), ("`collections`", COLLECTIONS), ("`dataclasses`", DATACLASSES), ("`operator`", OPERATOR), ("`copy`, `heapq`, `bisect`, `contextlib`, `colorsys`, `enum`, `time`", DIVERS)].map(|(n, l)| (n, l.iter().map(|n| n.nom).collect())).into();
    r.splice(1..1, numpy::listes());
    r.push(("`textwrap`", vec!["wrap", "fill", "shorten", "dedent", "indent"]));
    r.push(("`datetime`", vec!["timedelta", "date"]));
    r
}
/// Noms connus sans rien importer.
pub fn cherche(n: &str) -> Option<Valeur> {
    if let Some(v) = dans(BASE, n) { return Some(v); }
    let n = if n == "numpy" { "np" } else { n };
    if !n.contains('.') && let Some(m) = MODULES.iter().find(|m| **m == n) { return Some(Valeur::Module(m)); }
    matches!(n, "NotImplemented" | "Ellipsis" | "ABC" | "Protocol" | "Generic" | "NamedTuple").then(|| Valeur::Interne(n.into()))
}
/// Ce que contient une bibliothèque.
pub fn module(m: &'static str, n: &str) -> Option<Valeur> {
    match m {
        "np.typing" => module("typing", n),
        "np" | "np.linalg" | "np.random" | "np.fft" | "np.testing" | "math" | "cmath" | "random" | "statistics" => numpy::module(m, n),
        "sympy" | "scipy" => crate::objets::exact::module(m, n),
        "itertools" => dans(ITERTOOLS, n).filter(|_| !n.contains('.')),
        "functools" => dans(FUNCTOOLS, n).filter(|_| !n.contains('.')),
        "collections" => dans(COLLECTIONS, n).or_else(|| (n == "abc").then_some(Valeur::Module("typing"))),
        "dataclasses" => dans(DATACLASSES, n),
        "operator" => dans(OPERATOR, n).filter(|_| !n.contains('.')),
        "enum" => if matches!(n, "Enum" | "IntEnum" | "Flag" | "IntFlag" | "StrEnum") { Some(Valeur::Interne(n.into())) } else { dans(DIVERS, n) },
        "abc" => if n == "ABC" { Some(Valeur::Interne("ABC".into())) } else { dans(DIVERS, n) },
        "copy" | "time" | "contextlib" | "heapq" | "bisect" | "colorsys" => dans(DIVERS, n),
        "sys" => match n { "maxsize" => Some(Valeur::Ent(i64::MAX)), _ => dans(DIVERS, n) },
        "string" => Some(texte(match n { "ascii_lowercase" => "abcdefghijklmnopqrstuvwxyz", "ascii_uppercase" => "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "ascii_letters" => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ", "digits" => "0123456789", "hexdigits" => "0123456789abcdefABCDEF", "punctuation" => "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~", "whitespace" => " \t\n\r", _ => return None })),
        "colour" => (n == "Color").then(|| Valeur::Interne("ManimColor".into())),
        "fractions" => if n == "Fraction" { crate::objets::exact::module("sympy", "Rational") } else { None },
        "typing" => match n { "TYPE_CHECKING" => Some(Valeur::Bool(false)), "Text" | "AnyStr" => Some(native("str")), "Tuple" | "List" | "Dict" | "Set" => Some(native(&n.to_lowercase())), _ => dans(TYPAGE, n).or_else(|| cherche(n)).or_else(|| Some(Valeur::Interne(n.into()))) },
        "warnings" | "logger" => Some(Valeur::Native(&MUET)),
        _ => None,
    }
}
/// Les annotations ne servent à rien ici : ces fonctions rendent ce qu'on leur donne.
static TYPAGE: &[Native] = natives![
    "cast" => |m, a| { du(m, a, "typ")?; du(m, a, "val") }, "TypeVar" => |_, a| { *a = Args::default(); Ok(Valeur::Interne("Any".into())) }, "ParamSpec" => |_, a| { *a = Args::default(); Ok(Valeur::Interne("Any".into())) },
    "NewType" => |m, a| { du(m, a, "name")?; du(m, a, "tp") }, "overload" => |m, a| du(m, a, "func"), "final" => |m, a| du(m, a, "f"), "override" => |m, a| du(m, a, "method"), "runtime_checkable" => |m, a| du(m, a, "cls"),
];
static MUET: Native = Native { nom: "muet", f: |_, a| { *a = Args::default(); Ok(Valeur::Rien) }, reelle: None };

/* ---------- aides ---------- */
fn en_ensemble(m: &mut Machine, a: &mut Args) -> Res<Valeur> { let l = match a.prend("iterable") { Some(v) => m.elements(&v)?, None => Vec::new() }; let d = Dico::new(Table::default()); for k in l { let k = m.cle(k, &d)?; d.t.borrow_mut().pose(k, Valeur::Rien); } Ok(Valeur::Ensemble(d)) }
fn paires(m: &mut Machine, v: Option<Valeur>) -> Res<Table> {
    let mut t = Table::default();
    match v {
        None | Some(Valeur::Rien) => {}
        Some(Valeur::Dict(d)) => t = d.borrow().clone(),
        Some(v) => for x in m.elements(&v)? { let p = m.elements(&x)?; if p.len() != 2 { return m.faute("dict attend des couples."); } if !p[0].est_cle() { return m.cle_refusee(&p[0]); } t.pose(p[0].clone(), p[1].clone()); },
    }
    Ok(t)
}
fn extreme(m: &mut Machine, a: &mut Args, sens: Ordering) -> Res<Valeur> {
    let l = if a.p.len() == 1 { let v = a.p.remove(0); m.elements(&v)? } else { std::mem::take(&mut a.p) };
    let (cle, defaut) = (a.nomme("key").filter(|v| !matches!(v, Valeur::Rien)), a.nomme("default"));
    m.pas(l.len() as u64)?;
    let mut r: Option<(Valeur, Valeur)> = None;
    for v in l { let k = match &cle { Some(f) => m.rappelle(f, vec![v.clone()])?, None => v.clone() }; let mieux = match &r { Some((x, _)) => m.ordre(&k, x)? == Some(sens), None => true }; if mieux { r = Some((k, v)); } }
    match r.map(|x| x.1).or(defaut) { Some(v) => Ok(v), None => m.faute("Cette liste est vide.") }
}
fn choix(m: &mut Machine, a: &mut Args, genre: u8) -> Res<Valeur> {
    let v = du(m, a, "iterable")?;
    let e = m.elements(&v)?;
    let k = match a.prend("r") { Some(v) if !matches!(v, Valeur::Rien) => m.compte(&v, 64)?, _ => e.len() };
    let (mut r, mut p) = (Vec::new(), Vec::with_capacity(k));
    fn va(e: &[Valeur], k: usize, genre: u8, p: &mut Vec<usize>, r: &mut Vec<Valeur>) -> bool {
        if p.len() == k { r.push(tuple(p.iter().map(|i| e[*i].clone()).collect())); return r.len() <= SUITE_MAX; }
        let d = if genre == 2 { 0 } else { p.last().map_or(0, |x| x + usize::from(genre == 0)) };
        for i in d..e.len() { if genre == 2 && p.contains(&i) { continue; } p.push(i); let b = va(e, k, genre, p, r); p.pop(); if !b { return false; } }
        true
    }
    if !va(&e, k, genre, &mut p, &mut r) { return m.faute("Trop de combinaisons."); }
    m.pas(r.len() as u64)?;
    Ok(suite(r))
}
fn memoire(m: &mut Machine, a: &mut Args) -> Res<Valeur> {
    a.nomme("typed");
    a.nomme("maxsize");
    match a.p.first() { Some(f) if !matches!(f, Valeur::Ent(_) | Valeur::Rien) => { let f = f.clone(); a.p.clear(); let _ = m; Ok(Valeur::Methode(Rc::new((tuple(vec![f, Machine::memoire()]), "__retient__".into())))) } _ => { a.p.clear(); Ok(native("cache")) } }
}
fn compte_dans(m: &mut Machine, d: &Rc<Dico>, v: &Valeur, signe: i64) -> Res<()> {
    let l = if let Valeur::Dict(e) = v { e.borrow().paires() } else { m.elements(v)?.into_iter().map(|x| (x, Valeur::Ent(1))).collect() };
    let mut t = d.borrow_mut();
    for (k, n) in l { if !k.est_cle() { return m.cle_refusee(&k); } let x = t.lit(&k).and_then(Valeur::entier).unwrap_or(0) + signe * n.entier().unwrap_or(1); t.pose(k, Valeur::Ent(x)); }
    Ok(())
}
fn plus_grands(m: &mut Machine, a: &mut Args, inverse: bool) -> Res<Valeur> { let (n, v) = (du(m, a, "n")?, du(m, a, "iterable")?); let n = m.compte(&n, SUITE_MAX)?; let (e, f) = (m.elements(&v)?, a.prend("key")); let mut l = m.trie(e, f, inverse)?; l.truncate(n); Ok(liste(l)) }
fn range_dans(m: &mut Machine, a: &mut Args, apres: bool) -> Res<(usize, Valeur, Valeur)> {
    let (l, v) = (du(m, a, "a")?, du(m, a, "x")?);
    let e = m.elements(&l)?;
    let (mut x, mut y) = (0, e.len());
    while x < y { let k = (x + y) / 2; let o = m.ordre(&e[k], &v)?; if o == Some(Ordering::Less) || (apres && o == Some(Ordering::Equal)) { x = k + 1; } else { y = k; } }
    Ok((x, l, v))
}
fn copie(m: &mut Machine, v: &Valeur, fond: bool) -> Res<Valeur> {
    m.pas(1)?;
    let un = |m: &mut Machine, v: &Valeur| if fond { match super::profond::descend(|| copie(m, v, true)) { Some(r) => r, None => m.imbrique() } } else { Ok(v.clone()) };
    Ok(match v {
        Valeur::Liste(l) => { let e = l.borrow().clone(); let e = e.iter().map(|x| un(m, x)).collect::<Res<_>>()?; Valeur::Liste(match l.max() { Some(k) => Liste::file(e, k), None => Liste::new(e) }) }
        Valeur::Tuple(l) => tuple(l.iter().map(|x| un(m, x)).collect::<Res<_>>()?),
        Valeur::Dict(d) => { let mut t = Table::default(); for (k, v) in d.borrow().paires() { t.pose(k, un(m, &v)?); } Valeur::Dict(match &d.defaut { Some(f) => Dico::avec_defaut(t, f.clone()), None => Dico::new(t) }) }
        Valeur::Ensemble(d) => Valeur::Ensemble(Dico::new(d.borrow().clone())),
        Valeur::Tableau(t) => Valeur::Tableau(t.copie()),
        Valeur::Objet(i) => m.methode(*i, "copy", Args::default())?,
        Valeur::Instance(i) => { if let Some(r) = m.speciale(v, if fond { "__deepcopy__" } else { "__copy__" }, if fond { vec![Valeur::Rien] } else { Vec::new() })? { return Ok(r); } let l = i.champs.borrow().clone(); let mut r = Vec::new(); for (n, x) in l.iter() { r.push((n.clone(), un(m, x)?)); } Valeur::Instance(Instance::new(i.classe.clone(), Champs::from(r))) }
        v => v.clone(),
    })
}

/* ---------- énumérations, @dataclass, namedtuple ---------- */
pub fn membres(c: &Rc<Classe>) -> Vec<Valeur> { if !matches!(c.racine().map(|n| &**n), Some("Enum" | "IntEnum" | "Flag" | "IntFlag" | "StrEnum")) { return Vec::new(); } c.valeurs.borrow().iter().filter(|x| matches!(&x.1, Valeur::Instance(i) if Rc::ptr_eq(&i.classe, c))).map(|x| x.1.clone()).collect() }
/// Les champs annoncés par une classe deviennent ceux de ses objets, après ceux de ses parents.
pub fn pose_champs(m: &mut Machine, c: &Rc<Classe>, gele: bool, ordre: bool, nuplet: bool) -> Res<()> {
    let mut champs: Vec<Champ> = c.lignee.iter().find_map(|p| p.donnees()).map_or(Vec::new(), |d| d.champs.clone());
    for n in &c.annonces {
        let v = c.valeurs.borrow().lit(n).cloned();
        let champ = match v {
            Some(Valeur::Liee(l)) if matches!(l.0, Valeur::Native(f) if f.nom == "field") => { let mut p = l.1.iter().take(2).map(|v| if let Valeur::Absent = v { None } else { Some(v.clone()) }); let (defaut, fabrique) = (p.next().flatten(), p.next().flatten()); c.valeurs.borrow_mut().retire(n); Champ { nom: n.clone(), defaut, fabrique, demande: l.1[2].vrai(), compare: l.1.get(3).is_none_or(Valeur::vrai) } }
            Some(Valeur::Liste(_) | Valeur::Dict(_) | Valeur::Ensemble(_)) if !nuplet => return m.faute(format!("Le champ « {n} » partagerait la même liste entre tous les objets : écrivez field(default_factory=list).")),
            v => Champ { nom: n.clone(), defaut: v, fabrique: None, demande: true, compare: true },
        };
        match champs.iter_mut().find(|x| x.nom == *n) { Some(x) => *x = champ, None => champs.push(champ) }
    }
    *c.donnees.borrow_mut() = Some(Rc::new(Donnees { champs, gele, ordre, nuplet }));
    Ok(())
}
pub fn remplit(m: &mut Machine, i: &Rc<Instance>, mut a: Args) -> Res<()> {
    let Some(d) = i.classe.donnees() else { return Ok(()) };
    for c in &d.champs {
        let v = if c.demande { a.prend(&c.nom) } else { None };
        let v = match (v, &c.defaut, &c.fabrique) { (Some(v), ..) => v, (_, Some(v), _) => v.clone(), (_, _, Some(f)) => m.rappelle(f, Vec::new())?, _ if !c.demande => continue, _ => return m.faute(format!("Il manque « {} » à l'appel de {}.", c.nom, i.classe.nom)) };
        i.pose(&c.nom, v);
    }
    if !a.p.is_empty() { return m.faute(format!("{} attend {} valeur(s) au plus.", i.classe.nom, d.champs.len())); }
    if let Some((n, _)) = a.n.first() { return m.faute(format!("{} n'a pas de champ « {n} ».", i.classe.nom)); }
    m.speciale(&Valeur::Instance(i.clone()), "__post_init__", Vec::new())?;
    Ok(())
}
fn en_dict(m: &mut Machine, v: &Valeur) -> Res<Valeur> {
    Ok(match v {
        Valeur::Instance(i) if let Some(d) = i.classe.donnees() => { let mut r = Vec::new(); for c in &d.champs { if let Some(v) = i.lit(&c.nom) { r.push((texte(&c.nom), en_dict(m, &v)?)); } } dico(r) }
        Valeur::Liste(l) => { let l = l.borrow().clone(); liste(l.iter().map(|x| en_dict(m, x)).collect::<Res<_>>()?) }
        v => v.clone(),
    })
}
fn remplace(m: &mut Machine, v: &Valeur, a: &mut Args) -> Res<Valeur> {
    let Valeur::Instance(i) = v else { return m.faute("Un objet de @dataclass est attendu.") };
    let r = Instance::new(i.classe.clone(), i.champs.borrow().clone());
    for (n, v) in std::mem::take(&mut a.n) { if r.lit(&n).is_none() { return m.faute(format!("{} n'a pas de champ « {n} ».", i.classe.nom)); } r.pose(&n, v); }
    Ok(Valeur::Instance(r))
}

/* ---------- méthodes ---------- */
pub const LISTE: &[&str] = &["append", "extend", "insert", "pop", "remove", "reverse", "sort", "clear", "copy", "index", "count", "appendleft", "extendleft", "popleft", "rotate", "tolist", "dot"];
pub const DICT: &[&str] = &["items", "keys", "values", "get", "pop", "popitem", "setdefault", "update", "copy", "clear", "fromkeys", "most_common", "elements", "total", "subtract", "move_to_end"];
pub const ENSEMBLE: &[&str] = &["add", "remove", "discard", "pop", "clear", "copy", "union", "intersection", "difference", "symmetric_difference", "issubset", "issuperset", "isdisjoint", "update", "intersection_update", "difference_update"];

impl Machine {
    /// Tri stable, comme en Python, avec la comparaison de l'auteur s'il en a écrit une.
    pub fn trie(&mut self, e: Vec<Valeur>, cle: Option<Valeur>, inverse: bool) -> Res<Vec<Valeur>> {
        self.pas(e.len() as u64 * 4)?;
        let cle = cle.filter(|f| !matches!(f, Valeur::Rien));
        let mut l = Vec::with_capacity(e.len());
        for v in e { let k = match &cle { Some(f) => self.rappelle(f, vec![v.clone()])?, None => v.clone() }; l.push((k, v)); }
        // Des nombres seuls, ou des textes seuls, se trient d'un coup.
        if l.iter().all(|x| matches!(x.0, Valeur::Ent(_) | Valeur::Reel(_) | Valeur::Bool(_))) { let c = |a: &Valeur, b: &Valeur| match (a, b) { (Valeur::Ent(a), Valeur::Ent(b)) => a.cmp(b), _ => a.nombre().unwrap_or(0.0).total_cmp(&b.nombre().unwrap_or(0.0)) }; if l.iter().all(|x| matches!(x.0, Valeur::Ent(_))) || l.iter().all(|x| !matches!(x.0, Valeur::Ent(n) if n.unsigned_abs() > 1 << 53)) { l.sort_by(|a, b| if inverse { c(&b.0, &a.0) } else { c(&a.0, &b.0) }); return Ok(l.into_iter().map(|x| x.1).collect()); } }
        // Fusion de morceaux déjà triés : une comparaison qui se contredit donne un ordre, jamais une panne.
        let mut morceaux: Vec<Vec<(Valeur, Valeur)>> = l.into_iter().map(|x| vec![x]).collect();
        while morceaux.len() > 1 {
            let mut suite = Vec::with_capacity(morceaux.len() / 2 + 1);
            let mut i = morceaux.into_iter();
            while let Some(a) = i.next() {
                let Some(b) = i.next() else { suite.push(a); break };
                let mut r = Vec::with_capacity(a.len() + b.len());
                let (mut a, mut b) = (a.into_iter().peekable(), b.into_iter().peekable());
                while let (Some(x), Some(y)) = (a.peek(), b.peek()) { let o = self.ordre(&y.0, &x.0)?; let avant = o == Some(if inverse { Ordering::Greater } else { Ordering::Less }); r.extend(if avant { b.next() } else { a.next() }); }
                r.extend(a);
                r.extend(b);
                suite.push(r);
            }
            morceaux = suite;
        }
        Ok(morceaux.pop().unwrap_or_default().into_iter().map(|x| x.1).collect())
    }
    /// Classe d'une valeur, comme `type(v)`.
    pub fn type_de(&self, v: &Valeur) -> Valeur {
        match v {
            Valeur::Objet(i) => match &self.monde.o(*i).famille { Some(c) => Valeur::Classe(c.clone()), None => Valeur::Interne(self.monde.o(*i).classe.into()) },
            Valeur::Instance(i) => Valeur::Classe(i.classe.clone()),
            Valeur::Scene => self.jouee.clone().map_or(Valeur::Interne("Scene".into()), Valeur::Classe),
            Valeur::Tableau(_) => numpy::module("np", "ndarray").unwrap_or(Valeur::Rien),
            v => { let n = v.type_python(); dans(BASE, &n).unwrap_or(Valeur::Interne(n)) }
        }
    }
    pub fn est_de(&mut self, v: &Valeur, c: &Valeur) -> Res<bool> {
        Ok(match c {
            Valeur::Tuple(l) => { for c in l.iter() { if self.est_de(v, c)? { return Ok(true); } } false }
            Valeur::Classe(c) => self.classe_de(v).is_some_and(|x| !matches!(v, Valeur::Classe(_)) && x.descend(c)),
            Valeur::Native(n) => match n.nom { "object" => true, "int" => matches!(v, Valeur::Ent(_) | Valeur::Grand(_) | Valeur::Bool(_)), "frozenset" => matches!(v, Valeur::Ensemble(_)), "float64" | "floating" => matches!(v, Valeur::Reel(_)), "int64" | "integer" => matches!(v, Valeur::Ent(_)), "tuple" => matches!(v, Valeur::Tuple(_)) || matches!(v, Valeur::Instance(i) if i.nuplet().is_some()), "type" => matches!(v, Valeur::Classe(_) | Valeur::Interne(_) | Valeur::Native(_)), "dict" => matches!(v, Valeur::Dict(_)), "deque" => matches!(v, Valeur::Liste(l) if l.max().is_some()), n => &*v.type_python() == n },
            Valeur::Interne(n) => {
                if let Some(c) = self.classe_de(v) && c.descend_de(n) { return Ok(true); }
                match v {
                    Valeur::Objet(i) => { let c = self.monde.o(*i).classe; if &**n == "Integer" && let crate::scene::objet::Donnees::Nombre(f) = &self.monde.o(*i).donnees { return Ok(f.decimales == 0); } matches!(&**n, "Mobject" | "VMobject" | "OpenGLMobject" | "OpenGLVMobject") || c == &**n || parente(c).contains(&&**n) || (&**n == "Group" && c == "VGroup") }
                    Valeur::Anim(_) | Valeur::Animateur(_) => &**n == "Animation",
                    Valeur::Couleur(_) => matches!(&**n, "ManimColor" | "Color"),
                    Valeur::Scene => &**n == "Scene",
                    Valeur::Exact(_) => matches!(&**n, "Rational" | "Fraction"),
                    v => match &**n {
                        "Any" => true,
                        "Callable" => matches!(v, Valeur::Fonction(_) | Valeur::Native(_) | Valeur::Interne(_) | Valeur::Classe(_) | Valeur::Methode(_) | Valeur::Liee(_) | Valeur::Allure(_)),
                        "Sequence" | "MutableSequence" => matches!(v, Valeur::Liste(_)) || &**n == "Sequence" && matches!(v, Valeur::Tuple(_) | Valeur::Texte(_) | Valeur::Plage(_)),
                        "Mapping" | "MutableMapping" => matches!(v, Valeur::Dict(_)),
                        "Iterator" | "Generator" => matches!(v, Valeur::Iter(_)),
                        "Iterable" | "Collection" => matches!(v, Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Texte(_) | Valeur::Plage(_) | Valeur::Dict(_) | Valeur::Ensemble(_) | Valeur::Tableau(_)) || &**n == "Iterable" && matches!(v, Valeur::Iter(_)),
                        _ => false,
                    },
                }
            }
            Valeur::Rien => matches!(v, Valeur::Rien),
            c => return self.faute(format!("isinstance attend une classe, pas {}.", c.genre())),
        })
    }
    fn monte_tas(&mut self, l: &Valeur, v: Valeur) -> Res<()> {
        let Valeur::Liste(l) = l else { return self.faute("Une liste est attendue.") };
        let mut e = l.borrow().clone();
        e.push(v);
        let mut k = e.len() - 1;
        while k > 0 { let p = (k - 1) / 2; if self.ordre(&e[k], &e[p])? != Some(Ordering::Less) { break; } e.swap(k, p); k = p; }
        *l.borrow_mut() = e;
        Ok(())
    }
    fn descend_tas(&mut self, l: &Valeur) -> Res<Valeur> {
        let Valeur::Liste(l) = l else { return self.faute("Une liste est attendue.") };
        let mut e = l.borrow().clone();
        if e.is_empty() { return self.faute("L'indice 0 n'existe pas : cette liste est vide."); }
        let r = e.swap_remove(0);
        let mut k = 0;
        loop { let mut p = k; for q in [2 * k + 1, 2 * k + 2] { if q < e.len() && self.ordre(&e[q], &e[p])? == Some(Ordering::Less) { p = q; } } if p == k { break; } e.swap(k, p); k = p; }
        *l.borrow_mut() = e;
        Ok(r)
    }
    fn ou_est(&mut self, l: &[Valeur], v: &Valeur) -> Res<Option<usize>> { self.pas(l.len() as u64)?; for (k, x) in l.iter().enumerate() { if x.meme(v) || self.egalite(x, v)? { return Ok(Some(k)); } } Ok(None) }
    pub fn methode_suite(&mut self, l: &[Valeur], n: &str, a: &mut Args) -> Res<Valeur> {
        let v = du(self, a, "value")?;
        if n == "count" { self.pas(l.len() as u64)?; let mut k = 0; for x in l { k += i64::from(self.egalite(x, &v)?); } return Ok(Valeur::Ent(k)); }
        match self.ou_est(l, &v)? { Some(k) => Ok(Valeur::Ent(k as i64)), None => self.faute("Cette valeur n'est pas dans la liste.") }
    }
    pub fn methode_liste(&mut self, o: &Valeur, l: &Rc<Liste>, n: &str, a: &mut Args) -> Res<Valeur> {
        // Tout ce qui décale ou parcourt la liste se compte à sa longueur ; ajouter ou ôter au bout ne coûte rien.
        if !(matches!(n, "append" | "extend" | "copy") || n == "pop" && a.p.is_empty()) { self.pas(l.borrow().len() as u64 / if matches!(n, "insert" | "pop" | "popleft" | "appendleft" | "clear") { 12 } else { 2 })?; }
        let trop = |m: &Machine, k: usize| if k > 2 * SUITE_MAX { m.faute("Cette liste est trop longue.") } else { Ok(()) };
        match n {
            "append" | "appendleft" => {
                let v = du(self, a, "object")?;
                trop(self, l.borrow().len())?;
                let mut l_ = l.borrow_mut();
                let gauche = n == "appendleft";
                if gauche { l_.insert(0, v); } else { l_.push(v); }
                if l.max().is_some_and(|k| l_.len() > k) { let _parti = if gauche { l_.pop() } else { Some(l_.remove(0)) }; }
            }
            "extend" | "extendleft" => { let v = du(self, a, "iterable")?; let mut e = self.elements(&v)?; self.pas(e.len() as u64)?; trop(self, l.borrow().len() + e.len())?; let mut l_ = l.borrow_mut(); if n == "extendleft" { e.reverse(); e.append(&mut l_); *l_ = e; } else { l_.extend(e); } if let Some(k) = l.max() && l_.len() > k { let trop = l_.len() - k; if n == "extendleft" { l_.truncate(k); } else { l_.drain(..trop); } } }
            "insert" => { let (k, v) = (du(self, a, "index")?, du(self, a, "object")?); let k = self.entier(&k)?; let n = l.borrow().len() as i64; let k = if k < 0 { (k + n).max(0) } else { k.min(n) }; l.borrow_mut().insert(k as usize, v); }
            "pop" | "popleft" => { let k = if n == "popleft" { Valeur::Ent(0) } else { a.prend("index").unwrap_or(Valeur::Ent(-1)) }; let n = l.borrow().len(); if n == 0 { return self.faute("L'indice demandé n'existe pas : cette liste est vide."); } let k = self.rang(&k, n)?; return Ok(l.borrow_mut().remove(k)); }
            "remove" => { let v = du(self, a, "value")?; let e = l.borrow().clone(); match self.ou_est(&e, &v)? { Some(k) => { l.borrow_mut().remove(k); } None => return self.faute("Cette valeur n'est pas dans la liste.") } }
            "reverse" => l.borrow_mut().reverse(),
            "sort" => { let (f, r) = (a.nomme("key"), a.nomme("reverse").is_some_and(|v| v.vrai())); let e = l.borrow().clone(); let e = self.trie(e, f, r)?; *l.borrow_mut() = e; }
            "clear" => l.borrow_mut().clear(),
            "rotate" => { let k = a.prend("n").unwrap_or(Valeur::Ent(1)); let k = self.entier(&k)?; let n = l.borrow().len(); if n > 0 { l.borrow_mut().rotate_right(k.rem_euclid(n as i64) as usize); } }
            "copy" => return copie(self, o, false),
            "tolist" => return Ok(o.clone()),
            "dot" => { let v = du(self, a, "b")?; return self.opere(B::Matrice, o, &v, false); }
            _ => { let e = l.borrow().clone(); return self.methode_suite(&e, n, a); }
        }
        Ok(Valeur::Rien)
    }
    pub fn methode_dict(&mut self, d: &Rc<Dico>, n: &str, a: &mut Args) -> Res<Valeur> {
        let compteur = matches!(&d.defaut, Some(Valeur::Interne(c)) if &**c == "Counter");
        Ok(match n {
            "items" => liste(d.borrow().iter().map(|(k, v)| tuple(vec![k.clone(), v.clone()])).collect()),
            "keys" => liste(d.borrow().iter().map(|x| x.0.clone()).collect()),
            "values" => liste(d.borrow().iter().map(|x| x.1.clone()).collect()),
            "get" => { let k = du(self, a, "key")?; let k = self.cle(k, d)?; let v = a.prend("default").unwrap_or(Valeur::Rien); d.borrow().lit(&k).cloned().unwrap_or(v) }
            "setdefault" => { let k = du(self, a, "key")?; let k = self.cle(k, d)?; let v = a.prend("default").unwrap_or(Valeur::Rien); if let Some(v) = d.borrow().lit(&k) { return Ok(v.clone()); } d.borrow_mut().pose(k, v.clone()); v }
            "pop" => { let k = du(self, a, "key")?; let k = self.cle(k, d)?; let v = a.prend("default"); let r = d.borrow_mut().retire(&k); match (r, v) { (Some(x), _) => x.1, (None, Some(v)) => v, _ => return self.faute(format!("La clé « {} » n'existe pas.", k.montre())) } }
            "popitem" => { let dernier = a.nomme("last").is_none_or(|v| v.vrai()); let n = d.borrow().len(); if n == 0 { return self.faute("La clé demandée n'existe pas : ce dictionnaire est vide."); } let (k, v) = d.borrow_mut().retire_rang(if dernier { n - 1 } else { 0 }); tuple(vec![k, v]) }
            "update" if compteur => { if let Some(v) = a.prend("iterable") { compte_dans(self, d, &v, 1)?; } Valeur::Rien }
            "subtract" => { let v = du(self, a, "iterable")?; compte_dans(self, d, &v, -1)?; Valeur::Rien }
            "update" => { let mut t = paires(self, a.prend("other"))?; for (k, v) in std::mem::take(&mut a.n) { t.pose(Valeur::Texte(k), v); } let mut d = d.borrow_mut(); for (k, v) in t.paires() { d.pose(k, v); } Valeur::Rien }
            "clear" => { d.borrow_mut().vide(); Valeur::Rien }
            "copy" => { let t = d.borrow().clone(); Valeur::Dict(match &d.defaut { Some(f) => Dico::avec_defaut(t, f.clone()), None => Dico::new(t) }) }
            "move_to_end" => { let k = du(self, a, "key")?; let fin = a.prend("last").is_none_or(|v| v.vrai()); let Some(x) = d.borrow_mut().retire(&k) else { return self.faute(format!("La clé « {} » n'existe pas.", k.montre())) }; let mut l = d.borrow().paires(); if fin { l.push(x); } else { l.insert(0, x); } *d.borrow_mut() = l.into_iter().collect(); Valeur::Rien }
            "most_common" => { let l = d.borrow().paires().into_iter().map(|(k, v)| tuple(vec![k, v])).collect(); let mut l = self.trie(l, Some(Valeur::Liee(Rc::new((native("itemgetter.prend"), vec![tuple(vec![Valeur::Ent(1)])], Vec::new())))), true)?; if let Some(n) = a.prend("n") && let Some(n) = n.entier() { l.truncate(n.max(0) as usize); } liste(l) }
            "elements" => { let l = d.borrow().paires(); let n: i64 = l.iter().map(|x| x.1.entier().unwrap_or(0).max(0)).sum(); self.pas(n as u64)?; if n as usize > SUITE_MAX { return self.faute("Cette suite est trop longue."); } suite(l.into_iter().flat_map(|(k, n)| vec![k; n.entier().unwrap_or(0).max(0) as usize]).collect()) }
            "total" => Valeur::Ent(d.borrow().iter().filter_map(|x| x.1.entier()).sum()),
            "fromkeys" => { let v = a.prend("value").unwrap_or(Valeur::Rien); dico(d.borrow().iter().map(|x| (x.0.clone(), v.clone())).collect()) }
            _ => return self.faute(format!("« {n} » n'existe pas pour un dictionnaire.")),
        })
    }
    pub fn methode_ensemble(&mut self, o: &Valeur, d: &Rc<Dico>, n: &str, a: &mut Args) -> Res<Valeur> {
        match n {
            "add" => { let v = du(self, a, "elem")?; let v = self.cle(v, d)?; d.borrow_mut().pose(v, Valeur::Rien); return Ok(Valeur::Rien); }
            "discard" => { let v = du(self, a, "elem")?; let v = self.cle(v, d)?; d.borrow_mut().retire(&v); return Ok(Valeur::Rien); }
            "remove" => { let v = du(self, a, "elem")?; let v = self.cle(v, d)?; return if d.borrow_mut().retire(&v).is_some() { Ok(Valeur::Rien) } else { self.faute(format!("La clé « {} » n'existe pas.", v.montre())) }; }
            "pop" => { let Some(k) = ordre_ensemble(&d.borrow()).into_iter().next() else { return self.faute("La clé demandée n'existe pas : cet ensemble est vide.") }; d.borrow_mut().retire(&k); return Ok(k); }
            "clear" => { d.borrow_mut().vide(); return Ok(Valeur::Rien); }
            "copy" => return copie(self, o, false),
            _ => {}
        }
        let mut autres = Vec::new();
        for v in std::mem::take(&mut a.p) { autres.push(if let Valeur::Ensemble(_) = v { v } else { let mut b = Args::place(vec![v]); en_ensemble(self, &mut b)? }); }
        let mut r = o.clone();
        let b = match n { "union" | "update" => B::Ou, "intersection" | "intersection_update" | "isdisjoint" => B::Et, "difference" | "difference_update" => B::Moins, "symmetric_difference" => B::Xou, "issubset" | "issuperset" => { let Some(v) = autres.first() else { return self.faute("Un ensemble est attendu.") }; return self.compare(if n == "issubset" { super::compile::C::InfEgal } else { super::compile::C::SupEgal }, o, v); } _ => return self.faute(format!("« {n} » n'existe pas pour un ensemble.")) };
        for v in &autres { r = self.opere(b, &r, v, false)?; }
        if autres.is_empty() { r = copie(self, o, false)?; }
        if n == "isdisjoint" { return rend(!r.vrai()); }
        if n.ends_with("update") { if let Valeur::Ensemble(e) = &r { let t = e.borrow().clone(); *d.borrow_mut() = t; } return Ok(Valeur::Rien); }
        Ok(r)
    }
    /// Une fonction gardée par `@cache` ne se calcule qu'une fois pour chaque valeur.
    pub fn retient_resultat(&mut self, l: &[Valeur], a: Args) -> Res<Valeur> {
        let (f, Valeur::Dict(d)) = (&l[0], &l[1]) else { return Ok(Valeur::Rien) };
        let k = tuple(a.p.iter().cloned().chain(a.n.iter().map(|(n, v)| tuple(vec![texte(n), v.clone()]))).collect());
        let k = self.cle(k, d)?;
        if let Some(v) = d.borrow().lit(&k) { return Ok(v.clone()); }
        let v = self.appelle(f, a)?;
        d.borrow_mut().pose(k, v.clone());
        Ok(v)
    }
    pub fn methode_iter(&mut self, i: &Rc<Iterateur>, n: &str, a: &mut Args) -> Res<Valeur> {
        match n {
            "__next__" | "send" => { let v = a.prend("value").unwrap_or(Valeur::Rien); let r = if matches!(&*i.i.borrow(), Iter::Generateur(_)) { None } else { Some(()) }; match if r.is_none() { self.reprend(i, v)? } else { self.suivant(i)? } { Some(v) => Ok(v), None => self.suite_finie(r.is_none()) } }
            "__iter__" => Ok(Valeur::Iter(i.clone())),
            "close" => {
                if !matches!(&*i.i.borrow(), Iter::Generateur(g) if g.0.ip > 0) { *i.change() = Iter::Fini; return Ok(Valeur::Rien); }
                let e = self.exception_nommee("GeneratorExit")?;
                match self.jette_dans(i, e) { Err(e) if !matches!(&*self.nom_exception(&e), "GeneratorExit" | "StopIteration") => Err(e), _ => { *i.change() = Iter::Fini; Ok(Valeur::Rien) } }
            }
            "throw" => { let e = du(self, a, "typ")?; let e = if let Some(Valeur::Texte(s)) = a.p.first().cloned() { self.rappelle(&e, vec![Valeur::Texte(s)])? } else { e }; a.p.clear(); match self.jette_dans(i, e)? { Some(v) => Ok(v), None => self.suite_finie(true) } }
            _ => self.faute(format!("« {n} » n'existe pas pour une suite à parcourir.")),
        }
    }
    /// Attributs communs à tout objet de Python, et ceux d'un `namedtuple`.
    pub fn attribut_commun(&mut self, o: &Valeur, n: &str) -> Res<Option<Valeur>> {
        // « import manim as m » : « m.Circle » est « Circle ».
        if let Valeur::Module("manim" | "manimlib") = o { return self.connu(&n.into()).map(Some); }
        Ok(Some(match (n, o) {
            ("__class__", _) => self.type_de(o),
            ("__name__" | "__qualname__", Valeur::Fonction(f)) => f.attributs.borrow().lit("__name__").cloned().unwrap_or_else(|| texte(&f.code.nom)),
            ("__name__" | "__qualname__", Valeur::Classe(c)) => texte(&c.nom),
            ("__name__" | "__qualname__", Valeur::Interne(c)) => texte(c),
            ("__name__" | "__qualname__", Valeur::Native(c)) => texte(c.nom),
            ("__name__" | "__qualname__", Valeur::Methode(c)) => texte(&c.1),
            ("__name__" | "__qualname__", Valeur::Liee(l)) => return self.attribut_commun(&l.0.clone(), n),
            // Ce que le générateur a rendu en finissant.
            ("value", Valeur::Instance(i)) if i.lit("args").is_some() && (&*i.classe.nom == "StopIteration" || i.classe.lignee.iter().any(|c| &*c.nom == "StopIteration")) => match i.lit("args") { Some(Valeur::Tuple(l)) if i.lit("__message").is_none() => l.first().cloned().unwrap_or(Valeur::Rien), _ => Valeur::Rien },
            ("__doc__", Valeur::Classe(c)) => c.valeurs.borrow().lit("__doc__").cloned().unwrap_or(Valeur::Rien),
            ("__doc__", Valeur::Fonction(f)) => f.attributs.borrow().lit("__doc__").cloned().or_else(|| f.code.doc.clone().map(Valeur::Texte)).unwrap_or(Valeur::Rien),
            ("__doc__", Valeur::Liee(l)) => return self.attribut_commun(&l.0.clone(), n),
            ("__doc__", _) => match self.classe_de(o) { Some(c) => c.valeurs.borrow().lit("__doc__").cloned().unwrap_or(Valeur::Rien), None => Valeur::Rien },
            ("__mro__", Valeur::Classe(c)) => tuple(std::iter::once(o.clone()).chain(c.lignee.iter().cloned().map(Valeur::Classe)).chain(c.moteur.iter().cloned().map(Valeur::Interne)).chain([native("object")]).collect()),
            ("__bases__", Valeur::Classe(c)) => tuple(match (c.lignee.first(), c.racine()) { (Some(p), _) => vec![Valeur::Classe(p.clone())], (None, Some(r)) => vec![Valeur::Interne(r.clone())], _ => vec![native("object")] }),
            ("__dict__", Valeur::Instance(i)) => dico(i.champs.borrow().iter().filter(|x| !x.0.starts_with("__")).map(|(n, v)| (texte(n), v.clone())).collect()),
            ("__dict__", Valeur::Classe(c)) => dico(c.valeurs.borrow().iter().map(|(n, v)| (texte(n), v.clone())).collect()),
            ("__members__", Valeur::Classe(c)) => dico(membres(c).into_iter().filter_map(|v| if let Valeur::Instance(i) = &v { Some((i.lit("name")?, v.clone())) } else { None }).collect()),
            ("_fields", Valeur::Instance(_) | Valeur::Classe(_)) => { let Some(d) = self.classe_de(o).and_then(|c| c.donnees()) else { return Ok(None) }; tuple(d.champs.iter().map(|c| texte(&c.nom)).collect()) }
            ("_asdict" | "_replace", Valeur::Instance(i)) if i.nuplet().is_some() => Valeur::Liee(Rc::new((native(if n == "_asdict" { "asdict" } else { "replace" }), vec![o.clone()], Vec::new()))),
            ("index" | "count", Valeur::Instance(i)) if let Some(l) = i.nuplet() => Valeur::Methode(Rc::new((tuple(l), n.into()))),
            ("with_traceback", Valeur::Instance(i)) if i.classe.descend_de("BaseException") => Valeur::Liee(Rc::new((native("wraps.pose"), vec![o.clone(), o.clone()], Vec::new()))),
            _ => return Ok(None),
        }))
    }
}
/// Classes de Manim dont une autre descend, pour `isinstance`.
fn parente(c: &str) -> &'static [&'static str] {
    match c {
        "Square" => &["Rectangle", "Polygon", "Polygram"], "Rectangle" | "RegularPolygon" | "Triangle" => &["Polygon", "Polygram"], "RoundedRectangle" | "SurroundingRectangle" | "BackgroundRectangle" => &["Rectangle", "Polygon", "Polygram"], "Polygon" | "Star" | "RegularPolygram" => &["Polygram"],
        "Circle" => &["Arc", "TipableVMobject"], "Dot" | "LabeledDot" | "SmallDot" | "Ellipse" | "AnnotationDot" => &["Circle", "Arc", "TipableVMobject"], "Arrow" | "DashedLine" | "TangentLine" => &["Line", "TipableVMobject"], "Vector" | "DoubleArrow" => &["Arrow", "Line", "TipableVMobject"],
        "Tex" | "Title" => &["MathTex", "SingleStringMathTex", "SVGMobject"], "MathTex" => &["SingleStringMathTex", "SVGMobject"], "Integer" => &["DecimalNumber"], "NumberPlane" => &["Axes", "CoordinateSystem"], "Axes" | "ThreeDAxes" | "PolarPlane" => &["CoordinateSystem"], "ComplexPlane" => &["NumberPlane", "Axes", "CoordinateSystem"], "FunctionGraph" => &["ParametricFunction"],
        "Mesh" => &["MeshMobject"], "MeshMobject" => &["Mesh"],
        _ => &[],
    }
}
/// Fonction réelle d'une bibliothèque, pour l'appliquer sans rien préparer.
pub fn reelle_de(m: &'static str, n: &str) -> Option<fn(f64) -> f64> { match module(m, n) { Some(Valeur::Native(f)) => f.reelle, _ => None } }
/// Pour les messages : une erreur sans ligne.
pub fn faute<T>(m: impl Into<String>) -> Result<T, Erreur> { Err(Erreur::new(0, m)) }
