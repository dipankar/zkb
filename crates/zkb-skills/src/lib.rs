//! Claude Code skill packaging and installation.
//!
//! Embeds a skill (`SKILL.md` + companion files) into the binary at compile time
//! via `rust-embed`, and installs it under `~/.claude/skills/<name>/` with manifest
//! tracking, BLAKE3 checksums, and explicit drift detection.
//!
//! Self-contained: no zkb-domain dependency. Other Rust tools that ship a Claude
//! skill can drop this crate in and replace the embedded asset folder.

#![deny(unsafe_code)]
#![cfg_attr(
    not(test),
    warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rust_embed::Embed;
use serde::{Deserialize, Serialize};

mod manifest;
pub use manifest::{HistoryEntry, InstalledSkill, SkillManifest, SyncState};

/// Errors raised by the skills crate.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no embedded skill found")]
    NoEmbeddedSkill,
    #[error("cannot determine Claude skills directory (no home dir)")]
    NoHomeDir,
    #[error("skill not installed")]
    NotInstalled,
    #[error("skill is orphaned and cannot be updated")]
    Orphaned,
    #[error("skill directory not found: {path}")]
    DirNotFound { path: PathBuf },
    #[error("malformed SKILL.md frontmatter")]
    BadFrontmatter,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Yaml(#[from] serde_yaml::Error),
    #[error(transparent)]
    TomlSer(#[from] toml::ser::Error),
    #[error(transparent)]
    TomlDe(#[from] toml::de::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Embedded skill assets compiled into the binary.
#[derive(Embed)]
#[folder = "skills/"]
#[prefix = ""]
pub struct EmbeddedSkills;

/// Skill metadata parsed from SKILL.md YAML frontmatter.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillMeta {
    pub name: String,
    pub description: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_version() -> String {
    "1.0.0".to_string()
}

/// A complete skill with all its files.
#[derive(Debug, Clone)]
pub struct Skill {
    pub meta: SkillMeta,
    pub skill_md: String,
    pub files: HashMap<String, Vec<u8>>,
    pub checksum: String,
}

impl Skill {
    /// BLAKE3 checksum over the skill markdown plus companion files in deterministic order.
    pub fn compute_checksum(skill_md: &str, files: &HashMap<String, Vec<u8>>) -> String {
        let mut hasher = blake3::Hasher::new();
        hasher.update(skill_md.as_bytes());

        let mut paths: Vec<_> = files.keys().collect();
        paths.sort();
        for path in paths {
            hasher.update(path.as_bytes());
            if let Some(bytes) = files.get(path) {
                hasher.update(bytes);
            }
        }

        hasher.finalize().to_hex().to_string()
    }
}

/// Load the embedded zkb skill from binary assets.
pub fn load_embedded_skill() -> Result<Skill> {
    let skill_md_content = EmbeddedSkills::get("zkb/SKILL.md").ok_or(Error::NoEmbeddedSkill)?;
    let skill_md = String::from_utf8_lossy(&skill_md_content.data).to_string();
    let meta = parse_skill_frontmatter(&skill_md)?;

    let mut files = HashMap::new();
    let prefix = "zkb/";
    for path in EmbeddedSkills::iter() {
        let p = path.as_ref();
        if p.starts_with(prefix) && p != "zkb/SKILL.md" {
            if let Some(rel) = p.strip_prefix(prefix) {
                if let Some(content) = EmbeddedSkills::get(p) {
                    files.insert(rel.to_string(), content.data.to_vec());
                }
            }
        }
    }

    let checksum = Skill::compute_checksum(&skill_md, &files);
    Ok(Skill {
        meta,
        skill_md,
        files,
        checksum,
    })
}

/// Parse YAML frontmatter from a SKILL.md.
pub fn parse_skill_frontmatter(content: &str) -> Result<SkillMeta> {
    let rest = content.strip_prefix("---").ok_or(Error::BadFrontmatter)?;
    let end = rest.find("---").ok_or(Error::BadFrontmatter)?;
    let yaml = rest[..end].trim();
    Ok(serde_yaml::from_str(yaml)?)
}

/// `~/.claude/skills` — the Claude Code user-level skills directory.
pub fn claude_skills_dir() -> Result<PathBuf> {
    dirs::home_dir()
        .map(|h| h.join(".claude").join("skills"))
        .ok_or(Error::NoHomeDir)
}

/// `~/.claude/skills/zkb` — the install path for the embedded zkb skill.
pub fn zkb_skill_path() -> Result<PathBuf> {
    Ok(claude_skills_dir()?.join("zkb"))
}

/// Cheap existence check for the installed skill marker file.
pub fn is_skill_installed() -> bool {
    zkb_skill_path()
        .map(|p| p.join("SKILL.md").exists())
        .unwrap_or(false)
}

/// Summary view of the embedded skill (for CLI listings).
#[derive(Debug, Clone, Serialize)]
pub struct SkillInfo {
    pub name: String,
    pub version: String,
    pub description: String,
    pub tags: Vec<String>,
    pub checksum: String,
    pub file_count: usize,
}

pub fn get_embedded_skill_info() -> Result<SkillInfo> {
    let s = load_embedded_skill()?;
    Ok(SkillInfo {
        name: s.meta.name,
        version: s.meta.version,
        description: s.meta.description,
        tags: s.meta.tags,
        checksum: s.checksum,
        file_count: s.files.len() + 1,
    })
}

/// Outcome of an `install_skill` call.
#[derive(Debug, Clone, Serialize)]
pub struct InstallReport {
    pub status: InstallStatus,
    pub name: String,
    pub version: String,
    pub path: PathBuf,
    pub file_count: usize,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InstallStatus {
    Installed,
    Updated,
    Reinstalled,
    AlreadyInstalled,
}

/// Install the embedded skill into `target_dir/<skill_name>/`.
///
/// `target_dir` is typically [`claude_skills_dir`]. If `force` is false and the
/// embedded checksum matches the manifest, returns [`InstallStatus::AlreadyInstalled`]
/// without touching disk.
pub fn install_skill(target_dir: &Path, force: bool) -> Result<InstallReport> {
    let skill = load_embedded_skill()?;
    let skill_dir = target_dir.join(&skill.meta.name);
    let mut manifest = SkillManifest::load();

    if !force {
        if let Some(installed) = &manifest.skill {
            if installed.checksum == skill.checksum {
                return Ok(InstallReport {
                    status: InstallStatus::AlreadyInstalled,
                    name: skill.meta.name.clone(),
                    version: skill.meta.version.clone(),
                    path: skill_dir,
                    file_count: skill.files.len() + 1,
                });
            }
        }
    }

    std::fs::create_dir_all(&skill_dir)?;
    std::fs::write(skill_dir.join("SKILL.md"), &skill.skill_md)?;
    for (rel, content) in &skill.files {
        let file_path = skill_dir.join(rel);
        if let Some(parent) = file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file_path, content)?;
    }

    let was_installed = manifest.skill.is_some();
    let status = if was_installed {
        if force {
            manifest.record_reinstall(&skill);
            InstallStatus::Reinstalled
        } else {
            manifest.record_update(&skill);
            InstallStatus::Updated
        }
    } else {
        manifest.record_install(&skill, &skill_dir);
        InstallStatus::Installed
    };
    manifest.save()?;

    Ok(InstallReport {
        status,
        name: skill.meta.name,
        version: skill.meta.version,
        path: skill_dir,
        file_count: skill.files.len() + 1,
    })
}

/// Uninstall the previously-installed skill.
pub fn uninstall_skill() -> Result<PathBuf> {
    let mut manifest = SkillManifest::load();

    let skill_path = manifest
        .skill
        .as_ref()
        .map(|s| PathBuf::from(&s.install_path))
        .or_else(|| zkb_skill_path().ok())
        .ok_or(Error::NotInstalled)?;

    if !skill_path.exists() {
        return Err(Error::DirNotFound { path: skill_path });
    }

    std::fs::remove_dir_all(&skill_path)?;
    manifest.remove_skill();
    manifest.save()?;
    Ok(skill_path)
}

/// Export the embedded skill to an arbitrary directory (no manifest mutation).
pub fn export_skill(out_dir: &Path) -> Result<PathBuf> {
    let skill = load_embedded_skill()?;
    let skill_dir = out_dir.join(&skill.meta.name);
    std::fs::create_dir_all(&skill_dir)?;
    std::fs::write(skill_dir.join("SKILL.md"), &skill.skill_md)?;
    for (rel, content) in &skill.files {
        let file_path = skill_dir.join(rel);
        if let Some(parent) = file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file_path, content)?;
    }
    Ok(skill_dir)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_frontmatter() {
        let content = "---\nname: test-skill\ndescription: A test skill\nversion: 1.0.0\ntags: [test, example]\n---\n\n# Test Skill\n";
        let meta = parse_skill_frontmatter(content).unwrap();
        assert_eq!(meta.name, "test-skill");
        assert_eq!(meta.description, "A test skill");
        assert_eq!(meta.version, "1.0.0");
        assert_eq!(meta.tags, vec!["test", "example"]);
    }

    #[test]
    fn test_checksum_deterministic() {
        let mut a = HashMap::new();
        a.insert("a.md".to_string(), b"x".to_vec());
        a.insert("b.md".to_string(), b"y".to_vec());

        let mut b = HashMap::new();
        b.insert("b.md".to_string(), b"y".to_vec());
        b.insert("a.md".to_string(), b"x".to_vec());

        assert_eq!(
            Skill::compute_checksum("main", &a),
            Skill::compute_checksum("main", &b)
        );
    }
}
