//! Full-text search using FTS5

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::error::StorageResult;

/// Search hit from FTS
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub note_id: String,
    pub title: String,
    pub snippet: String,
    pub rank: f64,
}

/// Full-text search operations
pub struct Fts<'a> {
    conn: &'a Connection,
}

impl<'a> Fts<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Index a note for full-text search
    pub fn index(
        &self,
        note_id: &str,
        title: &str,
        content: &str,
        tags: &[String],
    ) -> StorageResult<()> {
        let tags_str = tags.join(" ");

        // Delete existing entry
        self.conn
            .execute("DELETE FROM notes_fts WHERE note_id = ?1", params![note_id])?;

        // Insert new entry
        self.conn.execute(
            "INSERT INTO notes_fts (note_id, title, content, tags) VALUES (?1, ?2, ?3, ?4)",
            params![note_id, title, content, tags_str],
        )?;

        Ok(())
    }

    /// Remove a note from the search index
    pub fn remove(&self, note_id: &str) -> StorageResult<()> {
        self.conn
            .execute("DELETE FROM notes_fts WHERE note_id = ?1", params![note_id])?;
        Ok(())
    }

    /// Search notes
    pub fn search(
        &self,
        query: &str,
        limit: usize,
        offset: usize,
    ) -> StorageResult<Vec<SearchHit>> {
        let fts_query = prepare_fts_query(query);
        // An empty MATCH expression is an FTS5 syntax error; nothing matches it.
        if fts_query.is_empty() {
            return Ok(Vec::new());
        }

        let mut stmt = self.conn.prepare(
            r#"
            SELECT
                note_id,
                title,
                snippet(notes_fts, 2, '<mark>', '</mark>', '...', 32) as snippet,
                bm25(notes_fts) as rank
            FROM notes_fts
            WHERE notes_fts MATCH ?1
            ORDER BY rank
            LIMIT ?2 OFFSET ?3
            "#,
        )?;

        let rows = stmt.query_map(params![fts_query, limit as i64, offset as i64], |row| {
            Ok(SearchHit {
                note_id: row.get(0)?,
                title: row.get(1)?,
                snippet: row.get(2)?,
                rank: row.get::<_, f64>(3)?.abs(),
            })
        })?;

        let mut hits = Vec::new();
        for row in rows {
            hits.push(row?);
        }
        Ok(hits)
    }

    /// Count search results
    pub fn count(&self, query: &str) -> StorageResult<u64> {
        let fts_query = prepare_fts_query(query);
        if fts_query.is_empty() {
            return Ok(0);
        }

        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM notes_fts WHERE notes_fts MATCH ?1",
            params![fts_query],
            |row| row.get(0),
        )?;

        Ok(count as u64)
    }

    /// Search in titles only
    pub fn search_titles(&self, query: &str, limit: usize) -> StorageResult<Vec<SearchHit>> {
        let terms = prepare_fts_query(query);
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let fts_query = format!("title:{}", terms);

        let mut stmt = self.conn.prepare(
            r#"
            SELECT
                note_id,
                title,
                '' as snippet,
                bm25(notes_fts) as rank
            FROM notes_fts
            WHERE notes_fts MATCH ?1
            ORDER BY rank
            LIMIT ?2
            "#,
        )?;

        let rows = stmt.query_map(params![fts_query, limit as i64], |row| {
            Ok(SearchHit {
                note_id: row.get(0)?,
                title: row.get(1)?,
                snippet: row.get(2)?,
                rank: row.get::<_, f64>(3)?.abs(),
            })
        })?;

        let mut hits = Vec::new();
        for row in rows {
            hits.push(row?);
        }
        Ok(hits)
    }

    /// Rebuild the entire FTS index
    pub fn rebuild(&self) -> StorageResult<()> {
        self.conn.execute("DELETE FROM notes_fts", [])?;

        // Re-index all notes (caller should provide content from CAS)
        // This is typically called with actual content from the Vault level
        Ok(())
    }
}

/// Prepare query string for FTS5
fn prepare_fts_query(query: &str) -> String {
    let terms: Vec<&str> = query.split_whitespace().collect();

    if terms.is_empty() {
        return String::new();
    }

    if terms.len() == 1 {
        // Single term: prefix match
        format!("{}*", escape_fts(terms[0]))
    } else {
        // Multiple terms: AND them together with prefix on last
        let Some((last, rest)) = terms.split_last() else {
            return String::new();
        };
        let mut parts: Vec<String> = rest.iter().map(|t| escape_fts(t)).collect();
        parts.push(format!("{}*", escape_fts(last)));
        parts.join(" ")
    }
}

/// Escape special FTS5 characters
fn escape_fts(term: &str) -> String {
    // Wrap in quotes if contains special chars
    if term.contains(|c: char| !c.is_alphanumeric() && c != '-' && c != '_') {
        format!("\"{}\"", term.replace('"', "\"\""))
    } else {
        term.to_string()
    }
}

/// Helper function to create Fts from Database
impl super::Database {
    pub fn fts(&self) -> Fts<'_> {
        Fts::new(self.conn())
    }
}

#[cfg(test)]
mod tests {

    use crate::db::Database;

    #[test]
    fn blank_query_matches_nothing_instead_of_erroring() {
        let db = Database::in_memory().unwrap();
        db.fts().index("n1", "Title", "body", &[]).unwrap();
        assert!(db.fts().search("   ", 10, 0).unwrap().is_empty());
        assert_eq!(db.fts().count("").unwrap(), 0);
        assert!(db.fts().search_titles("", 10).unwrap().is_empty());
    }

    #[test]
    fn test_index_and_search() {
        let db = Database::in_memory().unwrap();
        let fts = db.fts();

        fts.index(
            "note-1",
            "Rust Programming",
            "This is a note about Rust programming language and memory safety.",
            &["rust".to_string(), "programming".to_string()],
        )
        .unwrap();

        fts.index(
            "note-2",
            "Python Basics",
            "Python is a great language for beginners.",
            &["python".to_string()],
        )
        .unwrap();

        let results = fts.search("rust", 10, 0).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].note_id, "note-1");
    }

    #[test]
    fn test_search_multiple_terms() {
        let db = Database::in_memory().unwrap();
        let fts = db.fts();

        fts.index(
            "note-1",
            "Memory Safety in Rust",
            "Rust provides memory safety without garbage collection.",
            &["rust".to_string()],
        )
        .unwrap();

        let results = fts.search("memory safety", 10, 0).unwrap();
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_search_titles() {
        let db = Database::in_memory().unwrap();
        let fts = db.fts();

        fts.index("note-1", "Rust Guide", "content", &[]).unwrap();
        fts.index("note-2", "Python Guide", "rust in the content", &[])
            .unwrap();

        let results = fts.search_titles("rust", 10).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].note_id, "note-1");
    }

    #[test]
    fn test_remove() {
        let db = Database::in_memory().unwrap();
        let fts = db.fts();

        fts.index("note-1", "Test Note", "test content", &[])
            .unwrap();

        let results = fts.search("test", 10, 0).unwrap();
        assert_eq!(results.len(), 1);

        fts.remove("note-1").unwrap();

        let results = fts.search("test", 10, 0).unwrap();
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_count() {
        let db = Database::in_memory().unwrap();
        let fts = db.fts();

        for i in 1..=5 {
            fts.index(
                &format!("note-{}", i),
                &format!("Note {}", i),
                "common search term here",
                &[],
            )
            .unwrap();
        }

        let count = fts.count("common").unwrap();
        assert_eq!(count, 5);
    }
}
