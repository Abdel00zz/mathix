//! Ce que le moteur lit de Python et de numpy. Chaque épreuve de `tests/python/` donne un code et ce que `print` doit
//! écrire. Les réponses viennent de Python 3 lui-même ; celles de numpy ont été relues une à une.
use manim_engine::{Film, couleurs::Theme};

fn joue(code: &str) -> Result<String, String> {
    let s = format!("from manim import *\n{code}\nclass Fin(Scene):\n    def construct(self): self.wait(1)\n");
    let f = Film::ouvre(&s, Theme::Clair).map_err(|e| e.to_string())?;
    Ok(f.avis().iter().filter_map(|(_, m)| m.strip_prefix("print : ")).collect::<Vec<_>>().join("\n"))
}
fn verifie(epreuves: &str, au_moins: usize) {
    let (mut n, mut fautes) = (0, Vec::new());
    for x in epreuves.split("### ").skip(1) {
        let (nom, reste) = x.split_once('\n').unwrap();
        let (code, attendu) = reste.split_once("\n==>\n").unwrap();
        n += 1;
        match joue(code) { Ok(r) if r == attendu.trim_end_matches('\n') => {} r => fautes.push(format!("{nom}\n  attendu {:?}\n  obtenu  {r:?}", attendu.trim_end_matches('\n'))) }
    }
    assert!(n >= au_moins, "{n} épreuves");
    assert!(fautes.is_empty(), "{} épreuve(s) sur {n} :\n{}", fautes.len(), fautes.join("\n"));
}
#[test]
fn le_langage_repond_comme_python() { verifie(include_str!("python/langage.txt"), 100); }
#[test]
fn les_tableaux_repondent_comme_numpy() { verifie(include_str!("python/numpy.txt"), 40); }
