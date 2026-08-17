//! YAML frontmatter parser

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Parsed frontmatter data
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Frontmatter {
    pub title: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(alias = "type")]
    pub note_type: Option<String>,
    pub created: Option<String>,
    pub updated: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_yaml::Value>,
}

/// Extract frontmatter and body from content
///
/// Returns (frontmatter, body) where frontmatter is None if not present
pub fn extract_frontmatter(content: &str) -> (Option<Frontmatter>, String) {
    let content = content.trim_start();

    // Check for YAML frontmatter delimiter
    if !content.starts_with("---") {
        return (None, content.to_string());
    }

    // Find the end delimiter
    let rest = &content[3..];
    let end_pos = rest.find("\n---");

    match end_pos {
        Some(pos) => {
            let yaml_content = &rest[..pos].trim();
            let body_start = 3 + pos + 4; // "---" + pos + "\n---"
            let body = if body_start < content.len() {
                content[body_start..].trim_start_matches('\n').to_string()
            } else {
                String::new()
            };

            // Parse YAML
            match serde_yaml::from_str::<Frontmatter>(yaml_content) {
                Ok(fm) => (Some(fm), body),
                Err(_) => {
                    // If parsing fails, try to extract at least basic fields
                    let basic = parse_basic_frontmatter(yaml_content);
                    (Some(basic), body)
                }
            }
        }
        None => {
            // No closing delimiter found, treat entire content as body
            (None, content.to_string())
        }
    }
}

/// Parse basic frontmatter fields manually when YAML parsing fails
fn parse_basic_frontmatter(yaml: &str) -> Frontmatter {
    let mut fm = Frontmatter::default();

    for line in yaml.lines() {
        let line = line.trim();
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim().to_lowercase();
            let value = value.trim().trim_matches('"').trim_matches('\'');

            match key.as_str() {
                "title" => fm.title = Some(value.to_string()),
                "type" | "note_type" => fm.note_type = Some(value.to_string()),
                "created" => fm.created = Some(value.to_string()),
                "updated" => fm.updated = Some(value.to_string()),
                "tags" => {
                    // Handle simple tag format: tags: [tag1, tag2] or tags: tag1, tag2
                    let tags_str = value.trim_matches(|c| c == '[' || c == ']');
                    fm.tags = tags_str
                        .split(',')
                        .map(|t| t.trim().trim_matches('"').trim_matches('\'').to_string())
                        .filter(|t| !t.is_empty())
                        .collect();
                }
                _ => {}
            }
        }
    }

    fm
}

/// Check if content has frontmatter
pub fn has_frontmatter(content: &str) -> bool {
    let content = content.trim_start();
    content.starts_with("---") && content[3..].contains("\n---")
}

/// Create frontmatter string from data
pub fn create_frontmatter(fm: &Frontmatter) -> String {
    let mut lines = vec!["---".to_string()];

    if let Some(ref title) = fm.title {
        lines.push(format!("title: \"{}\"", title));
    }

    if !fm.tags.is_empty() {
        let tags_str = fm
            .tags
            .iter()
            .map(|t| format!("\"{}\"", t))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("tags: [{}]", tags_str));
    }

    if let Some(ref note_type) = fm.note_type {
        lines.push(format!("type: {}", note_type));
    }

    if let Some(ref created) = fm.created {
        lines.push(format!("created: {}", created));
    }

    if let Some(ref updated) = fm.updated {
        lines.push(format!("updated: {}", updated));
    }

    lines.push("---".to_string());
    lines.push(String::new());
    lines.push(String::new());

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_frontmatter() {
        let content = r#"---
title: "My Note"
tags: [rust, programming]
type: permanent
---

# My Note

This is the body."#;

        let (fm, body) = extract_frontmatter(content);
        assert!(fm.is_some());

        let fm = fm.unwrap();
        assert_eq!(fm.title, Some("My Note".to_string()));
        assert!(fm.tags.contains(&"rust".to_string()));
        assert!(fm.tags.contains(&"programming".to_string()));
        assert_eq!(fm.note_type, Some("permanent".to_string()));

        assert!(body.starts_with("# My Note"));
    }

    #[test]
    fn test_no_frontmatter() {
        let content = "# Just a heading\n\nSome content.";
        let (fm, body) = extract_frontmatter(content);

        assert!(fm.is_none());
        assert_eq!(body, content);
    }

    #[test]
    fn test_has_frontmatter() {
        assert!(has_frontmatter("---\ntitle: test\n---\nbody"));
        assert!(!has_frontmatter("# No frontmatter"));
        assert!(!has_frontmatter("---\nunclosed"));
    }

    #[test]
    fn test_create_frontmatter() {
        let fm = Frontmatter {
            title: Some("Test Note".to_string()),
            tags: vec!["rust".to_string(), "test".to_string()],
            note_type: Some("permanent".to_string()),
            created: None,
            updated: None,
            extra: HashMap::new(),
        };

        let result = create_frontmatter(&fm);
        assert!(result.starts_with("---"));
        assert!(result.contains("title: \"Test Note\""));
        assert!(result.contains("tags: ["));
        assert!(result.ends_with("---\n\n"));
    }

    #[test]
    fn test_whitespace_handling() {
        let content = "  \n---\ntitle: test\n---\n\nBody content";
        let (fm, body) = extract_frontmatter(content);

        assert!(fm.is_some());
        assert_eq!(body, "Body content");
    }
}
