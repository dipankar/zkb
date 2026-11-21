//! Error type for health scoring and synthesis.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SynthesisError {
    #[error("Storage error: {0}")]
    Storage(#[from] zkb_storage::StorageError),

    #[error("Note not found: {0}")]
    NoteNotFound(String),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
}

pub type SynthesisResult<T> = Result<T, SynthesisError>;
