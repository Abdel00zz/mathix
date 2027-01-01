//! `figure_engine` — ce qui se calcule dans une figure TikZ, sans navigateur.
//!
//! - [`etiquettes`] : où poser chaque étiquette pour qu'elle ne touche ni un trait, ni une autre
//!   étiquette, ni le bord, à toutes les étapes de l'animation à la fois.
//! - [`courbes`]    : une suite de points devient une courbe de Bézier lisse, coins gardés.
//! - [`clarte`]     : ce qu'un élève voit : traits, étiquettes, chevauchements.
//! - [`surface`]    : surfaces paramétrées, courbure, géodésiques, parties cachées.
//! - [`fractales`]  : images et tracés de fractales.
//! - [`niveaux`]    : lignes de niveau d'une fonction de deux variables.
//! - `groupes`, `rangement` : sous-groupes d'un groupe fini, treillis sans croisement inutile.
//!
//! L'hôte JavaScript (`engines/tikz/src/coeur.js`) échange des nombres : une demande est une suite
//! de `f64` petit-boutiste dont le premier est le numéro d'opération, la réponse aussi.

pub mod clarte;
pub mod courbes;
pub mod etiquettes;
pub mod experience;
pub mod fractales;
pub mod geo;
mod graphe;
mod groupes;
pub mod niveaux;
mod peinture;
mod programme;
mod rangement;
pub mod scene;
pub mod section;
pub mod surface;
mod tirages;

#[cfg(all(target_arch = "wasm32", feature = "wasm-entry"))]
pub use wasm_abi::{alloc, dealloc, out_free, out_len, out_ptr};

/// Version de l'échange : l'hôte refuse un cœur d'une autre version.
pub const VERSION: f64 = 2.0;

/// Exécute une demande. Une demande mal formée donne une réponse vide : l'hôte garde alors son dessin.
pub fn traite(q: &[f64]) -> Vec<f64> {
    match q.first().map(|x| *x as i64) {
        Some(0) => vec![VERSION],
        Some(1) => scene::lis(&q[1..]).map(|s| etiquettes::place(&s).en_nombres()).unwrap_or_default(),
        Some(2) if q.len() >= 5 => courbes::en_nombres(&courbes::lisse(&geo::points(&q[3..]), q[1], q[2])),
        Some(3) => scene::lis(&q[1..]).map(|s| clarte::mesure(&s).en_nombres()).unwrap_or_default(),
        Some(4) => tirages::issues(&q[1..]).unwrap_or_default(),
        Some(6) => experience::calcule(&q[1..]).unwrap_or_default(),
        Some(5) => graphe::trace(&q[1..]).unwrap_or_default(),
        Some(7) if q.len() == 5 => section::section(q[1], q[2], q[3], q[4])
            .map(Vec::from).unwrap_or_default(),
        Some(8) => surface::dessine(&q[1..]).unwrap_or_default(),
        Some(9) => surface::courbe(&q[1..]).unwrap_or_default(),
        Some(10) => surface::repere(&q[1..]).unwrap_or_default(),
        Some(11) => groupes::analyse(&q[1..]).unwrap_or_default(),
        Some(12) => rangement::range(&q[1..]).unwrap_or_default(),
        Some(13) => surface::frenet(&q[1..]).unwrap_or_default(),
        Some(14) => peinture::peint(&q[1..]).unwrap_or_default(),
        Some(15) => groupes::partage(&q[1..]).unwrap_or_default(),
        Some(16) => groupes::cayley(&q[1..]).unwrap_or_default(),
        Some(17) => niveaux::trace(&q[1..]).unwrap_or_default(),
        Some(19) => fractales::trace(&q[1..]).unwrap_or_default(),
        // Les mêmes demandes que 1 et 3, avec l'encre des lettres et les points visibles. Un cœur plus ancien
        // n'y répond pas : l'hôte refait alors la demande simple.
        Some(31) => scene::lis_encre(&q[1..]).map(|s| etiquettes::place(&s).en_nombres_z()).unwrap_or_default(),
        Some(33) => scene::lis_encre(&q[1..]).map(|s| clarte::mesure(&s).en_nombres_fins()).unwrap_or_default(),
        _ => Vec::new(),
    }
}

#[cfg(all(target_arch = "wasm32", feature = "wasm-entry"))]
#[unsafe(no_mangle)]
/// # Safety
/// `ptr`/`len` décrivent le tampon d'entrée écrit par l'hôte après `alloc(len)`.
pub unsafe extern "C" fn process(ptr: *const u8, len: u32) {
    // SAFETY: contrat de l'ABI hôte (voir wasm_abi::input_bytes).
    let octets = unsafe { wasm_abi::input_bytes(ptr, len) };
    let q: Vec<f64> = octets.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap_or([0; 8]))).collect();
    // Une image répond en octets, un par pixel ; tout le reste, en nombres.
    if q.first() == Some(&18.0) { return wasm_abi::write_output(fractales::image(&q[1..]).unwrap_or_default()); }
    wasm_abi::write_output(traite(&q).iter().flat_map(|x| x.to_le_bytes()).collect());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_demande_mal_formee_ne_panique_pas() {
        assert_eq!(traite(&[]), Vec::<f64>::new());
        assert_eq!(traite(&[0.0]), vec![VERSION]);
        for op in 1..=33 {
            for n in 0..40 {
                let q: Vec<f64> = std::iter::once(op as f64).chain((0..n).map(|i| [f64::NAN, 1e9, -3.0, 0.5][i % 4])).collect();
                let _ = (traite(&q), fractales::image(&q));
            }
        }
    }
}
