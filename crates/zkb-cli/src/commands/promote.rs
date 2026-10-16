//! Promote command

use anyhow::Result;

use zkb_ops::PromoteService;
use zkb_storage::Vault;

use crate::output::Output;

pub fn run(
    vault: &Vault,
    note: &str,
    to: &str,
    context: Option<String>,
    discard: bool,
    output: &Output,
) -> Result<()> {
    let service = PromoteService::new(vault);

    if discard {
        let deleted = service.discard(note)?;
        if deleted {
            output.success(&format!("Discarded fleeting note: {}", note));
        } else {
            output.error(&format!("Note not found: {}", note));
        }
        return Ok(());
    }

    let to_type: zkb_core::NoteType = to
        .parse()
        .map_err(|_| anyhow::anyhow!("Invalid note type: {}", to))?;

    let result = service.promote(note, to_type, context)?;

    if output.is_json() {
        println!(
            "{}",
            serde_json::json!({
                "note_id": result.note_id,
                "from_type": result.from_type.as_str(),
                "to_type": result.to_type.as_str(),
                "warnings": result.warnings.iter().map(|w| w.message()).collect::<Vec<_>>(),
            })
        );
        return Ok(());
    }

    println!(
        "Promoted \"{}\" from {} to {}",
        note,
        result.from_type,
        result.to_type,
    );

    for w in &result.warnings {
        println!("  {}: {}", w.severity().as_str(), w.message());
    }

    Ok(())
}
