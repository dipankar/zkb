//! Mirror sync action — reconcile hand-edits to `<vault>/notes/<slug>.md`.
//!
//! The filesystem mirror is a *derived* view; SQLite is canonical. When an
//! agent or user hand-edits a `.md` file, the next library write would either
//! silently overwrite (current default behaviour of [`DriftAction::Overwrite`])
//! or abort. `sync_mirror` lets the caller pick a reconciliation policy
//! explicitly, in bulk, before triggering a write.

use serde::{Deserialize, Serialize};

use zkb_notes::crud::{NoteService, UpdateNoteRequest};

use crate::{Result, Zkb};

/// What to do with each drifted slug.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SyncStrategy {
    /// Just enumerate drifted slugs — do not modify anything.
    Report,
    /// Discard the hand-edits and re-emit each mirror file from canonical SQLite content.
    Overwrite,
    /// Promote the on-disk hand-edited body into SQLite via `note_update`. The
    /// library re-emits the mirror after the update so checksums realign.
    Import,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SyncMirrorArgs {
    pub strategy: Option<SyncStrategy>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncMirrorOutput {
    pub strategy: String,
    pub drifted: Vec<String>,
    /// Slugs successfully reconciled (empty for `Report`).
    pub reconciled: Vec<String>,
    /// Notes whose mirror file is untouched but older than SQLite.
    #[serde(default)]
    pub stale: Vec<String>,
    /// Notes in SQLite with no mirror file.
    #[serde(default)]
    pub missing: Vec<String>,
    /// `notes/<slug>.md` files with no matching note. Reported only, never deleted.
    #[serde(default)]
    pub orphaned: Vec<String>,
    /// Slugs where reconciliation failed, paired with the error message.
    pub errors: Vec<(String, String)>,
}

pub fn sync_mirror(vault: &zkb_storage::Vault, args: SyncMirrorArgs) -> Result<SyncMirrorOutput> {
    let strategy = args.strategy.unwrap_or(SyncStrategy::Report);
    let mirror = match vault.mirror() {
        Some(m) => m,
        None => {
            // Mirror disabled — nothing to sync.
            return Ok(SyncMirrorOutput {
                strategy: format!("{:?}", strategy).to_lowercase(),
                drifted: Vec::new(),
                stale: Vec::new(),
                missing: Vec::new(),
                orphaned: Vec::new(),
                reconciled: Vec::new(),
                errors: Vec::new(),
            });
        }
    };

    // Hold the vault write lock for the whole reconciliation so no other
    // writer changes notes between drift detection and repair.
    let _write_guard = vault.lock_for_write()?;
    let svc = NoteService::new(vault);
    let drifted = mirror.detect_drift()?;
    let audit = svc.mirror_audit()?;
    let mut reconciled = Vec::new();
    let mut errors: Vec<(String, String)> = Vec::new();

    // Stale and missing files carry no hand-edits, so SQLite wins for both
    // `overwrite` and `import`.
    let rewrite =
        |slug: &String, reconciled: &mut Vec<String>, errors: &mut Vec<(String, String)>| match svc
            .rewrite_mirror(slug)
        {
            Ok(true) => reconciled.push(slug.clone()),
            Ok(false) => errors.push((slug.clone(), "note absent in SQLite".into())),
            Err(e) => errors.push((slug.clone(), e.to_string())),
        };

    match strategy {
        SyncStrategy::Report => { /* enumerate only */ }

        SyncStrategy::Overwrite => {
            // Re-emit each drifted file from canonical SQLite content without
            // touching SQLite (no `updated_at` bump).
            for slug in drifted.iter().chain(&audit.stale).chain(&audit.missing) {
                rewrite(slug, &mut reconciled, &mut errors);
            }
        }

        SyncStrategy::Import => {
            for slug in audit.stale.iter().chain(&audit.missing) {
                rewrite(slug, &mut reconciled, &mut errors);
            }
            for slug in &drifted {
                let body = match mirror.read_file(slug) {
                    Ok(Some((_yaml, body))) => body,
                    Ok(None) => {
                        // File was deleted — propagate as deletion.
                        match svc.delete(slug) {
                            Ok(_) => reconciled.push(slug.clone()),
                            Err(e) => errors.push((slug.clone(), e.to_string())),
                        }
                        continue;
                    }
                    Err(e) => {
                        errors.push((slug.clone(), e.to_string()));
                        continue;
                    }
                };
                let req = UpdateNoteRequest {
                    content: Some(body),
                    ..Default::default()
                };
                match svc.update(slug, req) {
                    Ok(_) => reconciled.push(slug.clone()),
                    Err(e) => errors.push((slug.clone(), e.to_string())),
                }
            }
        }
    }

    Ok(SyncMirrorOutput {
        strategy: match strategy {
            SyncStrategy::Report => "report",
            SyncStrategy::Overwrite => "overwrite",
            SyncStrategy::Import => "import",
        }
        .to_string(),
        drifted,
        stale: audit.stale,
        missing: audit.missing,
        orphaned: audit.orphaned,
        reconciled,
        errors,
    })
}
