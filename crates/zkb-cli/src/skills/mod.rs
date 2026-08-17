//! Embedded skills management
//!
//! This module provides functionality for embedding, loading, and installing
//! Claude Code skills from the zkb binary.

use std::collections::HashMap;
use std::path::PathBuf;

use rust_embed::Embed;
use serde::{Deserialize, Serialize};

pub mod manifest;

pub use manifest::{InstalledSkill, SkillManifest, SyncState};

/// Embedded skill assets compiled into the binary
#[derive(Embed)]
#[folder = "skills/"]
#[prefix = ""]
pub struct EmbeddedSkills;

/// Skill metadata parsed from SKILL.md YAML frontmatter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillMeta {
    /// Skill name (lowercase, hyphens only)
    pub name: String,
    /// Description for Claude's skill discovery
    pub description: String,
    /// Semantic version
    #[serde(default = "default_version")]
    pub version: String,
    /// Optional tags for categorization
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_version() -> String {
    "1.0.0".to_string()
}

/// A complete skill with all its files
#[derive(Debug, Clone)]
pub struct Skill {
    /// Parsed metadata from frontmatter
    pub meta: SkillMeta,
    /// Full SKILL.md content
    pub skill_md: String,
    /// Additional files (references/, scripts/, etc.)
    pub files: HashMap<String, Vec<u8>>,
    /// BLAKE3 checksum of all content
    pub checksum: String,
}

impl Skill {
    /// Compute BLAKE3 checksum of all skill content
    pub fn compute_checksum(skill_md: &str, files: &HashMap<String, Vec<u8>>) -> String {
        let mut hasher = blake3::Hasher::new();

        // Hash the main SKILL.md
        hasher.update(skill_md.as_bytes());

        // Hash files in deterministic order
        let mut file_paths: Vec<_> = files.keys().collect();
        file_paths.sort();

        for path in file_paths {
            hasher.update(path.as_bytes());
            hasher.update(&files[path]);
        }

        hasher.finalize().to_hex().to_string()
    }
}

/// Load the embedded zkb skill
pub fn load_embedded_skill() -> Option<Skill> {
    // Get the main SKILL.md
    let skill_md_content = EmbeddedSkills::get("zkb/SKILL.md")?;
    let skill_md = String::from_utf8_lossy(&skill_md_content.data).to_string();

    // Parse frontmatter
    let meta = parse_skill_frontmatter(&skill_md)?;

    // Collect all additional files
    let mut files = HashMap::new();
    let prefix = "zkb/";

    for file_path in EmbeddedSkills::iter() {
        let path = file_path.as_ref();
        if path.starts_with(prefix) && path != "zkb/SKILL.md" {
            let relative = path.strip_prefix(prefix).unwrap();
            if let Some(content) = EmbeddedSkills::get(path) {
                files.insert(relative.to_string(), content.data.to_vec());
            }
        }
    }

    let checksum = Skill::compute_checksum(&skill_md, &files);

    Some(Skill {
        meta,
        skill_md,
        files,
        checksum,
    })
}

/// Parse YAML frontmatter from SKILL.md content
fn parse_skill_frontmatter(content: &str) -> Option<SkillMeta> {
    // Check for YAML frontmatter delimiters
    if !content.starts_with("---") {
        return None;
    }

    // Find the closing delimiter
    let rest = &content[3..];
    let end_idx = rest.find("---")?;
    let yaml_content = rest[..end_idx].trim();

    // Parse YAML
    serde_yaml::from_str(yaml_content).ok()
}

/// Get the global Claude skills directory
pub fn claude_skills_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".claude").join("skills"))
}

/// Get the zkb skill installation path
pub fn zkb_skill_path() -> Option<PathBuf> {
    claude_skills_dir().map(|d| d.join("zkb"))
}

/// Check if the skill is currently installed
pub fn is_skill_installed() -> bool {
    zkb_skill_path()
        .map(|p| p.join("SKILL.md").exists())
        .unwrap_or(false)
}

/// Get embedded skill info for display
pub fn get_embedded_skill_info() -> Option<SkillInfo> {
    let skill = load_embedded_skill()?;
    Some(SkillInfo {
        name: skill.meta.name,
        version: skill.meta.version,
        description: skill.meta.description,
        tags: skill.meta.tags,
        checksum: skill.checksum,
        file_count: skill.files.len() + 1, // +1 for SKILL.md
    })
}

/// Summary information about the skill
#[derive(Debug, Clone, Serialize)]
pub struct SkillInfo {
    pub name: String,
    pub version: String,
    pub description: String,
    pub tags: Vec<String>,
    pub checksum: String,
    pub file_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_frontmatter() {
        let content = r#"---
name: test-skill
description: A test skill
version: 1.0.0
tags: [test, example]
---

# Test Skill

Content here.
"#;

        let meta = parse_skill_frontmatter(content).unwrap();
        assert_eq!(meta.name, "test-skill");
        assert_eq!(meta.description, "A test skill");
        assert_eq!(meta.version, "1.0.0");
        assert_eq!(meta.tags, vec!["test", "example"]);
    }

    #[test]
    fn test_checksum_deterministic() {
        let mut files1 = HashMap::new();
        files1.insert("a.md".to_string(), b"content a".to_vec());
        files1.insert("b.md".to_string(), b"content b".to_vec());

        let mut files2 = HashMap::new();
        files2.insert("b.md".to_string(), b"content b".to_vec());
        files2.insert("a.md".to_string(), b"content a".to_vec());

        let hash1 = Skill::compute_checksum("main", &files1);
        let hash2 = Skill::compute_checksum("main", &files2);

        assert_eq!(hash1, hash2);
    }
}
