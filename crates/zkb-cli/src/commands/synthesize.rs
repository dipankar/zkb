//! `zkb -T <tenant> synthesize …` — thin adapter over the `actions::synthesize_*` family.

use anyhow::Result;

use zkb_lib::actions::{self, SynthesizeGapsArgs, SynthesizeWalkArgs};
use zkb_lib::zkb_storage::Vault;

use crate::cli::SynthesizeCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: SynthesizeCommands, output: &Output) -> Result<()> {
    match action {
        SynthesizeCommands::Gaps { min_tags } => {
            let gaps = actions::synthesize_gaps(
                vault,
                SynthesizeGapsArgs {
                    min_shared_tags: min_tags,
                },
            )?
            .suggestions;
            if output.is_json() {
                output.data(&gaps);
                return Ok(());
            }
            if gaps.is_empty() {
                println!("No semantic gaps found.");
                return Ok(());
            }
            println!("=== Semantic Gap Suggestions ===\n");
            for g in &gaps {
                println!("  {} <-> {}", g.source.slug, g.target.slug);
                println!("    Reason: {}", g.reason);
                println!();
            }
        }

        SynthesizeCommands::Transitive => {
            let suggestions = actions::synthesize_transitive(vault)?.suggestions;
            if output.is_json() {
                output.data(&suggestions);
                return Ok(());
            }
            if suggestions.is_empty() {
                println!("No transitive connections found.");
                return Ok(());
            }
            println!("=== Transitive Connection Suggestions ===\n");
            for s in &suggestions {
                println!("  {} -> {}", s.source.slug, s.target.slug);
                println!("    {}", s.reason);
                println!();
            }
        }

        SynthesizeCommands::Walk { start, steps } => {
            let walk = actions::synthesize_walk(
                vault,
                SynthesizeWalkArgs { start, steps },
            )?
            .walk;
            if output.is_json() {
                output.data(&walk);
                return Ok(());
            }
            if walk.is_empty() {
                println!("Empty vault - no notes to walk.");
                return Ok(());
            }
            println!("=== Random Walk ({} steps) ===\n", walk.len() - 1);
            for step in &walk {
                let prefix = if step.was_random_restart { "~ " } else { "-> " };
                let link = step.link_type.as_deref().unwrap_or("start");
                println!("  {} [{}] {} ({})", prefix, link, step.note.title, step.note.slug);
            }
        }

        SynthesizeCommands::Tags => {
            let analysis = actions::synthesize_tags(vault)?.analysis;
            if output.is_json() {
                output.data(&analysis);
                return Ok(());
            }
            println!("=== Tag Co-occurrence Analysis ===");
            println!("Total tags: {}\n", analysis.total_tags);
            if analysis.cooccurrences.is_empty() {
                println!("No tag co-occurrences found.");
            } else {
                println!("Top co-occurring pairs:");
                for c in &analysis.cooccurrences {
                    println!("  {} + {} ({}x)", c.tag1, c.tag2, c.count);
                }
            }
        }

        SynthesizeCommands::Agenda => {
            let agenda = actions::synthesize_agenda(vault)?.agenda;
            if output.is_json() {
                output.data(&agenda);
                return Ok(());
            }
            println!(
                "=== Synthesis Agenda (Health: {}/100) ===\n",
                agenda.health_score
            );
            if !agenda.stale_notes.is_empty() {
                println!("Stale Fleeting Notes ({}):", agenda.stale_notes.len());
                for s in &agenda.stale_notes {
                    println!("  - {} ({} days)", s.note.slug, s.age_days);
                }
                println!();
            }
            if !agenda.gaps.is_empty() {
                println!("Semantic Gaps ({}):", agenda.gaps.len());
                for g in agenda.gaps.iter().take(5) {
                    println!("  - {} <-> {} ({})", g.source.slug, g.target.slug, g.reason);
                }
                println!();
            }
            if !agenda.transitive.is_empty() {
                println!("Transitive Connections ({}):", agenda.transitive.len());
                for t in agenda.transitive.iter().take(5) {
                    println!("  - {} -> {} ({})", t.source.slug, t.target.slug, t.reason);
                }
                println!();
            }
            if !agenda.exploration_opportunities.is_empty() {
                println!(
                    "Exploration Opportunities ({}):",
                    agenda.exploration_opportunities.len()
                );
                for e in agenda.exploration_opportunities.iter().take(5) {
                    println!(
                        "  - [[{}]] (referenced {}x)",
                        e.target_slug, e.reference_count
                    );
                }
            }
        }

        SynthesizeCommands::Explore => {
            let opportunities = actions::synthesize_explore(vault)?.dangling;
            if output.is_json() {
                output.data(&opportunities);
                return Ok(());
            }
            if opportunities.is_empty() {
                println!("No dangling references found.");
                return Ok(());
            }
            println!("=== Exploration Opportunities ===\n");
            for o in &opportunities {
                println!(
                    "  [[{}]] (referenced {}x)",
                    o.target_slug, o.reference_count
                );
                for r in &o.referenced_by {
                    println!("    by: {}", r.slug);
                }
                println!();
            }
        }
    }

    Ok(())
}
