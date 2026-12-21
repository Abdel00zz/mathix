use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use mathix_backend::{build_router, resolve_project_root, BackendState};

#[tokio::main]
async fn main() {
    let root_dir = resolve_project_root();
    let ephemeral = std::env::var("MATHIX_EPHEMERAL")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    let data_dir = if ephemeral {
        None
    } else {
        Some(
            std::env::var("MATHIX_DATA_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|_| root_dir.join(".data")),
        )
    };

    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000);
    let addr: SocketAddr = format!("{host}:{port}")
        .parse()
        .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], port)));

    let state = Arc::new(BackendState::new(root_dir, data_dir));
    let app = build_router(state);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|e| panic!("Impossible d'écouter sur {addr} : {e}"));
    let bound = listener.local_addr().unwrap_or(addr);
    println!("Mathix Rust backend listening on http://{bound}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("Erreur fatale du serveur Rust Mathix");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    // Les hébergeurs arrêtent un service par SIGTERM, pas par Ctrl+C.
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = term => {}
    }
}
