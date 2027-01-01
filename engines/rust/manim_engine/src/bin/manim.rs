//! Outil en ligne de commande : contrôle une scène, mesure ses images et en tire des SVG.
//!   manim scene.py                       contrôle, durée, étapes, avis
//!   manim scene.py --images dossier [n]  n images réparties sur la durée (8 par défaut)
//!   manim scene.py --a 1.5,3 dossier     images à ces instants
//!   manim scene.py --mesure              temps de calcul de chaque image à 60 i/s
//!   manim scene.py --dits                ce que « print » écrit, et rien d'autre
//!   manim --couverture                   part de la documentation officielle prise en charge
//!   manim --reference [guide.md]         la référence de doc/guides/MANIM.md, affichée ou mise à jour
use manim_engine::{Film, couleurs::Theme, objets::catalogue, rendu::svg::svg};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let sombre = a.iter().any(|x| x == "--sombre");
    let a: Vec<&str> = a.iter().map(String::as_str).filter(|x| *x != "--sombre").collect();
    if a.first() == Some(&"--couverture") {
        let (oui, non) = catalogue::couverture();
        println!("{} classes sur {} ({:.0} %)\nabsentes : {}", oui.len(), oui.len() + non.len(), 100.0 * oui.len() as f64 / (oui.len() + non.len()) as f64, non.join(", "));
        return;
    }
    if a.first() == Some(&"--reference") {
        let Some(guide) = a.get(1) else { println!("{}", catalogue::reference()); return };
        let s = std::fs::read_to_string(guide).expect("guide");
        let (debut, fin) = ("<!-- reference:debut -->\n", "<!-- reference:fin -->");
        let (Some(i), Some(j)) = (s.find(debut), s.find(fin)) else { eprintln!("{guide} : repères de la référence introuvables"); std::process::exit(1) };
        std::fs::write(guide, format!("{}\n{}\n\n{}", &s[..i + debut.len()], catalogue::reference(), &s[j..])).expect("écriture du guide");
        return;
    }
    let Some(chemin) = a.first() else { eprintln!("usage : manim scene.py [--images dossier [n] | --a t,t dossier | --mesure] [--sombre]"); std::process::exit(2) };
    let source = std::fs::read_to_string(chemin).unwrap_or_else(|e| { eprintln!("{chemin} : {e}"); std::process::exit(2) });
    let t0 = Instant::now();
    let mut f = Film::ouvre(&source, if sombre { Theme::Sombre } else { Theme::Clair }).unwrap_or_else(|e| { eprintln!("{chemin}, {e}"); std::process::exit(1) });
    if a.get(1) == Some(&"--dits") { for (_, m) in f.avis() { if let Some(s) = m.strip_prefix("print : ") { println!("{s}"); } } return; }
    println!("{chemin} : {:.2} s, {} moments, {} objets, ouverte en {:.1} ms", f.duree, f.moments(), f.objets(), t0.elapsed().as_secs_f64() * 1e3);
    for (t, s) in f.etapes() { println!("  {t:6.2} s  {s}"); }
    for (l, m) in f.avis() { println!("  avis, ligne {l} : {m}"); }
    let fin = f.duree;
    let mut ecrit = |instants: Vec<f64>, d: &str| {
        std::fs::create_dir_all(d).expect("dossier");
        for (i, t) in instants.into_iter().enumerate() {
            let s = f.pose(t, 960.0).map(svg).unwrap_or_else(|e| { eprintln!("à {t:.2} s, {e}"); std::process::exit(1) });
            std::fs::write(format!("{d}/{i:02}.svg"), s).expect("écriture");
        }
    };
    match a.get(1) {
        Some(&"--images") => { let n: usize = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(8); let d = a.get(2).expect("dossier"); ecrit((0..n).map(|i| fin * (i as f64 + 1.0) / n as f64).collect(), d); }
        Some(&"--a") => ecrit(a[2].split(',').filter_map(|x| x.parse().ok()).collect(), a.get(3).expect("dossier")),
        Some(&"--mesure") => {
            let n = (f.duree * 60.0) as usize;
            let (mut l, mut taille) = (Vec::with_capacity(n), 0);
            for i in 0..=n { let t = Instant::now(); let im = f.pose(i as f64 / 60.0, 960.0).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) }); taille = taille.max(im.flux.len()); l.push(t.elapsed().as_secs_f64() * 1e3); }
            l.sort_by(f64::total_cmp);
            println!("{} images : médiane {:.3} ms, p95 {:.3} ms, max {:.3} ms ; {} Ko au plus par image", l.len(), l[l.len() / 2], l[l.len() * 95 / 100], l[l.len() - 1], taille * 4 / 1024);
        }
        _ => {}
    }
}
