//! Les fonctions de Rasm : points, traits, formes, courbes, calculs, schémas.

use crate::arbre::{E, Exp};
use crate::avis::{ARGUMENTS, Lieu, NATURE, NOM_INCONNU, VALEUR, cle, suggestion};
use crate::catalogue::{SCHEMAS, Schema};
use crate::nombre::{N, P, c, cap, chiffres, det, ecart, etire, fois, moins, norme, plus, polaire, scal, somme, sur, var};
use crate::objets::{Obj, arg, coord};
use crate::sens::{Corps, Fonc, R, Scene, Val, faute};
use std::rc::Rc;

/// Une demi-ligne : deux points qui la dirigent.
fn ligne(o: &Obj) -> Option<(P, P)> {
    match o {
        Obj::Segment(a, b) | Obj::Droite(a, b) | Obj::Demi(a, b) | Obj::Fleche(a, b) => Some((a.clone(), b.clone())),
        _ => None,
    }
}
fn mille(p: &P, q: &P) -> P {
    etire(&c(0.5), &somme(p, q))
}
fn quart(v: &P) -> P {
    [v[1].clone().oppose(), v[0].clone()]
}
const DRAPEAUX: [&str; 13] = ["sans nom", "sans noms", "sans somme", "sans valeurs", "sans courbe", "sans angles", "sans charges", "pente", "classes", "mots", "mesure", "vertical", "oriente"];

impl Scene {
    pub fn appel(&mut self, n: &str, a: &[Exp], nommes: &[(String, Exp)], l: Lieu) -> R<Val> {
        if let Some(v) = self.definition_de(n) {
            return match v {
                Val::Fonc(f) => { let q = a.iter().map(|x| self.exp(x)).collect::<R<Vec<_>>>()?; self.applique(&f, q, l) }
                Val::Rate => Ok(Val::Rate),
                Val::Nb(_) => faute(NATURE, l, format!("« {n} » est un nombre, pas une fonction."), format!("Pour multiplier, écrivez {n}*(…).")),
                _ => faute(NATURE, l, format!("« {n} » n’est pas une fonction."), ""),
            };
        }
        /* f'(a) : la dérivée */
        if let Some(b) = n.strip_suffix('\'') && let Some(Val::Fonc(f)) = self.definition_de(b) {
            let g = self.derivee(&f, l)?;
            let q = a.iter().map(|x| self.exp(x)).collect::<R<Vec<_>>>()?;
            return self.applique(&g, q, l);
        }
        let k = cle(n);
        let nb = |mini: usize, maxi: usize, forme: &str| if (mini..=maxi).contains(&a.len()) { Ok(()) } else { faute(ARGUMENTS, l, format!("« {n} » attend {}, pas {}.", if mini == maxi { format!("{mini} valeur{}", if mini > 1 { "s" } else { "" }) } else { format!("de {mini} à {maxi} valeurs") }, a.len()), format!("Par exemple : {forme}")) };
        if k != "egaux" && !SCHEMAS.iter().any(|s| cle(s.nom) == k) && let Some((o, e)) = nommes.first() { return faute(ARGUMENTS, e.lieu, format!("« {n} » n’a pas de réglage « {o} »."), ""); }

        /* ---------- fonctions d'un nombre ---------- */
        let simple = |nom: &'static str| Some(nom);
        let num = match k.as_str() { "exp" => simple("exp"), "ln" => simple("ln"), "log" => simple("log10"), "ch" => simple("cosh"), "sh" => simple("sinh"), "th" => simple("tanh"), "abs" => simple("abs"), "cubique" => simple("cbrt"), "ent" => simple("floor"), "arrondi" => simple("round"), "signe" => simple("sign"), "fact" => simple("factorial"), _ => None };
        if let Some(f) = num { nb(1, 1, &format!("{n}(2)"))?; let x = self.nombre(&a[0])?; return self.sain(N::f(f, vec![x]), l); }
        match k.as_str() {
            "sin" | "cos" | "tan" => { nb(1, 1, "sin(30°)")?; let x = self.nombre(&a[0])?; let f = match k.as_str() { "sin" => "sin", "cos" => "cos", _ => "tan" }; return self.sain(N::f(f, vec![N::f("deg", vec![x])]), l); }
            "arcsin" | "arccos" | "arctan" => { nb(1, 1, "arctan(1)")?; let x = self.nombre(&a[0])?; let f = match k.as_str() { "arcsin" => "asin", "arccos" => "acos", _ => "atan" }; return self.sain(N::f("rad", vec![N::f(f, vec![x])]), l); }
            "degres" => { nb(1, 1, "degrés(a)")?; let x = self.nombre(&a[0])?; return Ok(Val::Nb(N::f("deg", vec![x]))); }
            "min" | "max" => { nb(1, 40, "min(a, b)")?; let q = a.iter().map(|x| self.nombre(x)).collect::<R<Vec<_>>>()?; return Ok(Val::Nb(N::f(if k == "min" { "min" } else { "max" }, q))); }
            "reste" | "pgcd" => { nb(2, 2, "reste(17, 5)")?; let q = vec![self.nombre(&a[0])?, self.nombre(&a[1])?]; return self.sain(N::f(if k == "reste" { "Mod" } else { "gcd" }, q), l); }
            "si" => {
                nb(3, 3, "si(x < 0, 0, x)")?;
                let x = self.nombre(&a[0])?;
                if let Some(v) = x.cst() { return self.exp(if v == 0.0 { &a[2] } else { &a[1] }); }
                let q = vec![x, self.nombre(&a[1])?, self.nombre(&a[2])?];
                return Ok(Val::Nb(N::f("ifthenelse", q)));
            }
            "alea" => { nb(1, 1, "aléa(k)")?; let x = self.constante(&a[0])?; return Ok(Val::Nb(c(hasard(x)))); }
            "racine" => {
                nb(1, 2, "racine(2) ou racine(f, 0..3)")?;
                if a.len() == 1 { let x = self.nombre(&a[0])?; return self.sain(N::f("sqrt", vec![x]), l); }
                let f = self.corps(&a[0])?;
                let (p, q) = self.plage(&a[1])?;
                let z = self.zeros(&f, self.fixe(&p, a[1].lieu)?, self.fixe(&q, a[1].lieu)?);
                return match z.as_slice() { [] => faute(VALEUR, l, "Cette fonction ne s’annule pas sur cet intervalle.", ""), [x, ..] => Ok(Val::Nb(c(*x))) };
            }
            "derivee" => {
                nb(1, 2, "dérivée(f)")?;
                let f = match self.en_x(&a[0])? { Val::Fonc(f) => f, Val::Nb(n) => Fonc { params: vec!["x".into()], corps: Corps::N(n) }.into(), _ => return faute(NATURE, a[0].lieu, "Une fonction est attendue.", "Par exemple : f(x) = x^2") };
                let g = self.derivee(&f, l)?;
                if let Some(x) = a.get(1) { let x = self.nombre(x)?; return self.applique(&g, vec![Val::Nb(x)], l); }
                return Ok(Val::Fonc(g.into()));
            }
            "integrale" => {
                nb(2, 2, "intégrale(f, 0..3)")?;
                let f = self.corps(&a[0])?;
                let (p, q) = self.plage(&a[1])?;
                let mut fixe = p.cst().is_some() && q.cst().is_some();
                f.variables(&mut |v| fixe &= &**v == "x");
                let m = if fixe { 400 } else { 12 };
                let h = sur(&moins(&q, &p), &c(f64::from(m)));
                let h = if fixe { h } else { self.pose(h) };
                let mut t = c(0.0);
                for i in 0..=m { t = plus(&t, &fois(&c(if i == 0 || i == m { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }), &f.remplace("x", &plus(&p, &fois(&c(f64::from(i)), &h))))); }
                let r = fois(&sur(&h, &c(3.0)), &t);
                return Ok(Val::Nb(if let Some(x) = r.cst() { c((x * 1e9).round() / 1e9) } else { self.pose(r) }));
            }
            _ => {}
        }

        /* ---------- points ---------- */
        match k.as_str() {
            "milieu" => {
                nb(1, 2, "milieu(A, B)")?;
                let (p, q) = if a.len() == 1 { let o = self.une_ligne(&a[0])?; (o.0, o.1) } else { (self.point(&a[0])?, self.point(&a[1])?) };
                return Ok(Val::Pt(self.pose_p(mille(&p, &q))));
            }
            "barycentre" => {
                if a.len() < 4 || !a.len().is_multiple_of(2) { return faute(ARGUMENTS, l, "« barycentre » attend des points suivis de leur poids.", "Par exemple : barycentre(A, 2, B, 1)"); }
                let (mut s, mut t) = ([c(0.0), c(0.0)], c(0.0));
                for w in a.chunks(2) { let p = self.point(&w[0])?; let m = self.nombre(&w[1])?; s = somme(&s, &etire(&m, &p)); t = plus(&t, &m); }
                if t.cst() == Some(0.0) { return faute(VALEUR, l, "La somme des poids est nulle : il n’y a pas de barycentre.", ""); }
                return Ok(Val::Pt(self.pose_p([sur(&s[0], &t), sur(&s[1], &t)])));
            }
            "projete" => { nb(2, 2, "projeté(C, (AB))")?; let p = self.point(&a[0])?; let (u, v) = self.une_ligne(&a[1])?; return Ok(Val::Pt(self.projete(&p, &u, &v))); }
            "translate" => { nb(2, 2, "translaté(A, vecteur(B, C))")?; let v = self.exp(&a[1])?; let v = self.vecteur(&v, a[1].lieu)?; return self.image(&a[0], &mut |_, p| somme(p, &v), &c(1.0)); }
            "symetrique" => {
                nb(2, 2, "symétrique(A, O)")?;
                return match self.exp(&a[1])? {
                    Val::Pt(o) => self.image(&a[0], &mut |_, p| [moins(&fois(&c(2.0), &o[0]), &p[0]), moins(&fois(&c(2.0), &o[1]), &p[1])], &c(1.0)),
                    Val::Rate => Ok(Val::Rate),
                    _ => { let (u, v) = self.une_ligne(&a[1])?; self.image(&a[0], &mut |s, p| { let h = s.projete(p, &u, &v); [moins(&fois(&c(2.0), &h[0]), &p[0]), moins(&fois(&c(2.0), &h[1]), &p[1])] }, &c(1.0)) }
                };
            }
            "rotation" => {
                nb(3, 3, "rotation(A, O, 60°)")?;
                let o = self.point(&a[1])?;
                let t = self.angle(&a[2])?;
                let (co, si) = (self.pose(N::f("cos", vec![t.clone()])), self.pose(N::f("sin", vec![t])));
                return self.image(&a[0], &mut |_, p| { let v = ecart(&o, p); [plus(&o[0], &moins(&fois(&co, &v[0]), &fois(&si, &v[1]))), plus(&o[1], &plus(&fois(&si, &v[0]), &fois(&co, &v[1])))] }, &c(1.0));
            }
            "homothetie" => { nb(3, 3, "homothétie(A, O, 2)")?; let o = self.point(&a[1])?; let r = self.nombre(&a[2])?; return self.image(&a[0], &mut |_, p| somme(&o, &etire(&r, &ecart(&o, p))), &r); }
            "polaire" => { nb(2, 3, "polaire(2, 30°)")?; let r = self.nombre(&a[0])?; let t = self.angle(&a[1])?; let o = match a.get(2) { Some(o) => self.point(o)?, None => [c(0.0), c(0.0)] }; return Ok(Val::Pt(self.pose_p(polaire(&o, &r, &t)))); }
            "intersection" => { nb(2, 2, "intersection(d, e)")?; let (x, y) = (self.un_objet(&a[0])?, self.un_objet(&a[1])?); return self.croise(&x, &y, l); }
            "centre" => {
                nb(1, 1, "centre(c)")?;
                return match &*self.un_objet(&a[0])? {
                    Obj::Cercle(o, _) | Obj::Ellipse(o, ..) | Obj::Arc(o, ..) => Ok(Val::Pt(o.clone())),
                    Obj::Poly(p, _) => { let s = p.iter().fold([c(0.0), c(0.0)], |s, q| somme(&s, q)); Ok(Val::Pt(self.pose_p(etire(&c(1.0 / p.len() as f64), &s)))) }
                    _ => faute(NATURE, a[0].lieu, "Le centre est celui d’un cercle ou d’un polygone.", ""),
                };
            }
            "gravite" => { let p = self.points(a)?; if p.is_empty() { return faute(ARGUMENTS, l, "« gravité » attend des points.", "Par exemple : gravité(A, B, C)"); } let s = p.iter().fold([c(0.0), c(0.0)], |s, q| somme(&s, q)); return Ok(Val::Pt(self.pose_p(etire(&c(1.0 / p.len() as f64), &s)))); }
            "orthocentre" => { let [p, q, r] = self.triangle(a, l)?; let o = self.circonscrit(&p, &q, &r, l)?; let s = somme(&somme(&p, &q), &r); return Ok(Val::Pt(self.pose_p([moins(&s[0], &fois(&c(2.0), &o[0])), moins(&s[1], &fois(&c(2.0), &o[1]))]))); }
            "sur" => {
                nb(2, 2, "sur(C, 1)")?;
                let t = self.nombre(&a[1])?;
                if let Val::Fonc(_) = self.exp(&a[0])? { let f = self.corps(&a[0])?; return Ok(Val::Pt(self.pose_p([t.clone(), f.remplace("x", &t)]))); }
                return match &*self.un_objet(&a[0])? {
                    Obj::Courbe(x, y, ..) => Ok(Val::Pt(self.pose_p([x.remplace("x", &t), y.remplace("x", &t)]))),
                    Obj::Cercle(o, r) => { let t = self.angle(&a[1])?; Ok(Val::Pt(self.pose_p(polaire(o, r, &t)))) }
                    o => match ligne(o) { Some((p, q)) => Ok(Val::Pt(self.pose_p(somme(&p, &etire(&t, &ecart(&p, &q)))))), None => faute(NATURE, a[0].lieu, "Une courbe, un cercle ou un segment est attendu.", "") },
                };
            }
            _ => {}
        }

        /* ---------- traits ---------- */
        match k.as_str() {
            "segment" | "droite" | "demi_droite" => { nb(2, 2, &format!("{n}(A, B)"))?; let (p, q) = (self.point(&a[0])?, self.point(&a[1])?); if p == q { return faute(VALEUR, l, "Les deux points sont confondus.", ""); } return Ok(Val::Obj(match k.as_str() { "segment" => Obj::Segment(p, q), "droite" => Obj::Droite(p, q), _ => Obj::Demi(p, q) }.into())); }
            "vecteur" => {
                nb(2, 2, "vecteur(A, B)")?;
                return Ok(match self.exp(&a[0])? { Val::Pt(p) => Val::Obj(Obj::Fleche(p, self.point(&a[1])?).into()), Val::Nb(x) => Val::Vec([x, self.nombre(&a[1])?]), Val::Rate => Val::Rate, _ => return faute(NATURE, a[0].lieu, "Un vecteur se donne par deux points ou deux nombres.", "vecteur(A, B) ou vecteur(2, 1)") });
            }
            "parallele" | "perpendiculaire" => { nb(2, 2, &format!("{n}((AB), M)"))?; let (p, q) = self.une_ligne(&a[0])?; let m = self.point(&a[1])?; let v = ecart(&p, &q); let v = if k == "parallele" { v } else { quart(&v) }; let b = self.pose_p(somme(&m, &v)); return Ok(Val::Obj(Obj::Droite(m, b).into())); }
            "mediatrice" => { nb(1, 2, "médiatrice(A, B)")?; let (p, q) = if a.len() == 1 { self.une_ligne(&a[0])? } else { (self.point(&a[0])?, self.point(&a[1])?) }; let m = self.pose_p(mille(&p, &q)); let b = self.pose_p(somme(&m, &quart(&ecart(&p, &q)))); return Ok(Val::Obj(Obj::Droite(m, b).into())); }
            "bissectrice" => { nb(3, 3, "bissectrice(A, O, B)")?; let (p, o, q) = (self.point(&a[0])?, self.point(&a[1])?, self.point(&a[2])?); let v = somme(&crate::objets::unitaire(&o, &p), &crate::objets::unitaire(&o, &q)); let b = self.pose_p(somme(&o, &v)); return Ok(Val::Obj(Obj::Demi(o, b).into())); }
            "hauteur" | "mediane" => { let [s, p, q] = self.triangle(a, l)?; let h = if k == "hauteur" { self.projete(&s, &p, &q) } else { self.pose_p(mille(&p, &q)) }; return Ok(Val::Obj(Obj::Segment(s, h).into())); }
            "tangente" => {
                nb(2, 2, "tangente(f, 1)")?;
                if let Val::Obj(o) = self.en_x(&a[0])? && let Obj::Cercle(o, _) = &*o { let m = self.point(&a[1])?; let b = self.pose_p(somme(&m, &quart(&ecart(o, &m)))); return Ok(Val::Obj(Obj::Droite(m, b).into())); }
                let (f, x) = (self.graphe(&a[0])?, self.nombre(&a[1])?);
                let x = self.pose(x);
                let Some(d) = f.derive("x") else { return faute(VALEUR, l, "Je ne sais pas dériver cette fonction.", "") };
                let p = self.pose_p([x.clone(), f.remplace("x", &x)]);
                let b = self.pose_p([plus(&x, &c(1.0)), plus(&p[1], &d.remplace("x", &x))]);
                return Ok(Val::Obj(Obj::Droite(p, b).into()));
            }
            "ligne" | "polygone" => { let p = self.points(a)?; if p.len() < 2 { return faute(ARGUMENTS, l, format!("« {n} » attend plusieurs points."), format!("Par exemple : {n}(A, B, C)")); } return Ok(Val::Obj(Obj::Poly(p, k == "polygone").into())); }
            _ => {}
        }

        /* ---------- formes et codages ---------- */
        match k.as_str() {
            "cercle" => { nb(2, 2, "cercle(O, 2)")?; let o = self.point(&a[0])?; let r = match self.exp(&a[1])? { Val::Nb(r) => r, Val::Pt(p) => self.pose(norme(&ecart(&o, &p))), Val::Rate => c(1.0), v => { let _ = v; return faute(NATURE, a[1].lieu, "Après le centre, donnez un rayon ou un point du cercle.", "cercle(O, 2) ou cercle(O, A)") } }; if r.cst().is_some_and(|r| r <= 0.0) { return faute(VALEUR, a[1].lieu, "Un rayon est un nombre positif.", ""); } return Ok(Val::Obj(Obj::Cercle(o, r).into())); }
            "arc" => { nb(4, 4, "arc(O, 2, 0°, 90°)")?; let o = self.point(&a[0])?; let r = self.nombre(&a[1])?; let (x, y) = (self.angle(&a[2])?, self.angle(&a[3])?); return Ok(Val::Obj(Obj::Arc(o, r, x, y).into())); }
            "ellipse" => { nb(3, 3, "ellipse(O, 3, 2)")?; let o = self.point(&a[0])?; return Ok(Val::Obj(Obj::Ellipse(o, self.nombre(&a[1])?, self.nombre(&a[2])?).into())); }
            "circonscrit" => { let [p, q, r] = self.triangle(a, l)?; let o = self.circonscrit(&p, &q, &r, l)?; let r = self.pose(norme(&ecart(&o, &p))); return Ok(Val::Obj(Obj::Cercle(o, r).into())); }
            "inscrit" => {
                let [p, q, r] = self.triangle(a, l)?;
                let d = [norme(&ecart(&q, &r)), norme(&ecart(&r, &p)), norme(&ecart(&p, &q))].map(|x| self.pose(x));
                let t = self.pose(plus(&plus(&d[0], &d[1]), &d[2]));
                let s = somme(&somme(&etire(&d[0], &p), &etire(&d[1], &q)), &etire(&d[2], &r));
                let o = self.pose_p([sur(&s[0], &t), sur(&s[1], &t)]);
                let h = self.projete(&o, &p, &q);
                let r = self.pose(norme(&ecart(&o, &h)));
                return Ok(Val::Obj(Obj::Cercle(o, r).into()));
            }
            "rectangle" => { nb(2, 2, "rectangle(A, C)")?; let (p, q) = (self.point(&a[0])?, self.point(&a[1])?); return Ok(Val::Obj(Obj::Poly(vec![p.clone(), [q[0].clone(), p[1].clone()], q.clone(), [p[0].clone(), q[1].clone()]], true).into())); }
            "carre" => { nb(2, 2, "carré(A, B)")?; let (p, q) = (self.point(&a[0])?, self.point(&a[1])?); let m = quart(&ecart(&p, &q)); let (r, s) = (self.pose_p(somme(&q, &m)), self.pose_p(somme(&p, &m))); return Ok(Val::Obj(Obj::Poly(vec![p, q, r, s], true).into())); }
            "regulier" => { nb(3, 4, "régulier(O, 2, 6)")?; let o = self.point(&a[0])?; let r = self.nombre(&a[1])?; let m = self.constante(&a[2])?.round(); if !(3.0..=200.0).contains(&m) { return faute(VALEUR, a[2].lieu, "Un polygone a de 3 à 200 côtés.", ""); } let t = match a.get(3) { Some(t) => self.angle(t)?, None => c(90.0) }; let p = (0..m as usize).map(|i| self.pose_p(polaire(&o, &r, &plus(&t, &c(i as f64 * 360.0 / m))))).collect(); return Ok(Val::Obj(Obj::Poly(p, true).into())); }
            "angle" | "angle_droit" => { nb(3, 3, &format!("{n}(A, O, B)"))?; let (p, o, q) = (self.point(&a[0])?, self.point(&a[1])?, self.point(&a[2])?); if p == o || q == o { return faute(VALEUR, l, "Le sommet est confondu avec un autre point.", "Le sommet est le deuxième point : angle(A, O, B)."); } return Ok(Val::Obj(Obj::Angle(p, o, q, k == "angle_droit").into())); }
            "egaux" => {
                let mut t = 1.0;
                for (o, e) in nommes { if o == "traits" { t = self.constante(e)?; } else { return faute(ARGUMENTS, e.lieu, format!("« égaux » n’a pas de réglage « {o} »."), "Il a « traits » : égaux([AB], [CD], traits=2)."); } }
                let q = a.iter().map(|x| self.une_ligne(x)).collect::<R<Vec<_>>>()?;
                if q.is_empty() { return faute(ARGUMENTS, l, "« égaux » attend des segments.", "Par exemple : égaux([AB], [CD])"); }
                return Ok(Val::Obj(Obj::Egaux(q, t.clamp(1.0, 4.0) as u8).into()));
            }
            "accolade" | "cote" => { nb(2, 3, &format!("{n}(A, B, \"$n$\")"))?; let (p, q) = (self.point(&a[0])?, self.point(&a[1])?); let t = match a.get(2) { Some(e) => self.un_texte(e)?, None => String::new() }; return Ok(Val::Obj(if k == "cote" { Obj::Cote(p, q, t) } else { Obj::Accolade(p, q, t) }.into())); }
            "texte" => { nb(2, 2, "texte(\"$x^2$\", (1, 2))")?; let t = self.un_texte(&a[0])?; let p = self.point(&a[1])?; return Ok(Val::Obj(Obj::Texte(t, p).into())); }
            _ => {}
        }

        /* ---------- courbes et mesures ---------- */
        match k.as_str() {
            "courbe" => { nb(1, 2, "courbe(f, -2..3)")?; let f = self.corps(&a[0])?; let (p, q) = self.plage_ou(a.get(1), l)?; return Ok(Val::Obj(Obj::Courbe(var("x"), f, p, q).into())); }
            "parametree" => { nb(3, 3, "paramétrée(x, y, 0..2pi)")?; let (x, y) = (self.corps(&a[0])?, self.corps(&a[1])?); let (p, q) = self.plage(&a[2])?; return Ok(Val::Obj(Obj::Courbe(x, y, p, q).into())); }
            "aire" => {
                nb(2, 40, "aire(f, 0..3) ou aire(A, B, C)")?;
                if matches!(self.en_x(&a[0])?, Val::Pt(_)) {
                    let p = self.points(a)?;
                    let s = (0..p.len()).fold(c(0.0), |s, i| plus(&s, &det(&p[i], &p[(i + 1) % p.len()])));
                    return Ok(Val::Nb(self.pose(N::f("abs", vec![sur(&s, &c(2.0))]))));
                }
                let f = self.graphe(&a[0])?;
                let g = if a.len() > 2 { self.graphe(&a[1])? } else { c(0.0) };
                let (p, q) = self.plage(&a[a.len() - 1])?;
                return Ok(Val::Obj(Obj::Aire(f, g, p, q).into()));
            }
            "distance" => { nb(2, 2, "distance(A, B)")?; let p = self.point(&a[0])?; let d = match self.exp(&a[1])? { Val::Pt(q) => ecart(&p, &q), Val::Rate => return Ok(Val::Rate), _ => { let (u, v) = self.une_ligne(&a[1])?; let h = self.projete(&p, &u, &v); ecart(&p, &h) } }; return Ok(Val::Nb(self.pose(norme(&d)))); }
            "mesure" => { nb(3, 3, "mesure(A, O, B)")?; let (p, o, q) = (self.point(&a[0])?, self.point(&a[1])?, self.point(&a[2])?); let t = self.tour_de(&p, &o, &q); return Ok(Val::Nb(N::f("rad", vec![self.pose(N::f("abs", vec![t]))]))); }
            _ => {}
        }
        if let Some(s) = SCHEMAS.iter().find(|s| cle(s.nom) == k) { return self.schema(s, a, nommes, l); }
        let noms: Vec<&str> = crate::catalogue::noms().collect();
        let aide = suggestion(n, noms.into_iter());
        faute(NOM_INCONNU, l, format!("La fonction « {n} » n’existe pas."), aide)
    }

    /* ---------- outils ---------- */
    fn sain(&self, n: N, l: Lieu) -> R<Val> {
        if n.cst().is_some_and(|x| !x.is_finite()) { return faute(VALEUR, l, "Ce calcul n’a pas de résultat.", "Vérifiez que la valeur est dans l’ensemble de définition."); }
        Ok(Val::Nb(n))
    }
    fn un_objet(&mut self, e: &Exp) -> R<Rc<Obj>> {
        match self.exp(e)? {
            Val::Obj(o) => Ok(o),
            Val::Nb(_) => { let (p, q) = self.une_ligne(e)?; Ok(Obj::Segment(p, q).into()) }
            v => { let _ = v; faute(NATURE, e.lieu, "Une droite, un cercle ou une courbe est attendu.", "") }
        }
    }
    /// Deux points d'une ligne ; `AB` seul désigne aussi le segment.
    fn une_ligne(&mut self, e: &Exp) -> R<(P, P)> {
        if let E::Nom(n) = &e.e && self.definition_de(n).is_none() {
            let l = crate::syntaxe::points_colles(n);
            if let [a, b] = l.as_slice() && let (Some(Val::Pt(p)), Some(Val::Pt(q))) = (self.definition_de(a), self.definition_de(b)) { return Ok((p, q)); }
        }
        match self.exp(e)? {
            Val::Obj(o) => ligne(&o).map_or_else(|| faute(NATURE, e.lieu, "Une droite ou un segment est attendu.", "Par exemple : (AB), [AB] ou droite(A, B)"), Ok),
            Val::Rate => Ok(([c(0.0), c(0.0)], [c(1.0), c(0.0)])),
            _ => faute(NATURE, e.lieu, "Une droite ou un segment est attendu.", "Par exemple : (AB), [AB] ou droite(A, B)"),
        }
    }
    fn un_texte(&mut self, e: &Exp) -> R<String> {
        match self.exp(e)? { Val::Txt(t) => Ok(t), Val::Nb(n) => Ok(match n.cst() { Some(x) => format!("${}$", crate::nombre::francais(x, 2)), None => format!("$\\num{{{}}}$", n.ecrit()) }), Val::Rate => Ok(String::new()), _ => faute(NATURE, e.lieu, "Un texte entre guillemets est attendu.", "") }
    }
    fn points(&mut self, a: &[Exp]) -> R<Vec<P>> {
        let mut r = Vec::new();
        for e in a {
            match self.exp(e)? {
                Val::Pt(p) => r.push(p),
                Val::Liste(q) => for v in q { if let Val::Pt(p) = v { r.push(p); } else { return faute(NATURE, e.lieu, "Cette liste contient autre chose que des points.", ""); } },
                Val::Obj(o) => match &*o { Obj::Poly(p, _) => r.extend(p.iter().cloned()), o => match ligne(o) { Some((p, q)) => r.extend([p, q]), None => return faute(NATURE, e.lieu, "Des points sont attendus.", "") } },
                Val::Rate => r.push([c(0.0), c(0.0)]),
                _ => return faute(NATURE, e.lieu, "Un point est attendu.", "Un point s’écrit (2, 1), ou par son nom."),
            }
        }
        Ok(r)
    }
    fn triangle(&mut self, a: &[Exp], l: Lieu) -> R<[P; 3]> {
        let p = self.points(a)?;
        p.try_into().or_else(|p: Vec<P>| faute(ARGUMENTS, l, format!("Il faut trois points, il y en a {}.", p.len()), ""))
    }
    fn graphe(&mut self, e: &Exp) -> R<N> {
        if let Val::Obj(o) = self.en_x(e)? && let Obj::Courbe(N::V(v), y, ..) = &*o && &**v == "x" { return Ok(y.clone()); }
        self.corps(e)
    }
    fn projete(&mut self, p: &P, a: &P, b: &P) -> P {
        let u = ecart(a, b);
        let t = self.pose(sur(&scal(&ecart(a, p), &u), &scal(&u, &u)));
        self.pose_p(somme(a, &etire(&t, &u)))
    }
    fn circonscrit(&mut self, a: &P, b: &P, d: &P, l: Lieu) -> R<P> {
        let (u, v) = (ecart(a, b), ecart(a, d));
        let k = self.pose(fois(&c(2.0), &det(&u, &v)));
        if k.cst().is_some_and(|k| k.abs() < 1e-12) { return faute(VALEUR, l, "Ces trois points sont alignés.", ""); }
        let (m, n) = (self.pose(scal(&u, &u)), self.pose(scal(&v, &v)));
        let w = [sur(&moins(&fois(&v[1], &m), &fois(&u[1], &n)), &k), sur(&moins(&fois(&u[0], &n), &fois(&v[0], &m)), &k)];
        Ok(self.pose_p(somme(a, &w)))
    }
    /// L'angle signé de OA vers OB, en degrés, entre −180 et 180.
    pub fn tour_de(&mut self, a: &P, o: &P, b: &P) -> N {
        let (x, y) = (self.pose(cap(&ecart(o, a))), self.pose(cap(&ecart(o, b))));
        self.pose(moins(&N::f("Mod", vec![plus(&moins(&y, &x), &c(180.0)), c(360.0)]), &c(180.0)))
    }
    fn image(&mut self, e: &Exp, f: &mut dyn FnMut(&mut Scene, &P) -> P, k: &N) -> R<Val> {
        let v = self.exp(e)?;
        self.image_de(v, f, k, e.lieu)
    }
    fn image_de(&mut self, v: Val, f: &mut dyn FnMut(&mut Scene, &P) -> P, k: &N, l: Lieu) -> R<Val> {
        let mut g = |s: &mut Scene, p: &P| { let q = f(s, p); s.pose_p(q) };
        Ok(match v {
            Val::Pt(p) => Val::Pt(g(self, &p)),
            Val::Rate => Val::Rate,
            Val::Liste(q) => { let mut r = Vec::new(); for x in q { r.push(self.image_de(x, &mut g, k, l)?); } Val::Liste(r) }
            Val::Obj(o) => Val::Obj(match &*o {
                Obj::Segment(a, b) => Obj::Segment(g(self, a), g(self, b)),
                Obj::Droite(a, b) => Obj::Droite(g(self, a), g(self, b)),
                Obj::Demi(a, b) => Obj::Demi(g(self, a), g(self, b)),
                Obj::Fleche(a, b) => Obj::Fleche(g(self, a), g(self, b)),
                Obj::Poly(p, x) => Obj::Poly(p.iter().map(|p| g(self, p)).collect(), *x),
                Obj::Cercle(p, r) => Obj::Cercle(g(self, p), fois(r, &N::f("abs", vec![k.clone()]))),
                _ => return faute(NATURE, l, "Cette transformation s’applique à des points, des lignes, des polygones et des cercles.", ""),
            }.into()),
            _ => return faute(NATURE, l, "Un point ou une forme est attendu.", ""),
        })
    }
    fn croise(&mut self, x: &Obj, y: &Obj, l: Lieu) -> R<Val> {
        let vide = "Ces deux objets ne se coupent pas.";
        if let (Some((a, b)), Some((p, q))) = (ligne(x), ligne(y)) {
            let (u, v) = (ecart(&a, &b), ecart(&p, &q));
            let d = self.pose(det(&u, &v));
            if d.cst().is_some_and(|d| d.abs() < 1e-12) { return faute(VALEUR, l, "Ces droites sont parallèles.", ""); }
            let t = self.pose(sur(&det(&ecart(&a, &p), &v), &d));
            let r = self.pose_p(somme(&a, &etire(&t, &u)));
            /* un segment s'arrête à ses bouts */
            let mut g = c(1.0);
            for (o, z) in [(x, t), (y, self.pose(sur(&det(&ecart(&a, &p), &u), &d)))] {
                if matches!(o, Obj::Segment(..) | Obj::Fleche(..) | Obj::Demi(..)) { g = N::op("&&", g, N::op(">=", z.clone(), c(0.0))); }
                if matches!(o, Obj::Segment(..) | Obj::Fleche(..)) { g = N::op("&&", g, N::op("<=", z, c(1.0))); }
            }
            return self.si_existe(vec![r], g, vide, l);
        }
        match (x, y) {
            (Obj::Cercle(o, r), z) | (z, Obj::Cercle(o, r)) if ligne(z).is_some() => {
                let (a, b) = ligne(z).unwrap_or_else(|| (o.clone(), o.clone()));
                let h = self.projete(o, &a, &b);
                let v = ecart(o, &h);
                let e = self.pose(moins(&fois(r, r), &scal(&v, &v)));
                let u = ecart(&a, &b);
                let m = self.pose(sur(&N::f("sqrt", vec![N::f("max", vec![e.clone(), c(0.0)])]), &norme(&u)));
                let w = etire(&m, &u);
                let (p, q) = (self.pose_p(somme(&h, &w.clone().map(N::oppose))), self.pose_p(somme(&h, &w)));
                self.si_existe(vec![p, q], N::op(">=", e, c(-1e-9)), vide, l)
            }
            (Obj::Cercle(o, r), Obj::Cercle(o2, r2)) => {
                let u = ecart(o, o2);
                let d2 = self.pose(scal(&u, &u));
                if d2.cst() == Some(0.0) { return faute(VALEUR, l, "Ces cercles ont le même centre.", ""); }
                let t = self.pose(sur(&plus(&moins(&fois(r, r), &fois(r2, r2)), &d2), &fois(&c(2.0), &d2)));
                let e = self.pose(moins(&sur(&fois(r, r), &d2), &fois(&t, &t)));
                let m = self.pose(N::f("sqrt", vec![N::f("max", vec![e.clone(), c(0.0)])]));
                let h = somme(o, &etire(&t, &u));
                let w = etire(&m, &quart(&u));
                let (p, q) = (self.pose_p(somme(&h, &w)), self.pose_p(somme(&h, &w.map(N::oppose))));
                self.si_existe(vec![p, q], N::op(">=", e, c(-1e-9)), vide, l)
            }
            _ => {
                let g = |o: &Obj| match o {
                    Obj::Courbe(N::V(v), y, a, b) if &**v == "x" => Some((y.clone(), Some((a.clone(), b.clone())))),
                    o => ligne(o).map(|(a, b)| { let m = sur(&moins(&b[1], &a[1]), &moins(&b[0], &a[0])); (plus(&a[1], &fois(&m, &moins(&var("x"), &a[0]))), None) }),
                };
                let (Some((f, i)), Some((h, j))) = (g(x), g(y)) else { return faute(NATURE, l, "Je ne sais pas couper ces deux objets.", "Droites, segments, cercles et courbes de fonctions se coupent.") };
                let (mut a, mut b) = (f64::NEG_INFINITY, f64::INFINITY);
                for (p, q) in [i, j].into_iter().flatten() { a = a.max(self.fixe(&p, l)?); b = b.min(self.fixe(&q, l)?); }
                let d = moins(&f, &h);
                let z = self.zeros(&d, a, b);
                if z.is_empty() { return faute(VALEUR, l, vide, ""); }
                let mut r: Vec<Val> = z.into_iter().map(|x| Val::Pt([c(x), f.remplace("x", &c(x))])).collect();
                Ok(if r.len() == 1 { r.remove(0) } else { Val::Liste(r) })
            }
        }
    }
    /// Des points qui n'existent pas toujours : la figure ne les dessine que lorsqu'ils existent.
    fn si_existe(&mut self, p: Vec<P>, g: N, vide: &str, l: Lieu) -> R<Val> {
        match g.cst() {
            Some(0.0) => return faute(VALEUR, l, vide, ""),
            Some(_) => {}
            None => { let k = self.garde(g); for q in &p { for n in q { if let N::V(v) = n { self.existe.insert(v.to_string(), k.clone()); } } } }
        }
        let mut r: Vec<Val> = p.into_iter().map(Val::Pt).collect();
        Ok(if r.len() == 1 { r.remove(0) } else { Val::Liste(r) })
    }
    /// Les zéros d'une fonction de `\x` entre a et b, à 1e-12 près.
    fn zeros(&self, f: &N, a: f64, b: f64) -> Vec<f64> {
        let v = |x: f64| f.eval(&|n| if n == "x" { x } else { self.etat.get(n).copied().unwrap_or(f64::NAN) });
        let m = 600;
        let mut r: Vec<f64> = Vec::new();
        let (mut p, mut fp) = (a, v(a));
        if fp == 0.0 { r.push(a); }
        for i in 1..=m {
            let q = a + (b - a) * f64::from(i) / f64::from(m);
            let fq = v(q);
            if fq == 0.0 { r.push(q); } else if fp * fq < 0.0 {
                let (mut u, mut w) = (p, q);
                for _ in 0..70 { let t = 0.5 * (u + w); if v(t) * fp > 0.0 { u = t; } else { w = t; } }
                let t = 0.5 * (u + w);
                if v(t).abs() < 1e-3 * (1.0 + fp.abs() + fq.abs()) { r.push((t * 1e12).round() / 1e12); }
            }
            (p, fp) = (q, fq);
        }
        r
    }
    pub fn derivee(&mut self, f: &Fonc, l: Lieu) -> R<Fonc> {
        let Val::Nb(n) = self.applique(f, vec![Val::Nb(var("x"))], l)? else { return faute(NATURE, l, "Seule une fonction à valeurs numériques se dérive.", "") };
        match n.derive("x") { Some(d) => Ok(Fonc { params: vec!["x".into()], corps: Corps::N(d) }), None => faute(VALEUR, l, "Je ne sais pas dériver cette fonction.", "") }
    }
    fn schema(&mut self, s: &'static Schema, a: &[Exp], nommes: &[(String, Exp)], l: Lieu) -> R<Val> {
        let genres: Vec<char> = s.args.chars().filter(|x| *x != '?').collect();
        let mini = genres.len() - usize::from(s.args.ends_with('?'));
        if !(mini..=genres.len()).contains(&a.len()) { return faute(ARGUMENTS, l, format!("« {} » attend {} valeur{}, il y en a {}.", s.nom, mini, if mini > 1 { "s" } else { "" }, a.len()), format!("Par exemple : {}", s.exemple.split('|').find(|x| x.contains(&format!("{}(", s.nom))).unwrap_or(s.exemple))); }
        let mut args = String::new();
        for (e, g) in a.iter().zip(&genres) {
            let t = match g {
                'p' => { let p = self.point(e)?; coord(&p) }
                'n' => { let n = self.nombre(e)?; n.ecrit() }
                'r' => { let (p, q) = self.plage(e)?; format!("{}:{}", p.ecrit(), q.ecrit()) }
                'f' => self.corps(e)?.ecrit(),
                'F' => self.corps2(e)?.ecrit(),
                _ => match self.exp(e)? { Val::Txt(t) => t, Val::Nb(n) => n.ecrit(), Val::Rate => String::new(), _ => return faute(NATURE, e.lieu, "Un texte entre guillemets est attendu.", "") },
            };
            args.push_str(&format!("{{{t}}}"));
        }
        let permises: Vec<&str> = s.options.split(',').filter(|o| !o.is_empty()).collect();
        let (mut opts, mut place, mut tour, mut haut) = (Vec::new(), None, None, None);
        for (k, e) in nommes {
            let k = k.replace('_', " ");
            if k == "place" { place = Some(self.point(e)?); continue; }
            if !permises.contains(&k.as_str()) || k == "avance" { return faute(ARGUMENTS, e.lieu, format!("« {} » n’a pas de réglage « {k} ».", s.nom), { let x = suggestion(&k, permises.iter().copied()); if x.is_empty() { format!("Réglages : {}.", permises.iter().filter(|o| **o != "avance").copied().chain(["place"]).collect::<Vec<_>>().join(", ")) } else { x } }); }
            let v = self.exp(e)?;
            if k == "tour" || k == "elevation" { let n = self.nombre(e)?; if k == "tour" { tour = Some(n); } else { haut = Some(n); } continue; }
            if DRAPEAUX.contains(&k.as_str()) && matches!(v, Val::Nb(_)) { if !matches!(&v, Val::Nb(n) if n.cst() == Some(0.0)) { opts.push(k); } continue; }
            opts.push(match v { Val::Txt(t) => format!("{k}={{{t}}}"), Val::Nb(n) => format!("{k}={}", arg(&n)), Val::Pt(p) => format!("{k}={{{}}}", coord(&p)), Val::Plage(p, q) => format!("{k}={{{}:{}}}", chiffres(self.fixe(&p, e.lieu)?), chiffres(self.fixe(&q, e.lieu)?)), Val::Rate => continue, _ => return faute(NATURE, e.lieu, "Ce réglage attend un texte ou un nombre.", "") });
        }
        let vue = if s.nom == "solide" { Some((tour.unwrap_or(c(30.0)), haut.unwrap_or(c(20.0)))) } else { None };
        Ok(Val::Obj(Obj::Schema { cmd: s.cmd, args, opts: opts.join(","), avance: s.avance(), place, vue }.into()))
    }
}

/// Un nombre entre 0 et 1, toujours le même pour le même rang.
fn hasard(k: f64) -> f64 {
    let mut z = ((k * 4096.0).round() as i64 as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}
