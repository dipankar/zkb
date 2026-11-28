//! Storage error types

use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Content not found: {0}")]
    ContentNotFound(String),

    #[error("Note not found: {0}")]
    NoteNotFound(String),

    #[error("Duplicate slug: {0}")]
    DuplicateSlug(String),

    #[error("Invalid path: {0}")]
    InvalidPath(String),

    #[error("Migration error: {0}")]
    Migration(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Vault not initialized")]
    NotInitialized,

    #[error("Vault already exists at {0}")]
    AlreadyExists(String),

    #[error("Tenant not found: {0}")]
    TenantNotFound(String),

    #[error("Tenant already exists: {0}")]
    TenantAlreadyExists(String),

    #[error("Invalid tenant name: {0}")]
    InvalidTenantName(String),

    #[error("Vault is locked by another process: {path}")]
    VaultLocked { path: std::path::PathBuf },

    #[error(
        "Mirror file '{path}' diverges from canonical content (slug={slug}); call sync to reconcile"
    )]
    MirrorDrift {
        slug: String,
        path: std::path::PathBuf,
    },
}

pub type StorageResult<T> = Result<T, StorageError>;
