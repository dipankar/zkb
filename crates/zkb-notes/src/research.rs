//! Research workflow operations

use zkb_core::research::{ResearchMeta, ResearchStatus, SourceMetadata};
use zkb_storage::{db::NoteFilter, Vault};

use crate::{
    crud::{NoteService, NoteSummary},
    error::{NotesError, NotesResult},
};

/// Research pipeline statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct PipelineStats {
    pub unread: u64,
    pub reading: u64,
    pub processed: u64,
    pub verified: u64,
    pub archived: u64,
    pub total: u64,
}

/// Service for research workflow operations
pub struct ResearchService<'a> {
    vault: &'a Vault,
}

impl<'a> ResearchService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Get research metadata for a note
    pub fn get_research_meta(&self, identifier: &str) -> NotesResult<Option<ResearchMeta>> {
        let note_service = NoteService::new(self.vault);
        let note = note_service
            .get(identifier)?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        // Parse research metadata from note's metadata field
        if let Some(metadata) = note.meta.metadata {
            if let Some(research) = metadata.get("research") {
                let research_meta: ResearchMeta = serde_json::from_value(research.clone())
                    .map_err(|e| NotesError::Serialization(e.to_string()))?;
                return Ok(Some(research_meta));
            }
        }

        Ok(None)
    }

    /// Set research status for a note
    pub fn set_status(&self, identifier: &str, status: ResearchStatus) -> NotesResult<ResearchMeta> {
        let note_service = NoteService::new(self.vault);
        let note = note_service
            .get(identifier)?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        // Get or create research metadata
        let mut research_meta = self.get_research_meta(identifier)?.unwrap_or_default();

        // Transition to new status (records the change in history)
        research_meta.transition(status);

        // Update note metadata
        self.update_research_meta(&note.meta.id.to_string(), &research_meta)?;

        Ok(research_meta)
    }

    /// Set archived status for a note
    pub fn set_archived(&self, identifier: &str, archived: bool) -> NotesResult<ResearchMeta> {
        let note_service = NoteService::new(self.vault);
        let note = note_service
            .get(identifier)?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        let mut research_meta = self.get_research_meta(identifier)?.unwrap_or_default();
        research_meta.archived = archived;

        self.update_research_meta(&note.meta.id.to_string(), &research_meta)?;

        Ok(research_meta)
    }

    /// Update source metadata for a note
    pub fn set_source_metadata(
        &self,
        identifier: &str,
        source: SourceMetadata,
    ) -> NotesResult<ResearchMeta> {
        let note_service = NoteService::new(self.vault);
        let note = note_service
            .get(identifier)?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        let mut research_meta = self.get_research_meta(identifier)?.unwrap_or_default();
        research_meta.source = source;

        self.update_research_meta(&note.meta.id.to_string(), &research_meta)?;

        Ok(research_meta)
    }

    /// List notes by research status
    pub fn list_by_status(&self, status: ResearchStatus) -> NotesResult<Vec<NoteSummary>> {
        let note_service = NoteService::new(self.vault);

        // Get all source/literature notes
        let filter = NoteFilter {
            note_type: Some("literature".to_string()),
            ..Default::default()
        };

        let response = note_service.list(
            filter,
            zkb_storage::db::SortOrder::UpdatedDesc,
            1000,
            0,
        )?;

        // Filter by research status
        let mut result = Vec::new();
        for note_summary in response.notes {
            if let Ok(Some(meta)) = self.get_research_meta(&note_summary.id) {
                if meta.research_status == status && !meta.archived {
                    result.push(note_summary);
                }
            } else if status == ResearchStatus::Unread {
                // Notes without research metadata are considered unread
                result.push(note_summary);
            }
        }

        Ok(result)
    }

    /// List archived notes
    pub fn list_archived(&self) -> NotesResult<Vec<NoteSummary>> {
        let note_service = NoteService::new(self.vault);

        let filter = NoteFilter {
            note_type: Some("literature".to_string()),
            ..Default::default()
        };

        let response = note_service.list(
            filter,
            zkb_storage::db::SortOrder::UpdatedDesc,
            1000,
            0,
        )?;

        let mut result = Vec::new();
        for note_summary in response.notes {
            if let Ok(Some(meta)) = self.get_research_meta(&note_summary.id) {
                if meta.archived {
                    result.push(note_summary);
                }
            }
        }

        Ok(result)
    }

    /// Get research pipeline statistics
    pub fn pipeline_stats(&self) -> NotesResult<PipelineStats> {
        let note_service = NoteService::new(self.vault);

        // Get all source notes
        let filter = NoteFilter {
            note_type: Some("literature".to_string()),
            ..Default::default()
        };

        let response = note_service.list(
            filter,
            zkb_storage::db::SortOrder::UpdatedDesc,
            10000,
            0,
        )?;

        let mut stats = PipelineStats {
            unread: 0,
            reading: 0,
            processed: 0,
            verified: 0,
            archived: 0,
            total: response.total,
        };

        for note_summary in response.notes {
            if let Ok(Some(meta)) = self.get_research_meta(&note_summary.id) {
                if meta.archived {
                    stats.archived += 1;
                } else {
                    match meta.research_status {
                        ResearchStatus::Unread => stats.unread += 1,
                        ResearchStatus::Reading => stats.reading += 1,
                        ResearchStatus::Processed => stats.processed += 1,
                        ResearchStatus::Verified => stats.verified += 1,
                    }
                }
            } else {
                // Notes without metadata are considered unread
                stats.unread += 1;
            }
        }

        Ok(stats)
    }

    /// Get citations (outgoing) from a note
    pub fn get_citations(&self, identifier: &str) -> NotesResult<Vec<CitationInfo>> {
        let note_service = NoteService::new(self.vault);
        let note = note_service
            .get(identifier)?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        let links = self
            .vault
            .db()
            .links()
            .get_citations(&note.meta.id.to_string())?;

        let mut citations = Vec::new();
        for link in links {
            let target_note = if let Some(target_id) = &link.target_note_id {
                self.vault.db().notes().get_by_id(target_id)?
            } else {
                self.vault.db().notes().get_by_slug(&link.target_slug)?
            };

            citations.push(CitationInfo {
                target_slug: link.target_slug,
                target_title: target_note.map(|n| n.title),
                link_text: link.link_text,
                context: link.context,
                line_number: link.line_number,
                resolved: link.target_note_id.is_some(),
            });
        }

        Ok(citations)
    }

    /// Get notes that cite a specific note
    pub fn get_citing_notes(&self, identifier: &str) -> NotesResult<Vec<CitingNoteInfo>> {
        let note_service = NoteService::new(self.vault);
        let note = note_service
            .get(identifier)?
            .ok_or_else(|| NotesError::NoteNotFound(identifier.to_string()))?;

        let links = self
            .vault
            .db()
            .links()
            .get_citing_notes(note.meta.slug.as_str())?;

        let mut citing_notes = Vec::new();
        for link in links {
            if let Some(source_note) = self.vault.db().notes().get_by_id(&link.source_note_id)? {
                citing_notes.push(CitingNoteInfo {
                    source_id: source_note.id,
                    source_slug: source_note.slug,
                    source_title: source_note.title,
                    context: link.context,
                    line_number: link.line_number,
                });
            }
        }

        Ok(citing_notes)
    }

    /// Internal: Update research metadata in note's metadata field
    fn update_research_meta(&self, note_id: &str, research_meta: &ResearchMeta) -> NotesResult<()> {
        let record = self
            .vault
            .db()
            .notes()
            .get_by_id(note_id)?
            .ok_or_else(|| NotesError::NoteNotFound(note_id.to_string()))?;

        // Parse existing metadata or create new
        let mut metadata: serde_json::Value = record
            .metadata
            .as_ref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_else(|| serde_json::json!({}));

        // Update research field
        metadata["research"] = serde_json::to_value(research_meta)
            .map_err(|e| NotesError::Serialization(e.to_string()))?;

        // Update the note record
        let updated_record = zkb_storage::db::NoteRecord {
            metadata: Some(serde_json::to_string(&metadata)
                .map_err(|e| NotesError::Serialization(e.to_string()))?),
            ..record
        };

        self.vault.db().notes().update(&updated_record)?;

        Ok(())
    }
}

/// Citation information
#[derive(Debug, Clone, serde::Serialize)]
pub struct CitationInfo {
    pub target_slug: String,
    pub target_title: Option<String>,
    pub link_text: Option<String>,
    pub context: Option<String>,
    pub line_number: Option<u32>,
    pub resolved: bool,
}

/// Information about a note that cites another
#[derive(Debug, Clone, serde::Serialize)]
pub struct CitingNoteInfo {
    pub source_id: String,
    pub source_slug: String,
    pub source_title: String,
    pub context: Option<String>,
    pub line_number: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crud::CreateNoteRequest;
    use tempfile::TempDir;
    use zkb_core::NoteType;
    use zkb_storage::VaultConfig;

    fn setup() -> (Vault, TempDir) {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();
        (vault, dir)
    }

    #[test]
    fn test_set_and_get_status() {
        let (vault, _dir) = setup();

        // Create a source note
        let note_service = NoteService::new(&vault);
        let note = note_service
            .create(CreateNoteRequest {
                title: "Test Source".to_string(),
                content: "Source content".to_string(),
                note_type: NoteType::Literature,
                ..Default::default()
            })
            .unwrap()
            .note;

        let research_service = ResearchService::new(&vault);

        // Initially no research metadata
        let meta = research_service.get_research_meta(&note.meta.slug.to_string()).unwrap();
        assert!(meta.is_none());

        // Set status to reading
        let meta = research_service
            .set_status(&note.meta.slug.to_string(), ResearchStatus::Reading)
            .unwrap();

        assert_eq!(meta.research_status, ResearchStatus::Reading);
        assert_eq!(meta.status_history.len(), 1);

        // Set to processed
        let meta = research_service
            .set_status(&note.meta.slug.to_string(), ResearchStatus::Processed)
            .unwrap();

        assert_eq!(meta.research_status, ResearchStatus::Processed);
        assert_eq!(meta.status_history.len(), 2);
    }

    #[test]
    fn test_archive() {
        let (vault, _dir) = setup();

        let note_service = NoteService::new(&vault);
        let note = note_service
            .create(CreateNoteRequest {
                title: "To Archive".to_string(),
                content: "Content".to_string(),
                note_type: NoteType::Literature,
                ..Default::default()
            })
            .unwrap()
            .note;

        let research_service = ResearchService::new(&vault);

        // Archive
        let meta = research_service
            .set_archived(&note.meta.slug.to_string(), true)
            .unwrap();
        assert!(meta.archived);

        // Unarchive
        let meta = research_service
            .set_archived(&note.meta.slug.to_string(), false)
            .unwrap();
        assert!(!meta.archived);
    }

    #[test]
    fn test_source_metadata() {
        let (vault, _dir) = setup();

        let note_service = NoteService::new(&vault);
        let note = note_service
            .create(CreateNoteRequest {
                title: "Paper".to_string(),
                content: "Content".to_string(),
                note_type: NoteType::Literature,
                ..Default::default()
            })
            .unwrap()
            .note;

        let research_service = ResearchService::new(&vault);

        let source = SourceMetadata {
            url: Some("https://example.com/paper".to_string()),
            authors: vec!["Alice".to_string(), "Bob".to_string()],
            date: Some("2024-01-15".to_string()),
            confidence: Some(4),
            reliability: Some(5),
            doi: None,
            publisher: Some("ACM".to_string()),
        };

        let meta = research_service
            .set_source_metadata(&note.meta.slug.to_string(), source)
            .unwrap();

        assert_eq!(meta.source.url, Some("https://example.com/paper".to_string()));
        assert_eq!(meta.source.authors, vec!["Alice", "Bob"]);
        assert_eq!(meta.source.confidence, Some(4));
    }

    #[test]
    fn test_citations() {
        let (vault, _dir) = setup();

        let note_service = NoteService::new(&vault);

        // Create a source note
        note_service
            .create(CreateNoteRequest {
                title: "Referenced Source".to_string(),
                content: "Source content".to_string(),
                note_type: NoteType::Literature,
                ..Default::default()
            })
            .unwrap();

        // Create an analysis that cites the source
        let analysis = note_service
            .create(CreateNoteRequest {
                title: "My Analysis".to_string(),
                content: "This analysis cites [[^referenced-source]] for evidence.".to_string(),
                note_type: NoteType::Permanent,
                ..Default::default()
            })
            .unwrap()
            .note;

        let research_service = ResearchService::new(&vault);

        // Check outgoing citations
        let citations = research_service
            .get_citations(&analysis.meta.slug.to_string())
            .unwrap();

        assert_eq!(citations.len(), 1);
        assert_eq!(citations[0].target_slug, "referenced-source");
        assert!(citations[0].resolved);

        // Check citing notes
        let citing = research_service
            .get_citing_notes("referenced-source")
            .unwrap();

        assert_eq!(citing.len(), 1);
        assert_eq!(citing[0].source_slug, "my-analysis");
    }

    #[test]
    fn test_pipeline_stats() {
        let (vault, _dir) = setup();

        let note_service = NoteService::new(&vault);
        let research_service = ResearchService::new(&vault);

        // Create several source notes with different statuses
        for i in 0..3 {
            let note = note_service
                .create(CreateNoteRequest {
                    title: format!("Source {}", i),
                    content: "Content".to_string(),
                    note_type: NoteType::Literature,
                    ..Default::default()
                })
                .unwrap()
                .note;

            if i == 1 {
                research_service
                    .set_status(&note.meta.slug.to_string(), ResearchStatus::Reading)
                    .unwrap();
            } else if i == 2 {
                research_service
                    .set_status(&note.meta.slug.to_string(), ResearchStatus::Processed)
                    .unwrap();
            }
        }

        let stats = research_service.pipeline_stats().unwrap();
        assert_eq!(stats.total, 3);
        assert_eq!(stats.unread, 1);
        assert_eq!(stats.reading, 1);
        assert_eq!(stats.processed, 1);
    }
}
