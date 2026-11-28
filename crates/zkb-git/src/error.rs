//! Error types for `zkb-git`.

use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum GitError {
    #[error("Git operation failed: {0}")]
    Git2(#[from] git2::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Storage error: {0}")]
    Storage(#[from] zkb_storage::StorageError),

    #[error("Notes error: {0}")]
    Notes(#[from] zkb_notes::NotesError),

    #[error("Not a git repository: {0}")]
    NotAGitRepo(PathBuf),

    #[error("Conflict markers found in mirror file: {slug} ({path})")]
    ConflictMarkers { slug: String, path: PathBuf },

    #[error(
        "Reconciliation aborted due to conflicts: {count} file(s) have unresolved git conflict markers"
    )]
    ConflictsAborted { count: usize },

    #[error("Invalid strategy: {0}")]
    InvalidStrategy(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

pub type GitResult<T> = Result<T, GitError>;
