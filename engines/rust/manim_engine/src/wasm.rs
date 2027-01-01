//! Passerelle WebAssembly : une scène par instance. Le texte passe une fois ; chaque image est lue sur place,
//! dans la mémoire du module, sans JSON.
use crate::Film;
use crate::couleurs::Theme;
use crate::rendu::svg::svg;
use std::cell::RefCell;
use wasm_abi::{input_bytes, write_output};

thread_local! { static FILM: RefCell<Option<Film>> = const { RefCell::new(None) }; }

#[unsafe(no_mangle)]
pub extern "C" fn manim_version() -> u32 { 8 }

/// Lit une formule sans ouvrir de film ni modifier le dessin.
/// # Safety
/// L'hôte a écrit les `len` octets UTF-8 dans la zone renvoyée par `alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn manim_parole(ptr: *const u8, len: u32) {
    // SAFETY: la zone d'entrée est réservée par l'hôte pour la durée de l'appel.
    let tex = std::str::from_utf8(unsafe { input_bytes(ptr, len) }).unwrap_or("");
    write_output(crate::parole::analyse(tex).json().into_bytes());
}

/// Confie une photo à la prochaine scène : les `nom` premiers octets sont son nom, puis viennent `4 * l * h` octets, rouge, vert, bleu et
/// opacité, ligne par ligne. Rend 0 si la photo est refusée. Sans nom, oublie toutes les photos.
///
/// # Safety
/// L'hôte a rempli `len` octets à partir du pointeur renvoyé par `alloc(len)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn manim_photo(ptr: *const u8, len: u32, nom: u32, l: u32, h: u32) -> u32 {
    use crate::objets::photos;
    // SAFETY: l'hôte garantit le contrat d'entrée décrit ci-dessus.
    let Some((n, pixels)) = unsafe { input_bytes(ptr, len) }.split_at_checked(nom as usize) else { return 0 };
    if n.is_empty() { photos::oublie(); return 1; }
    u32::from(photos::confie(&String::from_utf8_lossy(n), l as usize, h as usize, pixels.to_vec()))
}

/// Ouvre une scène ; `mode` : 1 pour un fond sombre, plus 2 pour des traits aux bouts ronds. La réponse JSON décrit le film, ou la faute et sa ligne si le retour est 0.
///
/// # Safety
/// L'hôte a rempli `len` octets à partir du pointeur renvoyé par `alloc(len)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn manim_ouvre(ptr: *const u8, len: u32, mode: u32) -> u32 {
    // SAFETY: l'hôte garantit le contrat d'entrée décrit ci-dessus.
    let source = String::from_utf8_lossy(unsafe { input_bytes(ptr, len) });
    FILM.with(|f| *f.borrow_mut() = None);
    match Film::ouvre(&source, if mode & 1 == 1 { Theme::Sombre } else { Theme::Clair }) {
        Ok(mut film) => { film.image.soin = mode & 2 == 2; write_output(film.description().into_bytes()); FILM.with(|f| *f.borrow_mut() = Some(film)); 1 }
        Err(e) => { write_output(e.json().into_bytes()); 0 }
    }
}
/// Calcule l'image à `t` secondes pour une surface large de `l` pixels ; 0 si la scène est en faute.
#[unsafe(no_mangle)]
pub extern "C" fn manim_pose(t: f64, l: f64) -> u32 {
    if !t.is_finite() || !(1.0..=16384.0).contains(&l) { return 0; }
    FILM.with(|f| match f.borrow_mut().as_mut().map(|f| f.pose(t, l).map(|_| ())) { Some(Ok(())) => 1, Some(Err(e)) => { write_output(e.json().into_bytes()); 0 } None => 0 })
}
/// De combien la page agrandit l'image qu'elle montre : les étiquettes de la scène gardent ainsi leur taille à l'écran.
/// Rend 1 si l'instant présent en montre une : l'image est alors à redessiner.
#[unsafe(no_mangle)]
pub extern "C" fn manim_agrandi(k: f64) -> u32 {
    if !(0.1..=10.0).contains(&k) { return 0; }
    FILM.with(|f| f.borrow_mut().as_mut().map_or(0, |f| { f.image.agrandi = k; f.etiquettes() as u32 }))
}
/// Direction de la lampe pour la dernière image dessinée : `k` vaut 0, 1 ou 2.
#[unsafe(no_mangle)]
pub extern "C" fn manim_lampe(k: u32) -> f64 { FILM.with(|f| f.borrow().as_ref().map_or(0.0, |f| f.image.lampe[k as usize % 3])) }
/// Vaut 1 si la scène montre une simulation.
#[unsafe(no_mangle)]
pub extern "C" fn manim_simule() -> u32 { FILM.with(|f| f.borrow().as_ref().is_some_and(crate::Film::simule) as u32) }
/// Avance les simulations vers l'instant `t`, d'au plus `cout` opérations. Rend la part qui reste : 0 quand l'image est prête,
/// un nombre négatif si la scène est en faute.
#[unsafe(no_mangle)]
pub extern "C" fn manim_approche(t: f64, cout: f64) -> f64 {
    if !t.is_finite() || cout.is_nan() { return -1.0; }
    FILM.with(|f| match f.borrow_mut().as_mut().map(|f| f.approche(t, cout)) { Some(Ok(r)) => r, Some(Err(e)) => { write_output(e.json().into_bytes()); -1.0 } None => -1.0 })
}
/// Points des images d'un champ, RVBA sur huit bits.
#[unsafe(no_mangle)]
pub extern "C" fn manim_pixels() -> *const u8 { FILM.with(|f| f.borrow().as_ref().map_or(std::ptr::null(), |f| f.image.pixels.as_ptr())) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_pixels_taille() -> u32 { FILM.with(|f| f.borrow().as_ref().map_or(0, |f| f.image.pixels.len() as u32)) }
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
/// Découpe l'image présente pour la carte graphique.
#[unsafe(no_mangle)]
pub extern "C" fn manim_prepare() { FILM.with(|f| if let Some(f) = f.borrow_mut().as_mut() { f.prepare(); }) }
/// Les sept suites préparées (0 : carreaux, 1 : traits, 2 : encres, 3 : surfaces lisses, 4 : ordre des dessins, 5 : images, 6 : grains) : leur place, leur taille, et ce qui n'y a pas changé.
#[unsafe(no_mangle)]
pub extern "C" fn manim_suite(k: u32) -> *const u32 { FILM.with(|f| f.borrow().as_ref().map_or(std::ptr::null(), |f| { let c = &f.carreaux; match k { 0 => c.carreaux.as_ptr(), 1 => c.traits.as_ptr().cast(), 2 => c.encres.as_ptr().cast(), 3 => c.toiles.as_ptr().cast(), 5 => c.images.as_ptr().cast(), 6 => c.grains.as_ptr().cast(), _ => c.ordre.as_ptr().cast() } })) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_suite_taille(k: u32) -> u32 { FILM.with(|f| f.borrow().as_ref().map_or(0, |f| { let c = &f.carreaux; [c.carreaux.len(), c.traits.len(), c.encres.len(), c.toiles.len(), 3 * c.ordre.len(), c.images.len(), c.grains.len()][k.min(6) as usize] as u32 })) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_suite_garde(k: u32) -> u32 { FILM.with(|f| f.borrow().as_ref().map_or(0, |f| f.gardes[match k { 0..=3 => k as usize, 5 => 4, _ => 5 }] as u32)) }
/// Couleur du fond, en RVB sur 24 bits.
#[unsafe(no_mangle)]
pub extern "C" fn manim_fond() -> u32 { FILM.with(|f| f.borrow().as_ref().map_or(0, |f| f.image.fond.iter().fold(0, |s, x| (s << 8) | (x * 255.0).round() as u32))) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_repos(a: f64, b: f64) -> u32 { FILM.with(|f| u32::from(f.borrow().as_ref().is_some_and(|f| f.repos(a, b)))) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_svg() { FILM.with(|f| if let Some(f) = f.borrow().as_ref() { write_output(svg(&f.image).into_bytes()); }) }
#[unsafe(no_mangle)]
pub extern "C" fn manim_ferme() { FILM.with(|f| *f.borrow_mut() = None); }
