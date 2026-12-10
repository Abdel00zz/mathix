//! `wasm_abi` — Passerelle C WebAssembly partagée sans `static mut` brut.
//! Fournit `alloc`, `dealloc`, `out_ptr`, `out_len`, `out_free` et `write_output`
//! à tous les moteurs Rust de l'espace de travail mathPlus.

use std::cell::RefCell;

thread_local! {
    static OUT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Stocke le tampon JSON UTF-8 produit par `process()`.
#[inline]
pub fn write_output(bytes: Vec<u8>) {
    OUT_BUF.with(|cell| *cell.borrow_mut() = bytes);
}

/// Lit l'entrée transmise par l'hôte (`ptr`/`len` d'un tampon rempli après [`alloc`]).
/// Un pointeur nul ou une longueur nulle donnent une tranche vide (former une tranche
/// depuis un pointeur nul serait un comportement indéfini, même de longueur 0).
///
/// # Safety
/// Si `ptr` n'est pas nul, il doit désigner `len` octets initialisés et lisibles
/// pendant toute la durée d'usage de la tranche.
#[inline]
pub unsafe fn input_bytes<'a>(ptr: *const u8, len: u32) -> &'a [u8] {
    if ptr.is_null() || len == 0 {
        return &[];
    }
    // SAFETY: garanti par l'appelant.
    unsafe { std::slice::from_raw_parts(ptr, len as usize) }
}

#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: u32) -> *mut u8 {
    let mut buf: Vec<u8> = Vec::with_capacity(len as usize);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Libère un tampon obtenu par [`alloc`].
///
/// # Safety
/// `ptr` doit provenir d'un appel à `alloc(len)` avec la même longueur, et ne pas
/// avoir déjà été libéré. L'hôte JS respecte ce contrat (un `alloc` → un `dealloc`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: u32) {
    if ptr.is_null() || len == 0 {
        return;
    }
    // SAFETY: garanti par l'appelant (voir ci-dessus) ; capacité = longueur allouée.
    unsafe { drop(Vec::from_raw_parts(ptr, 0, len as usize)) };
}

#[unsafe(no_mangle)]
pub extern "C" fn out_ptr() -> *const u8 {
    OUT_BUF.with(|cell| {
        let b = cell.borrow();
        if b.is_empty() { std::ptr::null() } else { b.as_ptr() }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn out_len() -> u32 {
    OUT_BUF.with(|cell| cell.borrow().len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn out_free() {
    OUT_BUF.with(|cell| {
        let mut b = cell.borrow_mut();
        b.clear();
        b.shrink_to_fit();
    });
}
