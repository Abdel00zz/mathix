//! Mesures de rendu sur les vraies données (`public/data`), hors CI :
//! `cargo test -p mathix_frontend --release bench_ -- --ignored --nocapture`.

use crate::App;
use serde_json::{json, Value};
use std::time::Instant;

fn public_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../public")
}

/// Démarre l'application sur `hash` et sert chaque `fetch` depuis le disque jusqu'au
/// rendu final. Renvoie (temps du dernier rendu, taille HTML montée).
fn drive(hash: &str) -> (f64, usize) {
    let root = public_root();
    let mut app = App::new();
    let mut res = app.handle("init", &json!({
        "isAdmin": false, "rootPrefix": "/", "hash": hash, "prefersDark": false,
        "viewportWidth": 1280,
        "storage": { "mathplus:profile": "{\"classId\":\"2eme-bac-sc-ex\",\"lang\":\"fr\",\"freeMode\":true}" },
        "session": {}, "now": 1000
    }));
    let mut last_ms = 0.0;
    let mut html_len = 0;
    let mut queue: std::collections::VecDeque<String> = Default::default();
    for _ in 0..60 {
        for e in res["effects"].as_array().into_iter().flatten() {
            if e["type"] == "fetch" {
                if let Some(id) = e["id"].as_str() { queue.push_back(id.to_string()); }
            }
            if e["type"] == "mount" {
                html_len = e["html"].as_str().map_or(0, str::len);
                if let Ok(dir) = std::env::var("BENCH_DUMP") {
                    let name: String = hash.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
                    let _ = std::fs::write(format!("{dir}/{name}.html"), e["html"].as_str().unwrap_or(""));
                }
            }
        }
        let Some(id) = queue.pop_front() else { break };
        let data: Value = std::fs::read_to_string(root.join(&id)).ok()
            .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        let t = Instant::now();
        res = app.handle("fetch-result", &json!({ "id": id, "ok": !data.is_null(), "data": data, "now": 1100 }));
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if res["effects"].as_array().into_iter().flatten().any(|e| e["type"] == "mount") { last_ms = ms; }
    }
    (last_ms, html_len)
}

fn bench(label: &str, hash: &str) {
    let _ = drive(hash); // échauffement
    let mut best = f64::MAX;
    let mut size = 0;
    let reps: usize = std::env::var("BENCH_REPS").ok().and_then(|v| v.parse().ok()).unwrap_or(15);
    for _ in 0..reps {
        let (ms, len) = drive(hash);
        best = best.min(ms);
        size = len;
    }
    println!("{label:<28} rendu {best:>7.2} ms   HTML {:>6} Ko", size / 1024);
}

#[test]
#[ignore]
fn bench_render_pages() {
    bench("tableau de bord", "#/eleve/2eme-bac-sc-ex");
    bench("fiche continuité", "#/eleve/2eme-bac-sc-ex/revision/continuite/data/2eme-bac-sc-ex/continuite/revisions/fiche_continuite_cours.json");
    bench("fiche dérivation", "#/eleve/2eme-bac-sc-ex/revision/derivation-etude-fonctions/data/2eme-bac-sc-ex/derivation-etude-fonctions/revisions/fiche_derivation_etude_fonctions_cours.json");
    bench("fiche suites", "#/eleve/2eme-bac-sc-ex/revision/suites/data/2eme-bac-sc-ex/suites/revisions/fiche_suites_cours.json");
}
