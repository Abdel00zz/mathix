//! Une figure TikZ écrite au milieu d'un texte.
//!
//! Son code n'est pas de la prose : aucune transformation du texte ne doit y toucher. On le met de côté dans une
//! commande `\image{tikz:…}`, qui traverse listes et paragraphes, et le rendu le reprend tel quel.

use std::borrow::Cow;

const ENVIRONNEMENTS: [&str; 2] = ["tikzpicture", "circuitikz"];
const MARQUE: &str = "tikz:";

/// Fin du bloc `\begin{env}…\end{env}` ouvert en `debut`, blocs du même nom compris.
fn fin(texte: &str, debut: usize, env: &str) -> Option<usize> {
    let (ouvre, ferme) = (format!("\\begin{{{env}}}"), format!("\\end{{{env}}}"));
    let (mut i, mut niveau) = (debut + ouvre.len(), 1usize);
    while niveau > 0 {
        let f = texte[i..].find(&ferme)?;
        match texte[i..].find(&ouvre) {
            Some(o) if o < f => (i, niveau) = (i + o + ouvre.len(), niveau + 1),
            _ => (i, niveau) = (i + f + ferme.len(), niveau - 1),
        }
    }
    Some(i)
}

/// La première figure du texte à partir de `i` : son début et sa fin.
fn suivante(texte: &str, i: usize) -> Option<(usize, usize)> {
    ENVIRONNEMENTS
        .iter()
        .filter_map(|env| {
            let a = i + texte[i..].find(&format!("\\begin{{{env}}}"))?;
            Some((a, fin(texte, a, env)?))
        })
        .min()
}

/// Remplace chaque figure du texte par ce que donne `f` de son code.
pub fn remplace_figures(texte: &str, mut f: impl FnMut(&str) -> String) -> Cow<'_, str> {
    if !ENVIRONNEMENTS.iter().any(|env| texte.contains(&format!("\\begin{{{env}}}"))) {
        return Cow::Borrowed(texte);
    }
    let (mut out, mut i) = (String::with_capacity(texte.len()), 0);
    while let Some((a, b)) = suivante(texte, i) {
        out.push_str(&texte[i..a]);
        out.push_str(&f(&texte[a..b]));
        i = b;
    }
    out.push_str(&texte[i..]);
    Cow::Owned(out)
}

/// Met les figures de côté : `\begin{tikzpicture}…\end{tikzpicture}` devient `\image{tikz:<code en hexadécimal>}`.
pub fn figures_de_cote(texte: &str) -> Cow<'_, str> {
    remplace_figures(texte, |code| {
        let mut s = format!("\\image{{{MARQUE}");
        for o in code.bytes() {
            s.push(char::from_digit(u32::from(o >> 4), 16).unwrap_or('0'));
            s.push(char::from_digit(u32::from(o & 15), 16).unwrap_or('0'));
        }
        s.push('}');
        s
    })
}

/// Le code mis de côté dans la source d'une image, s'il y en a un.
pub fn code_de_cote(src: &str) -> Option<String> {
    let h = src.strip_prefix(MARQUE)?;
    let octets: Option<Vec<u8>> = (0..h.len()).step_by(2).map(|i| u8::from_str_radix(h.get(i..i + 2)?, 16).ok()).collect();
    String::from_utf8(octets?).ok().filter(|c| !c.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_figure_traverse_la_prepasse_sans_changer() {
        let code = "\\begin{tikzpicture}[scale=2]\n%! vue 0:2 0:1\n\\node at (0,0) {\\textbf{é} $x$ \\\\ y};\n\\end{tikzpicture}";
        let t = crate::preprocess::prepass_text_macros(&format!("Voir \\textbf{{ici}} :\n{code}\nSuite."));
        let (a, b) = (t.find("tikz:").unwrap(), t.rfind('}').unwrap());
        assert_eq!(code_de_cote(&t[a..b]).as_deref(), Some(code));
        assert!(t.contains("%%OPEN:textbf%%") && t.contains("Suite."), "{t}");
    }

    #[test]
    fn blocs_emboites_plusieurs_figures_et_bloc_ouvert() {
        let n = |s: &str| remplace_figures(s, |c| format!("<{}>", c.len())).into_owned();
        assert_eq!(n(r"a\begin{circuitikz}x\end{circuitikz}b\begin{tikzpicture}y\end{tikzpicture}c").matches('<').count(), 2);
        assert_eq!(n(r"\begin{tikzpicture}\node{\begin{tikzpicture}\end{tikzpicture}};\end{tikzpicture}!").matches('<').count(), 1);
        assert_eq!(n(r"\begin{tikzpicture} jamais fermé"), r"\begin{tikzpicture} jamais fermé");
        assert!(matches!(figures_de_cote("prose $x$"), Cow::Borrowed(_)));
        assert_eq!(code_de_cote("tikz:zz"), None);
        assert_eq!(code_de_cote("figures/a.png"), None);
    }
}
