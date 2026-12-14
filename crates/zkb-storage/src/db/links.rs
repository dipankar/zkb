//! Link database operations

use rusqlite::{Connection, Row, params};
use serde::{Deserialize, Serialize};

use crate::error::StorageResult;

/// Link record from database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkRecord {
    pub id: Option<i64>,
    pub source_note_id: String,
    pub target_slug: String,
    pub target_note_id: Option<String>,
    pub link_text: Option<String>,
    pub context: Option<String>,
    pub line_number: Option<u32>,
    /// Type of link: "wiki" or "citation"
    #[serde(default = "default_link_type")]
    pub link_type: String,
    pub created_at: String,
}

fn default_link_type() -> String {
    "wiki".to_string()
}

impl LinkRecord {
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            source_note_id: row.get(1)?,
            target_slug: row.get(2)?,
            target_note_id: row.get(3)?,
            link_text: row.get(4)?,
            context: row.get(5)?,
            line_number: row.get::<_, Option<i32>>(6)?.map(|n| n as u32),
            link_type: row.get(7)?,
            created_at: row.get(8)?,
        })
    }

    /// Check if this is a citation link
    pub fn is_citation(&self) -> bool {
        self.link_type == "citation"
    }

    /// Check if this is a wiki link
    pub fn is_wiki(&self) -> bool {
        self.link_type == "wiki"
    }
}

/// Link database operations
pub struct Links<'a> {
    conn: &'a Connection,
}

impl<'a> Links<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Insert a new link
    pub fn insert(&self, record: &LinkRecord) -> StorageResult<i64> {
        self.conn.execute(
            r#"
            INSERT INTO links (source_note_id, target_slug, target_note_id, link_text, context, line_number, link_type, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            ON CONFLICT(source_note_id, target_slug, line_number) DO UPDATE SET
                target_note_id = excluded.target_note_id,
                link_text = excluded.link_text,
                context = excluded.context,
                link_type = excluded.link_type
            "#,
            params![
                record.source_note_id,
                record.target_slug,
                record.target_note_id,
                record.link_text,
                record.context,
                record.line_number.map(|n| n as i32),
                record.link_type,
                record.created_at,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Get outgoing links from a note
    pub fn get_outgoing(&self, source_note_id: &str) -> StorageResult<Vec<LinkRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_note_id, target_slug, target_note_id, link_text, context, line_number, link_type, created_at
             FROM links WHERE source_note_id = ?1 ORDER BY line_number"
        )?;

        let rows = stmt.query_map(params![source_note_id], LinkRecord::from_row)?;

        let mut links = Vec::new();
        for row in rows {
            links.push(row?);
        }
        Ok(links)
    }

    /// Get outgoing citations from a note
    pub fn get_citations(&self, source_note_id: &str) -> StorageResult<Vec<LinkRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_note_id, target_slug, target_note_id, link_text, context, line_number, link_type, created_at
             FROM links WHERE source_note_id = ?1 AND link_type = 'citation' ORDER BY line_number"
        )?;

        let rows = stmt.query_map(params![source_note_id], LinkRecord::from_row)?;

        let mut links = Vec::new();
        for row in rows {
            links.push(row?);
        }
        Ok(links)
    }

    /// Get outgoing wiki links (not citations) from a note
    pub fn get_wiki_links(&self, source_note_id: &str) -> StorageResult<Vec<LinkRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_note_id, target_slug, target_note_id, link_text, context, line_number, link_type, created_at
             FROM links WHERE source_note_id = ?1 AND link_type = 'wiki' ORDER BY line_number"
        )?;

        let rows = stmt.query_map(params![source_note_id], LinkRecord::from_row)?;

        let mut links = Vec::new();
        for row in rows {
            links.push(row?);
        }
        Ok(links)
    }

    /// Get incoming links (backlinks) to a note
    pub fn get_incoming(&self, target_note_id: &str) -> StorageResult<Vec<LinkRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_note_id, target_slug, target_note_id, link_text, context, line_number, link_type, created_at
             FROM links WHERE target_note_id = ?1"
        )?;

        let rows = stmt.query_map(params![target_note_id], LinkRecord::from_row)?;

        let mut links = Vec::new();
        for row in rows {
            links.push(row?);
        }
        Ok(links)
    }

    /// Get notes that cite a specific note (citation backlinks)
    pub fn get_citing_notes(&self, target_slug: &str) -> StorageResult<Vec<LinkRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_note_id, target_slug, target_note_id, link_text, context, line_number, link_type, created_at
             FROM links WHERE target_slug = ?1 AND link_type = 'citation'"
        )?;

        let rows = stmt.query_map(params![target_slug], LinkRecord::from_row)?;

        let mut links = Vec::new();
        for row in rows {
            links.push(row?);
        }
        Ok(links)
    }

    /// Get backlinks by slug (for notes that may not have resolved target_note_id)
    pub fn get_backlinks_by_slug(&self, target_slug: &str) -> StorageResult<Vec<LinkRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_note_id, target_slug, target_note_id, link_text, context, line_number, link_type, created_at
             FROM links WHERE target_slug = ?1"
        )?;

        let rows = stmt.query_map(params![target_slug], LinkRecord::from_row)?;

        let mut links = Vec::new();
        for row in rows {
            links.push(row?);
        }
        Ok(links)
    }

    /// Delete all links from a source note
    pub fn delete_from_source(&self, source_note_id: &str) -> StorageResult<usize> {
        let rows = self.conn.execute(
            "DELETE FROM links WHERE source_note_id = ?1",
            params![source_note_id],
        )?;
        Ok(rows)
    }

    /// Resolve pending links when a new note is created
    /// Updates target_note_id for links that point to this slug
    pub fn resolve_pending(&self, slug: &str, note_id: &str) -> StorageResult<usize> {
        let rows = self.conn.execute(
            "UPDATE links SET target_note_id = ?1 WHERE target_slug = ?2 AND target_note_id IS NULL",
            params![note_id, slug],
        )?;
        Ok(rows)
    }

    /// Find broken links (links where target note doesn't exist)
    pub fn find_broken(&self) -> StorageResult<Vec<LinkRecord>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT l.id, l.source_note_id, l.target_slug, l.target_note_id, l.link_text, l.context, l.line_number, l.link_type, l.created_at
            FROM links l
            LEFT JOIN notes n ON l.target_slug = n.slug
            WHERE n.id IS NULL
            "#
        )?;

        let rows = stmt.query_map([], LinkRecord::from_row)?;

        let mut links = Vec::new();
        for row in rows {
            links.push(row?);
        }
        Ok(links)
    }

    /// Get all links for graph building
    pub fn get_all(&self) -> StorageResult<Vec<LinkRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_note_id, target_slug, target_note_id, link_text, context, line_number, link_type, created_at
             FROM links"
        )?;

        let rows = stmt.query_map([], LinkRecord::from_row)?;

        let mut links = Vec::new();
        for row in rows {
            links.push(row?);
        }
        Ok(links)
    }

    /// Count links by type
    pub fn count_by_type(&self) -> StorageResult<(u64, u64)> {
        let wiki_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM links WHERE link_type = 'wiki'",
            [],
            |row| row.get(0),
        )?;

        let citation_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM links WHERE link_type = 'citation'",
            [],
            |row| row.get(0),
        )?;

        Ok((wiki_count as u64, citation_count as u64))
    }
}

/// Helper function to create Links from Database
impl super::Database {
    pub fn links(&self) -> Links<'_> {
        Links::new(self.conn())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Database, NoteRecord};

    fn setup_db() -> Database {
        let db = Database::in_memory().unwrap();

        // Insert some test notes
        let notes = db.notes();
        notes
            .insert(&NoteRecord {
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

        notes
            .insert(&NoteRecord {
                id: "note-2".to_string(),
                title: "Note 2".to_string(),
                slug: "note-2".to_string(),
                content: "Test content".to_string(),
                content_hash: "hash2".to_string(),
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
    fn test_insert_and_get_outgoing() {
        let db = setup_db();
        let links = db.links();

        let record = LinkRecord {
            id: None,
            source_note_id: "note-1".to_string(),
            target_slug: "note-2".to_string(),
            target_note_id: Some("note-2".to_string()),
            link_text: Some("see also".to_string()),
            context: Some("For more details [[note-2|see also]]".to_string()),
            line_number: Some(5),
            link_type: "wiki".to_string(),
            created_at: "2024-01-01T00:00:00Z".to_string(),
        };

        links.insert(&record).unwrap();

        let outgoing = links.get_outgoing("note-1").unwrap();
        assert_eq!(outgoing.len(), 1);
        assert_eq!(outgoing[0].target_slug, "note-2");
        assert_eq!(outgoing[0].link_type, "wiki");
    }

    #[test]
    fn test_backlinks() {
        let db = setup_db();
        let links = db.links();

        let record = LinkRecord {
            id: None,
            source_note_id: "note-1".to_string(),
            target_slug: "note-2".to_string(),
            target_note_id: Some("note-2".to_string()),
            link_text: None,
            context: None,
            line_number: Some(1),
            link_type: "wiki".to_string(),
            created_at: "2024-01-01T00:00:00Z".to_string(),
        };

        links.insert(&record).unwrap();

        let incoming = links.get_incoming("note-2").unwrap();
        assert_eq!(incoming.len(), 1);
        assert_eq!(incoming[0].source_note_id, "note-1");
    }

    #[test]
    fn test_citations() {
        let db = setup_db();
        let links = db.links();

        // Insert a wiki link
        links
            .insert(&LinkRecord {
                id: None,
                source_note_id: "note-1".to_string(),
                target_slug: "note-2".to_string(),
                target_note_id: Some("note-2".to_string()),
                link_text: None,
                context: None,
                line_number: Some(1),
                link_type: "wiki".to_string(),
                created_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        // Insert a citation link
        links
            .insert(&LinkRecord {
                id: None,
                source_note_id: "note-1".to_string(),
                target_slug: "note-2".to_string(),
                target_note_id: Some("note-2".to_string()),
                link_text: None,
                context: None,
                line_number: Some(2),
                link_type: "citation".to_string(),
                created_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        // Get all outgoing
        let all = links.get_outgoing("note-1").unwrap();
        assert_eq!(all.len(), 2);

        // Get only citations
        let citations = links.get_citations("note-1").unwrap();
        assert_eq!(citations.len(), 1);
        assert!(citations[0].is_citation());

        // Get only wiki links
        let wiki = links.get_wiki_links("note-1").unwrap();
        assert_eq!(wiki.len(), 1);
        assert!(wiki[0].is_wiki());
    }

    #[test]
    fn test_citing_notes() {
        let db = setup_db();
        let links = db.links();

        // note-1 cites note-2
        links
            .insert(&LinkRecord {
                id: None,
                source_note_id: "note-1".to_string(),
                target_slug: "note-2".to_string(),
                target_note_id: Some("note-2".to_string()),
                link_text: None,
                context: None,
                line_number: Some(1),
                link_type: "citation".to_string(),
                created_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        let citing = links.get_citing_notes("note-2").unwrap();
        assert_eq!(citing.len(), 1);
        assert_eq!(citing[0].source_note_id, "note-1");
    }
}
