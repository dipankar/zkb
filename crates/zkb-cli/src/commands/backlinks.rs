//! `zkb -T <tenant> backlinks` — thin adapter over `zkb_lib::actions::backlinks`.

use anyhow::Result;

use zkb_lib::actions::{self, BacklinksArgs};
use zkb_lib::zkb_storage::Vault;

use crate::output::Output;

pub fn run(vault: &Vault, note: &str, with_context: bool, output: &Output) -> Result<()> {
    let result = actions::backlinks(
        vault,
        BacklinksArgs {
            identifier: note.to_string(),
        },
    )?;

    if output.is_json() {
        output.data(&result.backlinks);
    } else {
        println!("Backlinks to '{}':\n", result.identifier);
        if result.backlinks.is_empty() {
            println!("  No backlinks found.");
        } else {
            for backlink in &result.backlinks {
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
