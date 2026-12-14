//! Sequence database operations

use rusqlite::{Connection, Row, params};
use serde::{Deserialize, Serialize};

use crate::error::StorageResult;

/// Sequence record from database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceRecord {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl SequenceRecord {
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
        })
    }
}

/// Sequence item (note in a sequence)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceItemRecord {
    pub sequence_id: String,
    pub note_id: String,
    pub position: u32,
}

/// Sequence database operations
pub struct Sequences<'a> {
    conn: &'a Connection,
}

impl<'a> Sequences<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Create a new sequence
    pub fn create(&self, record: &SequenceRecord) -> StorageResult<()> {
        self.conn.execute(
            "INSERT INTO sequences (id, name, description, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![record.id, record.name, record.description, record.created_at, record.updated_at],
        )?;
        Ok(())
    }

    /// Get a sequence by name
    pub fn get_by_name(&self, name: &str) -> StorageResult<Option<SequenceRecord>> {
        let result = self.conn.query_row(
            "SELECT id, name, description, created_at, updated_at FROM sequences WHERE name = ?1",
            params![name],
            SequenceRecord::from_row,
        );

        match result {
            Ok(record) => Ok(Some(record)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get a sequence by ID
    pub fn get_by_id(&self, id: &str) -> StorageResult<Option<SequenceRecord>> {
        let result = self.conn.query_row(
            "SELECT id, name, description, created_at, updated_at FROM sequences WHERE id = ?1",
            params![id],
            SequenceRecord::from_row,
        );

        match result {
            Ok(record) => Ok(Some(record)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// List all sequences
    pub fn list(&self) -> StorageResult<Vec<SequenceRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, created_at, updated_at FROM sequences ORDER BY name",
        )?;

        let rows = stmt.query_map([], SequenceRecord::from_row)?;

        let mut sequences = Vec::new();
        for row in rows {
            sequences.push(row?);
        }
        Ok(sequences)
    }

    /// Delete a sequence
    pub fn delete(&self, id: &str) -> StorageResult<bool> {
        let rows = self
            .conn
            .execute("DELETE FROM sequences WHERE id = ?1", params![id])?;
        Ok(rows > 0)
    }

    /// Add a note to a sequence
    pub fn add_note(
        &self,
        sequence_id: &str,
        note_id: &str,
        position: Option<u32>,
    ) -> StorageResult<u32> {
        let pos = match position {
            Some(p) => p,
            None => {
                // Append at end
                let max: Option<i32> = self.conn.query_row(
                    "SELECT MAX(position) FROM sequence_items WHERE sequence_id = ?1",
                    params![sequence_id],
                    |row| row.get(0),
                )?;
                (max.unwrap_or(-1) + 1) as u32
            }
        };

        self.conn.execute(
            "INSERT INTO sequence_items (sequence_id, note_id, position) VALUES (?1, ?2, ?3)",
            params![sequence_id, note_id, pos as i32],
        )?;

        Ok(pos)
    }

    /// Remove a note from a sequence
    pub fn remove_note(&self, sequence_id: &str, note_id: &str) -> StorageResult<bool> {
        let rows = self.conn.execute(
            "DELETE FROM sequence_items WHERE sequence_id = ?1 AND note_id = ?2",
            params![sequence_id, note_id],
        )?;
        Ok(rows > 0)
    }

    /// Get notes in a sequence (ordered)
    pub fn get_notes(&self, sequence_id: &str) -> StorageResult<Vec<SequenceItemRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT sequence_id, note_id, position FROM sequence_items WHERE sequence_id = ?1 ORDER BY position"
        )?;

        let rows = stmt.query_map(params![sequence_id], |row| {
            Ok(SequenceItemRecord {
                sequence_id: row.get(0)?,
                note_id: row.get(1)?,
                position: row.get::<_, i32>(2)? as u32,
            })
        })?;

        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }
        Ok(items)
    }

    /// Reorder notes in a sequence
    pub fn reorder(&self, sequence_id: &str, note_ids: &[String]) -> StorageResult<()> {
        // Delete existing order
        self.conn.execute(
            "DELETE FROM sequence_items WHERE sequence_id = ?1",
            params![sequence_id],
        )?;

        // Insert in new order
        for (pos, note_id) in note_ids.iter().enumerate() {
            self.conn.execute(
                "INSERT INTO sequence_items (sequence_id, note_id, position) VALUES (?1, ?2, ?3)",
                params![sequence_id, note_id, pos as i32],
            )?;
        }

        Ok(())
    }
}

/// Helper function to create Sequences from Database
impl super::Database {
    pub fn sequences(&self) -> Sequences<'_> {
        Sequences::new(self.conn())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Database, NoteRecord};

    fn setup_db() -> Database {
        let db = Database::in_memory().unwrap();

        // Insert test notes
        for i in 1..=3 {
            db.notes()
                .insert(&NoteRecord {
                    id: format!("note-{}", i),
                    title: format!("Note {}", i),
                    slug: format!("note-{}", i),
                    content: format!("Content {}", i),
                    content_hash: format!("hash{}", i),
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
        }

        db
    }

    #[test]
    fn test_create_sequence() {
        let db = setup_db();
        let sequences = db.sequences();

        sequences
            .create(&SequenceRecord {
                id: "seq-1".to_string(),
                name: "My Sequence".to_string(),
                description: Some("A test sequence".to_string()),
                created_at: "2024-01-01T00:00:00Z".to_string(),
                updated_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        let seq = sequences.get_by_name("My Sequence").unwrap();
        assert!(seq.is_some());
    }

    #[test]
    fn test_add_notes_to_sequence() {
        let db = setup_db();
        let sequences = db.sequences();

        sequences
            .create(&SequenceRecord {
                id: "seq-1".to_string(),
                name: "My Sequence".to_string(),
                description: None,
                created_at: "2024-01-01T00:00:00Z".to_string(),
                updated_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        sequences.add_note("seq-1", "note-1", None).unwrap();
        sequences.add_note("seq-1", "note-2", None).unwrap();
        sequences.add_note("seq-1", "note-3", None).unwrap();

        let notes = sequences.get_notes("seq-1").unwrap();
        assert_eq!(notes.len(), 3);
        assert_eq!(notes[0].position, 0);
        assert_eq!(notes[1].position, 1);
        assert_eq!(notes[2].position, 2);
    }

    #[test]
    fn test_reorder() {
        let db = setup_db();
        let sequences = db.sequences();

        sequences
            .create(&SequenceRecord {
                id: "seq-1".to_string(),
                name: "My Sequence".to_string(),
                description: None,
                created_at: "2024-01-01T00:00:00Z".to_string(),
                updated_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        sequences.add_note("seq-1", "note-1", None).unwrap();
        sequences.add_note("seq-1", "note-2", None).unwrap();
        sequences.add_note("seq-1", "note-3", None).unwrap();

        // Reorder
        sequences
            .reorder(
                "seq-1",
                &[
                    "note-3".to_string(),
                    "note-1".to_string(),
                    "note-2".to_string(),
                ],
            )
            .unwrap();

        let notes = sequences.get_notes("seq-1").unwrap();
        assert_eq!(notes[0].note_id, "note-3");
        assert_eq!(notes[1].note_id, "note-1");
        assert_eq!(notes[2].note_id, "note-2");
    }
}
