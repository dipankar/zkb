//! Built-in note templates with a pure render API.
//!
//! Ships a curated set of templates as embedded markdown assets (`templates/<name>.md`).
//! Each template has YAML frontmatter declaring its metadata (description, note type,
//! declared variables) followed by a body that uses `{{var}}` placeholders.
//!
//! This crate is intentionally **pure** — no filesystem I/O, no SQLite, no zkb-domain
//! dependency. Callers (the CLI, the `zkb-lib` facade, agents) layer their own
//! resolution on top: e.g. user templates from a vault directory shadow built-ins of
//! the same name.

#![deny(unsafe_code)]
#![warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{HashMap, HashSet};

use chrono::Local;
use rust_embed::Embed;
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("template '{0}' not found")]
    NotFound(String),
    #[error("template '{name}' has malformed frontmatter")]
    BadFrontmatter { name: String },
    #[error(transparent)]
    Yaml(#[from] serde_yaml::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Embedded template assets (each `.md` file in templates/).
#[derive(Embed)]
#[folder = "templates/"]
#[prefix = ""]
pub struct EmbeddedTemplates;

/// Frontmatter metadata for a template asset.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateMeta {
    pub name: String,
    pub description: String,
    /// Suggested zkb note type (`permanent`, `fleeting`, `literature`, `structure`).
    #[serde(default)]
    pub note_type: Option<String>,
    /// Variables the template expects (excluding built-ins like `title`/`date`).
    #[serde(default)]
    pub variables: Vec<String>,
    /// Free-form tags applied to notes created from this template.
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Where a template was resolved from. User templates shadow built-ins of the same name.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TemplateSource {
    Builtin,
    User,
}

impl std::fmt::Display for TemplateSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TemplateSource::Builtin => write!(f, "builtin"),
            TemplateSource::User => write!(f, "user"),
        }
    }
}

/// A loaded template ready for rendering or display.
#[derive(Debug, Clone, Serialize)]
pub struct Template {
    pub meta: TemplateMeta,
    pub body: String,
    pub source: TemplateSource,
}

/// Variable bindings for [`render`]. Built-in variables (`title`, `date`, `datetime`,
/// `time`, `year`, `month`, `day`) are auto-populated; values here override them.
#[derive(Debug, Default, Clone)]
pub struct TemplateVars {
    pub title: String,
    pub vars: HashMap<String, String>,
}

impl TemplateVars {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            vars: HashMap::new(),
        }
    }

    pub fn with(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.vars.insert(key.into(), value.into());
        self
    }
}

/// Result of rendering a template — frontmatter metadata + interpolated body.
#[derive(Debug, Clone, Serialize)]
pub struct RenderedTemplate {
    pub meta: TemplateMeta,
    pub body: String,
}

const BUILTIN_VAR_NAMES: &[&str] = &[
    "title", "date", "datetime", "time", "year", "month", "day",
];

/// All built-in templates, in stable name order.
pub fn builtin_templates() -> Vec<Template> {
    let mut out: Vec<Template> = EmbeddedTemplates::iter()
        .filter_map(|path| {
            let p = path.as_ref();
            if !p.ends_with(".md") {
                return None;
            }
            let name = p.strip_suffix(".md")?.to_string();
            load_builtin(&name).ok()
        })
        .collect();
    out.sort_by(|a, b| a.meta.name.cmp(&b.meta.name));
    out
}

/// Load a single built-in template by name (without `.md`).
pub fn load_builtin(name: &str) -> Result<Template> {
    let path = format!("{}.md", name);
    let asset = EmbeddedTemplates::get(&path).ok_or_else(|| Error::NotFound(name.into()))?;
    let raw = String::from_utf8_lossy(&asset.data).to_string();
    let (meta, body) = split_frontmatter(name, &raw)?;
    Ok(Template {
        meta,
        body,
        source: TemplateSource::Builtin,
    })
}

/// Parse a template document supplied as raw text (e.g. a user template loaded from disk).
pub fn parse_user_template(name: &str, raw: &str) -> Result<Template> {
    let (mut meta, body) = split_frontmatter(name, raw)?;
    if meta.name.is_empty() {
        meta.name = name.to_string();
    }
    Ok(Template {
        meta,
        body,
        source: TemplateSource::User,
    })
}

fn split_frontmatter(name: &str, raw: &str) -> Result<(TemplateMeta, String)> {
    let rest = raw.strip_prefix("---\n").or_else(|| raw.strip_prefix("---\r\n"));
    if let Some(rest) = rest {
        if let Some(end) = rest.find("\n---") {
            let yaml = &rest[..end];
            let body_start = end + "\n---".len();
            let body = rest[body_start..]
                .trim_start_matches('\n')
                .trim_start_matches("\r\n")
                .to_string();
            let meta: TemplateMeta = serde_yaml::from_str(yaml).map_err(|_| {
                Error::BadFrontmatter {
                    name: name.to_string(),
                }
            })?;
            return Ok((meta, body));
        }
    }
    // No frontmatter — treat the whole thing as body and synthesise minimal meta.
    Ok((
        TemplateMeta {
            name: name.to_string(),
            description: String::new(),
            note_type: None,
            variables: extract_variables(raw),
            tags: Vec::new(),
        },
        raw.to_string(),
    ))
}

/// Render a template body, substituting `{{var}}` placeholders.
///
/// Built-in date/time variables are auto-supplied from the local clock. Variables in
/// `vars.vars` override built-ins of the same name. Unknown placeholders are left
/// untouched so callers can spot which variables they forgot to supply.
pub fn render(template: &Template, vars: &TemplateVars) -> RenderedTemplate {
    let mut body = template.body.clone();
    let now = Local::now();

    let mut all: Vec<(String, String)> = vec![
        ("title".into(), vars.title.clone()),
        ("date".into(), now.format("%Y-%m-%d").to_string()),
        ("datetime".into(), now.format("%Y-%m-%d %H:%M").to_string()),
        ("time".into(), now.format("%H:%M").to_string()),
        ("year".into(), now.format("%Y").to_string()),
        ("month".into(), now.format("%m").to_string()),
        ("day".into(), now.format("%d").to_string()),
    ];
    for (k, v) in &vars.vars {
        all.push((k.clone(), v.clone()));
    }

    for (key, value) in all {
        body = body.replace(&format!("{{{{{}}}}}", key), &value);
    }

    RenderedTemplate {
        meta: template.meta.clone(),
        body,
    }
}

/// Convenience: render a built-in template by name in one call.
pub fn render_builtin(name: &str, vars: &TemplateVars) -> Result<RenderedTemplate> {
    Ok(render(&load_builtin(name)?, vars))
}

/// Extract `{{var}}` placeholder names, excluding date/time built-ins.
pub fn extract_variables(content: &str) -> Vec<String> {
    let re = match regex::Regex::new(r"\{\{(\w+)\}\}") {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };
    let mut seen: HashSet<String> = HashSet::new();
    for cap in re.captures_iter(content) {
        if let Some(m) = cap.get(1) {
            let n = m.as_str();
            if !BUILTIN_VAR_NAMES.contains(&n) {
                seen.insert(n.to_string());
            }
        }
    }
    let mut v: Vec<_> = seen.into_iter().collect();
    v.sort();
    v
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn builtins_load() {
        let all = builtin_templates();
        let names: Vec<&str> = all.iter().map(|t| t.meta.name.as_str()).collect();
        for expected in [
            "daily",
            "decision-record",
            "fleeting",
            "literature",
            "meeting-notes",
            "permanent",
            "project-plan",
            "structure",
        ] {
            assert!(names.contains(&expected), "missing builtin: {}", expected);
        }
    }

    #[test]
    fn render_substitutes_title_and_user_vars() {
        let tpl = parse_user_template(
            "demo",
            "---\nname: demo\ndescription: d\n---\n# {{title}}\nby {{author}}\n",
        )
        .unwrap();
        let out = render(
            &tpl,
            &TemplateVars::new("Hello").with("author", "Alice"),
        );
        assert!(out.body.contains("# Hello"));
        assert!(out.body.contains("by Alice"));
    }

    #[test]
    fn extract_variables_excludes_builtins() {
        let vars = extract_variables("{{title}} {{author}} {{date}} {{project}}");
        assert_eq!(vars, vec!["author".to_string(), "project".to_string()]);
    }
}
