//! Metrics command

use anyhow::Result;

use zkb_ops::SynthesisService;
use zkb_storage::Vault;

use crate::cli::MetricsCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: MetricsCommands, output: &Output) -> Result<()> {
    let service = SynthesisService::new(vault);

    match action {
        MetricsCommands::Compute => {
            let metrics = service.compute_centrality()?;

            if output.is_json() {
                println!("{}", serde_json::to_string_pretty(&metrics)?);
                return Ok(());
            }

            println!("Computed metrics for {} notes.\n", metrics.len());
            println!("{:<30} {:>6} {:>6} {:>10}", "Note", "In", "Out", "PageRank");
            println!("{}", "-".repeat(55));
            for m in metrics.iter().take(20) {
                println!(
                    "{:<30} {:>6} {:>6} {:>10.6}",
                    &m.slug[..m.slug.len().min(30)],
                    m.degree_in,
                    m.degree_out,
                    m.pagerank,
                );
            }
        }

        MetricsCommands::Show { note } => {
            // Compute if not already computed, then show for specific note
            let metrics = service.compute_centrality()?;
            let found = metrics.iter().find(|m| m.slug == note || m.note_id == note);

            if let Some(m) = found {
                if output.is_json() {
                    println!("{}", serde_json::to_string_pretty(m)?);
                    return Ok(());
                }

                println!("=== Metrics: {} ===", m.title);
                println!("  In-degree:  {}", m.degree_in);
                println!("  Out-degree: {}", m.degree_out);
                println!("  PageRank:   {:.6}", m.pagerank);
                if let Some(c) = m.cluster_id {
                    println!("  Cluster:    {}", c);
                }
            } else {
                output.error(&format!("Note not found: {}", note));
            }
        }
    }

    Ok(())
}
