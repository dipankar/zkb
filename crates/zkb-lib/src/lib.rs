//! `zkb-lib` — single-dependency facade for the zkb knowledge base.
//!
//! External Rust programs should depend on this crate alone to maintain a
//! filesystem-backed knowledge base. Two access tiers are provided:
//!
//! 1. [`Zkb`] — ergonomic wrapper around [`zkb_storage::Vault`] for the 80% case
//!    (open vault, create/update/delete notes, search, run health). One dependency,
//!    no generics.
//!
//! 2. [`actions`] — every CLI command is also exposed as a typed library function
//!    (`Args` in, `Output` out). The CLI is a thin adapter on top; library
//!    consumers and the CLI share one code path.
//!
//! Storage contract: SQLite (`<vault>/.zkb/zkb.db`) is the canonical store. Note
//! mutations go through this library so that link/FTS/tag indexes stay consistent.
//! Filesystem reads of any future mirror directory are safe; hand-edits to that
//! mirror are detected as drift on next write.
//!
//! ## Re-exports
//!
//! All public types from the underlying crates are re-exported so consumers don't
//! need to add them as direct dependencies:
//!
//! - [`zkb_core`] — domain types (`Note`, `NoteType`, `Tag`, `WikiLink`, …)
//! - [`zkb_storage`] — `Vault`, `TenantRegistry`, `resolve_root`, `Mirror`, `WriteGuard`
//! - [`zkb_notes`] — note CRUD, attachments, promote, folgezettel, daily, import, templates, research
//! - [`zkb_search`] — full-text search and multi-hop retrieval
//! - [`zkb_synthesis`] — health scoring, synthesis, graph metrics
//! - [`skills`] — Claude Code skill packaging ([`zkb_skills`])
//! - [`templates`] — built-in note templates ([`zkb_templates`])
//!
//! ## Optional runtimes
//!
//! Behind cargo features so they're skipped by callers that only want the library:
//! - `server` → [`runtime::run_server`]
//! - `mcp` → [`runtime::run_mcp_server`]
//! - `backup` → [`runtime::backup`] module

#![deny(unsafe_code)]
#![warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub use zkb_core;
pub use zkb_notes;
pub use zkb_search;
pub use zkb_skills;
pub use zkb_skills as skills;
pub use zkb_storage;
pub use zkb_synthesis;
pub use zkb_templates;
pub use zkb_templates as templates;

#[cfg(feature = "server")]
pub use zkb_server;
#[cfg(feature = "mcp")]
pub use zkb_mcp;
#[cfg(feature = "backup")]
pub use zkb_backup;

#[cfg(feature = "git")]
pub use zkb_git;

pub mod actions;
mod error;
mod zkb;

pub use error::Error;
pub use zkb::Zkb;

/// Re-export of [`zkb_storage::session`] for type-state vault sessions.
///
/// Callers who want compile-time evidence of a write context (the cross-process
/// advisory lock held) should use [`session::WriteSession`] for batches of
/// mutations. One-shot writes via [`actions`] / [`Zkb`] handle locking
/// internally; this is the explicit, batched alternative.
pub use zkb_storage::session;
pub use zkb_storage::{ReadSession, WriteSession};

#[cfg(feature = "git")]
pub use zkb_git::{
    GitContext, GitDriftInfo, GitReconcileReport, GitReconcileStrategy, GitVaultGuard,
};

pub type Result<T> = std::result::Result<T, Error>;

/// Optional async runtime entry points. Each is gated behind a cargo feature.
#[cfg(any(feature = "server", feature = "mcp", feature = "backup"))]
pub mod runtime {
    #[cfg(feature = "server")]
    pub use zkb_server::run_server;

    #[cfg(feature = "mcp")]
    pub use zkb_mcp::run_mcp_server;

    #[cfg(feature = "backup")]
    pub mod backup {
        pub use zkb_backup::{
            parse_s3_url, BackupEntry, BackupError, BackupResult, BackupResultInfo, BackupService,
            S3Config,
        };
    }
}
