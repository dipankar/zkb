//! Template operations

use chrono::Local;
use std::collections::HashMap;

use zkb_core::NoteId;
use zkb_storage::{Vault, db::TemplateRecord};

use crate::error::{NotesError, NotesResult};

/// Template with content
#[derive(Debug, Clone)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub content: String,
    pub variables: Vec<String>,
    pub description: Option<String>,
}

/// Template service
pub struct TemplateService<'a> {
    vault: &'a Vault,
}

impl<'a> TemplateService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Create a new template
    pub fn create(
        &self,
        name: &str,
        content: &str,
        description: Option<&str>,
    ) -> NotesResult<Template> {
        let id = NoteId::new().to_string();
        let variables = extract_variables(content);

        let content_hash = zkb_core::ContentHash::compute(content.as_bytes());
        let now = chrono::Utc::now().to_rfc3339();

        let record = TemplateRecord {
            id: id.clone(),
            name: name.to_string(),
            content: content.to_string(),
            content_hash: content_hash.to_string(),
            variables: Some(serde_json::to_string(&variables).unwrap_or_default()),
            description: description.map(String::from),
            created_at: now.clone(),
            updated_at: now,
        };

        self.vault.db().templates().create(&record)?;

        Ok(Template {
            id,
            name: name.to_string(),
            content: content.to_string(),
            variables,
            description: description.map(String::from),
        })
    }

    /// Get a template by name
    pub fn get(&self, name: &str) -> NotesResult<Option<Template>> {
        let record = self.vault.db().templates().get_by_name(name)?;

        match record {
            Some(record) => {
                let variables: Vec<String> = record
                    .variables
                    .and_then(|v| serde_json::from_str(&v).ok())
                    .unwrap_or_default();

                Ok(Some(Template {
                    id: record.id,
                    name: record.name,
                    content: record.content,
                    variables,
                    description: record.description,
                }))
            }
            None => Ok(None),
        }
    }

    /// List all templates
    pub fn list(&self) -> NotesResult<Vec<TemplateSummary>> {
        let records = self.vault.db().templates().list()?;

        let mut templates = Vec::new();
        for record in records {
            let variables: Vec<String> = record
                .variables
                .and_then(|v| serde_json::from_str(&v).ok())
                .unwrap_or_default();

            templates.push(TemplateSummary {
                id: record.id,
                name: record.name,
                description: record.description,
                variables,
            });
        }

        Ok(templates)
    }

    /// Delete a template
    pub fn delete(&self, name: &str) -> NotesResult<bool> {
        Ok(self.vault.db().templates().delete_by_name(name)?)
    }

    /// Apply a template
    pub fn apply(
        &self,
        template_name: &str,
        title: &str,
        variables: &HashMap<String, String>,
    ) -> NotesResult<String> {
        let template = self
            .get(template_name)?
            .ok_or_else(|| NotesError::TemplateNotFound(template_name.to_string()))?;

        let mut content = template.content;

        // Built-in variables
        let now = Local::now();
        let builtins = [
            ("title", title.to_string()),
            ("date", now.format("%Y-%m-%d").to_string()),
            ("datetime", now.format("%Y-%m-%d %H:%M").to_string()),
            ("time", now.format("%H:%M").to_string()),
            ("year", now.format("%Y").to_string()),
            ("month", now.format("%m").to_string()),
            ("day", now.format("%d").to_string()),
        ];

        for (key, value) in builtins {
            content = content.replace(&format!("{{{{{}}}}}", key), &value);
        }

        // User-provided variables
        for (key, value) in variables {
            content = content.replace(&format!("{{{{{}}}}}", key), value);
        }

        Ok(content)
    }
}

/// Template summary for listing
#[derive(Debug, Clone)]
pub struct TemplateSummary {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub variables: Vec<String>,
}

/// Extract variable names from template content
fn extract_variables(content: &str) -> Vec<String> {
    // Constant pattern: a failure here is a programming error caught by tests.
    #[allow(clippy::unwrap_used)]
    static VAR_REGEX: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"\{\{(\w+)\}\}").unwrap());
    let var_regex = &*VAR_REGEX;

    let mut vars: std::collections::HashSet<String> = std::collections::HashSet::new();

    // Built-in variables to exclude
    let builtins = ["title", "date", "datetime", "time", "year", "month", "day"];

    for cap in var_regex.captures_iter(content) {
        if let Some(var) = cap.get(1) {
            let var_name = var.as_str();
            if !builtins.contains(&var_name) {
                vars.insert(var_name.to_string());
            }
        }
    }

    vars.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_variables() {
        let content = "# {{title}}\n\nDate: {{date}}\nAuthor: {{author}}\nProject: {{project}}";
        let vars = extract_variables(content);

        assert!(vars.contains(&"author".to_string()));
        assert!(vars.contains(&"project".to_string()));
        assert!(!vars.contains(&"title".to_string())); // built-in
        assert!(!vars.contains(&"date".to_string())); // built-in
    }
}
