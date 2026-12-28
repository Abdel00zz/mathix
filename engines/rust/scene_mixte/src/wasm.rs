//! Une instance WASM par scène, un module compilé partagé. Le texte et les
//! métadonnées passent en UTF-8 une fois, puis seulement quatre f64 par pose.
use super::{Scene, ouvrir};
use std::cell::RefCell;
use wasm_abi::{input_bytes, write_output};

#[derive(Default)]
struct Lecteur {
    scene: Option<Scene>,
    sortie: [f64; 4],
}

thread_local! {
    static ETAT: RefCell<Lecteur> = RefCell::new(Lecteur::default());
}

#[unsafe(no_mangle)]
pub extern "C" fn mixte_version() -> u32 { 1 }

/// # Safety
/// L'hôte a rempli `len` octets à partir du pointeur renvoyé par `alloc(len)`.
/// Il reste responsable de libérer ce tampon après l'appel.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mixte_ouvre(ptr: *const u8, len: u32) -> u32 {
    // SAFETY: l'hôte garantit le contrat d'entrée décrit ci-dessus.
    let doc = unsafe { input_bytes(ptr, len) };
    match ouvrir(doc) {
        Ok(scene) => {
            write_output(serde_json::to_vec(&scene.description).unwrap());
            ETAT.with(|e| e.borrow_mut().scene = Some(scene));
            1
        }
        Err(e) => {
            write_output(serde_json::to_vec(&e).unwrap());
            0
        }
    }
}

/// L'hôte copie les quatre valeurs avant tout nouvel appel. Zéro signale
/// une opération invalide ou une scène déjà fermée.
#[unsafe(no_mangle)]
pub extern "C" fn mixte_pose(op: u32, ms: f64, x: f64, y: f64) -> *const f64 {
    if !ms.is_finite() || !x.is_finite() || !y.is_finite() {
        return std::ptr::null();
    }
    ETAT.with(|e| {
        let mut lecteur = e.borrow_mut();
        let Some(scene) = &mut lecteur.scene else { return std::ptr::null() };
        let t = &mut scene.temps;
        let pose = match op {
            0 => t.pose(ms),
            1 => t.glisse(ms, [x,y]),
            2 => t.reprend(ms),
            3 => { t.reinitialise(); t.pose(0.0) },
            _ => return std::ptr::null(),
        };
        lecteur.sortie = [pose.point[0], pose.point[1], pose.repos, if pose.suspendu { 1.0 } else { 0.0 }];
        lecteur.sortie.as_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn mixte_ferme() {
    ETAT.with(|e| *e.borrow_mut() = Lecteur::default());
    wasm_abi::out_free();
}
