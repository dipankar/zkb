//! Tag listing action.

use serde::{Deserialize, Serialize};

use crate::{Result, Zkb};

#[derive(Debug, Clone, Serialize)]
pub struct TagWithCount {
    pub name: String,
    pub note_count: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TagListOutput {
    pub tags: Vec<TagWithCount>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TagListArgs {
    /// Include note counts (slightly more expensive query).
    #[serde(default = "default_with_counts")]
    pub with_counts: bool,
}

fn default_with_counts() -> bool {
    true
}

pub fn tag_list(vault: &zkb_storage::Vault, args: TagListArgs) -> Result<TagListOutput> {
    let tags_db = vault.db().tags();
    let tags = if args.with_counts {
        tags_db
            .list_with_counts()?
            .into_iter()
            .map(|t| TagWithCount {
                name: t.name,
                note_count: t.count,
            })
            .collect()
    } else {
        tags_db
            .list()?
            .into_iter()
            .map(|t| TagWithCount {
                name: t.name,
                note_count: 0,
            })
            .collect()
    };
    Ok(TagListOutput { tags })
}

#[derive(Debug, Clone, Deserialize)]
pub struct TagRenameArgs {
    pub old: String,
    pub new: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TagRenameOutput {
    pub renamed: bool,
}

pub fn tag_rename(vault: &zkb_storage::Vault, args: TagRenameArgs) -> Result<TagRenameOutput> {
    let _guard = vault.lock_for_write()?;
    let renamed = vault.db().tags().rename(&args.old, &args.new)?;
    Ok(TagRenameOutput { renamed })
}
