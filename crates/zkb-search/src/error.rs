//! Error type for search and retrieval.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SearchError {
    #[error("Storage error: {0}")]
    Storage(#[from] zkb_storage::StorageError),

    #[error("Note not found: {0}")]
    NoteNotFound(String),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
}

/// Crate-internal `Result` alias. Note: distinct from the public hit type
/// [`crate::search::SearchResult`]; we deliberately use a different name here
/// to avoid collision.
pub type SearchOpResult<T> = Result<T, SearchError>;
