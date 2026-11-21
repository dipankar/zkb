//! Daily notes operations

use chrono::{Local, NaiveDate};

use zkb_core::NoteType;
use zkb_storage::Vault;

use crate::crud::{CreateNoteRequest, NoteService};
use crate::error::NotesResult;
use crate::templates::TemplateService;

/// Daily notes service
pub struct DailyService<'a> {
    vault: &'a Vault,
}

impl<'a> DailyService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Get or create daily note for a date
    pub fn get_or_create(
        &self,
        date: Option<NaiveDate>,
        template_name: Option<&str>,
        create: bool,
    ) -> NotesResult<Option<DailyNote>> {
        let date = date.unwrap_or_else(|| Local::now().date_naive());
        let date_str = date.format("%Y-%m-%d").to_string();
        let slug = format!("daily-{}", date_str);

        let note_service = NoteService::new(self.vault);

        // Check if daily note exists
        if let Some(note) = note_service.get(&slug)? {
            return Ok(Some(DailyNote {
                date: date_str,
                note_id: note.meta.id.to_string(),
                slug: note.meta.slug.to_string(),
                title: note.meta.title,
            }));
        }

        if !create {
            return Ok(None);
        }

        // Create new daily note
        let title = format!("Daily Note - {}", date.format("%B %d, %Y"));

        let content = if let Some(template_name) = template_name {
            let template_service = TemplateService::new(self.vault);
            template_service.apply(template_name, &title, &std::collections::HashMap::new())?
        } else {
            self.default_template(&title, &date_str)
        };

        let note = note_service.create(CreateNoteRequest {
            title: title.clone(),
            content,
            slug: Some(slug.clone()),
            note_type: NoteType::Fleeting,
            tags: vec!["daily".to_string()],
            ..Default::default()
        })?;

        Ok(Some(DailyNote {
            date: date_str,
            note_id: note.note.meta.id.to_string(),
            slug,
            title,
        }))
    }

    fn default_template(&self, title: &str, date: &str) -> String {
        format!(
            r#"---
title: "{title}"
date: {date}
tags: [daily]
---

# {title}

## Morning


## Tasks
- [ ]

## Notes


## Evening Review

"#,
            title = title,
            date = date,
        )
    }
}

/// Daily note info
#[derive(Debug, Clone, serde::Serialize)]
pub struct DailyNote {
    pub date: String,
    pub note_id: String,
    pub slug: String,
    pub title: String,
}
