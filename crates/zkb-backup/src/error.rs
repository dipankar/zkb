//! Backup error types

use thiserror::Error;

#[derive(Debug, Error)]
pub enum BackupError {
    #[error("Storage error: {0}")]
    Storage(#[from] zkb_storage::StorageError),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Object store error: {0}")]
    ObjectStore(#[from] object_store::Error),

    #[error("Backup error: {0}")]
    Backup(String),

    #[error("Restore error: {0}")]
    Restore(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

pub type BackupResult<T> = Result<T, BackupError>;
