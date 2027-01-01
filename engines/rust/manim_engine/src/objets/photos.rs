//! Photos que l'hôte confie à une scène, chacune sous son nom. La scène les montre avec `ImageMobject("nom")` : elle ne lit
//! toujours aucun fichier, et ne voit que ce qui lui a été donné.
use crate::scene::objet::Image;
use std::{cell::RefCell, rc::Rc};

thread_local! { static PHOTOS: RefCell<Vec<(String, Rc<Image>)>> = const { RefCell::new(Vec::new()) }; }

/// Garde une photo sous ce nom. `pixels` : rouge, vert, bleu et opacité sur huit bits, ligne par ligne depuis le haut.
/// Rend faux si leur nombre ne va pas avec la taille annoncée, ou si la photo est trop grande.
pub fn confie(nom: &str, l: usize, h: usize, pixels: Vec<u8>) -> bool {
    if l == 0 || h == 0 || l.checked_mul(h).is_none_or(|n| n > super::nuages::PIXELS_MAX || 4 * n != pixels.len()) { return false; }
    PHOTOS.with(|p| { let mut p = p.borrow_mut(); p.retain(|x| x.0 != nom); p.push((nom.to_string(), Rc::new(Image::new(l, h, pixels)))); });
    true
}
pub(super) fn trouve(nom: &str) -> Option<Rc<Image>> { PHOTOS.with(|p| p.borrow().iter().find(|x| x.0 == nom).map(|x| x.1.clone())) }
pub fn oublie() { PHOTOS.with(|p| p.borrow_mut().clear()); }
