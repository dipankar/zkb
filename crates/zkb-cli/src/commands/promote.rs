//! `zkb -T <tenant> promote` — thin adapter over `zkb_lib::actions::promote`.

use anyhow::Result;

use zkb_lib::actions::{self, DiscardArgs, PromoteArgs};
use zkb_lib::zkb_storage::Vault;

use crate::output::Output;

pub fn run(
    vault: &Vault,
    note: &str,
    to: &str,
    context: Option<String>,
    discard: bool,
    output: &Output,
) -> Result<()> {
    if discard {
        let result = actions::discard(
            vault,
            DiscardArgs {
                identifier: note.to_string(),
            },
        )?;
        if result.discarded {
            output.success(&format!("Discarded fleeting note: {}", note));
        } else {
            return Err(crate::error::CliError::not_found("note", &note).into());
        }
        return Ok(());
    }

    let result = actions::promote(
        vault,
        PromoteArgs {
            identifier: note.to_string(),
            to: to.to_string(),
            context,
        },
    )?;

    if output.is_json() {
        output.data(&result);
        return Ok(());
    }

    println!(
        "Promoted \"{}\" from {} to {}",
        note, result.from_type, result.to_type,
    );
    for w in &result.warnings {
        println!("  warning: {}", w);
    }

    Ok(())
}
