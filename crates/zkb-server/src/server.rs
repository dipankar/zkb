//! Server setup and configuration

use std::net::SocketAddr;

use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use zkb_storage::Vault;

use crate::routes;
use crate::state::AppState;

/// Run the HTTP server
pub async fn run_server(vault: Vault, bind: &str, port: u16, cors: bool) -> std::io::Result<()> {
    let state = AppState::new(vault);

    let mut app = Router::new()
        .merge(routes::api_routes())
        .layer(TraceLayer::new_for_http())
        .with_state(std::sync::Arc::new(state));

    if cors {
        app = app.layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        );
    }

    let addr: SocketAddr = format!("{}:{}", bind, port).parse().map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("Invalid address: {}", e))
    })?;

    tracing::info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await
}
