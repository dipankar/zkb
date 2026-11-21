//! Research workflow command implementations

use anyhow::{anyhow, Result};
use zkb_lib::zkb_core::research::{ResearchStatus, SourceMetadata};
use zkb_lib::zkb_notes::ResearchService;
use zkb_lib::zkb_storage::Vault;

use crate::cli::ResearchCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: ResearchCommands, output: &Output) -> Result<()> {
    let service = ResearchService::new(vault);

    match action {
        ResearchCommands::Status { note, status } => {
            let status: ResearchStatus = status
                .parse()
                .map_err(|e: String| anyhow!(e))?;

            let meta = service.set_status(&note, status)?;

            if output.is_json() {
                output.data(&meta);
            } else {
                output.success(&format!(
                    "Set {} status to {}",
                    note,
                    meta.research_status
                ));
            }
        }

        ResearchCommands::Archive { note, undo } => {
            let meta = service.set_archived(&note, !undo)?;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "archived": !undo,
                    "note": note
                }));
            } else if undo {
                output.success(&format!("Unarchived {}", note));
            } else {
                output.success(&format!("Archived {}", note));
            }

            let _ = meta; // suppress unused warning
        }

        ResearchCommands::Pipeline => {
            let stats = service.pipeline_stats()?;

            if output.is_json() {
                output.data(&stats);
            } else {
                println!("Research Pipeline:\n");
                println!("  Unread:    {}", stats.unread);
                println!("  Reading:   {}", stats.reading);
                println!("  Processed: {}", stats.processed);
                println!("  Verified:  {}", stats.verified);
                println!("  Archived:  {}", stats.archived);
                println!("  ─────────────");
                println!("  Total:     {}", stats.total);
            }
        }

        ResearchCommands::List { status, archived } => {
            let notes = if archived {
                service.list_archived()?
            } else if let Some(status_str) = status {
                let status: ResearchStatus = status_str
                    .parse()
                    .map_err(|e: String| anyhow!(e))?;
                service.list_by_status(status)?
            } else {
                // Default to showing all unread
                service.list_by_status(ResearchStatus::Unread)?
            };

            if output.is_json() {
                output.data(&notes);
            } else {
                if notes.is_empty() {
                    println!("No notes found");
                } else {
                    println!("Notes ({}):\n", notes.len());
                    for note in &notes {
                        println!("  {} - {}", note.slug, note.title);
                        if !note.tags.is_empty() {
                            let tags: Vec<String> = note.tags.iter().map(|t| format!("#{}", t)).collect();
                            println!("    {}", tags.join(" "));
                        }
                    }
                }
            }
        }

        ResearchCommands::Citing { note } => {
            let citing = service.get_citing_notes(&note)?;

            if output.is_json() {
                output.data(&citing);
            } else {
                if citing.is_empty() {
                    println!("No notes cite {}", note);
                } else {
                    println!("Notes citing {} ({}):\n", note, citing.len());
                    for c in &citing {
                        println!("  {} - {}", c.source_slug, c.source_title);
                        if let Some(ctx) = &c.context {
                            println!("    \"{}\"", ctx);
                        }
                    }
                }
            }
        }

        ResearchCommands::Citations { note } => {
            let citations = service.get_citations(&note)?;

            if output.is_json() {
                output.data(&citations);
            } else {
                if citations.is_empty() {
                    println!("{} has no citations", note);
                } else {
                    println!("Citations in {} ({}):\n", note, citations.len());
                    for c in &citations {
                        let status = if c.resolved { "✓" } else { "?" };
                        let title = c.target_title.as_deref().unwrap_or(&c.target_slug);
                        println!("  [{}] [[^{}]] - {}", status, c.target_slug, title);
                        if let Some(ctx) = &c.context {
                            println!("    \"{}\"", ctx);
                        }
                    }
                }
            }
        }

        ResearchCommands::SetSource {
            note,
            url,
            authors,
            date,
            confidence,
            reliability,
        } => {
            let mut source = SourceMetadata::default();

            if let Some(url) = url {
                source.url = Some(url);
            }
            if let Some(authors_str) = authors {
                source.authors = SourceMetadata::parse_authors(&authors_str);
            }
            if let Some(date) = date {
                source.date = Some(date);
            }
            if let Some(conf) = confidence {
                source.confidence = Some(conf.clamp(1, 5));
            }
            if let Some(rel) = reliability {
                source.reliability = Some(rel.clamp(1, 5));
            }

            let meta = service.set_source_metadata(&note, source)?;

            if output.is_json() {
                output.data(&meta.source);
            } else {
                output.success(&format!("Updated source metadata for {}", note));

                if let Some(url) = &meta.source.url {
                    println!("  URL: {}", url);
                }
                if !meta.source.authors.is_empty() {
                    println!("  Authors: {}", meta.source.authors.join(", "));
                }
                if let Some(date) = &meta.source.date {
                    println!("  Date: {}", date);
                }
                if let Some(conf) = meta.source.confidence {
                    println!("  Confidence: {}/5", conf);
                }
                if let Some(rel) = meta.source.reliability {
                    println!("  Reliability: {}/5", rel);
                }
            }
        }
    }

    Ok(())
}
