//! La figure, écrite en TikZ : cadre, réglages, étapes, puis les objets, du fond vers le devant.

use crate::arbre::Aspect;
use crate::avis::{CHEVAUCHE, HORS_CADRE};
use crate::nombre::{N, P, c, chiffres, ecart, etire, fois, moins, norme, plus, polaire, somme, sur, var};
use crate::objets::{Obj, arg, coord, ev, unitaire};
use crate::sens::{Def, Elem, Scene, fusionne, nom_du_point};
use std::collections::{HashMap, HashSet};

type Etat = HashMap<String, f64>;
const COTES: [(&str, f64); 8] = [("above right", 45.0), ("above", 90.0), ("above left", 135.0), ("right", 0.0), ("left", 180.0), ("below", 270.0), ("below left", 225.0), ("below right", 315.0)];

fn lire(e: &Etat) -> impl Fn(&str) -> f64 + '_ {
    |n| e.get(n).copied().unwrap_or(f64::NAN)
}
/// Le côté le plus proche d'une direction.
fn cote(v: [f64; 2]) -> &'static str {
    let a = v[1].atan2(v[0]).to_degrees();
    COTES.iter().min_by(|x, y| ecart_angle(x.1, a).total_cmp(&ecart_angle(y.1, a))).map_or("above", |x| x.0)
}
fn ecart_angle(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}
/// Les commandes `\nom` d'un texte TikZ.
fn commandes(t: &str) -> impl Iterator<Item = &str> {
    t.split('\\').skip(1).map(|s| &s[..s.find(|ch: char| !ch.is_ascii_alphabetic()).unwrap_or(s.len())]).filter(|s| !s.is_empty())
}
/// Les points `(nom)` d'un texte TikZ.
fn points_nommes(t: &str) -> impl Iterator<Item = &str> {
    t.split('(').skip(1).filter_map(|s| s.split_once(')').map(|x| x.0)).filter(|s| !s.is_empty() && s.chars().all(|ch| ch.is_ascii_alphabetic()))
}

struct Dessin {
    s: Scene,
    cadre: [f64; 4],
    /// Dixième de la largeur de la figure : la taille d'un codage.
    u: f64,
    fin: Etat,
    /// (couche, rang, conditions, texte)
    sortie: Vec<(u8, usize, Vec<String>, String)>,
}

pub fn ecrit(s: Scene) -> (String, Scene) {
    let mut fin = s.etat.clone();
    s.rafraichis(&mut fin);
    let mut d = Dessin { s, cadre: [0.0; 4], u: 1.0, fin, sortie: Vec::new() };
    d.cadrer();
    d.controle();
    let elems = std::mem::take(&mut d.s.elems);
    for (i, e) in elems.iter().enumerate() { d.element(i, e, &elems); }
    for (i, t) in std::mem::take(&mut d.s.bruts) { d.sortie.push((2, i, Vec::new(), t)); }
    d.s.elems = elems;
    d.assemble()
}

impl Dessin {
    /// Tous les moments utiles : le départ, chaque fin d'étape, et les bouts des curseurs.
    fn moments(&self) -> Vec<Etat> {
        let mut l: Vec<Etat> = self.s.initial.iter().chain(&self.s.etats).map(|e| { let mut f = self.fin.clone(); f.extend(e.iter().map(|(k, v)| (k.clone(), *v))); self.s.rafraichis(&mut f); f }).collect();
        for d in &self.s.directives {
            if let Some((k, r)) = d.strip_prefix("%! curseur ").and_then(|r| r.split_once(" = ")) && let Some(b) = r.split(['[', ']']).nth(1) {
                let q: Vec<f64> = b.split(':').filter_map(|x| x.parse().ok()).collect();
                for i in 0..=4 { if q.len() >= 2 { let mut f = self.fin.clone(); f.insert(k.into(), q[0] + (q[1] - q[0]) * f64::from(i) / 4.0); self.s.rafraichis(&mut f); l.push(f); } }
            }
        }
        l
    }
    fn cadrer(&mut self) {
        let mut b = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
        for m in self.moments() {
            let l = lire(&m);
            for e in &self.s.elems {
                for q in std::iter::once(&e.obj).chain(e.mues.iter().map(|x| &x.0)).flat_map(|o| o.etendue(&l)) {
                    if q[0].is_finite() && q[1].is_finite() { b = [b[0].min(q[0]), b[1].max(q[0]), b[2].min(q[1]), b[3].max(q[1])]; }
                }
            }
        }
        if !b.iter().all(|x| x.is_finite()) { b = [-1.0, 1.0, -1.0, 1.0]; }
        let m = (0.09 * (b[1] - b[0]).max(b[3] - b[2])).clamp(0.45, 40.0);
        self.cadre = self.s.vue.unwrap_or([b[0] - m, b[1] + m, b[2] - m, b[3] + m]);
        self.u = ((self.cadre[1] - self.cadre[0]).max(self.cadre[3] - self.cadre[2]) / 10.0).max(0.02);
    }
    /// Ce qu'un programme qui se compile peut encore rater : sortir du cadre, écrire deux textes l'un sur l'autre.
    fn controle(&mut self) {
        let moments = self.moments();
        let [x0, x1, y0, y1] = self.cadre;
        let m = 0.02 * (x1 - x0).max(y1 - y0);
        let vu = |e: &Elem, f: &Etat| {
            let q = |n: &str| f.get(n).copied().unwrap_or(1.0);
            e.app.as_ref().is_none_or(|a| q(&a.1) > 0.0) && e.absent.as_ref().is_none_or(|z| q(z) < 1.0) && e.garde.iter().all(|g| q(g) != 0.0) && !e.eclat
        };
        let mut avis = Vec::new();
        for (i, e) in self.s.elems.iter().enumerate() {
            let sans_fin = matches!(*e.obj, Obj::Courbe(..) | Obj::Aire(..) | Obj::Droite(..) | Obj::Demi(..) | Obj::Schema { .. });
            if self.s.vue.is_some() && !sans_fin && moments.iter().any(|f| vu(e, f) && e.obj.etendue(&lire(f)).iter().any(|p| p[0] < x0 - m || p[0] > x1 + m || p[1] < y0 - m || p[1] > y1 + m)) {
                avis.push((HORS_CADRE, e.lieu, "Une partie de cet objet sort du cadre.", "Agrandissez « vue », ou limitez le réglage qui l’y conduit."));
            }
            let Obj::Texte(..) = &*e.obj else { continue };
            for a in &self.s.elems[..i] {
                if !matches!(&*a.obj, Obj::Texte(..)) || a.aspect.position != e.aspect.position { continue; }
                /* deux boîtes qui se recouvrent franchement, au même moment */
                if moments.iter().any(|f| vu(e, f) && vu(a, f) && {
                    let l = lire(f);
                    let (p, q) = (a.obj.etendue(&l), e.obj.etendue(&l));
                    p[0][0] + 0.15 < q[1][0] && q[0][0] + 0.15 < p[1][0] && p[0][1] + 0.12 < q[1][1] && q[0][1] + 0.12 < p[1][1]
                }) { avis.push((CHEVAUCHE, e.lieu, "Ce texte en recouvre un autre.", "Écartez-les, ou cachez le premier avant d’écrire le second.")); break; }
            }
        }
        for (code, l, t, a) in avis { self.s.conseille(code, l, t.into(), a.into()); }
    }
    /// Un rayon de point, accordé à la taille de la figure.
    fn rayon(&self, r: f64) -> String {
        format!("{}pt", chiffres((r * self.u.clamp(0.1, 2.5) * 100.0).round() / 100.0))
    }
    /// Les parties d'une courbe fixe qui passent dans le cadre : l'hyperbole et la tangente n'ont pas de trait parasite.
    /// Une courbe qui finit le long de l'axe des abscisses y mêlerait son nom aux graduations :
    /// on remonte alors jusqu'à un endroit dégagé, et l'on écrit du côté creux.
    fn loin_des_axes(&self, y: &N, a: &N, b: &N) -> Option<(f64, &'static str)> {
        self.s.repere.as_ref()?;
        let m = self.morceaux(y, a, b)?;
        let g = |x: f64| y.eval(&|_| x);
        let u = self.u;
        if g(m.last()?.1).abs() > 0.6 * u { return None; }
        m.iter().rev().find_map(|&(d, f)| {
            let t = (0..=60).map(|i| f - (f - d) * f64::from(i) / 60.0).find(|&t| t.abs() > 0.6 * u && g(t).abs() > 0.8 * u && self.cadre[1] - t > 1.4 * u && self.cadre[3] - g(t) > u && g(t) - self.cadre[2] > u)?;
            let (h, v) = (0.05 * u, g(t));
            let (creux, monte) = (g(t - h) + g(t + h) - 2.0 * v >= 0.0, g(t + h) >= v);
            Some(((t * 1000.0).round() / 1000.0, match (creux, monte) { (true, true) => "above left", (true, false) => "above right", (false, true) => "below right", (false, false) => "below left" }))
        })
    }
    fn morceaux(&self, y: &N, a: &N, b: &N) -> Option<Vec<(f64, f64)>> {
        let mut fixe = true;
        y.variables(&mut |v| fixe &= &**v == "x");
        let (Some(a), Some(b), true) = (a.cst(), b.cst(), fixe && self.s.vue.is_some()) else { return None };
        let (bas, haut) = (self.cadre[2], self.cadre[3]);
        let dedans = |x: f64| (bas..=haut).contains(&y.eval(&|_| x));
        let m = 480;
        let x = |i: i32| a + (b - a) * f64::from(i) / f64::from(m);
        let bord = |mut d: f64, mut h: f64| { for _ in 0..40 { let t = 0.5 * (d + h); if dedans(t) { d = t; } else { h = t; } } (d * 1e5).round() / 1e5 };
        let (mut r, mut debut) = (Vec::new(), None);
        for i in 0..=m {
            match (dedans(x(i)), debut) {
                (true, None) => debut = Some(if i == 0 { a } else { bord(x(i), x(i - 1)) }),
                (false, Some(d)) => { r.push((d, bord(x(i - 1), x(i)))); debut = None; }
                _ => {}
            }
        }
        if let Some(d) = debut { r.push((d, b)); }
        r.retain(|(d, f)| f - d > (b - a) * 1e-3);
        Some(r)
    }
    /// Une courbe qui dépend d'un réglage peut sortir du cadre : on la coupe au bord.
    fn cadre_utile(&self, o: &Obj) -> bool {
        self.s.vue.is_some() && match o { Obj::Courbe(x, y, a, b) => *x == var("x") && self.morceaux(y, a, b).is_none(), Obj::Aire(..) => true, _ => false } && {
            let [x0, x1, y0, y1] = self.cadre;
            self.s.interactif() || self.moments().iter().any(|m| o.etendue(&lire(m)).iter().any(|p| !(x0..=x1).contains(&p[0]) || !(y0..=y1).contains(&p[1])))
        }
    }
    fn anime(&self) -> bool {
        !self.s.etapes.is_empty() || self.s.interactif()
    }

    /* ---------- chemins ---------- */
    fn pt(&self, p: &P) -> String {
        self.s.nomme_point(p)
    }
    /// Une droite va d'un bord à l'autre du cadre.
    fn traverse(&mut self, a: &P, b: &P, demi: bool) -> (P, P) {
        let k = self.cadre;
        if let ([Some(x), Some(y)], [Some(z), Some(w)]) = (a.clone().map(|n| n.cst()), b.clone().map(|n| n.cst())) {
            let v = [z - x, w - y];
            let (mut t0, mut t1) = (if demi { 0.0 } else { f64::NEG_INFINITY }, f64::INFINITY);
            for (p, d, m, n) in [(x, v[0], k[0], k[1]), (y, v[1], k[2], k[3])] {
                if d.abs() < 1e-12 { continue; }
                let (i, j) = ((m - p) / d, (n - p) / d);
                t0 = t0.max(i.min(j));
                t1 = t1.min(i.max(j));
            }
            if t1 > t0 { return ([c(x + v[0] * t0), c(y + v[1] * t0)], [c(x + v[0] * t1), c(y + v[1] * t1)]); }
            return (a.clone(), b.clone());
        }
        let u = self.s.pose_p(unitaire(a, b));
        let m = [c((k[0] + k[1]) / 2.0), c((k[2] + k[3]) / 2.0)];
        let r = c(((k[1] - k[0]).hypot(k[3] - k[2]) / 2.0 * 1000.0).round() / 1000.0);
        let t = self.s.pose(crate::nombre::scal(&ecart(a, &m), &u));
        let p = if demi { a.clone() } else { self.s.pose_p(somme(a, &etire(&moins(&t, &r), &u))) };
        let q = self.s.pose_p(somme(a, &etire(&if demi { N::f("max", vec![plus(&t, &r), c(0.0)]) } else { plus(&t, &r) }, &u)));
        (p, q)
    }
    fn chemin(&mut self, o: &Obj) -> String {
        match o {
            Obj::Point(p) => format!("{} circle ({})", self.pt(p), self.rayon(2.3)),
            Obj::Segment(a, b) | Obj::Fleche(a, b) => format!("{} -- {}", self.pt(a), self.pt(b)),
            Obj::Droite(a, b) => { let (a, b) = self.traverse(a, b, false); format!("{} -- {}", coord(&a), coord(&b)) }
            Obj::Demi(a, b) => { let (_, q) = self.traverse(a, b, true); format!("{} -- {}", self.pt(a), coord(&q)) }
            Obj::Cercle(p, r) => format!("{} circle ({})", self.pt(p), arg(r)),
            Obj::Ellipse(p, a, b) => format!("{} ellipse ({} and {})", self.pt(p), arg(a), arg(b)),
            Obj::Arc(p, r, a, b) => { let d = self.s.pose_p(polaire(p, r, a)); format!("{} arc ({}:{}:{})", coord(&d), arg(a), arg(b), arg(r)) }
            Obj::Poly(p, f) => format!("{}{}", p.iter().map(|p| self.pt(p)).collect::<Vec<_>>().join(" -- "), if *f { " -- cycle" } else { "" }),
            Obj::Courbe(x, y, a, b) if *x == var("x") && self.morceaux(y, a, b).is_some_and(|m| !m.is_empty()) => {
                self.morceaux(y, a, b).unwrap_or_default().iter().map(|(a, b)| format!("plot[domain={}:{},samples=90] (\\x,{{{}}})", chiffres(*a), chiffres(*b), y.ecrit())).collect::<Vec<_>>().join(" ")
            }
            Obj::Courbe(x, y, a, b) => format!("plot[domain={}:{},samples=90] ({},{{{}}})", arg(a), arg(b), if *x == var("x") { "\\x".into() } else { format!("{{{}}}", x.ecrit()) }, y.ecrit()),
            Obj::Aire(f, g, a, b) => {
                let retour = if let Some(y) = g.cst() { format!("{} -- {}", coord(&[b.clone(), c(y)]), coord(&[a.clone(), c(y)])) } else { format!("plot[domain={}:{},samples=70] (\\x,{{{}}})", arg(b), arg(a), g.ecrit()) };
                format!("plot[domain={}:{},samples=70] (\\x,{{{}}}) -- {retour} -- cycle", arg(a), arg(b), f.ecrit())
            }
            Obj::Angle(a, o, b, droit) => {
                if *droit {
                    let r = c(0.24 * self.u.max(0.3));
                    let (x, y) = (etire(&r, &unitaire(o, a)), etire(&r, &unitaire(o, b)));
                    let (p, q) = (self.s.pose_p(somme(o, &x)), self.s.pose_p(somme(o, &y)));
                    let m = self.s.pose_p(somme(&p, &y));
                    return format!("{} -- {} -- {}", coord(&p), coord(&m), coord(&q));
                }
                let (r, d, t) = self.secteur(a, o, b);
                let p = self.s.pose_p(polaire(o, &r, &d));
                format!("{} arc ({}:{}:{})", coord(&p), arg(&d), arg(&plus(&d, &t)), arg(&r))
            }
            Obj::Egaux(s, n) => {
                let (h, pas) = (0.11 * self.u.max(0.3), 0.075 * self.u.max(0.3));
                let mut r = Vec::new();
                for (a, b) in s {
                    let u = self.s.pose_p(unitaire(a, b));
                    let m = self.s.pose_p(etire(&c(0.5), &somme(a, b)));
                    let v = [plus(&fois(&c(0.3 * h), &u[0]), &fois(&c(-h), &u[1])), plus(&fois(&c(0.3 * h), &u[1]), &fois(&c(h), &u[0]))];
                    for i in 0..*n {
                        let k = somme(&m, &etire(&c((f64::from(i) - (f64::from(*n) - 1.0) / 2.0) * pas), &u));
                        r.push(format!("{} -- {}", coord(&somme(&k, &v.clone().map(N::oppose))), coord(&somme(&k, &v))));
                    }
                }
                r.join(" ")
            }
            _ => String::new(),
        }
    }
    /// Rayon, départ et ouverture d'une marque d'angle, en degrés.
    fn secteur(&mut self, a: &P, o: &P, b: &P) -> (N, N, N) {
        let l = lire(&self.fin);
        let (x, y) = (norme(&ecart(o, a)).eval(&l), norme(&ecart(o, b)).eval(&l));
        let r = (0.55 * self.u).min(0.45 * x.min(y));
        let r = c((if r.is_finite() { r } else { 0.5 } * 1000.0).round() / 1000.0);
        let d = self.s.pose(crate::nombre::cap(&ecart(o, a)));
        (r, d, self.s.tour_de(a, o, b))
    }

    /* ---------- objets ---------- */
    fn element(&mut self, rang: usize, e: &Elem, tous: &[Elem]) {
        if e.eclat {
            let t = self.chemin(&e.obj);
            for (_, q) in &e.attention { self.sortie.push((3, rang, e.garde.clone(), format!("\\draw[orange,line width=3.4pt,opacity=.5,passe=\\{q}] {t};"))); }
            return;
        }
        /* chaque transformation est un tronçon : l'objet i devient l'objet i + 1 */
        let mut a = e.aspect.clone();
        let n = e.mues.len().max(1);
        for i in 0..n {
            let o = if i == 0 { e.obj.clone() } else { e.mues[i - 1].0.clone() };
            if i > 0 { let mut b = e.mues[i - 1].1.clone(); b.sans_nom = false; fusionne(&mut a, &b); }
            let mut op = Vec::new();
            if i > 0 { op.push(N::op(">", var(&e.mues[i - 1].2), c(0.0))); }
            if let Some(m) = e.mues.get(i + 1) { op.push(N::op("<=", var(&m.2), c(0.0))); }
            if let Some(z) = &e.absent { op.push(moins(&c(1.0), &var(z))); }
            let mue = e.mues.get(i).map(|m| (m.0.clone(), m.1.clone(), m.2.clone()));
            self.troncon(rang, e, &o, &a, op, mue.as_ref().map(|m| (&*m.0, &m.1, m.2.as_str())), i == 0, tous);
        }
    }
    fn teinte(&mut self, a: &Aspect, e: &Elem, vers: Option<(&Aspect, &str)>, defaut: &str) -> String {
        let mut s = a.couleur.clone().unwrap_or_else(|| defaut.into());
        let suite = e.teintes.iter().map(|(t, q)| (t.clone(), q.clone())).chain(vers.and_then(|(b, q)| b.couleur.clone().filter(|x| *x != s).map(|x| (x, q.to_string()))));
        for (t, q) in suite {
            let m = self.s.pose(moins(&c(100.0), &fois(&c(100.0), &var(&q))));
            if s.matches('!').count() % 2 == 1 { s.push_str("!white"); }
            s = format!("{s}!{}!{}", m.ecrit(), t.split('!').next().unwrap_or("black"));
        }
        s
    }
    fn opacite(op: &[N]) -> Option<String> {
        let n = op.iter().fold(c(1.0), |s, x| fois(&s, x));
        (n != c(1.0)).then(|| format!("opacity={}", arg(&n)))
    }
    #[allow(clippy::too_many_arguments)]
    fn troncon(&mut self, rang: usize, e: &Elem, o: &Obj, a: &Aspect, mut op: Vec<N>, mue: Option<(&Obj, &Aspect, &str)>, premier: bool, tous: &[Elem]) {
        let geste = if premier { e.app.as_ref().map(|(g, q)| (*g, q.clone())) } else { None };
        /* une surface prend aussi la couleur de « rempli en … » */
        let defaut = match o { Obj::Aire(..) => a.rempli.clone().flatten().unwrap_or_else(|| "blue".into()), _ => "black".into() };
        let col = self.teinte(a, e, mue.map(|m| (m.1, m.2)), &defaut);
        let mut g: Vec<String> = Vec::new();
        /* le nom d'un objet paraît quand son trait est presque fini */
        let mut nom_op = op.clone();
        if let Some((k, q)) = &geste {
            let v = var(q);
            let texte = matches!(o, Obj::Texte(..));
            match (*k, o) {
                ("montre", _) | (_, Obj::Schema { .. } | Obj::Cote(..)) => { if texte { g.push(format!("monte=\\{q}")); } else { op.push(v.clone()); } }
                (_, Obj::Texte(..)) => g.push(format!("ecris=\\{q}")),
                (_, Obj::Point(_)) | ("pousse", _) => g.push(format!("pousse=\\{q}")),
                (_, Obj::Aire(..)) => {}
                _ => g.push(format!("trace=\\{q}")),
            }
            nom_op.push(if *k == "montre" || matches!(o, Obj::Point(_)) { v } else { N::f("max", vec![c(0.0), moins(&fois(&c(3.0), &v), &c(2.0))]) });
        }
        for (k, q) in &e.attention {
            g.push(match (*k, o) { ("souligne", Obj::Texte(..)) => format!("souligne=\\{q}"), ("entoure", Obj::Texte(..)) => format!("cerne=\\{q}"), _ => format!("flash=\\{q}") });
        }
        let garde = e.garde.clone();
        let epais = |d: &'static str| a.trait_.unwrap_or(d);
        let opts = |g: &[String], d: &str, op: &[N]| { let mut l = vec![col.clone()]; if !d.is_empty() { l.push(d.into()); } if let Some(t) = a.tirets { l.push(t.into()); } if let Some(f) = a.fleche { l.push(f.into()); } l.extend(g.iter().cloned()); l.extend(Self::opacite(op)); l.join(",") };
        let coupe = self.cadre_utile(o).then(|| { let k = self.cadre.map(chiffres); format!("\\begin{{scope}}\\clip ({},{}) rectangle ({},{});\n", k[0], k[2], k[1], k[3]) });
        let pousse = |s: &mut Self, couche: u8, t: String| s.sortie.push((couche, rang, garde.clone(), match &coupe { Some(k) => format!("{k}{t}\n\\end{{scope}}"), None => t }));
        match o {
            Obj::Point(p) => {
                let r = self.rayon(if a.trait_ == Some("very thick") { 3.2 } else { 2.3 });
                let mut l = vec![col.clone()];
                l.extend(g);
                l.extend(Self::opacite(&op));
                pousse(self, 4, format!("\\fill[{}] {} circle ({r});", l.join(","), self.pt(p)));
                let texte = if a.sans_nom { None } else { a.nom.as_ref().map(|n| n.0.clone()).or_else(|| e.nom.as_deref().map(nom_du_point)) };
                if let Some(t) = texte {
                    let cote = a.position.unwrap_or_else(|| self.cote_libre(p, tous));
                    let mut l = vec![col.clone(), cote.to_string()];
                    l.extend(Self::opacite(&nom_op));
                    pousse(self, 5, format!("\\node[{}] at {} {{{t}}};", l.join(","), self.pt(p)));
                }
                return;
            }
            Obj::Texte(t, p) => {
                let mut l = vec![col.clone()];
                if let Some(c) = a.position { l.push(c.into()); }
                if a.trait_ == Some("very thick") || a.trait_ == Some("ultra thick") { l.push("font=\\large".into()); }
                l.extend(g);
                l.extend(Self::opacite(&op));
                let mut ou = self.pt(p);
                if let Some((Obj::Texte(t2, p2), _, q)) = mue {
                    l.push(format!("devient={{{t2}:\\{q}}}"));
                    if p2 != p { let v = somme(p, &etire(&var(q), &ecart(p, p2))); ou = coord(&self.s.pose_p(v)); }
                }
                pousse(self, 5, format!("\\node[{}] at {ou} {{{t}}};", l.join(",")));
                return;
            }
            Obj::Schema { cmd, args, opts, avance, place, vue } => {
                let mut l = Vec::new();
                if let Some(p) = place { l.push(format!("shift={{{}}}", coord(p))); }
                if let Some((t, h)) = vue { l.push(format!("3d view={{{}}}{{{}}}", t.ecrit(), h.ecrit())); }
                l.extend(Self::opacite(&op));
                let mut o = opts.clone();
                if *avance && let Some(q) = &e.avance { if !o.is_empty() { o.push(','); } o.push_str(&format!("avance=\\{q}")); }
                /* une zone prend la couleur demandée et passe sous les traits */
                let zone = matches!(&**cmd, "region" | "venn");
                if zone && let Some(t) = a.rempli.clone().flatten().or_else(|| a.couleur.clone()) {
                    if !o.is_empty() { o.push(','); }
                    o.push_str(&if t.contains('!') { format!("fill={t}") } else { format!("fill={t}!18") });
                }
                if &**cmd == "implicite" {
                    for x in [a.couleur.as_deref(), a.trait_].into_iter().flatten() {
                        if !o.is_empty() { o.push(','); }
                        o.push_str(x);
                    }
                }
                let corps = format!("\\{cmd}{}{args}", if o.is_empty() { String::new() } else { format!("[{o}]") });
                pousse(self, if zone { 0 } else { 2 }, if l.is_empty() { corps } else { format!("\\begin{{scope}}[{}]\n{corps}\n\\end{{scope}}", l.join(",")) });
                return;
            }
            Obj::Cote(p, q, t) => {
                let corps = format!("\\cote{{{}}}{{{}}}{{{t}}}", self.pt(p), self.pt(q));
                pousse(self, 3, match Self::opacite(&op) { Some(x) => format!("\\begin{{scope}}[{x}]\n{corps}\n\\end{{scope}}"), None => corps });
                return;
            }
            Obj::Accolade(p, q, t) => {
                let l = opts(&g, epais("semithick"), &op);
                pousse(self, 3, format!("\\draw[{l},decorate,decoration={{brace,amplitude=5pt,raise=2pt}}] {} -- {};", self.pt(p), self.pt(q)));
                if !t.is_empty() {
                    let (m, v) = { let l = lire(&self.fin); (self.s.pose_p(etire(&c(0.5), &somme(p, q))), ev(&ecart(p, q), &l)) };
                    let mut l = vec![col.clone(), format!("{}=9pt", cote([-v[1], v[0]]))];
                    l.extend(Self::opacite(&nom_op));
                    pousse(self, 5, format!("\\node[{}] at {} {{{t}}};", l.join(","), coord(&m)));
                }
                return;
            }
            Obj::Aire(f, h, x, y) => {
                /* la surface se remplit de gauche à droite */
                let y = match &geste { Some((k, q)) if *k != "montre" => self.s.pose(plus(x, &fois(&var(q), &moins(y, x)))), _ => y.clone() };
                let t = self.chemin(&Obj::Aire(f.clone(), h.clone(), x.clone(), y));
                let mut l = vec![if a.couleur.as_deref().unwrap_or(&defaut).contains('!') { col.clone() } else { format!("{col}!18") }];
                l.extend(g);
                l.extend(Self::opacite(&op));
                pousse(self, 0, format!("\\fill[{}] {t};", l.join(",")));
            }
            _ => {
                let d = match o { Obj::Angle(..) | Obj::Egaux(..) => "semithick", Obj::Droite(..) | Obj::Demi(..) if col == "gray" => "semithick", _ => "thick" };
                let t = self.chemin(o);
                if let Some((o2, _, q)) = mue { let t2 = self.chemin(o2); g.push(format!("devient={{{t2}:\\{q}}}")); }
                let mut l = opts(&g, epais(d), &op);
                if matches!(o, Obj::Fleche(..)) && a.fleche.is_none() { l.push_str(",->"); }
                let fond = a.rempli.as_ref().map(|c| c.clone().map_or_else(|| if col.contains('\\') || col == "black" { "black!7".to_string() } else { format!("{}!12", col.split('!').next().unwrap_or("blue")) }, |c| if c.contains('!') { c } else { format!("{c}!14") }));
                if let Obj::Angle(p, s, q, false) = o && let Some(f) = &fond {
                    /* le secteur est plein, seul son arc est tracé */
                    let (r, x, w) = self.secteur(p, s, q);
                    let v = match &geste { Some((k, q)) if *k != "montre" => self.s.pose(fois(&w, &var(q))), _ => w };
                    let b = self.s.pose_p(polaire(s, &r, &x));
                    pousse(self, 1, format!("\\fill[{}] {} -- {} arc ({}:{}:{}) -- cycle;", std::iter::once(f.clone()).chain(Self::opacite(&op)).collect::<Vec<_>>().join(","), self.pt(s), coord(&b), arg(&x), arg(&plus(&x, &v)), arg(&r)));
                    pousse(self, 2, format!("\\draw[{l}] {t};"));
                } else {
                    let couche = match o { Obj::Poly(..) | Obj::Cercle(..) | Obj::Ellipse(..) if fond.is_some() => 1, Obj::Angle(..) => 1, _ => 2 };
                    pousse(self, couche, match fond { Some(f) => format!("\\filldraw[{l},fill={f}] {t};"), None => format!("\\draw[{l}] {t};") });
                }
                /* souligner un trait : un passage de lumière au-dessus */
                for (_, q) in e.attention.iter().filter(|x| x.0 == "souligne") { let t = self.chemin(o); pousse(self, 3, format!("\\draw[orange,line width=3.4pt,opacity=.45,passe=\\{q}] {t};")); }
            }
        }
        /* le nom d'une ligne, d'une courbe ou d'un angle */
        let Some((t, _)) = a.nom.clone() else { return };
        let mut l = vec![col.clone()];
        let ou = if let Obj::Angle(p, s, q, _) = o {
            let (r, d, w) = self.secteur(p, s, q);
            let r = c(r.cst().unwrap_or(0.5) + 0.32 * self.u.max(0.3));
            self.s.pose_p(polaire(s, &r, &plus(&d, &sur(&w, &c(2.0)))))
        } else {
            let Some((mut p, v)) = o.ancre() else { return };
            let mut bout = None;
            match o {
                /* au bout de la courbe, du côté que la courbe laisse libre */
                Obj::Courbe(x, y, a, b) if *x == var("x") => if let Some((t, cote)) = self.loin_des_axes(y, a, b) {
                    p = [c(t), y.remplace("x", &c(t))];
                    bout = Some(cote);
                } else if let Some((_, f)) = self.morceaux(y, a, b).and_then(|m| m.last().copied()) {
                    let g = |x: f64| y.eval(&|_| x);
                    let monte = g(f) >= g(f - 0.02 * self.u);
                    p = [c(f), y.remplace("x", &c(f))];
                    let au_bord = self.cadre[1] - f < 1.1 * self.u;
                    let sort = (g(f) - self.cadre[2]).min(self.cadre[3] - g(f)) < 0.6 * self.u;
                    bout = Some(match (au_bord, sort, monte) { (true, _, true) => "above left", (true, _, false) => "below left", (false, true, true) => "below right", (false, true, false) => "above right", _ => "right" });
                } else if self.s.vue.is_some() {
                    /* une courbe mobile : le point le plus à droite qui reste dans le cadre à tout moment */
                    let m = self.moments();
                    let lf = lire(&self.fin);
                    let (d, f) = (a.eval(&lf), b.eval(&lf));
                    let (bas, haut) = (self.cadre[2] + 0.6 * self.u, self.cadre[3] - 0.6 * self.u);
                    let dehors = |t: f64| m.iter().filter(|e| { let l = lire(e); let v = y.eval(&|n| if n == "x" { t } else { l(n) }); !(bas..=haut).contains(&v) }).count();
                    let t = (0..=40).map(|i| f - (f - d) * f64::from(i) / 40.0 - 0.02 * self.u).min_by_key(|t| dehors(*t)).unwrap_or(f);
                    p = [c((t * 1000.0).round() / 1000.0), y.remplace("x", &c((t * 1000.0).round() / 1000.0))];
                    if self.cadre[1] - f < 1.1 * self.u && f - t < 0.5 * self.u { bout = Some("above left"); }
                },
                Obj::Droite(a, b) | Obj::Demi(a, b) => {
                    let u = unitaire(a, b);
                    p = if a.iter().chain(b).all(|n| n.cst().is_some()) { let (_, q) = self.traverse(a, b, matches!(o, Obj::Demi(..))); somme(&q, &etire(&c(-0.7 * self.u), &u)) } else { somme(b, &etire(&c(0.9 * self.u), &u)) };
                }
                _ => {}
            }
            let place = a.position.map(str::to_string).or_else(|| {
                let lr = lire(&self.fin);
                if matches!(o, Obj::Courbe(..)) { return Some(bout.unwrap_or("right").into()); }
                let v = ev(&v?, &lr);
                /* du côté opposé au centre de la figure */
                let k = ev(&p, &lr);
                let m = [(self.cadre[0] + self.cadre[1]) / 2.0, (self.cadre[2] + self.cadre[3]) / 2.0];
                let n = [-v[1], v[0]];
                let s = if (k[0] - m[0]) * n[0] + (k[1] - m[1]) * n[1] >= -1e-9 { 1.0 } else { -1.0 };
                Some(cote([s * n[0], s * n[1]]).into())
            });
            l.extend(place);
            self.s.pose_p(p)
        };
        l.extend(Self::opacite(&nom_op));
        self.sortie.push((5, rang, garde, format!("\\node[{}] at {} {{{t}}};", l.join(","), coord(&ou))));
    }
    /// Le côté où aucun trait ne part du point.
    fn cote_libre(&self, p: &P, tous: &[Elem]) -> &'static str {
        let l = lire(&self.fin);
        let q = ev(p, &l);
        let v: Vec<f64> = tous.iter().flat_map(|e| e.obj.directions(q, &l)).filter(|v| v[0].is_finite() && v[1].is_finite()).map(|v| v[1].atan2(v[0]).to_degrees()).collect();
        if v.is_empty() { return "above right"; }
        let note = |a: f64| v.iter().map(|b| ecart_angle(a, *b)).fold(180.0, f64::min);
        COTES.iter().rev().max_by(|x, y| (note(x.1).min(120.0)).total_cmp(&note(y.1).min(120.0))).map_or("above right", |x| x.0)
    }

    /* ---------- assemblage ---------- */
    fn assemble(mut self) -> (String, Scene) {
        self.sortie.sort_by_key(|x| (x.0, x.1));
        let s = &self.s;
        let place: HashMap<&str, usize> = s.defs.iter().enumerate().map(|(i, d)| (match d { Def::Nb(n, _) | Def::Pt(n, _) => n.as_str(), }, i)).collect();
        let points: HashMap<&str, usize> = s.defs.iter().enumerate().filter_map(|(i, d)| if let Def::Pt(n, _) = d { Some((n.as_str(), i)) } else { None }).collect();
        /* tout ce dont un texte dépend, de proche en proche */
        let depend = |t: &str| {
            let mut vus: HashSet<usize> = HashSet::new();
            let mut a: Vec<usize> = commandes(t).filter_map(|n| place.get(n)).chain(points_nommes(t).filter_map(|n| points.get(n))).copied().collect();
            while let Some(i) = a.pop() {
                if !vus.insert(i) { continue; }
                let mut f = |v: &std::rc::Rc<str>| if let Some(j) = place.get(&**v) { a.push(*j); };
                match &s.defs[i] { Def::Nb(_, n) => n.variables(&mut f), Def::Pt(_, p) => { p[0].variables(&mut f); p[1].variables(&mut f); } }
            }
            vus
        };
        let mut utiles: HashSet<usize> = HashSet::new();
        let mut corps: Vec<String> = Vec::new();
        for (_, _, gardes, t) in &self.sortie {
            let mut g: Vec<String> = Vec::new();
            for x in gardes { if !g.contains(x) { g.push(x.clone()); } }
            let v = depend(t);
            let mut ordre: Vec<_> = v.iter().copied().collect();
            ordre.sort_unstable();
            for i in ordre { let n = match &s.defs[i] { Def::Nb(n, _) | Def::Pt(n, _) => n }; if let Some(k) = s.existe.get(n) && !g.contains(k) { g.push(k.clone()); } }
            for k in &g { utiles.extend(depend(&format!("\\{k}"))); }
            utiles.extend(v);
            corps.push(format!("{}{t}{}", g.iter().map(|k| format!("\\ifnum\\{k}=1 ")).collect::<String>(), "\\fi".repeat(g.len())));
        }
        /* les réglages, les lectures et les missions lisent des valeurs calculées hors du dessin */
        let tete: Vec<String> = s.directives.iter().chain(&s.suite).cloned().collect();
        let dehors: HashSet<usize> = tete.iter().flat_map(|t| depend(t)).collect();
        let supports: HashSet<usize> = s.directives.iter().filter(|d| d.contains(" sur ")).flat_map(|d| { let m: Vec<&str> = d.split(' ').collect(); let q: Vec<usize> = m.iter().filter_map(|x| points.get(x).copied()).collect(); q }).collect();
        for i in &supports { utiles.insert(*i); if let Def::Pt(_, p) = &s.defs[*i] { utiles.extend(depend(&coord(p))); } }
        let mut r: Vec<String> = Vec::new();
        if let Some(t) = &s.titre { r.push(format!("%! description {{{t}}}")); }
        let sans_taille = s.elems.iter().any(|e| matches!(*e.obj, Obj::Schema { .. })) || !s.bruts.is_empty() || self.sortie.iter().any(|x| x.3.starts_with("%!"));
        if s.vue.is_some() || (self.anime() && !sans_taille) { let k = self.cadre.map(|x| chiffres((x * 100.0).round() / 100.0)); r.push(format!("%! vue {}:{} {}:{}", k[0], k[1], k[2], k[3])); }
        r.extend(s.directives.iter().cloned());
        for (i, d) in s.defs.iter().enumerate() { if dehors.contains(&i) && let Def::Nb(n, x) = d { r.push(format!("%! calcule {n} = {}", x.ecrit())); } }
        r.extend(s.suite.iter().cloned());
        for (i, e) in s.etapes.iter().enumerate() {
            let depart = if i == 0 { s.depart.iter().map(|(n, v)| format!("{n}={v}")).collect::<Vec<_>>().join(", ") } else { String::new() };
            let temps: Vec<String> = e.temps.iter().map(|t| {
                let v = t.v.iter().map(|(n, x)| format!("{n}={x}")).collect::<Vec<_>>().join(", ");
                let mut q = v;
                if t.r.cascade { q.push_str(" ~cascade"); }
                if let Some(a) = t.r.allure { q.push_str(&format!(" ~{a}")); }
                q.push_str(&format!(" {}s", chiffres(t.r.duree.unwrap_or(t.defaut))));
                q.trim().to_string()
            }).collect();
            let suite = temps.join(" | ");
            r.push(format!("% {} {{{}}}{}", if e.bilan { "bilan" } else { "etape" }, e.texte, if i == 0 && !(depart.is_empty() && suite.is_empty()) { format!(" : {depart} | {suite}") } else if suite.is_empty() { String::new() } else { format!(" : {suite}") }));
        }
        r.extend(s.guides.iter().cloned());
        r.extend(s.repere.iter().cloned());
        let zoom = !s.zooms.is_empty();
        let mut defs: Vec<String> = Vec::new();
        for (i, d) in s.defs.iter().enumerate() {
            if !utiles.contains(&i) { continue; }
            match d {
                Def::Nb(..) if dehors.contains(&i) => {}
                Def::Nb(n, x) if n.starts_with("si") => defs.push(format!("\\pgfmathtruncatemacro{{\\{n}}}{{{}}}", x.ecrit())),
                Def::Nb(n, x) => defs.push(format!("\\pgfmathsetmacro{{\\{n}}}{{{}}}", x.ecrit())),
                Def::Pt(n, p) => defs.push(format!("\\coordinate ({n}) at {};", coord(p))),
            }
        }
        /* chaque zoom est une loupe de plus autour de la figure */
        if zoom { for (p, k, q) in &s.zooms { r.push(format!("\\begin{{scope}}[zoom={{{}:{}}}]", coord(p), plus(&c(1.0), &fois(&moins(k, &c(1.0)), &var(q))).ecrit())); } }
        if zoom && let Some(p) = r.iter().position(|x| x.starts_with("\\repere")) { let x = r.remove(p); r.push(x); }
        r.extend(defs);
        r.extend(corps);
        for _ in &s.zooms { r.push("\\end{scope}".into()); }
        (r.join("\n"), self.s)
    }
}
