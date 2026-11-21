//! Serve command

use anyhow::Result;

use zkb_lib::zkb_server::run_server;
use zkb_lib::zkb_storage::Vault;

pub async fn run(vault: Vault, bind: &str, port: u16, cors: bool) -> Result<()> {
    println!("Starting zkb server on {}:{}", bind, port);
    println!("Press Ctrl+C to stop\n");

    if cors {
        println!("CORS enabled for all origins");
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

    run_server(vault, bind, port, cors).await?;

    Ok(())
}
