//! Serve command

use anyhow::Result;

use zkb_lib::zkb_server::run_server;
use zkb_lib::zkb_storage::Vault;

pub async fn run(
    vault: Vault,
    bind: &str,
    port: u16,
    cors: bool,
    cors_origin: Vec<String>,
) -> Result<()> {
    // Ensure tracing subscriber is initialized for the server.
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .try_init();

    println!("Starting zkb server on {}:{}", bind, port);
    println!("Press Ctrl+C to stop\n");

    let origins = if cors {
        if cors_origin.is_empty() {
            tracing::warn!("CORS enabled without explicit --cors-origin; allowing all origins");
            Some(vec!["*".to_string()])
        } else {
            Some(cors_origin)
        }
    } else {
        None
    };

    if origins.is_some() {
        println!("CORS enabled");
    }

    println!("API endpoints:");
    println!("  GET    /api/health      - Health check");
    println!("  GET    /api/notes       - List notes");
    println!("  POST   /api/notes       - Create note");
    println!("  GET    /api/notes/:id   - Get note");
    println!("  DELETE /api/notes/:id   - Delete note");
    println!("  GET    /api/search?q=   - Search notes");
    println!("  GET    /api/stats       - Vault statistics");
    println!();

    let origins_ref = origins.as_ref().map(|v| v.as_slice());
    run_server(vault, bind, port, origins_ref).await?;

    Ok(())
}
