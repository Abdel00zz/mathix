//! Le sens du programme : des noms, des valeurs, une scène, des étapes.
//! Ce qui est connu est calculé ici ; ce qui bouge devient une expression que la figure relit à chaque image.

use crate::arbre::{Aspect, Cible, E, Exp, Geste, I, Instr, Rythme};
use crate::avis::{ARGUMENTS, Avis, DEGRES, DIDACTIQUE, ECRITURE, JAMAIS_MONTRE, LIMITE, Lieu, NATURE, NOM_INCONNU, VALEUR, cle, suggestion};
use crate::catalogue;
use crate::nombre::{N, P, c, chiffres, francais, var};
use crate::objets::{Obj, Ref, arg, coord};
use crate::syntaxe::points_colles;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub type R<T> = Result<T, Avis>;

#[derive(Debug, Clone)]
pub enum Val {
    Nb(N),
    Txt(String),
    Pt(P),
    Vec(P),
    Obj(Ref),
    Liste(Vec<Val>),
    Plage(N, N),
    Fonc(Rc<Fonc>),
    /// Une définition fautive, déjà signalée : on n'en reparle pas.
    Rate,
}
#[derive(Debug, Clone)]
pub enum Corps {
    Exp(Exp),
    /// En fonction de `\x`.
    N(N),
    Outil(Vec<Instr>),
}
#[derive(Debug, Clone)]
pub struct Fonc {
    pub params: Vec<String>,
    pub corps: Corps,
}
impl Val {
    fn nature(&self) -> &'static str {
        match self {
            Val::Nb(_) => "un nombre",
            Val::Txt(_) => "un texte",
            Val::Pt(_) => "un point",
            Val::Vec(_) => "un vecteur",
            Val::Obj(o) => match &**o {
                Obj::Point(_) => "un point",
                Obj::Segment(..) => "un segment",
                Obj::Droite(..) => "une droite",
                Obj::Demi(..) => "une demi-droite",
                Obj::Fleche(..) => "un vecteur",
                Obj::Cercle(..) => "un cercle",
                Obj::Ellipse(..) => "une ellipse",
                Obj::Arc(..) => "un arc",
                Obj::Poly(..) => "un polygone",
                Obj::Courbe(..) => "une courbe",
                Obj::Aire(..) => "une surface",
                Obj::Angle(..) => "un angle",
                Obj::Texte(..) => "un texte placé",
                Obj::Schema { .. } => "un schéma",
                _ => "un codage",
            },
            Val::Liste(_) => "une liste",
            Val::Plage(..) => "un intervalle",
            Val::Fonc(_) => "une fonction",
            Val::Rate => "une valeur fautive",
        }
    }
}

#[derive(Debug, Clone)]
struct Liaison {
    v: Val,
    aspect: Aspect,
    lieu: Lieu,
    lu: bool,
}
pub struct Elem {
    pub lieu: Lieu,
    pub obj: Ref,
    pub nom: Option<String>,
    pub aspect: Aspect,
    pub app: Option<(&'static str, String)>,
    pub absent: Option<String>,
    pub teintes: Vec<(String, String)>,
    pub attention: Vec<(&'static str, String)>,
    pub mues: Vec<(Ref, Aspect, String)>,
    pub avance: Option<String>,
    pub garde: Vec<String>,
    /// Un objet que l'on signale sans l'avoir tracé : seul son éclat se voit.
    pub eclat: bool,
}
pub struct Temps {
    pub v: Vec<(String, String)>,
    pub r: Rythme,
    pub defaut: f64,
}
pub struct Etape {
    pub texte: String,
    pub bilan: bool,
    pub temps: Vec<Temps>,
}
pub enum Def {
    Nb(String, N),
    Pt(String, P),
}

pub struct Scene {
    pub avis: Vec<Avis>,
    portees: Vec<HashMap<String, Liaison>>,
    /// Noms que « bouge » ou « vers » font changer.
    animes: HashSet<String>,
    pris: HashSet<String>,
    pub defs: Vec<Def>,
    connus: HashMap<String, String>,
    pub noms_points: Vec<(String, P, bool)>,
    pub existe: HashMap<String, String>,
    pub directives: Vec<String>,
    pub guides: Vec<String>,
    pub suite: Vec<String>,
    pub elems: Vec<Elem>,
    index: HashMap<String, usize>,
    pub etapes: Vec<Etape>,
    dans_etape: bool,
    pub depart: Vec<(String, String)>,
    /// Valeur, à cet endroit du programme, de tout ce qui bouge.
    pub etat: HashMap<String, f64>,
    pub etats: Vec<HashMap<String, f64>>,
    pub initial: Option<HashMap<String, f64>>,
    mobiles: HashSet<String>,
    libres: HashSet<String>,
    gardes: Vec<String>,
    pub titre: Option<String>,
    pub vue: Option<[f64; 4]>,
    pub repere: Option<String>,
    pub zooms: Vec<(P, N, String)>,
    pub bruts: Vec<(usize, String)>,
    pub reglages: usize,
    n_anim: usize,
    n_tmp: usize,
    tours: usize,
    fond: usize,
    /// Première portée du bloc courant : la figure, ou l'outil en cours.
    base: usize,
}

pub fn faute<T>(code: &'static str, l: Lieu, texte: impl Into<String>, aide: impl Into<String>) -> R<T> {
    Err(Avis { code, grave: true, ligne: l.ligne, col: l.col, fin: l.fin, texte: texte.into(), aide: aide.into() })
}
/// 0, 1, 2… → A, B, … Z, AA…
fn lettres(mut n: usize) -> String {
    let mut s = String::new();
    loop {
        s.insert(0, char::from(b'A' + (n % 26) as u8));
        if n < 26 { return s; }
        n = n / 26 - 1;
    }
}
fn est_degre(e: &Exp) -> bool {
    match &e.e { E::Degre(_) => true, E::Moins(a) => est_degre(a), E::Bin(_, a, b) => est_degre(a) || est_degre(b), _ => false }
}
/// Le nom d'un point tel qu'on l'écrit : A1 → $A_{1}$.
fn nom_affiche(n: &str) -> String {
    let i = n.find(|ch: char| ch.is_ascii_digit() || ch == '_' || ch == '\'').unwrap_or(n.len());
    let (tete, reste) = n.split_at(i);
    let indice: String = reste.chars().filter(|ch| *ch != '_' && *ch != '\'').collect();
    let primes: String = reste.chars().filter(|ch| *ch == '\'').collect();
    format!("${tete}{primes}{}$", if indice.is_empty() { String::new() } else { format!("_{{{indice}}}") })
}

fn animes(l: &[Instr], r: &mut HashSet<String>) {
    let mut geste = |g: &Geste| match g {
        Geste::Bouge(Exp { e: E::Nom(n), .. }, _) | Geste::Vers(n, _, _) => { r.insert(n.clone()); }
        _ => {}
    };
    for x in l { if let I::Gestes(g, _) = &x.i { g.iter().for_each(&mut geste); } }
    for x in l {
        match &x.i {
            I::Etape { corps, .. } | I::Pour(_, corps) | I::Outil { corps, .. } => animes(corps, r),
            I::Si(_, a, b) => { animes(a, r); animes(b, r); }
            _ => {}
        }
    }
}

/// Les lignes de gestes d'une étape ; une boucle répète la même idée et ne compte qu'une fois.
fn lignes_de_gestes(l: &[Instr]) -> usize {
    l.iter().map(|i| match &i.i { I::Gestes(..) => 1, I::Pour(_, c) => lignes_de_gestes(c), I::Si(_, a, b) => lignes_de_gestes(a).max(lignes_de_gestes(b)), _ => 0 }).sum()
}

impl Scene {
    pub fn new(avis: Vec<Avis>) -> Self {
        Scene {
            avis, portees: vec![HashMap::new()], animes: HashSet::new(), pris: HashSet::new(), defs: Vec::new(), connus: HashMap::new(), noms_points: Vec::new(), existe: HashMap::new(), directives: Vec::new(), guides: Vec::new(), suite: Vec::new(),
            elems: Vec::new(), index: HashMap::new(), etapes: Vec::new(), dans_etape: false, depart: Vec::new(), etat: HashMap::new(), etats: Vec::new(), initial: None, mobiles: HashSet::new(), libres: HashSet::new(), gardes: Vec::new(), titre: None, vue: None,
            repere: None, zooms: Vec::new(), bruts: Vec::new(), reglages: 0, n_anim: 0, n_tmp: 0, tours: 0, fond: 0, base: 0,
        }
    }
    pub fn joue(&mut self, l: &[Instr]) {
        animes(l, &mut self.animes);
        self.suite_(l);
        self.etats.push(self.etat.clone());
        self.conseils();
    }
    fn conseils(&mut self) {
        let mut oublies: Vec<(String, Lieu)> = self.portees[0].iter().filter(|(_, b)| !b.lu && matches!(&b.v, Val::Obj(_))).map(|(n, b)| (n.clone(), b.lieu)).collect();
        oublies.sort_by_key(|x| x.1.ligne);
        for (n, l) in oublies { self.conseille(JAMAIS_MONTRE, l, format!("« {n} » est défini, mais jamais montré."), format!("Ajoutez « trace {n} », ou retirez cette ligne.")); }
    }
    pub fn conseille(&mut self, code: &'static str, l: Lieu, texte: String, aide: String) {
        if !self.avis.iter().any(|a| a.code == code && a.ligne == l.ligne && a.texte == texte) {
            self.avis.push(Avis { code, grave: false, ligne: l.ligne, col: l.col, fin: l.fin, texte, aide });
        }
    }

    /* ---------- noms du moteur ---------- */
    /// Un nom de variable accepté par TikZ : des lettres seulement, jamais une commande LaTeX.
    fn nom_moteur(&mut self, n: &str) -> String {
        let mut s: String = n.chars().map(|ch| match ch { '\'' => 'p', ch if ch.is_ascii_digit() => char::from(b'a' + (ch as u8 - b'0')), ch => ch }).flat_map(|ch| cle(&ch.to_lowercase().to_string()).chars().map(move |x| if ch.is_uppercase() { x.to_ascii_uppercase() } else { x }).collect::<Vec<_>>()).filter(char::is_ascii_alphabetic).collect();
        let seule = s.len() == 1 && n.len() == 1;
        if !seule || matches!(s.as_str(), "x" | "y" | "t") { s.push('V'); }
        let mut r = s.clone();
        let mut k = 0;
        while ["", "x", "y"].iter().any(|z| self.pris.contains(&format!("{r}{z}"))) { r = format!("{s}{}", lettres(k)); k += 1; }
        self.pris.insert(r.clone());
        r
    }
    /// Un nom neuf : `an…` un geste, `ca…` un calcul, `si…` une condition.
    fn neuf(&mut self, genre: &str) -> String {
        loop {
            let k = if genre == "an" { &mut self.n_anim } else { &mut self.n_tmp };
            let n = format!("{genre}{}", lettres(*k));
            *k += 1;
            if self.pris.insert(n.clone()) { return n; }
        }
    }
    fn anim(&mut self) -> String {
        let n = self.neuf("an");
        self.etat.insert(n.clone(), 0.0);
        n
    }
    pub fn vaut(&self, n: &N) -> f64 {
        n.eval(&|v| self.etat.get(v).copied().unwrap_or(f64::NAN))
    }
    /// Recalcule toutes les valeurs dérivées après un mouvement.
    pub fn rafraichis(&self, etat: &mut HashMap<String, f64>) {
        for d in &self.defs {
            if let Def::Nb(n, x) = d {
                let v = x.eval(&|v| etat.get(v).copied().unwrap_or(f64::NAN));
                etat.insert(n.clone(), v);
            }
        }
    }
    /// Donne un nom à un calcul, pour ne le faire qu'une fois par image.
    pub fn pose(&mut self, n: N) -> N {
        if n.poids() < 2 { return n; }
        let mut libre = false;
        n.variables(&mut |v| libre |= matches!(&**v, "x" | "y"));
        if libre { return n; }
        let s = n.ecrit();
        if let Some(k) = self.connus.get(&s) { return var(k); }
        let k = self.neuf("ca");
        self.definis(&k, n);
        self.connus.insert(s, k.clone());
        var(&k)
    }
    fn definis(&mut self, k: &str, n: N) {
        let v = self.vaut(&n);
        self.etat.insert(k.into(), v);
        self.defs.push(Def::Nb(k.into(), n));
    }
    /// Un calcul intermédiaire né dans cette ligne : il peut prendre le nom que l'auteur donne.
    fn recent(&self, n: &N, avant: usize) -> bool {
        matches!(n, N::V(v) if v.starts_with("ca") && self.defs[avant..].iter().any(|d| matches!(d, Def::Nb(k, _) if **k == **v)))
    }
    fn renomme(&mut self, n: &N, k: &str, avant: usize) -> N {
        let N::V(v) = n else { return n.clone() };
        let r = var(k);
        for d in &mut self.defs[avant..] {
            match d {
                Def::Nb(m, x) => { if **m == **v { *m = k.into(); } *x = x.remplace(v, &r); }
                Def::Pt(_, p) => { for x in p { *x = x.remplace(v, &r); } }
            }
        }
        for m in self.connus.values_mut() { if **m == **v { *m = k.into(); } }
        if let Some(g) = self.existe.remove(&**v) { self.existe.insert(k.into(), g); }
        if let Some(x) = self.etat.remove(&**v) { self.etat.insert(k.into(), x); }
        r
    }
    pub fn pose_p(&mut self, p: P) -> P {
        let [x, y] = p;
        [self.pose(x), self.pose(y)]
    }

    /* ---------- portées ---------- */
    fn cherche(&mut self, n: &str) -> Option<&mut Liaison> {
        self.portees.iter_mut().rev().find_map(|p| p.get_mut(n))
    }
    fn lie(&mut self, n: &str, v: Val, aspect: Aspect, lieu: Lieu) {
        /* un outil ne touche pas aux noms de la figure ; « P[2] » survit à la boucle qui le crée */
        let neuf = if n.contains('[') { self.base } else { self.portees.len() - 1 };
        let i = self.portees.iter().rposition(|p| p.contains_key(n)).filter(|i| *i >= self.base).unwrap_or(neuf);
        self.portees[i].insert(n.into(), Liaison { v, aspect, lieu, lu: false });
    }
    fn tous_les_noms(&self) -> Vec<String> {
        let mut l: Vec<String> = self.portees.iter().flat_map(|p| p.keys().cloned()).collect();
        l.sort();
        l
    }

    /* ---------- instructions ---------- */
    fn suite_(&mut self, l: &[Instr]) -> Option<Val> {
        for x in l {
            self.tours += 1;
            if self.tours > 20_000 || self.elems.len() > 1500 {
                if self.tours < 1_000_000 { self.avis.push(Avis { code: LIMITE, grave: true, ligne: x.lieu.ligne, col: x.lieu.col, fin: x.lieu.fin, texte: "Figure trop lourde : trop d’objets ou de tours de boucle.".into(), aide: "Réduisez les bornes de vos boucles.".into() }); }
                self.tours = 1_000_000;
                return None;
            }
            match self.instruction(x) {
                Ok(Some(v)) => return Some(v),
                Ok(None) => {}
                Err(a) => {
                    if !self.avis.iter().any(|b| b.ligne == a.ligne && b.col == a.col && b.texte == a.texte) { self.avis.push(a); }
                    if let I::Def { cibles, aspect, .. } = &x.i { for z in cibles { self.lie(&nom_cible(z, None), Val::Rate, aspect.clone(), z.lieu); } }
                    if let I::Mobile { nom, .. } | I::Curseur { nom, .. } | I::Choix { nom, .. } | I::Bascule { nom, .. } = &x.i { self.lie(&nom.nom, Val::Rate, Aspect::default(), nom.lieu); }
                }
            }
        }
        None
    }
    fn instruction(&mut self, x: &Instr) -> R<Option<Val>> {
        let l = x.lieu;
        match &x.i {
            I::Titre(t) => self.titre = Some(t.clone()),
            I::Vue(a, b) => self.vue = Some(self.cadre(a, b)?),
            I::Repere { x: a, y: b, grille, valeurs, pas, noms } => {
                let v = self.cadre(a, b)?;
                let mut o: Vec<String> = Vec::new();
                if let Some(p) = pas { o.push(format!("pas={}", chiffres(self.constante(p)?))); }
                if !grille { o.push("sans grille".into()); }
                if !valeurs { o.push("sans valeurs".into()); }
                if let Some(n) = noms.first() { o.push(format!("x={{{n}}}")); }
                if let Some(n) = noms.get(1) { o.push(format!("y={{{n}}}")); }
                let k = v.map(chiffres);
                self.repere = Some(format!("\\repere[{}]{{{}:{}}}{{{}:{}}}", o.join(","), k[0], k[1], k[2], k[3]).replace("[]", ""));
                self.vue.get_or_insert([v[0] - 0.35, v[1] + 0.35, v[2] - 0.35, v[3] + 0.35]);
            }
            I::Curseur { nom, v, de, a, pas, texte } => {
                let deg = est_degre(v) || est_degre(de) || est_degre(a);
                let q = |s: &mut Self, e: &Exp| -> R<f64> { let x = s.constante(e)?; Ok(if deg { x.to_degrees() } else { x }) };
                let (x0, d, f) = (q(self, v)?, q(self, de)?, q(self, a)?);
                if d >= f { return faute(VALEUR, a.lieu, "Le curseur finit avant de commencer.", "Écrivez la plus petite valeur d’abord."); }
                if x0 < d - 1e-9 || x0 > f + 1e-9 { return faute(VALEUR, v.lieu, "La valeur de départ sort des bornes du curseur.", format!("Choisissez entre {} et {}.", chiffres(d), chiffres(f))); }
                let p = pas.as_ref().map(|p| q(self, p)).transpose()?;
                let k = self.reglage(&nom.nom);
                self.directives.push(format!("%! curseur {k} = {} [{}:{}{}] {{{}}}", chiffres(x0), chiffres(d), chiffres(f), p.map(|p| format!(":{}", chiffres(p))).unwrap_or_default(), texte.clone().unwrap_or_else(|| nom_affiche(&nom.nom))));
                self.etat.insert(k.clone(), x0);
                self.lie(&nom.nom, Val::Nb(if deg { N::f("rad", vec![var(&k)]) } else { var(&k) }), Aspect::default(), nom.lieu);
            }
            I::Choix { nom, v, noms } => {
                let x0 = self.constante(v)?;
                let k = self.reglage(&nom.nom);
                self.directives.push(format!("%! choix {k} = {} {{{}}}", chiffres(x0), noms.iter().map(|t| if t.contains(',') { format!("{{{t}}}") } else { t.clone() }).collect::<Vec<_>>().join(", ")));
                self.etat.insert(k.clone(), x0);
                self.lie(&nom.nom, Val::Nb(var(&k)), Aspect::default(), nom.lieu);
            }
            I::Bascule { nom, v, texte } => {
                let x0 = self.constante(v)?;
                let k = self.reglage(&nom.nom);
                self.directives.push(format!("%! bascule {k} = {} {{{texte}}}", chiffres(x0)));
                self.etat.insert(k.clone(), x0);
                self.lie(&nom.nom, Val::Nb(var(&k)), Aspect::default(), nom.lieu);
            }
            I::Mobile { nom, v, sur, dans, pas, aspect } => {
                let p = self.point(v)?;
                let p0 = [self.fixe(&p[0], v.lieu)?, self.fixe(&p[1], v.lieu)?];
                let mut d = format!("({},{})", chiffres(p0[0]), chiffres(p0[1]));
                if let Some(s) = sur { d.push_str(&self.support(s)?); }
                if let Some((a, b)) = dans { let q = self.cadre(a, b)?.map(chiffres); d.push_str(&format!(" dans {}:{} {}:{}", q[0], q[1], q[2], q[3])); }
                if let Some(p) = pas { d.push_str(&format!(" pas {}", chiffres(self.constante(p)?))); }
                let k = self.nom_moteur(&nom.nom);
                self.reglages += 1;
                self.directives.push(format!("%! point {k} = {d}"));
                let (kx, ky) = (format!("{k}x"), format!("{k}y"));
                self.etat.insert(kx.clone(), p0[0]);
                self.etat.insert(ky.clone(), p0[1]);
                let p = [var(&kx), var(&ky)];
                self.mobiles.insert(k.clone());
                self.libres.insert(k.clone());
                self.noms_points.push((k, p.clone(), true));
                self.lie(&nom.nom, Val::Pt(p), aspect.clone(), nom.lieu);
                /* un point que l'on déplace se voit toujours */
                let e = Exp { e: E::Nom(nom.nom.clone()), lieu: nom.lieu };
                if !self.dans_etape { self.geste(&Geste::Sur("place", vec![e], Aspect { couleur: aspect.couleur.clone().or(Some("blue".into())), ..Aspect::default() }), l, &mut Vec::new())?; }
            }
            I::Def { cibles, v, aspect, montre } => {
                let avant = self.defs.len();
                let x = self.exp(v)?;
                self.definition(cibles, x, v, aspect, avant)?;
                if let Some((g, r)) = montre {
                    let e = cibles.iter().map(|z| Exp { e: match &z.indice { None => E::Nom(z.nom.clone()), Some(k) => E::Indice(z.nom.clone(), k.clone().into()) }, lieu: z.lieu }).collect();
                    self.gestes(&[Geste::Sur(g, e, Aspect::default())], r, l)?;
                }
            }
            I::Fonction { nom, params, corps } => self.lie(nom, Val::Fonc(Rc::new(Fonc { params: params.clone(), corps: Corps::Exp(corps.clone()) })), Aspect::default(), l),
            I::Outil { nom, params, corps } => self.lie(nom, Val::Fonc(Rc::new(Fonc { params: params.clone(), corps: Corps::Outil(corps.clone()) })), Aspect::default(), l),
            I::Donne(e) => return self.exp(e).map(Some),
            I::Gestes(g, r) => self.gestes(g, r, l)?,
            I::Style(e, a) => {
                for x in e {
                    if let E::Nom(n) = &x.e && let Some(b) = self.cherche(n) { fusionne(&mut b.aspect, a); }
                    for (o, _, _) in self.objets(x)? { if let Some(i) = self.index.get(&format!("{o:?}")).copied() { fusionne(&mut self.elems[i].aspect, a); } }
                }
            }
            I::Etape { texte, bilan, corps } => {
                if self.dans_etape || self.fond > 0 || self.portees.len() > 1 { return faute(ECRITURE, l, "Une étape ne s’écrit pas dans un autre bloc.", "Ramenez-la au bord gauche."); }
                if self.initial.is_none() { self.initial = Some(self.etat.clone()); }
                self.dans_etape = true;
                self.etapes.push(Etape { texte: String::new(), bilan: *bilan, temps: Vec::new() });
                self.suite_(corps);
                self.dans_etape = false;
                self.etats.push(self.etat.clone());
                let t = self.texte_ici(texte, l)?;
                let mots = sans_formules(&t).split_whitespace().count();
                if mots > 18 { self.conseille(DIDACTIQUE, l, format!("Cette phrase a {mots} mots."), "Une dizaine de mots suffit : l’élève regarde en même temps.".into()); }
                if let Some(e) = self.etapes.last_mut() {
                    e.texte = t;
                    let n = lignes_de_gestes(corps);
                    if n > 5 { self.conseille(DIDACTIQUE, l, format!("Cette étape enchaîne {n} gestes."), "Une étape, une idée : coupez-la en deux.".into()); }
                }
            }
            I::Affiche(t, si) => {
                let t = self.gabarit(t, l)?;
                let s = si.as_ref().map(|e| self.nombre(e)).transpose()?;
                self.suite.push(format!("%! affiche {{{t}}}{}", s.map(|s| format!(" si {}", s.ecrit())).unwrap_or_default()));
            }
            I::Mission(t, e) => {
                let c = self.nombre(e)?;
                let t = self.gabarit(t, l)?;
                self.suite.push(format!("%! mission {{{t}}} : {}", c.ecrit()));
            }
            I::Guide(n, t) => {
                let mut l2 = Vec::new();
                for x in n {
                    let Some(Val::Pt(p)) = self.cherche(x).map(|b| b.v.clone()) else { return faute(NATURE, l, format!("« {x} » n’est pas un point mobile."), "") };
                    let s = coord(&p);
                    l2.push(self.noms_points.iter().find(|(_, q, _)| coord(q) == s).map(|x| x.0.clone()).unwrap_or_default());
                }
                self.guides.push(format!("% guide {} : {t}", l2.join(" ")));
            }
            I::Pour(t, corps) => {
                let (a, pas) = (self.constante(&t.de)?, t.pas.as_ref().map(|p| self.constante(p)).transpose()?.unwrap_or(1.0));
                if pas == 0.0 { return faute(VALEUR, t.a.lieu, "Un pas nul ne finit jamais.", ""); }
                let fin = self.nombre(&t.a)?;
                /* une borne qui dépend d'un réglage : on prépare tous les tours, chacun paraît quand il le faut */
                let (b, garde) = match fin.cst() { Some(b) => (b, false), None => (self.plus_grand(&fin, t.a.lieu)?, true) };
                let n = ((b - a) / pas + 1e-9).floor();
                if n > 2000.0 { return faute(LIMITE, t.a.lieu, format!("Cette boucle ferait {} tours.", n + 1.0), "2000 au plus."); }
                for i in 0..=(n as i64).max(-1) {
                    let k = a + i as f64 * pas;
                    self.portees.push(HashMap::from([(t.v.clone(), Liaison { v: Val::Nb(c(k)), aspect: Aspect::default(), lieu: l, lu: true })]));
                    if garde { let g = self.garde(N::op("<=", c(k), fin.clone())); self.gardes.push(g); }
                    let r = self.suite_(corps);
                    if garde { self.gardes.pop(); }
                    self.portees.pop();
                    if r.is_some() { return Ok(r); }
                    if self.tours >= 1_000_000 { break; }
                }
            }
            I::Si(e, oui, non) => {
                let x = self.nombre(e)?;
                if let Some(v) = x.cst() {
                    return Ok(self.suite_(if v == 0.0 { non } else { oui }));
                }
                for (x, corps) in [(x.clone(), oui), (N::f("not", vec![x]), non)] {
                    if corps.is_empty() { continue; }
                    let g = self.garde(x);
                    self.gardes.push(g);
                    self.portees.push(HashMap::new());
                    let r = self.suite_(corps);
                    self.portees.pop();
                    self.gardes.pop();
                    if r.is_some() { return faute(NATURE, l, "« donne » ne peut pas dépendre d’un réglage.", "Utilisez si(condition, a, b)."); }
                }
            }
            I::Tikz(lignes) => for (_, t) in lignes { self.bruts.push((self.elems.len(), t.clone())); },
        }
        Ok(None)
    }
    fn reglage(&mut self, n: &str) -> String {
        self.reglages += 1;
        let k = self.nom_moteur(n);
        self.libres.insert(k.clone());
        k
    }
    pub fn garde(&mut self, x: N) -> String {
        let s = x.ecrit();
        if let Some(k) = self.connus.get(&s) { return k.clone(); }
        let k = self.neuf("si");
        self.definis(&k, x);
        self.connus.insert(s, k.clone());
        k
    }
    /// La plus grande valeur d'une borne quand les réglages parcourent leurs intervalles.
    fn plus_grand(&mut self, n: &N, l: Lieu) -> R<f64> {
        let mut bornes: Vec<(String, f64, f64)> = Vec::new();
        for d in &self.directives {
            if let Some((k, r)) = d.strip_prefix("%! curseur ").and_then(|r| r.split_once(" = ")) && let Some(b) = r.split(['[', ']']).nth(1) {
                let q: Vec<f64> = b.split(':').filter_map(|x| x.parse().ok()).collect();
                if q.len() >= 2 { bornes.push((k.into(), q[0], q[1])); }
            }
        }
        let mut m = self.vaut(n);
        for (k, a, b) in &bornes { for v in [a, b] { let mut e = self.etat.clone(); e.insert(k.clone(), *v); self.rafraichis(&mut e); m = m.max(n.eval(&|z| e.get(z).copied().unwrap_or(f64::NAN))); } }
        if m.is_finite() { Ok(m) } else { faute(VALEUR, l, "Cette borne n’est pas un nombre.", "") }
    }
    fn support(&mut self, e: &Exp) -> R<String> {
        let q = |s: &mut Self, p: &P| { let k = s.nomme_point(p); if k.contains(|c: char| c == '{' || c == '\\') { let n = s.nom_moteur("s"); s.defs.push(Def::Pt(n.clone(), p.clone())); s.noms_points.push((n.clone(), p.clone(), false)); n } else { k.trim_matches(|c| (c == '(' || c == ')') && !k.contains(',')).to_string() } };
        Ok(match self.objet(e)?.as_ref() {
            Obj::Cercle(o, r) => { let o = q(self, o); let r = self.pose(r.clone()); format!(" sur cercle {o} {}", if r.poids() > 0 { r.ecrit() } else { arg(&r) }) }
            Obj::Segment(a, b) | Obj::Fleche(a, b) => { let (a, b) = (q(self, a), q(self, b)); format!(" sur segment {a} {b}") }
            Obj::Droite(a, b) | Obj::Demi(a, b) => { let (a, b) = (q(self, a), q(self, b)); format!(" sur droite {a} {b}") }
            Obj::Courbe(N::V(v), y, a, b) if &**v == "x" => format!(" sur courbe {{{}}} dans {}:{}", y.ecrit(), chiffres(self.fixe(a, e.lieu)?), chiffres(self.fixe(b, e.lieu)?)),
            _ => return faute(NATURE, e.lieu, "Un point mobile glisse sur un segment, une droite, un cercle ou une courbe.", "Par exemple : mobile M = (2, 0) sur c"),
        })
    }
    fn definition(&mut self, cibles: &[Cible], x: Val, v: &Exp, aspect: &Aspect, avant: usize) -> R<()> {
        let valeurs = if cibles.len() == 1 { vec![x] } else {
            match x {
                Val::Liste(q) if q.len() >= cibles.len() => q,
                Val::Liste(q) => return faute(ARGUMENTS, v.lieu, format!("{} noms attendent une valeur, il y en a {}.", cibles.len(), q.len()), ""),
                Val::Rate => vec![Val::Rate; cibles.len()],
                x => return faute(NATURE, v.lieu, format!("Plusieurs noms attendent une liste, pas {}.", x.nature()), "Par exemple : A, B = [(0, 0), (3, 1)]"),
            }
        };
        for (z, mut x) in cibles.iter().zip(valeurs) {
            let ind = z.indice.as_ref().map(|k| self.constante(k)).transpose()?;
            let nom = nom_cible(z, ind);
            if cle(&nom).as_str() == "pi" { return faute(ECRITURE, z.lieu, "« pi » est déjà le nombre π.", "Choisissez un autre nom."); }
            let bouge = self.animes.contains(&nom);
            x = match x {
                Val::Nb(n) if bouge => {
                    let deg = matches!(n, N::F("rad", _)) || est_degre(v);
                    let v0 = self.fixe(&n, v.lieu)?;
                    let v0 = if deg { v0.to_degrees() } else { v0 };
                    let k = self.nom_moteur(&nom);
                    self.etat.insert(k.clone(), v0);
                    self.depart.push((k.clone(), chiffres(v0)));
                    Val::Nb(if deg { N::f("rad", vec![var(&k)]) } else { var(&k) })
                }
                Val::Nb(n) if self.recent(&n, avant) => { let k = self.nom_moteur(&nom); Val::Nb(self.renomme(&n, &k, avant)) }
                Val::Nb(n) if n.poids() >= 1 => {
                    let mut libre = false;
                    n.variables(&mut |v| libre |= matches!(&**v, "x" | "y"));
                    if libre { Val::Nb(n) } else { let k = self.nom_moteur(&nom); self.definis(&k, n); Val::Nb(var(&k)) }
                }
                Val::Pt(p) => {
                    let k = self.nom_moteur(&nom);
                    let q = if bouge {
                        let mut q = Vec::new();
                        for (s, n) in ["x", "y"].iter().zip(&p) {
                            let v0 = self.fixe(n, v.lieu)?;
                            let kk = format!("{k}{s}");
                            self.etat.insert(kk.clone(), v0);
                            self.depart.push((kk.clone(), chiffres(v0)));
                            q.push(var(&kk));
                        }
                        [q[0].clone(), q[1].clone()]
                    } else {
                        let [a, b] = p;
                        let f = |s: &mut Self, n: N, z: &str| { let kk = format!("{k}{z}"); if s.recent(&n, avant) { s.renomme(&n, &kk, avant) } else if n.poids() > 0 { s.definis(&kk, n); var(&kk) } else { n } };
                        [f(self, a, "x"), f(self, b, "y")]
                    };
                    self.defs.push(Def::Pt(k.clone(), q.clone()));
                    self.noms_points.push((k, q.clone(), false));
                    Val::Pt(q)
                }
                x => x,
            };
            if let Val::Nb(n) = &x && !self.vaut(n).is_finite() && n.cst().is_some() { return faute(VALEUR, v.lieu, "Ce calcul n’a pas de résultat.", "Division par zéro, ou racine d’un nombre négatif."); }
            self.lie(&nom, x, aspect.clone(), z.lieu);
        }
        Ok(())
    }

    /* ---------- gestes ---------- */
    fn gestes(&mut self, g: &[Geste], r: &Rythme, l: Lieu) -> R<()> {
        let mut v = Vec::new();
        let mut defaut = 0.0f64;
        for x in g {
            if let Geste::Attends(d) = x {
                if !self.dans_etape { return faute(ECRITURE, l, "« attends » se joue dans une étape.", ""); }
                if let Some(e) = self.etapes.last_mut() { e.temps.push(Temps { v: Vec::new(), r: Rythme { duree: Some(*d), ..Rythme::default() }, defaut: *d }); }
                continue;
            }
            defaut = defaut.max(match x { Geste::Sur("place" | "pousse", ..) => 0.6, Geste::Sur("montre" | "cache" | "colore", ..) => 0.8, Geste::Sur("ecris" | "souligne" | "entoure" | "signale", ..) => 1.0, Geste::Sur(..) => 1.2, _ => 1.6 });
            if r.cascade && let Geste::Sur(k, e, a) = x { for z in e { self.geste(&Geste::Sur(k, vec![z.clone()], a.clone()), l, &mut v)?; } } else { self.geste(x, l, &mut v)?; }
        }
        if v.is_empty() { return Ok(()); }
        for (n, x) in &v {
            if let Some(q) = x.strip_prefix('(').and_then(|q| q.strip_suffix(')')).and_then(|q| q.split_once(',')) {
                for (s, q) in [("x", q.0), ("y", q.1)] { self.etat.insert(format!("{n}{s}"), q.parse().unwrap_or(0.0)); }
            } else { self.etat.insert(n.clone(), x.parse().unwrap_or(0.0)); }
        }
        let mut e = std::mem::take(&mut self.etat);
        self.rafraichis(&mut e);
        self.etat = e;
        if let Some(e) = self.etapes.last_mut() { e.temps.push(Temps { v, r: r.clone(), defaut }); }
        Ok(())
    }
    fn geste(&mut self, g: &Geste, l: Lieu, v: &mut Vec<(String, String)>) -> R<()> {
        let scene = |s: &Self| if s.dans_etape { Ok(()) } else { faute(ECRITURE, l, "Ce geste se joue dans une étape.", "Écrivez d’abord : étape \"Une phrase courte.\" :") };
        match g {
            Geste::Sur(genre, exps, a) => {
                let mut l2 = Vec::new();
                for e in exps {
                    /* un nombre, un texte sans place, un schéma… : l'erreur dit quoi écrire */
                    let mut o = self.objets(e)?;
                    /* « trace [(0, 0), (4, 1)] » : entre crochets, deux points font un segment, comme au tableau */
                    if *genre == "trace" && let E::Liste(q) = &e.e && q.len() == 2 && let [(p, ..), (s, ..)] = &o[..] && let (Obj::Point(p), Obj::Point(s)) = (&**p, &**s) {
                        o = vec![(Obj::Segment(p.clone(), s.clone()).into(), None, Aspect::default())];
                    }
                    l2.extend(o);
                }
                if *genre == "trace" && !l2.is_empty() && l2.iter().all(|(o, ..)| matches!(**o, Obj::Point(_))) {
                    self.conseille(ECRITURE, l, "« trace » ne reçoit ici que des points : aucun trait n’apparaîtra.".into(), "Un segment s’écrit [AB] ou segment(A, B) ; pour des points, « place ».".into());
                }
                match *genre {
                    "trace" | "montre" | "place" | "ecris" | "pousse" => {
                        let q = if self.dans_etape { Some(self.anim()) } else { None };
                        let mut servi = false;
                        let dernier = l2.len().saturating_sub(1);
                        for (rang, (o, nom, base)) in l2.into_iter().enumerate() {
                            let k = format!("{o:?}");
                            let mut asp = base;
                            /* « nommé » vaut pour le dernier objet cité ; la couleur, pour tous */
                            let sans;
                            fusionne(&mut asp, if rang == dernier { a } else { sans = Aspect { nom: None, position: None, ..a.clone() }; &sans });
                            if let Some(t) = &mut asp.nom { t.0 = self.gabarit(&t.0.clone(), t.1)?; }
                            /* sous une autre condition, c'est un autre objet : une lampe tracée puis « rempli » si … garde ses deux états */
                            if let Some(i) = self.index.get(&k).copied().filter(|i| !self.elems[*i].eclat && self.elems[*i].garde == self.gardes) {
                                fusionne(&mut self.elems[i].aspect, &asp);
                                match (&self.elems[i].absent, self.dans_etape) {
                                    (Some(z), true) if self.etat.get(z) == Some(&1.0) => v.push((z.clone(), "0".into())),
                                    _ if self.dans_etape => self.conseille(ECRITURE, l, "Cet objet est déjà à l’écran.".into(), "Pour attirer l’œil, écrivez « signale ».".into()),
                                    _ => {}
                                }
                                continue;
                            }
                            servi = true;
                            self.index.insert(k, self.elems.len());
                            let nom = if asp.sans_nom || !matches!(*o, Obj::Point(_)) { None } else { nom };
                            self.elems.push(Elem { lieu: l, obj: o, nom, aspect: asp, app: q.clone().map(|q| (*genre, q)), absent: None, teintes: Vec::new(), attention: Vec::new(), mues: Vec::new(), avance: None, garde: self.gardes.clone(), eclat: false });
                        }
                        if servi && let Some(q) = q { v.push((q, "1".into())); }
                    }
                    "cache" => {
                        scene(self)?;
                        let q = self.anim();
                        for (i, l) in self.visibles(l2, l)? {
                            if self.elems[i].absent.is_none() { self.elems[i].absent = Some(q.clone()); }
                            let z = self.elems[i].absent.clone().unwrap_or_default();
                            if self.etat.get(&z) == Some(&1.0) { self.conseille(ECRITURE, l, "Cet objet est déjà caché.".into(), String::new()); }
                            if !v.iter().any(|x| x.0 == z) { v.push((z, "1".into())); }
                        }
                    }
                    "colore" => {
                        let Some(t) = &a.couleur else { return faute(ECRITURE, l, "Quelle couleur ?", "Par exemple : colore AB en bleu") };
                        if !self.dans_etape { for (o, _, _) in l2 { if let Some(i) = self.index.get(&format!("{o:?}")).copied() { self.elems[i].aspect.couleur = Some(t.clone()); } } return Ok(()); }
                        let q = self.anim();
                        for (i, _) in self.visibles(l2, l)? { self.elems[i].teintes.push((t.clone(), q.clone())); }
                        v.push((q, "1".into()));
                    }
                    genre => {
                        scene(self)?;
                        let q = self.anim();
                        /* « signale IJ » : un côté d'une forme déjà tracée n'a pas besoin de l'être à part */
                        for (o, _, base) in &l2 {
                            let k = format!("{o:?}");
                            if !self.index.contains_key(&k) && matches!(**o, Obj::Segment(..) | Obj::Fleche(..) | Obj::Poly(..) | Obj::Cercle(..) | Obj::Arc(..) | Obj::Droite(..) | Obj::Demi(..) | Obj::Courbe(..) | Obj::Ellipse(..)) {
                                self.index.insert(k, self.elems.len());
                                self.elems.push(Elem { lieu: l, obj: o.clone(), nom: None, aspect: base.clone(), app: None, absent: None, teintes: Vec::new(), attention: Vec::new(), mues: Vec::new(), avance: None, garde: self.gardes.clone(), eclat: true });
                            }
                        }
                        for (i, _) in self.visibles(l2, l)? { self.elems[i].attention.push((genre, q.clone())); }
                        v.push((q, "1".into()));
                    }
                }
            }
            Geste::Transforme(a, b) => {
                scene(self)?;
                let (x, y) = (self.objets(a)?, self.objets(b)?);
                if x.len() != y.len() { return faute(ARGUMENTS, b.lieu, "Il faut autant d’objets à l’arrivée qu’au départ.", ""); }
                let q = self.anim();
                for ((o, _, _), (o2, _, base)) in x.into_iter().zip(y) {
                    if matches!(*o, Obj::Texte(..)) != matches!(*o2, Obj::Texte(..)) || matches!(*o, Obj::Point(_)) || matches!(*o2, Obj::Point(_) | Obj::Schema { .. }) {
                        return faute(NATURE, b.lieu, "Une forme devient une forme, une formule devient une formule.", "Pour un point, écrivez « bouge A vers … ».");
                    }
                    let i = self.visibles(vec![(o, None, Aspect::default())], a.lieu)?[0].0;
                    self.index.insert(format!("{o2:?}"), i);
                    self.elems[i].mues.push((o2, base, q.clone()));
                }
                v.push((q, "1".into()));
            }
            Geste::Bouge(a, b) => {
                scene(self)?;
                let Val::Pt(p) = self.exp(a)? else { return faute(NATURE, a.lieu, "Seul un point se déplace ainsi.", "Pour un nombre : a vers 5. Pour une formule : transforme F en G.") };
                let d = self.point(b)?;
                let s = coord(&p);
                let Some(k) = self.noms_points.iter().rev().find(|(_, q, _)| coord(q) == s).map(|x| x.0.clone()) else { return faute(NATURE, a.lieu, "Donnez d’abord un nom à ce point.", "Par exemple : A = (0, 0)") };
                let d = [self.vaut(&d[0]), self.vaut(&d[1])];
                if !(d[0].is_finite() && d[1].is_finite()) { return faute(VALEUR, b.lieu, "Cette arrivée n’est pas un point.", ""); }
                if self.mobiles.contains(&k) { v.push((k, format!("({},{})", chiffres(d[0]), chiffres(d[1])))); } else {
                    if !self.etat.contains_key(&format!("{k}x")) || p[0].cst().is_some() { return faute(NATURE, a.lieu, "Ce point est construit : il suit les autres.", "Déplacez un point donné par ses coordonnées."); }
                    v.push((format!("{k}x"), chiffres(d[0])));
                    v.push((format!("{k}y"), chiffres(d[1])));
                }
            }
            Geste::Vers(n, l2, e) => {
                scene(self)?;
                let Some(b) = self.cherche(n) else { return self.inconnu(n, *l2) };
                b.lu = true;
                let (k, deg) = match &b.v {
                    Val::Nb(N::V(k)) => (k.to_string(), false),
                    Val::Nb(N::F("rad", a)) if matches!(a[0], N::V(_)) => (a[0].ecrit()[1..].into(), true),
                    Val::Rate => return Ok(()),
                    x => { let t = x.nature(); return faute(NATURE, *l2, format!("« {n} » est {t} : il ne change pas ainsi."), "« vers » s’applique à un nombre ou à un curseur."); }
                };
                if self.defs.iter().any(|d| matches!(d, Def::Nb(x, _) if *x == k)) { return faute(NATURE, *l2, format!("« {n} » est calculé : il suit les valeurs dont il dépend."), "Faites varier l’une d’elles."); }
                let x = self.nombre(e)?;
                let x = self.vaut(&x);
                if !x.is_finite() { return faute(VALEUR, e.lieu, "Cette valeur n’est pas un nombre.", ""); }
                v.push((k, chiffres(if deg { x.to_degrees() } else { x })));
            }
            Geste::Zoome(z) => {
                scene(self)?;
                match z {
                    Some((p, k)) => { let p = self.point(p)?; let k = self.nombre(k)?; let q = self.anim(); self.zooms.push((p, k, q.clone())); v.push((q, "1".into())); }
                    None => { let Some((_, _, q)) = self.zooms.iter().rev().find(|z| self.etat.get(&z.2) == Some(&1.0)) else { return faute(ECRITURE, l, "Il n’y a pas de zoom à défaire.", "") }; v.push((q.clone(), "0".into())); }
                }
            }
            Geste::Avance(s, n) => {
                scene(self)?;
                let l2 = self.objets(s)?;
                let n = self.constante(n)?;
                for (o, _, base) in l2 {
                    let Obj::Schema { avance: true, .. } = &*o else { return faute(NATURE, s.lieu, "Cet objet ne se construit pas pas à pas.", "« avance » s’applique à un schéma : bande, arbre, tableau_signes…") };
                    let k = format!("{o:?}");
                    let i = self.index.get(&k).copied().unwrap_or_else(|| {
                        self.index.insert(k, self.elems.len());
                        self.elems.push(Elem { lieu: l, obj: o.clone(), nom: None, aspect: base, app: None, absent: None, teintes: Vec::new(), attention: Vec::new(), mues: Vec::new(), avance: None, garde: self.gardes.clone(), eclat: false });
                        self.elems.len() - 1
                    });
                    if self.elems[i].avance.is_none() { let q = self.anim(); self.elems[i].avance = Some(q); }
                    v.push((self.elems[i].avance.clone().unwrap_or_default(), chiffres(n)));
                }
            }
            Geste::Attends(_) => {}
        }
        Ok(())
    }
    fn visibles(&mut self, l: Vec<(Ref, Option<String>, Aspect)>, lieu: Lieu) -> R<Vec<(usize, Lieu)>> {
        l.into_iter().map(|(o, n, _)| self.index.get(&format!("{o:?}")).map(|i| (*i, lieu)).map_or_else(|| faute(VALEUR, lieu, format!("{} n’est pas encore à l’écran.", n.map_or("Cet objet".to_string(), |n| format!("« {n} »"))), "Montrez-le d’abord : trace, place ou écris."), Ok)).collect()
    }
    /// Les objets à dessiner que désigne une expression, avec le nom et l'aspect de leur définition.
    fn objets(&mut self, e: &Exp) -> R<Vec<(Ref, Option<String>, Aspect)>> {
        let (nom, aspect) = match &e.e {
            E::Nom(n) => { let a = self.cherche(n).map(|b| { b.lu = true; b.aspect.clone() }); if a.is_none() && let Some(o) = self.colles(n) { return Ok(vec![(o.into(), None, Aspect::default())]); } (Some(n.clone()), a.unwrap_or_default()) }
            E::Indice(n, k) => { let k = self.constante(k)?; let m = nom_cible(&Cible { nom: n.clone(), indice: None, lieu: e.lieu }, Some(k)); let a = self.cherche(&m).map(|b| { b.lu = true; b.aspect.clone() }); (Some(format!("{n}{}", chiffres(k))), a.unwrap_or_default()) }
            _ => (None, Aspect::default()),
        };
        let v = self.exp(e)?;
        self.deplie(v, nom, &aspect, e.lieu)
    }
    fn deplie(&mut self, v: Val, nom: Option<String>, a: &Aspect, l: Lieu) -> R<Vec<(Ref, Option<String>, Aspect)>> {
        Ok(match v {
            Val::Pt(p) => vec![(Obj::Point(p).into(), nom, a.clone())],
            Val::Obj(o) => vec![(o, nom, a.clone())],
            Val::Liste(q) => { let mut r = Vec::new(); for x in q { r.extend(self.deplie(x, None, a, l)?); } r }
            Val::Rate => Vec::new(),
            Val::Txt(_) => return faute(NATURE, l, "Où écrire ce texte ?", "Par exemple : écris \"$x$\" en (2, 1), ou au-dessus de A."),
            Val::Vec(_) => return faute(NATURE, l, "Ce vecteur n’a pas de point de départ.", "Écrivez vecteur(A, B)."),
            Val::Fonc(_) => return faute(NATURE, l, "Une fonction se dessine par sa courbe.", format!("Écrivez : trace courbe({})", nom.unwrap_or("f".into()))),
            v => return faute(NATURE, l, format!("Ici, il faut un objet à dessiner, pas {}.", v.nature()), "Pour montrer une valeur : écris \"$a={=a}$\" en (0, 0)."),
        })
    }
    /// AB, ABC : des noms de points accolés désignent un segment ou un polygone.
    fn colles(&mut self, n: &str) -> Option<Obj> {
        let l = points_colles(n);
        if l.len() < 2 { return None; }
        let mut p = Vec::new();
        for x in &l { let b = self.cherche(x)?; b.lu = true; if let Val::Pt(q) = &b.v { p.push(q.clone()); } else { return None; } }
        Some(if p.len() == 2 { Obj::Segment(p[0].clone(), p[1].clone()) } else { Obj::Poly(p, true) })
    }
    fn objet(&mut self, e: &Exp) -> R<Ref> {
        let mut l = self.objets(e)?;
        if l.len() == 1 { Ok(l.remove(0).0) } else { faute(NATURE, e.lieu, "Un seul objet est attendu ici.", "") }
    }

    /* ---------- expressions ---------- */
    pub fn inconnu<T>(&mut self, n: &str, l: Lieu) -> R<T> {
        let noms = self.tous_les_noms();
        let mut l2: Vec<&str> = noms.iter().map(String::as_str).collect();
        for m in catalogue::noms() { l2.push(m); }
        let aide = suggestion(n, l2.into_iter());
        faute(NOM_INCONNU, l, format!("« {n} » n’est pas défini."), if aide.is_empty() { format!("Définissez-le plus haut : {n} = …") } else { aide })
    }
    pub fn nombre(&mut self, e: &Exp) -> R<N> {
        match self.exp(e)? {
            Val::Nb(n) => Ok(n),
            Val::Rate => Ok(c(1.0)),
            v => faute(NATURE, e.lieu, format!("Un nombre est attendu, pas {}.", v.nature()), ""),
        }
    }
    pub fn point(&mut self, e: &Exp) -> R<P> {
        match self.exp(e)? {
            Val::Pt(p) => Ok(p),
            Val::Rate => Ok([c(0.0), c(0.0)]),
            v => faute(NATURE, e.lieu, format!("Un point est attendu, pas {}.", v.nature()), "Un point s’écrit (2, 1), ou par son nom."),
        }
    }
    /// Une valeur connue dès l'écriture.
    pub fn constante(&mut self, e: &Exp) -> R<f64> {
        let n = self.nombre(e)?;
        self.fixe(&n, e.lieu)
    }
    pub fn fixe(&self, n: &N, l: Lieu) -> R<f64> {
        match n.cst() {
            Some(x) if x.is_finite() => Ok(x),
            Some(_) => faute(VALEUR, l, "Ce calcul n’a pas de résultat.", "Division par zéro, ou racine d’un nombre négatif."),
            None => faute(VALEUR, l, "Ici, il faut une valeur fixe, qui ne dépend d’aucun réglage.", ""),
        }
    }
    pub fn plage(&mut self, e: &Exp) -> R<(N, N)> {
        match self.exp(e)? {
            Val::Plage(a, b) => Ok((a, b)),
            Val::Rate => Ok((c(0.0), c(1.0))),
            v => faute(NATURE, e.lieu, format!("Un intervalle est attendu, pas {}.", v.nature()), "Par exemple : -2..5"),
        }
    }
    fn cadre(&mut self, a: &Exp, b: &Exp) -> R<[f64; 4]> {
        let mut r = [0.0; 4];
        for (i, e) in [a, b].into_iter().enumerate() {
            let (x, y) = self.plage(e)?;
            r[2 * i] = self.fixe(&x, e.lieu)?;
            r[2 * i + 1] = self.fixe(&y, e.lieu)?;
            if r[2 * i + 1] <= r[2 * i] { return faute(VALEUR, e.lieu, "Cet intervalle finit avant de commencer.", "Écrivez la plus petite borne d’abord."); }
        }
        Ok(r)
    }
    pub fn exp(&mut self, e: &Exp) -> R<Val> {
        let l = e.lieu;
        Ok(match &e.e {
            E::Nb(x) => Val::Nb(c(*x)),
            E::Txt(t) => Val::Txt(self.gabarit(t, l)?),
            E::Nom(n) => {
                if let Some(b) = self.cherche(n) { b.lu = true; return Ok(b.v.clone()); }
                /* f' : la fonction dérivée */
                if let Some(b) = n.strip_suffix('\'') && let Some(Val::Fonc(f)) = self.definition_de(b) { return Ok(Val::Fonc(self.derivee(&f, l)?.into())); }
                match (cle(n).as_str(), self.colles(n)) {
                    ("pi" | "π", _) => Val::Nb(c(std::f64::consts::PI)),
                    ("e", _) => Val::Nb(c(std::f64::consts::E)),
                    ("oui" | "vrai", _) => Val::Nb(c(1.0)),
                    ("non" | "faux", _) => Val::Nb(c(0.0)),
                    (_, Some(Obj::Segment(a, b))) => { let n = crate::nombre::norme(&crate::nombre::ecart(&a, &b)); Val::Nb(self.pose(n)) } /* AB dans un calcul : la longueur */
                    (_, Some(o)) => Val::Obj(o.into()),
                    _ => return self.inconnu(n, l),
                }
            }
            E::Moins(a) => match self.exp(a)? {
                Val::Nb(n) => Val::Nb(n.oppose()),
                Val::Vec(v) => Val::Vec(v.map(N::oppose)),
                Val::Obj(o) if matches!(*o, Obj::Fleche(..)) => Val::Vec(self.vecteur(&Val::Obj(o), l)?.map(N::oppose)),
                Val::Rate => Val::Rate,
                v => return faute(NATURE, l, format!("On ne prend pas l’opposé d’{}.", v.nature()), ""),
            },
            E::Degre(a) => { let n = self.nombre(a)?; Val::Nb(N::f("rad", vec![n])) }
            E::Bin(o, a, b) => {
                let (x, y) = (self.exp(a)?, self.exp(b)?);
                self.binaire(o, x, y, l)?
            }
            E::Couple(a, b) => { let p = [self.nombre(a)?, self.nombre(b)?]; Val::Pt(self.pose_p(p)) }
            E::Plage(a, b) => Val::Plage(self.nombre(a)?, self.nombre(b)?),
            E::Liste(q) => {
                if let [Exp { e: E::Nom(n), .. }] = q.as_slice() && self.cherche(n).is_none() && let Some(o @ Obj::Segment(..)) = self.colles(n) { return Ok(Val::Obj(o.into())); }
                Val::Liste(q.iter().map(|x| self.exp(x)).collect::<R<_>>()?)
            }
            E::Chaque(x, t) => {
                let (a, b, p) = (self.constante(&t.de)?, self.constante(&t.a)?, t.pas.as_ref().map(|p| self.constante(p)).transpose()?.unwrap_or(1.0));
                let n = ((b - a) / p + 1e-9).floor();
                if !(0.0..=2000.0).contains(&n) { return faute(LIMITE, l, "Cette liste est vide ou trop longue.", "2000 éléments au plus."); }
                let mut r = Vec::new();
                for i in 0..=n as i64 {
                    self.portees.push(HashMap::from([(t.v.clone(), Liaison { v: Val::Nb(c(a + i as f64 * p)), aspect: Aspect::default(), lieu: l, lu: true })]));
                    let v = self.exp(x);
                    self.portees.pop();
                    r.push(v?);
                }
                Val::Liste(r)
            }
            E::Droite(n) | E::Demi(n) => {
                if let Some(b) = self.cherche(n) { b.lu = true; return Ok(b.v.clone()); }
                let Some(Obj::Segment(a, b)) = self.colles(n) else { let p = points_colles(n); let m = p.iter().find(|x| self.cherche(x).is_none()).cloned().unwrap_or(n.clone()); return self.inconnu(&m, l) };
                Val::Obj(if matches!(e.e, E::Droite(_)) { Obj::Droite(a, b) } else { Obj::Demi(a, b) }.into())
            }
            E::Indice(n, k) => {
                let k = self.constante(k)?;
                if let Some(b) = self.cherche(&nom_cible(&Cible { nom: n.clone(), indice: None, lieu: l }, Some(k))) { b.lu = true; return Ok(b.v.clone()); }
                match self.cherche(n).map(|b| { b.lu = true; b.v.clone() }) {
                    Some(Val::Liste(q)) => match q.get((k as usize).wrapping_sub(1)) { Some(x) if k >= 1.0 => x.clone(), _ => return faute(VALEUR, l, format!("« {n} » a {} éléments ; il n’y a pas de rang {}.", q.len(), chiffres(k)), "Le premier rang est 1.") },
                    Some(Val::Rate) => Val::Rate,
                    Some(v) => return faute(NATURE, l, format!("« {n} » est {}, pas une liste.", v.nature()), ""),
                    None => return self.inconnu(&format!("{n}[{}]", chiffres(k)), l),
                }
            }
            E::Champ(a, x) => {
                let i = usize::from(x == "y");
                match self.exp(a)? { Val::Pt(p) | Val::Vec(p) => Val::Nb(p[i].clone()), Val::Rate => Val::Rate, v => { let p = self.vecteur(&v, l)?; Val::Nb(p[i].clone()) } }
            }
            E::Appel(n, a, nommes) => self.appel(n, a, nommes, l)?,
        })
    }
    pub fn vecteur(&mut self, v: &Val, l: Lieu) -> R<P> {
        match v {
            Val::Vec(p) | Val::Pt(p) => Ok(p.clone()),
            Val::Obj(o) => match &**o { Obj::Fleche(a, b) | Obj::Segment(a, b) | Obj::Droite(a, b) | Obj::Demi(a, b) => Ok(crate::nombre::ecart(a, b)), _ => faute(NATURE, l, format!("Un vecteur est attendu, pas {}.", v.nature()), "") },
            Val::Rate => Ok([c(1.0), c(0.0)]),
            v => faute(NATURE, l, format!("Un vecteur est attendu, pas {}.", v.nature()), "Par exemple : vecteur(A, B)"),
        }
    }
    fn binaire(&mut self, o: &'static str, a: Val, b: Val, l: Lieu) -> R<Val> {
        use crate::nombre::{etire, scal, somme, sur};
        if matches!(a, Val::Rate) || matches!(b, Val::Rate) { return Ok(Val::Rate); }
        let fleche = |v: Val, s: &mut Self| if matches!(&v, Val::Obj(o) if matches!(**o, Obj::Fleche(..))) { s.vecteur(&v, l).map(Val::Vec) } else { Ok(v) };
        let (a, b) = (fleche(a, self)?, fleche(b, self)?);
        Ok(match (o, a, b) {
            (_, Val::Nb(x), Val::Nb(y)) => {
                let n = N::op(o, x, y);
                if n.cst().is_some_and(|x| !x.is_finite()) { return faute(VALEUR, l, "Ce calcul n’a pas de résultat.", "Division par zéro, ou puissance impossible."); }
                Val::Nb(n)
            }
            ("+", Val::Pt(x), Val::Vec(y)) | ("+", Val::Vec(y), Val::Pt(x)) => Val::Pt(self.pose_p(somme(&x, &y))),
            ("+", Val::Vec(x), Val::Vec(y)) => Val::Vec(somme(&x, &y)),
            ("+", Val::Pt(x), Val::Pt(y)) => Val::Pt(self.pose_p(somme(&x, &y))),
            ("-", Val::Pt(x), Val::Pt(y)) => Val::Vec(crate::nombre::ecart(&y, &x)),
            ("-", Val::Pt(x), Val::Vec(y)) => Val::Pt(self.pose_p(somme(&x, &y.map(N::oppose)))),
            ("-", Val::Vec(x), Val::Vec(y)) => Val::Vec(somme(&x, &y.map(N::oppose))),
            ("*", Val::Nb(k), Val::Vec(v)) | ("*", Val::Vec(v), Val::Nb(k)) => Val::Vec(etire(&k, &v)),
            ("*", Val::Nb(k), Val::Pt(v)) | ("*", Val::Pt(v), Val::Nb(k)) => Val::Pt(self.pose_p(etire(&k, &v))),
            ("/", Val::Vec(v), Val::Nb(k)) => Val::Vec(etire(&sur(&c(1.0), &k), &v)),
            ("/", Val::Pt(v), Val::Nb(k)) => Val::Pt(self.pose_p(etire(&sur(&c(1.0), &k), &v))),
            ("*", Val::Vec(x), Val::Vec(y)) => Val::Nb(scal(&x, &y)),
            (o, a, b) => return faute(NATURE, l, format!("« {o} » ne relie pas {} et {}.", a.nature(), b.nature()), ""),
        })
    }

    /* ---------- fonctions définies dans le programme ---------- */
    pub fn applique(&mut self, f: &Fonc, a: Vec<Val>, l: Lieu) -> R<Val> {
        if let Corps::N(n) = &f.corps {
            let Some(Val::Nb(x)) = a.first() else { return faute(NATURE, l, "Un nombre est attendu entre les parenthèses.", "") };
            let x = self.pose(x.clone());
            return Ok(Val::Nb(n.remplace("x", &x)));
        }
        if a.len() != f.params.len() { return faute(ARGUMENTS, l, format!("Il faut {} valeur{} entre les parenthèses, il y en a {}.", f.params.len(), if f.params.len() > 1 { "s" } else { "" }, a.len()), format!("({})", f.params.join(", "))); }
        if self.fond > 40 { return faute(LIMITE, l, "Une définition s’appelle elle-même.", "Utilisez une boucle « pour »."); }
        let mut p = HashMap::new();
        for (n, v) in f.params.iter().zip(a) {
            let v = match v { Val::Nb(x) => Val::Nb(self.pose(x)), v => v };
            p.insert(n.clone(), Liaison { v, aspect: Aspect::default(), lieu: l, lu: true });
        }
        let base = std::mem::replace(&mut self.base, self.portees.len());
        self.portees.push(p);
        self.fond += 1;
        let r = match &f.corps {
            Corps::Exp(e) => self.exp(e).map_err(|mut a| { if a.ligne != l.ligne && a.code != LIMITE { a.aide = format!("{}Appelée ligne {}.", if a.aide.is_empty() { String::new() } else { format!("{} ", a.aide) }, l.ligne); } a }),
            Corps::Outil(i) => Ok(self.suite_(i).unwrap_or(Val::Liste(Vec::new()))),
            Corps::N(_) => Ok(Val::Rate),
        };
        self.fond -= 1;
        self.base = base;
        self.portees.pop();
        r
    }
    /// Là où une fonction est attendue, `a*x^2` se lit directement : `x`, `y` et `t` y sont libres.
    pub fn en_x(&mut self, e: &Exp) -> R<Val> {
        let libre = |v: &str| Liaison { v: Val::Nb(var(v)), aspect: Aspect::default(), lieu: e.lieu, lu: true };
        let mut p = HashMap::from([("x".to_string(), libre("x")), ("y".into(), libre("y"))]);
        if self.cherche("t").is_none() { p.insert("t".into(), libre("x")); }
        self.portees.push(p);
        let r = self.exp(e);
        self.portees.pop();
        r
    }
    /// L'expression d'une fonction, en fonction de `\x`.
    pub fn corps(&mut self, e: &Exp) -> R<N> {
        let v = self.en_x(e)?;
        match v {
            Val::Fonc(f) => match self.applique(&f, vec![Val::Nb(var("x"))], e.lieu)? { Val::Nb(n) => Ok(n), Val::Rate => Ok(c(0.0)), v => faute(NATURE, e.lieu, format!("Cette fonction donne {}, pas un nombre.", v.nature()), "") },
            Val::Nb(n) => Ok(n),
            Val::Rate => Ok(c(0.0)),
            v => faute(NATURE, e.lieu, format!("Une fonction est attendue, pas {}.", v.nature()), "Par exemple : f(x) = x^2"),
        }
    }
    pub fn corps2(&mut self, e: &Exp) -> R<N> {
        match self.en_x(e)? {
            Val::Nb(n) => Ok(n),
            Val::Fonc(f) => match self.applique(&f, vec![Val::Nb(var("x")), Val::Nb(var("y"))], e.lieu)? { Val::Nb(n) => Ok(n), v => faute(NATURE, e.lieu, format!("Cette fonction donne {}, pas un nombre.", v.nature()), "") },
            v => faute(NATURE, e.lieu, format!("Une fonction de x et y est attendue, pas {}.", v.nature()), "Par exemple : F(x, y) = x^2 + y^2 - 4"),
        }
    }
    pub fn plage_ou(&mut self, e: Option<&Exp>, l: Lieu) -> R<(N, N)> {
        match e {
            Some(e) => self.plage(e),
            None => match self.vue { Some(v) if self.repere.is_some() => Ok((c(v[0] + 0.35), c(v[1] - 0.35))), Some(v) => Ok((c(v[0]), c(v[1]))), None => faute(ARGUMENTS, l, "Sur quel intervalle ?", "Par exemple : courbe(f, -2..3)") },
        }
    }
    /// Un avertissement si un angle a l'air d'être écrit en degrés, sans le signe.
    pub fn angle(&mut self, e: &Exp) -> R<N> {
        let n = self.nombre(e)?;
        if let Some(x) = n.cst() && x.abs() > 6.5 && !est_degre(e) { self.conseille(DEGRES, e.lieu, format!("Cet angle vaut {} radians.", chiffres(x)), format!("Pour des degrés, écrivez {}°.", chiffres(x))); }
        Ok(N::f("deg", vec![n]))
    }

    /* ---------- textes ---------- */
    /// `{=calcul}` et `{=calcul:3}` : une valeur dans un texte, avec deux décimales ou le nombre voulu.
    fn gabarit(&mut self, t: &str, l: Lieu) -> R<String> {
        self.remplit(t, l, false)
    }
    /// Dans la phrase d'une étape, la valeur est celle de la fin de l'étape.
    fn texte_ici(&mut self, t: &str, l: Lieu) -> R<String> {
        self.remplit(t, l, true)
    }
    fn remplit(&mut self, t: &str, l: Lieu, fige: bool) -> R<String> {
        let mut r = String::new();
        let mut reste = t;
        while let Some(i) = reste.find("{=") {
            r.push_str(&reste[..i]);
            let Some(j) = reste[i..].find('}') else { return faute(ECRITURE, l, "Une valeur « {=… » n’est pas fermée.", "Par exemple : \"$AB={=AB}$\"") };
            let dedans = &reste[i + 2..i + j];
            let (calcul, prec) = match dedans.rsplit_once(':') { Some((a, b)) if b.trim().parse::<usize>().is_ok() => (a, b.trim().parse::<usize>().unwrap_or(2).min(8)), _ => (dedans, 2) };
            let mut avis = Vec::new();
            let lignes = crate::mots::lignes(calcul, &mut avis);
            let mut jetons: Vec<_> = lignes.into_iter().flat_map(|l| l.jetons).collect();
            /* tout se signale à la place du texte ; « 2n » y garde son nombre collé à ce qu'il multiplie */
            for k in 0..jetons.len() {
                let colle = jetons.get(k + 1).is_some_and(|s| s.lieu.col == jetons[k].lieu.fin);
                jetons[k].lieu = if colle { Lieu { fin: l.col, ..l } } else { l };
            }
            if jetons.is_empty() || !avis.is_empty() { return faute(ECRITURE, l, format!("Le calcul « {calcul} » est illisible dans ce texte."), ""); }
            let mut q = crate::syntaxe::Lecteur::new(&jetons, l.ligne);
            let e = q.exp()?;
            q.fin()?;
            let n = self.nombre(&e)?;
            if fige && self.suit_un_reglage(&n) { self.conseille(DIDACTIQUE, l, format!("« {calcul} » dépend d’un réglage, mais cette phrase est écrite une fois pour toutes."), "Montrez cette valeur avec « affiche », ou dans une étiquette.".into()); }
            let formule = r.replace("\\$", "").matches('$').count() % 2 == 1;
            let s = match n.cst() { Some(x) => francais(x, prec), None if fige => francais(self.vaut(&n), prec), None => format!("\\num{}{{{}}}", if prec == 2 { String::new() } else { format!("[precision={prec}]") }, n.ecrit()) };
            if formule { r.push_str(&s); } else { r.push_str(&format!("${s}$")); }
            reste = &reste[i + j + 1..];
        }
        r.push_str(reste);
        Ok(r.replace('%', "\\%").replace("\\\\%", "\\%"))
    }
    fn suit_un_reglage(&self, n: &N) -> bool {
        let mut a: Vec<String> = Vec::new();
        n.variables(&mut |v| a.push(v.to_string()));
        let mut vus = HashSet::new();
        while let Some(v) = a.pop() {
            if self.libres.contains(&v) || v.strip_suffix(['x', 'y']).is_some_and(|b| self.libres.contains(b)) { return true; }
            if vus.insert(v.clone()) { for d in &self.defs { if let Def::Nb(k, x) = d && *k == v { x.variables(&mut |z| a.push(z.to_string())); } } }
        }
        false
    }
    /// Le point, par son nom s'il en a un.
    pub fn nomme_point(&self, p: &P) -> String {
        let s = coord(p);
        self.noms_points.iter().rev().find(|(_, q, m)| (!m || self.zooms.is_empty()) && coord(q) == s).map_or(s, |x| format!("({})", x.0))
    }
    /// Ce que l'élève règle ou déplace.
    pub fn interactif(&self) -> bool {
        !self.libres.is_empty()
    }
    pub fn definition_de(&mut self, n: &str) -> Option<Val> {
        self.cherche(n).map(|b| { b.lu = true; b.v.clone() })
    }
}

fn nom_cible(z: &Cible, k: Option<f64>) -> String {
    match k { Some(k) => format!("{}[{}]", z.nom, chiffres(k)), None => z.nom.clone() }
}
fn sans_formules(t: &str) -> String {
    t.split('$').enumerate().map(|(i, s)| if i % 2 == 1 { "x" } else { s }).collect()
}
/// Les précisions de `b` s'ajoutent à celles de `a`.
pub fn fusionne(a: &mut Aspect, b: &Aspect) {
    macro_rules! prends { ($($c:ident),*) => { $(if b.$c.is_some() { a.$c = b.$c.clone(); })* } }
    prends!(couleur, trait_, tirets, rempli, fleche, nom, position);
    a.sans_nom |= b.sans_nom;
}
pub fn nom_du_point(n: &str) -> String {
    nom_affiche(n)
}
