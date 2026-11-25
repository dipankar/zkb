//! Detect git repository context from a vault path.

use std::path::{Path, PathBuf};

use git2::Repository;

use crate::error::{GitError, GitResult};

/// Detected git repository context for a vault.
pub struct GitContext {
    /// Absolute path to the vault root.
    vault_path: PathBuf,
    /// The discovered git repository, if any.
    repo: Option<Repository>,
}

impl std::fmt::Debug for GitContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GitContext")
            .field("vault_path", &self.vault_path)
            .field("is_git_repo", &self.is_git_repo())
            .field("branch", &self.current_branch())
            .field("commit", &self.head_commit())
            .finish()
    }
}

/// A change in the git working tree for a single file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitChange {
    Modified(PathBuf),
    Added(PathBuf),
    Deleted(PathBuf),
    Conflicted(PathBuf),
    Renamed { from: PathBuf, to: PathBuf },
}

impl GitContext {
    /// Discover whether `vault_path` lies inside a git repository.
    pub fn detect(vault_path: &Path) -> GitResult<Self> {
        let vault_path = vault_path.canonicalize().unwrap_or_else(|_| vault_path.to_path_buf());
        let repo = match Repository::discover(&vault_path) {
            Ok(r) => Some(r),
            Err(_) => None,
        };
        Ok(Self { vault_path, repo })
    }

    /// Returns true if the vault is inside a git repository.
    pub fn is_git_repo(&self) -> bool {
        self.repo.is_some()
    }

    /// Current branch name, if available.
    pub fn current_branch(&self) -> Option<String> {
        let repo = self.repo.as_ref()?;
        let head = repo.head().ok()?;
        let shorthand = head.shorthand()?;
        Some(shorthand.to_string())
    }

    /// HEAD commit short hash, if available.
    pub fn head_commit(&self) -> Option<String> {
        let repo = self.repo.as_ref()?;
        let head = repo.head().ok()?;
        let target = head.target()?;
        Some(format!("{}", target)[..8].to_string())
    }

    /// Full HEAD commit OID string, if available.
    pub fn head_commit_full(&self) -> Option<String> {
        let repo = self.repo.as_ref()?;
        let head = repo.head().ok()?;
        let target = head.target()?;
        Some(target.to_string())
    }

    /// Whether the working tree is clean (no uncommitted changes).
    pub fn is_clean(&self) -> bool {
        match self.repo.as_ref() {
            Some(repo) => {
                match repo.statuses(None) {
                    Ok(statuses) => statuses.is_empty(),
                    Err(_) => false,
                }
            }
            None => true,
        }
    }

    /// List working-tree changes relative to HEAD that touch the vault directory.
    pub fn working_tree_changes(&self) -> GitResult<Vec<GitChange>> {
        let repo = match self.repo.as_ref() {
            Some(r) => r,
            None => return Ok(Vec::new()),
        };

        let mut changes = Vec::new();
        let statuses = repo.statuses(None)?;

        for entry in statuses.iter() {
            let status = entry.status();
            let path = entry.path().unwrap_or("");
            let path_buf = PathBuf::from(path);

            // Filter to changes inside the vault directory
            let vault_relative = match self.vault_relative_path(&path_buf) {
                Some(p) => p,
                None => continue,
            };

            if status.is_conflicted() {
                changes.push(GitChange::Conflicted(vault_relative));
            } else if status.is_wt_deleted() || status.is_index_deleted() {
                changes.push(GitChange::Deleted(vault_relative));
            } else if status.is_wt_new() || status.is_index_new() {
                changes.push(GitChange::Added(vault_relative));
            } else if status.is_wt_renamed() || status.is_index_renamed() {
                // git2 doesn't give us the rename pair easily in status entry,
                // so we treat renames as modified for simplicity
                changes.push(GitChange::Modified(vault_relative));
            } else if status.is_wt_modified() || status.is_index_modified() {
                changes.push(GitChange::Modified(vault_relative));
            }
        }

        Ok(changes)
    }

    /// Return the path relative to the vault root, if the file is inside the vault.
    fn vault_relative_path(&self,
        path: &Path,
    ) -> Option<PathBuf> {
        let full_path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            // git status paths are repo-relative
            let repo_path = self.repo.as_ref()?.workdir()?;
            repo_path.join(path)
        };

        full_path.strip_prefix(&self.vault_path).ok().map(Path::to_path_buf)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    #[test]
    fn detect_no_git_repo() {
        let tmp = TempDir::new().unwrap();
        let ctx = GitContext::detect(tmp.path()).unwrap();
        assert!(!ctx.is_git_repo());
        assert!(ctx.current_branch().is_none());
        assert!(ctx.head_commit().is_none());
    }

    #[test]
    fn detect_git_repo() {
        let tmp = TempDir::new().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        // Need a HEAD reference for branch detection
        let sig = git2::Signature::now("Test", "test@example.com").unwrap();
        let tree_id = {
            let mut index = repo.index().unwrap();
            let id = index.write_tree().unwrap();
            repo.set_head("refs/heads/main").unwrap();
            id
        };
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            "initial",
            &tree,
            &[],
        )
        .unwrap();

        let ctx = GitContext::detect(tmp.path()).unwrap();
        assert!(ctx.is_git_repo());
        assert_eq!(ctx.current_branch(), Some("main".to_string()));
        assert!(ctx.head_commit().is_some());
        assert!(ctx.is_clean());
    }

    #[test]
    fn working_tree_changes_detected() {
        let tmp = TempDir::new().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();

        // Create a file and commit it
        fs::create_dir(tmp.path().join("notes")).unwrap();
        fs::write(tmp.path().join("notes/test.md"), "hello").unwrap();
        let sig = git2::Signature::now("Test", "test@example.com").unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("notes/test.md")).unwrap();
        index.write().unwrap();
        let tree_id = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        repo.set_head("refs/heads/main").unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "initial", &tree, &[])
            .unwrap();

        // Modify the file
        fs::write(tmp.path().join("notes/test.md"), "modified").unwrap();

        let ctx = GitContext::detect(tmp.path()).unwrap();
        let changes = ctx.working_tree_changes().unwrap();
        assert_eq!(changes.len(), 1);
        match &changes[0] {
            GitChange::Modified(p) => assert_eq!(p, &PathBuf::from("notes/test.md")),
            other => panic!("expected Modified, got {:?}", other),
        }
    }
}
