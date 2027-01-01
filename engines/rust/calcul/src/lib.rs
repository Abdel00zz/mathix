//! `calcul` — le calcul exact de Mathix : ce qu'un moteur comme Wolfram fait en ligne, ici sur le téléphone et sans réseau.
//! Un nombre n'est jamais arrondi en chemin. Chaque résultat est vérifié par un second calcul : une primitive est
//! dérivée, une solution est reportée dans l'équation, une intégrale exacte est comparée à sa valeur numérique.
pub mod commande;
pub mod ecriture;
pub mod equadiff;
pub mod expr;
pub mod forme;
pub mod integre;
pub mod lecture;
pub mod limite;
pub mod nombre;
pub mod numerique;
pub mod poly;
pub mod reponse;
pub mod resous;

#[cfg(all(target_arch = "wasm32", feature = "wasm-entry"))]
pub use wasm_abi::{alloc, dealloc, out_free, out_len, out_ptr};
#[cfg(all(target_arch = "wasm32", feature = "wasm-entry"))]
#[unsafe(no_mangle)]
/// Entrée : un programme en UTF-8, une définition ou une commande par ligne. Sortie : un tableau JSON, une réponse par ligne.
/// # Safety
/// `ptr`/`len` décrivent le tampon d'entrée écrit par l'hôte après `alloc(len)`.
pub unsafe extern "C" fn process(ptr: *const u8, len: u32) {
    // SAFETY: contrat de l'ABI hôte (voir wasm_abi::input_bytes).
    let octets = unsafe { wasm_abi::input_bytes(ptr, len) };
    wasm_abi::write_output(commande::programme(&String::from_utf8_lossy(octets)).into_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    fn l(s: &str) -> expr::E { lecture::lit(s, &vec![]).unwrap_or_else(|e| panic!("{s} : {e}")) }
    fn t(e: &expr::E) -> String { ecriture::texte(e) }
    #[test]
    fn lire_et_ecrire() {
        for (s, r) in [("2x+3x", "5*x"), ("0,1+0,2", "3/10"), ("sqrt(12)", "2*sqrt(3)"), ("\\frac{1}{\\sqrt{2}}", "sqrt(2)/2"), ("sin 2x cos x", "sin(2*x)*cos(x)"), ("xy-yx", "0"), ("e^{ln 3}", "3"), ("|x-3|^2", "(x - 3)^2"), ("sin(pi/3)", "sqrt(3)/2"), ("cos(7pi/6)", "-sqrt(3)/2"),
            ("sin^2(x)+cos^2(x)", "1"), ("(-8)^(1/3)", "-2"), ("sqrt(-4)", "2*i"), ("i^2", "-1"), ("e^(i*pi)", "-1"), ("5!", "120"), ("ln(8)/ln(2)", "3"), ("2^100", "1267650600228229401496703205376"), ("arctan(1)", "pi/4"), ("sin(x+pi/2)", "cos(x)"), ("sqrt(x^2)", "abs(x)"), ("sqrt(2)*sqrt(3)", "sqrt(6)"), ("4^(1/6)", "2^(1/3)"), ("ln(e^2 x)", "ln(x) + 2")] { assert_eq!(t(&l(s)), r, "{s}"); }
        for s in ["2x^3-5x+1", "x*e^(-x)", "ln(x)/x", "1/(x^2+1)", "-x^2/3", "sqrt(x+1)/(x-2)^3", "e^(2x)*sin(3x)", "x^(2/3)"] { let e = l(s); assert_eq!(l(&t(&e)), e, "{s} → {}", t(&e)); }
        for s in ["2x+", "sin(", "(x", "x$", "1/0", "2 3 )"] { assert!(lecture::lit(s, &vec![]).is_err(), "{s}"); }
    }
    /// Compare toute une table avant d'échouer : on voit d'un coup ce qui ne va pas.
    fn table(nom: &str, l: &[(&str, &str)], f: &dyn Fn(&str) -> String) { let mut faux = 0; for (s, r) in l { let v = f(s); if v != *r { faux += 1; println!("  {nom} {s}\n     obtenu  {v}\n     attendu {r}"); } } assert_eq!(faux, 0, "{nom}"); }
    #[test]
    fn formes() {
        table("developpe", &[("(x+1)^3", "x^3 + 3*x^2 + 3*x + 1"), ("(sqrt(2)+1)^2", "3 + 2*sqrt(2)"), ("(a+b)(a-b)", "a^2 - b^2")], &|s| t(&forme::developpe(&l(s))));
        table("factorise", &[("x^2-5x+6", "(x - 3)*(x - 2)"), ("2x^2-8", "2*(x - 2)*(x + 2)"), ("x^4+x^2+1", "(x^2 + x + 1)*(x^2 - x + 1)"), ("x^3-3x+2", "(x - 1)^2*(x + 2)"), ("6x^2+x-1", "(2*x + 1)*(3*x - 1)"), ("a^2-b^2", "(a - b)*(a + b)"), ("e^x+x*e^x", "(x + 1)*e^x"), ("x^8-1", "(x - 1)*(x + 1)*(x^2 + 1)*(x^4 + 1)")], &|s| t(&forme::factorise(&l(s))));
        table("simplifie", &[("(x^2-1)/(x-1)", "x + 1"), ("1/(x+1)+1/(x-1)", "2*x/(x^2 - 1)"), ("sin(x)/cos(x)", "tan(x)"), ("1/(sqrt(2)-1)", "1 + sqrt(2)"), ("(e^(2x)-1)/(e^x-1)", "e^x + 1"), ("(x-1)/(sqrt(x)-1)", "sqrt(x) + 1"), ("cos(x)^2-sin(x)^2", "cos(2*x)"), ("(x^3+y^3)/(x+y)", "x^2 - x*y + y^2"), ("tan(pi/12)", "2 - sqrt(3)"), ("1+tan(x)^2-1/cos(x)^2", "0"), ("ln(6)-ln(2)-ln(3)", "0"), ("(sqrt(5)+1)/(sqrt(5)-1)", "(3 + sqrt(5))/2")], &|s| t(&forme::simplifie(&l(s))));
    }
    #[test]
    fn limites() {
        table("limite", &[("sin(x)/x;0", "1"), ("(1-cos(x))/x^2;0", "1/2"), ("(3x^2+1)/(2x^2-x);inf", "3/2"), ("(x^3+1)/(x^2);-inf", "-inf"), ("x*e^(-x);inf", "0"), ("ln(x)/x;inf", "0"), ("x*ln(x);0", "0"), ("(1+1/x)^x;inf", "e"), ("(1+3/x)^(2x);inf", "e^6"), ("sqrt(x^2+x)-x;inf", "1/2"), ("sqrt(x^2+x)+x;-inf", "-1/2"), ("(e^x-1)/x;0", "1"), ("(sqrt(x+1)-1)/x;0", "1/2"), ("(x^2-4)/(x-2);2", "4"), ("e^x/x^10;inf", "inf"), ("ln(x)^5/x^(1/10);inf", "0"), ("1/x;0", "deux : -inf, inf"), ("1/x^2;0", "inf"), ("|x|/x;0", "deux : -1, 1"), ("arctan(x);inf", "pi/2"), ("sin(x)/x;inf", "0"), ("x+cos(x);inf", "inf"), ("sin(x);inf", "?"), ("(tan(x)-sin(x))/x^3;0", "1/2"), ("ln(1+x)/x;0", "1"), ("(sin(x)-x)/x^3;0", "-1/6"), ("x^x;0", "1"), ("(x-sin(x))/(x*(1-cos(x)));0", "1/3"), ("(2x+1)/(x-3);3", "deux : -inf, inf"), ("e^(1/x);0", "deux : 0, inf"), ("ln(x);0", "-inf"), ("(x^n);1", "1"), ("(cos(x)-1/2)/(x-pi/3);pi/3", "-sqrt(3)/2"), ("e^(-x^2)*x^5;inf", "0"), ("(ln(x+1)-ln(x))*x;inf", "1"), ("(x^2+1)/(x+1)-x;inf", "-1"), ("(e^x-e^(-x))/(e^x+e^(-x));inf", "1"), ("ln(e^x+1)-x;inf", "0"), ("e^(x+e^(-x))-e^x;inf", "1"), ("(1/x-1/sin(x));0", "0"), ("cos(1/x)*x;0", "0")],
            &|s| { let (f, a) = s.split_once(';').unwrap(); let (f, a) = (l(f), l(a)); let r = limite::limite(&f, "x", &a, None); match (r.valeur(), &r.gauche, &r.droite) { (Some(v), ..) => t(&v), (None, Some(a), Some(b)) => format!("deux : {}, {}", t(a), t(b)), _ => "?".into() } });
        table("taylor", &[("e^x;4", "x^4/24 + x^3/6 + x^2/2 + x + 1"), ("sin(x);5", "x^5/120 - x^3/6 + x"), ("1/(1-x);3", "x^3 + x^2 + x + 1"), ("ln(1+x);3", "x^3/3 - x^2/2 + x"), ("sqrt(1+x);2", "-x^2/8 + x/2 + 1"), ("tan(x);5", "2*x^5/15 + x^3/3 + x"), ("e^(sin(x));3", "x^2/2 + x + 1")], &|s| { let (f, k) = s.split_once(';').unwrap(); t(&expr::somme(limite::taylor(&l(f), "x", &expr::n(0), k.parse().unwrap()).unwrap().into_iter().map(|(k, c)| expr::fois(&c, &expr::puissance(&expr::v("x"), &expr::E::N(k)))).collect())) });
    }
    #[test]
    fn deriver() {
        for (s, r) in [("x^2*sin(x)", "2x sin x + x^2 cos x"), ("ln(x)/x", "(1-ln x)/x^2"), ("e^(-x^2)", "-2x e^(-x^2)"), ("sqrt(x^2+1)", "x/sqrt(x^2+1)"), ("x^x", "x^x (ln x + 1)"), ("arctan(x)", "1/(1+x^2)"), ("(2x+1)/(x-3)", "-7/(x-3)^2")] { let d = forme::simplifie(&expr::derive(&l(s), "x")); assert!(forme::pareil(&d, &l(r)), "{s} → {}", t(&d)); println!("({s})' = {}   {}", t(&d), ecriture::latex(&d)); }
    }    #[test]
    fn primitives() {
        let mut faux = vec![];
        for s in ["x^3-2x+1", "1/x", "1/x^2", "sqrt(x)", "e^(2x+1)", "sin(3x)", "x*e^x", "x^2*sin(x)", "ln(x)", "x*ln(x)", "ln(x)/x", "ln(x)^2", "2x/(x^2+1)", "1/(x^2+1)", "1/(x^2-1)", "1/(x^2+x+1)", "(2x+3)/(x^2-3x+2)", "x^3/(x+1)", "x*e^(-x^2)", "sin(x)^2", "sin(x)^3", "cos(x)^4", "sin(x)*cos(x)", "sin(2x)*cos(3x)", "tan(x)", "tan(x)^2", "1/cos(x)^2", "e^x*sin(x)", "e^(-x)*cos(2x)", "x*sqrt(x^2+1)", "x/sqrt(1-x^2)", "1/sqrt(1-x^2)", "sqrt(1-x^2)", "1/sqrt(x^2+1)", "x*sqrt(x+1)", "1/(1+sqrt(x))", "e^x/(1+e^x)", "1/(1+e^x)", "arctan(x)", "x*arctan(x)", "cos(x)/(1+sin(x)^2)", "1/(x*ln(x))", "cos(ln(x))/x", "x^2/(x^2+1)^2", "1/(x^3+1)", "1/(x^2+2)", "sqrt(4-x^2)", "1/(2+cos(x))", "x^3*e^(x^2)", "e^(sqrt(x))", "1/(x^2-2)", "sin(sqrt(x))/sqrt(x)", "|x-1|", "1/sin(x)", "x^2*ln(x)", "a*x+b", "sin(a*x)", "1/(x^2+a^2)", "2^x", "(x+1)/(x^2+2x+5)", "1/(x*(x+1)^2)"] { match integre::primitive(&l(s), "x") { Some(f) => println!("∫ {s} = {}", t(&f)), None => faux.push(s) } }
        assert!(faux.is_empty(), "sans primitive : {faux:?}");
        for s in ["e^(x^2)", "sin(x)/x", "x^x"] { assert!(integre::primitive(&l(s), "x").is_none(), "{s}"); }
        table("integrale", &[("x^2;0;1", "1/3"), ("sin(x);0;pi", "2"), ("e^(-x);0;inf", "1"), ("1/(1+x^2);-inf;inf", "pi"), ("ln(x);0;1", "-1"), ("1/sqrt(x);0;1", "2"), ("|x-1|;0;3", "5/2"), ("sqrt(1-x^2);-1;1", "pi/2"), ("1/x;1;inf", "inf"), ("x*e^x;0;1", "1"), ("e^(-x^2);-inf;inf", "≈ 1.77245385091 ± 1e-9"), ("1/x;1;2", "ln(2)"), ("e^(-x)/x;1;inf", "≈ 0.219383934396 ± 1e-9"), ("e^(1/x)/x;1;inf", "?"), ("1/x;-1;1", "?"), ("1/(2+cos(x));0;2pi", "≈ 3.62759872847 ± 1e-9"), ("x^2;1;0", "-1/3"), ("sin(x)/x;0;1", "≈ 0.946083070367 ± 1e-9"),
            // plusieurs changements de signe entre les bornes, et des pôles au milieu
            ("|sin(x)|;0;2pi", "4"), ("|sin(2x)|;0;pi", "2"), ("|cos(x)|;0;pi", "2"), ("|sin(x)|;0;3pi/2", "3"), ("|sin(x)|^3;0;2pi", "8/3"), ("|sin(x)|;-pi;pi", "4"), ("|x^3-x|;-2;2", "5"),
            ("tan(x);0;pi", "?"), ("1/cos(x)^2;0;pi", "?"), ("1/(x-1)^2;0;2", "?"), ("ln(|x-1|);0;2", "-2")],
            &|s| { let v: Vec<_> = s.split(';').collect(); match integre::integrale(&l(v[0]), "x", &l(v[1]), &l(v[2])) { None => "?".into(), Some(i) => match i.exact { Some(e) => t(&e), None => { assert!(i.erreur < 1e-9, "{s} {:?} {} {}", i.primitive, i.valeur, i.erreur); format!("≈ {} ± 1e-9", ecriture::decimal(i.valeur, 12)) } } } });
    }
    #[test]
    fn equations() {
        table("resous", &[("x^2-3x+1=0", "(3 - sqrt(5))/2 ; (3 + sqrt(5))/2"), ("x^2+1=0", "aucune"), ("2x+3=7", "2"), ("x^3-6x^2+11x-6=0", "1 ; 2 ; 3"), ("x^4-5x^2+4=0", "-2 ; -1 ; 1 ; 2"), ("x^4-3x^2+1=0", "-(1 + sqrt(5))/2 ; (1 - sqrt(5))/2 ; (sqrt(5) - 1)/2 ; (1 + sqrt(5))/2"), ("e^(2x)-3e^x+2=0", "0 ; ln(2)"), ("ln(x)+ln(x+1)=ln(6)", "2"), ("ln(x)^2-1=0", "1/e ; e"), ("sqrt(x+1)=x-1", "3"), ("|2x-1|=3", "-1 ; 2"), ("sin(x)=1/2", "pi/6 [2*pi] ; 5*pi/6 [2*pi]"), ("cos(2x)=0", "pi/4 [pi/2]"), ("2^x=8", "3"), ("x^3=5", "5^(1/3)"), ("1/x=2", "1/2"), ("(x^2-1)/(x-1)=0", "-1"), ("x^5-x-1=0", "≈ 1.16730397826"), ("cos(x)=x", "≈ 0.739085133215"), ("a*x+b=0", "-b/a"), ("e^x=-1", "aucune"), ("x*e^x=0", "0"), ("tan(x)=1", "pi/4 [pi]"), ("cos(x)^2-cos(x)=0", "0 [2*pi] ; pi/2 [pi]"), ("sqrt(3)*sin(x)+cos(x)=1", "0 [2*pi] ; 2*pi/3 [2*pi]"), ("x=x", "toutes"), ("e^x=3", "ln(3)"), ("x-sqrt(x)-2=0", "4"), ("2sin(x)^2+3cos(x)-3=0", "-pi/3 [2*pi] ; 0 [2*pi] ; pi/3 [2*pi]"), ("ln(x)=2", "e^2"), ("ln(2x-1)=0", "1"), ("9^x-3^x-6=0", "1")],
            &|s| { let (a, b) = s.split_once('=').unwrap(); let r = resous::resous(&l(a), &l(b), "x"); if r.toutes { return "toutes".into(); } if r.solutions.is_empty() { return if r.exact { "aucune".into() } else { "?".into() }; } r.solutions.iter().zip(&r.periodes).map(|(s, p)| match (s, p) { (expr::E::R(x), _) => format!("≈ {}", ecriture::decimal(*x, 12)), (s, Some(p)) => format!("{} [{}]", t(s), t(p)), (s, None) => t(s) }).collect::<Vec<_>>().join(" ; ") });
    }
    #[test]
    fn equations_differentielles() {
        table("equadiff", &[("y'=2y+1;", "K*e^(2*x) - 1/2"), ("y'=2y+1;0:0:1", "3*e^(2*x)/2 - 1/2"), ("y'+y=x;0:0:0", "x + e^(-x) - 1"), ("y''+4y=0;0:0:1;1:0:0", "cos(2*x)"), ("y''-3y'+2y=0;0:0:0;1:0:1", "e^(2*x) - e^x"), ("y''+2y'+y=0;0:0:1;1:0:0", "(x + 1)*e^(-x)"), ("y''+2y'+5y=0;0:0:0;1:0:2", "e^(-x)*sin(2*x)"), ("y''+y=x;0:0:0;1:0:0", "x - sin(x)"), ("y'=x*y;0:0:1", "e^(x^2/2)"), ("y'=y^2;0:0:1", "-1/(x - 1)"), ("y''=-9.8;0:0:10;1:0:0", "10 - 49*x^2/10"), ("y''+y=cos(x);0:0:0;1:0:0", "x*sin(x)/2"), ("y'-y=e^x;0:0:0", "x*e^x"), ("y'=y*(1-y);0:0:0.5", "e^x/(e^x + 1)")],
            &|s| { let mut p = s.split(';'); let (a, b) = p.next().unwrap().split_once('=').unwrap(); let eq = equadiff::lit(&l(a), &l(b)).unwrap(); let c: Vec<_> = p.filter(|x| !x.is_empty()).map(|c| { let v: Vec<_> = c.split(':').collect(); (v[0].parse().unwrap(), l(v[1]), l(v[2])) }).collect(); let Some(g) = equadiff::generale(&eq) else { return "?".into() }; if c.is_empty() { return t(&g); } equadiff::particuliere(&eq, &g, &c).map_or_else(|| format!("? générale {}", t(&g)), |e| t(&e)) });
        // Sans formule exacte, le calcul numérique répond : le pendule rend sa période connue.
        let q = equadiff::lit(&l("y''"), &l("-sin(y)")).unwrap(); let r = equadiff::numerique(&q, &[(0, l("0"), l("pi/2")), (1, l("0"), l("0"))], &[7.416_298_709_205_487, -7.416_298_709_205_487], 1e-11).unwrap(); assert!(r.iter().all(|y| (y - std::f64::consts::FRAC_PI_2).abs() < 1e-8), "{r:?}");
    }
    #[test]
    fn programme() {
        let r = commande::programme("f(x) = x^3 - 3x\ndf(x) = derive(f(x), x)\nR = resous(df = 0, x)\nA = integre(f(x), x, 0, 1)\nA(a) = integre(f(x), x, 0, a)\nL = limite(sin(x)/x, x, 0)\ng(x)=x+\nB = 2A(2)+1\ntaylor(e^x, x, 0, 2)\nequadiff(y'=-y, y(0)=1)\nintegre(e^(x^2),x,0,1)\nresous(cos(x)=x,x)\nlimite(1/x, x, 0, droite)\nderive(sin)\nf(2)\nvaleur(pi)");
        for x in r.split("},{") { println!("{x}"); }
        for m in ["\"texte\":\"3*x^2 - 3\"", "\"texte\":\"-5/4\"", "\"latex\":\"-1\"", "\"texte\":\"a^4/4 - 3*a^2/2\"", "\"erreur\":", "\"texte\":\"e^(-x)\"", "1.46265174590718", "\"texte\":\"inf\"", "\"texte\":\"2\"", "\"texte\":\"-3\""] { assert!(r.contains(m), "{m}"); }
    }
}
