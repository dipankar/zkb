//! Storage layer for Zettelkasten Knowledge Base
//!
//! Pure SQLite-backed storage for notes, links, tags, and analytics.
//! Multi-tenant support via TenantRegistry.

pub mod db;
pub mod error;
pub mod pack;
pub mod root;
pub mod tenant;
pub mod vault;

pub use db::Database;
pub use error::{StorageError, StorageResult};
pub use root::resolve_root;
pub use tenant::{Tenant, TenantRegistry};
pub use vault::{Vault, VaultConfig};
