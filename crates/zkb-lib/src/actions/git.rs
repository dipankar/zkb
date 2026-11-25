//! Git-aware actions for reconciling a vault with its git repository.

use serde::{Deserialize, Serialize};

use crate::Result;

/// Strategy for reconciling git-caused drift.
#[cfg(feature = "git")]
pub use zkb_git::GitReconcileStrategy;

#[cfg(not(feature = "git"))]
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub enum GitReconcileStrategy {
    Report,
    Import,
    Overwrite,
}

/// Input for [`git_reconcile`].
#[derive(Debug, Clone, Default, Deserialize)]
pub struct GitReconcileArgs {
    pub strategy: Option<GitReconcileStrategy>,
}

/// Output for [`git_reconcile`].
#[derive(Debug, Clone, Serialize)]
pub struct GitReconcileOutput {
    pub strategy: String,
    pub imported: Vec<String>,
    pub overwritten: Vec<String>,
    pub skipped_conflicts: Vec<String>,
    pub errors: Vec<(String, String)>,
}

/// Output for [`git_status`].
#[derive(Debug, Clone, Serialize)]
pub struct GitStatusOutput {
    pub is_git_repo: bool,
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub clean: bool,
    pub drift_count: usize,
    pub conflict_count: usize,
}

/// Output for [`git_init`].
#[derive(Debug, Clone, Serialize)]
pub struct GitInitOutput {
    pub is_git_repo: bool,
    pub gitignore_path: String,
    pub added: Vec<String>,
    pub already_present: Vec<String>,
}

/// Reconcile the vault after git operations.
#[cfg(feature = "git")]
pub fn git_reconcile(
    vault: &zkb_storage::Vault,
    args: GitReconcileArgs,
) -> Result<GitReconcileOutput> {
    let guard = zkb_git::GitVaultGuard::new(vault)?;
    let strategy = args.strategy.unwrap_or(GitReconcileStrategy::Import);
    let report = guard.reconcile(strategy)?;

    Ok(GitReconcileOutput {
        strategy: format!("{:?}", report.strategy).to_lowercase(),
        imported: report.imported,
        overwritten: report.overwritten,
        skipped_conflicts: report.skipped_conflicts,
        errors: report.errors,
    })
}

/// Stub when git feature is disabled.
#[cfg(not(feature = "git"))]
pub fn git_reconcile(
    _vault: &zkb_storage::Vault,
    _args: GitReconcileArgs,
) -> Result<GitReconcileOutput> {
    Err(crate::Error::VaultRequired)
}

/// Get git status for the vault.
#[cfg(feature = "git")]
pub fn git_status(vault: &zkb_storage::Vault) -> Result<GitStatusOutput> {
    let guard = zkb_git::GitVaultGuard::new_optional(vault)?;
    let ctx = guard.context();

    let drift = guard.detect_git_drift().unwrap_or_default();
    let conflicts = guard.check_conflicts().unwrap_or_default();

    Ok(GitStatusOutput {
        is_git_repo: ctx.is_git_repo(),
        branch: ctx.current_branch(),
        commit: ctx.head_commit(),
        clean: ctx.is_clean(),
        drift_count: drift.len(),
        conflict_count: conflicts.len(),
    })
}

/// Stub when git feature is disabled.
#[cfg(not(feature = "git"))]
pub fn git_status(_vault: &zkb_storage::Vault) -> Result<GitStatusOutput> {
    Err(crate::Error::VaultRequired)
}

/// Initialize git integration for the vault.
#[cfg(feature = "git")]
pub fn git_init(vault: &zkb_storage::Vault) -> Result<GitInitOutput> {
    let guard = zkb_git::GitVaultGuard::new_optional(vault)?;
    let ctx = guard.context();

    if !ctx.is_git_repo() {
        return Ok(GitInitOutput {
            is_git_repo: false,
            gitignore_path: String::new(),
            added: Vec::new(),
            already_present: Vec::new(),
        });
    }

    // Discover repo root by walking up from vault root looking for .git
    let mut repo_root = None;
    let mut cur = Some(vault.root());
    while let Some(path) = cur {
        if path.join(".git").exists() {
            repo_root = Some(path.to_path_buf());
            break;
        }
        cur = path.parent();
    }

    let status = match repo_root {
        Some(root) => zkb_git::ensure_gitignore(&root)?,
        None => {
            return Ok(GitInitOutput {
                is_git_repo: true,
                gitignore_path: String::new(),
                added: Vec::new(),
                already_present: Vec::new(),
            });
        }
    };

    Ok(GitInitOutput {
        is_git_repo: true,
        gitignore_path: status.gitignore_path.to_string_lossy().to_string(),
        added: status.added,
        already_present: status.already_present,
    })
}

/// Stub when git feature is disabled.
#[cfg(not(feature = "git"))]
pub fn git_init(_vault: &zkb_storage::Vault) -> Result<GitInitOutput> {
    Err(crate::Error::VaultRequired)
}
