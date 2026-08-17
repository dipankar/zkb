//! Note CRUD operations

use chrono::Utc;

use zkb_core::{
    parser::{extract_tags, extract_wikilinks},
    ContentHash, Note, NoteId, NoteMeta, NoteType, Slug, WikiLink,
};
use zkb_storage::{
    db::{LinkRecord, NoteFilter, NoteRecord, SortOrder},
    Vault,
};

use crate::error::{OpsError, OpsResult};

/// Request to create a new note
#[derive(Debug, Clone)]
pub struct CreateNoteRequest {
    pub title: String,
    pub content: String,
    pub slug: Option<String>,
    pub note_type: NoteType,
    pub tags: Vec<String>,
    pub source_path: Option<String>,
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
        }
    }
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

    /// Create a new note
    pub fn create(&self, request: CreateNoteRequest) -> OpsResult<Note> {
        let id = NoteId::new();
        let slug = request
            .slug
            .map(Slug::from_string)
            .unwrap_or_else(|| Slug::from_title(&request.title));

        // Check for duplicate slug
        if self.vault.db().notes().slug_exists(slug.as_str())? {
            return Err(OpsError::DuplicateSlug(slug.to_string()));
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

        // Store content in CAS
        let content_hash = self.vault.cas().store_string(&request.content)?;

        // Create metadata
        let now = Utc::now();
        let source_path = request.source_path.clone();
        let meta = NoteMeta {
            id: id.clone(),
            title: request.title.clone(),
            slug: slug.clone(),
            content_hash: content_hash.clone(),
            created_at: now,
            updated_at: now,
            note_type: request.note_type,
            source_path: source_path.clone(),
            metadata: None,
        };

        // Insert into database
        let record = NoteRecord {
            id: id.to_string(),
            title: request.title.clone(),
            slug: slug.to_string(),
            content_hash: content_hash.to_string(),
            created_at: now.to_rfc3339(),
            updated_at: now.to_rfc3339(),
            note_type: request.note_type.to_string(),
            source_path: source_path.clone(),
            metadata: None,
        };

        self.vault.db().notes().insert(&record)?;

        // Insert tags
        for tag in &tags {
            let tag_id = self.vault.db().tags().get_or_create(tag)?;
            self.vault.db().tags().link_note(&id.to_string(), tag_id)?;
        }

        // Insert links (both wiki-links and citations)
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
        self.vault
            .db()
            .fts()
            .index(&id.to_string(), &request.title, &request.content, &tags)?;

        // Write readable file if configured
        if let Some(file_path) = self.vault.note_file_path(slug.as_str()) {
            std::fs::write(&file_path, &request.content)?;
        }

        Ok(Note {
            meta,
            content: request.content,
            tags,
            outgoing_links: wikilinks,
        })
    }

    /// Get a note by slug or ID
    pub fn get(&self, identifier: &str) -> OpsResult<Option<Note>> {
        let record = self.vault.db().notes().get_by_slug_or_id(identifier)?;

        match record {
            Some(record) => {
                let content_hash = ContentHash::from_string(&record.content_hash);
                let content = self.vault.cas().get_string(&content_hash)?;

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

                Ok(Some(Note {
                    meta: NoteMeta {
                        id: NoteId::from_string(&record.id),
                        title: record.title,
                        slug: Slug::from_string(&record.slug),
                        content_hash,
                        created_at: record.created_at.parse().unwrap_or_else(|_| Utc::now()),
                        updated_at: record.updated_at.parse().unwrap_or_else(|_| Utc::now()),
                        note_type: record.note_type.parse().unwrap_or_default(),
                        source_path: record.source_path,
                        metadata: record.metadata.and_then(|s| serde_json::from_str(&s).ok()),
                    },
                    content,
                    tags,
                    outgoing_links,
                }))
            }
            None => Ok(None),
        }
    }

    /// Update a note
    pub fn update(&self, identifier: &str, request: UpdateNoteRequest) -> OpsResult<Note> {
        let existing = self.get(identifier)?.ok_or_else(|| OpsError::NoteNotFound(identifier.to_string()))?;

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

        // Store updated content
        let content_hash = self.vault.cas().store_string(&content)?;
        let now = Utc::now();

        // Update record
        let record = NoteRecord {
            id: existing.meta.id.to_string(),
            title: title.clone(),
            slug: existing.meta.slug.to_string(),
            content_hash: content_hash.to_string(),
            created_at: existing.meta.created_at.to_rfc3339(),
            updated_at: now.to_rfc3339(),
            note_type: note_type.to_string(),
            source_path: existing.meta.source_path.clone(),
            metadata: None,
        };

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
        self.vault.db().fts().index(
            &existing.meta.id.to_string(),
            &title,
            &content,
            &tags,
        )?;

        // Update readable file if configured
        if let Some(file_path) = self.vault.note_file_path(existing.meta.slug.as_str()) {
            std::fs::write(&file_path, &content)?;
        }

        self.get(&existing.meta.id.to_string())?
            .ok_or_else(|| OpsError::NoteNotFound(identifier.to_string()))
    }

    /// Delete a note
    pub fn delete(&self, identifier: &str) -> OpsResult<bool> {
        let note = self.get(identifier)?;

        match note {
            Some(note) => {
                let id = note.meta.id.to_string();

                // Remove from FTS
                self.vault.db().fts().remove(&id)?;

                // Delete note (cascades to tags and links)
                self.vault.db().notes().delete(&id)?;

                // Delete readable file if exists
                if let Some(file_path) = self.vault.note_file_path(note.meta.slug.as_str()) {
                    if file_path.exists() {
                        std::fs::remove_file(&file_path)?;
                    }
                }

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
    ) -> OpsResult<ListNotesResponse> {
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
    pub fn backlinks(&self, identifier: &str) -> OpsResult<Vec<BacklinkInfo>> {
        let note = self.get(identifier)?.ok_or_else(|| OpsError::NoteNotFound(identifier.to_string()))?;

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

    #[test]
    fn test_create_note() {
        let (vault, _dir) = setup();
        let service = NoteService::new(&vault);

        let note = service
            .create(CreateNoteRequest {
                title: "Test Note".to_string(),
                content: "This is a test note with #rust tag.".to_string(),
                ..Default::default()
            })
            .unwrap();

        assert_eq!(note.meta.title, "Test Note");
        assert_eq!(note.meta.slug.as_str(), "test-note");
        assert!(note.tags.contains(&"rust".to_string()));
    }

    #[test]
    fn test_get_note() {
        let (vault, _dir) = setup();
        let service = NoteService::new(&vault);

        let created = service
            .create(CreateNoteRequest {
                title: "Find Me".to_string(),
                content: "Content here".to_string(),
                ..Default::default()
            })
            .unwrap();

        let found = service.get("find-me").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().meta.id, created.meta.id);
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
