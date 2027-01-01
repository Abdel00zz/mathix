//! Simulations lourdes, à pas de temps fixe. Un noyau fait avancer un état ; la bobine retrouve l'état de n'importe quel
//! instant, dans l'ordre ou non, au bit près : une image ne dépend que de son heure.
pub mod bobine;
pub mod champ;
pub mod corps;
pub mod fluide;
pub mod gaz;
pub mod palette;
pub mod quantique;
pub mod tissu;

pub use bobine::Bobine;

/// Copie d'un état, assez complète pour reprendre le calcul exactement.
#[derive(Clone, Debug, PartialEq)]
pub enum Etat { Simple(Vec<f32>), Double(Vec<f64>) }
impl Etat {
    pub fn octets(&self) -> usize { match self { Etat::Simple(v) => 4 * v.len(), Etat::Double(v) => 8 * v.len() } }
}

/// Une loi physique mise en nombres.
pub trait Noyau {
    /// Durée d'un pas, en secondes de la simulation.
    fn duree(&self) -> f64;
    /// Fait un pas. `rang` : nombre de pas déjà faits.
    fn avance(&mut self, rang: u64);
    fn etat(&self) -> Etat;
    fn remet(&mut self, e: &Etat);
    /// Ce qui se dessine, `nombres()` valeurs par élément.
    fn sortie(&self, s: &mut Vec<f32>);
    fn nombres(&self) -> usize;
    /// Opérations d'un pas, à peu près : sert à prévenir avant un calcul trop long.
    fn cout(&self) -> f64;
    /// Grandeur mesurée sur l'état présent ; `None` si ce noyau ne la connaît pas.
    fn mesure(&self, nom: &str) -> Option<f64>;
    /// Noms admis par `mesure`.
    fn mesures(&self) -> &'static [&'static str];
}

/// Tirage reproductible (SplitMix64) : la même graine redonne toujours la même scène.
#[derive(Clone)]
pub struct Hasard(pub u64);
impl Hasard {
    pub fn brut(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ self.0 >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ z >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ z >> 31
    }
    /// Un nombre de [0 ; 1[.
    pub fn uniforme(&mut self) -> f64 { (self.brut() >> 11) as f64 / (1u64 << 53) as f64 }
    /// Loi normale centrée réduite.
    pub fn normal(&mut self) -> f64 { (-2.0 * (1.0 - self.uniforme()).ln()).sqrt() * (std::f64::consts::TAU * self.uniforme()).cos() }
}
