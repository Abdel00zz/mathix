//! La peinture d'un objet, réunie : `objet.paint = objet.paint.but(fill=lignes, stroke_width=3)`. Une ligne par
//! sommet ou par point donne sa couleur à chacun ; une seule ligne les peint tous.
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::python::{du, natives};
use crate::langage::tableau::{Forme, Tableau, Type};
use crate::langage::valeurs::{Native, Valeur, dico};
use crate::scene::objet::{Donnees, Id};
use std::rc::Rc;

const CLE: &str = "__paint__";
static CHANGE: &[Native] = natives!["paint.but" => |m, a| {
    let Valeur::Dict(d) = du(m, a, "self")? else { return m.faute("Une peinture est attendue.") };
    let mut l = d.borrow().paires();
    for (k, v) in std::mem::take(&mut a.n) {
        if !matches!(&*k, "fill" | "stroke" | "stroke_width" | "fill_opacity" | "stroke_opacity" | "texture") { return m.faute(format!("La peinture n'a pas de réglage « {k} » : fill, stroke, stroke_width, fill_opacity, stroke_opacity ou texture.")); }
        l.retain(|x| !matches!(&x.0, Valeur::Texte(n) if **n == *k));
        l.push((Valeur::Texte(k), v));
    }
    Ok(dico(l))
}];
fn ligne(c: [f32; 3], a: f64) -> Valeur { Valeur::Tableau(Tableau::new(Forme::new(&[1, 4]).unwrap_or_default(), Type::Reel, vec![f64::from(c[0]), f64::from(c[1]), f64::from(c[2]), a])) }

impl Machine {
    pub fn peinture(&self, i: Id) -> Valeur { dico(vec![(Valeur::Texte(CLE.into()), Valeur::Objet(i))]) }
    /// « peinture.fill », « peinture.but » ; `None` pour un dictionnaire de l'auteur.
    pub fn lit_peinture(&self, o: &Valeur, n: &str) -> Option<Valeur> {
        let Valeur::Dict(d) = o else { return None };
        let d = d.borrow();
        let Some(Valeur::Objet(i)) = d.lit(&Valeur::Texte(CLE.into())) else { return None };
        if n == "but" { return Some(Valeur::Liee(Rc::new((Valeur::Native(&CHANGE[0]), vec![o.clone()], Vec::new())))); }
        if let Some(v) = d.lit(&Valeur::Texte(n.into())) { return Some(v.clone()); }
        // Un groupe a la peinture de son premier tracé.
        let i = if self.monde.o(*i).points.is_empty() { self.monde.traces(*i).first().copied().unwrap_or(*i) } else { *i };
        let o = self.monde.o(i);
        let s = &o.style;
        Some(match n {
            "fill" => match &o.donnees {
                Donnees::Maille(m) if let Some(t) = &m.teintes => Valeur::Tableau(Tableau::new(Forme::new(&[t.len(), 4]).ok()?, Type::Reel, t.iter().flat_map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2]), s.opacite_fond]).collect())),
                Donnees::Nuage(x) if !x.teintes.is_empty() => Valeur::Tableau(Tableau::new(Forme::new(&[x.teintes.len(), 4]).ok()?, Type::Reel, x.teintes.iter().flatten().map(|x| f64::from(*x)).collect())),
                _ => ligne(s.fond, s.opacite_fond),
            },
            "stroke" => ligne(s.trait_, s.opacite),
            "stroke_width" => if let Donnees::Nuage(_) = o.donnees { self.lit_nuage(i, n)? } else { Valeur::Reel(s.epaisseur) },
            "fill_opacity" => Valeur::Reel(s.opacite_fond),
            "stroke_opacity" => Valeur::Reel(s.opacite),
            "texture" => self.lit_nuage(i, "pixel_array").unwrap_or(Valeur::Rien),
            _ => return None,
        })
    }
    /// Pose une peinture sur un objet : ce que l'auteur a changé, ou toute la peinture d'un autre objet.
    pub fn pose_peinture(&mut self, i: Id, v: &Valeur) -> Res<()> {
        let source = if let Valeur::Dict(d) = v { d.borrow().lit(&Valeur::Texte(CLE.into())).cloned() } else { None };
        let (Some(Valeur::Objet(j)), Valeur::Dict(d)) = (source, v) else { return self.faute("Écrivez « objet.paint = objet.paint.but(fill=…) ».") };
        if j != i { for n in ["fill", "stroke", "stroke_width"] { if let Some(x) = self.lit_peinture(&self.peinture(j), n) { self.peint(i, n, &x)?; } } }
        let l = d.borrow().paires();
        for (k, x) in l { if let Valeur::Texte(k) = &k && &**k != CLE { self.peint(i, k, &x)?; } }
        Ok(())
    }
    fn peint(&mut self, i: Id, n: &str, v: &Valeur) -> Res<()> {
        let style = |m: &mut Machine, k: &str, v: Valeur, sur: &str| m.methode(i, sur, Args { p: Vec::new(), n: vec![(k.into(), v)] }).map(|_| ());
        match n {
            "stroke_width" if matches!(self.monde.o(i).donnees, Donnees::Nuage(_)) => { self.pose_nuage(i, n, v)?; Ok(()) }
            "stroke_width" => style(self, "width", v.clone(), "set_stroke"),
            "fill_opacity" => style(self, "opacity", v.clone(), "set_fill"),
            "stroke_opacity" => style(self, "opacity", v.clone(), "set_stroke"),
            "texture" => if let Donnees::Image(_) = self.monde.o(i).donnees { self.pose_nuage(i, "pixel_array", v)?; Ok(()) } else { self.faute("Une texture se pose sur une image, pas encore sur un maillage.") },
            _ => {
                let l = self.lit_rvba(v)?;
                let Some(c) = l.first().copied() else { return Ok(()) };
                let fond = n == "fill";
                if l.len() > 1 && fond {
                    match self.monde.o(i).donnees.clone() {
                        Donnees::Nuage(_) => { self.teinte_nuage(i, l); return Ok(()); }
                        // Les sommets d'un maillage partagent une seule opacité : la plus forte.
                        Donnees::Maille(_) => { self.pose_maillage(i, "vertex_colors", v)?; self.monde.m(i).style.opacite_fond = l.iter().fold(0.0, |m, c| f64::from(c[3]).max(m)).clamp(0.0, 1.0); return Ok(()); }
                        _ => {}
                    }
                }
                self.colorie(i, &l.iter().map(|c| [c[0], c[1], c[2]]).collect::<Vec<_>>()[..if l.len() > 1 { l.len().min(64) } else { 1 }], !fond, fond);
                style(self, "opacity", Valeur::Reel(f64::from(c[3])), if fond { "set_fill" } else { "set_stroke" })
            }
        }
    }
}
