//! Error type for note CRUD and the workflow operations layered on top.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum NotesError {
    #[error("Storage error: {0}")]
    Storage(#[from] zkb_storage::StorageError),

    #[error("Note not found: {0}")]
    NoteNotFound(String),

    #[error("Template not found: {0}")]
    TemplateNotFound(String),

    #[error("Sequence not found: {0}")]
    SequenceNotFound(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Duplicate slug: {0}")]
    DuplicateSlug(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
}

pub type NotesResult<T> = Result<T, NotesError>;
