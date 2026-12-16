//! Correction des trous de cours (`\blank{…}`) : la réponse tapée par l'élève est comparée
//! à l'attendu LaTeX, puis l'écart est qualifié pour donner un indice ciblé.
//!
//! Deux expressions sont dites équivalentes quand elles prennent la même valeur en plusieurs
//! points complexes tirés de façon déterministe : `y+y'` et `y'+y`, `-2x` et `-2*x`, `x-1=y`
//! et `y=x-1` sont reconnus sans calcul formel. Le rapport réponse / attendu nomme l'erreur :
//! −1 (signe), ±i (un `i` en trop ou en moins : une partie imaginaire est un réel), un réel
//! constant (coefficient). Les réponses en mots (« unique », « unicité ») passent par la
//! comparaison textuelle tolérante de [`crate::answer`].

use crate::answer::{check_math_answer, norm_answer, AnswerMatch};
use std::collections::BTreeSet;

/// Verdict pédagogique d'une réponse à un trou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlankVerdict {
    /// Réponse juste ou équivalente.
    Exact,
    /// Opposé de l'attendu.
    SignError,
    /// L'attendu multiplié par ±i : typiquement Im(z) écrit avec son `i`.
    ImaginaryUnit,
    /// L'attendu multiplié par un réel constant autre que ±1.
    Factor,
    /// Valeur numérique proche (arrondi).
    NearNumeric,
    /// Une égalité était attendue, la réponse n'en est pas une (ou l'inverse).
    MissingRelation,
    /// Réponse différente.
    Mismatch,
}

impl BlankVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::SignError => "sign",
            Self::ImaginaryUnit => "imag",
            Self::Factor => "factor",
            Self::NearNumeric => "near",
            Self::MissingRelation => "relation",
            Self::Mismatch => "mismatch",
        }
    }
}

/// Compare la réponse de l'élève à l'attendu (LaTeX ou texte).
pub fn check_blank_answer(user: &str, expected: &str) -> BlankVerdict {
    let user = user.trim();
    let expected = expected.trim();
    if user.is_empty() || expected.is_empty() {
        return BlankVerdict::Mismatch;
    }
    // L'équivalence par évaluation passe avant la comparaison textuelle de `answer`,
    // qui ignore la ponctuation et donc le signe : `-y` n'y vaut pas `y`.
    if let (Some(e), Some(u)) = (Relation::parse(expected), Relation::parse(user)) {
        let v = compare(&u, &e);
        if v == BlankVerdict::Mismatch && check_math_answer(user, expected) == AnswerMatch::NearNumeric {
            return BlankVerdict::NearNumeric;
        }
        return v;
    }
    match check_math_answer(user, expected) {
        AnswerMatch::Exact => return BlankVerdict::Exact,
        AnswerMatch::SignError => return BlankVerdict::SignError,
        AnswerMatch::NearNumeric => return BlankVerdict::NearNumeric,
        AnswerMatch::Mismatch => {}
    }
    let (ue, ee) = (detex_words(user), detex_words(expected));
    if !ee.is_empty() && norm_answer(&ue) == norm_answer(&ee) {
        return BlankVerdict::Exact;
    }
    BlankVerdict::Mismatch
}

/* ── Liste de réponses candidates ──────────────────────────────────────────────
   Pour une partie des trous, l'élève choisit parmi quelques réponses : la bonne et des
   leurres plausibles. Les leurres viennent d'abord des erreurs classiques (signe opposé,
   `i` en trop pour une partie imaginaire, opérateur inversé), puis des autres réponses de
   la fiche, de même nature et de longueur voisine. Aucun leurre n'est équivalent à
   l'attendu ni à un autre leurre. */

/// Position du premier `+`/`-` binaire hors accolades et parenthèses.
fn top_level_op(s: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut prev = ' ';
    for (i, c) in s.char_indices() {
        match c {
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => depth -= 1,
            '+' | '-' if depth == 0 && i > 0 && !matches!(prev, '=' | '(' | '{' | '^' | '_') => return Some(i),
            _ => {}
        }
        if !c.is_whitespace() {
            prev = c;
        }
    }
    None
}

fn math_traps(e: &str, complex: bool) -> Vec<String> {
    let e = e.trim();
    let mut out = Vec::new();
    let single_term = top_level_op(e).is_none() && !e.contains('=');
    // Signe opposé.
    if single_term {
        if let Some(rest) = e.strip_prefix('-') {
            out.push(rest.trim_start().to_string());
        } else {
            out.push(format!("-{e}"));
        }
    }
    // Un `i` en trop : la partie imaginaire écrite avec son `i`.
    if complex && single_term && !e.contains('i') && !e.contains('\\') {
        if e == "1" || e == "-1" {
            out.push(e.replace('1', "i"));
        } else if e.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
            out.push(format!("{e}i"));
        } else {
            out.push(format!("i{e}"));
        }
    }
    // Partie réelle et partie imaginaire confondues.
    if e.contains("Re") != e.contains("Im") {
        out.push(if e.contains("Re") { e.replace("Re", "Im") } else { e.replace("Im", "Re") });
    }
    // Opérateur inversé : `x-1` → `x+1`, `y+y'` → `y-y'`.
    if let Some(pos) = top_level_op(e) {
        let flipped = if &e[pos..pos + 1] == "+" { "-" } else { "+" };
        out.push(format!("{}{}{}", &e[..pos], flipped, &e[pos + 1..]));
    }
    out
}

fn shuffle_seeded<T>(v: &mut [T], mut seed: u64) {
    for i in (1..v.len()).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        v.swap(i, (seed % (i as u64 + 1)) as usize);
    }
}

/// Options à proposer pour un trou : l'attendu et jusqu'à `want` leurres, mélangés de façon
/// stable par `seed`. Moins de deux leurres disponibles → liste vide (le trou se révèle).
pub fn blank_choices(expected: &str, pool: &[String], math: bool, complex: bool, want: usize, seed: u64) -> Vec<String> {
    let expected = expected.trim();
    if expected.is_empty() {
        return Vec::new();
    }
    let mut picked: Vec<String> = Vec::new();
    let distinct = |c: &str, picked: &[String]| {
        let c = c.trim();
        !c.is_empty()
            && c != expected
            && check_blank_answer(c, expected) != BlankVerdict::Exact
            && picked.iter().all(|p| p != c && check_blank_answer(c, p) != BlankVerdict::Exact)
    };
    if math {
        for t in math_traps(expected, complex) {
            if picked.len() < want && distinct(&t, &picked) {
                picked.push(t);
            }
        }
    }
    // Même nature d'abord (expression lisible ou non), puis longueur voisine ; à égalité,
    // l'ordre reçu (les trous les plus proches dans la fiche) départage.
    let len = expected.chars().count() as i64;
    let kind = Relation::parse(expected).is_some();
    let mut others: Vec<&String> = pool.iter().filter(|p| p.trim() != expected).collect();
    let is_eq = expected.contains('=');
    others.sort_by_key(|p| (p.contains('=') != is_eq, Relation::parse(p).is_some() != kind, ((p.chars().count() as i64) - len).abs() / 4));
    for o in others {
        if picked.len() >= want {
            break;
        }
        if distinct(o, &picked) {
            picked.push(o.trim().to_string());
        }
    }
    if picked.len() < 2 {
        return Vec::new();
    }
    picked.push(expected.to_string());
    shuffle_seeded(&mut picked, seed | 1);
    picked
}

/* ── Nombres complexes ──────────────────────────────────────────────────────── */

#[derive(Clone, Copy, Debug, PartialEq)]
struct C {
    re: f64,
    im: f64,
}

impl C {
    const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }
    const fn real(re: f64) -> Self {
        Self { re, im: 0.0 }
    }
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
    fn mul(self, o: Self) -> Self {
        Self::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
    fn div(self, o: Self) -> Self {
        let d = o.re * o.re + o.im * o.im;
        Self::new((self.re * o.re + self.im * o.im) / d, (self.im * o.re - self.re * o.im) / d)
    }
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
    fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
    fn exp(self) -> Self {
        let m = self.re.exp();
        Self::new(m * self.im.cos(), m * self.im.sin())
    }
    fn ln(self) -> Self {
        Self::new(self.abs().ln(), self.arg())
    }
    fn pow(self, e: Self) -> Self {
        if e.im == 0.0 && e.re.fract() == 0.0 && e.re.abs() <= 64.0 {
            let n = e.re as i64;
            let mut acc = Self::real(1.0);
            for _ in 0..n.unsigned_abs() {
                acc = acc.mul(self);
            }
            return if n < 0 { Self::real(1.0).div(acc) } else { acc };
        }
        if self.re == 0.0 && self.im == 0.0 {
            return Self::real(0.0);
        }
        e.mul(self.ln()).exp()
    }
    fn sqrt(self) -> Self {
        let r = self.abs().sqrt();
        let t = self.arg() / 2.0;
        Self::new(r * t.cos(), r * t.sin())
    }
    fn sin(self) -> Self {
        Self::new(self.re.sin() * self.im.cosh(), self.re.cos() * self.im.sinh())
    }
    fn cos(self) -> Self {
        Self::new(self.re.cos() * self.im.cosh(), -self.re.sin() * self.im.sinh())
    }
    fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

/* ── Mise à plat : LaTeX et saisie libre → syntaxe linéaire commune ─────────── */

fn take_group(s: &str, open: usize) -> Option<(String, usize)> {
    let bytes = s.as_bytes();
    if bytes.get(open) != Some(&b'{') {
        return None;
    }
    let mut depth = 0usize;
    for (i, &b) in bytes.iter().enumerate().skip(open) {
        match b {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((s[open + 1..i].to_string(), i + 1));
                }
            }
            _ => {}
        }
    }
    None
}

/// Remplace `\cmd{a}` (ou `\cmd{a}{b}` si `two`) par le gabarit produit par `f`.
fn rewrite_cmd(s: &str, cmd: &str, two: bool, f: impl Fn(&str, &str) -> String) -> Option<String> {
    let mut s = s.to_string();
    let pat = format!("{cmd}{{");
    while let Some(pos) = s.find(&pat) {
        let (a, after_a) = take_group(&s, pos + cmd.len())?;
        let (b, end) = if two { take_group(&s, after_a)? } else { (String::new(), after_a) };
        s = format!("{}{}{}", &s[..pos], f(&a, &b), &s[end..]);
    }
    Some(s)
}

const GREEK: &[&str] = &[
    "alpha", "beta", "gamma", "delta", "varepsilon", "epsilon", "theta", "lambda", "mu", "omega", "varphi", "phi", "rho", "sigma", "tau",
];

/// Met une expression (LaTeX ou saisie libre) sous une forme linéaire que le parseur lit.
/// `None` si elle contient une notation hors de portée (ensembles, texte, quantificateurs…).
fn flatten(raw: &str) -> Option<String> {
    let mut s = String::with_capacity(raw.len());
    let mut chars = raw.trim().chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '$' => {}
            '\u{2212}' | '\u{2013}' | '\u{2014}' => s.push('-'),
            '\u{00d7}' | '\u{00b7}' | '\u{22c5}' | '\u{2217}' => s.push('*'),
            '\u{00f7}' => s.push('/'),
            '\u{2032}' | '\u{2019}' | '\u{2018}' | '`' | '\u{00b4}' => s.push('\''),
            '\u{00b2}' => s.push_str("^2"),
            '\u{00b3}' => s.push_str("^3"),
            '\u{03c0}' => s.push_str("pi"),
            '\u{221a}' => s.push_str("sqrt"),
            '\u{2080}'..='\u{2089}' => {
                s.push('_');
                s.push(char::from(b'0' + (c as u32 - 0x2080) as u8));
            }
            '\u{0660}'..='\u{0669}' => s.push(char::from(b'0' + (c as u32 - 0x0660) as u8)),
            ',' if s.ends_with(|p: char| p.is_ascii_digit()) && chars.peek().is_some_and(|n| n.is_ascii_digit()) => s.push('.'),
            _ => s.push(c),
        }
    }
    for (from, to) in [
        ("\\left", ""), ("\\right", ""), ("\\bigl", ""), ("\\bigr", ""), ("\\big", ""), ("\\Big", ""),
        ("\\displaystyle", ""), ("\\,", ""), ("\\;", ""), ("\\:", ""), ("\\!", ""), ("\\ ", ""), ("~", ""),
        ("\\dfrac", "\\frac"), ("\\tfrac", "\\frac"), ("\\times", "*"), ("\\cdot", "*"), ("\\prime", "'"),
        ("\\lvert", "|"), ("\\rvert", "|"), ("\\vert", "|"), ("\\mid", "|"),
        ("\\operatorname{Re}", "Re"), ("\\operatorname{Im}", "Im"), ("\\mathrm{Re}", "Re"), ("\\mathrm{Im}", "Im"),
        ("\\text{Re}", "Re"), ("\\text{Im}", "Im"), ("\\textrm{Re}", "Re"), ("\\textrm{Im}", "Im"),
        ("\\Re", "Re"), ("\\Im", "Im"), ("\\mathrm{i}", "i"), ("\\mathrm{e}", "e"), ("\\text{i}", "i"),
        ("\\sqrt", "sqrt"), ("\\exp", "exp"), ("\\ln", "ln"), ("\\sin", "sin"), ("\\cos", "cos"), ("\\pi", "pi"),
        ("\\overline", "conj"), ("\\bar", "conj"),
    ] {
        s = s.replace(from, to);
    }
    for g in GREEK {
        s = s.replace(&format!("\\{g}"), &format!(" {g} "));
    }
    s = rewrite_cmd(&s, "\\frac", true, |a, b| format!("(({a})/({b}))"))?;
    s = rewrite_cmd(&s, "\\operatorname", false, |a, _| a.to_string())?;
    s = rewrite_cmd(&s, "\\mathrm", false, |a, _| a.to_string())?;
    if s.contains('\\') {
        return None;
    }
    s = s.replace('{', "(").replace('}', ")").replace("**", "^");
    Some(s)
}

/// Mots d'une réponse textuelle : `\text{unicité}` → `unicité`.
fn detex_words(raw: &str) -> String {
    let mut s = raw.replace('$', "");
    for cmd in ["\\text", "\\textbf", "\\mathrm", "\\textit", "\\mbox"] {
        if let Some(r) = rewrite_cmd(&s, cmd, false, |a, _| a.to_string()) {
            s = r;
        }
    }
    s.replace(['{', '}', '\\'], " ")
}

/* ── Parseur et évaluation ─────────────────────────────────────────────────── */

#[derive(Debug, Clone)]
enum Node {
    Num(f64),
    Var(String),
    I,
    Neg(Box<Node>),
    Bin(u8, Box<Node>, Box<Node>),
    Fun(&'static str, Box<Node>),
}

const FUNS: &[&str] = &["sqrt", "abs", "conj", "Re", "Im", "exp", "ln", "sin", "cos"];

struct Parser<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.b.get(self.pos).is_some_and(u8::is_ascii_whitespace) {
            self.pos += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.b.get(self.pos).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn rest_starts(&mut self, w: &str) -> bool {
        self.skip_ws();
        self.b.get(self.pos..).is_some_and(|r| r.starts_with(w.as_bytes()))
    }

    fn expr(&mut self) -> Option<Node> {
        let mut lhs = self.term()?;
        loop {
            if self.eat(b'+') {
                lhs = Node::Bin(b'+', Box::new(lhs), Box::new(self.term()?));
            } else if self.eat(b'-') {
                lhs = Node::Bin(b'-', Box::new(lhs), Box::new(self.term()?));
            } else {
                return Some(lhs);
            }
        }
    }

    fn starts_operand(&mut self) -> bool {
        matches!(self.peek(), Some(c) if c.is_ascii_alphanumeric() || c == b'(' || c == b'.')
    }

    fn term(&mut self) -> Option<Node> {
        let mut lhs = self.unary()?;
        loop {
            if self.eat(b'*') {
                lhs = Node::Bin(b'*', Box::new(lhs), Box::new(self.unary()?));
            } else if self.eat(b'/') {
                lhs = Node::Bin(b'/', Box::new(lhs), Box::new(self.unary()?));
            } else if self.starts_operand() {
                lhs = Node::Bin(b'*', Box::new(lhs), Box::new(self.power()?));
            } else {
                return Some(lhs);
            }
        }
    }

    fn unary(&mut self) -> Option<Node> {
        if self.eat(b'-') {
            return Some(Node::Neg(Box::new(self.unary()?)));
        }
        if self.eat(b'+') {
            return self.unary();
        }
        self.power()
    }

    fn power(&mut self) -> Option<Node> {
        let base = self.primary()?;
        if self.eat(b'^') {
            let e = self.unary()?;
            return Some(Node::Bin(b'^', Box::new(base), Box::new(e)));
        }
        Some(base)
    }

    fn primary(&mut self) -> Option<Node> {
        let c = self.peek()?;
        if c == b'(' {
            self.pos += 1;
            let e = self.expr()?;
            return self.eat(b')').then_some(e);
        }
        if c == b'|' {
            self.pos += 1;
            let e = self.expr()?;
            return self.eat(b'|').then(|| Node::Fun("abs", Box::new(e)));
        }
        if c.is_ascii_digit() || c == b'.' {
            let start = self.pos;
            while self.b.get(self.pos).is_some_and(|b| b.is_ascii_digit() || *b == b'.') {
                self.pos += 1;
            }
            return std::str::from_utf8(&self.b[start..self.pos]).ok()?.parse().ok().map(Node::Num);
        }
        if !c.is_ascii_alphabetic() {
            return None;
        }
        for f in FUNS {
            if self.rest_starts(f) {
                self.pos += f.len();
                let arg = if self.peek() == Some(b'(') { self.primary()? } else { self.power()? };
                return Some(Node::Fun(f, Box::new(arg)));
            }
        }
        if self.rest_starts("pi") {
            self.pos += 2;
            return Some(Node::Num(std::f64::consts::PI));
        }
        for g in GREEK {
            if self.rest_starts(g) {
                self.pos += g.len();
                return Some(Node::Var(self.decorate(g.to_string())));
            }
        }
        self.pos += 1;
        match c {
            b'i' => Some(Node::I),
            b'e' if !self.b.get(self.pos).is_some_and(|b| *b == b'_' || *b == b'\'') => Some(Node::Num(std::f64::consts::E)),
            _ => Some(Node::Var(self.decorate((c as char).to_string()))),
        }
    }

    /// Indices et primes collés à une variable : `z_1`, `z_(1)`, `z1`, `y'`.
    fn decorate(&mut self, mut name: String) -> String {
        loop {
            match self.b.get(self.pos) {
                Some(b'\'') => {
                    name.push('\'');
                    self.pos += 1;
                }
                Some(b'_') => {
                    self.pos += 1;
                    name.push('_');
                    if self.b.get(self.pos) == Some(&b'(') {
                        let start = self.pos + 1;
                        while self.b.get(self.pos).is_some_and(|b| *b != b')') {
                            self.pos += 1;
                        }
                        name.push_str(std::str::from_utf8(&self.b[start..self.pos.min(self.b.len())]).unwrap_or(""));
                        self.pos += 1;
                    } else if let Some(&b) = self.b.get(self.pos) {
                        name.push(b as char);
                        self.pos += 1;
                    }
                }
                Some(b) if b.is_ascii_digit() => {
                    name.push('_');
                    while let Some(&d) = self.b.get(self.pos).filter(|d| d.is_ascii_digit()) {
                        name.push(d as char);
                        self.pos += 1;
                    }
                }
                _ => return name,
            }
        }
    }
}

fn parse_expr(src: &str) -> Option<Node> {
    let mut p = Parser { b: src.as_bytes(), pos: 0 };
    let n = p.expr()?;
    p.skip_ws();
    (p.pos == src.len()).then_some(n)
}

fn collect_vars(n: &Node, out: &mut BTreeSet<String>) {
    match n {
        Node::Var(v) => {
            out.insert(v.clone());
        }
        Node::Neg(a) | Node::Fun(_, a) => collect_vars(a, out),
        Node::Bin(_, a, b) => {
            collect_vars(a, out);
            collect_vars(b, out);
        }
        Node::Num(_) | Node::I => {}
    }
}

/// Valeur déterministe d'une variable au point d'échantillonnage `k`.
fn sample(name: &str, k: usize) -> C {
    let h = name.bytes().fold(2166136261u32, |h, b| (h ^ u32::from(b)).wrapping_mul(16777619));
    let a = f64::from(h % 997) / 997.0;
    let b = f64::from((h / 997) % 991) / 991.0;
    let k = k as f64;
    C::new(0.35 + 1.3 * a + 0.61 * k, -0.45 + 0.9 * b + 0.37 * k)
}

fn eval(n: &Node, k: usize) -> C {
    match n {
        Node::Num(v) => C::real(*v),
        Node::I => C::new(0.0, 1.0),
        Node::Var(v) => sample(v, k),
        Node::Neg(a) => eval(a, k).neg(),
        Node::Bin(op, a, b) => {
            let (x, y) = (eval(a, k), eval(b, k));
            match op {
                b'+' => x.add(y),
                b'-' => x.sub(y),
                b'*' => x.mul(y),
                b'/' => x.div(y),
                _ => x.pow(y),
            }
        }
        Node::Fun(f, a) => {
            let x = eval(a, k);
            match *f {
                "sqrt" => x.sqrt(),
                "abs" => C::real(x.abs()),
                "conj" => C::new(x.re, -x.im),
                "Re" => C::real(x.re),
                "Im" => C::real(x.im),
                "exp" => x.exp(),
                "ln" => x.ln(),
                "sin" => x.sin(),
                _ => x.cos(),
            }
        }
    }
}

/// Une expression, ou une égalité ramenée à `gauche − droite`.
struct Relation {
    node: Node,
    is_eq: bool,
}

impl Relation {
    fn parse(raw: &str) -> Option<Self> {
        let flat = flatten(raw)?;
        if has_word(&flat) {
            return None;
        }
        let parts: Vec<&str> = flat.split('=').collect();
        match parts.as_slice() {
            [one] => Some(Self { node: parse_expr(one)?, is_eq: false }),
            [l, r] => Some(Self {
                node: Node::Bin(b'-', Box::new(parse_expr(l)?), Box::new(parse_expr(r)?)),
                is_eq: true,
            }),
            _ => None,
        }
    }
}

/// Un mot (« unique ») se lirait comme un produit de variables, et ses anagrammes
/// passeraient pour justes : il relève de la comparaison textuelle.
fn has_word(flat: &str) -> bool {
    let mut s = flat.to_string();
    for name in FUNS.iter().chain(GREEK).chain(&["pi"]) {
        s = s.replace(name, " ");
    }
    s.split(|c: char| !c.is_ascii_alphabetic()).any(|run| run.len() >= 3)
}

const SAMPLES: usize = 4;

fn close(a: C, b: C) -> bool {
    let scale = 1.0_f64.max(a.abs()).max(b.abs());
    a.sub(b).abs() <= 1e-7 * scale
}

fn compare(user: &Relation, expected: &Relation) -> BlankVerdict {
    if user.is_eq != expected.is_eq {
        return BlankVerdict::MissingRelation;
    }
    let mut vars = BTreeSet::new();
    collect_vars(&expected.node, &mut vars);
    let mut uvars = BTreeSet::new();
    collect_vars(&user.node, &mut uvars);
    let mut ratios = Vec::with_capacity(SAMPLES);
    let mut all_equal = true;
    for k in 0..SAMPLES {
        let (u, e) = (eval(&user.node, k), eval(&expected.node, k));
        if !u.is_finite() || !e.is_finite() {
            return BlankVerdict::Mismatch;
        }
        all_equal &= close(u, e);
        if e.abs() < 1e-9 {
            if u.abs() >= 1e-9 {
                return BlankVerdict::Mismatch;
            }
            continue;
        }
        ratios.push(u.div(e));
    }
    // Une égalité est juste à un facteur non nul près : `x-1=y` vaut `y=x-1`.
    if expected.is_eq {
        let Some(&r0) = ratios.first() else { return BlankVerdict::Exact };
        let same = ratios.iter().all(|r| close(*r, r0));
        return if same && r0.abs() > 1e-9 && r0.im.abs() < 1e-9 { BlankVerdict::Exact } else { BlankVerdict::Mismatch };
    }
    if all_equal {
        return BlankVerdict::Exact;
    }
    let Some(&r0) = ratios.first() else { return BlankVerdict::Mismatch };
    if !ratios.iter().all(|r| close(*r, r0)) {
        return BlankVerdict::Mismatch;
    }
    if close(r0, C::real(-1.0)) {
        BlankVerdict::SignError
    } else if close(r0, C::new(0.0, 1.0)) || close(r0, C::new(0.0, -1.0)) {
        BlankVerdict::ImaginaryUnit
    } else if r0.im.abs() < 1e-9 && r0.re.abs() > 1e-9 && !vars.is_empty() && uvars == vars {
        BlankVerdict::Factor
    } else {
        BlankVerdict::Mismatch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BlankVerdict::*;

    #[test]
    fn accepts_equivalent_forms() {
        assert_eq!(check_blank_answer("y", "y"), Exact);
        assert_eq!(check_blank_answer("x-1", "x-1"), Exact);
        assert_eq!(check_blank_answer("-1+x", "x-1"), Exact);
        assert_eq!(check_blank_answer("-2x", "-2x"), Exact);
        assert_eq!(check_blank_answer("-2*x", "-2x"), Exact);
        assert_eq!(check_blank_answer("y'+y", "y+y'"), Exact);
        assert_eq!(check_blank_answer("y+y′", "y+y'"), Exact);
        assert_eq!(check_blank_answer("xx'-yy'", "xx'-yy'"), Exact);
        assert_eq!(check_blank_answer("x'x - y'y", "xx'-yy'"), Exact);
        assert_eq!(check_blank_answer("-1/3", "-\\dfrac{1}{3}"), Exact);
        assert_eq!(check_blank_answer("z1+z2", "z_1+z_2"), Exact);
        assert_eq!(check_blank_answer("x²+y²", "x^{2}+y^{2}"), Exact);
        assert_eq!(check_blank_answer("|z|^2", "z\\overline{z}"), Exact);
        assert_eq!(check_blank_answer("uniqeu", "unique"), Mismatch);
        assert_eq!(check_blank_answer("sqrt(x^2+y^2)", "\\sqrt{x^2+y^2}"), Exact);
        assert_eq!(check_blank_answer("(a+ib)/(c)", "\\frac{a+ib}{c}"), Exact);
    }

    #[test]
    fn accepts_equalities_up_to_side_and_factor() {
        assert_eq!(check_blank_answer("y=x-1", "x-1=y"), Exact);
        assert_eq!(check_blank_answer("x-1=y", "x-1=y"), Exact);
        assert_eq!(check_blank_answer("x-y-1=0", "x-1=y"), Exact);
        assert_eq!(check_blank_answer("Im(z)=0", "\\operatorname{Im}(z)=0"), Exact);
        assert_eq!(check_blank_answer("Im z = 0", "\\operatorname{Im}(z)=0"), Exact);
        assert_eq!(check_blank_answer("Im(z)=0", "\\text{Im}(z)=0"), Exact);
        assert_eq!(check_blank_answer("0=Im z", "\\mathrm{Im}(z)=0"), Exact);
        assert_eq!(check_blank_answer("x-1", "x-1=y"), MissingRelation);
        assert_eq!(check_blank_answer("Re(z)=0", "\\operatorname{Im}(z)=0"), Mismatch);
    }

    #[test]
    fn names_the_classic_errors() {
        assert_eq!(check_blank_answer("-2xi", "-2x"), ImaginaryUnit);
        assert_eq!(check_blank_answer("iy", "y"), ImaginaryUnit);
        assert_eq!(check_blank_answer("2x", "-2x"), SignError);
        assert_eq!(check_blank_answer("-y", "y"), SignError);
        assert_eq!(check_blank_answer("1-x", "x-1"), SignError);
        assert_eq!(check_blank_answer("4x", "2x"), Factor);
        assert_eq!(check_blank_answer("x+1", "x-1"), Mismatch);
        assert_eq!(check_blank_answer("1/3", "-\\frac{1}{3}"), SignError);
    }

    #[test]
    fn builds_plausible_distinct_choices() {
        let pool: Vec<String> = ["x-1=y", "\\text{ et }", "-\\dfrac{1}{3}", "y+y'", "xx'-yy'"].iter().map(|s| s.to_string()).collect();
        let c = blank_choices("y", &pool, true, true, 3, 42);
        assert_eq!(c.len(), 4);
        assert!(c.contains(&"y".to_string()) && c.contains(&"-y".to_string()) && c.contains(&"iy".to_string()));
        let c = blank_choices("x-1", &pool, true, false, 3, 7);
        assert!(c.contains(&"x+1".to_string()) && c.contains(&"x-1".to_string()));
        assert!(c.iter().filter(|o| check_blank_answer(o, "x-1") == BlankVerdict::Exact).count() == 1);
        let words: Vec<String> = ["unicité", "parties réelles", "et"].iter().map(|s| s.to_string()).collect();
        let c = blank_choices("unique", &words, false, false, 3, 3);
        assert_eq!(c.len(), 4);
        assert!(blank_choices("unique", &[], false, false, 3, 3).is_empty());
        let c = blank_choices("\\text{Im}(z)=0", &pool, true, true, 3, 5);
        assert!(c.contains(&"\\text{Re}(z)=0".to_string()) && c.contains(&"x-1=y".to_string()));
        let c = blank_choices("1", &["5".to_string(), "7".to_string()], true, true, 3, 9);
        assert!(c.contains(&"i".to_string()) && c.contains(&"-1".to_string()));
        assert!(!blank_choices("\\pm1", &pool, true, true, 3, 9).iter().any(|o| o.starts_with("i\\")));
    }

    #[test]
    fn compares_words_tolerantly() {
        assert_eq!(check_blank_answer("unique", "unique"), Exact);
        assert_eq!(check_blank_answer("unicite", "\\text{unicité}"), Exact);
        assert_eq!(check_blank_answer("Parties réelles", "parties réelles"), Exact);
        assert_eq!(check_blank_answer("et", "\\text{ et }"), Exact);
        assert_eq!(check_blank_answer("ou", "\\text{ et }"), Mismatch);
        assert_eq!(check_blank_answer("", "x"), Mismatch);
    }
}

