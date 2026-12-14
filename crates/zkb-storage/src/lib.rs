//! Storage layer for Zettelkasten Knowledge Base.
//!
//! SQLite-backed canonical store (`<vault>/.zkb/zkb.db`) plus the optional
//! grep-friendly filesystem mirror at `<vault>/notes/<slug>.md`. All write
//! operations through [`Vault`] acquire a cross-process advisory lock
//! ([`WriteGuard`]) so concurrent CLI invocations fail fast with
//! [`StorageError::VaultLocked`] instead of racing.
//!
//! Multi-tenant support via [`TenantRegistry`].

#![cfg_attr(
    not(test),
    warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod db;
pub mod error;
pub mod lock;
pub mod mirror;
pub mod pack;
pub mod root;
pub mod session;
pub mod sqlite_storage;
pub mod tenant;
pub mod vault;

pub use db::Database;
pub use error::{StorageError, StorageResult};
pub use lock::WriteGuard;
pub use mirror::{DriftAction, Mirror, MirrorFileStatus, MirrorFrontmatter, MirrorState};
pub use root::resolve_root;
/// Re-exported so callers can inspect [`StorageError::Database`] causes
/// (e.g. `SQLITE_BUSY`) without a separate, possibly mismatched dependency.
pub use rusqlite;
pub use session::{Closed, ReadSession, Reader, VaultState, WriteSession, Writer};
pub use sqlite_storage::SqliteStorage;
pub use tenant::{Tenant, TenantRegistry};
pub use vault::{Vault, VaultConfig, VaultOptions};
