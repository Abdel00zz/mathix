//! `sympy` et `scipy` dans une scène : chaque réponse est comparée à celle que donne Python.
use manim_engine::{Film, couleurs::Theme};

/// Chaque ligne « expression, texte attendu » : ce que `str` écrit dans une scène.
fn verifie(debut: &str, l: &[(&str, &str)]) {
    for (e, r) in l {
        let s = format!("from manim import *\n{debut}\nclass S(Scene):\n    def construct(self):\n        self.add(Dot())\n        self.lu = str({e})\n        raise_(self.lu) if self.lu != {r:?} else None\ndef raise_(v):\n    return {{}}[v]\n");
        // La clé absente d'un dictionnaire est citée dans la faute : elle dit ce qui a été obtenu.
        if let Err(m) = Film::ouvre(&s, Theme::Clair) { panic!("{e} devait donner {r} : {m}"); }
    }
}
fn refuse(debut: &str, e: &str, mot: &str) {
    let s = format!("from manim import *\n{debut}\nclass S(Scene):\n    def construct(self):\n        v = {e}\n        self.add(Dot())\n");
    let m = Film::ouvre(&s, Theme::Clair).err().map(|e| e.to_string()).unwrap_or_else(|| panic!("{e} devait être refusé"));
    assert!(m.contains(mot), "{e} : {m}");
}
const S: &str = "from sympy import *\nx, y, a, t = symbols('x y a t')\nf = x**2 * exp(-x)";

#[test]
fn les_reponses_de_sympy() {
    verifie(S, &[
        ("diff(x**3 - 2*x, x)", "3*x**2 - 2"), ("diff(sin(x), x, 2)", "-sin(x)"), ("(x**2 * y).diff(x, y)", "2*x"), ("integrate(x**2, x)", "x**3/3"), ("integrate(x**2, (x, 0, 3))", "9"),
        ("integrate(1/(1 + x**2), (x, -oo, oo))", "pi"), ("integrate(a*x, (x, 0, 1))", "a/2"), ("limit(sin(x)/x, x, 0)", "1"), ("limit(1/x, x, 0)", "oo"), ("limit(1/x, x, 0, '-')", "-oo"), ("limit((1 + 1/x)**x, x, oo)", "e"),
        ("solve(x**2 - 5*x + 6, x)", "[2, 3]"), ("solve(Eq(x**2, 2), x)", "[-sqrt(2), sqrt(2)]"), ("solve(x**2 + 1, x)", "[]"), ("solve([x + y - 3, x - y - 1], [x, y])[x]", "2"), ("expand((x + 1)**3)", "x**3 + 3*x**2 + 3*x + 1"), ("factor(x**2 - 1)", "(x - 1)*(x + 1)"),
        ("simplify(sin(x)**2 + cos(x)**2)", "1"), ("Rational(1, 3) + Rational(1, 6)", "1/2"), ("sqrt(12)", "2*sqrt(3)"), ("series(exp(x), x, 0, 3)", "x**2/2 + x + 1"), ("(x**2 + y).subs({x: 2, y: 3})", "7"), ("(x**2).subs(x, 0.5)", "1/4"), ("-x + x", "0"),
        ("latex(diff(x**3/3, x))", "x^{2}"), ("latex(sqrt(2)/2)", "\\frac{\\sqrt{2}}{2}"), ("round(N(pi), 4)", "3.1416"), ("f'{sqrt(2).evalf():.3f}'", "1.414"), ("lambdify(x, x**2 + 1)(3)", "10.0"), ("lambdify((x, y), x*y, 'numpy')(2, 5)", "10.0"), ("lambdify(x, x**2)(np.array([1, 2, 3]))", "[1.0 4.0 9.0]"),
        ("sqrt(2) < 2", "True"), ("Eq(x, 2).rhs", "2"), ("cos(pi/3) == Rational(1, 2)", "True"), ("2 ** x", "2**x"), ("abs(float(solve(cos(x) - x, x)[0]) - 0.7390851332151607) < 1e-12", "True"),
    ]);
    verifie("import sympy as sp\nx = sp.Symbol('x', positive=True)", &[("sp.diff(sp.log(x), x)", "1/x"), ("np.sin(sp.pi / 2)", "1.0"), ("sp.solve(sp.sin(x), x)[0]", "0")]);
    verifie("from math import *", &[("sqrt(16) + cos(0)", "5.0"), ("factorial(5)", "120")]);
}

#[test]
fn les_reponses_de_scipy() {
    verifie("from scipy.integrate import quad, solve_ivp, odeint\nfrom scipy.optimize import brentq, fsolve\nimport scipy.integrate as si", &[
        ("round(quad(lambda x: np.exp(-x**2), -np.inf, np.inf)[0]**2, 8)", "3.14159265"), ("abs(brentq(lambda x: x**2 - 2, 0, 2) - np.sqrt(2)) < 1e-12", "True"), ("abs(fsolve(lambda x: x**3 - 8, 1.5)[0] - 2) < 1e-9", "True"),
        ("abs(solve_ivp(lambda t, y: [y[1], -y[0]], (0, 20 * PI), [1, 0], t_eval=[0, 20 * PI]).y[0][-1] - 1) < 1e-6", "True"),
        ("abs(si.solve_ivp(lambda t, y: -y, [0, 5], [1], dense_output=True).sol(1.234)[0] - np.exp(-1.234)) < 1e-9", "True"),
        ("abs(odeint(lambda y, t, k: -k * y, 1, [0, 1, 2], args=(0.5,))[2][0] - np.exp(-1)) < 1e-8", "True"),
        ("len(solve_ivp(lambda t, y: y, (0, 1), [1]).t)", "601"),
    ]);
}

#[test]
fn les_fautes_se_comprennent() {
    refuse(S, "integrate(1/x, (x, 0, 1))", "converge");
    refuse(S, "diff(x*y)", "Précisez l'inconnue");
    refuse(S, "limit(sin(x), x, oo)", "limite");
    refuse(S, "Dot([x, 0, 0])", "point");
    refuse(S, "Dot(radius=x)", "une expression");
    refuse(S, "lambdify(x, x*a)", "« a »");
    refuse(S, "solve([x**2 + y, x - y**2], [x, y])", "linéaires");
    refuse("from scipy.integrate import solve_ivp", "solve_ivp(lambda t, y: [1], (0, 1), [1, 2])", "2 dérivées");
    refuse("from scipy.optimize import brentq", "brentq(lambda x: x**2 + 1, 0, 1)", "changer de signe");
    refuse("import pandas", "1", "pandas");
}
