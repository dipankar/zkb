//! Core error types

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Invalid note ID: {0}")]
    InvalidNoteId(String),

    #[error("Invalid slug: {0}")]
    InvalidSlug(String),

    #[error("Invalid content hash: {0}")]
    InvalidContentHash(String),

    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    /// Generic backend failure. Typically wrapped by storage adapters when
    /// returning results through the `storage` traits, since `zkb-core` itself
    /// has no knowledge of SQLite/HTTP/etc. backend errors.
    #[error("Storage backend error: {0}")]
    Backend(String),

    #[error("Note not found: {0}")]
    NoteNotFound(String),
}

pub type CoreResult<T> = Result<T, CoreError>;
