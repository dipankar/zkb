//! Manage `.gitignore` entries for zkb runtime files.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::GitResult;

const ZKB_GITIGNORE_ENTRIES: &[&str] = &[
    "# zkb runtime files",
    ".zkb/zkb.db",
    ".zkb/attachments.pack",
    ".zkb/vault.lock",
    ".zkb/*.wal",
    ".zkb/*.shm",
];

/// Status of a `.gitignore` update operation.
#[derive(Debug, Clone)]
pub struct GitignoreStatus {
    pub gitignore_path: PathBuf,
    pub already_present: Vec<String>,
    pub added: Vec<String>,
}

/// Ensure that the `.gitignore` at `repo_root` contains the standard zkb
/// runtime entries.  Idempotent: will not duplicate existing lines.
pub fn ensure_gitignore(repo_root: &Path) -> GitResult<GitignoreStatus> {
    let gitignore_path = repo_root.join(".gitignore");

    let existing_content = if gitignore_path.exists() {
        fs::read_to_string(&gitignore_path)?
    } else {
        String::new()
    };

    let existing_lines: HashSet<String> = existing_content
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    let mut already_present = Vec::new();
    let mut to_add = Vec::new();

    for entry in ZKB_GITIGNORE_ENTRIES {
        let trimmed = entry.trim();
        if existing_lines.contains(trimmed) {
            already_present.push(trimmed.to_string());
        } else {
            to_add.push(trimmed.to_string());
        }
    }

    if !to_add.is_empty() {
        let mut new_content = existing_content;
        if !new_content.is_empty() && !new_content.ends_with('\n') {
            new_content.push('\n');
        }
        new_content.push('\n');
        for line in &to_add {
            new_content.push_str(line);
            new_content.push('\n');
        }
        fs::write(&gitignore_path, new_content)?;
    }

    Ok(GitignoreStatus {
        gitignore_path,
        already_present,
        added: to_add,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    #[test]
    fn creates_gitignore_from_scratch() {
        let tmp = TempDir::new().unwrap();
        let status = ensure_gitignore(tmp.path()).unwrap();
        assert!(status.gitignore_path.exists());
        assert!(!status.added.is_empty());

        let content = fs::read_to_string(&status.gitignore_path).unwrap();
        assert!(content.contains(".zkb/zkb.db"));
        assert!(content.contains(".zkb/vault.lock"));
    }

    #[test]
    fn idempotent_append() {
        let tmp = TempDir::new().unwrap();
        let _ = ensure_gitignore(tmp.path()).unwrap();
        let status2 = ensure_gitignore(tmp.path()).unwrap();
        assert!(status2.added.is_empty());
        assert!(!status2.already_present.is_empty());
    }
}
