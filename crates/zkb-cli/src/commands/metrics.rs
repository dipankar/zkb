//! `zkb -T <tenant> metrics …` — thin adapter over `zkb_lib::actions::metrics_compute`.

use anyhow::Result;

use zkb_lib::actions;
use zkb_lib::zkb_storage::Vault;

use crate::cli::MetricsCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: MetricsCommands, output: &Output) -> Result<()> {
    let metrics = actions::metrics_compute(vault)?.centrality;

    match action {
        MetricsCommands::Compute => {
            if output.is_json() {
                output.data(&metrics);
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
            let found = metrics
                .iter()
                .find(|m| m.slug == note || m.note_id == note);
            match found {
                Some(m) if output.is_json() => output.data(m),
                Some(m) => {
                    println!("=== Metrics: {} ===", m.title);
                    println!("  In-degree:  {}", m.degree_in);
                    println!("  Out-degree: {}", m.degree_out);
                    println!("  PageRank:   {:.6}", m.pagerank);
                    if let Some(c) = m.cluster_id {
                        println!("  Cluster:    {}", c);
                    }
                }
                None => output.error(&format!("Note not found: {}", note)),
            }
        }
    }

    Ok(())
}
