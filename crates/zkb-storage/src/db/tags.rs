//! Tag database operations

use rusqlite::{Connection, Row, params};
use serde::{Deserialize, Serialize};

use crate::error::StorageResult;

/// Tag record from database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagRecord {
    pub id: i64,
    pub name: String,
    pub created_at: String,
}

impl TagRecord {
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            name: row.get(1)?,
            created_at: row.get(2)?,
        })
    }
}

/// Tag with count
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagWithCount {
    pub id: i64,
    pub name: String,
    pub count: u64,
}

/// Tag database operations
pub struct Tags<'a> {
    conn: &'a Connection,
}

impl<'a> Tags<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Get or create a tag, returning its ID
    pub fn get_or_create(&self, name: &str) -> StorageResult<i64> {
        let normalized = name.trim().to_lowercase();

        // Try to get existing
        let result: Result<i64, _> = self.conn.query_row(
            "SELECT id FROM tags WHERE name = ?1",
            params![normalized],
            |row| row.get(0),
        );

        match result {
            Ok(id) => Ok(id),
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                // Create new
                let now = chrono::Utc::now().to_rfc3339();
                self.conn.execute(
                    "INSERT INTO tags (name, created_at) VALUES (?1, ?2)",
                    params![normalized, now],
                )?;
                Ok(self.conn.last_insert_rowid())
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Get a tag by name
    pub fn get_by_name(&self, name: &str) -> StorageResult<Option<TagRecord>> {
        let normalized = name.trim().to_lowercase();

        let result = self.conn.query_row(
            "SELECT id, name, created_at FROM tags WHERE name = ?1",
            params![normalized],
            TagRecord::from_row,
        );

        match result {
            Ok(record) => Ok(Some(record)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// List all tags
    pub fn list(&self) -> StorageResult<Vec<TagRecord>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, created_at FROM tags ORDER BY name")?;

        let rows = stmt.query_map([], TagRecord::from_row)?;

        let mut tags = Vec::new();
        for row in rows {
            tags.push(row?);
        }
        Ok(tags)
    }

    /// List tags with note counts
    pub fn list_with_counts(&self) -> StorageResult<Vec<TagWithCount>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT t.id, t.name, COUNT(nt.note_id) as count
            FROM tags t
            LEFT JOIN note_tags nt ON t.id = nt.tag_id
            GROUP BY t.id
            ORDER BY count DESC, t.name ASC
            "#,
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(TagWithCount {
                id: row.get(0)?,
                name: row.get(1)?,
                count: row.get::<_, i64>(2)? as u64,
            })
        })?;

        let mut tags = Vec::new();
        for row in rows {
            tags.push(row?);
        }
        Ok(tags)
    }

    /// Rename a tag, merging note associations if the destination exists.
    pub fn rename(&self, old_name: &str, new_name: &str) -> StorageResult<bool> {
        let old_normalized = old_name.trim().to_lowercase();
        let new_normalized = new_name.trim().to_lowercase();

        if old_normalized != new_normalized
            && let Some(target) = self.get_by_name(&new_normalized)?
        {
            // A note can already have both tags. Deleting the source cascades
            // to its note_tags rows, leaving one link per note on the target.
            self.conn.execute(
                "INSERT OR IGNORE INTO note_tags (note_id, tag_id)
                 SELECT note_id, ?1 FROM note_tags
                 WHERE tag_id = (SELECT id FROM tags WHERE name = ?2)",
                params![target.id, old_normalized],
            )?;
            return self.delete(&old_normalized);
        }

        let rows = self.conn.execute(
            "UPDATE tags SET name = ?1 WHERE name = ?2",
            params![new_normalized, old_normalized],
        )?;
        Ok(rows > 0)
    }

    /// Delete a tag
    pub fn delete(&self, name: &str) -> StorageResult<bool> {
        let normalized = name.trim().to_lowercase();

        let rows = self
            .conn
            .execute("DELETE FROM tags WHERE name = ?1", params![normalized])?;
        Ok(rows > 0)
    }

    /// Link a note to a tag
    pub fn link_note(&self, note_id: &str, tag_id: i64) -> StorageResult<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
            params![note_id, tag_id],
        )?;
        Ok(())
    }

    /// Unlink a note from a tag
    pub fn unlink_note(&self, note_id: &str, tag_id: i64) -> StorageResult<bool> {
        let rows = self.conn.execute(
            "DELETE FROM note_tags WHERE note_id = ?1 AND tag_id = ?2",
            params![note_id, tag_id],
        )?;
        Ok(rows > 0)
    }

    /// Get all tags for a note
    pub fn get_for_note(&self, note_id: &str) -> StorageResult<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT t.name FROM tags t
             JOIN note_tags nt ON t.id = nt.tag_id
             WHERE nt.note_id = ?1
             ORDER BY t.name",
        )?;

        let rows = stmt.query_map(params![note_id], |row| row.get(0))?;

        let mut tags = Vec::new();
        for row in rows {
            tags.push(row?);
        }
        Ok(tags)
    }

    /// Get all notes with a tag
    pub fn get_notes(&self, tag_name: &str) -> StorageResult<Vec<String>> {
        let normalized = tag_name.trim().to_lowercase();

        let mut stmt = self.conn.prepare(
            "SELECT nt.note_id FROM note_tags nt
             JOIN tags t ON nt.tag_id = t.id
             WHERE t.name = ?1",
        )?;

        let rows = stmt.query_map(params![normalized], |row| row.get(0))?;

        let mut note_ids = Vec::new();
        for row in rows {
            note_ids.push(row?);
        }
        Ok(note_ids)
    }

    /// Remove all tags from a note
    pub fn clear_note_tags(&self, note_id: &str) -> StorageResult<usize> {
        let rows = self
            .conn
            .execute("DELETE FROM note_tags WHERE note_id = ?1", params![note_id])?;
        Ok(rows)
    }

    /// Bulk add a tag to multiple notes
    pub fn bulk_add_to_notes(&self, tag_name: &str, note_ids: &[String]) -> StorageResult<usize> {
        let tag_id = self.get_or_create(tag_name)?;
        let mut count = 0;

        for note_id in note_ids {
            self.conn.execute(
                "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
                params![note_id, tag_id],
            )?;
            count += 1;
        }

        Ok(count)
    }

    /// Bulk remove a tag from multiple notes
    pub fn bulk_remove_from_notes(
        &self,
        tag_name: &str,
        note_ids: &[String],
    ) -> StorageResult<usize> {
        let normalized = tag_name.trim().to_lowercase();

        let tag = self.get_by_name(&normalized)?;
        let Some(tag) = tag else {
            return Ok(0);
        };

        let mut count = 0;
        for note_id in note_ids {
            let rows = self.conn.execute(
                "DELETE FROM note_tags WHERE note_id = ?1 AND tag_id = ?2",
                params![note_id, tag.id],
            )?;
            count += rows;
        }

        Ok(count)
    }
}

/// Helper function to create Tags from Database
impl super::Database {
    pub fn tags(&self) -> Tags<'_> {
        Tags::new(self.conn())
    }
}

#[cfg(test)]
mod tests {

    use crate::db::{Database, NoteRecord};

    fn setup_db() -> Database {
        let db = Database::in_memory().unwrap();

        // Insert a test note
        db.notes()
            .insert(&NoteRecord {
                id: "note-1".to_string(),
                title: "Note 1".to_string(),
                slug: "note-1".to_string(),
                content: "Content 1".to_string(),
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

        db
    }

    #[test]
    fn test_get_or_create() {
        let db = setup_db();
        let tags = db.tags();

        let id1 = tags.get_or_create("rust").unwrap();
        let id2 = tags.get_or_create("rust").unwrap();

        assert_eq!(id1, id2);
    }

    #[test]
    fn test_link_note() {
        let db = setup_db();
        let tags = db.tags();

        let tag_id = tags.get_or_create("rust").unwrap();
        tags.link_note("note-1", tag_id).unwrap();

        let note_tags = tags.get_for_note("note-1").unwrap();
        assert_eq!(note_tags, vec!["rust"]);
    }

    #[test]
    fn test_list_with_counts() {
        let db = setup_db();
        let tags = db.tags();

        let tag_id = tags.get_or_create("rust").unwrap();
        tags.link_note("note-1", tag_id).unwrap();

        let list = tags.list_with_counts().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].count, 1);
    }

    #[test]
    fn test_rename() {
        let db = setup_db();
        let tags = db.tags();

        tags.get_or_create("old-name").unwrap();
        tags.rename("old-name", "new-name").unwrap();

        assert!(tags.get_by_name("old-name").unwrap().is_none());
        assert!(tags.get_by_name("new-name").unwrap().is_some());
    }
}
