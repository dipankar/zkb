//! Note CRUD actions.

use serde::{Deserialize, Serialize};

use zkb_core::NoteType;
use zkb_notes::crud::{CreateNoteRequest, NoteService, NoteSummary, UpdateNoteRequest};
use zkb_storage::db::SortOrder;

use crate::{Error, Result};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct NoteCreateArgs {
    pub title: String,
    pub content: String,
    pub slug: Option<String>,
    #[serde(default)]
    pub note_type: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub source_url: Option<String>,
    #[serde(default)]
    pub source_authors: Vec<String>,
    pub folgezettel_parent: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoteCreateOutput {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub note_type: String,
    pub warnings: Vec<String>,
}

pub fn note_create(vault: &zkb_storage::Vault, args: NoteCreateArgs) -> Result<NoteCreateOutput> {
    let note_type = args
        .note_type
        .as_deref()
        .map(parse_note_type)
        .transpose()?
        .unwrap_or(NoteType::Permanent);

    let request = CreateNoteRequest {
        title: args.title,
        content: args.content,
        slug: args.slug,
        note_type,
        tags: args.tags,
        source_path: None,
        folgezettel_parent: args.folgezettel_parent,
        source_url: args.source_url,
        source_authors: args.source_authors,
    };

    let result = NoteService::new(vault).create(request)?;
    Ok(NoteCreateOutput {
        id: result.note.meta.id.to_string(),
        slug: result.note.meta.slug.to_string(),
        title: result.note.meta.title,
        note_type: result.note.meta.note_type.to_string(),
        warnings: result.warnings.iter().map(|w| w.message()).collect(),
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct NoteGetArgs {
    pub identifier: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoteGetOutput {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub note_type: String,
    pub content: String,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

pub fn note_get(vault: &zkb_storage::Vault, args: NoteGetArgs) -> Result<NoteGetOutput> {
    let note = NoteService::new(vault)
        .get(&args.identifier)?
        .ok_or_else(|| Error::NoteNotFound {
            slug: args.identifier.clone(),
        })?;
    Ok(NoteGetOutput {
        id: note.meta.id.to_string(),
        slug: note.meta.slug.to_string(),
        title: note.meta.title.clone(),
        note_type: note.meta.note_type.to_string(),
        content: note.content.clone(),
        tags: note.tags.clone(),
        created_at: note.meta.created_at.to_rfc3339(),
        updated_at: note.meta.updated_at.to_rfc3339(),
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct NoteUpdateArgs {
    pub identifier: String,
    pub title: Option<String>,
    pub content: Option<String>,
    pub note_type: Option<String>,
    #[serde(default)]
    pub add_tags: Vec<String>,
    #[serde(default)]
    pub remove_tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoteUpdateOutput {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub updated_at: String,
}

pub fn note_update(vault: &zkb_storage::Vault, args: NoteUpdateArgs) -> Result<NoteUpdateOutput> {
    let request = UpdateNoteRequest {
        title: args.title,
        content: args.content,
        note_type: args.note_type.as_deref().map(parse_note_type).transpose()?,
        add_tags: args.add_tags,
        remove_tags: args.remove_tags,
    };
    let note = NoteService::new(vault).update(&args.identifier, request)?;
    Ok(NoteUpdateOutput {
        id: note.meta.id.to_string(),
        slug: note.meta.slug.to_string(),
        title: note.meta.title,
        updated_at: note.meta.updated_at.to_rfc3339(),
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct NoteDeleteArgs {
    pub identifier: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoteDeleteOutput {
    pub deleted: bool,
}

pub fn note_delete(vault: &zkb_storage::Vault, args: NoteDeleteArgs) -> Result<NoteDeleteOutput> {
    let deleted = NoteService::new(vault).delete(&args.identifier)?;
    Ok(NoteDeleteOutput { deleted })
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteSort {
    #[default]
    Updated,
    Created,
    Title,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct NoteListArgs {
    pub note_type: Option<String>,
    pub tag: Option<String>,
    #[serde(default)]
    pub sort: NoteSort,
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

fn default_limit() -> usize {
    50
}

#[derive(Debug, Clone, Serialize)]
pub struct NoteListOutput {
    pub notes: Vec<NoteSummary>,
    pub total: u64,
}

pub fn note_list(vault: &zkb_storage::Vault, args: NoteListArgs) -> Result<NoteListOutput> {
    // Validate note_type if provided, but pass through as String to NoteFilter.
    if let Some(nt) = args.note_type.as_deref() {
        parse_note_type(nt)?;
    }
    let filter = zkb_storage::db::NoteFilter {
        note_type: args.note_type,
        tag: args.tag,
        ..Default::default()
    };
    let sort = match args.sort {
        NoteSort::Updated => SortOrder::UpdatedDesc,
        NoteSort::Created => SortOrder::CreatedDesc,
        NoteSort::Title => SortOrder::TitleAsc,
    };
    let resp = NoteService::new(vault).list(filter, sort, args.limit, args.offset)?;
    Ok(NoteListOutput {
        notes: resp.notes,
        total: resp.total,
    })
}

fn parse_note_type(s: &str) -> Result<NoteType> {
    match s.to_ascii_lowercase().as_str() {
        "permanent" => Ok(NoteType::Permanent),
        "fleeting" => Ok(NoteType::Fleeting),
        "literature" => Ok(NoteType::Literature),
        "structure" => Ok(NoteType::Structure),
        other => Err(Error::Notes(zkb_notes::NotesError::InvalidInput(format!(
            "unknown note_type: {}",
            other
        )))),
    }
}

#[cfg(test)]
mod tests {
    use super::{NoteCreateArgs, note_create, note_list};
    use zkb_storage::{Vault, VaultConfig};

    #[test]
    fn note_list_sort_orders() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let vault = Vault::init(dir.path(), VaultConfig::default())?;

        // Fix the timestamps so the three orders differ even on coarse clocks.
        for (title, created, updated) in [("Bravo", 1, 6), ("Alpha", 2, 4), ("Charlie", 3, 5)] {
            let note = note_create(
                &vault,
                NoteCreateArgs {
                    title: title.into(),
                    content: title.into(),
                    ..Default::default()
                },
            )?;
            vault.db().conn().execute(
                "UPDATE notes SET created_at = ?1, updated_at = ?2 WHERE id = ?3",
                [
                    format!("2026-01-{created:02}T00:00:00Z"),
                    format!("2026-01-{updated:02}T00:00:00Z"),
                    note.id,
                ],
            )?;
        }

        for (input, expected) in [
            (r#"{"sort":"title"}"#, ["Alpha", "Bravo", "Charlie"]),
            (r#"{"sort":"created"}"#, ["Charlie", "Alpha", "Bravo"]),
            (r#"{"sort":"updated"}"#, ["Bravo", "Charlie", "Alpha"]),
            ("{}", ["Bravo", "Charlie", "Alpha"]),
        ] {
            let args = serde_json::from_str(input)?;
            let result = note_list(&vault, args)?;
            let titles: Vec<_> = result.notes.iter().map(|n| n.title.as_str()).collect();
            assert_eq!(titles, expected, "{input}");
        }
        Ok(())
    }
}
