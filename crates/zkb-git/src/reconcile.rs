//! Reconciliation helpers for rebuilding a vault from its mirror files.
//!
//! This module provides bulk rebuild logic that can be used both by
//! [`GitVaultGuard::reconcile`] and as a standalone operation.

use std::collections::HashSet;

use zkb_notes::crud::{CreateNoteRequest, NoteService, UpdateNoteRequest};
use zkb_storage::Vault;

use crate::error::{GitError, GitResult};

/// Report from a full vault rebuild.
#[derive(Debug, Clone, Default)]
pub struct RebuildReport {
    pub created: Vec<String>,
    pub updated: Vec<String>,
    pub orphaned: Vec<String>,
    pub errors: Vec<(String, String)>,
}

/// Rebuild the canonical SQLite database from all mirror files in the vault.
///
/// 1. List all `<vault>/notes/*.md` files.
/// 2. Parse frontmatter + body via [`Mirror::read_file`].
/// 3. Upsert each note into SQLite via `NoteService`.
/// 4. Report DB notes that have no corresponding mirror (orphans).
///
/// **Does NOT delete orphaned notes** — the caller decides.
pub fn rebuild_from_mirrors(vault: &Vault) -> GitResult<RebuildReport> {
    let mirror = match vault.mirror() {
        Some(m) => m,
        None => return Ok(RebuildReport::default()),
    };

    let notes_dir = vault.root().join("notes");
    if !notes_dir.exists() {
        return Ok(RebuildReport::default());
    }

    let svc = NoteService::new(vault);
    let mut report = RebuildReport::default();
    let mut seen_slugs = HashSet::new();

    for entry in std::fs::read_dir(&notes_dir)? {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                report.errors.push(("unknown".to_string(), e.to_string()));
                continue;
            }
        };

        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }

        let slug = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        seen_slugs.insert(slug.clone());

        match mirror.read_file(&slug) {
            Ok(Some((yaml_raw, body))) => {
                let yaml: zkb_storage::MirrorFrontmatter = match serde_yaml::from_str(&yaml_raw) {
                    Ok(fm) => fm,
                    Err(e) => {
                        report
                            .errors
                            .push((slug.clone(), format!("Bad frontmatter: {e}")));
                        continue;
                    }
                };
                match svc.get(&slug) {
                    Ok(Some(_)) => {
                        let req = UpdateNoteRequest {
                            title: Some(yaml.title.clone()),
                            content: Some(body),
                            note_type: yaml.note_type.parse().ok(),
                            add_tags: yaml.tags.clone(),
                            ..Default::default()
                        };
                        match svc.update(&slug, req) {
                            Ok(_) => report.updated.push(slug.clone()),
                            Err(e) => report.errors.push((slug.clone(), e.to_string())),
                        }
                    }
                    Ok(None) => {
                        let title = yaml.title.clone();
                        let note_type = yaml.note_type.parse().unwrap_or_default();
                        let req = CreateNoteRequest {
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
                            Ok(_) => report.created.push(slug.clone()),
                            Err(e) => report.errors.push((slug.clone(), e.to_string())),
                        }
                    }
                    Err(e) => {
                        report.errors.push((slug.clone(), e.to_string()));
                    }
                }
            }
            Ok(None) => {
                // Mirror file disappeared between listing and reading
                report
                    .errors
                    .push((slug.clone(), "Mirror file disappeared".to_string()));
            }
            Err(e) => {
                report.errors.push((slug.clone(), e.to_string()));
            }
        }
    }

    // Find orphaned notes
    match svc.list(Default::default(), Default::default(), 10_000, 0) {
        Ok(list) => {
            for summary in list.notes {
                if !seen_slugs.contains(&summary.slug) {
                    report.orphaned.push(summary.slug.clone());
                }
            }
        }
        Err(e) => {
            report.errors.push(("list".to_string(), e.to_string()));
        }
    }

    Ok(report)
}
