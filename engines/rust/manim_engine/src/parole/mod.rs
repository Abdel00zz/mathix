//! Lecture des formules indépendante du timbre vocal et du dessin.
//! Un doute de syntaxe ne doit jamais être présenté comme une explication.
mod expression;
mod nombres;
mod notions;
mod symboles;

use symboles::{Signe, mot};
type Resultat<T> = Result<T, ()>;
pub const OCTETS_MAX: usize = 4096;

#[derive(Debug, Default)]
pub struct Parole {
    pub lecture: String,
    pub explication: String,
    pub concepts: Vec<&'static str>,
    pub complet: bool,
}

impl Parole {
    fn dit(texte: impl Into<String>) -> Self {
        Self {
            lecture: texte.into(),
            complet: true,
            ..Self::default()
        }
    }
    fn explique(mut self, notion: &'static str, texte: impl Into<String>) -> Self {
        if !self.concepts.contains(&notion) {
            self.concepts.insert(0, notion);
        }
        self.explication = texte.into();
        self
    }
    fn joint(&mut self, autre: Self, lien: &str) {
        if !self.lecture.is_empty() {
            self.lecture.push_str(lien);
        }
        self.lecture.push_str(&autre.lecture);
        for c in autre.concepts {
            if !self.concepts.contains(&c) {
                self.concepts.push(c);
            }
        }
        if self.explication.is_empty() {
            self.explication = autre.explication;
        }
    }
    pub fn json(&self) -> String {
        let concepts = self
            .concepts
            .iter()
            .map(|c| crate::json(c))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"lecture":{},"explication":{},"concepts":[{}],"complet":{}}}"#,
            crate::json(&self.lecture),
            crate::json(&self.explication),
            concepts,
            self.complet
        )
    }
}

/// Les bornes de taille sont communes au moteur natif et à WebAssembly.
pub fn analyse(tex: &str) -> Parole {
    let resultat = symboles::decoupe(tex).and_then(|v| expression::lire(&v, 0));
    match resultat {
        Ok(p) if !p.lecture.is_empty() => p,
        _ => Parole::default(),
    }
}

fn simple(v: &[Signe], attendu: &[&str]) -> bool {
    v.len() == attendu.len() && v.iter().zip(attendu).all(|(t, s)| t.mot() == *s)
}
fn deux_points(v: &[Signe]) -> Option<String> {
    if v.len() != 2
        || !v
            .iter()
            .all(|t| t.mot().len() == 1 && t.mot().as_bytes()[0].is_ascii_uppercase())
    {
        return None;
    }
    Some(format!("{} {}", mot(v, 0), mot(v, 1)))
}
