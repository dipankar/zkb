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
                reconciled: Vec::new(),
                errors: Vec::new(),
            });
        }
    };

    let drifted = mirror.detect_drift()?;
    let mut reconciled = Vec::new();
    let mut errors: Vec<(String, String)> = Vec::new();

    match strategy {
        SyncStrategy::Report => { /* enumerate only */ }

        SyncStrategy::Overwrite => {
            // For each drifted slug, fetch canonical content from SQLite and
            // re-emit. NoteService::update is the cleanest way to trigger a
            // mirror rewrite while keeping the lock + transaction invariants.
            let svc = NoteService::new(vault);
            for slug in &drifted {
                let note = match svc.get(slug) {
                    Ok(Some(n)) => n,
                    Ok(None) => {
                        errors.push((slug.clone(), "note absent in SQLite".into()));
                        continue;
                    }
                    Err(e) => {
                        errors.push((slug.clone(), e.to_string()));
                        continue;
                    }
                };
                // No-op update — the service will re-emit the mirror file
                // from canonical content.
                let req = UpdateNoteRequest {
                    content: Some(note.content.clone()),
                    ..Default::default()
                };
                match svc.update(slug, req) {
                    Ok(_) => reconciled.push(slug.clone()),
                    Err(e) => errors.push((slug.clone(), e.to_string())),
                }
            }
        }

        SyncStrategy::Import => {
            let svc = NoteService::new(vault);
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
        reconciled,
        errors,
    })
}
