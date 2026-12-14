//! Attachment database operations

use rusqlite::{Connection, Row, params};
use serde::{Deserialize, Serialize};

use crate::error::StorageResult;

/// Attachment record from database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentRecord {
    pub id: String,
    pub note_id: Option<String>,
    pub filename: String,
    pub content_hash: String,
    pub mime_type: Option<String>,
    pub size_bytes: i64,
    pub pack_offset: Option<i64>,
    pub alt_text: Option<String>,
    pub created_at: String,
}

const ATT_COLUMNS: &str =
    "id, note_id, filename, content_hash, mime_type, size_bytes, pack_offset, alt_text, created_at";

impl AttachmentRecord {
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            note_id: row.get(1)?,
            filename: row.get(2)?,
            content_hash: row.get(3)?,
            mime_type: row.get(4)?,
            size_bytes: row.get(5)?,
            pack_offset: row.get(6)?,
            alt_text: row.get(7)?,
            created_at: row.get(8)?,
        })
    }
}

/// Attachment database operations
pub struct Attachments<'a> {
    conn: &'a Connection,
}

impl<'a> Attachments<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Insert a new attachment
    pub fn insert(&self, record: &AttachmentRecord) -> StorageResult<()> {
        self.conn.execute(
            &format!(
                "INSERT INTO attachments ({}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                ATT_COLUMNS
            ),
            params![
                record.id,
                record.note_id,
                record.filename,
                record.content_hash,
                record.mime_type,
                record.size_bytes,
                record.pack_offset,
                record.alt_text,
                record.created_at,
            ],
        )?;
        Ok(())
    }

    /// Get attachment by ID
    pub fn get_by_id(&self, id: &str) -> StorageResult<Option<AttachmentRecord>> {
        let sql = format!("SELECT {} FROM attachments WHERE id = ?1", ATT_COLUMNS);
        let result = self
            .conn
            .query_row(&sql, params![id], AttachmentRecord::from_row);

        match result {
            Ok(record) => Ok(Some(record)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get attachment by content hash
    pub fn get_by_hash(&self, content_hash: &str) -> StorageResult<Option<AttachmentRecord>> {
        let sql = format!(
            "SELECT {} FROM attachments WHERE content_hash = ?1",
            ATT_COLUMNS
        );
        let result = self
            .conn
            .query_row(&sql, params![content_hash], AttachmentRecord::from_row);

        match result {
            Ok(record) => Ok(Some(record)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get all attachments for a note
    pub fn get_for_note(&self, note_id: &str) -> StorageResult<Vec<AttachmentRecord>> {
        let sql = format!(
            "SELECT {} FROM attachments WHERE note_id = ?1 ORDER BY created_at DESC",
            ATT_COLUMNS
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![note_id], AttachmentRecord::from_row)?;

        let mut attachments = Vec::new();
        for row in rows {
            attachments.push(row?);
        }
        Ok(attachments)
    }

    /// List all attachments
    pub fn list(&self, limit: usize, offset: usize) -> StorageResult<Vec<AttachmentRecord>> {
        let sql = format!(
            "SELECT {} FROM attachments ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
            ATT_COLUMNS
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(
            params![limit as i64, offset as i64],
            AttachmentRecord::from_row,
        )?;

        let mut attachments = Vec::new();
        for row in rows {
            attachments.push(row?);
        }
        Ok(attachments)
    }

    /// Update the note link for an attachment
    pub fn update_note_link(&self, id: &str, note_id: Option<&str>) -> StorageResult<bool> {
        let rows = self.conn.execute(
            "UPDATE attachments SET note_id = ?1 WHERE id = ?2",
            params![note_id, id],
        )?;
        Ok(rows > 0)
    }

    /// Delete an attachment
    pub fn delete(&self, id: &str) -> StorageResult<bool> {
        let rows = self
            .conn
            .execute("DELETE FROM attachments WHERE id = ?1", params![id])?;
        Ok(rows > 0)
    }

    /// Count attachments
    pub fn count(&self) -> StorageResult<u64> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM attachments", [], |row| row.get(0))?;
        Ok(count as u64)
    }

    /// Get total size of all attachments
    pub fn total_size(&self) -> StorageResult<u64> {
        let size: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(size_bytes), 0) FROM attachments",
            [],
            |row| row.get(0),
        )?;
        Ok(size as u64)
    }

    /// Get all content hashes (for GC)
    pub fn all_content_hashes(&self) -> StorageResult<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT content_hash FROM attachments")?;

        let rows = stmt.query_map([], |row| row.get(0))?;

        let mut hashes = Vec::new();
        for row in rows {
            hashes.push(row?);
        }
        Ok(hashes)
    }

    /// Update pack_offset for all attachments with a given content hash.
    pub fn update_pack_offset(&self, content_hash: &str, pack_offset: i64) -> StorageResult<usize> {
        let rows = self.conn.execute(
            "UPDATE attachments SET pack_offset = ?1 WHERE content_hash = ?2",
            params![pack_offset, content_hash],
        )?;
        Ok(rows)
    }
}

/// Helper function to create Attachments from Database
impl super::Database {
    pub fn attachments(&self) -> Attachments<'_> {
        Attachments::new(self.conn())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    fn setup_db() -> Database {
        Database::in_memory().unwrap()
    }

    #[test]
    fn test_insert_and_get() {
        let db = setup_db();
        let attachments = db.attachments();

        let record = AttachmentRecord {
            id: "att-1".to_string(),
            note_id: None,
            filename: "test.pdf".to_string(),
            content_hash: "abc123".to_string(),
            mime_type: Some("application/pdf".to_string()),
            size_bytes: 1024,
            pack_offset: None,
            alt_text: None,
            created_at: "2024-01-01T00:00:00Z".to_string(),
        };

        attachments.insert(&record).unwrap();

        let retrieved = attachments.get_by_id("att-1").unwrap();
        assert!(retrieved.is_some());
        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.filename, "test.pdf");
        assert_eq!(retrieved.size_bytes, 1024);
    }

    #[test]
    fn test_get_for_note() {
        let db = setup_db();

        // Insert a note first
        db.notes()
            .insert(&crate::db::NoteRecord {
                id: "note-1".to_string(),
                title: "Note 1".to_string(),
                slug: "note-1".to_string(),
                content: "Test content".to_string(),
                content_hash: "hash1".to_string(),
                created_at: "2024-01-01T00:00:00Z".to_string(),
                updated_at: "2024-01-01T00:00:00Z".to_string(),
                note_type: "permanent".to_string(),
                source_path: None,
                metadata: None,
                folgezettel_id: None,
                source_url: None,
                source_authors: None,
                promoted_from: None,
                promoted_at: None,
            })
            .unwrap();

        let attachments = db.attachments();

        // Insert attachment linked to note
        attachments
            .insert(&AttachmentRecord {
                id: "att-1".to_string(),
                note_id: Some("note-1".to_string()),
                filename: "test.pdf".to_string(),
                content_hash: "abc123".to_string(),
                mime_type: Some("application/pdf".to_string()),
                size_bytes: 1024,
                pack_offset: None,
                alt_text: None,
                created_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        let note_attachments = attachments.get_for_note("note-1").unwrap();
        assert_eq!(note_attachments.len(), 1);
    }

    #[test]
    fn test_update_note_link() {
        let db = setup_db();

        // Insert a note first (required by foreign key)
        db.notes()
            .insert(&crate::db::NoteRecord {
                id: "note-1".to_string(),
                title: "Note 1".to_string(),
                slug: "note-1".to_string(),
                content: "Test content".to_string(),
                content_hash: "hash1".to_string(),
                created_at: "2024-01-01T00:00:00Z".to_string(),
                updated_at: "2024-01-01T00:00:00Z".to_string(),
                note_type: "permanent".to_string(),
                source_path: None,
                metadata: None,
                folgezettel_id: None,
                source_url: None,
                source_authors: None,
                promoted_from: None,
                promoted_at: None,
            })
            .unwrap();

        let attachments = db.attachments();

        attachments
            .insert(&AttachmentRecord {
                id: "att-1".to_string(),
                note_id: None,
                filename: "test.pdf".to_string(),
                content_hash: "abc123".to_string(),
                mime_type: None,
                size_bytes: 512,
                pack_offset: None,
                alt_text: None,
                created_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        // Initially no note
        let att = attachments.get_by_id("att-1").unwrap().unwrap();
        assert!(att.note_id.is_none());

        // Link to note
        attachments
            .update_note_link("att-1", Some("note-1"))
            .unwrap();
        let att = attachments.get_by_id("att-1").unwrap().unwrap();
        assert_eq!(att.note_id, Some("note-1".to_string()));

        // Unlink
        attachments.update_note_link("att-1", None).unwrap();
        let att = attachments.get_by_id("att-1").unwrap().unwrap();
        assert!(att.note_id.is_none());
    }

    #[test]
    fn test_delete() {
        let db = setup_db();
        let attachments = db.attachments();

        attachments
            .insert(&AttachmentRecord {
                id: "att-1".to_string(),
                note_id: None,
                filename: "test.pdf".to_string(),
                content_hash: "abc123".to_string(),
                mime_type: None,
                size_bytes: 512,
                pack_offset: None,
                alt_text: None,
                created_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        assert!(attachments.get_by_id("att-1").unwrap().is_some());
        assert!(attachments.delete("att-1").unwrap());
        assert!(attachments.get_by_id("att-1").unwrap().is_none());
    }
}
