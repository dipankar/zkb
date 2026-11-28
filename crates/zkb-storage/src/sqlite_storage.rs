//! [`SqliteStorage`] — the canonical implementation of `zkb_core::Storage` over
//! SQLite. External programs that want backend portability go through these
//! traits rather than the concrete [`Database`] accessors.
//!
//! ```no_run
//! use zkb_core::{NoteRepository, NoteQuery};
//! use zkb_storage::Vault;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let vault = Vault::open("/path/to/vault")?;
//! let storage = vault.storage();
//! let summaries = storage.list(&NoteQuery { limit: 10, ..Default::default() })?;
//! for s in summaries { println!("{} — {}", s.slug, s.title); }
//! # Ok(()) }
//! ```

use zkb_core::error::CoreError;
use zkb_core::link::WikiLink;
use zkb_core::note::{ContentHash, Note, NoteId, NoteMeta, NoteType, Slug};
use zkb_core::storage::{
    CoreStorageResult, LinkGraph, NoteQuery, NoteRepository, NoteSummary, SearchHit, SearchIndex,
};

use crate::db::{Database, NoteFilter, NoteRecord, SortOrder};
use crate::error::StorageError;

/// Read-only view over a vault's SQLite store. Implements [`Storage`](zkb_core::Storage).
///
/// Cheap to construct (`O(1)` — just borrows `&Database`) and freely cloneable
/// in the sense of constructing multiple views from the same `Database`.
pub struct SqliteStorage<'a> {
    db: &'a Database,
}

impl<'a> SqliteStorage<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub fn db(&self) -> &Database {
        self.db
    }

    fn record_to_note(&self, record: NoteRecord) -> CoreStorageResult<Note> {
        let tags = self
            .db
            .tags()
            .get_for_note(&record.id)
            .map_err(backend_err)?;
        let links = self
            .db
            .links()
            .get_outgoing(&record.id)
            .map_err(backend_err)?;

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

        let now = chrono::Utc::now();
        Ok(Note {
            meta: NoteMeta {
                id: NoteId::from_string(&record.id),
                title: record.title,
                slug: Slug::from_string(&record.slug),
                content_hash: if record.content_hash.is_empty() {
                    None
                } else {
                    Some(ContentHash::from_string(&record.content_hash))
                },
                created_at: record.created_at.parse().unwrap_or(now),
                updated_at: record.updated_at.parse().unwrap_or(now),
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
        })
    }

    fn record_to_summary(&self, record: NoteRecord) -> CoreStorageResult<NoteSummary> {
        let tags = self
            .db
            .tags()
            .get_for_note(&record.id)
            .map_err(backend_err)?;
        let now = chrono::Utc::now();
        Ok(NoteSummary {
            id: record.id,
            title: record.title,
            slug: record.slug,
            note_type: record.note_type.parse().unwrap_or(NoteType::Permanent),
            tags,
            created_at: record.created_at.parse().unwrap_or(now),
            updated_at: record.updated_at.parse().unwrap_or(now),
        })
    }
}

fn backend_err(e: StorageError) -> CoreError {
    CoreError::Backend(e.to_string())
}

fn query_to_filter(q: &NoteQuery) -> NoteFilter {
    NoteFilter {
        note_type: q.note_type.map(|t| t.to_string()),
        tag: q.tag.clone(),
        ..Default::default()
    }
}

impl NoteRepository for SqliteStorage<'_> {
    fn get_by_slug(&self, slug: &str) -> CoreStorageResult<Option<Note>> {
        match self.db.notes().get_by_slug(slug).map_err(backend_err)? {
            Some(r) => Ok(Some(self.record_to_note(r)?)),
            None => Ok(None),
        }
    }

    fn get_by_id(&self, id: &str) -> CoreStorageResult<Option<Note>> {
        match self.db.notes().get_by_id(id).map_err(backend_err)? {
            Some(r) => Ok(Some(self.record_to_note(r)?)),
            None => Ok(None),
        }
    }

    fn list(&self, query: &NoteQuery) -> CoreStorageResult<Vec<NoteSummary>> {
        let filter = query_to_filter(query);
        let limit = if query.limit == 0 {
            usize::MAX
        } else {
            query.limit
        };
        let records = self
            .db
            .notes()
            .list(&filter, SortOrder::UpdatedDesc, limit, query.offset)
            .map_err(backend_err)?;
        records
            .into_iter()
            .map(|r| self.record_to_summary(r))
            .collect()
    }

    fn count(&self, query: &NoteQuery) -> CoreStorageResult<u64> {
        self.db
            .notes()
            .count(&query_to_filter(query))
            .map_err(backend_err)
    }

    fn slug_exists(&self, slug: &str) -> CoreStorageResult<bool> {
        self.db.notes().slug_exists(slug).map_err(backend_err)
    }
}

impl LinkGraph for SqliteStorage<'_> {
    fn outgoing(&self, note_id: &str) -> CoreStorageResult<Vec<WikiLink>> {
        let records = self.db.links().get_outgoing(note_id).map_err(backend_err)?;
        Ok(records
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
            .collect())
    }

    fn incoming_slugs(&self, slug: &str) -> CoreStorageResult<Vec<String>> {
        // Find notes whose target_slug matches; map back to source slug.
        let target = match self.db.notes().get_by_slug(slug).map_err(backend_err)? {
            Some(r) => r,
            None => return Ok(Vec::new()),
        };
        let incoming = self
            .db
            .links()
            .get_incoming(&target.id)
            .map_err(backend_err)?;
        let mut out = Vec::with_capacity(incoming.len());
        for link in incoming {
            if let Some(source) = self
                .db
                .notes()
                .get_by_id(&link.source_note_id)
                .map_err(backend_err)?
            {
                out.push(source.slug);
            }
        }
        Ok(out)
    }
}

impl SearchIndex for SqliteStorage<'_> {
    fn search(
        &self,
        query: &str,
        limit: usize,
        offset: usize,
    ) -> CoreStorageResult<Vec<SearchHit>> {
        let hits = self
            .db
            .fts()
            .search(query, limit, offset)
            .map_err(backend_err)?;
        let mut out = Vec::with_capacity(hits.len());
        for h in hits {
            let slug = self
                .db
                .notes()
                .get_by_id(&h.note_id)
                .map_err(backend_err)?
                .map(|n| n.slug)
                .unwrap_or_default();
            out.push(SearchHit {
                note_id: h.note_id,
                title: h.title,
                slug,
                snippet: h.snippet,
                score: h.rank,
            });
        }
        Ok(out)
    }

    fn count(&self, query: &str) -> CoreStorageResult<u64> {
        self.db.fts().count(query).map_err(backend_err)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::Vault;
    use tempfile::TempDir;

    #[test]
    fn empty_vault_lists_zero_notes() {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), Default::default()).unwrap();
        let s = SqliteStorage::new(vault.db());
        let q = NoteQuery::default();
        // Disambiguate: count() exists on both NoteRepository and SearchIndex.
        assert_eq!(<SqliteStorage as NoteRepository>::count(&s, &q).unwrap(), 0);
        assert!(s.list(&q).unwrap().is_empty());
    }
}
