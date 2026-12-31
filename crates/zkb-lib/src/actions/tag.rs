//! Tag listing and renaming actions.

use serde::{Deserialize, Serialize};
use zkb_core::{ContentHash, Tag, parser::tag::rename_inline_tag};
use zkb_notes::crud::NoteService;
use zkb_storage::StorageResult;

use crate::{Error, Result};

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
    let old = Tag::normalize(args.old);
    let new = Tag::normalize(args.new);
    if !Tag::is_valid_name(&new) {
        return Err(Error::Notes(zkb_notes::NotesError::InvalidInput(format!(
            "invalid tag name {new:?}: must start with a letter and contain only letters, numbers, '-', or '_'"
        ))));
    }
    let _guard = vault.lock_for_write()?;
    let db = vault.db();
    let tags = db.tags();
    if old == new {
        return Ok(TagRenameOutput {
            renamed: tags.get_by_name(&old)?.is_some(),
        });
    }

    // Capture the source notes before a merge removes the old associations.
    let (renamed, slugs) = db.atomic(|| -> StorageResult<_> {
        let ids = tags.get_notes(&old)?;
        let renamed = tags.rename(&old, &new)?;
        let mut slugs = Vec::with_capacity(ids.len());
        for id in ids {
            let Some(mut note) = db.notes().get_by_id(&id)? else {
                continue;
            };
            if let Some(content) = rename_inline_tag(&note.content, &old, &new) {
                note.content = content;
                note.content_hash = ContentHash::compute(note.content.as_bytes()).to_string();
                note.updated_at = chrono::Utc::now().to_rfc3339();
                db.notes().update(&note)?;
            }
            // The index also stores tags supplied separately from the body.
            db.fts()
                .index(&id, &note.title, &note.content, &tags.get_for_note(&id)?)?;
            slugs.push(note.slug);
        }
        Ok((renamed, slugs))
    })?;

    if vault.mirror().is_some() {
        let notes = NoteService::new(vault);
        for slug in slugs {
            notes.rewrite_mirror(&slug)?;
        }
    }
    Ok(TagRenameOutput { renamed })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{SyncMirrorArgs, sync_mirror};
    use tempfile::TempDir;
    use zkb_notes::crud::{CreateNoteRequest, UpdateNoteRequest};
    use zkb_storage::{Vault, VaultConfig};

    type TestResult<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

    fn setup() -> TestResult<(TempDir, Vault)> {
        let dir = TempDir::new()?;
        let vault = Vault::init(dir.path(), VaultConfig::default())?;
        Ok((dir, vault))
    }

    fn rename(vault: &Vault, old: &str, new: &str) -> Result<bool> {
        let args = TagRenameArgs {
            old: old.into(),
            new: new.into(),
        };
        Ok(tag_rename(vault, args)?.renamed)
    }

    fn create(notes: &NoteService<'_>, title: &str, content: &str, tags: &[&str]) -> TestResult {
        notes.create(CreateNoteRequest {
            title: title.into(),
            content: content.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            ..Default::default()
        })?;
        Ok(())
    }

    #[test]
    fn rename_rewrites_only_complete_inline_tags_and_survives_edits() -> TestResult {
        let (_dir, vault) = setup()?;
        let notes = NoteService::new(&vault);
        create(
            &notes,
            "Example",
            "#old, (#OLD) #older #old-tag #old_2 attached#old\n#Old",
            &[],
        )?;

        assert!(rename(&vault, " Old ", " New ")?);
        let note = notes.get("example")?.ok_or("missing example")?;
        assert_eq!(
            note.content,
            "#new, (#new) #older #old-tag #old_2 attached#old\n#new"
        );
        assert_eq!(
            note.meta.content_hash,
            Some(ContentHash::compute(note.content.as_bytes()))
        );
        let edited = notes.update(
            "example",
            UpdateNoteRequest {
                title: Some("Edited".into()),
                ..Default::default()
            },
        )?;
        assert_eq!(edited.tags, ["new", "old-tag", "old_2", "older"]);
        assert!(vault.db().tags().get_by_name("old")?.is_none());
        Ok(())
    }

    #[test]
    fn rename_refreshes_inline_and_metadata_only_mirrors() -> TestResult {
        let (_dir, vault) = setup()?;
        let notes = NoteService::new(&vault);
        create(&notes, "Inline", "#old", &[])?;
        create(&notes, "Explicit", "plain text", &["old"])?;

        assert!(rename(&vault, "old", "new")?);
        let report = sync_mirror(&vault, SyncMirrorArgs::default())?;
        assert!(report.stale.is_empty(), "{report:?}");
        assert!(report.drifted.is_empty() && report.missing.is_empty());
        assert_eq!(
            notes.get("explicit")?.ok_or("missing explicit note")?.tags,
            ["new"]
        );
        let fts = vault.db().fts();
        assert!(fts.search("old", 10, 0)?.is_empty());
        assert_eq!(fts.search("new", 10, 0)?.len(), 2);
        Ok(())
    }

    #[test]
    fn rename_merges_existing_tag_without_losing_or_duplicating_notes() -> TestResult {
        let (_dir, vault) = setup()?;
        let notes = NoteService::new(&vault);
        create(&notes, "Source", "#old", &[])?;
        create(&notes, "Target", "#new", &[])?;
        create(&notes, "Both", "#old #new", &[])?;

        assert!(rename(&vault, "old", "new")?);
        assert_eq!(vault.db().tags().get_notes("new")?.len(), 3);
        let both = notes.get("both")?.ok_or("missing shared note")?;
        assert_eq!(both.tags, ["new"]);
        assert_eq!(both.content, "#new #new");
        assert!(!rename(&vault, "old", "new")?);
        assert!(rename(&vault, "new", "NEW")?);
        assert_eq!(vault.db().tags().get_notes("new")?.len(), 3);
        Ok(())
    }

    #[test]
    fn failed_reindex_rolls_back_merge_and_body_rewrite() -> TestResult {
        let (_dir, vault) = setup()?;
        let notes = NoteService::new(&vault);
        create(&notes, "Source", "#old", &[])?;
        create(&notes, "Target", "#new", &[])?;
        vault.db().conn().execute_batch("DROP TABLE notes_fts")?;

        assert!(rename(&vault, "old", "new").is_err());
        let source = notes.get("source")?.ok_or("missing source note")?;
        assert_eq!(source.tags, ["old"]);
        assert_eq!(source.content, "#old");
        assert!(notes.mirror_audit()?.stale.is_empty());
        Ok(())
    }

    #[test]
    fn rename_rejects_invalid_target_before_touching_notes() -> TestResult {
        let (_dir, vault) = setup()?;
        let notes = NoteService::new(&vault);
        create(&notes, "Source", "#old", &[])?;

        for bad in ["two words", "1st", "a/b", ""] {
            let err = rename(&vault, "old", bad)
                .err()
                .ok_or_else(|| format!("rename to {bad:?} unexpectedly succeeded"))?;
            assert!(
                err.to_string().contains("invalid tag name"),
                "{bad:?}: {err}"
            );
        }

        let note = notes.get("source")?.ok_or("missing source note")?;
        assert_eq!(note.content, "#old");
        assert_eq!(note.tags, ["old"]);
        assert!(vault.db().tags().get_by_name("old")?.is_some());
        Ok(())
    }
}
