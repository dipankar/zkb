//! Note CRUD operations

use chrono::{DateTime, Utc};
use rusqlite::{Connection, Row, params};
use serde::{Deserialize, Serialize};

use zkb_core::{ContentHash, NoteId, NoteType, Slug};

use crate::error::{StorageError, StorageResult};

/// Note record from database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteRecord {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub content_hash: String,
    pub created_at: String,
    pub updated_at: String,
    pub note_type: String,
    pub source_path: Option<String>,
    pub metadata: Option<String>,
    pub folgezettel_id: Option<String>,
    pub source_url: Option<String>,
    pub source_authors: Option<String>,
    pub promoted_from: Option<String>,
    pub promoted_at: Option<String>,
}

/// Column list for SELECT queries
const NOTE_COLUMNS: &str = "id, title, slug, content, content_hash, created_at, updated_at, note_type, source_path, metadata, folgezettel_id, source_url, source_authors, promoted_from, promoted_at";

impl NoteRecord {
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            title: row.get(1)?,
            slug: row.get(2)?,
            content: row.get(3)?,
            content_hash: row.get(4)?,
            created_at: row.get(5)?,
            updated_at: row.get(6)?,
            note_type: row.get(7)?,
            source_path: row.get(8)?,
            metadata: row.get(9)?,
            folgezettel_id: row.get(10)?,
            source_url: row.get(11)?,
            source_authors: row.get(12)?,
            promoted_from: row.get(13)?,
            promoted_at: row.get(14)?,
        })
    }
}

/// Filter options for listing notes
#[derive(Debug, Clone, Default)]
pub struct NoteFilter {
    pub note_type: Option<String>,
    pub tag: Option<String>,
    pub search_query: Option<String>,
}

/// Sort order for notes
#[derive(Debug, Clone, Copy, Default)]
pub enum SortOrder {
    #[default]
    UpdatedDesc,
    UpdatedAsc,
    CreatedDesc,
    CreatedAsc,
    TitleAsc,
    TitleDesc,
}

impl SortOrder {
    pub fn to_sql(&self) -> &'static str {
        match self {
            SortOrder::UpdatedDesc => "updated_at DESC",
            SortOrder::UpdatedAsc => "updated_at ASC",
            SortOrder::CreatedDesc => "created_at DESC",
            SortOrder::CreatedAsc => "created_at ASC",
            SortOrder::TitleAsc => "title ASC",
            SortOrder::TitleDesc => "title DESC",
        }
    }
}

/// Note database operations
pub struct Notes<'a> {
    conn: &'a Connection,
}

impl<'a> Notes<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Insert a new note
    pub fn insert(&self, record: &NoteRecord) -> StorageResult<()> {
        self.conn.execute(
            &format!(
                "INSERT INTO notes ({}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                NOTE_COLUMNS
            ),
            params![
                record.id,
                record.title,
                record.slug,
                record.content,
                record.content_hash,
                record.created_at,
                record.updated_at,
                record.note_type,
                record.source_path,
                record.metadata,
                record.folgezettel_id,
                record.source_url,
                record.source_authors,
                record.promoted_from,
                record.promoted_at,
            ],
        )?;
        Ok(())
    }

    /// Get a note by ID
    pub fn get_by_id(&self, id: &str) -> StorageResult<Option<NoteRecord>> {
        let sql = format!("SELECT {} FROM notes WHERE id = ?1", NOTE_COLUMNS);
        let mut stmt = self.conn.prepare(&sql)?;

        let result = stmt.query_row(params![id], NoteRecord::from_row);

        match result {
            Ok(record) => Ok(Some(record)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get a note by slug
    pub fn get_by_slug(&self, slug: &str) -> StorageResult<Option<NoteRecord>> {
        let sql = format!("SELECT {} FROM notes WHERE slug = ?1", NOTE_COLUMNS);
        let mut stmt = self.conn.prepare(&sql)?;

        let result = stmt.query_row(params![slug], NoteRecord::from_row);

        match result {
            Ok(record) => Ok(Some(record)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get a note by slug or ID
    pub fn get_by_slug_or_id(&self, identifier: &str) -> StorageResult<Option<NoteRecord>> {
        // Try slug first
        if let Some(record) = self.get_by_slug(identifier)? {
            return Ok(Some(record));
        }
        // Then try ID
        self.get_by_id(identifier)
    }

    /// Update a note
    pub fn update(&self, record: &NoteRecord) -> StorageResult<bool> {
        let rows = self.conn.execute(
            r#"
            UPDATE notes
            SET title = ?2, slug = ?3, content = ?4, content_hash = ?5,
                updated_at = ?6, note_type = ?7, source_path = ?8, metadata = ?9,
                folgezettel_id = ?10, source_url = ?11, source_authors = ?12,
                promoted_from = ?13, promoted_at = ?14
            WHERE id = ?1
            "#,
            params![
                record.id,
                record.title,
                record.slug,
                record.content,
                record.content_hash,
                record.updated_at,
                record.note_type,
                record.source_path,
                record.metadata,
                record.folgezettel_id,
                record.source_url,
                record.source_authors,
                record.promoted_from,
                record.promoted_at,
            ],
        )?;
        Ok(rows > 0)
    }

    /// Delete a note by ID
    pub fn delete(&self, id: &str) -> StorageResult<bool> {
        let rows = self
            .conn
            .execute("DELETE FROM notes WHERE id = ?1", params![id])?;
        Ok(rows > 0)
    }

    /// List notes with filtering and pagination
    pub fn list(
        &self,
        filter: &NoteFilter,
        sort: SortOrder,
        limit: usize,
        offset: usize,
    ) -> StorageResult<Vec<NoteRecord>> {
        let columns = NOTE_COLUMNS
            .split(", ")
            .map(|c| format!("n.{}", c))
            .collect::<Vec<_>>()
            .join(", ");
        let mut sql = format!("SELECT DISTINCT {} FROM notes n", columns);

        let mut conditions = Vec::new();
        let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if filter.tag.is_some() {
            sql.push_str(" JOIN note_tags nt ON n.id = nt.note_id JOIN tags t ON nt.tag_id = t.id");
        }

        if let Some(ref note_type) = filter.note_type {
            conditions.push("n.note_type = ?");
            params_vec.push(Box::new(note_type.clone()));
        }

        if let Some(ref tag) = filter.tag {
            conditions.push("t.name = ?");
            params_vec.push(Box::new(tag.clone()));
        }

        if !conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conditions.join(" AND "));
        }

        sql.push_str(&format!(" ORDER BY {} LIMIT ? OFFSET ?", sort.to_sql()));
        params_vec.push(Box::new(limit as i64));
        params_vec.push(Box::new(offset as i64));

        let params_refs: Vec<&dyn rusqlite::ToSql> =
            params_vec.iter().map(|p| p.as_ref()).collect();

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_refs.as_slice(), NoteRecord::from_row)?;

        let mut notes = Vec::new();
        for row in rows {
            notes.push(row?);
        }

        Ok(notes)
    }

    /// Count notes matching filter
    pub fn count(&self, filter: &NoteFilter) -> StorageResult<u64> {
        let mut sql = String::from("SELECT COUNT(DISTINCT n.id) FROM notes n");
        let mut conditions = Vec::new();
        let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if filter.tag.is_some() {
            sql.push_str(" JOIN note_tags nt ON n.id = nt.note_id JOIN tags t ON nt.tag_id = t.id");
        }

        if let Some(ref note_type) = filter.note_type {
            conditions.push("n.note_type = ?");
            params_vec.push(Box::new(note_type.clone()));
        }

        if let Some(ref tag) = filter.tag {
            conditions.push("t.name = ?");
            params_vec.push(Box::new(tag.clone()));
        }

        if !conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conditions.join(" AND "));
        }

        let params_refs: Vec<&dyn rusqlite::ToSql> =
            params_vec.iter().map(|p| p.as_ref()).collect();

        let count: i64 = self
            .conn
            .query_row(&sql, params_refs.as_slice(), |row| row.get(0))?;
        Ok(count as u64)
    }

    /// Check if slug exists
    pub fn slug_exists(&self, slug: &str) -> StorageResult<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM notes WHERE slug = ?1",
            params![slug],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    /// Get all content hashes (for garbage collection)
    pub fn all_content_hashes(&self) -> StorageResult<Vec<String>> {
        let mut stmt = self.conn.prepare("SELECT content_hash FROM notes")?;
        let rows = stmt.query_map([], |row| row.get(0))?;

        let mut hashes = Vec::new();
        for row in rows {
            hashes.push(row?);
        }
        Ok(hashes)
    }
}

/// Helper function to create Notes from Database
impl super::Database {
    pub fn notes(&self) -> Notes {
        Notes::new(self.conn())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    fn create_test_note() -> NoteRecord {
        NoteRecord {
            id: "test-id-123".to_string(),
            title: "Test Note".to_string(),
            slug: "test-note".to_string(),
            content: "Test note content".to_string(),
            content_hash: "abc123".to_string(),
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
        }
    }

    #[test]
    fn test_insert_and_get() {
        let db = Database::in_memory().unwrap();
        let notes = db.notes();

        let record = create_test_note();
        notes.insert(&record).unwrap();

        let retrieved = notes.get_by_id(&record.id).unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().title, "Test Note");
    }

    #[test]
    fn test_get_by_slug() {
        let db = Database::in_memory().unwrap();
        let notes = db.notes();

        let record = create_test_note();
        notes.insert(&record).unwrap();

        let retrieved = notes.get_by_slug("test-note").unwrap();
        assert!(retrieved.is_some());
    }

    #[test]
    fn test_update() {
        let db = Database::in_memory().unwrap();
        let notes = db.notes();

        let mut record = create_test_note();
        notes.insert(&record).unwrap();

        record.title = "Updated Title".to_string();
        notes.update(&record).unwrap();

        let retrieved = notes.get_by_id(&record.id).unwrap().unwrap();
        assert_eq!(retrieved.title, "Updated Title");
    }

    #[test]
    fn test_delete() {
        let db = Database::in_memory().unwrap();
        let notes = db.notes();

        let record = create_test_note();
        notes.insert(&record).unwrap();

        assert!(notes.delete(&record.id).unwrap());
        assert!(notes.get_by_id(&record.id).unwrap().is_none());
    }

    #[test]
    fn test_list() {
        let db = Database::in_memory().unwrap();
        let notes = db.notes();

        for i in 0..5 {
            let record = NoteRecord {
                id: format!("id-{}", i),
                title: format!("Note {}", i),
                slug: format!("note-{}", i),
                content: format!("Content {}", i),
                content_hash: format!("hash-{}", i),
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
            };
            notes.insert(&record).unwrap();
        }

        let list = notes
            .list(&NoteFilter::default(), SortOrder::TitleAsc, 10, 0)
            .unwrap();
        assert_eq!(list.len(), 5);
    }
}
