//! Health command

use anyhow::Result;

use zkb_ops::HealthService;
use zkb_storage::Vault;

use crate::output::Output;

pub fn run(vault: &Vault, score_only: bool, output: &Output) -> Result<()> {
    let service = HealthService::new(vault);
    let report = service.check_all()?;

    if score_only {
        if output.is_json() {
            println!("{}", serde_json::json!({ "score": report.score }));
        } else {
            println!("{}", report.score);
        }
        return Ok(());
    }

    if output.is_json() {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    // Human-readable output
    println!("=== Zettelkasten Health Report ===");
    println!("Score: {}/100\n", report.score);

    if !report.stale_fleeting.is_empty() {
        println!("Stale Fleeting Notes:");
        for s in &report.stale_fleeting {
            println!("  WARNING: \"{}\" ({} days old) - process or discard", s.note.slug, s.age_days);
        }
        println!();
    }

    if !report.unlinked_permanent.is_empty() {
        println!("Unlinked Permanent Notes:");
        for n in &report.unlinked_permanent {
            println!("  WARNING: \"{}\" - no outgoing links", n.slug);
        }
        println!();
    }

    if !report.orphans.is_empty() {
        println!("Orphan Notes:");
        for n in &report.orphans {
            println!("  INFO: \"{}\" - no links in either direction", n.slug);
        }
        println!();
    }

    if !report.literature_without_source.is_empty() {
        println!("Literature Notes Without Sources:");
        for n in &report.literature_without_source {
            println!("  WARNING: \"{}\" - no source URL or authors", n.slug);
        }
        println!();
    }

    if !report.atomicity_violations.is_empty() {
        println!("Atomicity Violations:");
        for v in &report.atomicity_violations {
            println!("  INFO: \"{}\" - {} words (limit: {})", v.note.slug, v.word_count, v.limit);
        }
        println!();
    }

    // Connectivity stats
    let c = &report.connectivity;
    println!("Connectivity Stats:");
    println!("  Total notes: {}", c.total_notes);
    println!("  Total links: {}", c.total_links);
    println!("  Avg links/note: {:.1}", c.avg_links_per_note);
    println!("  Connectivity ratio: {:.0}%", c.connectivity_ratio * 100.0);

    if !c.notes_by_type.is_empty() {
        print!("  Notes by type:");
        for (t, count) in &c.notes_by_type {
            print!(" {}={}", t, count);
        }
        println!();
    }

    Ok(())
}
