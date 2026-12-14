//! Note CRUD operations

use chrono::Utc;

use zkb_core::{
    ContentHash, Note, NoteId, NoteMeta, NoteType, QualityWarning, Slug, WikiLink,
    parser::{extract_tags, extract_wikilinks},
    quality,
};
use zkb_storage::{
    DriftAction, MirrorFileStatus, MirrorFrontmatter, Vault,
    db::{LinkRecord, NoteFilter, NoteRecord, SortOrder},
};

use crate::error::{NotesError, NotesResult};

/// Request to create a new note
#[derive(Debug, Clone)]
pub struct CreateNoteRequest {
    pub title: String,
    pub content: String,
    pub slug: Option<String>,
    pub note_type: NoteType,
    pub tags: Vec<String>,
    pub source_path: Option<String>,
    /// Folgezettel parent ID (auto-assigns child ID)
    pub folgezettel_parent: Option<String>,
    /// Source URL for literature notes
    pub source_url: Option<String>,
    /// Source authors for literature notes
    pub source_authors: Vec<String>,
}

impl Default for CreateNoteRequest {
    fn default() -> Self {
        Self {
            title: String::new(),
            content: String::new(),
            slug: None,
            note_type: NoteType::Permanent,
            tags: Vec::new(),
            source_path: None,
            folgezettel_parent: None,
            source_url: None,
            source_authors: Vec::new(),
        }
    }
}

/// Result of creating a note (includes quality warnings)
#[derive(Debug, Clone)]
pub struct CreateNoteResult {
    pub note: Note,
    pub warnings: Vec<QualityWarning>,
}

/// Request to update a note
#[derive(Debug, Clone, Default)]
pub struct UpdateNoteRequest {
    pub title: Option<String>,
    pub content: Option<String>,
    pub note_type: Option<NoteType>,
    pub add_tags: Vec<String>,
    pub remove_tags: Vec<String>,
}

/// Note listing response
#[derive(Debug, Clone, serde::Serialize)]
pub struct ListNotesResponse {
    pub notes: Vec<NoteSummary>,
    pub total: u64,
    pub limit: usize,
    pub offset: usize,
}

/// Note summary for listing
#[derive(Debug, Clone, serde::Serialize)]
pub struct NoteSummary {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub note_type: String,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Service for note operations
pub struct NoteService<'a> {
    vault: &'a Vault,
}

impl<'a> NoteService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Best-effort write of a note's mirror file (if mirroring is enabled).
    /// Errors here are propagated so callers see drift / lock issues immediately
    /// — but the SQLite write has already committed, so the canonical store is intact.
    pub(crate) fn mirror_write(&self, note: &Note, drift: DriftAction) -> NotesResult<()> {
        if let Some(m) = self.vault.mirror() {
            m.write_note(&mirror_frontmatter(note), &note.content, drift)?;
        }
        Ok(())
    }

    /// Re-render one note's mirror file from SQLite without touching SQLite
    /// (no `updated_at` bump, no link/tag rewrite). Returns `false` if the
    /// note does not exist. Discards any hand-edits to that file.
    pub fn rewrite_mirror(&self, identifier: &str) -> NotesResult<bool> {
        let _write_guard = self.vault.lock_for_write()?;
        match self.get(identifier)? {
            Some(note) => {
                self.mirror_write(&note, DriftAction::Overwrite)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Compare every note in SQLite with its mirror file, and list mirror
    /// files with no note behind them. Read-only.
    pub fn mirror_audit(&self) -> NotesResult<MirrorAudit> {
        let mut audit = MirrorAudit::default();
        let Some(mirror) = self.vault.mirror() else {
            return Ok(audit);
        };
        let records = self.vault.db().notes().list(
            &NoteFilter::default(),
            SortOrder::default(),
            i64::MAX as usize,
            0,
        )?;
        let mut known = std::collections::HashSet::new();
        for record in records {
            known.insert(record.slug.clone());
            let Some(note) = self.get(&record.id)? else {
                continue;
            };
            match mirror.status(&mirror_frontmatter(&note), &note.content) {
                Ok(MirrorFileStatus::Current) => {}
                Ok(MirrorFileStatus::HandEdited) => audit.hand_edited.push(record.slug),
                Ok(MirrorFileStatus::Stale) => audit.stale.push(record.slug),
                Ok(MirrorFileStatus::Missing) => audit.missing.push(record.slug),
                // Legacy notes whose slug is not a safe file name are never
                // mirrored; nothing to compare.
                Err(zkb_storage::StorageError::InvalidPath(_)) => {}
                Err(e) => return Err(e.into()),
            }
        }
        audit.orphaned = mirror
            .files_on_disk()?
            .into_iter()
            .filter(|slug| !known.contains(slug))
            .collect();
        audit.hand_edited.sort();
        audit.stale.sort();
        audit.missing.sort();
        Ok(audit)
    }

    fn mirror_delete(&self, slug: &str) -> NotesResult<()> {
        if let Some(m) = self.vault.mirror() {
            m.delete_note(slug)?;
        }
        Ok(())
    }

    /// Create a new note
    pub fn create(&self, request: CreateNoteRequest) -> NotesResult<CreateNoteResult> {
        // Hold the cross-process write lock for the entire create operation so
        // a second concurrent CLI invocation fails fast rather than racing.
        let _write_guard = self.vault.lock_for_write()?;
        let id = NoteId::new();
        let slug = request
            .slug
            .map(Slug::from_string)
            .unwrap_or_else(|| Slug::from_title(&request.title));
        validate_slug(slug.as_str())?;

        // Check for duplicate slug
        if self.vault.db().notes().slug_exists(slug.as_str())? {
            return Err(NotesError::DuplicateSlug(slug.to_string()));
        }

        // Parse content for links and tags
        let wikilinks = extract_wikilinks(&request.content);
        let mut tags = request.tags;
        let content_tags = extract_tags(&request.content);
        for tag in content_tags {
            if !tags.contains(&tag) {
                tags.push(tag);
            }
        }
        tags.sort();
        tags.dedup();

        // Compute content hash for integrity (optional, stored alongside content)
        let content_hash = ContentHash::compute(request.content.as_bytes());

        // Serialize source authors as JSON
        let source_authors_json = if request.source_authors.is_empty() {
            None
        } else {
            Some(serde_json::to_string(&request.source_authors).unwrap_or_default())
        };

        // Create metadata
        let now = Utc::now();
        let source_path = request.source_path.clone();
        let meta = NoteMeta {
            id: id.clone(),
            title: request.title.clone(),
            slug: slug.clone(),
            content_hash: Some(content_hash.clone()),
            created_at: now,
            updated_at: now,
            note_type: request.note_type,
            source_path: source_path.clone(),
            metadata: None,
            folgezettel_id: None,
            source_url: request.source_url.clone(),
            source_authors: request.source_authors.clone(),
            promoted_from: None,
            promoted_at: None,
        };

        // Insert into database (content stored directly in SQLite)
        let record = NoteRecord {
            id: id.to_string(),
            title: request.title.clone(),
            slug: slug.to_string(),
            content: request.content.clone(),
            content_hash: content_hash.to_string(),
            created_at: now.to_rfc3339(),
            updated_at: now.to_rfc3339(),
            note_type: request.note_type.to_string(),
            source_path: source_path.clone(),
            metadata: None,
            folgezettel_id: None,
            source_url: request.source_url.clone(),
            source_authors: source_authors_json,
            promoted_from: None,
            promoted_at: None,
        };

        // All SQLite writes for this note commit together or not at all.
        self.vault.db().atomic(|| -> NotesResult<()> {
            self.vault.db().notes().insert(&record)?;

            // Insert tags
            for tag in &tags {
                let tag_id = self.vault.db().tags().get_or_create(tag)?;
                self.vault.db().tags().link_note(&id.to_string(), tag_id)?;
            }

            // Insert links
            for link in &wikilinks {
                let link_record = LinkRecord {
                    id: None,
                    source_note_id: id.to_string(),
                    target_slug: link.target_slug.to_string(),
                    target_note_id: self
                        .vault
                        .db()
                        .notes()
                        .get_by_slug(link.target_slug.as_str())?
                        .map(|n| n.id),
                    link_text: link.display_text.clone(),
                    context: link.context.clone(),
                    line_number: Some(link.line_number),
                    link_type: link.link_type.to_string(),
                    created_at: now.to_rfc3339(),
                };
                self.vault.db().links().insert(&link_record)?;
            }

            // Resolve pending links pointing to this note
            self.vault
                .db()
                .links()
                .resolve_pending(slug.as_str(), &id.to_string())?;

            // Index for full-text search
            self.vault.db().fts().index(
                &id.to_string(),
                &request.title,
                &request.content,
                &tags,
            )?;
            Ok(())
        })?;

        // Run quality checks
        let mut warnings = Vec::new();
        if request.note_type == NoteType::Permanent && wikilinks.is_empty() {
            warnings.push(QualityWarning::PermanentWithoutLinks);
        }
        if request.note_type == NoteType::Literature
            && request.source_url.is_none()
            && request.source_authors.is_empty()
        {
            warnings.push(QualityWarning::LiteratureWithoutSource);
        }
        if let Some(w) =
            quality::check_atomicity(&request.content, self.vault.config().atomicity_word_limit)
        {
            warnings.push(w);
        }

        let note = Note {
            meta,
            content: request.content,
            tags,
            outgoing_links: wikilinks,
        };

        // Emit the grep-friendly mirror file. New slugs can never have prior drift,
        // so DriftAction::Overwrite is correct.
        self.mirror_write(&note, DriftAction::Overwrite)?;

        Ok(CreateNoteResult { note, warnings })
    }

    /// Get a note by slug or ID
    pub fn get(&self, identifier: &str) -> NotesResult<Option<Note>> {
        let record = self.vault.db().notes().get_by_slug_or_id(identifier)?;

        match record {
            Some(record) => {
                let tags = self.vault.db().tags().get_for_note(&record.id)?;
                let links = self.vault.db().links().get_outgoing(&record.id)?;

                let outgoing_links: Vec<WikiLink> = links
                    .into_iter()
                    .map(|l| {
                        let mut link = WikiLink::new(&l.target_slug, l.line_number.unwrap_or(0));
                        if let Some(text) = l.link_text {
                            link = link.with_display_text(text);
                        }
                        if let Some(ctx) = l.context {
                            link = link.with_context(ctx);
                        }
                        link
                    })
                    .collect();

                let source_authors: Vec<String> = record
                    .source_authors
                    .as_deref()
                    .and_then(|s| serde_json::from_str(s).ok())
                    .unwrap_or_default();

                Ok(Some(Note {
                    meta: NoteMeta {
                        id: NoteId::from_string(&record.id),
                        title: record.title,
                        slug: Slug::from_string(&record.slug),
                        content_hash: if record.content_hash.is_empty() {
                            None
                        } else {
                            Some(ContentHash::from_string(&record.content_hash))
                        },
                        created_at: record.created_at.parse().unwrap_or_else(|_| Utc::now()),
                        updated_at: record.updated_at.parse().unwrap_or_else(|_| Utc::now()),
                        note_type: record.note_type.parse().unwrap_or_default(),
                        source_path: record.source_path,
                        metadata: record.metadata.and_then(|s| serde_json::from_str(&s).ok()),
                        folgezettel_id: record.folgezettel_id,
                        source_url: record.source_url,
                        source_authors,
                        promoted_from: record.promoted_from.map(NoteId::from_string),
                        promoted_at: record.promoted_at.and_then(|s| s.parse().ok()),
                    },
                    content: record.content,
                    tags,
                    outgoing_links,
                }))
            }
            None => Ok(None),
        }
    }

    /// Update a note
    pub fn update(&self, identifier: &str, request: UpdateNoteRequest) -> NotesResult<Note> {
        let _write_guard = self.vault.lock_for_write()?;
        let existing = self
            .get(identifier)?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        let title = request.title.unwrap_or(existing.meta.title.clone());
        let content = request.content.unwrap_or(existing.content.clone());
        let note_type = request.note_type.unwrap_or(existing.meta.note_type);

        // Update tags
        let mut tags = existing.tags.clone();
        for tag in request.add_tags {
            if !tags.contains(&tag) {
                tags.push(tag);
            }
        }
        for tag in &request.remove_tags {
            tags.retain(|t| t != tag);
        }

        // Add tags from content
        let content_tags = extract_tags(&content);
        for tag in content_tags {
            if !tags.contains(&tag) {
                tags.push(tag);
            }
        }
        tags.sort();
        tags.dedup();

        // Parse new links
        let wikilinks = extract_wikilinks(&content);

        // Compute content hash
        let content_hash = ContentHash::compute(content.as_bytes());
        let now = Utc::now();

        // Serialize source authors
        let source_authors_json = if existing.meta.source_authors.is_empty() {
            None
        } else {
            Some(serde_json::to_string(&existing.meta.source_authors).unwrap_or_default())
        };

        // Update record (content stored directly in SQLite)
        let record = NoteRecord {
            id: existing.meta.id.to_string(),
            title: title.clone(),
            slug: existing.meta.slug.to_string(),
            content: content.clone(),
            content_hash: content_hash.to_string(),
            created_at: existing.meta.created_at.to_rfc3339(),
            updated_at: now.to_rfc3339(),
            note_type: note_type.to_string(),
            source_path: existing.meta.source_path.clone(),
            metadata: None,
            folgezettel_id: existing.meta.folgezettel_id.clone(),
            source_url: existing.meta.source_url.clone(),
            source_authors: source_authors_json,
            promoted_from: existing
                .meta
                .promoted_from
                .as_ref()
                .map(|id| id.to_string()),
            promoted_at: existing.meta.promoted_at.map(|dt| dt.to_rfc3339()),
        };

        self.vault.db().atomic(|| -> NotesResult<()> {
            self.vault.db().notes().update(&record)?;

            // Update tags
            self.vault
                .db()
                .tags()
                .clear_note_tags(&existing.meta.id.to_string())?;
            for tag in &tags {
                let tag_id = self.vault.db().tags().get_or_create(tag)?;
                self.vault
                    .db()
                    .tags()
                    .link_note(&existing.meta.id.to_string(), tag_id)?;
            }

            // Update links
            self.vault
                .db()
                .links()
                .delete_from_source(&existing.meta.id.to_string())?;
            for link in &wikilinks {
                let link_record = LinkRecord {
                    id: None,
                    source_note_id: existing.meta.id.to_string(),
                    target_slug: link.target_slug.to_string(),
                    target_note_id: self
                        .vault
                        .db()
                        .notes()
                        .get_by_slug(link.target_slug.as_str())?
                        .map(|n| n.id),
                    link_text: link.display_text.clone(),
                    context: link.context.clone(),
                    line_number: Some(link.line_number),
                    link_type: link.link_type.to_string(),
                    created_at: now.to_rfc3339(),
                };
                self.vault.db().links().insert(&link_record)?;
            }

            // Update FTS index
            self.vault
                .db()
                .fts()
                .index(&existing.meta.id.to_string(), &title, &content, &tags)?;
            Ok(())
        })?;

        let updated = self
            .get(&existing.meta.id.to_string())?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        // Re-emit the mirror file. Hand-edits between writes are tolerated:
        // we overwrite, since the library is the source of truth.
        self.mirror_write(&updated, DriftAction::Overwrite)?;

        Ok(updated)
    }

    /// Delete a note
    pub fn delete(&self, identifier: &str) -> NotesResult<bool> {
        let _write_guard = self.vault.lock_for_write()?;
        let note = self.get(identifier)?;

        match note {
            Some(note) => {
                let id = note.meta.id.to_string();
                let slug = note.meta.slug.to_string();

                self.vault.db().atomic(|| -> NotesResult<()> {
                    // Remove from FTS
                    self.vault.db().fts().remove(&id)?;

                    // Delete note (cascades to tags and links)
                    self.vault.db().notes().delete(&id)?;
                    Ok(())
                })?;

                // Remove the mirror file (best-effort).
                self.mirror_delete(&slug)?;

                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// List notes with filtering and pagination
    pub fn list(
        &self,
        filter: NoteFilter,
        sort: SortOrder,
        limit: usize,
        offset: usize,
    ) -> NotesResult<ListNotesResponse> {
        let records = self.vault.db().notes().list(&filter, sort, limit, offset)?;
        let total = self.vault.db().notes().count(&filter)?;

        let mut notes = Vec::new();
        for record in records {
            let tags = self.vault.db().tags().get_for_note(&record.id)?;
            notes.push(NoteSummary {
                id: record.id,
                title: record.title,
                slug: record.slug,
                note_type: record.note_type,
                tags,
                created_at: record.created_at,
                updated_at: record.updated_at,
            });
        }

        Ok(ListNotesResponse {
            notes,
            total,
            limit,
            offset,
        })
    }

    /// Get backlinks to a note
    pub fn backlinks(&self, identifier: &str) -> NotesResult<Vec<BacklinkInfo>> {
        let note = self
            .get(identifier)?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        let links = self
            .vault
            .db()
            .links()
            .get_backlinks_by_slug(note.meta.slug.as_str())?;

        let mut backlinks = Vec::new();
        for link in links {
            if let Some(source) = self.vault.db().notes().get_by_id(&link.source_note_id)? {
                backlinks.push(BacklinkInfo {
                    source_id: source.id,
                    source_slug: source.slug,
                    source_title: source.title,
                    context: link.context,
                    line_number: link.line_number,
                });
            }
        }

        Ok(backlinks)
    }
}

/// Mirror/SQLite comparison produced by [`NoteService::mirror_audit`].
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct MirrorAudit {
    /// Mirror file edited or deleted outside zkb since zkb last wrote it.
    pub hand_edited: Vec<String>,
    /// Mirror file untouched but older than the SQLite note.
    pub stale: Vec<String>,
    /// Note exists in SQLite but no mirror file was ever written.
    pub missing: Vec<String>,
    /// `notes/<slug>.md` exists but no note has that slug.
    pub orphaned: Vec<String>,
}

fn mirror_frontmatter(note: &Note) -> MirrorFrontmatter {
    MirrorFrontmatter {
        id: note.meta.id.to_string(),
        title: note.meta.title.clone(),
        slug: note.meta.slug.to_string(),
        note_type: note.meta.note_type.to_string(),
        tags: note.tags.clone(),
        created_at: note.meta.created_at.to_rfc3339(),
        updated_at: note.meta.updated_at.to_rfc3339(),
        source_url: note.meta.source_url.clone(),
        source_authors: note.meta.source_authors.clone(),
        folgezettel_id: note.meta.folgezettel_id.clone(),
    }
}

/// Reject slugs that cannot be used safely as a mirror file name
/// (`notes/<slug>.md`): empty, path separators, a leading dot (hidden files,
/// `..`), or control characters. Titles that slugify to nothing (e.g. "!!!")
/// also land here and need an explicit `slug`.
pub fn validate_slug(slug: &str) -> NotesResult<()> {
    let bad = slug.is_empty()
        || slug.len() > 200
        || slug.starts_with('.')
        || slug
            .chars()
            .any(|c| c == '/' || c == '\\' || c == ':' || c.is_control());
    if bad {
        return Err(NotesError::InvalidInput(format!(
            "invalid slug {slug:?}: must be non-empty, at most 200 bytes, not start with '.', \
             and contain no '/', '\\', ':' or control characters"
        )));
    }
    Ok(())
}

/// Backlink information
#[derive(Debug, Clone, serde::Serialize)]
pub struct BacklinkInfo {
    pub source_id: String,
    pub source_slug: String,
    pub source_title: String,
    pub context: Option<String>,
    pub line_number: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use zkb_storage::VaultConfig;

    fn setup() -> (Vault, TempDir) {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();
        (vault, dir)
    }

    fn req(title: &str, content: &str) -> CreateNoteRequest {
        CreateNoteRequest {
            title: title.to_string(),
            content: content.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn rejects_unsafe_slugs() {
        let (vault, dir) = setup();
        let service = NoteService::new(&vault);
        for bad in ["../escape", "a/b", ".hidden", "", "x\\y"] {
            let mut r = req("T", "c");
            r.slug = Some(bad.to_string());
            let err = service.create(r).unwrap_err();
            assert!(matches!(err, NotesError::InvalidInput(_)), "{bad}: {err}");
        }
        // A title that slugifies to nothing needs an explicit slug.
        assert!(matches!(
            service.create(req("!!!", "c")).unwrap_err(),
            NotesError::InvalidInput(_)
        ));
        assert!(!dir.path().join("escape.md").exists());
        assert_eq!(vault.db().stats().unwrap().note_count, 0);
    }

    #[test]
    fn failed_create_leaves_no_partial_rows() {
        let (vault, _dir) = setup();
        let service = NoteService::new(&vault);
        // Make the FTS step (the last SQL write in `create`) fail.
        vault
            .db()
            .conn()
            .execute_batch("DROP TABLE notes_fts")
            .unwrap();
        let err = service.create(req("Partial", "body #tag [[other]]"));
        assert!(err.is_err());
        let stats = vault.db().stats().unwrap();
        assert_eq!(stats.note_count, 0, "note row must be rolled back");
        assert_eq!(stats.link_count, 0, "link rows must be rolled back");
        assert!(service.get("partial").unwrap().is_none());
    }

    #[test]
    fn mirror_audit_finds_stale_missing_orphaned_and_hand_edited() {
        let (vault, dir) = setup();
        let service = NoteService::new(&vault);
        for t in ["Alpha", "Beta", "Gamma"] {
            service.create(req(t, "body")).unwrap();
        }
        assert!(
            service.mirror_audit().unwrap().stale.is_empty(),
            "fresh notes must audit clean"
        );

        let notes = dir.path().join("notes");
        // SQLite moves on without the mirror (e.g. crash after commit).
        vault
            .db()
            .conn()
            .execute(
                "UPDATE notes SET title = 'Alpha 2' WHERE slug = 'alpha'",
                [],
            )
            .unwrap();
        // Hand edit, and a file nobody owns.
        std::fs::write(notes.join("beta.md"), "edited by hand").unwrap();
        std::fs::write(notes.join("stray.md"), "no note").unwrap();
        // Mirror file and state entry gone (as if never written).
        std::fs::remove_file(notes.join("gamma.md")).unwrap();
        let mirror = vault.mirror().unwrap();
        let state = dir.path().join(".zkb/mirror.state");
        let json = std::fs::read_to_string(&state).unwrap();
        let mut parsed: zkb_storage::MirrorState = serde_json::from_str(&json).unwrap();
        parsed.checksums.remove("gamma");
        std::fs::write(&state, serde_json::to_string(&parsed).unwrap()).unwrap();

        let audit = service.mirror_audit().unwrap();
        assert_eq!(audit.stale, vec!["alpha"]);
        assert_eq!(audit.hand_edited, vec!["beta"]);
        assert_eq!(audit.missing, vec!["gamma"]);
        assert_eq!(audit.orphaned, vec!["stray"]);

        for slug in ["alpha", "beta", "gamma"] {
            assert!(service.rewrite_mirror(slug).unwrap());
        }
        let audit = service.mirror_audit().unwrap();
        assert!(audit.stale.is_empty() && audit.hand_edited.is_empty() && audit.missing.is_empty());
        assert!(mirror.detect_drift().unwrap().is_empty());
    }

    #[test]
    fn create_inside_write_session_does_not_self_lock() {
        let (vault, _dir) = setup();
        let _session = vault.write_session().unwrap();
        let service = NoteService::new(&vault);
        service.create(req("Batched", "one")).unwrap();
        service.create(req("Batched Two", "two")).unwrap();
        assert_eq!(vault.db().stats().unwrap().note_count, 2);
    }

    #[test]
    fn test_create_note() {
        let (vault, _dir) = setup();
        let service = NoteService::new(&vault);

        let result = service
            .create(CreateNoteRequest {
                title: "Test Note".to_string(),
                content: "This is a test note with #rust tag.".to_string(),
                ..Default::default()
            })
            .unwrap();

        assert_eq!(result.note.meta.title, "Test Note");
        assert_eq!(result.note.meta.slug.as_str(), "test-note");
        assert!(result.note.tags.contains(&"rust".to_string()));
    }

    #[test]
    fn test_create_permanent_without_links_warns() {
        let (vault, _dir) = setup();
        let service = NoteService::new(&vault);

        let result = service
            .create(CreateNoteRequest {
                title: "No Links".to_string(),
                content: "This permanent note has no links.".to_string(),
                note_type: NoteType::Permanent,
                ..Default::default()
            })
            .unwrap();

        assert!(
            result
                .warnings
                .iter()
                .any(|w| matches!(w, QualityWarning::PermanentWithoutLinks))
        );
    }

    #[test]
    fn test_get_note() {
        let (vault, _dir) = setup();
        let service = NoteService::new(&vault);

        let result = service
            .create(CreateNoteRequest {
                title: "Find Me".to_string(),
                content: "Content here".to_string(),
                ..Default::default()
            })
            .unwrap();

        let found = service.get("find-me").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().meta.id, result.note.meta.id);
    }

    #[test]
    fn test_update_note() {
        let (vault, _dir) = setup();
        let service = NoteService::new(&vault);

        service
            .create(CreateNoteRequest {
                title: "Original".to_string(),
                content: "Original content".to_string(),
                ..Default::default()
            })
            .unwrap();

        let updated = service
            .update(
                "original",
                UpdateNoteRequest {
                    title: Some("Updated".to_string()),
                    ..Default::default()
                },
            )
            .unwrap();

        assert_eq!(updated.meta.title, "Updated");
    }

    #[test]
    fn test_delete_note() {
        let (vault, _dir) = setup();
        let service = NoteService::new(&vault);

        service
            .create(CreateNoteRequest {
                title: "To Delete".to_string(),
                content: "Will be deleted".to_string(),
                ..Default::default()
            })
            .unwrap();

        assert!(service.delete("to-delete").unwrap());
        assert!(service.get("to-delete").unwrap().is_none());
    }

    #[test]
    fn test_backlinks() {
        let (vault, _dir) = setup();
        let service = NoteService::new(&vault);

        service
            .create(CreateNoteRequest {
                title: "Target".to_string(),
                content: "Target note".to_string(),
                ..Default::default()
            })
            .unwrap();

        service
            .create(CreateNoteRequest {
                title: "Source".to_string(),
                content: "Links to [[target]] note".to_string(),
                ..Default::default()
            })
            .unwrap();

        let backlinks = service.backlinks("target").unwrap();
        assert_eq!(backlinks.len(), 1);
        assert_eq!(backlinks[0].source_slug, "source");
    }
}
