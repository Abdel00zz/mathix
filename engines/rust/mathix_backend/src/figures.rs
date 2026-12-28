//! POST /api/figure-engine : statistiques de tirages uniquement.
//! Aucun texte de figure, identifiant de session ni programme à interpréter.
use axum::body::Bytes;
use axum::http::StatusCode;
use axum::response::Response;
use serde::Deserialize;
use serde_json::json;

use super::{offload, json_response};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Experience {
    n: u32,
    k: u32,
    mode: Mode,
    seuil: u32,
    essais: u32,
    graine: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode { Remise, Successif, Simultane }

pub(super) async fn simule(body: Bytes) -> Response {
    let Ok(e) = serde_json::from_slice::<Experience>(&body) else {
        return json_response(StatusCode::BAD_REQUEST, &json!({"error":"Expérience incorrecte"}), &[]);
    };
    offload(move || {
        let mode = match e.mode {
            Mode::Remise => 0,
            Mode::Successif => 1,
            Mode::Simultane => 2,
        };
        let params = [e.n,e.k,mode,e.seuil,e.essais,e.graine].map(f64::from);
        let Some(r) = figure_engine::experience::calcule(&params) else {
            return json_response(StatusCode::BAD_REQUEST, &json!({"error":"Expérience hors limites"}), &[]);
        };
        let largeur = e.k as usize + 1;
        let (loi, observations) = r[1..].split_at(largeur);
        let etapes: Vec<_> = observations.chunks_exact(largeur).collect();
        json_response(StatusCode::OK, &json!({
            "cardinal":r[0], "favorables":loi, "etapes":etapes, "moteur":"rust"
        }), &[])
    }).await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn repond_et_refuse_les_requetes_invalides() {
        let q = json!({"n":4,"k":2,"mode":"simultane","seuil":2,"essais":123,"graine":42});
        let rep=simule(Bytes::from(q.to_string())).await;
        assert_eq!(rep.status(),StatusCode::OK);
        let bytes=axum::body::to_bytes(rep.into_body(),4096).await.unwrap();
        let r:serde_json::Value=serde_json::from_slice(&bytes).unwrap();
        assert_eq!(r["favorables"],json!([1.0,4.0,1.0]));
        assert_eq!(r["etapes"].as_array().unwrap().len(),32);
        for key in ["essais","k","mode","autre"] {
            let mut invalide=q.clone();
            invalide[key]=json!(500000);
            let rep=simule(Bytes::from(invalide.to_string())).await;
            assert_eq!(rep.status(),StatusCode::BAD_REQUEST);
        }
    }
}
