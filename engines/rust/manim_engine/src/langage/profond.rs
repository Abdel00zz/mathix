//! Valeurs imbriquées très loin : une liste dans une liste, une fonction qui en tient une autre. La pile d'un téléphone
//! est courte : on compte les niveaux au lieu de la laisser déborder.
use super::valeurs::Valeur;
use std::cell::{Cell, RefCell};

/// Niveaux que l'on compare, copie ou écrit ; au-delà, l'auteur est prévenu.
const NIVEAUX: u32 = 200;
/// Niveaux que l'on oublie l'un dans l'autre ; les suivants attendent leur tour.
const CHUTE: u32 = 40;
thread_local! {
    static FOND: Cell<u32> = const { Cell::new(0) };
    static TRAVAIL: Cell<u64> = const { Cell::new(0) };
    static TROP: Cell<bool> = const { Cell::new(false) };
    static ECRITS: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    static CHUTES: Cell<u32> = const { Cell::new(0) };
    static ATTENTE: RefCell<Vec<Valeur>> = const { RefCell::new(Vec::new()) };
}
pub const TROP_IMBRIQUE: &str = "Cette valeur est trop imbriquée.";

/// Descend d'un niveau. `None` : c'est trop loin, et `deborde` le dira.
pub fn descend<R>(f: impl FnOnce() -> R) -> Option<R> {
    let n = FOND.get();
    if n >= NIVEAUX { TROP.set(true); return None; }
    FOND.set(n + 1);
    let r = f();
    FOND.set(n);
    Some(r)
}
/// Vrai si un calcul vient d'être arrêté par la profondeur ; ne le dit qu'une fois.
pub fn deborde() -> bool { TROP.replace(false) }
/// Compte la mémoire que l'on demande : recopier une longue liste, un texte ou un tableau est un travail, où que ce soit.
pub struct Compteur;
/// En deçà, la demande fait partie d'un ordre déjà compté.
const GROS: usize = 4096;
fn demande(n: usize) { if n >= GROS { let _ = TRAVAIL.try_with(|t| t.set(t.get() + n as u64 / 256)); } }
// SAFETY : chaque demande est transmise telle quelle à l'allocateur du système.
// Hors ligne : recopié à chaque demande de mémoire, il ajouterait deux cents kilo-octets au module.
unsafe impl std::alloc::GlobalAlloc for Compteur {
    #[inline(never)]
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 { demande(l.size()); unsafe { std::alloc::System.alloc(l) } }
    #[inline(never)]
    unsafe fn alloc_zeroed(&self, l: std::alloc::Layout) -> *mut u8 { demande(l.size()); unsafe { std::alloc::System.alloc_zeroed(l) } }
    #[inline(never)]
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) { unsafe { std::alloc::System.dealloc(p, l) } }
    #[inline(never)]
    unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, n: usize) -> *mut u8 { demande(n); unsafe { std::alloc::System.realloc(p, l, n) } }
}

/// Compte un calcul fait loin de la machine : elle le retire de son budget à l'ordre suivant.
pub fn travaille(n: usize) { TRAVAIL.set(TRAVAIL.get() + n as u64); }
pub fn travail() -> u64 { TRAVAIL.replace(0) }
/// Écrit une valeur qui en tient d'autres. Celle qui se contient elle-même s'écrit `boucle`, comme en Python.
pub fn ecrit<T: ?Sized, E>(p: *const T, boucle: &str, f: impl FnOnce() -> Result<String, E>) -> Result<String, E> {
    let p = p.cast::<u8>() as usize;
    if ECRITS.with_borrow(|l| l.contains(&p)) { return Ok(boucle.into()); }
    if FOND.get() >= NIVEAUX { return Ok("…".into()); }
    ECRITS.with_borrow_mut(|l| l.push(p));
    let r = descend(f);
    ECRITS.with_borrow_mut(|l| l.pop());
    r.unwrap_or_else(|| Ok("…".into()))
}

/// Oublie un contenu. Une longue chaîne se défait maillon par maillon, sans descendre tout au fond.
pub fn jette<T>(contenu: T, verse: impl FnOnce(T, &mut Vec<Valeur>)) {
    let n = CHUTES.get();
    if n < CHUTE {
        CHUTES.set(n + 1);
        drop(contenu);
        CHUTES.set(n);
    } else {
        // À la fin d'un fil d'exécution, l'attente n'existe plus : le contenu s'oublie alors tout de suite.
        let _ = ATTENTE.try_with(|a| verse(contenu, &mut a.borrow_mut()));
    }
    if n == 0 {
        while let Ok(Some(v)) = ATTENTE.try_with(|a| a.borrow_mut().pop()) {
            CHUTES.set(1);
            drop(v);
            CHUTES.set(0);
        }
    }
}
pub fn vide(l: &mut Vec<Valeur>) { if l.iter().any(Valeur::contient) { jette(std::mem::take(l), |l, p| p.extend(l)); } }
