//! Promote / discard actions — move a note up the type ladder
//! (`fleeting → literature → permanent`) or discard a fleeting capture.

use serde::{Deserialize, Serialize};

use zkb_core::NoteType;
use zkb_notes::promote::PromoteService;

use crate::{Error, Result, Zkb};

#[derive(Debug, Clone, Deserialize)]
pub struct PromoteArgs {
    pub identifier: String,
    /// `permanent` | `literature`
    pub to: String,
    pub context: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PromoteOutput {
    pub note_id: String,
    pub from_type: String,
    pub to_type: String,
    pub warnings: Vec<String>,
}

pub fn promote(vault: &zkb_storage::Vault, args: PromoteArgs) -> Result<PromoteOutput> {
    let to_type: NoteType = args.to.parse().map_err(|_| {
        Error::Notes(zkb_notes::NotesError::InvalidInput(format!(
            "unknown target type: {} (expected permanent | literature)",
            args.to
        )))
    })?;
    let result = PromoteService::new(vault)
        .promote(&args.identifier, to_type, args.context)?;
    Ok(PromoteOutput {
        note_id: result.note_id,
        from_type: result.from_type.to_string(),
        to_type: result.to_type.to_string(),
        warnings: result.warnings.iter().map(|w| w.message()).collect(),
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct DiscardArgs {
    pub identifier: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscardOutput {
    pub discarded: bool,
}

pub fn discard(vault: &zkb_storage::Vault, args: DiscardArgs) -> Result<DiscardOutput> {
    let discarded = zkb_notes::promote::PromoteService::new(vault).discard(&args.identifier)?;
    Ok(DiscardOutput { discarded })
}
