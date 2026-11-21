//! Backlinks action — list incoming wiki-links for a note.

use serde::{Deserialize, Serialize};

use zkb_notes::crud::{BacklinkInfo, NoteService};

use crate::{Result, Zkb};

#[derive(Debug, Clone, Deserialize)]
pub struct BacklinksArgs {
    pub identifier: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BacklinksOutput {
    pub identifier: String,
    pub backlinks: Vec<BacklinkInfo>,
}

pub fn backlinks(vault: &zkb_storage::Vault, args: BacklinksArgs) -> Result<BacklinksOutput> {
    let backlinks = NoteService::new(vault).backlinks(&args.identifier)?;
    Ok(BacklinksOutput {
        identifier: args.identifier,
        backlinks,
    })
}
