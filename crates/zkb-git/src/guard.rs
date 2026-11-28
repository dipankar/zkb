//! Git-aware vault guard — pairs a [`Vault`] with [`GitContext`] to provide
//! git-aware operations.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use zkb_notes::crud::{NoteService, UpdateNoteRequest};
use zkb_storage::{Mirror, Vault};

use crate::context::{GitChange, GitContext};
use crate::error::{GitError, GitResult};
use crate::{check_file, has_conflict_markers};

/// Strategy for reconciling git-caused drift.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GitReconcileStrategy {
    /// Enumerate drifted files and conflicts only.
    Report,
    /// Import git-changed mirrors into SQLite (default).
    #[default]
    Import,
    /// Overwrite git-changed mirrors with canonical DB content.
    Overwrite,
}

impl std::str::FromStr for GitReconcileStrategy {
    type Err = GitError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "report" => Ok(GitReconcileStrategy::Report),
            "import" => Ok(GitReconcileStrategy::Import),
            "overwrite" => Ok(GitReconcileStrategy::Overwrite),
            other => Err(GitError::InvalidStrategy(other.to_string())),
        }
    }
}

/// Per-slug information about git-caused drift.
#[derive(Debug, Clone)]
pub struct GitDriftInfo {
    pub slug: String,
    pub path: PathBuf,
    pub has_conflict_markers: bool,
}

/// Result of a reconciliation operation.
#[derive(Debug, Clone, Default)]
pub struct GitReconcileReport {
    pub strategy: GitReconcileStrategy,
    pub imported: Vec<String>,
    pub overwritten: Vec<String>,
    pub skipped_conflicts: Vec<String>,
    pub errors: Vec<(String, String)>,
}

/// Pairs a [`Vault`] with a [`GitContext`] to provide git-aware operations.
pub struct GitVaultGuard<'a> {
    vault: &'a Vault,
    context: GitContext,
}

impl<'a> GitVaultGuard<'a> {
    /// Construct a guard from a vault.  Returns an error if the vault is not
    /// inside a git repository.
    pub fn new(vault: &'a Vault) -> GitResult<Self> {
        let context = GitContext::detect(vault.root())?;
        if !context.is_git_repo() {
            return Err(GitError::NotAGitRepo(vault.root().to_path_buf()));
        }
        Ok(Self { vault, context })
    }

    /// Construct a guard without requiring a git repo (operations will
    /// gracefully degrade).
    pub fn new_optional(vault: &'a Vault) -> GitResult<Self> {
        let context = GitContext::detect(vault.root())?;
        Ok(Self { vault, context })
    }

    /// Reference to the underlying vault.
    pub fn vault(&self) -> &Vault {
        self.vault
    }

    /// Reference to the git context.
    pub fn context(&self) -> &GitContext {
        &self.context
    }

    /// Detect drift that is caused by git operations (not hand-edits).
    ///
    /// Compares `MirrorState` checksums against on-disk BLAKE3 hashes, then
    /// filters to only those files that also appear in the git working-tree
    /// status.
    pub fn detect_git_drift(&self) -> GitResult<Vec<GitDriftInfo>> {
        let mirror = match self.vault.mirror() {
            Some(m) => m,
            None => return Ok(Vec::new()),
        };

        let drifted_slugs = mirror.detect_drift()?;
        if drifted_slugs.is_empty() {
            return Ok(Vec::new());
        }

        let changes = self.context.working_tree_changes()?;
        let changed_paths: HashSet<PathBuf> = changes
            .iter()
            .filter_map(|c| match c {
                GitChange::Modified(p)
                | GitChange::Added(p)
                | GitChange::Deleted(p)
                | GitChange::Conflicted(p) => Some(p.clone()),
                GitChange::Renamed { to, .. } => Some(to.clone()),
            })
            .collect();

        let notes_dir = self.vault.root().join("notes");
        let mut result = Vec::new();

        for slug in drifted_slugs {
            let mirror_path = notes_dir.join(format!("{}.md", slug));
            let relative = mirror_path
                .strip_prefix(self.vault.root())
                .unwrap_or(&mirror_path);

            if changed_paths.contains(relative) {
                let has_conflict_markers = if mirror_path.exists() {
                    match std::fs::read_to_string(&mirror_path) {
                        Ok(content) => has_conflict_markers(&content),
                        Err(_) => false,
                    }
                } else {
                    false
                };

                result.push(GitDriftInfo {
                    slug: slug.clone(),
                    path: mirror_path,
                    has_conflict_markers,
                });
            }
        }

        Ok(result)
    }

    /// Check all mirror files for git conflict markers.
    pub fn check_conflicts(&self) -> GitResult<Vec<GitDriftInfo>> {
        let notes_dir = self.vault.root().join("notes");
        if !notes_dir.exists() {
            return Ok(Vec::new());
        }

        let mut conflicts = Vec::new();
        for entry in std::fs::read_dir(&notes_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("md") {
                continue;
            }
            let content = std::fs::read_to_string(&path)?;
            if has_conflict_markers(&content) {
                let slug = path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                conflicts.push(GitDriftInfo {
                    slug,
                    path,
                    has_conflict_markers: true,
                });
            }
        }

        Ok(conflicts)
    }

    /// Reconcile the vault after git operations.
    ///
    /// - `Report`: enumerate git-drifted slugs and conflicts only.
    /// - `Import`: for each git-drifted slug with no conflict markers, read the
    ///   mirror file and upsert into SQLite via `NoteService::update` or
    ///   `NoteService::create`.
    /// - `Overwrite`: for each git-drifted slug, force the mirror to match the
    ///   current DB content.
    ///
    /// If conflict markers are found and strategy is `Import`, the operation
    /// fails fast with `GitError::ConflictsAborted`.
    pub fn reconcile(&self, strategy: GitReconcileStrategy) -> GitResult<GitReconcileReport> {
        let mirror = match self.vault.mirror() {
            Some(m) => m,
            None => {
                return Ok(GitReconcileReport {
                    strategy,
                    ..Default::default()
                });
            }
        };

        let drift = self.detect_git_drift()?;
        let mut report = GitReconcileReport {
            strategy,
            ..Default::default()
        };

        // Check for conflicts first
        let conflicts: Vec<_> = drift.iter().filter(|d| d.has_conflict_markers).collect();
        if !conflicts.is_empty() && strategy == GitReconcileStrategy::Import {
            return Err(GitError::ConflictsAborted {
                count: conflicts.len(),
            });
        }

        match strategy {
            GitReconcileStrategy::Report => {
                for info in drift {
                    if info.has_conflict_markers {
                        report.skipped_conflicts.push(info.slug);
                    }
                }
            }

            GitReconcileStrategy::Import => {
                let svc = NoteService::new(self.vault);
                for info in drift {
                    if info.has_conflict_markers {
                        report.skipped_conflicts.push(info.slug.clone());
                        continue;
                    }

                    let result = mirror.read_file(&info.slug);
                    let (body, existing_note) = match result {
                        Ok(Some((_yaml, body))) => {
                            let note = svc.get(&info.slug).ok().flatten();
                            (body, note)
                        }
                        Ok(None) => {
                            // File was deleted via git — propagate deletion
                            match svc.delete(&info.slug) {
                                Ok(_) => report.imported.push(info.slug.clone()),
                                Err(e) => report.errors.push((info.slug.clone(), e.to_string())),
                            }
                            continue;
                        }
                        Err(e) => {
                            report.errors.push((info.slug.clone(), e.to_string()));
                            continue;
                        }
                    };

                    match existing_note {
                        Some(note) => {
                            let req = UpdateNoteRequest {
                                content: Some(body),
                                ..Default::default()
                            };
                            match svc.update(&info.slug, req) {
                                Ok(_) => report.imported.push(info.slug.clone()),
                                Err(e) => report.errors.push((info.slug.clone(), e.to_string())),
                            }
                        }
                        None => {
                            // New file added via git — we need title from frontmatter
                            match mirror.read_file(&info.slug) {
                                Ok(Some((yaml_raw, body))) => {
                                    let yaml: zkb_storage::MirrorFrontmatter =
                                        match serde_yaml::from_str(&yaml_raw) {
                                            Ok(fm) => fm,
                                            Err(e) => {
                                                report.errors.push((
                                                    info.slug.clone(),
                                                    format!("Bad frontmatter: {e}"),
                                                ));
                                                continue;
                                            }
                                        };
                                    let title = yaml.title.clone();
                                    let note_type = yaml.note_type.parse().unwrap_or_default();
                                    let req = zkb_notes::crud::CreateNoteRequest {
                                        title,
                                        content: body,
                                        note_type,
                                        tags: yaml.tags.clone(),
                                        source_url: yaml.source_url.clone(),
                                        source_authors: yaml.source_authors.clone(),
                                        folgezettel_parent: yaml.folgezettel_id.clone(),
                                        ..Default::default()
                                    };
                                    match svc.create(req) {
                                        Ok(_) => report.imported.push(info.slug.clone()),
                                        Err(e) => {
                                            report.errors.push((info.slug.clone(), e.to_string()))
                                        }
                                    }
                                }
                                _ => {
                                    report.errors.push((
                                        info.slug.clone(),
                                        "Failed to read mirror for new note".to_string(),
                                    ));
                                }
                            }
                        }
                    }
                }
            }

            GitReconcileStrategy::Overwrite => {
                let svc = NoteService::new(self.vault);
                for info in drift {
                    match svc.get(&info.slug) {
                        Ok(Some(note)) => {
                            let req = UpdateNoteRequest {
                                content: Some(note.content.clone()),
                                ..Default::default()
                            };
                            match svc.update(&info.slug, req) {
                                Ok(_) => report.overwritten.push(info.slug.clone()),
                                Err(e) => report.errors.push((info.slug.clone(), e.to_string())),
                            }
                        }
                        Ok(None) => {
                            report
                                .errors
                                .push((info.slug.clone(), "note absent in SQLite".to_string()));
                        }
                        Err(e) => {
                            report.errors.push((info.slug.clone(), e.to_string()));
                        }
                    }
                }
            }
        }

        Ok(report)
    }
}
