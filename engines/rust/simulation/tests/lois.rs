//! Chaque noyau contre une loi connue : un résultat exact du cours, ou une valeur mesurée publiée.
use simulation::champ::{Bord, Chaleur, Grille, Onde, Reaction};
use simulation::corps::Corps;
use simulation::fluide::{Fluide, Vue};
use simulation::gaz::Gaz;
use simulation::quantique::{Paquet, Quantique};
use simulation::tissu::Tissu;
use simulation::{Bobine, Hasard, Noyau};
use std::f64::consts::{PI, TAU};

fn va(n: &mut dyn Noyau, pas: u64) { for k in 0..pas { n.avance(k); } }
#[track_caller]
fn pres(a: f64, b: f64, part: f64, quoi: &str) { assert!((a - b).abs() <= part * b.abs(), "{quoi} : {a} au lieu de {b}"); }

#[test]
fn troisieme_loi_de_kepler() {
    // Ellipse d'excentricité 0,5 : la période est 2π √(a³/GM), et l'orbite se referme.
    let (a, e) = (1.0f64, 0.5f64);
    let v = ((1.0 + e) / (a * (1.0 - e))).sqrt();
    let n = 20_000;
    let mut c = Corps::new(vec![[0.0; 3], [a * (1.0 - e), 0.0, 0.0]], vec![[0.0; 3], [0.0, v, 0.0]], vec![1.0, 1e-12], 1.0, 0.0, TAU / n as f64);
    let depart = c.mesure("energy").unwrap();
    va(&mut c, n);
    assert!((c.lieux[1][0] - 0.5).hypot(c.lieux[1][1]) < 1e-5, "{:?}", c.lieux[1]);
    va(&mut c, 9 * n);
    pres(c.mesure("energy").unwrap(), depart, 1e-6, "énergie après dix tours");
}
#[test]
fn trois_corps_dansent_en_huit() {
    // Chenciner et Montgomery, 2000 : trois masses égales se suivent sur un huit, de période 6,3259.
    let (p, v) = ([0.970_004_36, -0.243_087_53, 0.0], [-0.932_407_37, -0.864_731_46, 0.0]);
    let l = vec![p, p.map(|x: f64| -x), [0.0; 3]];
    let w = v.map(|x: f64| -x / 2.0);
    let n = 40_000;
    let mut c = Corps::new(l.clone(), vec![w, w, v], vec![1.0; 3], 1.0, 0.0, 6.325_913_98 / n as f64);
    va(&mut c, n);
    for (a, b) in c.lieux.iter().zip(&l) { assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-4, "{a:?} {b:?}"); }
}
#[test]
fn l_arbre_vaut_toutes_les_paires() {
    let mut h = Hasard(2);
    let l: Vec<[f64; 3]> = (0..3000).map(|_| [h.normal(), h.normal(), 0.3 * h.normal()]).collect();
    let mut c = Corps::new(l, vec![[0.0; 3]; 3000], vec![1.0 / 3000.0; 3000], 1.0, 0.05, 0.01);
    let e = c.ecart_arbre();
    assert!(e < 0.012, "écart moyen {e}");
}
#[test]
fn deux_charges_de_meme_signe_se_repoussent() {
    let mut c = Corps::new(vec![[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]], vec![[0.0; 3]; 2], vec![1.0; 2], 1.0, 0.0, 1e-3);
    c.charges = Some(vec![1.0, 1.0]);
    let e = c.mesure("energy").unwrap();
    va(&mut c, 20_000);
    // Très loin, toute l'énergie est devenue vitesse : 2 · ½ v² = q²/r₀ - q²/r.
    let r = c.lieux[1][0] - c.lieux[0][0];
    pres(c.vitesses[1][0], (0.5 - 1.0 / r).sqrt(), 1e-5, "vitesse finale");
    pres(c.mesure("energy").unwrap(), e, 1e-6, "énergie");
}
#[test]
fn le_gaz_suit_maxwell_et_la_loi_des_gaz() {
    let (n, t, cote, r) = (1500, 1.0, 30.0, 0.1);
    let mut g = Gaz::remplit([cote, cote, 0.0], r, n, t, 7, 0.01).unwrap();
    // Toutes les vitesses égales au départ : <v⁴>/<v²>² vaut 1. Les chocs doivent le mener à 2.
    for v in &mut g.vitesses { let a = v[1].atan2(v[0]); *v = [2f64.sqrt() * a.cos(), 2f64.sqrt() * a.sin(), 0.0]; }
    let e = g.mesure("energy").unwrap();
    va(&mut g, 4000);
    pres(g.mesure("energy").unwrap(), e, 1e-10, "énergie");
    let (mut s2, mut s4) = (0.0, 0.0);
    for _ in 0..40 { va(&mut g, 100); for v in &g.vitesses { let q = v[0] * v[0] + v[1] * v[1]; s2 += q; s4 += q * q; } }
    let m = 40.0 * n as f64;
    pres(s4 / m / (s2 / m).powi(2), 2.0, 0.03, "répartition de Maxwell");
    // Disques durs peu serrés : P S = N k T / (1 - η)².
    let eta = n as f64 * PI * r * r / (cote * cote);
    let s = (cote - 2.0 * r).powi(2);
    pres(g.pression() * s / (n as f64 * t), 1.0 / (1.0 - eta).powi(2), 0.05, "loi des gaz");
}
#[test]
fn une_chaine_pend_en_chainette() {
    let (n, demi, long) = (60usize, 1.0, 2.6);
    // Un ruban d'une maille de large, tenu aux deux bouts, parti d'un arc quelconque de la bonne longueur.
    let pas = long / n as f64;
    let mut r = (demi, 0.0f64);
    for _ in 0..60 { let a = (long / 2.0) / r.0; r.1 = r.0 * a.sin() - demi; r.0 *= 1.0 - 0.05 * r.1; }
    let place = |i: usize, j: usize| { let a = (i as f64 - n as f64 / 2.0) * pas / r.0; [r.0 * a.sin(), j as f64 * pas, r.0 * ((long / 2.0 / r.0).cos() - a.cos())] };
    let mut t = Tissu::new(n, 1, place, |i, _| i == 0 || i == n, 1e-9, 1.0 / 60.0);
    t.frein = 2.0;
    t.petits = 40;
    va(&mut t, 1200);
    let ici = |i: usize| t.lieux[2 * i];
    // La chaînette de même longueur entre les mêmes points : L = 2a sh(d/a).
    let l: f64 = (0..n).map(|i| { let (p, q) = (ici(i), ici(i + 1)); (p[0] - q[0]).hypot(p[2] - q[2]) }).sum();
    let (mut a, mut b) = (0.1, 10.0);
    for _ in 0..80 { let m = (a + b) / 2.0; if 2.0 * m * (demi / m).sinh() > l { a = m; } else { b = m; } }
    let creux = a * ((demi / a).cosh() - 1.0);
    pres(ici(0)[2] - ici(n / 2)[2], creux, 0.01, "creux de la chaînette");
    let q = ici(n / 4);
    pres(ici(0)[2] - q[2], a * ((demi / a).cosh() - (q[0] / a).cosh()), 0.02, "au quart");
}
#[test]
fn une_membrane_vibre_a_sa_frequence() {
    let n = 99;
    let g = Grille { l: n, h: n, pas: 1.0 / 100.0 };
    let mode = |c: usize| { let (i, j) = (c % n + 1, c / n + 1); (PI * i as f64 / 100.0).sin() * (PI * j as f64 / 100.0).sin() };
    // Période du premier mode d'une membrane carrée de côté 1 : 2 / (c √2).
    let periode = 2.0 / 2f64.sqrt();
    let mut o = Onde::new(g, (0..n * n).map(|c| mode(c) as f32).collect(), &[], &vec![1.0; n * n], Bord::Fixe, 0.0, periode / 100.0);
    let e = o.energie();
    let tours = (periode / o.dt).round() as u64;
    va(&mut o, 5 * tours);
    let mut s = Vec::new();
    o.sortie(&mut s);
    pres(f64::from(s[49 * n + 49]), 1.0, 2e-3, "retour après cinq périodes");
    pres(o.energie(), e, 1e-4, "énergie");
}
#[test]
fn une_onde_sort_sans_revenir() {
    let n = 120;
    let g = Grille { l: n, h: n, pas: 1.0 / 60.0 };
    let bosse = |c: usize| { let (x, y) = ((c % n) as f64 / 60.0 - 1.0, (c / n) as f64 / 60.0 - 1.0); (-(x * x + y * y) * 60.0).exp() as f32 };
    let mut o = Onde::new(g, (0..n * n).map(bosse).collect(), &[], &vec![1.0; n * n], Bord::Absorbant, 0.0, 1.0 / 60.0);
    let e = o.energie();
    let pas = (4.0 / o.dt) as u64;
    va(&mut o, pas);
    assert!(o.energie() < 0.01 * e, "il reste {}", o.energie() / e);
}
#[test]
fn la_chaleur_s_efface_comme_le_dit_fourier() {
    let n = 79;
    let g = Grille { l: n, h: n, pas: 1.0 / 80.0 };
    let mode = |c: usize| (PI * (c % n + 1) as f64 / 80.0).sin() * (PI * (c / n + 1) as f64 / 80.0).sin();
    let mut q = Chaleur::new(g, (0..n * n).map(mode).collect(), 0.1, vec![false; n * n], Bord::Fixe, 1.0 / 60.0);
    va(&mut q, 60);
    pres(q.mesure("max").unwrap(), (-0.1 * 2.0 * PI * PI).exp(), 2e-3, "décroissance du mode");
    // Isolée, la plaque garde sa chaleur et tend vers sa moyenne.
    let mut q = Chaleur::new(g, (0..n * n).map(|c| if c % n < 20 { 1.0 } else { 0.0 }).collect(), 0.5, vec![false; n * n], Bord::Libre, 1.0 / 60.0);
    let m = q.moyenne();
    va(&mut q, 600);
    pres(q.moyenne(), m, 1e-10, "chaleur totale");
    pres(q.mesure("max").unwrap(), m, 1e-6, "équilibre");
}
#[test]
fn la_reaction_dessine_des_motifs() {
    let g = Grille { l: 96, h: 96, pas: 1.0 };
    let graine = |c: usize| if (40..56).contains(&(c % 96)) && (40..56).contains(&(c / 96)) { 0.5 } else { 0.0 };
    let mut r = Reaction::new(g, (0..96 * 96).map(graine).collect(), 0.037, 0.06, 600.0);
    va(&mut r, 6000);
    let mut s = Vec::new();
    r.sortie(&mut s);
    let m = s.iter().sum::<f32>() / s.len() as f32;
    let e = (s.iter().map(|x| (x - m).powi(2)).sum::<f32>() / s.len() as f32).sqrt();
    assert!(m > 0.05 && m < 0.4 && e > 0.04, "moyenne {m}, contraste {e}");
}
#[test]
fn le_paquet_d_ondes_avance_et_s_etale() {
    let (l, h) = (240, 120);
    let g = Grille { l, h, pas: 0.1 };
    let ici = |c: usize| [(c % l) as f64 * 0.1 - 12.0, (c / l) as f64 * 0.1 - 6.0];
    let mut q = Quantique::new(g, ici, &[Paquet { centre: [-5.0, 0.0], elan: [2.0, 0.0], largeur: 0.8 }], vec![0.0; l * h], 0.004);
    let e = q.energie();
    va(&mut q, 750);
    assert!((q.norme() - 1.0).abs() < 1e-10, "probabilité {}", q.norme());
    pres(q.energie(), e, 1e-9, "énergie");
    // Sur une grille fine à une dimension : la vitesse du paquet est son élan, et sa largeur suit σ √(1 + (t / 2σ²)²).
    let g = Grille { l: 960, h: 1, pas: 0.025 };
    let ici = |c: usize| [c as f64 * 0.025 - 12.0, 0.0];
    let mut q = Quantique::new(g, ici, &[Paquet { centre: [-5.0, 0.0], elan: [2.0, 0.0], largeur: 0.8 }], vec![0.0; 960], 0.004);
    va(&mut q, 750);
    let mut s = Vec::new();
    q.sortie(&mut s);
    let p = |c: usize| f64::from(s[2 * c].powi(2) + s[2 * c + 1].powi(2)) * 0.025 * 0.025;
    let x: f64 = (0..960).map(|c| p(c) * ici(c)[0]).sum();
    let e2: f64 = (0..960).map(|c| p(c) * (ici(c)[0] - x).powi(2)).sum();
    assert!((x - 1.0).abs() < 0.01, "centre {x}");
    pres(e2.sqrt(), 0.8 * (1.0 + (3.0f64 / 1.28).powi(2)).sqrt(), 0.005, "largeur");
}
#[test]
fn une_barriere_laisse_passer_par_effet_tunnel() {
    let (l, h) = (400, 40);
    let g = Grille { l, h, pas: 0.1 };
    let ici = |c: usize| [(c % l) as f64 * 0.1 - 20.0, (c / l) as f64 * 0.1 - 2.0];
    let (elan, largeur) = (2.0f64, 2.0f64);
    let passe = |haut: f64| {
        let v = (0..l * h).map(|c| if (0.0..0.499).contains(&ici(c)[0]) { haut } else { 0.0 }).collect();
        let mut q = Quantique::new(g, ici, &[Paquet { centre: [-8.0, 0.0], elan: [elan, 0.0], largeur }], v, 0.005);
        va(&mut q, 1700);
        assert!((q.norme() - 1.0).abs() < 1e-9);
        q.part(|c| ici(c)[0] > 0.25)
    };
    // Le cours : T(k) pour une barrière de hauteur V et de largeur 0,5, moyenné sur les élans du paquet.
    let prevu = |v: f64| {
        let (mut s, mut n) = (0.0, 0.0);
        for i in 0..4000 {
            let k = 0.4 + i as f64 * 0.0008;
            let e = k * k / 2.0;
            let poids = (-2.0 * (largeur * (k - elan)).powi(2)).exp();
            let q = 2.0 * (v - e);
            let s2 = if q > 0.0 { (q.sqrt() * 0.5).sinh().powi(2) } else { -((-q).sqrt() * 0.5).sin().powi(2) };
            s += poids / (1.0 + v * v * s2 / (4.0 * e * (v - e)));
            n += poids;
        }
        s / n
    };
    for v in [3.0, 8.0] { pres(passe(v), prevu(v), 0.04, "part transmise"); }
}
#[test]
fn les_tourbillons_s_amortissent_selon_la_viscosite() {
    // Taylor et Green : dans une boîte périodique, l'énergie décroît en exp(-4 ν k² t).
    let n = 64;
    let g = Grille { l: n, h: n, pas: 1.0 };
    let k = TAU / n as f64;
    let depart = |c: usize| { let (x, y) = ((c % n) as f64 * k, (c / n) as f64 * k); [-0.04 * x.cos() * y.sin(), 0.04 * x.sin() * y.cos()] };
    let nu = 0.02;
    let mut f = Fluide::new(g, vec![false; n * n], 0.0, nu, 600.0, false, depart, Vue::Tourbillons);
    let (e, m) = (f.mesure("kinetic").unwrap(), f.mesure("mass").unwrap());
    va(&mut f, 1500);
    pres(f.mesure("kinetic").unwrap(), e * (-4.0 * nu * k * k * 1500.0).exp(), 0.01, "énergie des tourbillons");
    pres(f.mesure("mass").unwrap(), m, 1e-4, "masse");
}
#[test]
fn le_cylindre_lache_ses_tourbillons_au_bon_rythme() {
    // Allée de von Kármán, Re = 100 : le nombre de Strouhal f D / U vaut environ 0,165 dans un courant libre, un peu plus entre deux
    // bords proches.
    let (l, h, d, u) = (190usize, 110usize, 11.0, 0.1);
    let g = Grille { l, h, pas: 1.0 };
    let murs: Vec<bool> = (0..l * h).map(|c| ((c % l) as f64 - 45.0).hypot((c / l) as f64 - 55.3) <= d / 2.0).collect();
    let mut f = Fluide::new(g, murs, u, u * d / 100.0, 600.0, false, |_| [u, 0.0], Vue::Tourbillons);
    let mut portance = Vec::new();
    for k in 0..16_000 { f.avance(k); if k >= 9_000 { portance.push(f.force()[1]); } }
    let m = portance.iter().sum::<f64>() / portance.len() as f64;
    let passages: Vec<usize> = (1..portance.len()).filter(|k| portance[k - 1] < m && portance[*k] >= m).collect();
    assert!(passages.len() >= 4, "pas d'allée : {} passages", passages.len());
    let periode = (passages[passages.len() - 1] - passages[0]) as f64 / (passages.len() - 1) as f64;
    let s = d / (periode * u);
    assert!((0.155..0.2).contains(&s), "Strouhal {s}");
}
#[test]
fn chaque_noyau_se_rejoue_a_l_identique() {
    let g = Grille { l: 40, h: 30, pas: 0.1 };
    let n = g.nb();
    let bosse = |c: usize| if c == 500 { 1.0 } else { 0.0 };
    let mut h = Hasard(1);
    let nuage: Vec<[f64; 3]> = (0..300).map(|_| [h.normal(), h.normal(), h.normal()]).collect();
    let faits: Vec<Box<dyn Fn() -> Box<dyn Noyau>>> = vec![
        Box::new({ let l = nuage.clone(); move || Box::new(Corps::new(l.clone(), vec![[0.0; 3]; 300], vec![0.01; 300], 1.0, 0.1, 1.0 / 120.0)) }),
        Box::new(|| Box::new(Gaz::remplit([6.0, 4.0, 0.0], 0.08, 200, 1.0, 3, 1.0 / 240.0).unwrap())),
        Box::new(|| Box::new(Tissu::new(10, 8, |i, j| [i as f64 * 0.1, j as f64 * 0.1, 1.0], |i, j| j == 8 && i % 5 == 0, 1e-7, 1.0 / 60.0))),
        Box::new(move || { let mut o = Onde::new(g, (0..n).map(|c| bosse(c) as f32).collect(), &[], &vec![1.0; n], Bord::Absorbant, 0.1, 1.0 / 60.0); o.sources.push(simulation::champ::Source { case: 77, frequence: 2.0, amplitude: 1.0, phase: 0.0 }); Box::new(o) }),
        Box::new(move || Box::new(Chaleur::new(g, (0..n).map(bosse).collect(), 0.2, vec![false; n], Bord::Libre, 1.0 / 60.0))),
        Box::new(move || Box::new(Reaction::new(g, (0..n).map(|c| bosse(c) as f32).collect(), 0.037, 0.06, 600.0))),
        Box::new(move || Box::new(Quantique::new(g, |c| [(c % 40) as f64 * 0.1, (c / 40) as f64 * 0.1], &[Paquet { centre: [2.0, 1.5], elan: [3.0, 0.0], largeur: 0.3 }], (0..n).map(|c| if c % 40 == 30 && c / 40 != 15 { f64::INFINITY } else { 0.0 }).collect(), 0.004))),
        Box::new(move || Box::new(Fluide::new(g, (0..n).map(|c| c % 40 == 10 && (12..18).contains(&(c / 40))).collect(), 0.08, 0.02, 600.0, false, |_| [0.08, 0.0], Vue::Tourbillons))),
    ];
    for (k, f) in faits.iter().enumerate() {
        let image = |b: &mut Bobine, t: f64| { let mut s = Vec::new(); b.a(t, &mut s); s };
        let mut b = Bobine::new(f());
        let droit: Vec<Vec<f32>> = (0..60).map(|i| image(&mut b, i as f64 / 20.0)).collect();
        assert!(droit.iter().flatten().all(|x| x.is_finite()), "noyau {k}");
        assert!(droit[0] != droit[59], "noyau {k} immobile");
        for i in [40, 3, 59, 17, 0, 58] { assert_eq!(image(&mut b, i as f64 / 20.0), droit[i], "noyau {k}, image {i}"); }
        for i in [59, 11] { assert_eq!(image(&mut Bobine::new(f()), i as f64 / 20.0), droit[i], "noyau {k}, reprise {i}"); }
    }
}
