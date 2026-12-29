//! Passerelle WebAssembly : une scène par instance. Le texte passe une fois ; chaque image est lue sur place,
//! dans la mémoire du module, sans JSON.
use crate::Film;
use crate::couleurs::Theme;
use crate::rendu::svg::svg;
use std::cell::RefCell;
use wasm_abi::{input_bytes, write_output};

thread_local! { static FILM: RefCell<Option<Film>> = const { RefCell::new(None) }; }

#[unsafe(no_mangle)]
pub extern "C" fn manim_version() -> u32 { 4 }

/// Ouvre une scène ; la réponse JSON décrit le film, ou la faute et sa ligne si le retour est 0.
///
/// # Safety
/// L'hôte a rempli `len` octets à partir du pointeur renvoyé par `alloc(len)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn manim_ouvre(ptr: *const u8, len: u32, sombre: u32) -> u32 {
    // SAFETY: l'hôte garantit le contrat d'entrée décrit ci-dessus.
    let source = String::from_utf8_lossy(unsafe { input_bytes(ptr, len) });
    FILM.with(|f| *f.borrow_mut() = None);
    match Film::ouvre(&source, if sombre == 1 { Theme::Sombre } else { Theme::Clair }) {
        Ok(film) => { write_output(film.description().into_bytes()); FILM.with(|f| *f.borrow_mut() = Some(film)); 1 }
        Err(e) => { write_output(e.json().into_bytes()); 0 }
    }
}
/// Calcule l'image à `t` secondes pour une surface large de `l` pixels ; 0 si la scène est en faute.
#[unsafe(no_mangle)]
pub extern "C" fn manim_pose(t: f64, l: f64) -> u32 {
    if !t.is_finite() || !(1.0..=16384.0).contains(&l) { return 0; }
    FILM.with(|f| match f.borrow_mut().as_mut().map(|f| f.pose(t, l).map(|_| ())) { Some(Ok(())) => 1, Some(Err(e)) => { write_output(e.json().into_bytes()); 0 } None => 0 })
}
/// Change un réglage de l'élève et dessine la scène réglée.
#[unsafe(no_mangle)]
pub extern "C" fn manim_regle(k: u32, x: f64, y: f64, l: f64) -> u32 {
    if !x.is_finite() || !y.is_finite() || !(1.0..=16384.0).contains(&l) { return 0; }
    FILM.with(|f| { let mut f = f.borrow_mut(); let Some(f) = f.as_mut() else { return 0 }; match f.regle(k as usize, [x, y]) { Ok(()) => { f.pose_reglee(l); 1 } Err(e) => { write_output(e.json().into_bytes()); 0 } } })
}
/// Dessine la scène réglée, sans rien changer.
#[unsafe(no_mangle)]
pub extern "C" fn manim_pose_reglee(l: f64) -> u32 { if !(1.0..=16384.0).contains(&l) { return 0; } FILM.with(|f| f.borrow_mut().as_mut().map_or(0, |f| { f.pose_reglee(l); 1 })) }
/// Valeurs présentes des réglages : `[x,y,x,y…]` en JSON.
#[unsafe(no_mangle)]
pub extern "C" fn manim_valeurs() { FILM.with(|f| if let Some(f) = f.borrow().as_ref() { write_output(format!("[{}]", f.valeurs().iter().flatten().map(f64::to_string).collect::<Vec<_>>().join(",")).into_bytes()); }) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_flux() -> *const f32 { FILM.with(|f| f.borrow().as_ref().map_or(std::ptr::null(), |f| f.image.flux.as_ptr())) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_taille() -> u32 { FILM.with(|f| f.borrow().as_ref().map_or(0, |f| f.image.flux.len() as u32)) }
/// Début de la suite déjà présent sur l'image précédente.
#[unsafe(no_mangle)]
pub extern "C" fn manim_fige() -> u32 { FILM.with(|f| f.borrow().as_ref().map_or(0, |f| f.image.fige as u32)) }
/// Couleur du fond, en RVB sur 24 bits.
#[unsafe(no_mangle)]
pub extern "C" fn manim_fond() -> u32 { FILM.with(|f| f.borrow().as_ref().map_or(0, |f| f.image.fond.iter().fold(0, |s, x| (s << 8) | (x * 255.0).round() as u32))) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_repos(a: f64, b: f64) -> u32 { FILM.with(|f| u32::from(f.borrow().as_ref().is_some_and(|f| f.repos(a, b)))) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_svg() { FILM.with(|f| if let Some(f) = f.borrow().as_ref() { write_output(svg(&f.image).into_bytes()); }) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_ferme() { FILM.with(|f| *f.borrow_mut() = None); }
