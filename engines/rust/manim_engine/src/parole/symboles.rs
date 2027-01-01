//! Découpage borné du sous-ensemble LaTeX oral. Les groupes restent emboîtés
//! pour distinguer par exemple f^{-1}(x), f(x)^{-1} et (f(x)+1)^2.
use super::Resultat;

#[derive(Debug)]
pub(super) enum Signe {
    Mot(String),
    Groupe(char, Vec<Signe>),
}
impl Signe {
    pub fn mot(&self) -> &str {
        match self {
            Self::Mot(s) => s,
            _ => "",
        }
    }
    pub fn groupe(&self, debut: char) -> Option<&[Self]> {
        match self {
            Self::Groupe(c, v) if *c == debut => Some(v),
            _ => None,
        }
    }
    pub fn contenu(&self) -> &[Self] {
        self.groupe('{')
            .unwrap_or_else(|| std::slice::from_ref(self))
    }
}
pub(super) fn mot(v: &[Signe], i: usize) -> &str {
    v.get(i).map_or("", Signe::mot)
}

pub(super) fn decoupe(source: &str) -> Resultat<Vec<Signe>> {
    if source.len() > super::OCTETS_MAX {
        return Err(());
    }
    let source = source.trim();
    let source = source
        .strip_prefix('$')
        .and_then(|s| s.strip_suffix('$'))
        .unwrap_or(source);
    let source = source
        .replace("{,}", ",")
        .replace(['−', '–'], "-")
        .replace('²', "^{2}")
        .replace('³', "^{3}")
        .replace('′', "'")
        .replace("\\mathrm{d}", "d")
        .replace("\\mathop{\\rm d}", "d")
        .replace("\\mathbb{P}", "P")
        .replace("\\mathbb P", "P");
    let mut texte = source.chars().peekable();
    let mut pile = vec![(' ', Vec::new())];
    let mut n = 0;
    while let Some(c) = texte.next() {
        if c.is_whitespace() {
            continue;
        }
        n += 1;
        if n > 512 || pile.len() > 26 {
            return Err(());
        }
        let mut s = c.to_string();
        match c {
            '(' | '[' | '{' => {
                pile.push((c, vec![]));
                continue;
            }
            ')' | ']' | '}' => {
                let (debut, groupe) = pile.pop().ok_or(())?;
                if !matches!((debut, c), ('(', ')') | ('[', ']') | ('{', '}')) || groupe.is_empty()
                {
                    return Err(());
                }
                pile.last_mut()
                    .ok_or(())?
                    .1
                    .push(Signe::Groupe(debut, groupe));
                continue;
            }
            '\\' => {
                let a = texte.next().ok_or(())?;
                s.push(a);
                if a.is_ascii_alphabetic() {
                    while let Some(b) = texte.next_if(char::is_ascii_alphabetic) {
                        s.push(b);
                    }
                }
                if matches!(
                    s.as_str(),
                    r"\,"
                        | r"\;"
                        | r"\!"
                        | r"\:"
                        | r"\ "
                        | r"\left"
                        | r"\right"
                        | r"\displaystyle"
                        | r"\quad"
                        | r"\qquad"
                        | r"\textstyle"
                ) {
                    continue;
                }
            }
            '0'..='9' => {
                while let Some(a) = texte.next_if(char::is_ascii_digit) {
                    s.push(a);
                }
                if matches!(texte.peek(), Some(',' | '.'))
                    && texte.clone().nth(1).is_some_and(|d| d.is_ascii_digit())
                {
                    texte.next();
                    s.push(',');
                    while let Some(a) = texte.next_if(char::is_ascii_digit) {
                        s.push(a);
                    }
                }
            }
            _ => {}
        }
        let v = &mut pile.last_mut().ok_or(())?.1;
        // Espaces fines de groupement des milliers (1\,810).
        if s.len() == 3
            && s.bytes().all(|x| x.is_ascii_digit())
            && let Some(Signe::Mot(avant)) = v.last_mut()
            && avant.bytes().all(|x| x.is_ascii_digit())
        {
            avant.push_str(&s);
        } else {
            v.push(Signe::Mot(s));
        }
    }
    if pile.len() != 1 {
        return Err(());
    }
    Ok(pile.pop().ok_or(())?.1)
}

pub(super) fn relation(s: &str) -> Option<&'static str> {
    Some(match s {
        "=" => "est égal à",
        r"\ne" | r"\neq" | "≠" => "est différent de",
        r"\simeq" | r"\approx" | "≈" => "vaut environ",
        ">" => "est strictement supérieur à",
        "<" => "est strictement inférieur à",
        r"\le" | r"\leq" | r"\leqslant" | "≤" => "est inférieur ou égal à",
        r"\ge" | r"\geq" | r"\geqslant" | "≥" => "est supérieur ou égal à",
        r"\in" | "∈" => "appartient à",
        r"\notin" | "∉" => "n’appartient pas à",
        r"\subset" | r"\subseteq" | "⊂" | "⊆" => "est inclus dans",
        r"\iff" | r"\Leftrightarrow" | r"\Longleftrightarrow" | "⇔" => "équivaut à",
        r"\implies" | r"\Rightarrow" | r"\Longrightarrow" | "⇒" => "implique",
        r"\to" | r"\rightarrow" | "→" => "tend vers",
        r"\perp" | "⊥" => "est perpendiculaire à",
        r"\parallel" | "∥" => "est parallèle à",
        _ => return None,
    })
}

pub(super) fn lettre(s: &str) -> Option<&str> {
    Some(match s {
        r"\ell" | "ℓ" => "elle",
        r"\pi" | "π" => "pi",
        r"\theta" | "θ" => "thêta",
        r"\rho" | "ρ" => "rhô",
        r"\alpha" | "α" => "alpha",
        r"\beta" | "β" => "bêta",
        r"\gamma" | "γ" => "gamma",
        r"\delta" | "δ" => "delta",
        r"\epsilon" | r"\varepsilon" | "ε" | "ϵ" => "epsilon",
        r"\lambda" | "λ" => "lambda",
        r"\mu" | "μ" => "mu",
        r"\sigma" | "σ" => "sigma",
        r"\varphi" | r"\phi" | "φ" | "ϕ" => "phi",
        r"\omega" | "ω" => "oméga",
        r"\Omega" | "Ω" => "oméga majuscule",
        r"\Delta" | "Δ" => "delta majuscule",
        r"\infty" | "∞" => "l’infini",
        _ if s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic() => s,
        _ => return None,
    })
}
