//! Storage layer for Zettelkasten Knowledge Base
//!
//! Provides:
//! - Content-addressed storage (CAS) for note content and attachments
//! - SQLite database for metadata, links, tags, and search

pub mod cas;
pub mod db;
pub mod error;
pub mod vault;

pub use cas::ContentStore;
pub use db::Database;
pub use error::{StorageError, StorageResult};
pub use vault::{Vault, VaultConfig};
