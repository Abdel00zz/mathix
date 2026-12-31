//! Exécute une scène. Rien ne sort du moteur : ni fichier, ni réseau, ni code étranger. Un budget de pas
//! arrête une boucle sans fin ; toute erreur porte la ligne de l'auteur.
use super::syntaxe::{Arg, Cible, Ex, Expr, Fonction, Genre, Ins, Instr};
use super::valeurs::{Animateur, Classe, Cloture, Parent, Portee, Valeur, calcule, formate, liste, vecteur};
use crate::Erreur;
use crate::couleurs::{self, Couleur, Theme};
use crate::objets::catalogue;
use crate::scene::allures::{self, Allure};
use crate::scene::anime::Preparee;
use crate::scene::geometrie::P3;
use crate::scene::objet::{Id, Monde};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub type Res<T> = Result<T, Erreur>;
const PAS_MAX: u64 = 20_000_000;
/// Pas permis pour une seule image.
pub const PAS_IMAGE: u64 = 3_000_000;
const OBJETS_MAX: usize = 60_000;

/// Arguments d'un appel, retirés à mesure qu'ils sont lus.
#[derive(Default)]
pub struct Args { pub p: Vec<Valeur>, pub n: Vec<(Rc<str>, Valeur)> }
impl Args {
    pub fn place(p: Vec<Valeur>) -> Args { Args { p, n: Vec::new() } }
    pub fn nomme(&mut self, nom: &str) -> Option<Valeur> { let i = self.n.iter().position(|x| &*x.0 == nom)?; Some(self.n.remove(i).1) }
    /// Argument donné par son nom ou à la place suivante.
    pub fn prend(&mut self, nom: &str) -> Option<Valeur> { self.nomme(nom).or_else(|| if self.p.is_empty() { None } else { Some(self.p.remove(0)) }) }
}

enum Suite { Va, Casse, Continue, Rend(Valeur) }

/// Un moment de la scène : l'état au départ et ce qui bouge jusqu'à la fin.
/// `tours` : combien de fois rappeler les suiveurs pour que chacun voie la place finale de ceux qu'il suit.
pub struct Plan { pub debut: f64, pub duree: f64, pub avant: Monde, pub anims: Vec<Preparee>, pub vivant: bool, pub pas: bool, pub tours: usize }

pub struct Machine {
    pub monde: Monde,
    pub ligne: usize,
    pub theme: Theme,
    pub cadre: [f64; 2],
    pub fond: Couleur,
    pub plans: Vec<Plan>,
    pub temps: f64,
    pub etapes: Vec<(f64, Rc<str>)>,
    pub avis: Vec<(usize, String)>,
    pub budget: u64,
    /// Scène jouée : la dernière du fichier.
    pub jouee: Option<Rc<Classe>>,
    /// Pas intermédiaire d'une simulation : l'image ne sera pas montrée, un tracé coûteux peut attendre.
    pub brouillon: bool,
    pub globaux: Rc<Portee>,
    /// Objets en cours d'animation : leurs suiveurs attendent.
    pub occupes: Vec<Id>,
    /// Vrai pendant que les suiveurs sont rappelés.
    pub en_suivi: bool,
    /// Noms posés dans `construct` : un réglage y retrouve son objet.
    pub decor: Option<Rc<Portee>>,
    /// Méthodes en cours : l'objet, et la classe qui définit la méthode. `super()` s'y réfère.
    contexte: Vec<(Valeur, Rc<Classe>)>,
    profondeur: usize,
}

impl Machine {
    pub fn new(theme: Theme) -> Machine {
        let mut m = Machine {
            monde: Monde::default(), ligne: 1, theme, cadre: [128.0 / 9.0, 8.0], fond: couleurs::nommee("BLACK", theme).unwrap_or_default(), plans: Vec::new(), temps: 0.0, etapes: Vec::new(), avis: Vec::new(),
            budget: PAS_MAX, jouee: None, globaux: Portee::new(None), occupes: Vec::new(), en_suivi: false, decor: None, contexte: Vec::new(), profondeur: 0, brouillon: false,
        };
        m.monde.graine = 0x9E37_79B9_7F4A_7C15;
        m.reserves();
        m
    }
    pub fn faute<T>(&self, m: impl Into<String>) -> Res<T> { Err(Erreur::new(self.ligne, m)) }
    pub fn avise(&mut self, m: impl Into<String>) { let x = (self.ligne, m.into()); if self.avis.len() < 50 && !self.avis.contains(&x) { self.avis.push(x); } }
    pub fn pas(&mut self, n: u64) -> Res<()> {
        if self.budget < n { return self.faute("Cette scène demande trop de calculs : une boucle ne s'arrête peut-être jamais."); }
        self.budget -= n;
        if self.monde.objets.len() > OBJETS_MAX { return self.faute(format!("Plus de {OBJETS_MAX} objets dans la scène.")); }
        Ok(())
    }

    /* ---------- lecture des valeurs ---------- */
    pub fn nombre(&self, v: &Valeur) -> Res<f64> {
        match v.nombre() { Some(x) if x.is_finite() => Ok(x), Some(_) => self.faute("Ce nombre n'est pas défini (division par zéro ou racine négative ?)."), None => self.faute(format!("Un nombre est attendu, pas {}.", v.genre())) }
    }
    pub fn entier(&self, v: &Valeur) -> Res<i64> { let x = self.nombre(v)?; if x.fract() != 0.0 { return self.faute(format!("Un entier est attendu, pas {x}.")); } Ok(x as i64) }
    pub fn compte(&self, v: &Valeur, max: usize) -> Res<usize> { let n = self.entier(v)?; if n < 0 || n as usize > max { return self.faute(format!("Une valeur entre 0 et {max} est attendue.")); } Ok(n as usize) }
    pub fn point(&self, v: &Valeur) -> Res<P3> {
        if let Valeur::Objet(i) = v { return Ok(self.monde.centre(*i)); }
        if let Valeur::Complexe(a, b) = v { return Ok([*a, *b, 0.0]); }
        match v.nombres() {
            Some(l) if (2..=3).contains(&l.len()) && l.iter().all(|x| x.is_finite()) => Ok([l[0], l[1], l.get(2).copied().unwrap_or(0.0)]),
            Some(l) if l.iter().any(|x| !x.is_finite()) => self.faute("Ce point a une coordonnée non définie."),
            // numpy accepte un point entre deux paires de crochets.
            _ => { if let Valeur::Liste(l) = v && let [x @ (Valeur::Vecteur(_) | Valeur::Liste(_))] = &l.borrow()[..] { return self.point(x); } self.faute(format!("Un point [x, y, z] est attendu, pas {}.", v.genre())) }
        }
    }
    pub fn objet(&self, v: &Valeur) -> Res<Id> {
        match v { Valeur::Objet(i) => Ok(*i), Valeur::Animateur(_) => self.faute("Un objet est attendu ; « .animate » ne s'emploie que dans self.play."), _ => self.faute(format!("Un objet est attendu, pas {}.", v.genre())) }
    }
    pub fn couleur(&mut self, v: &Valeur) -> Res<Couleur> {
        match v {
            Valeur::Couleur(c) => Ok(*c),
            Valeur::Texte(s) => {
                let nom = s.trim();
                if let Some(c) = couleurs::hexa(nom).or_else(|| couleurs::nommee(&nom.to_uppercase(), self.theme)) { return Ok(c); }
                self.faute(format!("Couleur « {nom} » inconnue."))
            }
            // Un dégradé garde ici sa première teinte.
            Valeur::Liste(_) | Valeur::Tuple(_) if v.nombres().is_none() => { let l = self.elements(v)?; match l.first() { Some(c) => self.couleur(c), None => self.faute("Liste de couleurs vide.") } }
            _ => match v.nombres() { Some(l) if l.len() == 3 => Ok([l[0] as f32, l[1] as f32, l[2] as f32]), _ => self.faute(format!("Une couleur est attendue, pas {}.", v.genre())) },
        }
    }
    pub fn couleurs(&mut self, v: &Valeur) -> Res<Vec<Couleur>> {
        match v { Valeur::Liste(_) | Valeur::Tuple(_) => { let l = self.elements(v)?; l.iter().map(|c| self.couleur(c)).collect() } _ => Ok(vec![self.couleur(v)?]) }
    }
    pub fn chaine(&self, v: &Valeur) -> Res<Rc<str>> { match v { Valeur::Texte(s) => Ok(s.clone()), v if v.nombre().is_some() => Ok(v.montre().into()), _ => self.faute(format!("Un texte est attendu, pas {}.", v.genre())) } }
    pub fn allure(&mut self, v: &Valeur) -> Res<Allure> {
        match v {
            Valeur::Allure(a) => Ok(a.clone()),
            Valeur::Interne(n) if allures::cherche(n).is_some() => Ok(allures::cherche(n).unwrap()),
            Valeur::Fonction(_) | Valeur::Interne(_) => { let mut l = Vec::with_capacity(257); for i in 0..=256 { let y = self.rappelle(v, vec![Valeur::Reel(f64::from(i) / 256.0)])?; l.push(self.nombre(&y)?); } Ok(Allure::Releve(Rc::new(l))) }
            _ => self.faute("Une allure est attendue, par exemple smooth ou linear."),
        }
    }
    pub fn elements(&mut self, v: &Valeur) -> Res<Vec<Valeur>> {
        Ok(match v {
            Valeur::Liste(l) => l.borrow().clone(),
            Valeur::Tuple(l) => (**l).clone(),
            Valeur::Vecteur(l) => l.iter().map(|x| Valeur::Reel(*x)).collect(),
            Valeur::Dict(d) => d.borrow().iter().map(|x| x.0.clone()).collect(),
            Valeur::Texte(s) => s.chars().map(|c| super::valeurs::texte(c.to_string())).collect(),
            Valeur::Objet(i) => self.monde.o(*i).enfants.iter().map(|e| Valeur::Objet(*e)).collect(),
            _ => return self.faute(format!("On ne peut pas parcourir {}.", v.genre())),
        })
    }

    /* ---------- instructions ---------- */
    pub fn programme(&mut self, l: &[Ins]) -> Res<()> {
        let g = self.globaux.clone();
        // Sans classe, le fichier entier est la scène.
        if !l.iter().any(|i| matches!(&i.i, Instr::Classe(_, _, c) if c.iter().any(|j| matches!(&j.i, Instr::Def(f) if &*f.nom == "construct")))) { g.pose("self".into(), Valeur::Scene); }
        for i in l { match self.instruction(i, &g)? { Suite::Va => {} _ => return self.faute("Instruction inattendue hors d'une fonction ou d'une boucle.") } }
        let Some(c) = self.jouee.clone() else { return Ok(()) };
        self.monde.espace = c.racine().is_some_and(|n| n.contains("ThreeD"));
        for f in ["__init__", "setup", "construct", "tear_down"] { if f == "setup" { self.monte_decor()?; } if let Some((d, m)) = c.cherche(f) { self.dans(d, &m, Valeur::Scene, Args::default())?; } }
        Ok(())
    }

    /* ---------- classes de l'auteur ---------- */
    fn classe(&mut self, nom: &Rc<str>, parents: &[Rc<str>], corps: &[Ins], p: &Rc<Portee>) -> Res<Rc<Classe>> {
        let mut l = Vec::new();
        for n in parents {
            // Ces scènes préparent un décor chez Manim ; ici, elles partent d'une page blanche.
            if n.ends_with("Scene") && p.lit(n).is_none() && !catalogue::SCENES.contains(&&**n) { self.avise(format!("« {n} » se joue ici comme une scène ordinaire : son décor n'est pas dessiné. Scènes reconnues : {}.", catalogue::SCENES.join(", "))); }
            l.push(match p.lit(n) { Some(Valeur::Classe(c)) => Parent::Sienne(c), _ if n.ends_with("Scene") || matches!(&**n, "object" | "ABC") || (catalogue::est_connu(n) && n.starts_with(|c: char| c.is_uppercase())) => Parent::Moteur(n.clone()), _ => return self.faute(format!("{nom} hérite de « {n} », qui est inconnu ici.")) });
        }
        let q = Portee::new(Some(p.clone()));
        let mut methodes = HashMap::new();
        for j in corps { if let Instr::Def(f) = &j.i { let c = self.cloture(f, &q, f.genre != Genre::Statique)?; methodes.insert(f.nom.clone(), Rc::new(c)); } else { self.instruction(j, &q)?; } }
        // Une méthode ne voit pas les valeurs de sa classe sans « self. ».
        let valeurs = std::mem::take(&mut *q.vars.borrow_mut());
        Ok(Rc::new(Classe { nom: nom.clone(), parents: l, methodes, valeurs }))
    }
    /// Appelle une méthode écrite par l'auteur ; `d` est la classe qui la définit.
    pub fn dans(&mut self, d: Rc<Classe>, m: &Rc<Cloture>, moi: Valeur, a: Args) -> Res<Valeur> {
        self.contexte.push((moi.clone(), d));
        let r = self.execute(m, Some(moi), a);
        self.contexte.pop();
        r
    }
    fn fabrique(&mut self, c: &Rc<Classe>, a: Args) -> Res<Valeur> {
        if c.est_scene() { return self.faute(format!("La scène « {} » se joue toute seule : ne l'appelez pas.", c.nom)); }
        let mut o = self.vierge("VMobject", Vec::new());
        o.famille = Some(c.clone());
        let i = self.monde.ajoute(o);
        match c.cherche("__init__") { Some((d, m)) => { self.dans(d, &m, Valeur::Objet(i), a)?; } None => self.fonde(i, c.racine(), a)? }
        Ok(Valeur::Objet(i))
    }
    /// Construction d'origine : l'objet prend la forme de la classe du moteur, et garde ce qu'il est déjà.
    fn fonde(&mut self, i: Id, racine: Option<Rc<str>>, mut a: Args) -> Res<()> {
        let Some(n) = racine else { return if a.p.is_empty() && a.n.is_empty() { Ok(()) } else { self.faute("Cette classe n'a pas de « __init__ » : elle ne prend aucune valeur.") } };
        let v = self.interne(&n, &mut a)?;
        self.reste(&n, &a);
        let j = self.objet(&v).or_else(|_| self.faute(format!("On ne peut pas hériter de {n}.")))?;
        let mut o = self.monde.o(j).clone();
        let moi = self.monde.m(i);
        o.attributs.append(&mut moi.attributs);
        o.famille = moi.famille.take();
        *moi = o;
        Ok(())
    }
    /// `super().f(…)` : la méthode du parent, écrite par l'auteur ou fournie par le moteur.
    fn parente(&mut self, n: &Rc<str>, mut a: Args) -> Res<Valeur> {
        let Some((moi, c)) = self.contexte.last().cloned() else { return self.faute("super() ne s'emploie que dans une méthode.") };
        if let Some((d, m)) = c.herite(n) { return self.dans(d, &m, moi, a); }
        match moi {
            // Les réglages donnés à la scène d'origine restent lisibles par son décor.
            Valeur::Scene if matches!(&**n, "__init__" | "setup" | "construct" | "tear_down") => { for (k, v) in std::mem::take(&mut a.n) { self.retient(&k, v); } Ok(Valeur::Rien) }
            Valeur::Scene => { let r = self.scene(n, &mut a)?; self.reste(n, &a); Ok(r) }
            Valeur::Objet(i) if &**n == "__init__" => { self.fonde(i, c.racine(), a)?; Ok(Valeur::Rien) }
            Valeur::Objet(i) => self.methode_moteur(i, n, a),
            _ => self.faute("super() ne s'emploie que dans une méthode."),
        }
    }
    /// Une liste changée par un suiveur ne remonte pas le temps avec la scène.
    pub fn prudence(&mut self) { if self.en_suivi { self.avise("Une liste est modifiée par un suiveur : en revenant en arrière, l'image peut différer. Préférez self.nom ou un groupe."); } }

    /// Instructions jouées dans une portée donnée, hors de toute fonction.
    pub fn bloc_en(&mut self, l: &[Ins], p: &Rc<Portee>) -> Res<()> { self.bloc(l, p).map(|_| ()) }
    fn bloc(&mut self, l: &[Ins], p: &Rc<Portee>) -> Res<Suite> {
        for i in l { match self.instruction(i, p)? { Suite::Va => {} s => return Ok(s) } }
        Ok(Suite::Va)
    }
    fn instruction(&mut self, i: &Ins, p: &Rc<Portee>) -> Res<Suite> {
        self.ligne = i.ligne;
        self.pas(1)?;
        match &i.i {
            Instr::Expr(e) => {
                let v = self.evalue(e, p)?;
                if let Valeur::Animateur(_) = v { self.avise("Cette animation n'est jamais jouée : placez-la dans self.play."); }
            }
            Instr::Affecte(c, e) => { let v = self.evalue(e, p)?; for c in c { self.affecte(c, v.clone(), p)?; } }
            Instr::Augmente(c, op, e) => {
                // Comme en Python : la cible d'abord, et une seule fois, même si elle appelle une fonction.
                enum Lieu { Nom, Attribut(Valeur, Rc<str>), Indice(Valeur, Valeur) }
                let (a, lieu) = match c {
                    Cible::Nom(n) => (self.lit(n, p)?, Lieu::Nom),
                    Cible::Attribut(o, n) => { let o = self.evalue(o, p)?; (self.attribut(&o, n)?, Lieu::Attribut(o, n.clone())) }
                    Cible::Indice(o, k) => { let (o, k) = (self.evalue(o, p)?, self.evalue(k, p)?); (self.indice(&o, &k)?, Lieu::Indice(o, k)) }
                    Cible::Plusieurs(_) => return self.faute("Affectation impossible."),
                };
                let b = self.evalue(e, p)?;
                self.ligne = i.ligne;
                let v = if let (Valeur::Objet(o), "+") = (&a, *op) { let o = *o; self.methode(o, "add", Args::place(vec![b]))? } else { calcule(op, &a, &b).or_else(|m| self.faute(m))? };
                match lieu { Lieu::Nom => self.affecte(c, v, p)?, Lieu::Attribut(o, n) => { self.pose_attribut(&o, &n, v)?; } Lieu::Indice(o, k) => self.pose_indice(&o, k, v)? }
            }
            Instr::Si(cas, sinon) => { for (c, b) in cas { if self.evalue(c, p)?.vrai() { return self.bloc(b, p); } } return self.bloc(sinon, p); }
            Instr::Pour(c, e, b) => {
                let v = self.evalue(e, p)?;
                for x in self.elements(&v)? { self.affecte(c, x, p)?; match self.bloc(b, p)? { Suite::Casse => break, Suite::Rend(v) => return Ok(Suite::Rend(v)), _ => {} } }
            }
            Instr::Tantque(c, b) => while self.evalue(c, p)?.vrai() { self.pas(1)?; match self.bloc(b, p)? { Suite::Casse => break, Suite::Rend(v) => return Ok(Suite::Rend(v)), _ => {} } },
            Instr::Def(f) => { let c = self.cloture(f, p, false)?; p.pose(f.nom.clone(), Valeur::Fonction(Rc::new(c))); }
            Instr::Classe(nom, parents, corps) => { let c = self.classe(nom, parents, corps, p)?; if c.est_scene() && c.cherche("construct").is_some() { if self.jouee.is_some() { self.avise("Ce fichier contient plusieurs scènes : la dernière est jouée."); } self.jouee = Some(c.clone()); } p.pose(nom.clone(), Valeur::Classe(c)); }
            Instr::Retour(e) => return Ok(Suite::Rend(match e { Some(e) => self.evalue(e, p)?, None => Valeur::Rien })),
            Instr::Passe => {}
            Instr::Casse => return Ok(Suite::Casse),
            Instr::Continue => return Ok(Suite::Continue),
        }
        Ok(Suite::Va)
    }
    fn cloture(&mut self, f: &Rc<Fonction>, p: &Rc<Portee>, methode: bool) -> Res<Cloture> {
        let mut defauts = Vec::with_capacity(f.params.len());
        // Une variable déclarée `nonlocal` ou `global` passe dans le monde : toutes les fonctions la partagent.
        for n in &f.dehors {
            let mut q = Some(p.clone());
            while let Some(x) = &q { if x.vars.borrow().contains_key(n) { break; } let s = x.parent.clone(); q = s; }
            let q = q.unwrap_or_else(|| self.globaux.clone());
            let v = q.vars.borrow().get(n).cloned().unwrap_or(Valeur::Rien);
            if !matches!(v, Valeur::Case(_)) { self.monde.cases.push(v); q.pose(n.clone(), Valeur::Case(self.monde.cases.len() - 1)); }
        }
        for (_, d) in &f.params { defauts.push(match d { Some(e) => Some(self.evalue(e, p)?), None => None }); }
        Ok(Cloture { f: f.clone(), portee: p.clone(), defauts, methode })
    }
    fn affecte(&mut self, c: &Cible, v: Valeur, p: &Rc<Portee>) -> Res<()> {
        match c {
            Cible::Nom(n) => { if let Valeur::Objet(_) = v && catalogue::est_connu(n) { self.avise(format!("« {n} » remplace un nom de Manim.")); } if let Some(Valeur::Case(k)) = p.vars.borrow().get(n) { if let Some(c) = self.monde.cases.get_mut(*k) { *c = v; } return Ok(()); } p.pose(n.clone(), v); }
            Cible::Plusieurs(l) => {
                let e = self.elements(&v)?;
                if e.len() != l.len() { return self.faute(format!("{} noms pour {} valeurs.", l.len(), e.len())); }
                for (c, x) in l.iter().zip(e) { self.affecte(c, x, p)?; }
            }
            Cible::Attribut(o, n) => { let o = self.evalue(o, p)?; self.pose_attribut(&o, n, v)?; }
            Cible::Indice(o, k) => { let (o, k) = (self.evalue(o, p)?, self.evalue(k, p)?); self.pose_indice(&o, k, v)?; }
        }
        Ok(())
    }
    fn pose_indice(&mut self, o: &Valeur, k: Valeur, v: Valeur) -> Res<()> {
        self.prudence();
        match o {
            Valeur::Liste(l) => { let n = l.borrow().len(); let i = self.rang(&k, n)?; l.borrow_mut()[i] = v; }
            Valeur::Dict(d) => { let mut d = d.borrow_mut(); match d.iter_mut().find(|x| x.0.egal(&k)) { Some(x) => x.1 = v, None => d.push((k, v)) } }
            _ => return self.faute(format!("On ne peut pas modifier un élément de {}.", o.genre())),
        }
        Ok(())
    }

    /* ---------- expressions ---------- */
    fn lit(&mut self, n: &Rc<str>, p: &Rc<Portee>) -> Res<Valeur> {
        match p.lit(n) { Some(Valeur::Case(k)) => return Ok(self.monde.cases.get(k).cloned().unwrap_or(Valeur::Rien)), Some(v) => return Ok(v), None => {} }
        if let Some(v) = catalogue::constante(n, self.theme, self.cadre) { return Ok(v); }
        if catalogue::est_connu(n) || catalogue::SCENES.contains(&&**n) { return Ok(Valeur::Interne(n.clone())); }
        if catalogue::OFFICIELS.contains(&&**n) { return self.faute(format!("« {n} » existe dans Manim, mais pas encore dans ce moteur.")); }
        let proche = catalogue::proche(n);
        self.faute(match proche { Some(x) => format!("« {n} » est inconnu. Vouliez-vous dire « {x} » ?"), None => format!("« {n} » est inconnu.") })
    }
    pub fn evalue(&mut self, e: &Ex, p: &Rc<Portee>) -> Res<Valeur> {
        self.pas(1)?;
        if !matches!(e.e, Expr::Ent(_) | Expr::Reel(_) | Expr::Nom(_)) { self.ligne = e.ligne; }
        Ok(match &e.e {
            Expr::Rien => Valeur::Rien,
            Expr::Bool(b) => Valeur::Bool(*b),
            Expr::Ent(n) => Valeur::Ent(*n),
            Expr::Reel(x) => Valeur::Reel(*x),
            Expr::Imaginaire(x) => Valeur::Complexe(0.0, *x),
            Expr::Texte(s) => Valeur::Texte(s.clone()),
            Expr::Compose(l) => { let mut s = String::new(); for (t, e, f) in l { s.push_str(t); if let Some(e) = e { let v = self.evalue(e, p)?; s.push_str(&formate(&v, f).or_else(|m| self.faute(m))?); } } super::valeurs::texte(s) }
            Expr::Nom(n) => { self.ligne = e.ligne; self.lit(n, p)? }
            Expr::Liste(l) => { let mut r = Vec::with_capacity(l.len()); for x in l { match &x.e { Expr::Appel(f, a) if matches!(&f.e, Expr::Nom(n) if &**n == "*") => if let Arg::Place(x) = &a[0] { let v = self.evalue(x, p)?; r.extend(self.elements(&v)?); }, _ => r.push(self.evalue(x, p)?) } } liste(r) }
            Expr::Tuple(l) => Valeur::Tuple(Rc::new(l.iter().map(|x| self.evalue(x, p)).collect::<Res<_>>()?)),
            Expr::Dict(l) => { let mut r = Vec::new(); for (k, v) in l { let k = self.evalue(k, p)?; r.push((k, self.evalue(v, p)?)); } Valeur::Dict(Rc::new(RefCell::new(r))) }
            Expr::Moins(x) => match self.evalue(x, p)? { Valeur::Ent(n) => Valeur::Ent(-n), v @ Valeur::Exact(_) => calcule("*", &Valeur::Ent(-1), &v).or_else(|m| self.faute(m))?, Valeur::Complexe(a, b) => Valeur::Complexe(-a, -b), Valeur::Vecteur(v) => vecteur(v.iter().map(|x| -x).collect::<Vec<_>>()), v => match v.nombre() { Some(x) => Valeur::Reel(-x), None => return self.faute(format!("« - » ne s'applique pas à {}.", v.genre())) } },
            Expr::Non(x) => Valeur::Bool(!self.evalue(x, p)?.vrai()),
            Expr::Calcul(op, a, b) => {
                let (a, b) = (self.evalue(a, p)?, self.evalue(b, p)?);
                self.ligne = e.ligne;
                calcule(op, &a, &b).or_else(|m| self.faute(m))?
            }
            Expr::Compare(a, l) => {
                let mut a = self.evalue(a, p)?;
                for (op, b) in l {
                    let b = self.evalue(b, p)?;
                    let ok = match *op {
                        "==" => a.egal(&b), "!=" => !a.egal(&b),
                        "in" | "not in" => { let dedans = match (&a, &b) { (Valeur::Texte(x), Valeur::Texte(y)) => y.contains(&**x), _ => self.elements(&b)?.iter().any(|x| x.egal(&a)) }; dedans == (*op == "in") }
                        _ => {
                            let o = match (&a, &b) { (Valeur::Texte(x), Valeur::Texte(y)) => Some(x.cmp(y)), _ => match (a.nombre(), b.nombre()) { (Some(x), Some(y)) => x.partial_cmp(&y), _ => return self.faute(format!("On ne peut pas comparer {} et {}.", a.genre(), b.genre())) } };
                            match (*op, o) { (_, None) => false, ("<", Some(o)) => o.is_lt(), (">", Some(o)) => o.is_gt(), ("<=", Some(o)) => o.is_le(), (_, Some(o)) => o.is_ge() }
                        }
                    };
                    if !ok { return Ok(Valeur::Bool(false)); }
                    a = b;
                }
                Valeur::Bool(true)
            }
            Expr::Et(a, b) => { let a = self.evalue(a, p)?; if a.vrai() { self.evalue(b, p)? } else { a } }
            Expr::Ou(a, b) => { let a = self.evalue(a, p)?; if a.vrai() { a } else { self.evalue(b, p)? } }
            Expr::Si(c, a, b) => if self.evalue(c, p)?.vrai() { self.evalue(a, p)? } else { self.evalue(b, p)? },
            Expr::Lambda(f) => Valeur::Fonction(Rc::new(self.cloture(f, p, false)?)),
            Expr::Attribut(o, n) => { let o = self.evalue(o, p)?; self.ligne = e.ligne; self.attribut(&o, n)? }
            Expr::Indice(o, k) => { let o = self.evalue(o, p)?; let k = self.evalue(k, p)?; self.ligne = e.ligne; self.indice(&o, &k)? }
            Expr::Tranche(t) => { let mut r = [None; 3]; for (r, e) in r.iter_mut().zip(t) { if let Some(e) = e { let v = self.evalue(e, p)?; if !matches!(v, Valeur::Rien) { *r = Some(self.entier(&v)?); } } } Valeur::Tranche(Rc::new(r)) }
            Expr::Pour(x, b) => { let mut r = Vec::new(); let q = Portee::new(Some(p.clone())); self.boucle(b, &q, &mut |m, q| { let v = m.evalue(x, q)?; r.push(v); Ok(()) })?; liste(r) }
            Expr::PourDict(k, v, b) => { let mut r = Vec::new(); let q = Portee::new(Some(p.clone())); self.boucle(b, &q, &mut |m, q| { let k = m.evalue(k, q)?; r.push((k, m.evalue(v, q)?)); Ok(()) })?; Valeur::Dict(Rc::new(RefCell::new(r))) }
            Expr::Appel(f, a) => {
                let parente = if let Expr::Attribut(o, n) = &f.e && let Expr::Appel(s, _) = &o.e && matches!(&s.e, Expr::Nom(n) if &**n == "super") { Some(n) } else { None };
                let g = if parente.is_some() { Valeur::Rien } else { self.evalue(f, p)? };
                let mut args = Args::default();
                for x in a {
                    match x {
                        Arg::Place(e) => { let v = self.evalue(e, p)?; args.p.push(v); }
                        Arg::Nomme(n, e) => { let v = self.evalue(e, p)?; args.n.push((n.clone(), v)); }
                        Arg::Etoile(e) => { let v = self.evalue(e, p)?; args.p.extend(self.elements(&v)?); }
                        Arg::DeuxEtoiles(e) => match self.evalue(e, p)? { Valeur::Dict(d) => for (k, v) in d.borrow().iter() { args.n.push((self.chaine(k)?, v.clone())); }, v => return self.faute(format!("Un dictionnaire est attendu après « ** », pas {}.", v.genre())) },
                    }
                }
                self.ligne = e.ligne;
                if let Some(n) = parente { return self.parente(n, args); }
                self.appelle(&g, args)?
            }
        })
    }
    fn boucle(&mut self, b: &[(Cible, Ex, Vec<Ex>)], p: &Rc<Portee>, f: &mut dyn FnMut(&mut Machine, &Rc<Portee>) -> Res<()>) -> Res<()> {
        let Some(((c, e, si), reste)) = b.split_first() else { return f(self, p) };
        let v = self.evalue(e, p)?;
        'x: for x in self.elements(&v)? {
            // Chaque tour a ses propres variables : une fonction créée ici retient les siennes.
            let q = Portee::new(Some(p.clone()));
            self.affecte(c, x, &q)?;
            for s in si { if !self.evalue(s, &q)?.vrai() { continue 'x; } }
            self.boucle(reste, &q, f)?;
        }
        Ok(())
    }
    pub fn rang(&self, k: &Valeur, n: usize) -> Res<usize> {
        let i = self.entier(k)?;
        let j = if i < 0 { i + n as i64 } else { i };
        if j < 0 || j >= n as i64 { return self.faute(format!("L'indice {i} n'existe pas : il y a {n} élément{}.", if n > 1 { "s" } else { "" })); }
        Ok(j as usize)
    }
    pub fn indice(&mut self, o: &Valeur, k: &Valeur) -> Res<Valeur> {
        if let Valeur::Dict(d) = o { return match d.borrow().iter().find(|x| x.0.egal(k)) { Some(x) => Ok(x.1.clone()), None => self.faute(format!("La clé « {} » n'existe pas.", k.montre())) }; }
        if let (Valeur::Module("config"), Valeur::Texte(n)) = (o, k) { return self.attribut(o, n); }
        // « graphe[1] » désigne le sommet 1, pas le deuxième objet.
        if let Valeur::Objet(i) = o && self.monde.o(*i).classe == "Graph" { let d = self.attribut(o, &"vertices".into())?; return self.indice(&d, k); }
        let l = self.elements(o)?;
        if let Valeur::Tranche(t) = k {
            let n = l.len() as i64;
            let pas = t[2].unwrap_or(1);
            if pas == 0 { return self.faute("Le pas d'une tranche ne peut pas être nul."); }
            let borne = |x: i64| if x < 0 { x + n } else { x };
            let (mut i, fin) = if pas > 0 { (t[0].map_or(0, borne).clamp(0, n), t[1].map_or(n, borne).clamp(0, n)) } else { (t[0].map_or(n - 1, borne).clamp(-1, n - 1), t[1].map_or(-1, borne).clamp(-1, n - 1)) };
            let mut r = Vec::new();
            while (pas > 0 && i < fin) || (pas < 0 && i > fin) { r.push(l[i as usize].clone()); i += pas; }
            return Ok(match o {
                Valeur::Objet(_) => { let e = r.iter().map(|x| self.objet(x)).collect::<Res<Vec<_>>>()?; Valeur::Objet(self.groupe(e)) }
                Valeur::Texte(_) => super::valeurs::texte(r.iter().map(Valeur::montre).collect::<String>()),
                Valeur::Vecteur(_) => vecteur(r.iter().filter_map(Valeur::nombre).collect::<Vec<_>>()),
                Valeur::Tuple(_) => Valeur::Tuple(Rc::new(r)),
                _ => liste(r),
            });
        }
        if let Valeur::Tuple(t) = k { let mut v = o.clone(); for k in t.iter() { v = self.indice(&v, k)?; } return Ok(v); }
        Ok(l[self.rang(k, l.len())?].clone())
    }

    /* ---------- appels ---------- */
    pub fn rappelle(&mut self, f: &Valeur, args: Vec<Valeur>) -> Res<Valeur> { self.appelle(f, Args::place(args)) }
    pub fn appelle(&mut self, f: &Valeur, mut a: Args) -> Res<Valeur> {
        self.pas(1)?;
        match f {
            Valeur::Fonction(c) => self.execute(&c.clone(), None, a),
            Valeur::Interne(n) => { let ligne = self.ligne; let r = self.interne(&n.clone(), &mut a)?; self.ligne = ligne; self.reste(n, &a); Ok(r) }
            Valeur::Allure(x) => { let t = a.prend("t").unwrap_or(Valeur::Rien); Ok(Valeur::Reel(x.a(self.nombre(&t)?))) }
            Valeur::Methode(m) => {
                let (o, n) = &**m;
                match o {
                    Valeur::Scene => { if let Some((d, m)) = self.jouee.as_ref().and_then(|c| c.cherche(n)) { return self.dans(d, &m, Valeur::Scene, a); } let r = self.scene(n, &mut a)?; self.reste(n, &a); Ok(r) }
                    Valeur::Objet(i) => self.methode(*i, n, a),
                    Valeur::Animateur(x) => {
                        // « .animate(run_time=2) » règle l'animation ; les méthodes suivantes agissent sur la cible.
                        self.methode(x.cible, n, a)?;
                        Ok(Valeur::Animateur(x.clone()))
                    }
                    Valeur::Classe(c) => match c.cherche(n) { Some((d, m)) => { let moi = if m.f.genre == Genre::Statique { Valeur::Rien } else if a.p.is_empty() { return self.faute(format!("{n} attend un objet.")) } else { a.p.remove(0) }; self.dans(d, &m, moi, a) } None => self.faute(format!("« {n} » n'existe pas pour {}.", c.nom)) },
                    _ => self.methode_valeur(o, n, a),
                }
            }
            Valeur::Classe(c) => self.fabrique(c, a),
            Valeur::Animateur(x) => { let mut o = x.options.clone(); o.append(&mut a.n); Ok(Valeur::Animateur(Rc::new(Animateur { objet: x.objet, cible: x.cible, options: o }))) }
            Valeur::Objet(i) if matches!(self.monde.o(*i).donnees, crate::scene::objet::Donnees::Courbe(_)) => { let crate::scene::objet::Donnees::Courbe(c) = self.monde.o(*i).donnees.clone() else { unreachable!() }; self.appelle(&c.f, a) }
            _ => self.faute(format!("On ne peut pas appeler {}.", f.genre())),
        }
    }
    /// Un réglage que le moteur ne connaît pas est signalé, jamais ignoré en silence.
    fn reste(&mut self, nom: &str, a: &Args) { for (n, _) in &a.n { if !catalogue::SANS_EFFET.contains(&&**n) { self.avise(format!("Le réglage « {n} » de {nom} n'a pas d'effet ici.")); } } }

    fn execute(&mut self, c: &Rc<Cloture>, moi: Option<Valeur>, mut a: Args) -> Res<Valeur> {
        if self.profondeur > 60 { return self.faute("Une fonction s'appelle elle-même sans fin."); }
        let p = Portee::new(Some(c.portee.clone()));
        if let (Some(m), true) = (moi, c.methode) { a.p.insert(0, m); }
        let mut places = std::mem::take(&mut a.p).into_iter();
        for ((n, _), d) in c.f.params.iter().zip(&c.defauts) {
            let v = match places.next().or_else(|| a.nomme(n)).or_else(|| d.clone()) { Some(v) => v, None => return self.faute(format!("Il manque « {n} » à l'appel de {}.", c.f.nom)) };
            p.pose(n.clone(), v);
        }
        let reste: Vec<Valeur> = places.collect();
        match &c.f.reste { Some(n) => p.pose(n.clone(), Valeur::Tuple(Rc::new(reste))), None if !reste.is_empty() => return self.faute(format!("{} attend {} valeur(s) au plus.", c.f.nom, c.f.params.len())), None => {} }
        match &c.f.cles { Some(n) => p.pose(n.clone(), Valeur::Dict(Rc::new(RefCell::new(a.n.into_iter().map(|(k, v)| (Valeur::Texte(k), v)).collect())))), None => if let Some((n, _)) = a.n.first() { return self.faute(format!("{} n'a pas de réglage « {n} ».", c.f.nom)); } }
        for n in &c.f.dehors { if let Some(v) = c.portee.lit(n) { p.pose(n.clone(), v); } }
        if self.profondeur == 0 && &*c.f.nom == "construct" { self.decor = Some(p.clone()); }
        self.profondeur += 1;
        let ligne = self.ligne;
        let r = self.bloc(&c.f.corps, &p);
        self.profondeur -= 1;
        let r = r?;
        self.ligne = ligne;
        Ok(match r { Suite::Rend(v) => v, _ => Valeur::Rien })
    }
}
