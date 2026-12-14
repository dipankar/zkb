//! Database schema and initialization

use rusqlite::{Connection, params};
use std::path::Path;

use crate::error::{StorageError, StorageResult};

/// Schema version for migrations
/// Version history:
/// - 1: Initial schema
/// - 2: Added link_type column for citation support
/// - 3: SQLite-only storage (content in DB), strict Zettelkasten types,
///       analytics tables, promotion history
/// - 4: Pack file attachments (pack_offset, alt_text)
const SCHEMA_VERSION: i32 = 4;

/// How long a connection waits on another connection's lock before
/// returning `SQLITE_BUSY`.
const BUSY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

/// Database wrapper for SQLite operations
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Open or create a database at the given path
    pub fn open(path: impl AsRef<Path>) -> StorageResult<Self> {
        let conn = Connection::open(path)?;
        // Another process (a CLI invocation, the MCP server, `zkb serve`) may
        // hold a SQLite write lock briefly. Wait for it instead of failing
        // immediately with SQLITE_BUSY.
        conn.busy_timeout(BUSY_TIMEOUT)?;
        let db = Self { conn };
        db.init()?;
        Ok(db)
    }

    /// Create an in-memory database (for testing)
    pub fn in_memory() -> StorageResult<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.init()?;
        Ok(db)
    }

    /// Get a reference to the underlying connection
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// Initialize the database schema
    fn init(&self) -> StorageResult<()> {
        self.conn.execute_batch("PRAGMA foreign_keys = ON;")?;

        // Check schema version
        let version = self.get_schema_version()?;

        if version == 0 {
            // Fresh database, create schema
            self.create_schema()?;
            self.set_schema_version(SCHEMA_VERSION)?;
        } else if version < SCHEMA_VERSION {
            // Need to migrate
            self.migrate(version)?;
        }

        Ok(())
    }

    /// Get current schema version
    fn get_schema_version(&self) -> StorageResult<i32> {
        let result: Result<i32, _> =
            self.conn
                .query_row("SELECT version FROM schema_version LIMIT 1", [], |row| {
                    row.get(0)
                });

        match result {
            Ok(v) => Ok(v),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(0),
            Err(rusqlite::Error::SqliteFailure(_, _)) => {
                // Table doesn't exist yet
                Ok(0)
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Set schema version
    fn set_schema_version(&self, version: i32) -> StorageResult<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO schema_version (id, version) VALUES (1, ?)",
            params![version],
        )?;
        Ok(())
    }

    /// Create initial schema
    fn create_schema(&self) -> StorageResult<()> {
        self.conn.execute_batch(SCHEMA_SQL)?;
        Ok(())
    }

    /// Run migrations from old_version to current
    fn migrate(&self, old_version: i32) -> StorageResult<()> {
        // Note: no backward compatibility. Only v3->v4 migration supported.
        if old_version < 3 {
            return Err(StorageError::Migration(
                "Database version too old. Create a new vault.".to_string(),
            ));
        }

        // Migration from version 3 to 4: Pack file attachments
        if old_version < 4 {
            self.conn.execute_batch(
                r#"
                ALTER TABLE attachments ADD COLUMN pack_offset INTEGER;
                ALTER TABLE attachments ADD COLUMN alt_text TEXT;
            "#,
            )?;
        }

        self.set_schema_version(SCHEMA_VERSION)?;
        Ok(())
    }

    /// Execute a function in a transaction
    pub fn transaction<F, T>(&self, f: F) -> StorageResult<T>
    where
        F: FnOnce(&Connection) -> StorageResult<T>,
    {
        self.conn.execute("BEGIN TRANSACTION", [])?;
        match f(&self.conn) {
            Ok(result) => {
                self.conn.execute("COMMIT", [])?;
                Ok(result)
            }
            Err(e) => {
                self.conn.execute("ROLLBACK", []).ok();
                Err(e)
            }
        }
    }

    /// Run `f` atomically: every statement it executes on this database is
    /// committed together or rolled back together if `f` returns `Err`.
    ///
    /// Implemented with a SQLite `SAVEPOINT`, so calls nest safely (an inner
    /// `atomic` inside an outer one becomes a nested savepoint) and the
    /// closure keeps using the ordinary repository accessors (`notes()`,
    /// `links()`, ...) rather than a separate transaction handle.
    pub fn atomic<T, E, F>(&self, f: F) -> Result<T, E>
    where
        F: FnOnce() -> Result<T, E>,
        E: From<rusqlite::Error>,
    {
        self.conn.execute_batch("SAVEPOINT zkb_atomic")?;
        match f() {
            Ok(value) => {
                self.conn.execute_batch("RELEASE zkb_atomic")?;
                Ok(value)
            }
            Err(e) => {
                // ROLLBACK TO undoes the work but leaves the savepoint open;
                // RELEASE then closes it (a no-op commit of nothing).
                let _ = self
                    .conn
                    .execute_batch("ROLLBACK TO zkb_atomic; RELEASE zkb_atomic");
                Err(e)
            }
        }
    }

    /// Vacuum the database
    pub fn vacuum(&self) -> StorageResult<()> {
        self.conn.execute("VACUUM", [])?;
        Ok(())
    }

    /// Get database statistics
    pub fn stats(&self) -> StorageResult<DbStats> {
        let note_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))?;

        let link_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM links", [], |row| row.get(0))?;

        let tag_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM tags", [], |row| row.get(0))?;

        let template_count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM templates", [], |row| row.get(0))?;

        let sequence_count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM sequences", [], |row| row.get(0))?;

        Ok(DbStats {
            note_count: note_count as u64,
            link_count: link_count as u64,
            tag_count: tag_count as u64,
            template_count: template_count as u64,
            sequence_count: sequence_count as u64,
        })
    }
}

/// Database statistics
#[derive(Debug, Clone)]
pub struct DbStats {
    pub note_count: u64,
    pub link_count: u64,
    pub tag_count: u64,
    pub template_count: u64,
    pub sequence_count: u64,
}

const SCHEMA_SQL: &str = r#"
-- Schema version tracking
CREATE TABLE IF NOT EXISTS schema_version (
    id INTEGER PRIMARY KEY,
    version INTEGER NOT NULL
);

-- Notes table (content stored directly in SQLite)
CREATE TABLE IF NOT EXISTS notes (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    slug TEXT UNIQUE NOT NULL,
    content TEXT NOT NULL DEFAULT '',
    content_hash TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    note_type TEXT DEFAULT 'permanent',
    source_path TEXT,
    metadata TEXT,
    folgezettel_id TEXT,
    source_url TEXT,
    source_authors TEXT,
    promoted_from TEXT,
    promoted_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_notes_slug ON notes(slug);
CREATE INDEX IF NOT EXISTS idx_notes_type ON notes(note_type);
CREATE INDEX IF NOT EXISTS idx_notes_created ON notes(created_at);
CREATE INDEX IF NOT EXISTS idx_notes_updated ON notes(updated_at);
CREATE UNIQUE INDEX IF NOT EXISTS idx_notes_folgezettel ON notes(folgezettel_id)
    WHERE folgezettel_id IS NOT NULL;

-- Links table (for [[references]] and [[^citations]])
CREATE TABLE IF NOT EXISTS links (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    target_slug TEXT NOT NULL,
    target_note_id TEXT REFERENCES notes(id) ON DELETE SET NULL,
    link_text TEXT,
    context TEXT,
    line_number INTEGER,
    link_type TEXT DEFAULT 'reference' NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE(source_note_id, target_slug, line_number)
);

CREATE INDEX IF NOT EXISTS idx_links_source ON links(source_note_id);
CREATE INDEX IF NOT EXISTS idx_links_target ON links(target_note_id);
CREATE INDEX IF NOT EXISTS idx_links_target_slug ON links(target_slug);
CREATE INDEX IF NOT EXISTS idx_links_type ON links(link_type);

-- Tags table
CREATE TABLE IF NOT EXISTS tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT UNIQUE NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_tags_name ON tags(name);

-- Note-tag junction table
CREATE TABLE IF NOT EXISTS note_tags (
    note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (note_id, tag_id)
);

CREATE INDEX IF NOT EXISTS idx_note_tags_note ON note_tags(note_id);
CREATE INDEX IF NOT EXISTS idx_note_tags_tag ON note_tags(tag_id);

-- Sequences (ordered collections of notes)
CREATE TABLE IF NOT EXISTS sequences (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    description TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Sequence items (ordered notes in a sequence)
CREATE TABLE IF NOT EXISTS sequence_items (
    sequence_id TEXT NOT NULL REFERENCES sequences(id) ON DELETE CASCADE,
    note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    PRIMARY KEY (sequence_id, note_id)
);

CREATE INDEX IF NOT EXISTS idx_sequence_items_seq ON sequence_items(sequence_id, position);

-- Templates table
CREATE TABLE IF NOT EXISTS templates (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    content TEXT NOT NULL DEFAULT '',
    content_hash TEXT NOT NULL DEFAULT '',
    variables TEXT,
    description TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Daily notes tracking
CREATE TABLE IF NOT EXISTS daily_notes (
    date TEXT PRIMARY KEY,
    note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    UNIQUE(note_id)
);

-- Attachments/media (data stored in pack file, not SQLite)
CREATE TABLE IF NOT EXISTS attachments (
    id TEXT PRIMARY KEY,
    note_id TEXT REFERENCES notes(id) ON DELETE SET NULL,
    filename TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    mime_type TEXT,
    size_bytes INTEGER NOT NULL,
    pack_offset INTEGER,
    alt_text TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_attachments_note ON attachments(note_id);
CREATE INDEX IF NOT EXISTS idx_attachments_hash ON attachments(content_hash);

-- Full-text search virtual table (FTS5)
CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(
    note_id UNINDEXED,
    title,
    content,
    tags,
    tokenize='porter unicode61'
);

-- Promotion history (audit trail)
CREATE TABLE IF NOT EXISTS promotion_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    original_note_id TEXT NOT NULL,
    promoted_note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    from_type TEXT NOT NULL,
    to_type TEXT NOT NULL,
    promoted_at TEXT NOT NULL,
    context TEXT
);

CREATE INDEX IF NOT EXISTS idx_promotion_original ON promotion_history(original_note_id);
CREATE INDEX IF NOT EXISTS idx_promotion_promoted ON promotion_history(promoted_note_id);

-- Precomputed graph metrics
CREATE TABLE IF NOT EXISTS node_metrics (
    note_id TEXT PRIMARY KEY REFERENCES notes(id) ON DELETE CASCADE,
    degree_in INTEGER DEFAULT 0,
    degree_out INTEGER DEFAULT 0,
    betweenness REAL DEFAULT 0.0,
    pagerank REAL DEFAULT 0.0,
    cluster_id INTEGER,
    computed_at TEXT NOT NULL
);

-- Community/cluster detection results
CREATE TABLE IF NOT EXISTS clusters (
    cluster_id INTEGER NOT NULL,
    note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    modularity_score REAL,
    computed_at TEXT NOT NULL,
    PRIMARY KEY (cluster_id, note_id)
);

-- Agent-facing connection suggestions
CREATE TABLE IF NOT EXISTS suggestions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    target_note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    suggestion_type TEXT NOT NULL,
    score REAL NOT NULL,
    reason TEXT,
    accepted_at TEXT,
    dismissed_at TEXT,
    created_at TEXT NOT NULL,
    UNIQUE(source_note_id, target_note_id, suggestion_type)
);
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_database() {
        let db = Database::in_memory().unwrap();
        let stats = db.stats().unwrap();
        assert_eq!(stats.note_count, 0);
    }

    #[test]
    fn test_schema_version() {
        let db = Database::in_memory().unwrap();
        let version = db.get_schema_version().unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }

    fn tag_count(db: &Database) -> i64 {
        db.conn()
            .query_row("SELECT COUNT(*) FROM tags", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn atomic_commits_on_ok() {
        let db = Database::in_memory().unwrap();
        db.atomic(|| -> StorageResult<()> {
            db.tags().get_or_create("kept")?;
            Ok(())
        })
        .unwrap();
        assert_eq!(tag_count(&db), 1);
    }

    #[test]
    fn atomic_rolls_back_on_err() {
        let db = Database::in_memory().unwrap();
        let result = db.atomic(|| -> StorageResult<()> {
            db.tags().get_or_create("discarded")?;
            Err(StorageError::Migration("boom".into()))
        });
        assert!(result.is_err());
        assert_eq!(tag_count(&db), 0);
        // The connection is usable (no dangling savepoint) afterwards.
        db.tags().get_or_create("after").unwrap();
        assert_eq!(tag_count(&db), 1);
    }

    #[test]
    fn atomic_nests() {
        let db = Database::in_memory().unwrap();
        db.atomic(|| -> StorageResult<()> {
            db.tags().get_or_create("outer")?;
            let inner = db.atomic(|| -> StorageResult<()> {
                db.tags().get_or_create("inner")?;
                Err(StorageError::Migration("inner fails".into()))
            });
            assert!(inner.is_err());
            Ok(())
        })
        .unwrap();
        assert_eq!(tag_count(&db), 1);
    }
}
