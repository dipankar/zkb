//! Server setup and configuration

use std::net::SocketAddr;

use axum::{Router, extract::DefaultBodyLimit};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use zkb_storage::Vault;

use crate::routes;
use crate::state::AppState;

/// Maximum attachment upload size: 100 MiB.
const MAX_BODY_SIZE: usize = 100 * 1024 * 1024;

/// Run the HTTP server.
///
/// # Arguments
/// * `cors_origins` — If `Some`, enables CORS restricted to the listed origins.
///   If the list is empty, CORS is disabled. If `None`, CORS is disabled.
pub async fn run_server(
    vault: Vault,
    bind: &str,
    port: u16,
    cors_origins: Option<&[String]>,
) -> std::io::Result<()> {
    // Initialize tracing subscriber if not already set.
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .try_init();

    let state = AppState::new(vault);

    let mut app = Router::new()
        .merge(routes::api_routes())
        .layer(DefaultBodyLimit::max(MAX_BODY_SIZE))
        .layer(TraceLayer::new_for_http())
        .with_state(std::sync::Arc::new(state));

    if let Some(origins) = cors_origins {
        if !origins.is_empty() {
            let layer = if origins.len() == 1 && origins[0] == "*" {
                CorsLayer::new()
                    .allow_origin(Any)
                    .allow_methods(Any)
                    .allow_headers(Any)
            } else {
                let allowed: Vec<_> = origins
                    .iter()
                    .filter_map(|o| o.parse::<axum::http::HeaderValue>().ok())
                    .collect();
                CorsLayer::new()
                    .allow_origin(allowed)
                    .allow_methods(Any)
                    .allow_headers(Any)
            };
            app = app.layer(layer);
        }
    }

    let addr: SocketAddr = format!("{}:{}", bind, port).parse().map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("Invalid address: {}", e),
        )
    })?;

    tracing::info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await
}
