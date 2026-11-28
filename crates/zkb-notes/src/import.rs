//! Import/export operations

use std::path::Path;

use glob::glob;

use zkb_core::NoteType;
use zkb_core::parser::extract_frontmatter;

use crate::crud::{CreateNoteRequest, NoteService};
use crate::error::{NotesError, NotesResult};
use zkb_storage::Vault;

/// Import service
pub struct ImportService<'a> {
    vault: &'a Vault,
}

impl<'a> ImportService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Import markdown files from a directory
    pub fn import_directory(
        &self,
        path: &Path,
        pattern: &str,
        dry_run: bool,
    ) -> NotesResult<ImportReport> {
        let mut report = ImportReport::default();

        let full_pattern = path.join(pattern).to_string_lossy().to_string();

        let entries: Vec<_> = glob(&full_pattern)
            .map_err(|e| NotesError::InvalidInput(e.to_string()))?
            .filter_map(Result::ok)
            .filter(|p| p.is_file())
            .collect();

        for file_path in entries {
            match self.import_file(&file_path, dry_run) {
                Ok(result) => {
                    report.imported.push(result);
                }
                Err(e) => {
                    report.errors.push(ImportError {
                        path: file_path.to_string_lossy().to_string(),
                        error: e.to_string(),
                    });
                }
            }
        }

        Ok(report)
    }

    fn import_file(&self, path: &Path, dry_run: bool) -> NotesResult<ImportedNote> {
        let content = std::fs::read_to_string(path)?;

        // Parse frontmatter
        let (frontmatter, body) = extract_frontmatter(&content);

        // Extract title from frontmatter or filename
        let title = frontmatter
            .as_ref()
            .and_then(|fm| fm.title.clone())
            .unwrap_or_else(|| {
                path.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            });

        // Extract tags from frontmatter
        let tags = frontmatter
            .as_ref()
            .map(|fm| fm.tags.clone())
            .unwrap_or_default();

        // Extract note type from frontmatter
        let note_type = frontmatter
            .as_ref()
            .and_then(|fm| fm.note_type.as_ref())
            .and_then(|t| t.parse().ok())
            .unwrap_or(NoteType::Permanent);

        let link_count = zkb_core::parser::extract_wikilinks(&body).len();

        if dry_run {
            return Ok(ImportedNote {
                path: path.to_string_lossy().to_string(),
                title,
                slug: None,
                tags,
                link_count,
                dry_run: true,
                note_id: None,
            });
        }

        let note_service = NoteService::new(self.vault);

        let note = note_service.create(CreateNoteRequest {
            title: title.clone(),
            content: body,
            note_type,
            tags: tags.clone(),
            source_path: Some(path.to_string_lossy().to_string()),
            ..Default::default()
        })?;

        Ok(ImportedNote {
            path: path.to_string_lossy().to_string(),
            title,
            slug: Some(note.note.meta.slug.to_string()),
            tags,
            link_count,
            dry_run: false,
            note_id: Some(note.note.meta.id.to_string()),
        })
    }
}

/// Import report
#[derive(Debug, Default)]
pub struct ImportReport {
    pub imported: Vec<ImportedNote>,
    pub errors: Vec<ImportError>,
}

impl ImportReport {
    pub fn success_count(&self) -> usize {
        self.imported.len()
    }

    pub fn error_count(&self) -> usize {
        self.errors.len()
    }
}

/// Imported note info
#[derive(Debug)]
pub struct ImportedNote {
    pub path: String,
    pub title: String,
    pub slug: Option<String>,
    pub tags: Vec<String>,
    pub link_count: usize,
    pub dry_run: bool,
    pub note_id: Option<String>,
}

/// Import error
#[derive(Debug)]
pub struct ImportError {
    pub path: String,
    pub error: String,
}
