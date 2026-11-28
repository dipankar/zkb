//! Attachment operations

use chrono::Utc;
use uuid::Uuid;

use zkb_core::ContentHash;
use zkb_storage::{Vault, db::AttachmentRecord};

use crate::error::{NotesError, NotesResult};

/// Attachment summary for listing
#[derive(Debug, Clone, serde::Serialize)]
pub struct AttachmentSummary {
    pub id: String,
    pub filename: String,
    pub mime_type: Option<String>,
    pub size_bytes: i64,
    pub note_id: Option<String>,
    pub created_at: String,
}

impl From<AttachmentRecord> for AttachmentSummary {
    fn from(record: AttachmentRecord) -> Self {
        Self {
            id: record.id,
            filename: record.filename,
            mime_type: record.mime_type,
            size_bytes: record.size_bytes,
            note_id: record.note_id,
            created_at: record.created_at,
        }
    }
}

/// Service for attachment operations
pub struct AttachmentService<'a> {
    vault: &'a Vault,
}

impl<'a> AttachmentService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Get or create the pack file for this vault
    fn pack_file(&self) -> NotesResult<zkb_storage::pack::PackFile> {
        let pack_path = self.vault.zkb_dir().join("attachments.pack");
        zkb_storage::pack::PackFile::open(&pack_path).map_err(|e| NotesError::Storage(e))
    }

    /// Upload a new attachment (stored in pack file)
    pub fn upload(
        &self,
        filename: &str,
        data: &[u8],
        note_id: Option<&str>,
        mime_type: Option<&str>,
    ) -> NotesResult<AttachmentSummary> {
        let content_hash = ContentHash::compute(data);

        // Check for dedup: if hash already exists, reuse existing entry
        if let Some(existing) = self
            .vault
            .db()
            .attachments()
            .get_by_hash(content_hash.as_str())?
        {
            // Same content already stored, just create a new record pointing to same offset
            let id = Uuid::new_v4().to_string();
            let now = Utc::now();
            let record = AttachmentRecord {
                id: id.clone(),
                note_id: note_id.map(|s| s.to_string()),
                filename: filename.to_string(),
                content_hash: content_hash.to_string(),
                mime_type: mime_type.map(|s| s.to_string()),
                size_bytes: data.len() as i64,
                pack_offset: existing.pack_offset,
                alt_text: None,
                created_at: now.to_rfc3339(),
            };
            self.vault.db().attachments().insert(&record)?;
            return Ok(AttachmentSummary::from(record));
        }

        // Append to pack file
        let pack = self.pack_file()?;
        let (offset, _hash_hex) = pack.append(data)?;

        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        let record = AttachmentRecord {
            id: id.clone(),
            note_id: note_id.map(|s| s.to_string()),
            filename: filename.to_string(),
            content_hash: content_hash.to_string(),
            mime_type: mime_type.map(|s| s.to_string()),
            size_bytes: data.len() as i64,
            pack_offset: Some(offset as i64),
            alt_text: None,
            created_at: now.to_rfc3339(),
        };

        self.vault.db().attachments().insert(&record)?;

        Ok(AttachmentSummary::from(record))
    }

    /// Download an attachment by ID (reads from pack file)
    pub fn download(&self, id: &str) -> NotesResult<(AttachmentSummary, Vec<u8>)> {
        let record = self
            .vault
            .db()
            .attachments()
            .get_by_id(id)?
            .ok_or_else(|| NotesError::NotFound(format!("Attachment not found: {}", id)))?;

        let offset = record.pack_offset.ok_or_else(|| {
            NotesError::NotFound("Attachment has no pack offset (legacy data)".to_string())
        })?;

        let pack = self.pack_file()?;
        let data = pack.read_at(offset as u64, record.size_bytes as u64)?;

        Ok((AttachmentSummary::from(record), data))
    }

    /// Compact the pack file, removing unreferenced data and updating offsets.
    pub fn compact(&self) -> NotesResult<(u64, u64)> {
        let hashes: std::collections::HashSet<String> = self
            .vault
            .db()
            .attachments()
            .all_content_hashes()?
            .into_iter()
            .collect();

        let pack = self.pack_file()?;
        let result = pack.compact(&hashes)?;

        // Update pack_offsets in DB to reflect new positions after compaction.
        let attachments = self.vault.db().attachments();
        for (hash_hex, offset) in &result.new_offsets {
            attachments.update_pack_offset(hash_hex, *offset as i64)?;
        }

        Ok((result.entries_before, result.entries_after))
    }

    /// Get attachment metadata by ID
    pub fn get(&self, id: &str) -> NotesResult<Option<AttachmentSummary>> {
        let record = self.vault.db().attachments().get_by_id(id)?;
        Ok(record.map(AttachmentSummary::from))
    }

    /// List attachments for a note
    pub fn list_for_note(&self, note_id: &str) -> NotesResult<Vec<AttachmentSummary>> {
        let records = self.vault.db().attachments().get_for_note(note_id)?;
        Ok(records.into_iter().map(AttachmentSummary::from).collect())
    }

    /// List all attachments with pagination
    pub fn list(&self, limit: usize, offset: usize) -> NotesResult<Vec<AttachmentSummary>> {
        let records = self.vault.db().attachments().list(limit, offset)?;
        Ok(records.into_iter().map(AttachmentSummary::from).collect())
    }

    /// Link an attachment to a note
    pub fn link_to_note(&self, id: &str, note_id: &str) -> NotesResult<bool> {
        // Verify note exists
        let note_exists = self
            .vault
            .db()
            .notes()
            .get_by_slug_or_id(note_id)?
            .is_some();

        if !note_exists {
            return Err(NotesError::NoteNotFound(note_id.to_string()));
        }

        // Get actual note ID (in case slug was provided)
        let note_record = self
            .vault
            .db()
            .notes()
            .get_by_slug_or_id(note_id)?
            .ok_or_else(|| NotesError::NoteNotFound(note_id.to_string()))?;

        Ok(self
            .vault
            .db()
            .attachments()
            .update_note_link(id, Some(&note_record.id))?)
    }

    /// Unlink an attachment from its note
    pub fn unlink(&self, id: &str) -> NotesResult<bool> {
        Ok(self.vault.db().attachments().update_note_link(id, None)?)
    }

    /// Delete an attachment
    pub fn delete(&self, id: &str) -> NotesResult<bool> {
        // Note: Content in CAS is not deleted immediately (GC handles it)
        Ok(self.vault.db().attachments().delete(id)?)
    }

    /// Get attachment statistics
    pub fn stats(&self) -> NotesResult<AttachmentStats> {
        let count = self.vault.db().attachments().count()?;
        let total_size = self.vault.db().attachments().total_size()?;

        Ok(AttachmentStats { count, total_size })
    }
}

/// Attachment statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct AttachmentStats {
    pub count: u64,
    pub total_size: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use zkb_storage::VaultConfig;

    fn setup() -> (Vault, TempDir) {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();
        (vault, dir)
    }

    #[test]
    fn test_upload_and_download() {
        let (vault, _dir) = setup();
        let service = AttachmentService::new(&vault);

        let data = b"Hello, attachment!";
        let attachment = service
            .upload("test.txt", data, None, Some("text/plain"))
            .unwrap();

        assert_eq!(attachment.filename, "test.txt");
        assert_eq!(attachment.size_bytes, data.len() as i64);
        assert_eq!(attachment.mime_type, Some("text/plain".to_string()));

        let (retrieved, content) = service.download(&attachment.id).unwrap();
        assert_eq!(retrieved.filename, "test.txt");
        assert_eq!(content, data);
    }

    #[test]
    fn test_link_to_note() {
        let (vault, _dir) = setup();

        // Create a note first
        use crate::crud::{CreateNoteRequest, NoteService};
        let note_service = NoteService::new(&vault);
        let result = note_service
            .create(CreateNoteRequest {
                title: "Test Note".to_string(),
                content: "Content".to_string(),
                ..Default::default()
            })
            .unwrap();

        let attachment_service = AttachmentService::new(&vault);
        let attachment = attachment_service
            .upload("doc.pdf", b"PDF content", None, Some("application/pdf"))
            .unwrap();

        assert!(attachment.note_id.is_none());

        // Link to note
        attachment_service
            .link_to_note(&attachment.id, &result.note.meta.id.to_string())
            .unwrap();

        let updated = attachment_service.get(&attachment.id).unwrap().unwrap();
        assert_eq!(updated.note_id, Some(result.note.meta.id.to_string()));

        // List for note
        let note_attachments = attachment_service
            .list_for_note(&result.note.meta.id.to_string())
            .unwrap();
        assert_eq!(note_attachments.len(), 1);
    }

    #[test]
    fn test_delete() {
        let (vault, _dir) = setup();
        let service = AttachmentService::new(&vault);

        let attachment = service
            .upload("to-delete.txt", b"delete me", None, None)
            .unwrap();

        assert!(service.get(&attachment.id).unwrap().is_some());
        assert!(service.delete(&attachment.id).unwrap());
        assert!(service.get(&attachment.id).unwrap().is_none());
    }

    #[test]
    fn test_stats() {
        let (vault, _dir) = setup();
        let service = AttachmentService::new(&vault);

        service.upload("a.txt", b"aaaa", None, None).unwrap();
        service.upload("b.txt", b"bbbbbb", None, None).unwrap();

        let stats = service.stats().unwrap();
        assert_eq!(stats.count, 2);
        assert_eq!(stats.total_size, 10);
    }
}
