//! Git-aware integration for zkb knowledge bases.
//!
//! Provides tools to detect when a zkb vault lives inside a git repository,
//! reconcile the canonical SQLite store with git-changed mirror files, and
//! manage `.gitignore` entries for runtime files.

#![deny(unsafe_code)]
#![cfg_attr(
    not(test),
    warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

mod conflict;
mod context;
mod error;
mod guard;
mod ignore;
pub mod reconcile;

pub use conflict::{check_file, has_conflict_markers};
pub use context::{GitChange, GitContext};
pub use error::{GitError, GitResult};
pub use guard::{GitDriftInfo, GitReconcileReport, GitReconcileStrategy, GitVaultGuard};
pub use ignore::{GitignoreStatus, ensure_gitignore};
pub use reconcile::{RebuildReport, rebuild_from_mirrors};
