//! Note promotion workflow
//!
//! Manages note type transitions following Zettelkasten methodology:
//! fleeting -> literature, fleeting -> permanent, literature -> permanent

use chrono::Utc;

use zkb_core::{NoteType, QualityWarning};
use zkb_storage::Vault;

use crate::crud::NoteService;
use crate::error::{NotesError, NotesResult};

/// Result of a promotion operation
#[derive(Debug)]
pub struct PromotionResult {
    pub note_id: String,
    pub from_type: NoteType,
    pub to_type: NoteType,
    pub warnings: Vec<QualityWarning>,
}

/// Service for promoting notes through the Zettelkasten workflow
pub struct PromoteService<'a> {
    vault: &'a Vault,
}

impl<'a> PromoteService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Promote a note to a higher type
    pub fn promote(
        &self,
        identifier: &str,
        to_type: NoteType,
        context: Option<String>,
    ) -> NotesResult<PromotionResult> {
        let _write_guard = self.vault.lock_for_write()?;
        let note_service = NoteService::new(self.vault);
        let note = note_service
            .get(identifier)?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        let from_type = note.meta.note_type;

        // Validate transition
        if !from_type.can_promote_to(to_type) {
            return Err(NotesError::InvalidInput(format!(
                "Cannot promote {} to {}",
                from_type, to_type
            )));
        }

        // Update the note type
        let now = Utc::now();
        let conn = self.vault.db().conn();

        self.vault.db().atomic(|| -> NotesResult<()> {
        conn.execute(
            "UPDATE notes SET note_type = ?1, promoted_from = ?2, promoted_at = ?3, updated_at = ?4 WHERE id = ?5",
            rusqlite::params![
                to_type.as_str(),
                note.meta.id.to_string(),
                now.to_rfc3339(),
                now.to_rfc3339(),
                note.meta.id.to_string(),
            ],
        )?;

        // Record in promotion history
        conn.execute(
            "INSERT INTO promotion_history (original_note_id, promoted_note_id, from_type, to_type, promoted_at, context)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                note.meta.id.to_string(),
                note.meta.id.to_string(),
                from_type.as_str(),
                to_type.as_str(),
                now.to_rfc3339(),
                context,
            ],
        )?;
        Ok(())
        })?;

        // Keep the grep-friendly mirror's frontmatter (`note_type`,
        // `updated_at`) in step with SQLite.
        if let Some(updated) = note_service.get(&note.meta.id.to_string())? {
            note_service.mirror_write(&updated, zkb_storage::DriftAction::Overwrite)?;
        }

        // Quality warnings for the promoted note
        let mut warnings = Vec::new();
        if to_type == NoteType::Permanent && note.outgoing_links.is_empty() {
            warnings.push(QualityWarning::PermanentWithoutLinks);
        }
        if to_type == NoteType::Literature
            && note.meta.source_url.is_none()
            && note.meta.source_authors.is_empty()
        {
            warnings.push(QualityWarning::LiteratureWithoutSource);
        }

        Ok(PromotionResult {
            note_id: note.meta.id.to_string(),
            from_type,
            to_type,
            warnings,
        })
    }

    /// Discard a fleeting note (delete with audit trail)
    pub fn discard(&self, identifier: &str) -> NotesResult<bool> {
        let note_service = NoteService::new(self.vault);
        let note = note_service
            .get(identifier)?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        if note.meta.note_type != NoteType::Fleeting {
            return Err(NotesError::InvalidInput(
                "Only fleeting notes can be discarded".to_string(),
            ));
        }

        note_service.delete(identifier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crud::CreateNoteRequest;
    use tempfile::TempDir;
    use zkb_storage::VaultConfig;

    fn setup() -> (Vault, TempDir) {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();
        (vault, dir)
    }

    #[test]
    fn test_promote_fleeting_to_permanent() {
        let (vault, _dir) = setup();
        let note_service = NoteService::new(&vault);

        note_service
            .create(CreateNoteRequest {
                title: "Quick Idea".to_string(),
                content: "Something interesting [[other-note]]".to_string(),
                note_type: NoteType::Fleeting,
                ..Default::default()
            })
            .unwrap();

        let promote_service = PromoteService::new(&vault);
        let result = promote_service
            .promote(
                "quick-idea",
                NoteType::Permanent,
                Some("Refined".to_string()),
            )
            .unwrap();

        assert_eq!(result.from_type, NoteType::Fleeting);
        assert_eq!(result.to_type, NoteType::Permanent);

        // Verify the note type changed
        let note = note_service.get("quick-idea").unwrap().unwrap();
        assert_eq!(note.meta.note_type, NoteType::Permanent);
    }

    #[test]
    fn test_promote_updates_mirror_without_drift() {
        let (vault, dir) = setup();
        let note_service = NoteService::new(&vault);
        note_service
            .create(CreateNoteRequest {
                title: "Mirror Me".to_string(),
                content: "Body [[x]]".to_string(),
                note_type: NoteType::Fleeting,
                ..Default::default()
            })
            .unwrap();

        PromoteService::new(&vault)
            .promote("mirror-me", NoteType::Permanent, None)
            .unwrap();

        let mirror = std::fs::read_to_string(dir.path().join("notes/mirror-me.md")).unwrap();
        assert!(mirror.contains("note_type: permanent"), "{mirror}");
        assert!(vault.mirror().unwrap().detect_drift().unwrap().is_empty());
    }

    #[test]
    fn test_cannot_promote_permanent() {
        let (vault, _dir) = setup();
        let note_service = NoteService::new(&vault);

        note_service
            .create(CreateNoteRequest {
                title: "Already Permanent".to_string(),
                content: "Content".to_string(),
                note_type: NoteType::Permanent,
                ..Default::default()
            })
            .unwrap();

        let promote_service = PromoteService::new(&vault);
        let result = promote_service.promote("already-permanent", NoteType::Fleeting, None);
        assert!(result.is_err());
    }

    #[test]
    fn test_discard_fleeting() {
        let (vault, _dir) = setup();
        let note_service = NoteService::new(&vault);

        note_service
            .create(CreateNoteRequest {
                title: "Throwaway".to_string(),
                content: "Not useful".to_string(),
                note_type: NoteType::Fleeting,
                ..Default::default()
            })
            .unwrap();

        let promote_service = PromoteService::new(&vault);
        assert!(promote_service.discard("throwaway").unwrap());
        assert!(note_service.get("throwaway").unwrap().is_none());
    }
}
