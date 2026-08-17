//! Skill manifest tracking
//!
//! Tracks installed skills with full history, checksums, and sync state.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::Skill;

/// Skill manifest stored at ~/.claude/zkb-skills-manifest.toml
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SkillManifest {
    /// Manifest format version
    #[serde(default = "default_manifest_version")]
    pub version: String,

    /// When manifest was last updated
    #[serde(default)]
    pub updated_at: String,

    /// Binary version that created/updated this manifest
    #[serde(default)]
    pub binary_version: String,

    /// The installed skill (single skill for zkb)
    #[serde(default)]
    pub skill: Option<InstalledSkill>,
}

fn default_manifest_version() -> String {
    "1.0".to_string()
}

/// Record of an installed skill
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledSkill {
    /// Skill name
    pub name: String,

    /// Skill version
    pub version: String,

    /// BLAKE3 checksum of all skill content
    pub checksum: String,

    /// When the skill was first installed
    pub installed_at: String,

    /// When the skill was last updated
    pub updated_at: String,

    /// Installation path
    pub install_path: String,

    /// Sync state with embedded version
    pub sync_state: SyncState,

    /// Number of files in the skill
    pub file_count: usize,

    /// Installation history
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
}

/// Sync state between installed and embedded versions
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SyncState {
    /// Installed matches embedded
    Synced,
    /// Installed is older than embedded
    OutOfDate,
    /// Installed has been locally modified
    Modified,
    /// Skill removed from embedded (shouldn't happen for zkb)
    Orphaned,
}

impl std::fmt::Display for SyncState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncState::Synced => write!(f, "synced"),
            SyncState::OutOfDate => write!(f, "outdated"),
            SyncState::Modified => write!(f, "modified"),
            SyncState::Orphaned => write!(f, "orphaned"),
        }
    }
}

/// History entry for skill changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Action performed
    pub action: String, // "installed", "updated", "reinstalled"

    /// Previous version (if updating)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_version: Option<String>,

    /// New version
    pub to_version: String,

    /// Checksum after action
    pub checksum: String,

    /// When action occurred
    pub timestamp: String,
}

impl SkillManifest {
    /// Get the manifest file path
    pub fn manifest_path() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".claude").join("zkb-skills-manifest.toml"))
    }

    /// Load manifest from global location
    pub fn load() -> Self {
        let mut manifest: Self = Self::manifest_path()
            .and_then(|path| {
                if path.exists() {
                    fs::read_to_string(&path).ok()
                } else {
                    None
                }
            })
            .and_then(|content| toml::from_str(&content).ok())
            .unwrap_or_default();

        // Ensure version is set
        if manifest.version.is_empty() {
            manifest.version = default_manifest_version();
        }

        manifest
    }

    /// Save manifest to global location
    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::manifest_path()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "Cannot find home directory"))?;

        // Ensure .claude directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        fs::write(&path, content)
    }

    /// Record skill installation
    pub fn record_install(&mut self, skill: &Skill, install_path: &Path) {
        let now = Utc::now().to_rfc3339();

        let history_entry = HistoryEntry {
            action: "installed".to_string(),
            from_version: None,
            to_version: skill.meta.version.clone(),
            checksum: skill.checksum.clone(),
            timestamp: now.clone(),
        };

        let installed = InstalledSkill {
            name: skill.meta.name.clone(),
            version: skill.meta.version.clone(),
            checksum: skill.checksum.clone(),
            installed_at: now.clone(),
            updated_at: now.clone(),
            install_path: install_path.display().to_string(),
            sync_state: SyncState::Synced,
            file_count: skill.files.len() + 1,
            history: vec![history_entry],
        };

        self.skill = Some(installed);
        self.updated_at = now;
        self.binary_version = env!("CARGO_PKG_VERSION").to_string();
    }

    /// Record skill update
    pub fn record_update(&mut self, skill: &Skill) {
        if let Some(ref mut installed) = self.skill {
            let now = Utc::now().to_rfc3339();

            let history_entry = HistoryEntry {
                action: "updated".to_string(),
                from_version: Some(installed.version.clone()),
                to_version: skill.meta.version.clone(),
                checksum: skill.checksum.clone(),
                timestamp: now.clone(),
            };

            installed.history.push(history_entry);
            installed.version = skill.meta.version.clone();
            installed.checksum = skill.checksum.clone();
            installed.updated_at = now.clone();
            installed.sync_state = SyncState::Synced;
            installed.file_count = skill.files.len() + 1;

            self.updated_at = now;
            self.binary_version = env!("CARGO_PKG_VERSION").to_string();
        }
    }

    /// Record reinstallation (same version, forced)
    pub fn record_reinstall(&mut self, skill: &Skill) {
        if let Some(ref mut installed) = self.skill {
            let now = Utc::now().to_rfc3339();

            let history_entry = HistoryEntry {
                action: "reinstalled".to_string(),
                from_version: Some(installed.version.clone()),
                to_version: skill.meta.version.clone(),
                checksum: skill.checksum.clone(),
                timestamp: now.clone(),
            };

            installed.history.push(history_entry);
            installed.checksum = skill.checksum.clone();
            installed.updated_at = now.clone();
            installed.sync_state = SyncState::Synced;
            installed.file_count = skill.files.len() + 1;

            self.updated_at = now;
        }
    }

    /// Check and update sync state by comparing installed vs embedded checksums
    pub fn check_sync_state(&mut self, embedded_skill: &Skill) {
        // Compute installed checksum first (before mutable borrow)
        let installed_checksum = self.compute_installed_checksum();
        let manifest_checksum = self.skill.as_ref().map(|s| s.checksum.clone());

        if let Some(ref mut installed) = self.skill {
            if installed.checksum == embedded_skill.checksum {
                installed.sync_state = SyncState::Synced;
            } else if let Some(actual_checksum) = installed_checksum {
                if actual_checksum == embedded_skill.checksum {
                    // Installed matches embedded but manifest is stale
                    installed.checksum = actual_checksum;
                    installed.sync_state = SyncState::Synced;
                } else if Some(&actual_checksum) == manifest_checksum.as_ref() {
                    // Installed hasn't changed, embedded is newer
                    installed.sync_state = SyncState::OutOfDate;
                } else {
                    // Installed was modified locally
                    installed.sync_state = SyncState::Modified;
                }
            } else {
                // Can't read installed files
                installed.sync_state = SyncState::OutOfDate;
            }
        }
    }

    /// Compute checksum of currently installed skill files
    fn compute_installed_checksum(&self) -> Option<String> {
        let skill = self.skill.as_ref()?;
        let install_path = PathBuf::from(&skill.install_path);
        let skill_md_path = install_path.join("SKILL.md");

        if !skill_md_path.exists() {
            return None;
        }

        let skill_md = fs::read_to_string(&skill_md_path).ok()?;

        // Collect all reference files
        let mut files = std::collections::HashMap::new();
        let refs_dir = install_path.join("references");

        if refs_dir.exists() {
            if let Ok(entries) = fs::read_dir(&refs_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_file() {
                        if let (Some(name), Ok(content)) = (
                            path.file_name().and_then(|n| n.to_str()),
                            fs::read(&path),
                        ) {
                            files.insert(format!("references/{}", name), content);
                        }
                    }
                }
            }
        }

        Some(super::Skill::compute_checksum(&skill_md, &files))
    }

    /// Remove skill from manifest
    pub fn remove_skill(&mut self) {
        self.skill = None;
        self.updated_at = Utc::now().to_rfc3339();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sync_state_display() {
        assert_eq!(SyncState::Synced.to_string(), "synced");
        assert_eq!(SyncState::OutOfDate.to_string(), "outdated");
        assert_eq!(SyncState::Modified.to_string(), "modified");
        assert_eq!(SyncState::Orphaned.to_string(), "orphaned");
    }

    #[test]
    fn test_manifest_serialization() {
        let mut manifest = SkillManifest::default();
        manifest.version = "1.0".to_string();
        manifest.updated_at = "2026-02-21T10:00:00Z".to_string();

        let toml_str = toml::to_string_pretty(&manifest).unwrap();
        assert!(toml_str.contains("version = \"1.0\""));

        let parsed: SkillManifest = toml::from_str(&toml_str).unwrap();
        assert_eq!(parsed.version, "1.0");
    }
}
