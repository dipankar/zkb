//! Filesystem mirror — grep-friendly read view derived from SQLite.
//!
//! ## Storage contract
//!
//! SQLite (`<vault>/.zkb/zkb.db`) is the canonical store. Notes are *also*
//! emitted as plain `.md` files under `<vault>/notes/<slug>.md` whenever they
//! are created or updated through the library. This makes:
//!
//! - **Reads** trivially scriptable: `rg` / `cat` / editors all work directly
//!   against the mirror; agents do not need to go through SQLite for content.
//! - **Writes** must go through `zkb-lib` actions or `NoteService`. Hand-edits
//!   to the mirror are detected as drift on the next library write (see
//!   [`MirrorState::detect_drift`]).
//!
//! The mirror is intentionally one-way: the library writes it, never reads
//! from it. Truth lives in SQLite.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{StorageError, StorageResult};

/// Frontmatter persisted at the top of each mirror file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorFrontmatter {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub note_type: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_authors: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folgezettel_id: Option<String>,
}

/// Persisted index of the mirror's last-known checksums for drift detection.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct MirrorState {
    /// Map of slug → BLAKE3 checksum of the file the library last wrote.
    #[serde(default)]
    pub checksums: HashMap<String, String>,
}

/// Result of [`Mirror::status`] for one note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorFileStatus {
    /// The file matches what the library would write from SQLite.
    Current,
    /// The file was changed (or deleted) outside the library since the last write.
    HandEdited,
    /// The file is untouched since the library wrote it, but SQLite has moved on.
    Stale,
    /// No file and no record of ever writing one.
    Missing,
}

#[derive(Debug, Clone, Copy)]
pub enum DriftAction {
    /// Discard hand-edits and overwrite with canonical SQLite content.
    Overwrite,
    /// Reject the write — caller must reconcile manually.
    Abort,
}

/// Filesystem mirror writer scoped to one vault.
pub struct Mirror {
    notes_dir: PathBuf,
    state_path: PathBuf,
}

impl Mirror {
    pub fn new(vault_root: &Path) -> Self {
        Self {
            notes_dir: vault_root.join("notes"),
            state_path: vault_root.join(".zkb").join("mirror.state"),
        }
    }

    pub fn notes_dir(&self) -> &Path {
        &self.notes_dir
    }

    fn ensure_dir(&self) -> StorageResult<()> {
        fs::create_dir_all(&self.notes_dir)?;
        Ok(())
    }

    fn load_state(&self) -> MirrorState {
        match fs::read_to_string(&self.state_path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
            Err(_) => MirrorState::default(),
        }
    }

    fn save_state(&self, state: &MirrorState) -> StorageResult<()> {
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(state)
            .map_err(|e| StorageError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        atomic_write(&self.state_path, json.as_bytes())?;
        Ok(())
    }

    fn slug_path(&self, slug: &str) -> PathBuf {
        self.notes_dir.join(format!("{}.md", slug))
    }

    fn render(frontmatter: &MirrorFrontmatter, body: &str) -> StorageResult<String> {
        let yaml = serde_yaml::to_string(frontmatter)
            .map_err(|e| StorageError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        let mut out = String::with_capacity(yaml.len() + body.len() + 16);
        out.push_str("---\n");
        out.push_str(&yaml);
        if !yaml.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("---\n\n");
        out.push_str(body);
        if !body.ends_with('\n') {
            out.push('\n');
        }
        Ok(out)
    }

    /// Write `<slug>.md` atomically. Returns the file's BLAKE3 checksum.
    ///
    /// `drift_action` controls behaviour when the existing mirror file's
    /// checksum doesn't match the last-known checksum recorded in
    /// `mirror.state` — i.e. a hand-edit happened between library writes.
    pub fn write_note(
        &self,
        frontmatter: &MirrorFrontmatter,
        body: &str,
        drift_action: DriftAction,
    ) -> StorageResult<String> {
        ensure_safe_slug(&frontmatter.slug)?;
        self.ensure_dir()?;
        let slug = frontmatter.slug.clone();
        let path = self.slug_path(&slug);
        let mut state = self.load_state();

        // Drift check.
        if path.exists() {
            let on_disk = fs::read(&path)?;
            let actual = blake3::hash(&on_disk).to_hex().to_string();
            if let Some(known) = state.checksums.get(&slug) {
                if &actual != known {
                    match drift_action {
                        DriftAction::Abort => {
                            return Err(StorageError::MirrorDrift {
                                slug,
                                path: path.clone(),
                            });
                        }
                        DriftAction::Overwrite => { /* fall through, overwrite */ }
                    }
                }
            }
        }

        let content = Self::render(frontmatter, body)?;
        atomic_write(&path, content.as_bytes())?;

        let new_checksum = blake3::hash(content.as_bytes()).to_hex().to_string();
        state.checksums.insert(slug, new_checksum.clone());
        self.save_state(&state)?;
        Ok(new_checksum)
    }

    /// Remove a slug from the mirror (and its checksum entry).
    pub fn delete_note(&self, slug: &str) -> StorageResult<()> {
        ensure_safe_slug(slug)?;
        let path = self.slug_path(slug);
        if path.exists() {
            fs::remove_file(&path)?;
        }
        let mut state = self.load_state();
        state.checksums.remove(slug);
        self.save_state(&state)?;
        Ok(())
    }

    /// Path to the mirror file for `slug` (no existence check).
    pub fn path_for(&self, slug: &str) -> std::path::PathBuf {
        self.slug_path(slug)
    }

    /// Read a mirror file and split it into frontmatter + body. Returns
    /// `Ok(None)` if the file is absent. This is the canonical way to
    /// inspect a hand-edited note before reconciliation: callers compare the
    /// returned body to the SQLite-canonical content and apply a drift
    /// strategy.
    pub fn read_file(&self, slug: &str) -> StorageResult<Option<(String, String)>> {
        let path = self.slug_path(slug);
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&path)?;
        Ok(Some(split_frontmatter(&raw)))
    }

    /// Compare the mirror file for `frontmatter.slug` with what the library
    /// would write for the given canonical (SQLite) frontmatter and body.
    ///
    /// Unlike [`Self::detect_drift`], which only notices hand-edits, this also
    /// catches the mirror falling *behind* SQLite (e.g. a crash between the
    /// SQLite commit and the mirror write, a restored database, or a vault
    /// that was written with the mirror disabled).
    pub fn status(
        &self,
        frontmatter: &MirrorFrontmatter,
        body: &str,
    ) -> StorageResult<MirrorFileStatus> {
        ensure_safe_slug(&frontmatter.slug)?;
        let path = self.slug_path(&frontmatter.slug);
        let state = self.load_state();
        let known = state.checksums.get(&frontmatter.slug);
        if !path.exists() {
            return Ok(if known.is_some() {
                MirrorFileStatus::HandEdited
            } else {
                MirrorFileStatus::Missing
            });
        }
        let on_disk = fs::read(&path)?;
        let actual = blake3::hash(&on_disk).to_hex().to_string();
        let expected = Self::render(frontmatter, body)?;
        if on_disk == expected.as_bytes() {
            return Ok(MirrorFileStatus::Current);
        }
        match known {
            Some(k) if *k == actual => Ok(MirrorFileStatus::Stale),
            _ => Ok(MirrorFileStatus::HandEdited),
        }
    }

    /// Slugs of `notes/*.md` files on disk (excluding temp files).
    pub fn files_on_disk(&self) -> StorageResult<Vec<String>> {
        let mut slugs = Vec::new();
        let entries = match fs::read_dir(&self.notes_dir) {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(slugs),
            Err(e) => return Err(e.into()),
        };
        for entry in entries {
            let name = entry?.file_name();
            let Some(name) = name.to_str() else { continue };
            if name.starts_with('.') {
                continue;
            }
            if let Some(slug) = name.strip_suffix(".md") {
                slugs.push(slug.to_string());
            }
        }
        slugs.sort();
        Ok(slugs)
    }

    /// Return slugs whose on-disk file diverges from the last-known checksum.
    pub fn detect_drift(&self) -> StorageResult<Vec<String>> {
        let state = self.load_state();
        let mut drifted = Vec::new();
        for (slug, known) in &state.checksums {
            let path = self.slug_path(slug);
            if !path.exists() {
                drifted.push(slug.clone());
                continue;
            }
            let bytes = fs::read(&path)?;
            let actual = blake3::hash(&bytes).to_hex().to_string();
            if &actual != known {
                drifted.push(slug.clone());
            }
        }
        Ok(drifted)
    }
}

/// Refuse slugs that would escape `notes/` or create hidden files.
fn ensure_safe_slug(slug: &str) -> StorageResult<()> {
    if slug.is_empty()
        || slug.starts_with('.')
        || slug.contains(['/', '\\'])
        || slug.chars().any(char::is_control)
    {
        return Err(StorageError::InvalidPath(format!(
            "slug {slug:?} is not a safe mirror file name"
        )));
    }
    Ok(())
}

/// Split a mirror-file string into `(frontmatter_yaml, body)`. If no
/// frontmatter delimiter is present, returns `("", entire content)`.
fn split_frontmatter(raw: &str) -> (String, String) {
    let trimmed = raw
        .strip_prefix("---\n")
        .or_else(|| raw.strip_prefix("---\r\n"));
    if let Some(rest) = trimmed {
        if let Some(end) = rest.find("\n---") {
            let yaml = rest[..end].to_string();
            let body_start = end + "\n---".len();
            let body = rest[body_start..]
                .trim_start_matches('\n')
                .trim_start_matches("\r\n")
                .to_string();
            return (yaml, body);
        }
    }
    (String::new(), raw.to_string())
}

/// Atomic write: tempfile in the same directory + rename.
fn atomic_write(path: &Path, bytes: &[u8]) -> StorageResult<()> {
    let parent = path.parent().ok_or_else(|| {
        StorageError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "no parent directory",
        ))
    })?;
    fs::create_dir_all(parent)?;
    let tmp = parent.join(format!(
        ".{}.tmp",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("mirror")
    ));
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn fm(slug: &str) -> MirrorFrontmatter {
        MirrorFrontmatter {
            id: "01ABC".into(),
            title: "Hello".into(),
            slug: slug.into(),
            note_type: "permanent".into(),
            tags: vec!["x".into()],
            created_at: "2026-01-01T00:00:00Z".into(),
            updated_at: "2026-01-01T00:00:00Z".into(),
            source_url: None,
            source_authors: vec![],
            folgezettel_id: None,
        }
    }

    #[test]
    fn writes_and_reads_back() {
        let dir = TempDir::new().unwrap();
        let m = Mirror::new(dir.path());
        m.write_note(&fm("hello"), "world", DriftAction::Overwrite)
            .unwrap();

        let written = std::fs::read_to_string(dir.path().join("notes/hello.md")).unwrap();
        assert!(written.starts_with("---\n"));
        assert!(written.contains("slug: hello"));
        assert!(written.contains("title: Hello"));
        assert!(written.contains("world"));
    }

    #[test]
    fn detects_drift_after_hand_edit() {
        let dir = TempDir::new().unwrap();
        let m = Mirror::new(dir.path());
        m.write_note(&fm("a"), "v1", DriftAction::Overwrite)
            .unwrap();

        // Hand-edit
        std::fs::write(dir.path().join("notes/a.md"), b"hand-edited\n").unwrap();
        let drift = m.detect_drift().unwrap();
        assert_eq!(drift, vec!["a".to_string()]);
    }

    #[test]
    fn write_with_abort_after_drift_errors() {
        let dir = TempDir::new().unwrap();
        let m = Mirror::new(dir.path());
        m.write_note(&fm("a"), "v1", DriftAction::Overwrite)
            .unwrap();
        std::fs::write(dir.path().join("notes/a.md"), b"hand-edited\n").unwrap();

        let err = m
            .write_note(&fm("a"), "v2", DriftAction::Abort)
            .unwrap_err();
        assert!(matches!(err, StorageError::MirrorDrift { .. }));
    }

    #[test]
    fn delete_removes_file_and_state() {
        let dir = TempDir::new().unwrap();
        let m = Mirror::new(dir.path());
        m.write_note(&fm("a"), "v1", DriftAction::Overwrite)
            .unwrap();
        m.delete_note("a").unwrap();
        assert!(!dir.path().join("notes/a.md").exists());
        assert!(m.detect_drift().unwrap().is_empty());
    }
}
