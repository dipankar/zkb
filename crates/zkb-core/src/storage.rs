//! Backend-agnostic read abstractions over a knowledge base.
//!
//! These traits let an external Rust program query a zkb-shaped knowledge base
//! without depending on `zkb-storage` (and therefore without locking themselves
//! into SQLite). The default implementation lives in `zkb-storage::SqliteStorage`,
//! which wraps the canonical SQLite store; alternative backends (in-memory,
//! remote API, Postgres, …) only need to implement the traits below.
//!
//! ## Why read-only?
//!
//! Mutations have invariants that reach beyond a single table — tag
//! reconciliation, link graph updates, FTS reindexing, mirror file emission,
//! the cross-process write lock. Those invariants live in [`zkb-notes`] and
//! [`zkb-storage`], not in the backend. So we expose mutation through the
//! existing service layer (`Zkb`, `actions::*`) rather than the trait. The
//! trait covers the parts of the API that are safe to plug different backends
//! behind: queries.
//!
//! ## Trait surface
//!
//! - [`NoteRepository`] — fetch single notes, list with filters, count.
//! - [`LinkGraph`] — outgoing / incoming wiki-links.
//! - [`SearchIndex`] — full-text search.
//! - [`Storage`] — convenience super-trait grouping the three.
//!
//! All trait methods return [`Result<T, CoreError>`]. Backend adapters wrap
//! their native errors into [`CoreError::Backend(String)`].

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::link::WikiLink;
use crate::note::{Note, NoteType};

pub type CoreStorageResult<T> = Result<T, CoreError>;

/// Pagination + filter envelope for note listings.
///
/// `limit = 0` means "no limit" by convention; backends should honour that.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct NoteQuery {
    pub note_type: Option<NoteType>,
    pub tag: Option<String>,
    pub limit: usize,
    pub offset: usize,
}

/// Lightweight note projection used by listings — full content stays out so
/// listing 10k notes doesn't drag 10k bodies through the wire.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteSummary {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub note_type: NoteType,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Single hit from a full-text search.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub note_id: String,
    pub title: String,
    pub slug: String,
    pub snippet: String,
    pub score: f64,
}

/// Read access to notes by id/slug and filtered listings.
pub trait NoteRepository {
    fn get_by_slug(&self, slug: &str) -> CoreStorageResult<Option<Note>>;
    fn get_by_id(&self, id: &str) -> CoreStorageResult<Option<Note>>;

    /// Identifier resolves either a slug or a stringified ID.
    fn get(&self, identifier: &str) -> CoreStorageResult<Option<Note>> {
        if let Some(n) = self.get_by_slug(identifier)? {
            return Ok(Some(n));
        }
        self.get_by_id(identifier)
    }

    fn list(&self, query: &NoteQuery) -> CoreStorageResult<Vec<NoteSummary>>;
    fn count(&self, query: &NoteQuery) -> CoreStorageResult<u64>;
    fn slug_exists(&self, slug: &str) -> CoreStorageResult<bool>;
}

/// Wiki-link graph navigation.
pub trait LinkGraph {
    fn outgoing(&self, note_id: &str) -> CoreStorageResult<Vec<WikiLink>>;
    fn incoming_slugs(&self, slug: &str) -> CoreStorageResult<Vec<String>>;
}

/// Full-text search backend.
pub trait SearchIndex {
    fn search(&self, query: &str, limit: usize, offset: usize)
        -> CoreStorageResult<Vec<SearchHit>>;
    fn count(&self, query: &str) -> CoreStorageResult<u64>;
}

/// Convenience super-trait. A backend that implements all three sub-traits
/// satisfies `Storage` automatically.
pub trait Storage: NoteRepository + LinkGraph + SearchIndex {}

impl<T: NoteRepository + LinkGraph + SearchIndex + ?Sized> Storage for T {}
