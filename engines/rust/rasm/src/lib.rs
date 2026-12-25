//! `rasm` — un langage pour écrire des figures de mathématiques qui bougent.
//!
//! On écrit ce que l'on ferait au tableau : des points, des droites, des étapes. Le compilateur
//! vérifie tout, calcule ce qui est connu, et traduit le reste vers le moteur TikZ de Mathix.
//!
//! texte → [`mots`] → [`syntaxe`] → [`arbre`] → [`sens`] ([`geometrie`]) → [`dessin`] → TikZ

pub mod arbre;
pub mod avis;
pub mod catalogue;
pub mod dessin;
pub mod geometrie;
pub mod grammaire;
pub mod mots;
pub mod nombre;
pub mod objets;
pub mod sens;
pub mod syntaxe;

pub use avis::Avis;

pub const VERSION: &str = "1.0";
/// Au-delà, ce n'est plus une figure.
pub const TAILLE_MAX: usize = 60_000;

#[derive(Debug, Clone)]
pub struct Sortie {
    /// Le code TikZ, vide si le programme est fautif.
    pub tikz: String,
    pub avis: Vec<Avis>,
    pub objets: usize,
    pub etapes: usize,
    pub reglages: usize,
}
impl Sortie {
    pub fn juste(&self) -> bool {
        !self.avis.iter().any(|a| a.grave)
    }
}

/// Compile un programme. Ne panique jamais : tout défaut est un avis.
pub fn compile(source: &str) -> Sortie {
    let mut avis = Vec::new();
    if source.len() > TAILLE_MAX {
        avis.push(Avis { code: avis::LIMITE, grave: true, ligne: 1, col: 1, fin: 2, texte: "Ce programme est trop long.".into(), aide: "Découpez-le en plusieurs figures.".into() });
        return Sortie { tikz: String::new(), avis, objets: 0, etapes: 0, reglages: 0 };
    }
    let lignes = mots::lignes(source, &mut avis);
    let arbre = syntaxe::programme(&lignes, &mut avis);
    let mut s = sens::Scene::new(avis);
    s.joue(&arbre);
    if s.titre.is_none() && !lignes.is_empty() && !s.avis.iter().any(|a| a.grave) {
        s.conseille(avis::DIDACTIQUE, avis::Lieu { ligne: 1, col: 1, fin: 2 }, "Cette figure n’a pas de titre.".into(), "Il sert de description pour les lecteurs d’écran : titre \"…\"".into());
    }
    let grave = s.avis.iter().any(|a| a.grave);
    let (tikz, s) = if grave { (String::new(), s) } else { dessin::ecrit(s) };
    let mut avis = s.avis;
    avis.sort_by_key(|a| (!a.grave, a.ligne, a.col));
    Sortie { tikz, avis, objets: s.elems.len(), etapes: s.etapes.len(), reglages: s.reglages }
}

/* ---------- JSON, sans dépendance ---------- */
fn chaine(s: &str, r: &mut String) {
    r.push('"');
    for c in s.chars() {
        match c {
            '"' => r.push_str("\\\""),
            '\\' => r.push_str("\\\\"),
            '\n' => r.push_str("\\n"),
            '\t' => r.push_str("\\t"),
            c if (c as u32) < 32 => r.push_str(&format!("\\u{:04x}", c as u32)),
            c => r.push(c),
        }
    }
    r.push('"');
}
/// Le résultat pour l'hôte : code, avis, et la taille de la figure.
pub fn en_json(s: &Sortie) -> String {
    let mut r = String::from("{\"tikz\":");
    chaine(&s.tikz, &mut r);
    r.push_str(&format!(",\"juste\":{},\"objets\":{},\"etapes\":{},\"reglages\":{},\"avis\":[", s.juste(), s.objets, s.etapes, s.reglages));
    for (i, a) in s.avis.iter().enumerate() {
        if i > 0 { r.push(','); }
        r.push_str(&format!("{{\"code\":\"{}\",\"grave\":{},\"ligne\":{},\"col\":{},\"fin\":{},\"texte\":", a.code, a.grave, a.ligne, a.col, a.fin));
        chaine(&a.texte, &mut r);
        r.push_str(",\"aide\":");
        chaine(&a.aide, &mut r);
        r.push('}');
    }
    r.push_str("]}");
    r
}
/// Le vocabulaire : l'aide de l'atelier, et ce qu'un outil ou un modèle d'IA doit connaître.
pub fn vocabulaire() -> String {
    let mut r = format!("{{\"version\":\"{VERSION}\",\"mots\":[");
    let liste = |l: &mut dyn Iterator<Item = &str>, r: &mut String| for (i, m) in l.enumerate() { if i > 0 { r.push(','); } chaine(m, r); };
    liste(&mut syntaxe::MOTS_CLES.iter().copied(), &mut r);
    r.push_str("],\"couleurs\":[");
    liste(&mut syntaxe::COULEURS.iter().map(|c| c.0), &mut r);
    r.push_str("],\"fonctions\":[");
    for (i, f) in catalogue::FONCTIONS.iter().enumerate() {
        if i > 0 { r.push(','); }
        for (j, (k, v)) in [("nom", f.nom), ("famille", f.famille), ("signe", f.signe), ("effet", f.effet), ("exemple", &exemple(f.exemple))].into_iter().enumerate() { r.push_str(&format!("{}\"{k}\":", if j == 0 { "{" } else { "," })); chaine(v, &mut r); }
        r.push('}');
    }
    r.push_str("],\"schemas\":[");
    for (i, f) in catalogue::SCHEMAS.iter().enumerate() {
        if i > 0 { r.push(','); }
        for (j, (k, v)) in [("nom", f.nom), ("reglages", f.options), ("effet", f.effet), ("exemple", &exemple(f.exemple))].into_iter().enumerate() { r.push_str(&format!("{}\"{k}\":", if j == 0 { "{" } else { "," })); chaine(v, &mut r); }
        r.push('}');
    }
    r.push_str("]}");
    r
}
/// `|` sépare les lignes d'un exemple, sauf à l'intérieur d'un texte.
pub fn exemple(e: &str) -> String {
    let mut dans = false;
    e.chars().map(|c| { if c == '"' { dans = !dans; } if c == '|' && !dans { '\n' } else { c } }).collect()
}

#[cfg(all(target_arch = "wasm32", feature = "wasm-entry"))]
pub use wasm_abi::{alloc, dealloc, out_free, out_len, out_ptr};

/// Demande de l'hôte : une lettre (`c` compiler, `v` vocabulaire, `g` grammaire), puis le programme en UTF-8.
pub fn traite(q: &[u8]) -> String {
    match q.split_first() {
        Some((b'c', t)) => en_json(&compile(&String::from_utf8_lossy(t))),
        Some((b'v', _)) => vocabulaire(),
        Some((b'g', _)) => grammaire::gbnf(),
        _ => String::new(),
    }
}
#[cfg(all(target_arch = "wasm32", feature = "wasm-entry"))]
#[unsafe(no_mangle)]
/// # Safety
/// `ptr`/`len` décrivent le tampon d'entrée écrit par l'hôte après `alloc(len)`.
pub unsafe extern "C" fn process(ptr: *const u8, len: u32) {
    // SAFETY: contrat de l'ABI hôte (voir wasm_abi::input_bytes).
    let octets = unsafe { wasm_abi::input_bytes(ptr, len) };
    wasm_abi::write_output(traite(octets).into_bytes());
}
