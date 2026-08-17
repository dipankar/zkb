//! Backlinks command

use anyhow::Result;

use zkb_ops::crud::NoteService;
use zkb_storage::Vault;

use crate::output::Output;

pub fn run(vault: &Vault, note: &str, with_context: bool, output: &Output) -> Result<()> {
    let service = NoteService::new(vault);
    let backlinks = service.backlinks(note)?;

    if output.is_json() {
        let data: Vec<_> = backlinks
            .iter()
            .map(|b| {
                serde_json::json!({
                    "source_id": b.source_id,
                    "source_slug": b.source_slug,
                    "source_title": b.source_title,
                    "context": b.context
                })
            })
            .collect();

        output.data(&data);
    } else {
        println!("Backlinks to '{}':\n", note);

        if backlinks.is_empty() {
            println!("  No backlinks found.");
        } else {
            for backlink in &backlinks {
                println!("  {} - {}", backlink.source_slug, backlink.source_title);

                if with_context {
                    if let Some(ctx) = &backlink.context {
                        println!("    > {}", ctx.trim());
                    }
                }
            }
        }
    }

    Ok(())
}
